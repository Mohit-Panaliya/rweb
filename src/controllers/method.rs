use std::collections::HashMap;

use axum::{
    body::Bytes,
    http::{header::AUTHORIZATION, HeaderMap, StatusCode},
};
use loco_rs::{controller::ErrorDetail, prelude::*};
use serde_json::{json, Map, Value as JsonValue};

use crate::{
    authz,
    document_service::{self, ListOptions},
    doctype::Document,
    error::EngineError,
    permissions::UserContext,
    shared,
};

fn engine_error(error: EngineError) -> Error {
    match error {
        EngineError::Validation(message) => Error::BadRequest(message),
        EngineError::Permission(message) => {
            Error::CustomError(StatusCode::FORBIDDEN, ErrorDetail::with_reason(message))
        }
        EngineError::NotFound(message) => {
            Error::CustomError(StatusCode::NOT_FOUND, ErrorDetail::with_reason(message))
        }
        EngineError::Duplicate(message) => {
            Error::CustomError(StatusCode::CONFLICT, ErrorDetail::with_reason(message))
        }
        EngineError::Db(err) => {
            tracing::error!("method database error: {err}");
            Error::InternalServerError
        }
    }
}

fn message(value: JsonValue) -> Result<Response> {
    format::json(json!({ "message": value }))
}

fn missing(param: &str) -> Error {
    Error::BadRequest(format!("Missing required argument '{param}'"))
}

/// Frappe merges query strings and JSON/form bodies into one argument bag.
struct Args {
    params: HashMap<String, String>,
    body: Option<Map<String, JsonValue>>,
}

impl Args {
    fn new(mut params: HashMap<String, String>, raw: Bytes) -> Self {
        if raw.is_empty() {
            return Self { params, body: None };
        }
        let body = serde_json::from_slice::<JsonValue>(&raw)
            .ok()
            .and_then(|value| match value {
                JsonValue::Object(map) => Some(map),
                _ => None,
            });
        if let Some(map) = &body {
            for (key, value) in map {
                if params.contains_key(key) {
                    continue;
                }
                match value {
                    JsonValue::Null => {}
                    JsonValue::String(text) => {
                        params.insert(key.clone(), text.clone());
                    }
                    other => {
                        params.insert(key.clone(), other.to_string());
                    }
                }
            }
        }
        Self { params, body }
    }

    fn str(&self, key: &str) -> Option<&str> {
        self.params
            .get(key)
            .map(String::as_str)
            .filter(|value| !value.is_empty())
    }

    fn json(&self, key: &str) -> Option<JsonValue> {
        if let Some(value) = self.body.as_ref().and_then(|body| body.get(key)) {
            return Some(value.clone());
        }
        self.params.get(key).map(|raw| {
            serde_json::from_str(raw).unwrap_or_else(|_| JsonValue::String(raw.clone()))
        })
    }
}

fn as_document(value: JsonValue) -> Option<Document> {
    match value {
        JsonValue::Object(_) => Some(Document::from_value(value)),
        JsonValue::String(text) => serde_json::from_str::<JsonValue>(&text)
            .ok()
            .map(Document::from_value),
        _ => None,
    }
}

async fn user_from_headers(ctx: &AppContext, headers: &HeaderMap) -> Result<UserContext> {
    let token = headers
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .ok_or_else(|| Error::Unauthorized("missing token".into()))?;
    let jwt_config = ctx.config.get_jwt_config()?;
    let claims = loco_rs::auth::jwt::JWT::new(&jwt_config.secret)
        .validate(token)
        .map_err(|_| Error::Unauthorized("token is not valid".into()))?
        .claims;
    let user = crate::models::users::Model::find_by_pid(&ctx.db, &claims.pid)
        .await
        .map_err(|_| Error::Unauthorized("Invalid session".into()))?;
    let roles = authz::roles_for(ctx, &user.email).await?;
    Ok(UserContext::new(user.email, roles))
}

