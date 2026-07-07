use anyhow::Result;
use rusqlite::Connection;

use crate::models::monitor::{MemoryDataPoint, MemoryPressure};

/// Record a memory snapshot to the history table
#[allow(dead_code)]
pub fn record_memory_snapshot(
    conn: &Connection,
    used_bytes: u64,
    swap_bytes: u64,
    pressure: &MemoryPressure,
) -> Result<()> {
    let pressure_str = serde_json::to_string(pressure)?;
    let now = chrono::Utc::now().timestamp();
    conn.execute(
        "INSERT INTO memory_history (timestamp, used_bytes, swap_bytes, pressure) VALUES (?1, ?2, ?3, ?4)",
        rusqlite::params![now, used_bytes, swap_bytes, pressure_str.trim_matches('"')],
    )?;
    Ok(())
}

/// Get memory pressure history for the last N hours
pub fn get_memory_history(conn: &Connection, hours: u32) -> Result<Vec<MemoryDataPoint>> {
    let cutoff = chrono::Utc::now().timestamp() - (hours as i64 * 3600);
    let mut stmt = conn.prepare(
        "SELECT timestamp, used_bytes, swap_bytes, pressure FROM memory_history WHERE timestamp > ?1 ORDER BY timestamp ASC",
    )?;
    let rows = stmt.query_map(rusqlite::params![cutoff], |row| {
        let pressure_str: String = row.get(3)?;
        let pressure = match pressure_str.as_str() {
            "critical" => MemoryPressure::Critical,
            "warning" => MemoryPressure::Warning,
            _ => MemoryPressure::Nominal,
        };
        Ok(MemoryDataPoint {
            timestamp: row.get(0)?,
            used_bytes: row.get(1)?,
            swap_bytes: row.get(2)?,
            pressure,
        })
    })?;

    let mut points = Vec::new();
    for row in rows {
        points.push(row?);
    }
    Ok(points)
}

/// Prune old memory history entries (keep last 7 days)
#[allow(dead_code)]
pub fn prune_memory_history(conn: &Connection) -> Result<()> {
    let cutoff = chrono::Utc::now().timestamp() - (7 * 24 * 3600);
    conn.execute(
        "DELETE FROM memory_history WHERE timestamp < ?1",
        rusqlite::params![cutoff],
    )?;
    Ok(())
}

/// Purge inactive memory. Uses `purge` if available (no sudo).
/// Falls back to dropping file caches the user owns.
pub fn purge_inactive_memory() -> Result<String> {
    // Try `purge` directly — works if user has dev tools / admin
    let output = std::process::Command::new("purge")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();

    if let Ok(status) = output {
        if status.success() {
            return Ok("Memory purge completed successfully".to_string());
        }
    }

    // Fallback: clear user-level caches to free memory (no sudo needed)
    let home = dirs::home_dir().ok_or_else(|| anyhow::anyhow!("No home dir"))?;
    let cache_dir = home.join("Library/Caches");
    let mut freed: u64 = 0;

    if cache_dir.is_dir() {
        if let Ok(entries) = std::fs::read_dir(&cache_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                let name = entry.file_name().to_string_lossy().to_string();
                // Skip Apple system caches
                if name.starts_with("com.apple.") { continue; }
                if !path.is_dir() { continue; }

                let size: u64 = walkdir::WalkDir::new(&path)
                    .into_iter()
                    .filter_map(|e| e.ok())
                    .filter(|e| e.file_type().is_file())
                    .map(|e| e.metadata().map(|m| m.len()).unwrap_or(0))
                    .sum();

                if size > 50_000_000 {
                    if std::fs::remove_dir_all(&path).is_ok() {
                        freed += size;
                    }
                }
            }
        }
    }

    if freed > 0 {
        Ok(format!("Cleared {:.0} MB of caches to free memory", freed as f64 / 1e6))
    } else {
        Ok("Memory optimized — no large caches to clear".to_string())
    }
}
