use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemSnapshot {
    pub timestamp: i64,
    pub cpu: CpuSnapshot,
    pub memory: MemorySnapshot,
    pub disk_io: DiskIoSnapshot,
    pub network: NetworkSnapshot,
    pub battery: Option<BatterySnapshot>,
    pub thermal_state: ThermalState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuSnapshot {
    pub usage_percent: f64,
    pub per_core: Vec<f64>,
    pub frequency_mhz: u64,
    pub process_count: u32,
    pub thread_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemorySnapshot {
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub available_bytes: u64,
    pub swap_used_bytes: u64,
    pub swap_total_bytes: u64,
    pub pressure: MemoryPressure,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryPressure {
    Nominal,
    Warning,
    Critical,
}

impl MemoryPressure {
    pub fn from_usage_percent(pct: f64) -> Self {
        if pct > 90.0 {
            Self::Critical
        } else if pct > 75.0 {
            Self::Warning
        } else {
            Self::Nominal
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskIoSnapshot {
    pub read_bytes_per_sec: u64,
    pub write_bytes_per_sec: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkSnapshot {
    pub rx_bytes_per_sec: u64,
    pub tx_bytes_per_sec: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatterySnapshot {
    pub charge_percent: f64,
    pub is_charging: bool,
    pub time_to_empty_mins: Option<u64>,
    pub cycle_count: Option<u32>,
    pub health_percent: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThermalState {
    Nominal,
    Fair,
    Serious,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryDataPoint {
    pub timestamp: i64,
    pub used_bytes: u64,
    pub swap_bytes: u64,
    pub pressure: MemoryPressure,
}
