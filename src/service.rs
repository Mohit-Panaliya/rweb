use sea_orm::DatabaseConnection;
use serde_json::{json, Value};
use crate::doctype::{DocType, Document, FieldType, table_name, quote_ident};
use crate::turso_db;

pub fn sql_value(value: &Value) -> turso::Value {
    match value {
        Value::Null => turso::Value::Null,
        Value::Bool(b) => turso::Value::Integer(if *b { 1 } else { 0 }),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() { turso::Value::Integer(i) }
            else { turso::Value::Text(n.to_string()) }
        }
        Value::String(s) => turso::Value::Text(s.clone()),
        other => turso::Value::Text(other.to_string()),
    }
}

fn coerce(field: &crate::doctype::Field, value: Value) -> Result<Value, String> {
    match field.fieldtype {
        FieldType::Int | FieldType::Checkbox => match value {
            Value::Number(n) => Ok(Value::Number(n)),
            Value::String(s) => s.trim().parse::<i64>().map(|v| json!(v)).map_err(|_| format!("Field '{}' must be integer", field.fieldname)),
            Value::Bool(b) => Ok(json!(if b { 1 } else { 0 })),
            Value::Null => Ok(Value::Null),
            _ => Err(format!("Field '{}' must be integer", field.fieldname)),
        },
        FieldType::Float | FieldType::Decimal => match value {
            Value::Number(n) => Ok(Value::String(n.to_string())),
            Value::String(s) => { let _: f64 = s.trim().parse().map_err(|_| format!("Field '{}' must be number", field.fieldname))?; Ok(Value::String(s.trim().to_string())) }
            Value::Null => Ok(Value::Null),
            _ => Err(format!("Field '{}' must be number", field.fieldname)),
        },
        FieldType::Table => match value {
            Value::Array(arr) => Ok(Value::String(serde_json::to_string(&arr).unwrap_or_default())),
            Value::String(s) => { if s.trim().is_empty() { Ok(Value::String("[]".into())) } else { let _: Vec<Value> = serde_json::from_str(&s).map_err(|_| format!("Field '{}' must be array", field.fieldname))?; Ok(Value::String(s)) } }
            Value::Null => Ok(Value::String("[]".into())),
            _ => Err(format!("Field '{}' must be array", field.fieldname)),
        },
        _ => Ok(value),
    }
}

pub fn validate(dt: &DocType, input: &Document, partial: bool) -> Result<Document, String> {
    let mut out = Document::new();
    for (key, _) in input.iter() {
        if key == "name" || key == "id" || key == "created_at" || key == "updated_at" || key == "deleted" { continue; }
        if dt.fields.iter().all(|f| f.fieldname != *key) { return Err(format!("Unknown field '{}' for DocType '{}'", key, dt.name)); }
    }
    for field in dt.data_fields() {
        let provided = input.get(&field.fieldname);
        if !partial && !field.reqd && provided.is_none() {
            if let Some(default) = dt.json_default(field) { out.insert(field.fieldname.clone(), coerce(field, default)?); }
            continue;
        }
        match provided {
            Some(v) => { out.insert(field.fieldname.clone(), coerce(field, v.clone())?); }
            None if field.reqd && !partial => { return Err(format!("Field '{}' is required", field.fieldname)); }
            None => {}
        }
    }
    if let Some(v) = input.get("name") { out.insert("name".into(), v.clone()); }
    else {
        use std::time::{SystemTime, UNIX_EPOCH};
        let ts = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
        out.insert("name".into(), Value::String(format!("{:x}", ts)[..12].to_string()));
    }
    Ok(out)
}

pub async fn get(db: &turso_db::TursoDb, dt: &DocType, id: i64) -> Result<Option<Document>, String> {
    let db = db;
    let mut cols_vec = vec!["id".to_string(), "name".to_string()];
    cols_vec.extend(dt.data_fields().into_iter().map(|f| f.fieldname.clone()));
    cols_vec.extend(["deleted".into(), "created_at".into(), "updated_at".into()]);
    let cols = cols_vec.join(", ");
    let sql = format!("SELECT {} FROM {} WHERE id = ? AND deleted = 0 LIMIT 1", cols, quote_ident(&table_name(&dt.name)));
    let rows = db.query(&sql, vec![turso::Value::Integer(id)]).await.map_err(|e| e.to_string())?;
    Ok(rows.first().map(|row| {
        let mut doc = Document::new();
        if let Some(id) = turso_db::get_int(row, 0) { doc.insert("id".into(), Value::Number(id.into())); }
        if let Some(name) = turso_db::get_text(row, 1) { if !name.is_empty() { doc.insert("name".into(), Value::String(name)); } }
        for (i, field) in dt.data_fields().iter().enumerate() {
            let idx = i + 2;
            let value = match field.fieldtype {
                FieldType::Checkbox | FieldType::Int => {
                    if let Some(v) = turso_db::get_int(row, idx) { json!(v) } else { Value::Null }
                }
                FieldType::Table => {
                    if let Some(v) = turso_db::get_text(row, idx) {
                        if !v.trim().is_empty() { serde_json::from_str(&v).unwrap_or(Value::String(v)) } else { Value::Array(vec![]) }
                    } else { Value::Null }
                }
                _ => {
                    if let Some(v) = turso_db::get_text(row, idx) { Value::String(v) } else { Value::Null }
                }
            };
            if value != Value::Null { doc.insert(field.fieldname.clone(), value); }
        }
        if let Some(d) = turso_db::get_int(row, dt.data_fields().len() + 2) { doc.insert("deleted".into(), json!(d)); }
        if let Some(c) = turso_db::get_text(row, dt.data_fields().len() + 3) { if !c.is_empty() { doc.insert("created_at".into(), Value::String(c)); } }
        if let Some(u) = turso_db::get_text(row, dt.data_fields().len() + 4) { if !u.is_empty() { doc.insert("updated_at".into(), Value::String(u)); } }
        doc
    }))
}

