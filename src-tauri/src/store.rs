//! SQLite persistence: connection, ordered migrations, backup and restore.

use rusqlite::Connection;
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};

/// Ordered migrations. The schema version is the number of entries applied. Until the
/// application is distributed an entry may be edited in place, and existing local and test
/// data is then converted by a one-off script; from distribution on, a shipped entry is
/// never edited and a change is a new entry.
pub const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/001_core.sql"),
    include_str!("../migrations/002_memory.sql"),
    include_str!("../migrations/003_tasks_time.sql"),
    include_str!("../migrations/004_planning_shortcuts.sql"),
    include_str!("../migrations/005_personal.sql"),
    include_str!("../migrations/006_chat_modes.sql"),
    include_str!("../migrations/007_automations.sql"),
    include_str!("../migrations/008_history.sql"),
    include_str!("../migrations/009_profile_due.sql"),
];

pub fn open(path: &Path) -> Result<Connection, String> {
    let conn = Connection::open(path).map_err(|e| format!("cannot open database: {e}"))?;
    configure(&conn)?;
    migrate(&conn, MIGRATIONS)?;
    Ok(conn)
}

#[cfg(test)]
pub fn open_in_memory() -> Connection {
    let conn = Connection::open_in_memory().expect("in-memory database");
    configure(&conn).expect("configure");
    migrate(&conn, MIGRATIONS).expect("migrate");
    conn
}

fn configure(conn: &Connection) -> Result<(), String> {
    conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON; PRAGMA busy_timeout=5000;")
        .map_err(|e| format!("cannot configure database: {e}"))
}

pub fn schema_version(conn: &Connection) -> i64 {
    conn.query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap_or(0)
}

/// Applies every migration after the stored version, each in its own transaction.
pub fn migrate(conn: &Connection, migrations: &[&str]) -> Result<(), String> {
    let current = schema_version(conn) as usize;
    if current > migrations.len() {
        return Err(format!(
            "database schema {current} is newer than this build supports ({})",
            migrations.len()
        ));
    }
    for (i, sql) in migrations.iter().enumerate().skip(current) {
        let script = format!("BEGIN;\n{sql}\nPRAGMA user_version = {};\nCOMMIT;", i + 1);
        if let Err(e) = conn.execute_batch(&script) {
            let _ = conn.execute_batch("ROLLBACK;");
            return Err(format!("migration {} failed: {e}", i + 1));
        }
    }
    Ok(())
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    if !from.exists() {
        return Ok(());
    }
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

/// Checks that a file is a readable database this build can open and returns its summary.
pub fn verify_database(path: &Path) -> Result<Value, String> {
    let conn = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|e| format!("cannot open backup: {e}"))?;
    let check: String = conn
        .query_row("PRAGMA integrity_check", [], |r| r.get(0))
        .map_err(|e| format!("integrity check failed: {e}"))?;
    if check != "ok" {
        return Err(format!("integrity check reported: {check}"));
    }
    let version = schema_version(&conn);
    if version as usize > MIGRATIONS.len() {
        return Err("backup was made by a newer version of the application".into());
    }
    let count = |table: &str| -> i64 {
        conn.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
            .unwrap_or(0)
    };
    Ok(json!({
        "schema_version": version,
        "threads": count("threads"),
        "messages": count("messages"),
        "settings": count("settings"),
    }))
}

/// The look (theme.rs), which the shared library keeps beside the database.
const APPEARANCE: &str = "appearance.toml";

/// Writes a consistent copy of the profile's database, character folder and look into `dest`, then
/// verifies the copy by opening it. Credentials are not part of a backup.
pub fn backup(conn: &Connection, profile_dir: &Path, dest: &Path) -> Result<Value, String> {
    fs::create_dir_all(dest).map_err(|e| format!("cannot create {}: {e}", dest.display()))?;
    let db_copy = dest.join("franziska.db");
    if db_copy.exists() {
        return Err(format!("{} already holds a backup", dest.display()));
    }
    conn.execute("VACUUM INTO ?1", [db_copy.to_string_lossy().as_ref()])
        .map_err(|e| format!("backup failed: {e}"))?;
    copy_dir(&profile_dir.join("characters"), &dest.join("characters"))
        .map_err(|e| format!("cannot copy character folder: {e}"))?;
    // Absent until the look is changed for the first time.
    let look = profile_dir.join(APPEARANCE);
    if look.exists() {
        fs::copy(&look, dest.join(APPEARANCE))
            .map_err(|e| format!("cannot copy the appearance: {e}"))?;
    }
    let summary = verify_database(&db_copy)?;
    let manifest = json!({
        "created_at": chrono::Utc::now().to_rfc3339(),
        "app_version": env!("CARGO_PKG_VERSION"),
        "summary": summary,
        "covers": ["database (settings, conversations and all records)", "character folder", "appearance"],
        "excludes": ["credentials", "downloaded speech models", "appearance and model presets shared with other applications"],
    });
    fs::write(
        dest.join("manifest.json"),
        serde_json::to_vec_pretty(&manifest).unwrap(),
    )
    .map_err(|e| format!("cannot write manifest: {e}"))?;
    Ok(manifest)
}

const PENDING_RESTORE: &str = "restore-pending.json";

/// Records that `backup_dir` is to be restored at the next start. Nothing is replaced now.
pub fn stage_restore(profile_dir: &Path, backup_dir: &Path) -> Result<Value, String> {
    let summary = verify_database(&backup_dir.join("franziska.db"))?;
    let pending = json!({ "source": backup_dir.to_string_lossy() });
    fs::write(profile_dir.join(PENDING_RESTORE), pending.to_string())
        .map_err(|e| format!("cannot stage restore: {e}"))?;
    Ok(summary)
}

