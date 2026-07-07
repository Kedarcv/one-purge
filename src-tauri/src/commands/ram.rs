use tauri::State;

use crate::models::monitor::MemoryDataPoint;
use crate::AppState;

#[tauri::command]
pub fn get_memory_history(
    state: State<'_, AppState>,
    hours: Option<u32>,
) -> Result<Vec<MemoryDataPoint>, String> {
    let hours = hours.unwrap_or(1);
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    crate::ram::get_memory_history(&conn, hours).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn purge_inactive_memory() -> Result<String, String> {
    crate::ram::purge_inactive_memory().map_err(|e| e.to_string())
}
