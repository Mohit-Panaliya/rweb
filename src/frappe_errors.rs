use axum::{
    body::{to_bytes, Body},
    extract::{Request, State},
    http::{header, StatusCode},
    middleware::Next,
    response::Response,
};
use loco_rs::{app::AppContext, controller::middleware::MiddlewareLayer, Result};
use serde_json::{json, Value};
use std::time::Duration;

/// Rewrites 4xx/5xx bodies so Frappe clients find the keys they read:
/// `exc_type`, `exception`, `_server_messages`, `http_status_code`.
/// Original loco keys (`error`, `description`, `errors`) are preserved.
pub struct FrappeErrors(pub AppContext);

impl MiddlewareLayer for FrappeErrors {
    fn name(&self) -> &'static str {
        "frappe-errors"
    }

    fn config(&self) -> serde_json::Result<Value> {
        Ok(Value::Null)
    }

    fn apply(&self, app: axum::Router<AppContext>) -> Result<axum::Router<AppContext>> {
        Ok(app.layer(axum::middleware::from_fn_with_state(self.0.clone(), enrich)))
    }
}

fn exc_type(status: StatusCode) -> &'static str {
    match status.as_u16() {
        400 | 417 | 422 => "ValidationError",
        401 => "AuthenticationError",
        402 => "ValidationError",
        403 => "PermissionError",
        404 => "DoesNotExistError",
        405 => "MethodNotAllowed",
        409 => "DuplicateEntryError",
        429 => "RateLimitExceededError",
        _ => "ServerError",
    }
}

fn first_message(value: &Value) -> Option<String> {
    match value {
        Value::String(text) if !text.trim().is_empty() => Some(text.trim().to_string()),
        Value::Object(map) => {
            for key in [
                "message",
                "exc_type",
                "description",
                "title",
                "reason",
                "msg",
            ] {
                if let Some(Value::String(text)) = map.get(key) {
                    if !text.trim().is_empty() {
                        return Some(text.trim().to_string());
                    }
                }
            }
            match map.get("error").or_else(|| map.get("errors")) {
                Some(inner) => first_message(inner),
                None => None,
            }
        }
        Value::Array(items) => items.iter().find_map(first_message),
        _ => None,
    }
}

fn envelope(status: StatusCode, message: &str) -> Value {
    let kind = exc_type(status);
    let server_messages = serde_json::to_string(&vec![serde_json::to_string(
        &json!({ "message": message, "indicator": "red" }),
    )
    .unwrap_or_default()])
    .unwrap_or_else(|_| "[]".into());
    json!({
        "error": message,
        "message": message,
        "exception": format!("{kind}: {message}"),
        "exc_type": kind,
        "http_status_code": status.as_u16(),
        "_server_messages": server_messages,
    })
}

async fn enrich(State(ctx): State<AppContext>, request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let path = request.uri().path().to_string();
    let ip = request
        .headers()
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .map(|v| v.split(',').next().unwrap_or(v).trim().to_string())
        .unwrap_or_default();
    let response = next.run(request).await;
    let status = response.status();
    if !(status.is_client_error() || status.is_server_error()) {
        return response;
    }

    let (mut parts, body) = response.into_parts();
    let bytes = match to_bytes(body, 512 * 1024).await {
        Ok(bytes) => bytes,
        Err(_) => return Response::from_parts(parts, Body::empty()),
    };

    // Only rewrite real JSON/text API errors; leave binary or empty bodies alone.
    let is_json = parts
        .headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(|v| v.contains("json"))
        .unwrap_or(false);

    let mut payload = serde_json::from_slice::<Value>(&bytes).ok();
    if payload.is_none() && !is_json && !bytes.is_empty() {
        payload = Some(Value::String(
            String::from_utf8_lossy(&bytes).trim().to_string(),
        ));
    }

    let Some(payload) = payload else {
        return Response::from_parts(parts, Body::from(bytes));
    };

    let message = first_message(&payload).unwrap_or_else(|| status.to_string());
    if status.is_server_error() {
        let label = format!("{method} {path}");
        let error = message.clone();
        let user = ip.clone();
        let _ = tokio::time::timeout(
            Duration::from_secs(2),
            crate::audit::record_error(&ctx, &label, &error, &user),
        )
        .await;
    }
    let extra = envelope(status, &message);

    let merged = match payload {
        Value::Object(mut map) => {
            for (key, value) in extra.as_object().cloned().unwrap_or_default() {
                map.entry(key).or_insert(value);
            }
            Value::Object(map)
        }
        _ => extra,
    };

    parts.headers.insert(
        header::CONTENT_TYPE,
        header::HeaderValue::from_static("application/json"),
    );
    parts.headers.remove(header::CONTENT_ENCODING);
    parts.headers.remove(header::CONTENT_LENGTH);
    let body = serde_json::to_vec(&merged).unwrap_or_else(|_| b"{}".to_vec());
    Response::from_parts(parts, Body::from(body))
}
