use std::path::{Path, PathBuf};

use loco_rs::prelude::*;
use sea_orm::ConnectionTrait;

use crate::{shared, turso_db::TursoDb};

const SIDECARS: [&str; 3] = ["-wal", "-log", "-shm"];

fn db(app_context: &AppContext) -> Result<TursoDb> {
    shared::turso_db(app_context)
}

fn human(bytes: u64) -> String {
    match bytes {
        b if b >= 1024 * 1024 => format!("{:.1} MB", b as f64 / (1024.0 * 1024.0)),
        b if b >= 1024 => format!("{:.1} KB", b as f64 / 1024.0),
        b => format!("{b} B"),
    }
}

pub struct DbBackup;
#[async_trait]
impl Task for DbBackup {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "db:backup".to_string(),
            detail: "Flush the Turso database and copy it (plus MVCC sidecar files) to a snapshot path. Run the server against the snapshot to restore. Refuses to overwrite an existing file.\nUsage:\ncargo run task db:backup to:backups/2026-12-01.db".to_string(),
        }
    }

    async fn run(&self, app_context: &AppContext, vars: &task::Vars) -> Result<()> {
        let to = vars
            .cli_arg("to")
            .map_err(|_| Error::string("to is mandatory (e.g. to:backups/snapshot.db)"))?;
        let db = db(app_context)?;
        let src = db.path();
        if src == ":memory:" {
            return Err(Error::string("cannot back up an in-memory database"));
        }
        let src_path = Path::new(&src);
        if !src_path.is_file() {
            return Err(Error::string(&format!("database file '{src}' not found")));
        }

        let dest = PathBuf::from(&to);
        if dest.exists() {
            return Err(Error::string(&format!(
                "refusing to overwrite existing '{}'",
                dest.display()
            )));
        }
        if let Some(parent) = dest.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }

        // Flushes dirty pages so the main file is self-consistent; sidecars
        // are copied as well in case committed MVCC data still lives there.
        db.cacheflush()
            .await
            .map_err(|err| Error::string(&format!("cacheflush failed: {err}")))?;
        std::fs::copy(src_path, &dest)?;
        let mut total = std::fs::metadata(&dest)?.len();
        println!("backup: {} ({})", dest.display(), human(total));

        let src_str = src_path.to_string_lossy();
        let dest_str = dest.to_string_lossy();
        for suffix in SIDECARS {
            let from = PathBuf::from(format!("{src_str}{suffix}"));
            if !from.is_file() {
                continue;
            }
            let too = PathBuf::from(format!("{dest_str}{suffix}"));
            std::fs::copy(&from, &too)?;
            let size = std::fs::metadata(&too)?.len();
            total += size;
            println!("backup: {} ({})", too.display(), human(size));
        }
        println!(
            "backup: done, {} in total. Point RWEB_DB at '{}' to restore.",
            human(total),
            dest.display()
        );
        Ok(())
    }
}

pub struct DbCheckpoint;
#[async_trait]
impl Task for DbCheckpoint {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "db:checkpoint".to_string(),
            detail: "Flush dirty pages to the database file and try to truncate the WAL.\nUsage:\ncargo run task db:checkpoint".to_string(),
        }
    }

    async fn run(&self, app_context: &AppContext, _vars: &task::Vars) -> Result<()> {
        let db = db(app_context)?;
        let mode = db
            .connection()
            .journal_mode()
            .await
            .map_err(|err| Error::string(&format!("journal_mode failed: {err}")))?;
        println!("checkpoint: journal_mode is {mode}");
        db.cacheflush()
            .await
            .map_err(|err| Error::string(&format!("cacheflush failed: {err}")))?;
        println!("checkpoint: dirty pages flushed");
        match db.connection().execute_unprepared("PRAGMA wal_checkpoint(TRUNCATE)").await {
            Ok(_) => println!("checkpoint: WAL truncated"),
            Err(err) => println!("checkpoint: WAL truncation skipped ({err})"),
        }
        Ok(())
    }
}

pub struct DbVacuum;
#[async_trait]
impl Task for DbVacuum {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "db:vacuum".to_string(),
            detail: "Rebuild the database file to reclaim free pages (VACUUM). Restart the server afterwards.\nUsage:\ncargo run task db:vacuum".to_string(),
        }
    }

    async fn run(&self, app_context: &AppContext, _vars: &task::Vars) -> Result<()> {
        if std::env::var("RWEB_DB_EXPERIMENTAL_VACUUM").as_deref() != Ok("1") {
            return Err(Error::string(
                "VACUUM is an experimental Turso feature; rerun with RWEB_DB_EXPERIMENTAL_VACUUM=1",
            ));
        }
        let db = db(app_context)?;
        let path = db.path();
        let before = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        db.connection()
            .execute_unprepared("VACUUM")
            .await
            .map_err(|err| {
                Error::string(&format!(
                    "VACUUM failed ({err}); stop the server first, or take a db:backup and restore into a fresh file"
                ))
            })?;
        db.cacheflush()
            .await
            .map_err(|err| Error::string(&format!("cacheflush failed: {err}")))?;
        let after = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        println!(
            "vacuum: {path} {} -> {} (restart the server to pick up the rebuild)",
            human(before),
            human(after)
        );
        Ok(())
    }
}