pub async fn list(db: &turso_db::TursoDb, dt: &DocType, limit: u64, offset: u64) -> Result<Vec<Document>, String> {
    let mut cols_vec = vec!["id".to_string(), "name".to_string()];
    cols_vec.extend(dt.data_fields().into_iter().map(|f| f.fieldname.clone()));
    cols_vec.extend(["deleted".into(), "created_at".into(), "updated_at".into()]);
    let cols = cols_vec.join(", ");
    let sql = format!("SELECT {} FROM {} WHERE deleted = 0 ORDER BY id DESC LIMIT ? OFFSET ?", cols, quote_ident(&table_name(&dt.name)));
    let rows = db.query(&sql, vec![turso::Value::Integer(limit as i64), turso::Value::Integer(offset as i64)]).await.map_err(|e| e.to_string())?;
    Ok(rows.iter().map(|row| {
        let mut doc = Document::new();
        if let Some(id) = turso_db::get_int(row, 0) { doc.insert("id".into(), Value::Number(id.into())); }
        if let Some(name) = turso_db::get_text(row, 1) { if !name.is_empty() { doc.insert("name".into(), Value::String(name)); } }
        for (i, field) in dt.data_fields().iter().enumerate() {
            let idx = i + 2;
            let value = match field.fieldtype {
                FieldType::Checkbox | FieldType::Int => { if let Some(v) = turso_db::get_int(row, idx) { json!(v) } else { Value::Null } }
                _ => { if let Some(v) = turso_db::get_text(row, idx) { Value::String(v) } else { Value::Null } }
            };
            if value != Value::Null { doc.insert(field.fieldname.clone(), value); }
        }
        if let Some(c) = turso_db::get_text(row, dt.data_fields().len() + 2) { if !c.is_empty() { doc.insert("created_at".into(), Value::String(c)); } }
        if let Some(u) = turso_db::get_text(row, dt.data_fields().len() + 3) { if !u.is_empty() { doc.insert("updated_at".into(), Value::String(u)); } }
        doc
    }).collect())
}

pub async fn create(db: &turso_db::TursoDb, dt: &DocType, input: Document) -> Result<Document, String> {
    let doc = validate(dt, &input, false)?;
    let mut cols = Vec::new();
    let mut placeholders = Vec::new();
    let mut values = Vec::new();
    if let Some(v) = doc.get("name") {
        cols.push("name".to_string()); placeholders.push("?".to_string()); values.push(sql_value(v));
    }
    for field in dt.data_fields() {
        if field.fieldname == "name" { continue; }
        if let Some(v) = doc.get(&field.fieldname) {
            cols.push(field.fieldname.clone()); placeholders.push("?".to_string()); values.push(sql_value(v));
        }
    }
    let now = chrono::Utc::now().to_rfc3339();
    cols.push("created_at".to_string()); cols.push("updated_at".to_string());
    placeholders.push("?".to_string()); placeholders.push("?".to_string());
    values.push(turso::Value::Text(now.clone())); values.push(turso::Value::Text(now));
    let sql = format!("INSERT INTO {} ({}) VALUES ({})", quote_ident(&table_name(&dt.name)), cols.join(", "), placeholders.join(", "));
    db.execute(&sql, values).await.map_err(|e| format!("insert failed: {e}"))?;
    let id = db.last_insert_id().await;
    get(db, dt, id).await.map_err(|e| format!("read-back failed: {e}"))?.ok_or_else(|| "insert succeeded but read-back found nothing".to_string())
}

