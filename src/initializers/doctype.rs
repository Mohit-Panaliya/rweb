use async_trait::async_trait;
use loco_rs::{
    app::{AppContext, Initializer},
    Error, Result,
};
use sea_orm::{ConnectionTrait, IntoActiveModel};
use std::sync::Arc;

use crate::{
    doctype::{seed_doctypes, DocType, DocTypeRegistry, SharedRegistry},
    models::users::{self, RegisterParams},
    shared,
};

pub struct DocTypeInitializer;

/// Frappe's own metadata tables plus the rweb-specific ones. All are additive
/// `CREATE IF NOT EXISTS`, so upgrades never destroy data.
const BOOTSTRAP_SQL: &[&str] = &[
    "CREATE TABLE IF NOT EXISTS \"__rweb_doctype\" (\"name\" TEXT PRIMARY KEY, \"definition\" TEXT NOT NULL, \"modified\" TEXT NOT NULL)",
    "CREATE TABLE IF NOT EXISTS \"__rweb_user_roles\" (\"user_email\" TEXT NOT NULL, \"role\" TEXT NOT NULL, PRIMARY KEY (\"user_email\", \"role\"))",
    "CREATE TABLE IF NOT EXISTS \"tabSeries\" (\"name\" TEXT PRIMARY KEY, \"current\" INTEGER NOT NULL DEFAULT 0)",
    "CREATE TABLE IF NOT EXISTS \"tabSingles\" (\"doctype\" TEXT NOT NULL, \"fieldname\" TEXT NOT NULL, \"value\" TEXT, PRIMARY KEY (\"doctype\", \"fieldname\"))",
    "CREATE TABLE IF NOT EXISTS \"tabVersion\" (\"name\" TEXT PRIMARY KEY, \"creation\" TEXT NOT NULL, \"modified\" TEXT NOT NULL, \"modified_by\" TEXT NOT NULL, \"owner\" TEXT NOT NULL, \"docstatus\" INTEGER NOT NULL DEFAULT 0, \"idx\" INTEGER NOT NULL DEFAULT 0, \"ref_doctype\" TEXT NOT NULL, \"docname\" TEXT NOT NULL, \"data\" TEXT NOT NULL)",
    "CREATE INDEX IF NOT EXISTS \"tabVersion__doc\" ON \"tabVersion\" (\"ref_doctype\", \"docname\")",
];

#[async_trait]
impl Initializer for DocTypeInitializer {
    fn name(&self) -> String {
        "doctype".to_string()
    }

    async fn before_run(&self, ctx: &AppContext) -> Result<()> {
        let turso = shared::turso_db(ctx)?;
        let conn = turso.connection();

        for statement in BOOTSTRAP_SQL {
            conn.execute_unprepared(statement)
                .await
                .map_err(|err| Error::Message(format!("bootstrap schema: {err}")))?;
        }

        let mut defs = DocType::load_all(conn)
            .await
            .map_err(|err| Error::Message(format!("load DocType metadata: {err}")))?;
        if defs.is_empty() {
            defs = seed_doctypes();
        }

        // Register everything first so link/child validation sees the full set.
        let registry = Arc::new(DocTypeRegistry::new());
        for dt in &defs {
            registry.insert(dt.clone());
        }
        for dt in &defs {
            dt.validate()
                .map_err(|err| Error::Message(format!("DocType {}: {err}", dt.name)))?;
            dt.validate_refs(&registry)
                .map_err(|err| Error::Message(format!("DocType {}: {err}", dt.name)))?;
            dt.ensure_table(conn)
                .await
                .map_err(|err| Error::Message(format!("sync table for {}: {err}", dt.name)))?;
            dt.save_meta(conn)
                .await
                .map_err(|err| Error::Message(format!("save DocType {}: {err}", dt.name)))?;
        }
        tracing::info!(count = defs.len(), "DocTypes loaded");
        ctx.shared_store.insert(registry as SharedRegistry);

        ensure_admin(ctx).await?;
        Ok(())
    }
}

/// Bootstraps a working administrator on first run. Override the credentials
/// with RWEB_ADMIN_EMAIL / RWEB_ADMIN_PASSWORD.
async fn ensure_admin(ctx: &AppContext) -> Result<()> {
    let using_defaults = std::env::var("RWEB_ADMIN_PASSWORD").is_err();
    let email =
        std::env::var("RWEB_ADMIN_EMAIL").unwrap_or_else(|_| "admin@example.com".to_string());
    let password = std::env::var("RWEB_ADMIN_PASSWORD").unwrap_or_else(|_| "admin".to_string());

    let user = match users::Model::find_by_email(&ctx.db, &email).await {
        Ok(user) => user,
        Err(_) => {
            let params = RegisterParams {
                email: email.clone(),
                password,
                name: "Administrator".to_string(),
            };
            match users::Model::create_with_password(&ctx.db, &params).await {
                Ok(user) => match user.into_active_model().verified(&ctx.db).await {
                    Ok(user) => user,
                    Err(err) => {
                        tracing::warn!("Could not verify bootstrap admin: {err}");
                        return Ok(());
                    }
                },
                Err(err) => {
                    tracing::warn!(
                        email,
                        "Could not create bootstrap admin (set RWEB_ADMIN_EMAIL/PASSWORD): {err}"
                    );
                    return Ok(());
                }
            }
        }
    };

    for role in ["Administrator", "System Manager"] {
        crate::authz::grant_role(ctx, &user.email, role).await?;
    }

    if using_defaults {
        tracing::warn!(
            email = %user.email,
            "Using default admin password 'admin' — set RWEB_ADMIN_PASSWORD for anything beyond local development"
        );
    } else {
        tracing::info!(email = %user.email, "Bootstrap administrator ready");
    }
    Ok(())
}
