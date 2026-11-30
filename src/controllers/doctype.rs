use loco_rs::prelude::*;
use serde_json::json;
use crate::{doctype::DocType, permissions, service, shared};

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/doctype")
        .add("/", get(list).post(save))
        .add("/{name}", get(get_one).delete(remove))
}

async fn user_email_and_roles(ctx: &AppContext, auth: &auth::JWT) -> (String, Vec<String>) {
    let email = match crate::models::users::Model::find_by_pid(&ctx.db, &auth.claims.pid).await {
        Ok(u) => u.email,
        Err(_) => String::new(),
    };
    (email, vec!["Administrator".to_string(), "All".to_string()])
}

async fn list(auth: auth::JWT, State(ctx): State<AppContext>) -> Result<Response> {
    let registry = shared::registry(&ctx)?;
    let mut out = Vec::new();
    for dt in registry.list() {
        out.push(dt.as_json());
    }
    format::json(out)
}

async fn get_one(_auth: auth::JWT, State(ctx): State<AppContext>, Path(name): Path<String>) -> Result<Response> {
    let registry = shared::registry(&ctx)?;
    match registry.get(&name) {
        Some(dt) => format::json(dt.as_json()),
        None => not_found(),
    }
}

async fn save(auth: auth::JWT, State(ctx): State<AppContext>, Json(mut dt): Json<DocType>) -> Result<Response> {
    if let Err(msg) = dt.validate() { return bad_request(msg); }
    let db = shared::turso_db(&ctx)?;
    dt.save(&db).await.map_err(|e| loco_rs::Error::Message(format!("save doctype: {e}")))?;
    shared::registry(&ctx)?.insert(dt.clone());
    format::json(json!({"name": dt.name, "table": crate::doctype::table_name(&dt.name), "fields": dt.fields.len()}))
}

async fn remove(auth: auth::JWT, State(ctx): State<AppContext>, Path(name): Path<String>) -> Result<Response> {
    let registry = shared::registry(&ctx)?;
    let _dt = match registry.get(&name) { Some(d) => d, None => return not_found() };
    let db = shared::turso_db(&ctx)?;
    db.execute(&format!("DELETE FROM \"_doctypes\" WHERE \"name\" = ?"), vec![turso::Value::Text(name.clone())]).await.map_err(|e| loco_rs::Error::Message(format!("delete doctype: {e}")))?;
    shared::registry(&ctx)?.types.write().unwrap().remove(&name);
    format::json(json!({"deleted": name}))
}