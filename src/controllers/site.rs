use loco_rs::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::path::PathBuf;

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/site")
        .add("/", get(list).post(create))
        .add("/{name}", delete(remove))
}

#[derive(Serialize, Deserialize)]
struct SiteInfo {
    name: String,
    db_path: String,
}

async fn list(State(_ctx): State<AppContext>) -> Result<Response> {
    let sites_dir = PathBuf::from("sites");
    let mut out = Vec::new();
    if sites_dir.exists() {
        if let Ok(entries) = std::fs::read_dir(&sites_dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    let name = p.file_name().unwrap_or_default().to_string_lossy().to_string();
                    let db = p.join("rweb.db").to_string_lossy().to_string();
                    out.push(SiteInfo { name, db_path: db });
                }
            }
        }
    }
    format::json(out)
}

async fn create(State(_ctx): State<AppContext>, Json(body): Json<serde_json::Value>) -> Result<Response> {
    let name = body
        .get("name")
        .and_then(|v| v.as_str())
        .ok_or_else(|| loco_rs::Error::BadRequest("name is required".into()))?
        .trim();

    if name.is_empty() {
        return bad_request("Site name cannot be empty");
    }
    // Basic safety: no path traversal
    if name.contains('/') || name.contains('\\') || name.contains("..") {
        return bad_request("Invalid site name");
    }

    let site_dir = PathBuf::from("sites").join(name);
    if site_dir.exists() {
        return bad_request(format!("Site '{name}' already exists"));
    }

    // Create site directory
    std::fs::create_dir_all(&site_dir).map_err(|e| loco_rs::Error::Message(format!("create site dir: {e}")))?;

    // Create per-site Turso DB
    let db_path = site_dir.join("rweb.db").to_string_lossy().to_string();
    let db = crate::turso_db::TursoDb::connect(&db_path)
        .await
        .map_err(|e| loco_rs::Error::Message(format!("create site db: {e}")))?;

    // Initialize schema
    db.execute(
        "CREATE TABLE IF NOT EXISTS \"_doctypes\" (\"name\" TEXT PRIMARY KEY, \"definition\" TEXT NOT NULL, \"updated_at\" TEXT NOT NULL)",
        vec![],
    )
    .await
    .map_err(|e| loco_rs::Error::Message(format!("init schema: {e}")))?;

    db.execute(
        "CREATE TABLE IF NOT EXISTS \"user_roles\" (\"user_email\" TEXT NOT NULL, \"role\" TEXT NOT NULL, PRIMARY KEY (\"user_email\", \"role\"))",
        vec![],
    )
    .await
    .map_err(|e| loco_rs::Error::Message(format!("init roles: {e}")))?;

    // Seed default doctypes
    for dt in crate::doctype::seed_doctypes() {
        let _ = dt.save(&db).await;
    }

    format::json(json!({
        "name": name,
        "db_path": db_path,
        "status": "created",
    }))
}

async fn remove(State(_ctx): State<AppContext>, Path(name): Path<String>) -> Result<Response> {
    let site_dir = PathBuf::from("sites").join(&name);
    if !site_dir.exists() {
        return not_found();
    }
    std::fs::remove_dir_all(&site_dir).map_err(|e| loco_rs::Error::Message(format!("remove site: {e}")))?;
    format::json(json!({"deleted": name}))
}
