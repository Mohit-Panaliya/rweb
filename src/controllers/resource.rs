use std::collections::HashMap;

use axum::http::StatusCode;
use loco_rs::{controller::ErrorDetail, prelude::*};
use serde::Deserialize;
use serde_json::json;

use crate::{
    authz,
    document_service::{self, ListOptions},
    doctype::Document,
    error::EngineError,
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
            tracing::error!("doctype engine database error: {err}");
            Error::InternalServerError
        }
    }
}

fn stores(ctx: &AppContext) -> Result<(crate::turso_db::TursoDb, crate::doctype::SharedRegistry)> {
    Ok((shared::turso_db(ctx)?, shared::registry(ctx)?))
}

async fn list_docs(
    State(ctx): State<AppContext>,
    auth: auth::JWT,
    Path(doctype): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Response> {
    let user = authz::user_context(&ctx, &auth).await?;
    let (db, registry) = stores(&ctx)?;
    let mut options = ListOptions::from_query(&query).map_err(engine_error)?;
    // Frappe's REST list returns every field unless the caller narrows it.
    if options.fields.is_empty() {
        options.fields = vec!["*".to_string()];
    }
    let (docs, total) = document_service::list(db.connection(), &registry, &doctype, &user, &options)
        .await
        .map_err(engine_error)?;
    format::json(json!({ "data": docs, "total": total }))
}

async fn get_doc(
    State(ctx): State<AppContext>,
    auth: auth::JWT,
    Path((doctype, name)): Path<(String, String)>,
) -> Result<Response> {
    let user = authz::user_context(&ctx, &auth).await?;
    let (db, registry) = stores(&ctx)?;
    let doc = document_service::get(db.connection(), &registry, &doctype, &name, &user)
        .await
        .map_err(engine_error)?;
    format::json(json!({ "data": doc }))
}

async fn create_doc(
    State(ctx): State<AppContext>,
    auth: auth::JWT,
    Path(doctype): Path<String>,
    Json(doc): Json<Document>,
) -> Result<Response> {
    let user = authz::user_context(&ctx, &auth).await?;
    let (db, registry) = stores(&ctx)?;
    let doc = document_service::create(db.connection(), &registry, &doctype, doc, &user)
        .await
        .map_err(engine_error)?;
    format::json(json!({ "data": doc }))
}

async fn update_doc(
    State(ctx): State<AppContext>,
    auth: auth::JWT,
    Path((doctype, name)): Path<(String, String)>,
    Json(doc): Json<Document>,
) -> Result<Response> {
    let user = authz::user_context(&ctx, &auth).await?;
    let (db, registry) = stores(&ctx)?;
    let doc = document_service::update(db.connection(), &registry, &doctype, &name, doc, &user)
        .await
        .map_err(engine_error)?;
    format::json(json!({ "data": doc }))
}

async fn delete_doc(
    State(ctx): State<AppContext>,
    auth: auth::JWT,
    Path((doctype, name)): Path<(String, String)>,
) -> Result<Response> {
    let user = authz::user_context(&ctx, &auth).await?;
    let (db, registry) = stores(&ctx)?;
    document_service::delete(db.connection(), &registry, &doctype, &name, &user)
        .await
        .map_err(engine_error)?;
    format::json(json!({ "data": { "name": name } }))
}

async fn submit_doc(
    State(ctx): State<AppContext>,
    auth: auth::JWT,
    Path((doctype, name)): Path<(String, String)>,
) -> Result<Response> {
    let user = authz::user_context(&ctx, &auth).await?;
    let (db, registry) = stores(&ctx)?;
    let doc = document_service::submit(db.connection(), &registry, &doctype, &name, &user)
        .await
        .map_err(engine_error)?;
    format::json(json!({ "data": doc }))
}

async fn cancel_doc(
    State(ctx): State<AppContext>,
    auth: auth::JWT,
    Path((doctype, name)): Path<(String, String)>,
) -> Result<Response> {
    let user = authz::user_context(&ctx, &auth).await?;
    let (db, registry) = stores(&ctx)?;
    let doc = document_service::cancel(db.connection(), &registry, &doctype, &name, &user)
        .await
        .map_err(engine_error)?;
    format::json(json!({ "data": doc }))
}

async fn amend_doc(
    State(ctx): State<AppContext>,
    auth: auth::JWT,
    Path((doctype, name)): Path<(String, String)>,
) -> Result<Response> {
    let user = authz::user_context(&ctx, &auth).await?;
    let (db, registry) = stores(&ctx)?;
    let doc = document_service::amend(db.connection(), &registry, &doctype, &name, &user)
        .await
        .map_err(engine_error)?;
    format::json(json!({ "data": doc }))
}

#[derive(Debug, Deserialize)]
struct RenameRequest {
    new_name: String,
}

async fn rename_doc(
    State(ctx): State<AppContext>,
    auth: auth::JWT,
    Path((doctype, name)): Path<(String, String)>,
    Json(body): Json<RenameRequest>,
) -> Result<Response> {
    let user = authz::user_context(&ctx, &auth).await?;
    let (db, registry) = stores(&ctx)?;
    let doc = document_service::rename(
        db.connection(),
        &registry,
        &doctype,
        &name,
        &body.new_name,
        &user,
    )
    .await
    .map_err(engine_error)?;
    format::json(json!({ "data": doc }))
}

async fn list_versions(
    State(ctx): State<AppContext>,
    auth: auth::JWT,
    Path((doctype, name)): Path<(String, String)>,
) -> Result<Response> {
    let user = authz::user_context(&ctx, &auth).await?;
    let (db, registry) = stores(&ctx)?;
    let versions = document_service::versions(db.connection(), &registry, &doctype, &name, &user)
        .await
        .map_err(engine_error)?;
    format::json(json!({ "data": versions }))
}

fn add_routes(routes: Routes) -> Routes {
    routes
        .add("/{doctype}", get(list_docs).post(create_doc))
        .add(
            "/{doctype}/{name}",
            get(get_doc).put(update_doc).patch(update_doc).delete(delete_doc),
        )
        .add("/{doctype}/{name}/submit", post(submit_doc))
        .add("/{doctype}/{name}/cancel", post(cancel_doc))
        .add("/{doctype}/{name}/amend", post(amend_doc))
        .add("/{doctype}/{name}/rename", post(rename_doc))
        .add("/{doctype}/{name}/versions", get(list_versions))
}

pub fn routes() -> Routes {
    add_routes(Routes::new().prefix("/api/resource"))
}

/// The embedded Desk calls the API under its own base path (`/admin/api`).
pub fn admin_routes() -> Routes {
    add_routes(Routes::new().prefix("/admin/api/resource"))
}
