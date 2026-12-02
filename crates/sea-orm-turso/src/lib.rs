//! # sea-orm-turso
//!
//! A [SeaORM](https://docs.rs/sea-orm) adapter for the embedded
//! [Turso](https://turso.tech) database.
//!
//! The adapter implements [`ConnectionTrait`](sea_orm::ConnectionTrait) and
//! [`TransactionTrait`](sea_orm::TransactionTrait), so [`TursoConnection`] can
//! be used anywhere SeaORM expects a connection, including entity queries.
//!
//! ## What this fork changes
//!
//! * A **connection pool** (default 8) instead of one global mutex, so MVCC
//!   transactions can actually run concurrently.
//! * `PRAGMA journal_mode = 'mvcc'` (falls back to WAL) and
//!   `BEGIN CONCURRENT` transactions, with plain `BEGIN IMMEDIATE` fallback.
//! * Transactions really commit: `commit`/`rollback` are implemented and
//!   dropped transactions are rolled back off the hot path.
//! * No more reopening the database file on every write (`persist()` removed);
//!   dirty pages are flushed to the WAL on commit.
//! * `query_one*` returns the first row (SQL semantics), not the last.
//! * Schema cache is quote-aware, survives table names with spaces, and is
//!   invalidated on DDL so runtime `ALTER TABLE` (DocType sync) works.
//!
//! ## Example
//!
//! ```rust,no_run
//! use sea_orm::{ConnectionTrait, Statement, DbBackend};
//! use sea_orm_turso::TursoConnection;
//!
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! let db = TursoConnection::connect("app.db").await?;
//! db.execute_unprepared("CREATE TABLE IF NOT EXISTS t (id INTEGER PRIMARY KEY)").await?;
//! let rows = db.query_all_raw(Statement::from_string(DbBackend::Sqlite, "SELECT * FROM t")).await?;
//! # let _ = rows;
//! # Ok(())
//! # }
//! ```

mod connection;
mod error;
mod row;

pub use connection::{ColumnType, TursoConnection, TursoTransaction};
pub use error::TursoError;

pub use turso;
pub use turso::{Builder, Database, Value as TursoValue};

/// Connect to a local Turso database with the default pool size.
pub async fn connect(path: &str) -> Result<TursoConnection, TursoError> {
    TursoConnection::connect(path).await
}

/// Connect to a shared in-memory Turso database (useful for tests).
pub async fn connect_memory() -> Result<TursoConnection, TursoError> {
    TursoConnection::connect_memory().await
}

/// Heuristic used by callers that retry a whole unit of work: MVCC write
/// conflicts surface as busy/snapshot/conflict errors from Turso.
pub fn is_retryable(err: &sea_orm::DbErr) -> bool {
    let msg = err.to_string().to_ascii_lowercase();
    [
        "conflict",
        "busy",
        "snapshot",
        "database is locked",
        "write-write",
    ]
    .iter()
    .any(|needle| msg.contains(needle))
}

#[cfg(test)]
mod tests {
    use super::*;
    use sea_orm::{ConnectionTrait, DbBackend, Statement};

    fn temp_db(name: &str) -> String {
        let dir = std::env::temp_dir().join("sea_orm_turso_tests");
        std::fs::create_dir_all(&dir).unwrap();
        dir.join(format!("{}_{}.db", name, std::process::id()))
            .to_string_lossy()
            .to_string()
    }

    #[tokio::test]
    async fn test_connect_memory() {
        let db = connect_memory().await.unwrap();
        db.execute_unprepared(
            "CREATE TABLE IF NOT EXISTS test (id INTEGER PRIMARY KEY, name TEXT)",
        )
        .await
        .unwrap();
        let rows = db
            .query_all_raw(Statement::from_string(
                DbBackend::Sqlite,
                "SELECT * FROM test",
            ))
            .await
            .unwrap();
        assert!(rows.is_empty());
    }

    #[tokio::test]
    async fn test_connect_file() {
        let path = temp_db("file");
        let _ = std::fs::remove_file(&path);
        let db = connect(&path).await.unwrap();
        db.execute_unprepared(
            "CREATE TABLE IF NOT EXISTS test (id INTEGER PRIMARY KEY, name TEXT)",
        )
        .await
        .unwrap();
        drop(db);
        let _ = std::fs::remove_file(&path);
    }
}
