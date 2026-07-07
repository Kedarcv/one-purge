pub mod audit_repo;
pub mod scan_cache_repo;

use anyhow::Result;
use rusqlite::Connection;

pub fn run_migrations(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS audit_log (
            id              INTEGER PRIMARY KEY AUTOINCREMENT,
            item_path       TEXT NOT NULL,
            display_name    TEXT NOT NULL,
            category        TEXT NOT NULL,
            size_bytes      INTEGER NOT NULL,
            deleted_at      INTEGER NOT NULL,
            success         INTEGER NOT NULL DEFAULT 1,
            error_message   TEXT
        );

        CREATE INDEX IF NOT EXISTS idx_audit_log_deleted_at ON audit_log(deleted_at);
        CREATE INDEX IF NOT EXISTS idx_audit_log_category ON audit_log(category);

        CREATE TABLE IF NOT EXISTS scan_cache (
            id              INTEGER PRIMARY KEY AUTOINCREMENT,
            item_id         TEXT NOT NULL UNIQUE,
            path            TEXT NOT NULL,
            display_name    TEXT NOT NULL,
            description     TEXT NOT NULL,
            category        TEXT NOT NULL,
            safety          TEXT NOT NULL,
            size_bytes      INTEGER NOT NULL,
            last_modified   INTEGER,
            scanned_at      INTEGER NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_scan_cache_category ON scan_cache(category);

        CREATE TABLE IF NOT EXISTS metadata (
            key             TEXT PRIMARY KEY,
            value           TEXT NOT NULL
        );

        -- Memory pressure history (sampled periodically, kept 7 days)
        CREATE TABLE IF NOT EXISTS memory_history (
            id              INTEGER PRIMARY KEY AUTOINCREMENT,
            timestamp       INTEGER NOT NULL,
            used_bytes      INTEGER NOT NULL,
            swap_bytes      INTEGER NOT NULL,
            pressure        TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_memory_history_ts ON memory_history(timestamp);

        -- AI chat history
        CREATE TABLE IF NOT EXISTS ai_conversations (
            id              INTEGER PRIMARY KEY AUTOINCREMENT,
            role            TEXT NOT NULL,
            content         TEXT NOT NULL,
            timestamp       INTEGER NOT NULL
        );

        -- Optimization actions log
        CREATE TABLE IF NOT EXISTS optimization_log (
            id              INTEGER PRIMARY KEY AUTOINCREMENT,
            action_type     TEXT NOT NULL,
            description     TEXT NOT NULL,
            performed_at    INTEGER NOT NULL,
            result          TEXT NOT NULL,
            details         TEXT
        );
        ",
    )?;
    Ok(())
}