async fn call(
    State(ctx): State<AppContext>,
    Path(method): Path<String>,
    Query(query): Query<HashMap<String, String>>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response> {
    let args = Args::new(query, body);
    let db = shared::turso_db(&ctx)?;
    let registry = shared::registry(&ctx)?;

    match method.as_str() {
        "frappe.ping" => message(json!("pong")),

        "frappe.auth.get_logged_user" => {
            let user = user_from_headers(&ctx, &headers).await?;
            message(json!(user.email))
        }

        "frappe.utils.now" => {
            let now = chrono::Utc::now()
                .naive_utc()
                .format("%Y-%m-%d %H:%M:%S")
                .to_string();
            message(json!(now))
        }

        "frappe.client.get_list" | "frappe.client.get_count" => {
            let user = user_from_headers(&ctx, &headers).await?;
            let doctype = args.str("doctype").ok_or_else(|| missing("doctype"))?;
            let mut options = ListOptions::from_query(&args.params).map_err(engine_error)?;
            if method.ends_with("get_count") {
                options.limit = 1;
            }
            let (docs, total) =
                document_service::list(db.connection(), &registry, doctype, &user, &options)
                    .await
                    .map_err(engine_error)?;
            if method.ends_with("get_count") {
                message(json!(total))
            } else {
                message(JsonValue::Array(docs))
            }
        }

        "frappe.client.get" => {
            let user = user_from_headers(&ctx, &headers).await?;
            let doctype = args.str("doctype").ok_or_else(|| missing("doctype"))?;
            let name = args.str("name").ok_or_else(|| missing("name"))?;
            let doc = document_service::get(db.connection(), &registry, doctype, name, &user)
                .await
                .map_err(engine_error)?;
            message(doc.as_json())
        }

        "frappe.client.insert" => {
            let user = user_from_headers(&ctx, &headers).await?;
            let doc = args
                .json("doc")
                .and_then(as_document)
                .ok_or_else(|| missing("doc"))?;
            let doctype = doc
                .get_str("doctype")
                .map(str::to_string)
                .or_else(|| args.str("doctype").map(str::to_string))
                .ok_or_else(|| missing("doctype"))?;
            let created = document_service::create(db.connection(), &registry, &doctype, doc, &user)
                .await
                .map_err(engine_error)?;
            message(created.as_json())
        }

        "frappe.client.update" | "frappe.client.save" => {
            let user = user_from_headers(&ctx, &headers).await?;
            let doc = args
                .json("doc")
                .and_then(as_document)
                .ok_or_else(|| missing("doc"))?;
            let doctype = doc
                .get_str("doctype")
                .map(str::to_string)
                .or_else(|| args.str("doctype").map(str::to_string))
                .ok_or_else(|| missing("doctype"))?;
            let name = doc
                .get_str("name")
                .map(str::to_string)
                .or_else(|| args.str("name").map(str::to_string))
                .ok_or_else(|| missing("name"))?;
            let updated =
                document_service::update(db.connection(), &registry, &doctype, &name, doc, &user)
                    .await
                    .map_err(engine_error)?;
            message(updated.as_json())
        }

        "frappe.client.set_value" => {
            let user = user_from_headers(&ctx, &headers).await?;
            let doctype = args.str("doctype").ok_or_else(|| missing("doctype"))?;
            let name = args.str("name").ok_or_else(|| missing("name"))?;
            let mut patch = match args.json("fieldname") {
                Some(JsonValue::Object(map)) => Document::from_value(JsonValue::Object(map)),
                Some(JsonValue::String(field)) => {
                    let mut patch = Document::new();
                    patch.set(&field, args.json("value").unwrap_or(JsonValue::Null));
                    patch
                }
                _ => Document::new(),
            };
            if let Some(JsonValue::Object(values)) = args.json("values") {
                for (field, value) in values {
                    patch.set(&field, value);
                }
            }
            if patch.is_empty() {
                return Err(missing("fieldname"));
            }
            let updated =
                document_service::update(db.connection(), &registry, doctype, name, patch, &user)
                    .await
                    .map_err(engine_error)?;
            message(updated.as_json())
        }

        "frappe.client.delete" => {
            let user = user_from_headers(&ctx, &headers).await?;
            let doctype = args.str("doctype").ok_or_else(|| missing("doctype"))?;
            let name = args.str("name").ok_or_else(|| missing("name"))?;
            document_service::delete(db.connection(), &registry, doctype, name, &user)
                .await
                .map_err(engine_error)?;
            message(JsonValue::Null)
        }

        "frappe.client.submit" | "frappe.client.cancel" => {
            let user = user_from_headers(&ctx, &headers).await?;
            let doctype = args.str("doctype").ok_or_else(|| missing("doctype"))?;
            let name = args.str("name").ok_or_else(|| missing("name"))?;
            let doc = if method.ends_with("submit") {
                document_service::submit(db.connection(), &registry, doctype, name, &user).await
            } else {
                document_service::cancel(db.connection(), &registry, doctype, name, &user).await
            }
            .map_err(engine_error)?;
            message(doc.as_json())
        }

        "frappe.client.rename_doc" => {
            let user = user_from_headers(&ctx, &headers).await?;
            let doctype = args.str("doctype").ok_or_else(|| missing("doctype"))?;
            let old_name = args.str("old_name").ok_or_else(|| missing("old_name"))?;
            let new_name = args.str("new_name").ok_or_else(|| missing("new_name"))?;
            document_service::rename(
                db.connection(),
                &registry,
                doctype,
                old_name,
                new_name,
                &user,
            )
            .await
            .map_err(engine_error)?;
            // Frappe's frappe.client.rename_doc returns the new name.
            message(json!(new_name))
        }

        other => Err(Error::CustomError(
            StatusCode::NOT_FOUND,
            ErrorDetail::with_reason(format!("Unknown method '{other}'")),
        )),
    }
}

fn add_routes(routes: Routes) -> Routes {
    routes.add("/{*method}", get(call).post(call))
}

pub fn routes() -> Routes {
    add_routes(Routes::new().prefix("/api/method"))
}

/// The embedded Desk calls the API under its own base path (`/admin/api`).
pub fn admin_routes() -> Routes {
    add_routes(Routes::new().prefix("/admin/api/method"))
}
