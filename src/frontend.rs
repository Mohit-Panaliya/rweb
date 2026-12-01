use axum::response::{IntoResponse, Redirect};
use loco_rs::prelude::*;

/// Root catch-all. Static routes win; everything else is either the Desk SPA
/// or a JSON 404 so API clients never receive an HTML page.
async fn fallback(Path(path): Path<String>) -> Result<Response> {
    let path = path.trim_start_matches('/');
    if path.is_empty() {
        return Ok(Redirect::to("/admin").into_response());
    }
    if path == "api" || path.starts_with("api/") {
        return not_found();
    }
    crate::admin::serve_path(path).await
}

pub fn routes() -> Routes {
    Routes::new()
        .add("/", get(|| async { Redirect::to("/admin") }))
        .add("/{*path}", get(fallback))
}
