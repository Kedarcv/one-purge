export type SafetyLevel = "green" | "yellow" | "red";

export type ScanCategory =
  | "node_dependencies"
  | "node_caches"
  | "docker_images"
  | "docker_build_cache"
  | "xcode_simulators"
  | "xcode_derived_data"
  | "gradle_cache"
  | "system_caches"
  | "homebrew_cache"
  | "rust_targets"
  | "cargo_caches"
  | "python_caches"
  | "python_venvs"
  | "go_cache"
  | "maven_cache"
  | "ruby_cache"
  | "dotnet_cache"
  | "flutter_cache"
  | "cocoapods_cache"
  | "composer_cache"
  | "ide_caches"
  | "xcode_device_support"
  | "xcode_archives"
  | "browser_caches"
  | "system_logs"
  | "ios_backups"
  | "trash"
  | "old_downloads"
  | "time_machine_snapshots";

export interface ScanItem {
  id: string;
  path: string;
  display_name: string;
  description: string;
  size_bytes: number;
  safety: SafetyLevel;
  category: ScanCategory;
  last_modified: number | null;
}

export interface CategoryResult {
  category: ScanCategory;
  display_name: string;
  description: string;
  total_bytes: number;
  items: ScanItem[];
}

export interface ScanResult {
  started_at: number;
  completed_at: number | null;
  total_bytes: number;
  categories: CategoryResult[];
}

export interface CleanupProgress {
  total_items: number;
  completed_items: number;
  current_item: string | null;
  bytes_freed: number;
  status: "pending" | "in_progress" | "completed" | { failed: { error: string } };
  results: CleanupItemResult[];
}

export interface CleanupItemResult {
  item_id: string;
  path: string;
  size_bytes: number;
  success: boolean;
  error: string | null;
}

export interface AuditEntry {
  id: number;
  item_path: string;
  item_display_name: string;
  category: string;
  size_bytes: number;
  deleted_at: number;
  success: boolean;
  error_message: string | null;
}

// === System Monitor ===

export interface SystemSnapshot {
  timestamp: number;
  cpu: CpuSnapshot;
  memory: MemorySnapshot;
  disk_io: DiskIoSnapshot;
  network: NetworkSnapshot;
  battery: BatterySnapshot | null;
  thermal_state: "nominal" | "fair" | "serious" | "critical";
}

export interface CpuSnapshot {
  usage_percent: number;
  per_core: number[];
  frequency_mhz: number;
  process_count: number;
  thread_count: number;
}

export interface MemorySnapshot {
  total_bytes: number;
  used_bytes: number;
  available_bytes: number;
  swap_used_bytes: number;
  swap_total_bytes: number;
  pressure: "nominal" | "warning" | "critical";
}

export interface DiskIoSnapshot {
  read_bytes_per_sec: number;
  write_bytes_per_sec: number;
}

export interface NetworkSnapshot {
  rx_bytes_per_sec: number;
  tx_bytes_per_sec: number;
}

export interface BatterySnapshot {
  charge_percent: number;
  is_charging: boolean;
  time_to_empty_mins: number | null;
  cycle_count: number | null;
  health_percent: number | null;
}

export interface MemoryDataPoint {
  timestamp: number;
  used_bytes: number;
  swap_bytes: number;
  pressure: "nominal" | "warning" | "critical";
}

// === Process Management ===

export interface ProcessInfo {
  pid: number;
  name: string;
  cpu_percent: number;
  memory_bytes: number;
  status: "running" | "sleeping" | "stopped" | "zombie" | "unknown";
  started_at: number | null;
  parent_pid: number | null;
  is_system: boolean;
}

// === AI ===

export interface ChatMessage {
  role: "user" | "assistant" | "system";
  content: string;
}

export interface AiConnectionStatus {
  connected: boolean;
  model: string | null;
  error: string | null;
}

export interface AiInsight {
  id: string;
  title: string;
  description: string;
  impact: "high" | "medium" | "low";
  category: "storage" | "memory" | "cpu" | "startup" | "battery" | "general";
  action_label: string | null;
  action_command: string | null;
}

// === Optimizer ===

export interface StartupItem {
  id: string;
  name: string;
  path: string;
  kind: "login_item" | "launch_agent" | "launch_daemon";
  enabled: boolean;
}

export interface LaunchAgent {
  label: string;
  path: string;
  program: string | null;
  is_running: boolean;
  kind: "user_agent" | "global_agent" | "global_daemon";
}

export interface MaintenanceResult {
  script: string;
  success: boolean;
  output: string;
}
