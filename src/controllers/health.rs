use loco_rs::prelude::*;
use serde_json::json;
pub fn routes() -> Routes {
    Routes::new().prefix("/api").add("/health", get(health))
}
async fn health() -> Result<Response> {
    format::json(json!({"status": "ok", "framework": "rweb"}))
}