pub async fn update(db: &turso_db::TursoDb, dt: &DocType, id: i64, input: Document) -> Result<Option<Document>, String> {
    let existing = get(db, dt, id).await.map_err(|e| format!("read failed: {e}"))?.ok_or_else(|| format!("{} {id} not found", dt.name))?;
    let patch = validate(dt, &input, true)?;
    let mut merged = existing.clone();
    for (k, v) in patch.iter() { merged.insert(k.clone(), v.clone()); }
    let mut assignments = Vec::new();
    let mut values = Vec::new();
    if input.contains_key("name") {
        assignments.push("name = ?".into());
        values.push(sql_value(merged.get("name").unwrap_or(&Value::Null)));
    }
    for field in dt.data_fields() {
        if field.fieldname == "name" { continue; }
        if input.contains_key(&field.fieldname) {
            assignments.push(format!("{} = ?", quote_ident(&field.fieldname)));
            values.push(sql_value(merged.get(&field.fieldname).unwrap_or(&Value::Null)));
        }
    }
    assignments.push("updated_at = ?".into());
    values.push(turso::Value::Text(chrono::Utc::now().to_rfc3339()));
    values.push(turso::Value::Integer(id));
    let sql = format!("UPDATE {} SET {} WHERE id = ?", quote_ident(&table_name(&dt.name)), assignments.join(", "));
    db.execute(&sql, values).await.map_err(|e| format!("update failed: {e}"))?;
    get(db, dt, id).await.map_err(|e| format!("read-back failed: {e}"))
}

pub async fn delete(db: &turso_db::TursoDb, dt: &DocType, id: i64) -> Result<bool, String> {
    let affected = db.execute(&format!("UPDATE {} SET deleted = 1, updated_at = ? WHERE id = ? AND deleted = 0", quote_ident(&table_name(&dt.name))), vec![turso::Value::Text(chrono::Utc::now().to_rfc3339()), turso::Value::Integer(id)]).await.map_err(|e| e.to_string())?;
    Ok(affected > 0)
}

pub async fn get_trashed(db: &turso_db::TursoDb, dt: &DocType, limit: u64, offset: u64) -> Result<Vec<Document>, String> {
    let mut cols_vec = vec!["id".to_string(), "name".to_string()];
    cols_vec.extend(dt.data_fields().into_iter().map(|f| f.fieldname.clone()));
    cols_vec.extend(["deleted".into(), "created_at".into(), "updated_at".into()]);
    let cols = cols_vec.join(", ");
    let sql = format!("SELECT {} FROM {} WHERE deleted = 1 ORDER BY id DESC LIMIT ? OFFSET ?", cols, quote_ident(&table_name(&dt.name)));
    let rows = db.query(&sql, vec![turso::Value::Integer(limit as i64), turso::Value::Integer(offset as i64)]).await.map_err(|e| e.to_string())?;
    Ok(rows.iter().map(|row| {
        let mut doc = Document::new();
        if let Some(id) = turso_db::get_int(row, 0) { doc.insert("id".into(), Value::Number(id.into())); }
        if let Some(name) = turso_db::get_text(row, 1) { if !name.is_empty() { doc.insert("name".into(), Value::String(name)); } }
        for (i, field) in dt.data_fields().iter().enumerate() {
            let idx = i + 2;
            let value = match field.fieldtype {
                FieldType::Checkbox | FieldType::Int => { if let Some(v) = turso_db::get_int(row, idx) { json!(v) } else { Value::Null } }
                _ => { if let Some(v) = turso_db::get_text(row, idx) { Value::String(v) } else { Value::Null } }
            };
            if value != Value::Null { doc.insert(field.fieldname.clone(), value); }
        }
        if let Some(c) = turso_db::get_text(row, dt.data_fields().len() + 2) { if !c.is_empty() { doc.insert("created_at".into(), Value::String(c)); } }
        if let Some(u) = turso_db::get_text(row, dt.data_fields().len() + 3) { if !u.is_empty() { doc.insert("updated_at".into(), Value::String(u)); } }
        doc
    }).collect())
}

pub async fn get_versions(_db: &turso_db::TursoDb, _doctype: &str, _docname: &str) -> Result<Vec<Value>, String> {
    Ok(vec![])
}

pub async fn restore(db: &turso_db::TursoDb, dt: &DocType, id: i64) -> Result<bool, String> {
    let affected = db.execute(&format!("UPDATE {} SET deleted = 0, updated_at = ? WHERE id = ? AND deleted = 1", quote_ident(&table_name(&dt.name))), vec![turso::Value::Text(chrono::Utc::now().to_rfc3339()), turso::Value::Integer(id)]).await.map_err(|e| e.to_string())?;
    Ok(affected > 0)
}

pub async fn permanent_delete(db: &turso_db::TursoDb, dt: &DocType, id: i64) -> Result<bool, String> {
    let affected = db.execute(&format!("DELETE FROM {} WHERE id = ?", quote_ident(&table_name(&dt.name))), vec![turso::Value::Integer(id)]).await.map_err(|e| e.to_string())?;
    Ok(affected > 0)
}