/// Runs before the database is opened. Replaces the database, character folder and look with the
/// staged backup, keeping the replaced database beside it. Returns the kept file on a restore.
pub fn apply_pending_restore(profile_dir: &Path) -> Result<Option<PathBuf>, String> {
    let marker = profile_dir.join(PENDING_RESTORE);
    if !marker.exists() {
        return Ok(None);
    }
    let text = fs::read_to_string(&marker).map_err(|e| e.to_string())?;
    let _ = fs::remove_file(&marker);
    let pending: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let source = PathBuf::from(pending["source"].as_str().unwrap_or_default());
    let source_db = source.join("franziska.db");
    verify_database(&source_db)?;

    let db = profile_dir.join("franziska.db");
    let stamp = chrono::Utc::now().format("%Y%m%d-%H%M%S");
    let kept = profile_dir.join(format!("franziska.before-restore-{stamp}.db"));
    if db.exists() {
        // Fold the write-ahead log into the file so the kept copy is complete.
        if let Ok(conn) = Connection::open(&db) {
            let _ = conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");
        }
        fs::rename(&db, &kept).map_err(|e| format!("cannot set aside current database: {e}"))?;
        let _ = fs::remove_file(profile_dir.join("franziska.db-wal"));
        let _ = fs::remove_file(profile_dir.join("franziska.db-shm"));
    }
    fs::copy(&source_db, &db).map_err(|e| format!("cannot copy backup: {e}"))?;
    let characters = profile_dir.join("characters");
    if source.join("characters").exists() {
        let _ = fs::remove_dir_all(&characters);
        copy_dir(&source.join("characters"), &characters).map_err(|e| e.to_string())?;
    }
    if source.join(APPEARANCE).exists() {
        fs::copy(source.join(APPEARANCE), profile_dir.join(APPEARANCE))
            .map_err(|e| format!("cannot copy the appearance: {e}"))?;
    }
    Ok(Some(kept))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_from_empty() {
        let conn = open_in_memory();
        assert_eq!(schema_version(&conn) as usize, MIGRATIONS.len());
        conn.execute(
            "INSERT INTO settings(key, value, updated_at) VALUES ('a', '1', 'now')",
            [],
        )
        .unwrap();
    }

    #[test]
    fn migrates_from_each_previous_schema_keeping_data() {
        for stop in 1..MIGRATIONS.len() {
            let conn = Connection::open_in_memory().unwrap();
            migrate(&conn, &MIGRATIONS[..stop]).unwrap();
            conn.execute(
                "INSERT INTO settings(key, value, updated_at) VALUES ('kept', '1', 'now')",
                [],
            )
            .unwrap();
            migrate(&conn, MIGRATIONS).unwrap();
            assert_eq!(schema_version(&conn) as usize, MIGRATIONS.len());
            let n: i64 = conn
                .query_row("SELECT count(*) FROM settings WHERE key='kept'", [], |r| {
                    r.get(0)
                })
                .unwrap();
            assert_eq!(n, 1);
        }
    }

    #[test]
    fn failed_migration_changes_nothing() {
        let conn = Connection::open_in_memory().unwrap();
        let bad = ["CREATE TABLE a(x); CREATE TABLE a(x);"];
        assert!(migrate(&conn, &bad).is_err());
        assert_eq!(schema_version(&conn), 0);
        let n: i64 = conn
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE name='a'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(n, 0);
    }

    #[test]
    fn backup_then_restore_recovers_records() {
        let profile = tempfile::tempdir().unwrap();
        let dest = tempfile::tempdir().unwrap();
        let db = profile.path().join("franziska.db");
        {
            let conn = open(&db).unwrap();
            conn.execute(
                "INSERT INTO threads(id,title,created_at,updated_at) VALUES ('t1','Kept','n','n')",
                [],
            )
            .unwrap();
            fs::create_dir_all(profile.path().join("characters/mine")).unwrap();
            fs::write(profile.path().join("characters/mine/idle.png"), b"x").unwrap();
            fs::write(profile.path().join(APPEARANCE), "mode = \"light\"").unwrap();
            let target = dest.path().join("b1");
            let manifest = backup(&conn, profile.path(), &target).unwrap();
            assert_eq!(manifest["summary"]["threads"], 1);
            // Change state after the backup.
            conn.execute("DELETE FROM threads", []).unwrap();
            fs::write(profile.path().join(APPEARANCE), "mode = \"dark\"").unwrap();
            stage_restore(profile.path(), &target).unwrap();
        }
        let kept = apply_pending_restore(profile.path()).unwrap();
        assert!(kept.is_some_and(|p| p.exists()));
        let conn = open(&db).unwrap();
        let title: String = conn
            .query_row("SELECT title FROM threads WHERE id='t1'", [], |r| r.get(0))
            .unwrap();
        assert_eq!(title, "Kept");
        assert!(profile.path().join("characters/mine/idle.png").exists());
        let look = fs::read_to_string(profile.path().join(APPEARANCE)).unwrap();
        assert_eq!(look, "mode = \"light\"");
        // The marker is consumed: a second start restores nothing.
        assert!(apply_pending_restore(profile.path()).unwrap().is_none());
    }

    #[test]
    fn restore_rejects_a_file_that_is_not_a_database() {
        let profile = tempfile::tempdir().unwrap();
        let bad = tempfile::tempdir().unwrap();
        fs::write(bad.path().join("franziska.db"), b"not a database").unwrap();
        assert!(stage_restore(profile.path(), bad.path()).is_err());
    }
}
