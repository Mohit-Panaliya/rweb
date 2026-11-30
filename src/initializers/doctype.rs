use async_trait::async_trait;
use loco_rs::{app::{AppContext, Initializer}, Error, Result};
use std::sync::Arc;
use crate::{doctype::{DocType, DocTypeRegistry, SharedRegistry}, shared, turso_db::TursoDb};

pub struct DocTypeInitializer;

#[async_trait]
impl Initializer for DocTypeInitializer {
    fn name(&self) -> String { "doctype".into() }
    async fn before_run(&self, ctx: &AppContext) -> Result<()> {
        let db = shared::turso_db(ctx)?;
        let mut defs = DocType::load_all(&db).await.map_err(|e| Error::Message(format!("load doctypes: {e}")))?;
        if defs.is_empty() {
            for dt in crate::doctype::seed_doctypes() {
                dt.save(&db).await.map_err(|e| Error::Message(format!("seed doctype: {e}")))?;
                defs.push(dt);
            }
        }
        // Create user_roles table
        db.execute("CREATE TABLE IF NOT EXISTS \"user_roles\" (\"user_email\" TEXT NOT NULL, \"role\" TEXT NOT NULL, PRIMARY KEY (\"user_email\", \"role\"))", vec![]).await.map_err(|e| Error::Message(format!("create user_roles: {e}")))?;
        db.execute("INSERT OR IGNORE INTO \"user_roles\" (\"user_email\", \"role\") VALUES (?, ?)", vec!["admin@example.com".into(), "Administrator".into()]).await.map_err(|e| Error::Message(format!("seed user_roles: {e}")))?;
        // Create _versions table
        db.execute("CREATE TABLE IF NOT EXISTS \"_versions\" (\"id\" INTEGER PRIMARY KEY AUTOINCREMENT, \"ref_doctype\" TEXT NOT NULL, \"docname\" TEXT NOT NULL, \"data\" TEXT NOT NULL, \"changed_by\" TEXT NOT NULL, \"changed_on\" TEXT NOT NULL)", vec![]).await.map_err(|e| Error::Message(format!("create _versions: {e}")))?;
        // Create _series table
        db.execute("CREATE TABLE IF NOT EXISTS \"_series\" (\"prefix\" TEXT PRIMARY KEY, \"current\" INTEGER NOT NULL DEFAULT 0)", vec![]).await.map_err(|e| Error::Message(format!("create _series: {e}")))?;
        let registry = Arc::new(DocTypeRegistry::new());
        for dt in defs {
            dt.save(&db).await.map_err(|e| Error::Message(format!("sync table for {}: {e}", dt.name)))?;
            registry.insert(dt);
        }
        ctx.shared_store.insert(registry as SharedRegistry);
        Ok(())
    }
}