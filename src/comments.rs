//! Comments and the document timeline feed (`frappe.desk.form.load.get_docinfo`).

use loco_rs::prelude::*;
use sea_orm::{ConnectionTrait, DbBackend, Statement};
use sea_orm_turso::TursoConnection;
use serde_json::{json, Value as Json};

use crate::doctype::{DocTypeRegistry, Document};
use crate::document_service::{self, ListOptions};
use crate::error::EngineError;
use crate::permissions::UserContext;

/// Fill author fields, default the type and require read access to the
/// referenced document before a Comment can be created.
pub async fn prepare_create(
    db: &TursoConnection,
    registry: &DocTypeRegistry,
    user: &UserContext,
    doctype: &str,
    doc: &mut Document,
) -> Result<(), EngineError> {
    if !doctype.eq_ignore_ascii_case("Comment") {
        return Ok(());
    }
    let reference_doctype = doc.get_str("reference_doctype").unwrap_or("").to_string();
    let reference_name = doc.get_str("reference_name").unwrap_or("").to_string();
    if !reference_doctype.is_empty() && !reference_name.is_empty() {
        document_service::get(db, registry, &reference_doctype, &reference_name, user).await?;
    }
    doc.set("comment_email", user.email.clone());
    doc.set("comment_by", user.email.clone());
    if doc.get_str("comment_type").unwrap_or("").is_empty() {
        doc.set("comment_type", "Comment");
    }
    Ok(())
}

/// Timeline payload used by the Desk: comments, versions (audit trail),
/// assignments/tags placeholders kept for API compatibility.
pub async fn docinfo(
    db: &TursoConnection,
    registry: &DocTypeRegistry,
    user: &UserContext,
    doctype: &str,
    name: &str,
) -> Result<Json, EngineError> {
    // Enforces read permission on the referenced document.
    document_service::get(db, registry, doctype, name, user).await?;

    let options = ListOptions {
        limit: 200,
        order_by: "creation desc".to_string(),
        fields: vec!["*".to_string()],
        filters: json!([
            ["reference_doctype", "=", doctype],
            ["reference_name", "=", name],
        ]),
        ..Default::default()
    };
    let (comments, _) = document_service::list(db, registry, "Comment", user, &options).await?;
    let versions = document_service::versions(db, registry, doctype, name, user).await?;

    let assignment_options = ListOptions {
        limit: 100,
        order_by: "creation desc".to_string(),
        fields: vec![
            "name".to_string(),
            "description".to_string(),
            "allocated_to".to_string(),
            "status".to_string(),
            "priority".to_string(),
            "date".to_string(),
            "owner".to_string(),
            "creation".to_string(),
        ],
        filters: json!([
            ["reference_type", "=", doctype],
            ["reference_name", "=", name],
            ["status", "!=", "Cancelled"],
        ]),
        ..Default::default()
    };
    let assignments =
        match document_service::list(db, registry, "ToDo", user, &assignment_options).await {
            Ok((rows, _)) => rows,
            Err(EngineError::Permission(_)) => Vec::new(),
            Err(err) => return Err(err),
        };

    let tag_options = ListOptions {
        limit: 100,
        order_by: "creation desc".to_string(),
        fields: vec![
            "tag".to_string(),
            "owner".to_string(),
            "creation".to_string(),
        ],
        filters: json!([
            ["document_type", "=", doctype],
            ["document_name", "=", name],
        ]),
        ..Default::default()
    };
    let tags = match document_service::list(db, registry, "Tag Link", user, &tag_options).await {
        Ok((rows, _)) => rows
            .into_iter()
            .filter_map(|row| row.get("tag").and_then(|v| v.as_str()).map(str::to_string))
            .collect::<Vec<_>>(),
        Err(EngineError::Permission(_)) => Vec::new(),
        Err(err) => return Err(err),
    };

    Ok(json!({
        "comments": comments,
        "versions": versions,
        "assignments": assignments,
        "tags": tags,
        "communication": [],
        "docs": [],
    }))
}

