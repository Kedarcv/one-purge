use anyhow::Result;

use crate::models::optimizer::*;

/// List LaunchAgents and LaunchDaemons
pub fn get_launch_agents() -> Result<Vec<LaunchAgent>> {
    let mut agents = Vec::new();

    let dirs = [
        (dirs::home_dir().map(|h| h.join("Library/LaunchAgents")), LaunchAgentKind::UserAgent),
        (Some(std::path::PathBuf::from("/Library/LaunchAgents")), LaunchAgentKind::GlobalAgent),
        (Some(std::path::PathBuf::from("/Library/LaunchDaemons")), LaunchAgentKind::GlobalDaemon),
    ];

    for (dir_opt, kind) in &dirs {
        if let Some(dir) = dir_opt {
            if dir.is_dir() {
                if let Ok(entries) = std::fs::read_dir(dir) {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if path.extension().and_then(|e| e.to_str()) == Some("plist") {
                            let label = path
                                .file_stem()
                                .and_then(|s| s.to_str())
                                .unwrap_or("unknown")
                                .to_string();

                            agents.push(LaunchAgent {
                                label: label.clone(),
                                path: path.to_string_lossy().to_string(),
                                program: None,
                                is_running: check_agent_running(&label),
                                kind: kind.clone(),
                            });
                        }
                    }
                }
            }
        }
    }

    agents.sort_by(|a, b| a.label.cmp(&b.label));
    Ok(agents)
}

fn check_agent_running(label: &str) -> bool {
    std::process::Command::new("launchctl")
        .args(["list", label])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Run macOS maintenance scripts
pub fn run_maintenance(scripts: &[String]) -> Result<Vec<MaintenanceResult>> {
    let valid_scripts = ["daily", "weekly", "monthly"];
    let mut results = Vec::new();

    for script in scripts {
        if !valid_scripts.contains(&script.as_str()) {
            results.push(MaintenanceResult {
                script: script.clone(),
                success: false,
                output: format!("Invalid script: {}. Valid: daily, weekly, monthly", script),
            });
            continue;
        }

        let output = std::process::Command::new("sudo")
            .args(["periodic", script])
            .output();

        match output {
            Ok(o) => results.push(MaintenanceResult {
                script: script.clone(),
                success: o.status.success(),
                output: String::from_utf8_lossy(&o.stdout).to_string()
                    + &String::from_utf8_lossy(&o.stderr),
            }),
            Err(e) => results.push(MaintenanceResult {
                script: script.clone(),
                success: false,
                output: e.to_string(),
            }),
        }
    }

    Ok(results)
}

/// Flush DNS cache
pub fn flush_dns_cache() -> Result<String> {
    let output = std::process::Command::new("dscacheutil")
        .arg("-flushcache")
        .output()?;

    // Also kill mDNSResponder
    let _ = std::process::Command::new("sudo")
        .args(["killall", "-HUP", "mDNSResponder"])
        .output();

    if output.status.success() {
        Ok("DNS cache flushed successfully".to_string())
    } else {
        Ok("DNS cache flush attempted".to_string())
    }
}

/// Get startup/login items (simplified - reads LaunchAgents marked as RunAtLoad)
pub fn get_startup_items() -> Result<Vec<StartupItem>> {
    let mut items = Vec::new();

    // User LaunchAgents with RunAtLoad
    if let Some(home) = dirs::home_dir() {
        let agent_dir = home.join("Library/LaunchAgents");
        if agent_dir.is_dir() {
            if let Ok(entries) = std::fs::read_dir(&agent_dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.extension().and_then(|e| e.to_str()) == Some("plist") {
                        let label = path
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("unknown")
                            .to_string();

                        // Check if loaded
                        let is_loaded = check_agent_running(&label);

                        items.push(StartupItem {
                            id: label.clone(),
                            name: label,
                            path: path.to_string_lossy().to_string(),
                            kind: StartupItemKind::LaunchAgent,
                            enabled: is_loaded,
                        });
                    }
                }
            }
        }
    }

    items.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(items)
}
