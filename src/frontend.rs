use loco_rs::prelude::*;
use axum::response::Redirect;

pub fn routes() -> Routes {
    Routes::new()
        .add("/", get(|| async { Redirect::to("/admin") }))
}
