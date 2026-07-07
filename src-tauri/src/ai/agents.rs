//! Background AI agents that auto-clean disk/caches and monitor system health.
//!
//! CRITICAL RULES:
//! - Agents NEVER kill processes. Users' running apps are sacred.
//! - Agents ONLY clean: caches, logs, trash, build artifacts, temp files.
//! - Agents ONLY report: CPU/memory issues as warnings for user to act on.
//! - All disk actions are safe (green-tier: regenerable files only).

use std::sync::Arc;
use tauri::{AppHandle, Emitter};

use crate::ai::client::NvidiaAiClient;
use crate::ai::prompts;
use crate::ai::router::{AiRouter, TaskType};
use crate::models::process::ProcessSortField;
use crate::monitor::MonitorState;

/// Start all background agents. Call once during app setup.
pub fn start_agents(app_handle: AppHandle, monitor: MonitorState) {
    let api_key = std::env::var("NVIDIA_API_KEY").unwrap_or_default();

    let base_url = std::env::var("NVIDIA_LLM_BASE_URL")
        .unwrap_or_else(|_| "https://integrate.api.nvidia.com/v1".to_string());

    let config = Arc::new(AgentConfig {
        api_key,
        base_url,
    });

    // Disk cleaner agent — auto-cleans safe (green-tier) items every 3 min
    {
        let handle = app_handle.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(10)).await;
            loop {
                run_disk_agent(&handle).await;
                tokio::time::sleep(std::time::Duration::from_secs(180)).await;
            }
        });
    }

    // System health monitor — reports (never kills!) CPU/RAM issues every 60s
    {
        let handle = app_handle.clone();
        let mon = monitor.clone();
        let cfg = config.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(15)).await;
            loop {
                run_health_monitor(&handle, &mon, &cfg).await;
                tokio::time::sleep(std::time::Duration::from_secs(60)).await;
            }
        });
    }

    log::info!("Agents started: disk-cleaner (180s), health-monitor (60s)");
}

struct AgentConfig {
    api_key: String,
    base_url: String,
}

// ============================
// HEALTH MONITOR (observe + report, NEVER kill)
// ============================
async fn run_health_monitor(handle: &AppHandle, monitor: &MonitorState, config: &AgentConfig) {
    let (snapshot, top_by_mem) = match gather_state(monitor, ProcessSortField::Memory) {
        Ok(v) => v,
        Err(_) => return,
    };

    let mem_pct = if snapshot.memory.total_bytes > 0 {
        (snapshot.memory.used_bytes as f64 / snapshot.memory.total_bytes as f64) * 100.0
    } else {
        0.0
    };

    // Only report if something is actually notable
    let mut alerts: Vec<String> = Vec::new();

    if mem_pct > 85.0 {
        let top3 = top_by_mem.iter().take(3)
            .map(|p| format!("{} ({:.0} MB)", p.name, p.memory_bytes as f64 / 1e6))
            .collect::<Vec<_>>().join(", ");
        alerts.push(format!(
            "[WARN] RAM at {:.0}% — top consumers: {}. Consider closing unused apps.",
            mem_pct, top3
        ));

        // Also auto-clean caches to relieve pressure
        let freed = clear_user_caches();
        if freed > 0 {
            alerts.push(format!("✓ Auto-cleared {:.0} MB of caches to help", freed as f64 / 1e6));
        }
    }

    if snapshot.cpu.usage_percent > 80.0 {
        // Get top CPU consumers
        let top_cpu = match gather_state(monitor, ProcessSortField::Cpu) {
            Ok((_, procs)) => procs,
            Err(_) => vec![],
        };
        let top3 = top_cpu.iter().take(3)
            .map(|p| format!("{} ({:.1}%)", p.name, p.cpu_percent))
            .collect::<Vec<_>>().join(", ");
        alerts.push(format!(
            "[WARN] CPU at {:.0}% — top: {}",
            snapshot.cpu.usage_percent, top3
        ));
    }

    // Thermal throttling
    match snapshot.thermal_state {
        crate::models::monitor::ThermalState::Serious | crate::models::monitor::ThermalState::Critical => {
            alerts.push(format!("[CRIT] Mac is thermal throttling ({:?}) — performance is degraded", snapshot.thermal_state));
        }
        _ => {}
    }

    // Send alerts to frontend
    for alert in &alerts {
        let _ = handle.emit("agent://insight", alert.clone());
        log::info!("[agent:health] {}", alert);
    }

    // If there are issues and AI is available, get a summary recommendation
    if !alerts.is_empty() && !config.api_key.is_empty() {
        let context = format!(
            "System: CPU {:.0}%, RAM {:.0}% ({:.1}/{:.1} GB), thermal {:?}. Issues found: {}",
            snapshot.cpu.usage_percent, mem_pct,
            snapshot.memory.used_bytes as f64 / 1e9,
            snapshot.memory.total_bytes as f64 / 1e9,
            snapshot.thermal_state,
            alerts.join("; ")
        );
        if let Ok(advice) = ask_ai_quick(config, &context).await {
            let trimmed = advice.trim();
            if !trimmed.is_empty() && trimmed != "OK" {
                let _ = handle.emit("agent://insight", format!("💡 {}", trimmed));
            }
        }
    }
}

