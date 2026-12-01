use loco_rs::prelude::*;
use sea_orm::{DbBackend, Statement, Value};

use crate::permissions::UserContext;

/// Resolves the caller from the JWT plus the role table, so every request sees
/// the same permission model as the DocType engine.
pub async fn user_context(ctx: &AppContext, auth: &auth::JWT) -> Result<UserContext> {
    let user = crate::models::users::Model::find_by_pid(&ctx.db, &auth.claims.pid)
        .await
        .map_err(|_| Error::Unauthorized("Invalid session".into()))?;
    let roles = roles_for(ctx, &user.email).await?;
    Ok(UserContext {
        email: user.email,
        roles,
        is_admin: false,
    })
}

pub async fn roles_for(ctx: &AppContext, email: &str) -> Result<Vec<String>> {
    let db = crate::shared::turso_db(ctx)?;
    let rows = db
        .connection()
        .query_all_raw(Statement::from_sql_and_values(
            DbBackend::Sqlite,
            "SELECT \"role\" FROM \"__rweb_user_roles\" WHERE \"user_email\" = ? ORDER BY \"role\"",
            [Value::String(Some(email.to_string()))],
        ))
        .await
        .map_err(|err| Error::Message(format!("load roles: {err}")))?;

    let mut roles = Vec::new();
    for row in rows {
        if let Ok(role) = row.try_get::<String>("", "role") {
            roles.push(role);
        }
    }
    Ok(roles)
}

pub async fn grant_role(ctx: &AppContext, email: &str, role: &str) -> Result<()> {
    let db = crate::shared::turso_db(ctx)?;
    db.connection()
        .execute_raw(Statement::from_sql_and_values(
            DbBackend::Sqlite,
            "INSERT OR IGNORE INTO \"__rweb_user_roles\" (\"user_email\", \"role\") VALUES (?, ?)",
            [
                Value::String(Some(email.to_string())),
                Value::String(Some(role.to_string())),
            ],
        ))
        .await
        .map_err(|err| Error::Message(format!("grant role: {err}")))?;
    Ok(())
}