/// Email addresses mentioned with `@` inside a Comment's content.
pub fn mention_emails(content: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let bytes = content.as_bytes();
    let is_local =
        |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'%' | b'+' | b'-');
    for (at, _) in content.match_indices('@') {
        let mut start = at;
        while start > 0 && is_local(bytes[start - 1]) {
            start -= 1;
        }
        let mut end = at + 1;
        while end < bytes.len() && is_local(bytes[end]) {
            end += 1;
        }
        if let Some(text) = content.get(start..end) {
            let candidate = text.trim_end_matches('.');
            if valid_email(candidate)
                && !out.iter().any(|seen| seen.eq_ignore_ascii_case(candidate))
            {
                out.push(candidate.to_string());
            }
        }
    }
    out
}

fn valid_email(text: &str) -> bool {
    let Some((user, domain)) = text.split_once('@') else {
        return false;
    };
    if user.is_empty() || !domain.contains('.') || domain.starts_with('.') || domain.ends_with('.')
    {
        return false;
    }
    domain
        .rsplit('.')
        .next()
        .map(|tld| tld.len() >= 2 && tld.chars().all(|c| c.is_ascii_alphabetic()))
        .unwrap_or(false)
}

/// Queue mention notification emails for a fresh Comment. Best-effort: a
/// mention of an unknown user is ignored, delivery failures never block the
/// comment itself.
pub async fn notify_mentions(
    ctx: &AppContext,
    db: &TursoConnection,
    registry: &DocTypeRegistry,
    author: &str,
    comment: &Document,
) {
    if !comment
        .get_str("reference_doctype")
        .map(|kind| !kind.is_empty())
        .unwrap_or(false)
    {
        return;
    }
    let doctype = comment.get_str("reference_doctype").unwrap_or("");
    let name = comment.get_str("reference_name").unwrap_or("");
    let content = comment.get_str("content").unwrap_or("").to_string();
    let mentions = mention_emails(&content);
    if mentions.is_empty() {
        return;
    }
    let mut recipients = Vec::new();
    for email in mentions {
        if email.eq_ignore_ascii_case(author) {
            continue;
        }
        if user_exists(db, registry, &email).await {
            recipients.push(email);
        }
    }
    let subject = format!("Mentioned in {doctype} {name}");
    let body = format!(
        "{} mentioned you in {doctype} {name}.\n\n{}",
        author, content
    );
    crate::mail::notify(ctx, &recipients, &subject, &body, Some((doctype, name))).await;
}

async fn user_exists(db: &TursoConnection, registry: &DocTypeRegistry, email: &str) -> bool {
    if registry.get("User").is_none() {
        return false;
    }
    db.query_one_raw(Statement::from_string(
        DbBackend::Sqlite,
        format!(
            "SELECT 1 AS found FROM \"tabUser\" WHERE \"name\" = '{}' AND COALESCE(\"enabled\", 1) = 1",
            email.replace('\'', "''")
        ),
    ))
    .await
    .map(|row| row.is_some())
    .unwrap_or(false)
}

/// Convenience count used by list views later.
pub async fn count_for(
    db: &TursoConnection,
    registry: &DocTypeRegistry,
    user: &UserContext,
    doctype: &str,
    name: &str,
) -> Result<i64, EngineError> {
    let options = ListOptions {
        limit: 1,
        fields: vec!["name".to_string()],
        filters: json!([
            ["reference_doctype", "=", doctype],
            ["reference_name", "=", name],
        ]),
        ..Default::default()
    };
    let (_, total) = document_service::list(db, registry, "Comment", user, &options).await?;
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::mention_emails;

    #[test]
    fn finds_at_mentions() {
        let found = mention_emails("hi @low@example.com and @admin@example.com. ok");
        assert_eq!(found, vec!["low@example.com", "admin@example.com"]);
    }

    #[test]
    fn ignores_invalid_and_duplicates() {
        let found = mention_emails("@nope @a@b hi @Admin@Example.com and @admin@example.com");
        assert_eq!(found, vec!["Admin@Example.com"]);
    }
}