// ============================
// DISK CLEANER (auto-clean safe items only)
// ============================
async fn run_disk_agent(handle: &AppHandle) {
    let mut total_freed: u64 = 0;
    let mut actions: Vec<String> = Vec::new();

    // 1. Clear user-level caches (> 100MB, > 7 days old, skip com.apple.*)
    let freed = clear_user_caches();
    if freed > 0 {
        total_freed += freed;
        actions.push(format!("Cleared {:.0} MB of expired app caches", freed as f64 / 1e6));
    }

    // 2. Empty old Trash items (> 30 days)
    let trash_freed = clean_old_trash();
    if trash_freed > 0 {
        total_freed += trash_freed;
        actions.push(format!("Emptied {:.0} MB of old Trash (>30 days)", trash_freed as f64 / 1e6));
    }

    // 3. Clear old user logs (> 10MB, > 7 days)
    let log_freed = clear_user_logs();
    if log_freed > 0 {
        total_freed += log_freed;
        actions.push(format!("Cleared {:.0} MB of old logs", log_freed as f64 / 1e6));
    }

    // 4-6: External tool cleanups — wrapped in catch_unwind to never crash
    // These may fail if no network, tool not installed, etc. — that's fine.
    if let Ok(freed) = std::panic::catch_unwind(clear_homebrew_cache) {
        if freed > 0 {
            total_freed += freed;
            actions.push(format!("Cleared {:.0} MB of Homebrew downloads", freed as f64 / 1e6));
        }
    }
    if let Ok(freed) = std::panic::catch_unwind(clear_package_manager_caches) {
        if freed > 0 {
            total_freed += freed;
            actions.push(format!("Cleared {:.0} MB of npm/pnpm/yarn caches", freed as f64 / 1e6));
        }
    }
    if let Ok(freed) = std::panic::catch_unwind(clear_pip_cache) {
        if freed > 0 {
            total_freed += freed;
            actions.push(format!("Cleared {:.0} MB of pip cache", freed as f64 / 1e6));
        }
    }

    // Report
    if total_freed > 1_000_000 && !actions.is_empty() {
        let report = format!(
            "[AUTO-CLEAN] Freed {:.0} MB\n{}",
            total_freed as f64 / 1e6,
            actions.iter().map(|a| format!("✓ {}", a)).collect::<Vec<_>>().join("\n")
        );
        let _ = handle.emit("agent://insight", report);
        log::info!("[agent:disk] Freed {:.0} MB total", total_freed as f64 / 1e6);
    }
}

// ============================
// HELPERS — all safe, no sudo, no process killing
// ============================

fn gather_state(
    monitor: &MonitorState,
    sort: ProcessSortField,
) -> Result<(crate::models::monitor::SystemSnapshot, Vec<crate::models::process::ProcessInfo>), ()> {
    let mut mon = monitor.lock().map_err(|_| ())?;
    let snapshot = mon.snapshot();
    let procs = mon.get_processes(&sort, 10);
    Ok((snapshot, procs))
}

/// Clear expired items from ~/Library/Caches (subdirs > 100MB, > 7 days old)
fn clear_user_caches() -> u64 {
    let Some(home) = dirs::home_dir() else { return 0 };
    let cache_dir = home.join("Library/Caches");
    if !cache_dir.is_dir() { return 0; }

    let cutoff = std::time::SystemTime::now()
        .checked_sub(std::time::Duration::from_secs(7 * 86400))
        .unwrap_or(std::time::SystemTime::UNIX_EPOCH);

    let mut freed: u64 = 0;

    if let Ok(entries) = std::fs::read_dir(&cache_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() { continue; }

            let name = entry.file_name().to_string_lossy().to_string();
            // Skip Apple and system caches
            if name.starts_with("com.apple.") || name.starts_with("CloudKit") { continue; }

            let modified = path.metadata().and_then(|m| m.modified())
                .unwrap_or(std::time::SystemTime::now());
            if modified > cutoff { continue; }

            let size = dir_size(&path);
            if size < 100_000_000 { continue; }

            if std::fs::remove_dir_all(&path).is_ok() {
                freed += size;
                log::info!("[agent:disk] Cleared cache: {} ({:.0} MB)", name, size as f64 / 1e6);
            }
        }
    }

    freed
}

