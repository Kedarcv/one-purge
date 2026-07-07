use crate::models::optimizer::*;

#[tauri::command]
pub fn get_startup_items() -> Result<Vec<StartupItem>, String> {
    crate::optimizer::get_startup_items().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_launch_agents() -> Result<Vec<LaunchAgent>, String> {
    crate::optimizer::get_launch_agents().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn run_maintenance(scripts: Vec<String>) -> Result<Vec<MaintenanceResult>, String> {
    crate::optimizer::run_maintenance(&scripts).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn flush_dns_cache() -> Result<String, String> {
    crate::optimizer::flush_dns_cache().map_err(|e| e.to_string())
}
