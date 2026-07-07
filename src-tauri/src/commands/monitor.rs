use tauri::State;

use crate::models::monitor::SystemSnapshot;
use crate::models::process::{ProcessInfo, ProcessSortField};
use crate::monitor::MonitorState;

#[tauri::command]
pub fn get_system_snapshot(monitor: State<'_, MonitorState>) -> Result<SystemSnapshot, String> {
    let mut mon = monitor.lock().map_err(|e| e.to_string())?;
    Ok(mon.snapshot())
}

#[tauri::command]
pub fn get_process_list(
    monitor: State<'_, MonitorState>,
    sort_by: String,
    limit: Option<u32>,
) -> Result<Vec<ProcessInfo>, String> {
    let sort = match sort_by.as_str() {
        "cpu" => ProcessSortField::Cpu,
        "memory" => ProcessSortField::Memory,
        "name" => ProcessSortField::Name,
        "pid" => ProcessSortField::Pid,
        _ => ProcessSortField::Cpu,
    };
    let limit = limit.unwrap_or(50) as usize;
    let mut mon = monitor.lock().map_err(|e| e.to_string())?;
    Ok(mon.get_processes(&sort, limit))
}

#[tauri::command]
pub fn kill_process(monitor: State<'_, MonitorState>, pid: u32) -> Result<(), String> {
    let mon = monitor.lock().map_err(|e| e.to_string())?;
    mon.kill_process(pid)
}
