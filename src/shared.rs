use loco_rs::{app::AppContext, Error, Result};
use crate::turso_db::TursoDb;
use crate::doctype::SharedRegistry;

pub fn turso_db(ctx: &AppContext) -> Result<TursoDb> {
    ctx.shared_store.get::<TursoDb>()
        .ok_or_else(|| Error::Message("Turso DB not initialized".into()))
}

pub fn registry(ctx: &AppContext) -> Result<SharedRegistry> {
    ctx.shared_store.get::<SharedRegistry>()
        .ok_or_else(|| Error::Message("Registry not initialized".into()))
}
#[cfg(feature = "full")]
pub fn process_manager(ctx: &AppContext) -> Result<crate::devtools::ProcessManager> {
    ctx.shared_store
        .get::<crate::devtools::ProcessManager>()
        .ok_or_else(|| Error::Message("Process manager not initialized".into()))
}
