use loco_rs::prelude::*;

pub fn routes() -> Routes {
    Routes::new().prefix("/admin").add("/", get(admin_page))
}

async fn admin_page() -> Result<Response> {
    let html = include_str!("../admin.html");
    Ok(Response::builder()
        .status(axum::http::StatusCode::OK)
        .header(axum::http::header::CONTENT_TYPE, "text/html; charset=utf-8")
        .body(axum::body::Body::from(html))
        .unwrap())
}
