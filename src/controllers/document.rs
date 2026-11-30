use loco_rs::prelude::*;
use serde_json::json;
use crate::{doctype::Document, permissions, service, shared};

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/document")
        .add("/{doctype}", get(list).post(create))
        .add("/{doctype}/{id}", get(get_one).patch(update).put(update).delete(remove))
}

fn resolve(registry: &crate::doctype::SharedRegistry, name: &str) -> Result<crate::doctype::DocType> {
    registry.get(name).ok_or_else(|| loco_rs::Error::Message(format!("Unknown DocType '{name}'")))
}

async fn user_email_and_roles(ctx: &AppContext, auth: &auth::JWT) -> (String, Vec<String>) {
    let email = match crate::models::users::Model::find_by_pid(&ctx.db, &auth.claims.pid).await {
        Ok(u) => u.email,
        Err(_) => String::new(),
    };
    (email, vec!["Administrator".to_string(), "All".to_string()])
}

fn parse_id(raw: &str) -> Result<i64> {
    raw.parse::<i64>().map_err(|_| loco_rs::Error::BadRequest("id must be an integer".into()))
}

async fn list(auth: auth::JWT, State(ctx): State<AppContext>, Path(doctype): Path<String>) -> Result<Response> {
    let dt = resolve(&shared::registry(&ctx)?, &doctype)?;
    let db = shared::turso_db(&ctx)?;
    let docs = service::list(&db, &dt, 100, 0).await.map_err(|e| loco_rs::Error::Message(format!("list failed: {e}")))?;
    format::json(json!({"doctype": doctype, "data": docs}))
}

async fn create(auth: auth::JWT, State(ctx): State<AppContext>, Path(doctype): Path<String>, Json(doc): Json<Document>) -> Result<Response> {
    let dt = resolve(&shared::registry(&ctx)?, &doctype)?;
    let db = shared::turso_db(&ctx)?;
    match service::create(&db, &dt, doc).await {
        Ok(doc) => format::json(doc),
        Err(msg) => bad_request(msg),
    }
}

async fn get_one(auth: auth::JWT, State(ctx): State<AppContext>, Path((doctype, id)): Path<(String, String)>) -> Result<Response> {
    let dt = resolve(&shared::registry(&ctx)?, &doctype)?;
    let db = shared::turso_db(&ctx)?;
    match service::get(&db, &dt, parse_id(&id)?).await.map_err(|e| loco_rs::Error::Message(format!("read failed: {e}")))? {
        Some(doc) => format::json(doc),
        None => not_found(),
    }
}

async fn update(auth: auth::JWT, State(ctx): State<AppContext>, Path((doctype, id)): Path<(String, String)>, Json(patch): Json<Document>) -> Result<Response> {
    let dt = resolve(&shared::registry(&ctx)?, &doctype)?;
    let db = shared::turso_db(&ctx)?;
    match service::update(&db, &dt, parse_id(&id)?, patch).await {
        Ok(Some(doc)) => format::json(doc),
        Ok(None) => not_found(),
        Err(msg) => bad_request(msg),
    }
}

async fn remove(auth: auth::JWT, State(ctx): State<AppContext>, Path((doctype, id)): Path<(String, String)>) -> Result<Response> {
    let dt = resolve(&shared::registry(&ctx)?, &doctype)?;
    let db = shared::turso_db(&ctx)?;
    let deleted = service::delete(&db, &dt, parse_id(&id)?).await.map_err(|e| loco_rs::Error::Message(format!("delete failed: {e}")))?;
    if deleted { format::json(json!({"deleted": parse_id(&id)?})) } else { not_found() }
}