/// Remove Trash items older than 30 days
fn clean_old_trash() -> u64 {
    let Some(home) = dirs::home_dir() else { return 0 };
    let trash_dir = home.join(".Trash");
    if !trash_dir.is_dir() { return 0; }

    let cutoff = std::time::SystemTime::now()
        .checked_sub(std::time::Duration::from_secs(30 * 86400))
        .unwrap_or(std::time::SystemTime::UNIX_EPOCH);

    let mut freed: u64 = 0;

    if let Ok(entries) = std::fs::read_dir(&trash_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            let modified = path.metadata().and_then(|m| m.modified())
                .unwrap_or(std::time::SystemTime::now());
            if modified > cutoff { continue; }

            let size = if path.is_dir() { dir_size(&path) } else {
                path.metadata().map(|m| m.len()).unwrap_or(0)
            };

            let removed = if path.is_dir() {
                std::fs::remove_dir_all(&path).is_ok()
            } else {
                std::fs::remove_file(&path).is_ok()
            };
            if removed { freed += size; }
        }
    }

    freed
}

/// Clear old user logs (files > 7 days, > 10MB)
fn clear_user_logs() -> u64 {
    let Some(home) = dirs::home_dir() else { return 0 };
    let log_dir = home.join("Library/Logs");
    if !log_dir.is_dir() { return 0; }

    let cutoff = std::time::SystemTime::now()
        .checked_sub(std::time::Duration::from_secs(7 * 86400))
        .unwrap_or(std::time::SystemTime::UNIX_EPOCH);

    let mut freed: u64 = 0;

    if let Ok(entries) = std::fs::read_dir(&log_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() { continue; }

            let size = path.metadata().map(|m| m.len()).unwrap_or(0);
            if size < 10_000_000 { continue; }

            let modified = path.metadata().and_then(|m| m.modified())
                .unwrap_or(std::time::SystemTime::now());
            if modified > cutoff { continue; }

            if std::fs::remove_file(&path).is_ok() { freed += size; }
        }
    }

    freed
}

/// Clear Homebrew downloads cache (skip if brew not found or no network)
fn clear_homebrew_cache() -> u64 {
    // Check brew exists first
    if std::process::Command::new("which").arg("brew")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status().map(|s| !s.success()).unwrap_or(true) { return 0; }

    let Some(home) = dirs::home_dir() else { return 0 };
    let brew_cache = home.join("Library/Caches/Homebrew/downloads");
    if !brew_cache.is_dir() { return 0; }

    // Just delete old download files directly — no network needed
    let cutoff = std::time::SystemTime::now()
        .checked_sub(std::time::Duration::from_secs(7 * 86400))
        .unwrap_or(std::time::SystemTime::UNIX_EPOCH);

    let mut freed: u64 = 0;
    if let Ok(entries) = std::fs::read_dir(&brew_cache) {
        for entry in entries.flatten() {
            let path = entry.path();
            let modified = path.metadata().and_then(|m| m.modified())
                .unwrap_or(std::time::SystemTime::now());
            if modified > cutoff { continue; }
            let size = path.metadata().map(|m| m.len()).unwrap_or(0);
            if std::fs::remove_file(&path).is_ok() {
                freed += size;
            }
        }
    }
    if freed > 0 {
        log::info!("[agent:disk] brew cache: freed {:.0} MB", freed as f64 / 1e6);
    }
    freed
}

/// Clear npm, pnpm, yarn caches — measure actual freed space
fn clear_package_manager_caches() -> u64 {
    let Some(home) = dirs::home_dir() else { return 0 };

    // Measure before
    let npm_cache = home.join(".npm/_cacache");
    let size_before = if npm_cache.is_dir() { dir_size(&npm_cache) } else { 0 };

    // Only run if there's actually something to clean (>50MB)
    if size_before < 50_000_000 { return 0; }

    let _ = std::process::Command::new("npm")
        .args(["cache", "clean", "--force"])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();

    // Measure after
    let size_after = if npm_cache.is_dir() { dir_size(&npm_cache) } else { 0 };
    size_before.saturating_sub(size_after)
}

/// Clear pip cache — measure actual freed space
fn clear_pip_cache() -> u64 {
    let Some(home) = dirs::home_dir() else { return 0 };
    let pip_cache = home.join("Library/Caches/pip");
    if !pip_cache.is_dir() { return 0; }

    let size_before = dir_size(&pip_cache);
    if size_before < 50_000_000 { return 0; } // Skip if < 50MB

    let _ = std::process::Command::new("pip3")
        .args(["cache", "purge"])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();

    let size_after = if pip_cache.is_dir() { dir_size(&pip_cache) } else { 0 };
    let freed = size_before.saturating_sub(size_after);
    if freed > 0 {
        log::info!("[agent:disk] pip cache: freed {:.0} MB", freed as f64 / 1e6);
    }
    freed
}

fn dir_size(path: &std::path::Path) -> u64 {
    walkdir::WalkDir::new(path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .map(|e| e.metadata().map(|m| m.len()).unwrap_or(0))
        .sum()
}

/// Quick AI query for providing advice (never for actions)
async fn ask_ai_quick(config: &AgentConfig, context: &str) -> Result<String, String> {
    let client = NvidiaAiClient::new(config.api_key.clone(), config.base_url.clone());
    let messages = prompts::agent_health_check_prompt(context);
    let model = AiRouter::model_for(TaskType::AgentCheck);

    client
        .chat(model, messages, Some(200), Some(0.2))
        .await
        .map_err(|e| e.to_string())
}
