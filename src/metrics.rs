use std::sync::atomic::{AtomicU64, Ordering};

use axum::{extract::Request, middleware::Next, response::Response};
use loco_rs::{app::AppContext, controller::middleware::MiddlewareLayer, Result};
use serde_json::Value;

static REQUESTS: AtomicU64 = AtomicU64::new(0);
static ERRORS: AtomicU64 = AtomicU64::new(0);

pub fn totals() -> (u64, u64) {
    (
        REQUESTS.load(Ordering::Relaxed),
        ERRORS.load(Ordering::Relaxed),
    )
}

/// Counts requests and 4xx/5xx responses for `/api/health`.
pub struct RequestMetrics;

impl MiddlewareLayer for RequestMetrics {
    fn name(&self) -> &'static str {
        "request-metrics"
    }

    fn config(&self) -> serde_json::Result<Value> {
        Ok(Value::Null)
    }

    fn apply(&self, app: axum::Router<AppContext>) -> Result<axum::Router<AppContext>> {
        Ok(app.layer(axum::middleware::from_fn(count)))
    }
}

async fn count(request: Request, next: Next) -> Response {
    REQUESTS.fetch_add(1, Ordering::Relaxed);
    let response = next.run(request).await;
    if response.status().is_client_error() || response.status().is_server_error() {
        ERRORS.fetch_add(1, Ordering::Relaxed);
    }
    response
}
