use sea_orm::{
    ConnectionTrait, DbBackend, DbErr, Statement, TransactionSession, TransactionTrait, Value,
};
use sea_orm_turso::TursoConnection;

fn temp_path(name: &str) -> String {
    let dir = std::env::temp_dir().join("sea_orm_turso_tests");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{}_{}.db", name, std::process::id()));
    let _ = std::fs::remove_file(&path);
    path.to_string_lossy().to_string()
}

async fn count(db: &TursoConnection, table: &str) -> i64 {
    let row = db
        .query_one_raw(Statement::from_string(
            DbBackend::Sqlite,
            format!("SELECT COUNT(*) AS c FROM \"{table}\""),
        ))
        .await
        .unwrap()
        .expect("count row");
    row.try_get::<i64>("", "c").unwrap()
}

#[tokio::test]
async fn transaction_commits() {
    let db = TursoConnection::connect_memory().await.unwrap();
    db.execute_unprepared("CREATE TABLE t (id INTEGER PRIMARY KEY, v TEXT)")
        .await
        .unwrap();

    db.transaction(|tx| {
        Box::pin(async move {
            tx.execute_unprepared("INSERT INTO t (v) VALUES ('a')").await?;
            tx.execute_unprepared("INSERT INTO t (v) VALUES ('b')").await?;
            Ok::<_, DbErr>(())
        })
    })
    .await
    .unwrap();

    assert_eq!(count(&db, "t").await, 2);
}

#[tokio::test]
async fn transaction_rolls_back() {
    let db = TursoConnection::connect_memory().await.unwrap();
    db.execute_unprepared("CREATE TABLE t (id INTEGER PRIMARY KEY, v TEXT)")
        .await
        .unwrap();
    db.execute_unprepared("INSERT INTO t (v) VALUES ('keep')")
        .await
        .unwrap();

    let err = db
        .transaction(|tx| {
            Box::pin(async move {
                tx.execute_unprepared("INSERT INTO t (v) VALUES ('discard')")
                    .await?;
                Err::<(), _>(DbErr::Custom("boom".into()))
            })
        })
        .await;
    assert!(err.is_err());
    assert_eq!(count(&db, "t").await, 1);

    // Manual begin + rollback (the old adapter never committed begin()).
    let tx = db.begin().await.unwrap();
    tx.execute_unprepared("INSERT INTO t (v) VALUES ('manual')")
        .await
        .unwrap();
    tx.rollback().await.unwrap();
    assert_eq!(count(&db, "t").await, 1);
}

#[tokio::test]
async fn concurrent_mvcc_writers_do_not_lose_rows() {
    let path = temp_path("concurrent");
    let db = TursoConnection::connect_with_pool(&path, 8).await.unwrap();
    db.execute_unprepared("CREATE TABLE c (id INTEGER PRIMARY KEY AUTOINCREMENT, v INTEGER)")
        .await
        .unwrap();

    let mut handles = Vec::new();
    for i in 0..16i64 {
        let db = db.clone();
        handles.push(tokio::spawn(async move {
            for attempt in 0..40 {
                let result = db
                    .transaction(move |tx| {
                        Box::pin(async move {
                            tx.execute_raw(Statement::from_sql_and_values(
                                DbBackend::Sqlite,
                                "INSERT INTO c (v) VALUES (?)",
                                [Value::BigInt(Some(i))],
                            ))
                            .await?;
                            Ok::<_, DbErr>(())
                        })
                    })
                    .await;
                if result.is_ok() {
                    return;
                }
                assert!(attempt < 39, "writer {i} kept failing: {result:?}");
                tokio::task::yield_now().await;
            }
        }));
    }
    for handle in handles {
        handle.await.unwrap();
    }

    assert_eq!(count(&db, "c").await, 16);
    drop(db);
    let _ = std::fs::remove_file(&path);
}

#[tokio::test]
async fn query_one_returns_first_row_and_types_round_trip() {
    let db = TursoConnection::connect_memory().await.unwrap();
    db.execute_unprepared(
        "CREATE TABLE t (id INTEGER PRIMARY KEY, name TEXT, amount REAL, flag INTEGER, note TEXT)",
    )
    .await
    .unwrap();
    db.execute_raw(Statement::from_sql_and_values(
        DbBackend::Sqlite,
        "INSERT INTO t (name, amount, flag, note) VALUES (?, ?, ?, ?)",
        [
            Value::String(Some("first".into())),
            Value::Double(Some(12.5)),
            Value::Int(Some(1)),
            Value::String(None),
        ],
    ))
    .await
    .unwrap();
    db.execute_unprepared("INSERT INTO t (name, amount, flag) VALUES ('second', 1.5, 0)")
        .await
        .unwrap();

    let first = db
        .query_one_raw(Statement::from_string(
            DbBackend::Sqlite,
            "SELECT name, amount, flag, note FROM t ORDER BY id",
        ))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(first.try_get::<String>("", "name").unwrap(), "first");
    assert_eq!(first.try_get::<f64>("", "amount").unwrap(), 12.5);
    assert_eq!(first.try_get::<i64>("", "flag").unwrap(), 1);
    assert_eq!(first.try_get::<Option<String>>("", "note").unwrap(), None);
    assert_eq!(first.try_get::<Option<i64>>("", "flag").unwrap(), Some(1));
}

#[tokio::test]
async fn schema_cache_invalidates_after_alter_table() {
    let db = TursoConnection::connect_memory().await.unwrap();
    db.execute_unprepared("CREATE TABLE t (id INTEGER PRIMARY KEY, a TEXT)")
        .await
        .unwrap();
    db.execute_unprepared("INSERT INTO t (a) VALUES ('x')")
        .await
        .unwrap();
    let _ = db
        .query_all_raw(Statement::from_string(DbBackend::Sqlite, "SELECT * FROM t"))
        .await
        .unwrap();

    db.execute_unprepared("ALTER TABLE t ADD COLUMN b INTEGER")
        .await
        .unwrap();
    db.execute_unprepared("UPDATE t SET b = 7")
        .await
        .unwrap();

    let row = db
        .query_one_raw(Statement::from_string(
            DbBackend::Sqlite,
            "SELECT b FROM t",
        ))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(row.try_get::<i64>("", "b").unwrap(), 7);
}
