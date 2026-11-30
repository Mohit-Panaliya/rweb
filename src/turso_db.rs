use std::sync::Arc;
use async_trait::async_trait;
use sea_orm::{DatabaseConnection, DbBackend, DbErr, Statement};
use turso::{params_from_iter, Builder, Connection};

pub struct TursoDb {
    pub conn: Arc<tokio::sync::Mutex<Connection>>,
}

impl Clone for TursoDb {
    fn clone(&self) -> Self {
        Self { conn: self.conn.clone() }
    }
}

impl TursoDb {
    pub async fn connect(path: &str) -> Result<Self, DbErr> {
        let db = Builder::new_local(path).build().await.map_err(|e| DbErr::Custom(format!("turso build: {e}")))?;
        let conn = db.connect().map_err(|e| DbErr::Custom(format!("turso connect: {e}")))?;
        Ok(Self { conn: Arc::new(tokio::sync::Mutex::new(conn)) })
    }

    pub async fn execute(&self, sql: &str, params: Vec<turso::Value>) -> Result<u64, DbErr> {
        let conn = self.conn.lock().await;
        let p = params_from_iter(params);
        let affected = conn.execute(sql, p).await.map_err(|e| DbErr::Custom(format!("turso execute: {e}")))?;
        conn.cacheflush().map_err(|e| DbErr::Custom(format!("turso cacheflush: {e}")))?;
        Ok(affected)
    }

    pub async fn query(&self, sql: &str, params: Vec<turso::Value>) -> Result<Vec<turso::Row>, DbErr> {
        let conn = self.conn.lock().await;
        let p = params_from_iter(params);
        let mut rows = conn.query(sql, p).await.map_err(|e| DbErr::Custom(format!("turso query: {e}")))?;
        let mut out = Vec::new();
        while let Some(row) = rows.next().await.map_err(|e| DbErr::Custom(format!("turso row: {e}")))? {
            out.push(row);
        }
        Ok(out)
    }

    pub async fn last_insert_id(&self) -> i64 {
        let conn = self.conn.lock().await;
        let mut rows = conn.query("SELECT last_insert_rowid()", ()).await.unwrap();
        if let Some(row) = rows.next().await.unwrap() {
            if let Ok(turso::Value::Integer(id)) = row.get_value(0) {
                return id;
            }
        }
        0
    }
}

// Helper to get column value from a turso row
pub fn get_text(row: &turso::Row, idx: usize) -> Option<String> {
    row.get_value(idx).ok().and_then(|v| match v {
        turso::Value::Text(s) => Some(s),
        _ => None,
    })
}

pub fn get_int(row: &turso::Row, idx: usize) -> Option<i64> {
    row.get_value(idx).ok().and_then(|v| match v {
        turso::Value::Integer(i) => Some(i),
        _ => None,
    })
}