use chrono::{Datelike, Local, Timelike};
use sea_orm::{ConnectionTrait, DbBackend, Statement, Value};
use sea_orm_turso::TursoTransaction;
use serde_json::{Map, Value as Json};

use crate::doctype::DocType;
use crate::error::{EngineError, EngineResult};

pub fn now_str() -> String {
    Local::now()
        .naive_local()
        .format("%Y-%m-%d %H:%M:%S%.6f")
        .to_string()
}

pub fn today_str() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

pub fn hash_name() -> String {
    let uuid = uuid::Uuid::new_v4().simple().to_string();
    uuid[..10].to_string()
}

fn series_key(pattern: &str) -> String {
    pattern.to_string()
}

/// Increment (or start) a naming series inside the caller's transaction.
pub async fn series_next(tx: &TursoTransaction, prefix: &str) -> EngineResult<i64> {
    let rows = tx
        .query_all_raw(Statement::from_sql_and_values(
            DbBackend::Sqlite,
            "INSERT INTO \"tabSeries\" (\"name\", \"current\") VALUES (?, 1) \
             ON CONFLICT(\"name\") DO UPDATE SET \"current\" = \"current\" + 1 \
             RETURNING \"current\"",
            [Value::String(Some(series_key(prefix)))],
        ))
        .await?;

    let row = rows
        .first()
        .ok_or_else(|| EngineError::Validation("naming series did not return a value".into()))?;
    Ok(row.try_get::<i64>("", "current").unwrap_or(1))
}

fn resolve_tokens(pattern: &str, doc: &Map<String, Json>) -> String {
    let now = Local::now();
    let mut out = String::with_capacity(pattern.len() + 8);
    let mut rest = pattern;

    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        let Some(end) = after.find('}') else {
            out.push_str(&rest[start..]);
            return out;
        };
        let token = &after[..end];
        let value = match token {
            "YYYY" => format!("{:04}", now.year()),
            "YY" => format!("{:02}", now.year() % 100),
            "MM" => format!("{:02}", now.month()),
            "DD" => format!("{:02}", now.day()),
            "HH" => format!("{:02}", now.hour()),
            "mm" => format!("{:02}", now.minute()),
            "ss" => format!("{:02}", now.second()),
            // `{#####}` is a series token: drop the braces so the hash run stays
            // at the end of the resolved pattern where split_hash_run finds it.
            other if !other.is_empty() && other.chars().all(|c| c == '#') => other.to_string(),
            other => match doc.get(other) {
                Some(Json::String(s)) => s.clone(),
                Some(Json::Number(n)) => n.to_string(),
                Some(Json::Bool(b)) => b.to_string(),
                _ => format!("{{{other}}}"),
            },
        };
        out.push_str(&value);
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    resolve_dot_tokens(&out, &now)
}

/// Frappe series use `.YYYY.`-style tokens (e.g. `SINV-.YYYY.-.####`).
fn resolve_dot_tokens(pattern: &str, now: &chrono::DateTime<chrono::Local>) -> String {
    if !pattern.contains('.') {
        return pattern.to_string();
    }
    let mut out = String::with_capacity(pattern.len() + 4);
    let mut rest = pattern;
    while let Some(idx) = rest.find('.') {
        out.push_str(&rest[..idx]);
        let after = &rest[idx..];
        let matched = [".YYYY.", ".YY.", ".MM.", ".DD.", ".HH.", ".mm.", ".ss."]
            .iter()
            .find_map(|token| {
                after
                    .strip_prefix(token)
                    .map(|remainder| (*token, remainder))
            });
        match matched {
            Some((token, remainder)) => {
                let value = match token {
                    ".YYYY." => format!("{:04}", now.year()),
                    ".YY." => format!("{:02}", now.year() % 100),
                    ".MM." => format!("{:02}", now.month()),
                    ".DD." => format!("{:02}", now.day()),
                    ".HH." => format!("{:02}", now.hour()),
                    ".mm." => format!("{:02}", now.minute()),
                    _ => format!("{:02}", now.second()),
                };
                out.push_str(&value);
                rest = remainder;
            }
            None => {
                out.push('.');
                rest = &rest[idx + 1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn split_hash_run(pattern: &str) -> Option<(String, String, usize)> {
    let bytes = pattern.as_bytes();
    let mut end = bytes.len();
    while end > 0 && bytes[end - 1] != b'#' {
        end -= 1;
    }
    if end == 0 {
        return None;
    }
    let mut start = end;
    while start > 0 && bytes[start - 1] == b'#' {
        start -= 1;
    }
    // Only the trailing run counts; `#` inside the prefix is left alone.
    if end != bytes.len() {
        return None;
    }
    Some((
        pattern[..start].to_string(),
        pattern[end..].to_string(),
        end - start,
    ))
}

fn doc_field_string(doc: &Map<String, Json>, field: &str) -> Option<String> {
    match doc.get(field) {
        Some(Json::String(s)) if !s.trim().is_empty() => Some(s.clone()),
        Some(Json::Number(n)) => Some(n.to_string()),
        Some(Json::Bool(b)) => Some(if *b { "1" } else { "0" }.to_string()),
        _ => None,
    }
}

/// Builds the document `name` according to the DocType's `autoname`.
pub async fn make_name(
    tx: &TursoTransaction,
    dt: &DocType,
    doc: &mut Map<String, Json>,
) -> EngineResult<String> {
    if let Some(name) = doc_field_string(doc, "name") {
        return Ok(name);
    }

    let mut autoname = dt.autoname.trim().to_string();
    if autoname.is_empty() && doc.contains_key("naming_series") {
        autoname = "naming_series:".to_string();
    }

    if autoname.is_empty() || autoname == "hash" || autoname == "prompt" {
        return Ok(hash_name());
    }

    if let Some(field) = autoname.strip_prefix("field:") {
        return doc_field_string(doc, field.trim()).ok_or_else(|| {
            EngineError::Validation(format!(
                "Naming field '{field}' is empty; cannot generate a name"
            ))
        });
    }

    let pattern = if autoname == "naming_series:" || autoname == "naming_series" {
        let series = doc_field_string(doc, "naming_series")
            .or_else(|| {
                if dt.naming_series.is_empty() {
                    None
                } else {
                    Some(dt.naming_series.clone())
                }
            })
            .unwrap_or_default();
        // Persist the resolved series on the document, as Frappe does.
        if !series.is_empty() {
            doc.insert("naming_series".to_string(), Json::String(series.clone()));
        }
        series
    } else if let Some(pattern) = autoname.strip_prefix("format:") {
        pattern.to_string()
    } else if dt.field(&autoname).is_some() {
        // Legacy Frappe style: autoname is a fieldname.
        return doc_field_string(doc, &autoname).ok_or_else(|| {
            EngineError::Validation(format!(
                "Naming field '{autoname}' is empty; cannot generate a name"
            ))
        });
    } else {
        autoname
    };

    if pattern.trim().is_empty() {
        return Ok(hash_name());
    }

    let resolved = resolve_tokens(&pattern, doc);
    match split_hash_run(&resolved) {
        Some((prefix, suffix, width)) => {
            let current = series_next(tx, &prefix).await?;
            Ok(format!(
                "{prefix}{:0width$}{suffix}",
                current,
                width = width.max(1)
            ))
        }
        None => {
            let current = series_next(tx, &resolved).await?;
            Ok(format!("{resolved}{current}"))
        }
    }
}
