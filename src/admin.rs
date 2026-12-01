use axum::body::Body;
use axum::http::{header, StatusCode};
use include_dir::{include_dir, Dir};
use loco_rs::prelude::*;

static DESK: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/web/dist");

fn html_response(contents: &'static [u8]) -> Result<Response> {
    Ok(Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
        .header(header::CACHE_CONTROL, "no-cache")
        .body(Body::from(contents))
        .map_err(|err| Error::Message(err.to_string()))?)
}

fn file_response(path: &str, contents: &'static [u8]) -> Result<Response> {
    let mime = mime_guess::from_path(path).first_or_octet_stream();
    let cache = if path.starts_with("assets/") {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    Ok(Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime.as_ref())
        .header(header::CACHE_CONTROL, cache)
        .body(Body::from(contents))
        .map_err(|err| Error::Message(err.to_string()))?)
}

/// Serves the embedded Vue Desk. Unknown extension-less paths fall back to
/// index.html so the SPA router owns deep links like /admin/doctypes/Customer.
async fn serve(Path(path): Path<String>) -> Result<Response> {
    serve_path(&path).await
}

/// Shared by the `/admin/{*path}` route and the root fallback so any unknown
/// path lands on the SPA (deep links like /admin/ or /admin/doctypes/Widget).
pub async fn serve_path(path: &str) -> Result<Response> {
    let path = path.trim_start_matches('/');
    let path = path.strip_prefix("admin/").unwrap_or(path);
    if path.is_empty() || path == "admin" {
        let index = DESK
            .get_file("index.html")
            .ok_or_else(|| Error::Message("Desk bundle missing (web/dist/index.html)".into()))?;
        return html_response(index.contents());
    }

    if let Some(file) = DESK.get_file(path) {
        return file_response(path, file.contents());
    }

    // Client-route fallback. Doc names routinely contain dots ("WID-.0001"),
    // so only real bundle assets are allowed to 404 here.
    if !path.starts_with("assets/") {
        if let Some(index) = DESK.get_file("index.html") {
            return html_response(index.contents());
        }
    }
    not_found()
}

async fn index() -> Result<Response> {
    serve(Path(String::new())).await
}

pub fn routes() -> Routes {
    Routes::new()
        .add("/admin", get(index))
        .add("/admin/{*path}", get(serve))
}
