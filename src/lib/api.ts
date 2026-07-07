import { invoke } from "@tauri-apps/api/core";
import type {
  ScanResult,
  CleanupProgress,
  AuditEntry,
  SystemSnapshot,
  ProcessInfo,
  MemoryDataPoint,
  ChatMessage,
  AiConnectionStatus,
  StartupItem,
  LaunchAgent,
  MaintenanceResult,
} from "./types";

// === Scan & Cleanup ===

export async function startScan(): Promise<ScanResult> {
  return invoke<ScanResult>("start_scan");
}

export async function getCachedScan(): Promise<ScanResult | null> {
  return invoke<ScanResult | null>("get_cached_scan");
}

export async function startCleanup(itemIds: string[]): Promise<CleanupProgress> {
  return invoke<CleanupProgress>("start_cleanup", {
    request: { item_ids: itemIds },
  });
}

export async function getAuditLog(
  limit = 100,
  offset = 0,
): Promise<AuditEntry[]> {
  return invoke<AuditEntry[]>("get_audit_log", { limit, offset });
}

// === System Monitor ===

export async function getSystemSnapshot(): Promise<SystemSnapshot> {
  return invoke<SystemSnapshot>("get_system_snapshot");
}

export async function getProcessList(
  sortBy = "cpu",
  limit = 50,
): Promise<ProcessInfo[]> {
  return invoke<ProcessInfo[]>("get_process_list", {
    sortBy,
    limit,
  });
}

export async function killProcess(pid: number): Promise<void> {
  return invoke<void>("kill_process", { pid });
}

// === RAM ===

export async function getMemoryHistory(hours = 1): Promise<MemoryDataPoint[]> {
  return invoke<MemoryDataPoint[]>("get_memory_history", { hours });
}

export async function purgeInactiveMemory(): Promise<string> {
  return invoke<string>("purge_inactive_memory");
}

// === AI ===

export async function aiCheckConnection(): Promise<AiConnectionStatus> {
  return invoke<AiConnectionStatus>("ai_check_connection");
}

export async function aiChat(
  message: string,
  history: ChatMessage[],
): Promise<string> {
  return invoke<string>("ai_chat", { message, history });
}

export async function aiAnalyzeSystem(): Promise<string> {
  return invoke<string>("ai_analyze_system");
}

export async function aiSetApiKey(key: string): Promise<void> {
  return invoke<void>("ai_set_api_key", { key });
}

// === Optimizer ===

export async function getStartupItems(): Promise<StartupItem[]> {
  return invoke<StartupItem[]>("get_startup_items");
}

export async function getLaunchAgents(): Promise<LaunchAgent[]> {
  return invoke<LaunchAgent[]>("get_launch_agents");
}

export async function runMaintenance(
  scripts: string[],
): Promise<MaintenanceResult[]> {
  return invoke<MaintenanceResult[]>("run_maintenance", { scripts });
}

export async function flushDnsCache(): Promise<string> {
  return invoke<string>("flush_dns_cache");
}
