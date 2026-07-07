mod ai;
mod commands;
mod db;
mod models;
mod monitor;
mod optimizer;
mod ram;
mod scanner;
mod classifier;
mod cleanup;

use std::sync::Mutex;
use tauri::{Manager, RunEvent};
use tauri_plugin_shell::ShellExt;
use tauri_plugin_shell::process::{CommandChild, CommandEvent};

/// Holds the running voice server child process so we can kill it on shutdown.
pub struct VoiceSidecar(pub Mutex<Option<CommandChild>>);

pub struct AppState {
    pub db: Mutex<rusqlite::Connection>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Load .env file (NVIDIA_API_KEY, etc.) from a few candidate locations.
    // Production builds have a different CWD ("/"), so we also check the user's
    // home directory and ~/.onepurge/ so installed users can configure secrets.
    let _ = dotenvy::dotenv();
    let _ = dotenvy::from_filename("src-tauri/.env");
    if let Some(home) = dirs::home_dir() {
        let _ = dotenvy::from_path(home.join(".onepurge").join(".env"));
        let _ = dotenvy::from_path(home.join(".onepurge.env"));
        let _ = dotenvy::from_path(home.join(".env"));
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            // Always enable file logging so we can debug installed builds
            app.handle().plugin(
                tauri_plugin_log::Builder::default()
                    .level(log::LevelFilter::Info)
                    .build(),
            )?;

            // Database
            let app_data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&app_data_dir)?;
            let db_path = app_data_dir.join("onepurge.db");
            let conn = rusqlite::Connection::open(&db_path)
                .expect("Failed to open database");
            db::run_migrations(&conn).expect("Failed to run migrations");
            app.manage(AppState { db: Mutex::new(conn) });

            // System monitor
            let monitor_state = monitor::create_monitor();
            app.manage(monitor_state.clone());

            // Start monitoring tick loop (1 second interval)
            monitor::start_tick_loop(app.handle().clone(), monitor_state.clone(), 1000);

            // AI state
            app.manage(Mutex::new(commands::ai::AiState::new()));

            // Background AI agents (concurrent health checks)
            ai::agents::start_agents(app.handle().clone(), monitor_state);

            // Spawn the bundled voice server sidecar (Julie)
            app.manage(VoiceSidecar(Mutex::new(None)));
            spawn_voice_sidecar(app.handle().clone());

            // Create buddy overlay window (always on top, transparent, frameless).
            // In dev we point to the Vite server; in production we use the bundled
            // index.html via WebviewUrl::App, which loads from tauri://localhost.
            let buddy_url: tauri::WebviewUrl = if cfg!(debug_assertions) {
                match "http://localhost:1420?buddy=1".parse() {
                    Ok(u) => tauri::WebviewUrl::External(u),
                    Err(e) => {
                        log::error!("invalid buddy dev URL: {e}");
                        tauri::WebviewUrl::App("index.html?buddy=1".into())
                    }
                }
            } else {
                tauri::WebviewUrl::App("index.html?buddy=1".into())
            };

            let _buddy_window = tauri::WebviewWindowBuilder::new(app, "buddy", buddy_url)
                .title("")
                .inner_size(160.0, 180.0)
                .position(300.0, 300.0)
                .resizable(false)
                .decorations(false)
                .transparent(true)
                .always_on_top(true)
                .skip_taskbar(true)
                .shadow(false)
                .build()
                .ok(); // Don't fail if buddy window can't be created

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Scan & Cleanup
            commands::scan::start_scan,
            commands::scan::get_cached_scan,
            commands::cleanup::start_cleanup,
            commands::audit::get_audit_log,
            // Monitor
            commands::monitor::get_system_snapshot,
            commands::monitor::get_process_list,
            commands::monitor::kill_process,
            // RAM
            commands::ram::get_memory_history,
            commands::ram::purge_inactive_memory,
            // AI
            commands::ai::ai_check_connection,
            commands::ai::ai_chat,
            commands::ai::ai_analyze_system,
            commands::ai::ai_set_api_key,
            // Optimizer
            commands::optimizer::get_startup_items,
            commands::optimizer::get_launch_agents,
            commands::optimizer::run_maintenance,
            commands::optimizer::flush_dns_cache,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app_handle, event| {
            // Kill the voice sidecar when the app is shutting down
            if let RunEvent::ExitRequested { .. } | RunEvent::Exit = event {
                if let Some(state) = app_handle.try_state::<VoiceSidecar>() {
                    if let Ok(mut guard) = state.0.lock() {
                        if let Some(child) = guard.take() {
                            let _ = child.kill();
                        }
                    }
                }
            }
        });
}

/// Spawn the bundled voice server as a sidecar. Pipes stdout/stderr into the
/// Tauri log so we can debug it like any other part of the app.
fn spawn_voice_sidecar(app_handle: tauri::AppHandle) {
    let sidecar = match app_handle.shell().sidecar("onepurge-voice") {
        Ok(cmd) => cmd,
        Err(e) => {
            log::error!("voice sidecar not found: {e} — voice features disabled");
            return;
        }
    };

    let env_api_key = std::env::var("NVIDIA_API_KEY").unwrap_or_default();
    let env_voice = std::env::var("RIVA_VOICE")
        .unwrap_or_else(|_| "Magpie-Multilingual.EN-US.Sofia".to_string());

    if env_api_key.is_empty() {
        log::error!(
            "NVIDIA_API_KEY is not set — voice will not work. \
             Put your key in ~/.onepurge/.env (e.g. NVIDIA_API_KEY=nvapi-...) \
             or as an environment variable, then relaunch."
        );
    } else {
        log::info!("voice sidecar will start with NVIDIA_API_KEY (len={})", env_api_key.len());
    }

    let cmd = sidecar
        .args(["--webrtc", "--host", "127.0.0.1", "--port", "7860"])
        .env("NVIDIA_API_KEY", env_api_key)
        .env("RIVA_VOICE", env_voice)
        .env("VOICE_HOST", "127.0.0.1")
        .env("VOICE_PORT", "7860");

    match cmd.spawn() {
        Ok((mut rx, child)) => {
            log::info!("voice sidecar started (PID {})", child.pid());
            // Save the child handle so we can kill it on exit
            if let Some(state) = app_handle.try_state::<VoiceSidecar>() {
                if let Ok(mut guard) = state.0.lock() {
                    *guard = Some(child);
                }
            }
            // Drain stdout/stderr in the background so the pipe doesn't fill up
            tauri::async_runtime::spawn(async move {
                while let Some(event) = rx.recv().await {
                    match event {
                        CommandEvent::Stdout(line) => {
                            log::info!("[voice] {}", String::from_utf8_lossy(&line).trim_end());
                        }
                        CommandEvent::Stderr(line) => {
                            log::info!("[voice] {}", String::from_utf8_lossy(&line).trim_end());
                        }
                        CommandEvent::Terminated(payload) => {
                            log::warn!("voice sidecar exited: {:?}", payload);
                            break;
                        }
                        _ => {}
                    }
                }
            });
        }
        Err(e) => {
            log::error!("failed to spawn voice sidecar: {e}");
        }
    }
}
