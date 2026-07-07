use std::sync::{Arc, Mutex};
use std::time::Instant;
use sysinfo::{CpuRefreshKind, MemoryRefreshKind, Networks, RefreshKind, System};
use tauri::{AppHandle, Emitter};

use crate::models::monitor::*;
use crate::models::process::*;

pub struct SystemMonitor {
    sys: System,
    networks: Networks,
    prev_rx: u64,
    prev_tx: u64,
    prev_time: Instant,
}

impl SystemMonitor {
    pub fn new() -> Self {
        let sys = System::new_with_specifics(
            RefreshKind::nothing()
                .with_cpu(CpuRefreshKind::everything())
                .with_memory(MemoryRefreshKind::everything()),
        );
        let networks = Networks::new_with_refreshed_list();

        Self {
            sys,
            networks,
            prev_rx: 0,
            prev_tx: 0,
            prev_time: Instant::now(),
        }
    }

    pub fn snapshot(&mut self) -> SystemSnapshot {
        self.sys.refresh_cpu_all();
        self.sys.refresh_memory();
        self.networks.refresh(true);

        let elapsed = self.prev_time.elapsed().as_secs_f64().max(0.1);

        // CPU
        let cpu = CpuSnapshot {
            usage_percent: self.sys.global_cpu_usage() as f64,
            per_core: self.sys.cpus().iter().map(|c| c.cpu_usage() as f64).collect(),
            frequency_mhz: self.sys.cpus().first().map(|c| c.frequency()).unwrap_or(0),
            process_count: self.sys.processes().len() as u32,
            thread_count: 0, // sysinfo doesn't expose global thread count directly
        };

        // Memory
        let total = self.sys.total_memory();
        let used = self.sys.used_memory();
        let pct = if total > 0 { (used as f64 / total as f64) * 100.0 } else { 0.0 };
        let memory = MemorySnapshot {
            total_bytes: total,
            used_bytes: used,
            available_bytes: self.sys.available_memory(),
            swap_used_bytes: self.sys.used_swap(),
            swap_total_bytes: self.sys.total_swap(),
            pressure: MemoryPressure::from_usage_percent(pct),
        };

        // Network I/O
        let mut total_rx: u64 = 0;
        let mut total_tx: u64 = 0;
        for (_name, data) in self.networks.iter() {
            total_rx += data.total_received();
            total_tx += data.total_transmitted();
        }
        let rx_per_sec = ((total_rx.saturating_sub(self.prev_rx)) as f64 / elapsed) as u64;
        let tx_per_sec = ((total_tx.saturating_sub(self.prev_tx)) as f64 / elapsed) as u64;
        self.prev_rx = total_rx;
        self.prev_tx = total_tx;
        self.prev_time = Instant::now();

        let network = NetworkSnapshot {
            rx_bytes_per_sec: rx_per_sec,
            tx_bytes_per_sec: tx_per_sec,
        };

        // Disk I/O (aggregate from processes)
        let disk_io = DiskIoSnapshot {
            read_bytes_per_sec: 0,
            write_bytes_per_sec: 0,
        };

        SystemSnapshot {
            timestamp: chrono::Utc::now().timestamp(),
            cpu,
            memory,
            disk_io,
            network,
            battery: None,
            thermal_state: ThermalState::Nominal,
        }
    }

    pub fn get_processes(&mut self, sort_by: &ProcessSortField, limit: usize) -> Vec<ProcessInfo> {
        self.sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);

        let mut procs: Vec<ProcessInfo> = self
            .sys
            .processes()
            .iter()
            .map(|(pid, proc_)| {
                let status = match proc_.status() {
                    sysinfo::ProcessStatus::Run => ProcessStatus::Running,
                    sysinfo::ProcessStatus::Sleep | sysinfo::ProcessStatus::Idle => ProcessStatus::Sleeping,
                    sysinfo::ProcessStatus::Stop => ProcessStatus::Stopped,
                    sysinfo::ProcessStatus::Zombie => ProcessStatus::Zombie,
                    _ => ProcessStatus::Unknown,
                };

                ProcessInfo {
                    pid: pid.as_u32(),
                    name: proc_.name().to_string_lossy().to_string(),
                    cpu_percent: proc_.cpu_usage() as f64,
                    memory_bytes: proc_.memory(),
                    status,
                    started_at: Some(proc_.start_time() as i64),
                    parent_pid: proc_.parent().map(|p| p.as_u32()),
                    is_system: proc_.user_id().map(|u| u.to_string() == "0").unwrap_or(false),
                }
            })
            .collect();

        match sort_by {
            ProcessSortField::Cpu => procs.sort_by(|a, b| b.cpu_percent.partial_cmp(&a.cpu_percent).unwrap_or(std::cmp::Ordering::Equal)),
            ProcessSortField::Memory => procs.sort_by(|a, b| b.memory_bytes.cmp(&a.memory_bytes)),
            ProcessSortField::Name => procs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase())),
            ProcessSortField::Pid => procs.sort_by(|a, b| a.pid.cmp(&b.pid)),
        }

        procs.truncate(limit);
        procs
    }

    pub fn kill_process(&self, pid: u32) -> Result<(), String> {
        let pid = sysinfo::Pid::from_u32(pid);
        if let Some(proc_) = self.sys.process(pid) {
            if proc_.kill() {
                Ok(())
            } else {
                Err(format!("Failed to kill process {}", pid))
            }
        } else {
            Err(format!("Process {} not found", pid))
        }
    }
}

/// Shared monitor state managed by Tauri
pub type MonitorState = Arc<Mutex<SystemMonitor>>;

pub fn create_monitor() -> MonitorState {
    Arc::new(Mutex::new(SystemMonitor::new()))
}

/// Start a background tick loop that emits system snapshots as Tauri events
pub fn start_tick_loop(app_handle: AppHandle, monitor: MonitorState, interval_ms: u64) {
    let interval = std::time::Duration::from_millis(interval_ms);
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::time::sleep(interval).await;
            let snapshot = {
                let mut mon = monitor.lock().unwrap();
                mon.snapshot()
            };
            let _ = app_handle.emit("system://tick", &snapshot);
        }
    });
}
