# OnePurge → OnePurge Pro — Expansion Brief

## Vision

Transform OnePurge from a disk cleanup utility into a **full macOS system optimization platform** with AI-powered insights, real-time resource monitoring, RAM management, and intelligent performance tuning — while keeping the same lightweight, privacy-first philosophy.

**New tagline:** *"One app. Total system control."*

---

## New Capability Pillars

### Pillar 1: System Monitor (Real-Time Dashboard)

Live resource monitoring displayed in a unified dashboard and optional menu bar widget.

| Metric | Source (Rust) | Update Interval |
|--------|---------------|-----------------|
| CPU usage (per-core + aggregate) | `sysinfo` crate / `host_processor_info` | 1s |
| RAM usage (used / wired / compressed / cached) | `sysinfo` / `host_statistics64` | 1s |
| Swap pressure | `vm_stat` / sysctl | 2s |
| Disk I/O (read/write throughput) | `IOKit` / `iostat` | 2s |
| Network I/O (up/down throughput) | `sysinfo` / `netstat` | 2s |
| GPU usage (Apple Silicon) | `IOKit` `IOAccelerator` | 2s |
| Battery health & cycle count | `IOPowerSources` | 30s |
| Thermal state | `NSProcessInfo.thermalState` via Swift bridge | 5s |
| Fan speed (Intel Macs) | `SMC` access | 5s |

**Frontend:** Real-time line/area charts using a lightweight chart library (e.g., `uplot` or `lightweight-charts`). Sparkline widgets in a grid layout.

**Architecture:**
```
src-tauri/src/
  monitor/
    mod.rs              # Tauri event emitter, tick loop
    cpu.rs              # CPU sampling
    memory.rs           # RAM, swap, memory pressure
    disk_io.rs          # Disk throughput
    network.rs          # Network throughput
    gpu.rs              # GPU via IOKit (Apple Silicon)
    battery.rs          # Battery health
    thermal.rs          # Thermal throttling state
```

**Tauri Commands & Events:**
```rust
// Commands
#[tauri::command] fn get_system_snapshot() -> SystemSnapshot;
#[tauri::command] fn start_monitoring(interval_ms: u64);
#[tauri::command] fn stop_monitoring();

// Events (pushed to frontend via app_handle.emit)
"system://tick" → SystemSnapshot  // emitted every interval
```

**New Rust Crates:**
```toml
sysinfo = "0.33"            # Cross-platform system info
```

---

### Pillar 2: RAM Manager

Go beyond display — actively help users reclaim and manage memory.

#### Features

| Feature | Description | Safety |
|---------|-------------|--------|
| **Process List** | Sortable by RAM/CPU, grouped by app | Info |
| **Memory Hogs Detector** | Flag processes using >500MB or growing | Warning |
| **Kill Process** | Terminate runaway processes | User confirm |
| **RAM Pressure History** | Graph over 1h/6h/24h | Info |
| **Memory Leak Detector** | Track processes with monotonically increasing RSS over time | AI-assisted |
| **Inactive Memory Purge** | Call `sudo purge` equivalent to flush file cache | Green |
| **App Memory Profiles** | Per-app average/peak memory over time (stored in SQLite) | Info |

**Architecture:**
```
src-tauri/src/
  ram/
    mod.rs              # RAM manager coordinator
    processes.rs        # Process enumeration, sorting, kill
    pressure.rs         # Memory pressure tracking
    leak_detector.rs    # Heuristic leak detection
    history.rs          # SQLite-backed memory history
```

**Tauri Commands:**
```rust
#[tauri::command] fn get_process_list(sort_by: SortField) -> Vec<ProcessInfo>;
#[tauri::command] fn kill_process(pid: u32) -> Result<(), String>;
#[tauri::command] fn get_memory_pressure_history(hours: u32) -> Vec<MemoryDataPoint>;
#[tauri::command] fn purge_inactive_memory() -> Result<u64, String>; // bytes freed
```

---

### Pillar 3: Performance Optimizer

Intelligent system tuning that goes beyond monitoring.

#### Features

| Feature | Description | Implementation |
|---------|-------------|----------------|
| **Startup Items Manager** | List/disable login items | `LSSharedFileList` / `launchctl` |
| **Launch Agent/Daemon Viewer** | Show all LaunchAgents/Daemons with status | Walk `/Library/LaunchAgents`, `~/Library/LaunchAgents`, etc. |
| **Heavy App Detector** | Apps that consume disproportionate resources | Combine CPU + RAM + disk from `sysinfo` |
| **Scheduled Optimization** | Periodic cleanup + RAM purge on schedule | Tokio cron + Tauri background |
| **Maintenance Scripts** | Run macOS daily/weekly/monthly maintenance | `sudo periodic daily weekly monthly` |
| **DNS Cache Flush** | Flush DNS cache | `dscacheutil -flushcache` |
| **Spotlight Re-index** | Rebuild Spotlight index | `mdutil` commands |
| **Battery Optimization** | Recommend settings to extend battery life | Read power settings, suggest changes |

**Architecture:**
```
src-tauri/src/
  optimizer/
    mod.rs
    startup_items.rs    # Login item management
    launch_agents.rs    # LaunchAgent/Daemon enumeration
    maintenance.rs      # macOS maintenance scripts
    scheduler.rs        # Cron-like scheduled tasks
    recommendations.rs  # AI-generated optimization tips
```

---

### Pillar 4: AI Engine (NVIDIA Cloud API)

AI-powered intelligence layer using **NVIDIA's NIM API** — OpenAI-compatible endpoint, no local model download, high-quality responses from frontier models.

#### API Configuration

```
NVIDIA_API_KEY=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
NVIDIA_LLM_BASE_URL=https://integrate.api.nvidia.com/v1
```

#### Verified Available Models (tested April 2026)

| Model | Size | Use Case in OnePurge | Speed |
|-------|------|---------------------|-------|
| `meta/llama-3.1-8b-instruct` | 8B | **Fast tasks**: quick process summaries, simple Q&A, status descriptions | ⚡ Fast |
| `meta/llama-3.3-70b-instruct` | 70B | **Primary model**: system analysis, cleanup plans, chat, diagnostics | 🟢 Good |
| `mistralai/mistral-nemotron` | — | **Structured output**: JSON generation, optimization recommendations | 🟢 Good |
| `google/gemma-3-27b-it` | 27B | **Backup/alternative**: good balance of speed and quality | 🟢 Good |
| `qwen/qwen3-next-80b-a3b-instruct` | 80B (3B active) | **Efficient large model**: MoE architecture, strong reasoning | 🟢 Good |
| `nvidia/nemotron-3-super-120b-a12b` | 120B (12B active) | **Deep analysis**: complex performance diagnosis, pattern learning | 🟡 Slower |

#### Model Selection Strategy

```
┌─────────────────────────────────────────┐
│          OnePurge AI Router             │
├─────────────────────────────────────────┤
│                                         │
│  Simple/Fast tasks ──► llama-3.1-8b     │
│    • Process name descriptions          │
│    • Quick status summaries             │
│    • Simple yes/no classifications      │
│                                         │
│  Primary tasks ──► llama-3.3-70b        │
│    • System analysis & diagnosis        │
│    • Chat conversations                 │
│    • Cleanup plan generation            │
│    • Memory leak analysis               │
│                                         │
│  Structured output ──► mistral-nemotron │
│    • JSON optimization recommendations  │
│    • Categorized action lists           │
│                                         │
│  Deep analysis ──► nemotron-3-super     │
│    • Complex multi-factor diagnosis     │
│    • Usage pattern learning             │
│    • Detailed performance reports       │
│                                         │
│  Fallback chain:                        │
│  primary → gemma-3-27b → qwen3 → 8b    │
└─────────────────────────────────────────┘
```

#### AI Features

| AI Feature | Model Used | Input | Output |
|------------|-----------|-------|--------|
| **Smart Cleanup Suggestions** | llama-3.3-70b | Scan results + usage patterns | "You haven't opened Xcode in 3 months. Its 12GB of simulators are safe to remove." |
| **Memory Leak Analysis** | llama-3.3-70b | Process RSS history | "Chrome Helper (pid 1234) has grown from 200MB to 1.8GB over 2 hours — likely a tab leak." |
| **Performance Diagnosis** | nemotron-3-super | CPU/RAM/thermal snapshots | "Your system is thermal throttling. Top consumers: Docker (45% CPU), Chrome (30% CPU)." |
| **Optimization Plan** | llama-3.3-70b | Full system state | Personalized step-by-step plan with estimated impact |
| **Natural Language Query** | llama-3.3-70b | User question | "What's using my RAM?" → formatted answer with process list |
| **Quick Summaries** | llama-3.1-8b | Single metric/process | Brief one-liner descriptions for UI tooltips |
| **Usage Pattern Learning** | nemotron-3-super | Historical scan/cleanup data | "You typically accumulate 5GB of build caches per week." |
| **Structured Recommendations** | mistral-nemotron | System state | JSON array of prioritized actions with impact scores |

#### AI Architecture

```
src-tauri/src/
  ai/
    mod.rs              # AI engine coordinator + model router
    client.rs           # NVIDIA API client (OpenAI-compatible HTTP)
    context.rs          # System state → prompt builder
    prompts.rs          # Prompt templates for each feature
    suggestions.rs      # Generate cleanup/optimization suggestions
    chat.rs             # Natural language Q&A about system state
    patterns.rs         # Usage pattern analysis
    router.rs           # Model selection based on task type
```

#### API Integration Details

The NVIDIA NIM endpoint is **OpenAI-compatible**, so the Rust client is straightforward:

```rust
// Simple reqwest-based client — no special SDK needed
pub struct NvidiaAiClient {
    http: reqwest::Client,
    api_key: String,
    base_url: String,  // https://integrate.api.nvidia.com/v1
}

impl NvidiaAiClient {
    pub async fn chat(
        &self,
        model: &str,
        messages: Vec<ChatMessage>,
        max_tokens: u32,
        temperature: f32,
    ) -> Result<String> {
        // POST /v1/chat/completions
        // Standard OpenAI request/response format
    }

    pub async fn chat_stream(
        &self,
        model: &str,
        messages: Vec<ChatMessage>,
    ) -> Result<impl Stream<Item = String>> {
        // SSE streaming for real-time chat UI
    }
}
```

#### Privacy & Security

- **API key stored in**: macOS Keychain (via `security` CLI or `keychain-services` crate), never in plaintext config
- **What's sent**: Aggregated system metrics only (CPU %, RAM %, process names/sizes, category totals). **Never** file contents, paths with usernames, or personal data
- **Data sanitization**: All prompts pass through a sanitizer that strips home directory paths, replaces usernames with `<user>`, and removes any PII patterns
- **Offline fallback**: When no internet, AI features gracefully degrade — rule-based recommendations still work, chat shows "AI unavailable, connect to use"
- **User control**: AI can be fully disabled in settings. All API calls logged in audit log

#### New Rust Crates (for AI)

```toml
reqwest = { version = "0.12", features = ["json", "stream"] }  # HTTP client for NVIDIA API
futures = "0.3"                                                  # Async streaming
```

No heavy ML crates needed — the inference runs on NVIDIA's servers.

---

## New Data Models

### Rust Models

```rust
// src-tauri/src/models/monitor.rs
pub struct SystemSnapshot {
    pub timestamp: i64,
    pub cpu: CpuSnapshot,
    pub memory: MemorySnapshot,
    pub disk_io: DiskIoSnapshot,
    pub network: NetworkSnapshot,
    pub gpu: Option<GpuSnapshot>,
    pub battery: Option<BatterySnapshot>,
    pub thermal_state: ThermalState,
}

pub struct CpuSnapshot {
    pub usage_percent: f64,           // aggregate
    pub per_core: Vec<f64>,           // per-core usage
    pub frequency_mhz: u64,
    pub process_count: u32,
    pub thread_count: u32,
}

pub struct MemorySnapshot {
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub wired_bytes: u64,
    pub compressed_bytes: u64,
    pub cached_bytes: u64,
    pub swap_used_bytes: u64,
    pub swap_total_bytes: u64,
    pub pressure: MemoryPressure,     // nominal, warning, critical
}

pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub cpu_percent: f64,
    pub memory_bytes: u64,
    pub disk_read_bytes: u64,
    pub disk_write_bytes: u64,
    pub status: ProcessStatus,
    pub started_at: i64,
    pub parent_pid: Option<u32>,
    pub is_system: bool,
}

pub struct OptimizationRecommendation {
    pub id: String,
    pub title: String,
    pub description: String,
    pub impact: Impact,               // high, medium, low
    pub category: OptCategory,        // storage, memory, cpu, startup, battery
    pub action: OptAction,            // the concrete action to take
    pub estimated_savings: String,    // "~2.3 GB" or "~15% CPU" 
    pub ai_generated: bool,
}
```

### TypeScript Types

```typescript
// src/lib/types.ts (additions)

export interface SystemSnapshot {
  timestamp: number;
  cpu: CpuSnapshot;
  memory: MemorySnapshot;
  disk_io: DiskIoSnapshot;
  network: NetworkSnapshot;
  gpu: GpuSnapshot | null;
  battery: BatterySnapshot | null;
  thermal_state: "nominal" | "fair" | "serious" | "critical";
}

export interface ProcessInfo {
  pid: number;
  name: string;
  cpu_percent: number;
  memory_bytes: number;
  status: string;
  is_system: boolean;
}

export interface AiInsight {
  id: string;
  title: string;
  description: string;
  impact: "high" | "medium" | "low";
  category: "storage" | "memory" | "cpu" | "startup" | "battery";
  action_label: string;
  action_command: string;
}

export interface ChatMessage {
  role: "user" | "assistant";
  content: string;
  timestamp: number;
}
```

---

## New Frontend Architecture

### Navigation Overhaul

Current: `scan | audit | guide` tabs
New: Full sidebar navigation with distinct pages.

```
┌─────────────────────────────────────────────────┐
│ 🔲 OnePurge Pro                        ─ □ ✕   │
├──────────┬──────────────────────────────────────┤
│          │                                      │
│ 📊 Dash  │   [Active Page Content]              │
│ 🗄 Disk  │                                      │
│ 🧠 RAM   │                                      │
│ ⚡ CPU    │                                      │
│ 🔧 Opt   │                                      │
│ 🤖 AI    │                                      │
│ 📋 Log   │                                      │
│ ❓ Guide │                                      │
│          │                                      │
│ ── ── ── │                                      │
│ ⚙ Set   │                                      │
├──────────┴──────────────────────────────────────┤
│ [Menu Bar Widget: CPU 23% | RAM 67% | 48GB free]│
└─────────────────────────────────────────────────┘
```

### New Pages

| Page | Description |
|------|-------------|
| **Dashboard** | At-a-glance: CPU, RAM, disk sparklines, top 3 AI recommendations, quick-clean button |
| **Disk** | Current scan view (existing) + storage breakdown donut chart |
| **RAM** | Process list (sortable), memory pressure graph, purge button |
| **CPU** | Per-core usage, top processes, thermal state indicator |
| **Optimizer** | Startup items, launch agents, maintenance actions, battery tips |
| **AI Assistant** | Chat interface + proactive insights feed |
| **Audit Log** | Existing audit log (expanded with optimization actions) |
| **Guide** | Existing guide (expanded with new categories) |
| **Settings** | Theme, monitoring interval, AI model selection, auto-cleanup schedule |

### New Frontend Dependencies

```json
{
  "dependencies": {
    "react-router-dom": "^7.x",       // Client-side routing
    "uplot": "^1.6",                   // Lightweight real-time charts
    "lucide-react": "^0.x",           // Icon set
    "@tanstack/react-table": "^8.x"   // Sortable process tables
  }
}
```

---

## New Tauri Commands Summary

### Monitor
```rust
start_monitoring(interval_ms: u64)
stop_monitoring()
get_system_snapshot() -> SystemSnapshot
```

### RAM
```rust
get_process_list(sort_by: String, limit: u32) -> Vec<ProcessInfo>
kill_process(pid: u32) -> Result<()>
purge_inactive_memory() -> Result<u64>
get_memory_history(hours: u32) -> Vec<MemoryDataPoint>
```

### Optimizer
```rust
get_startup_items() -> Vec<StartupItem>
toggle_startup_item(id: String, enabled: bool) -> Result<()>
get_launch_agents() -> Vec<LaunchAgent>
run_maintenance(scripts: Vec<String>) -> Result<String>
flush_dns_cache() -> Result<()>
get_optimization_recommendations() -> Vec<OptimizationRecommendation>
```

### AI
```rust
ai_analyze_system() -> Vec<AiInsight>
ai_chat(message: String, history: Vec<ChatMessage>) -> String  // streams via events
ai_get_cleanup_plan() -> CleanupPlan
ai_check_connection() -> AiConnectionStatus
ai_set_api_key(key: String) -> Result<()>  // stores in macOS Keychain
ai_get_available_models() -> Vec<AiModel>  // fetches from NVIDIA /v1/models
```

---

## Database Schema Additions

```sql
-- Memory pressure history (sampled every 30s, kept for 7 days)
CREATE TABLE memory_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    timestamp INTEGER NOT NULL,
    used_bytes INTEGER NOT NULL,
    wired_bytes INTEGER NOT NULL,
    compressed_bytes INTEGER NOT NULL,
    swap_bytes INTEGER NOT NULL,
    pressure TEXT NOT NULL  -- 'nominal', 'warning', 'critical'
);

-- Process memory tracking (for leak detection)
CREATE TABLE process_snapshots (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    pid INTEGER NOT NULL,
    name TEXT NOT NULL,
    memory_bytes INTEGER NOT NULL,
    cpu_percent REAL NOT NULL,
    timestamp INTEGER NOT NULL
);

-- Optimization actions log
CREATE TABLE optimization_log (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    action_type TEXT NOT NULL,
    description TEXT NOT NULL,
    performed_at INTEGER NOT NULL,
    result TEXT NOT NULL,  -- 'success', 'failed', 'skipped'
    details TEXT  -- JSON blob
);

-- AI chat history
CREATE TABLE ai_conversations (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    role TEXT NOT NULL,   -- 'user' or 'assistant'
    content TEXT NOT NULL,
    timestamp INTEGER NOT NULL
);

-- Usage patterns (for AI learning)
CREATE TABLE usage_patterns (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    pattern_type TEXT NOT NULL,
    data TEXT NOT NULL,   -- JSON blob
    recorded_at INTEGER NOT NULL
);

-- Scheduled tasks
CREATE TABLE scheduled_tasks (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    task_type TEXT NOT NULL,
    cron_expr TEXT NOT NULL,
    enabled INTEGER NOT NULL DEFAULT 1,
    last_run INTEGER,
    next_run INTEGER
);
```

---

## Implementation Phases

### Phase 1: System Monitor (2-3 weeks)
**Goal:** Ship real-time CPU/RAM/disk/network monitoring.

1. Add `sysinfo` crate
2. Build `monitor/` module with tick loop + Tauri event emission
3. Build Dashboard page with sparkline charts
4. Add menu bar widget showing live stats
5. Add process list view (sorted by CPU/RAM)

**Result:** OnePurge becomes a system monitor + disk cleaner.

### Phase 2: RAM Manager (1-2 weeks)
**Goal:** Active memory management.

1. Build process kill command with confirmation UI
2. Add memory pressure history (SQLite + chart)
3. Add inactive memory purge via `sudo purge`
4. Add memory leak heuristic detector
5. Expand process list with memory growth indicators

**Result:** Users can monitor and manage memory.

### Phase 3: Performance Optimizer (2-3 weeks)
**Goal:** System tuning capabilities.

1. Build startup items manager (enumerate + toggle)
2. Build LaunchAgent/Daemon viewer
3. Add macOS maintenance script runner
4. Add DNS flush, Spotlight re-index utilities
5. Build optimization recommendations engine (rule-based)
6. Add scheduled task system

**Result:** Full system optimization toolkit.

### Phase 4: AI Engine via NVIDIA NIM (2-3 weeks)
**Goal:** Cloud AI-powered insights via NVIDIA API.

1. Build `reqwest`-based NVIDIA API client (OpenAI-compatible `/v1/chat/completions`)
2. Implement model router (8B for fast tasks, 70B for analysis, nemotron for structured output)
3. Build system state → prompt context builder with PII sanitization
4. Store API key in macOS Keychain (not plaintext)
5. Implement AI insights feed (proactive recommendations)
6. Implement AI chat with SSE streaming for real-time responses
7. Add AI-generated cleanup plans
8. Add offline fallback (rule-based recommendations when no internet)

**Verified models:** `meta/llama-3.3-70b-instruct` (primary), `meta/llama-3.1-8b-instruct` (fast), `mistralai/mistral-nemotron` (structured), `nvidia/nemotron-3-super-120b-a12b` (deep analysis)

**Result:** AI assistant that understands your system — no local model download, no app bloat.

### Phase 5: Polish & Ship (1-2 weeks)
1. Unified settings page
2. Onboarding flow for new features
3. Menu bar app with quick actions
4. Notification system for alerts (high RAM, thermal throttle)
5. Auto-update mechanism
6. Performance optimization of the app itself

---

## Updated Project Structure

```
src-tauri/src/
  main.rs
  lib.rs
  
  # Existing (storage)
  scanner/           # Disk scan recipes
  classifier/        # Safety classification
  cleanup/           # Cleanup executors
  
  # New
  monitor/           # Real-time system monitoring
    mod.rs
    cpu.rs
    memory.rs
    disk_io.rs
    network.rs
    gpu.rs
    battery.rs
    thermal.rs
  ram/               # RAM management
    mod.rs
    processes.rs
    pressure.rs
    leak_detector.rs
    history.rs
  optimizer/         # System optimization
    mod.rs
    startup_items.rs
    launch_agents.rs
    maintenance.rs
    scheduler.rs
    recommendations.rs
  ai/                # AI engine
    mod.rs
    inference.rs
    context.rs
    suggestions.rs
    chat.rs
    patterns.rs
  
  # Existing (shared)
  commands/          # Tauri IPC handlers (expanded)
    mod.rs
    scan.rs
    cleanup.rs
    audit.rs
    monitor.rs       # new
    ram.rs           # new
    optimizer.rs     # new
    ai.rs            # new
  db/                # SQLite layer (expanded)
    mod.rs
    audit_repo.rs
    scan_cache_repo.rs
    monitor_repo.rs  # new
    optimizer_repo.rs # new
    ai_repo.rs       # new
  models/            # Domain models (expanded)
    mod.rs
    scan.rs
    cleanup.rs
    audit.rs
    safety.rs
    monitor.rs       # new
    process.rs       # new
    optimizer.rs     # new
    ai.rs            # new

src/
  App.tsx
  components/
    layout/
      Sidebar.tsx          # new
      MenuBarWidget.tsx    # new
    dashboard/
      Dashboard.tsx        # new
      Sparkline.tsx        # new
      QuickActions.tsx     # new
    disk/                  # existing scan components moved here
      ScanView.tsx
      CategoryCard.tsx
      ScanItem.tsx
      CleanupBar.tsx
      ...
    ram/
      ProcessList.tsx      # new
      MemoryChart.tsx      # new
      PurgeButton.tsx      # new
    cpu/
      CpuView.tsx          # new
      CoreGrid.tsx         # new
    optimizer/
      StartupItems.tsx     # new
      LaunchAgents.tsx     # new
      MaintenancePanel.tsx # new
    ai/
      AiChat.tsx           # new
      InsightsFeed.tsx     # new
      CleanupPlan.tsx      # new
    shared/
      Header.tsx
      SafetyBadge.tsx
      EmptyState.tsx
      ...
  lib/
    api.ts                 # expanded with new invoke calls
    types.ts               # expanded with new types
    stores/
      scan.ts
      cleanup.ts
      audit.ts
      theme.ts
      monitor.ts           # new - real-time system data
      ram.ts               # new - process list, memory management
      optimizer.ts         # new - startup items, maintenance
      ai.ts                # new - chat, insights
```

---

## Updated Cargo.toml Dependencies

```toml
[dependencies]
# Existing
tauri = { version = "2", features = [] }
tauri-plugin-shell = "2"
tauri-plugin-log = "2"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
rusqlite = { version = "0.32", features = ["bundled"] }
walkdir = "2"
tokio = { version = "1", features = ["full"] }
anyhow = "1"
dirs = "5"
sha2 = "0.10"
chrono = { version = "0.4", features = ["serde"] }
log = "0.4"

# New - System Monitoring
sysinfo = "0.33"

# New - AI (NVIDIA Cloud API)
reqwest = { version = "0.12", features = ["json", "stream"] }
futures = "0.3"

# New - Scheduling
cron = "0.13"

[features]
default = []
```

---

## Permissions & Capabilities

Update `src-tauri/capabilities/default.json`:

```json
{
  "permissions": [
    "core:default",
    "shell:allow-open",
    "shell:allow-execute",      // For Docker CLI, xcrun, brew, kill, purge
    "process:allow-exit",
    "notification:default",     // For alerts
    "tray:default",             // For menu bar widget
    "autostart:default",        // For launch-at-login option
    "fs:allow-read",            // For LaunchAgent enumeration
    "fs:allow-exists"
  ]
}
```

---

## Risk Mitigation

| Risk | Mitigation |
|------|------------|
| NVIDIA API downtime | Fallback chain: primary model → gemma-3-27b → qwen3 → 8b → rule-based |
| API key security | Store in macOS Keychain, never in config files or source |
| PII in prompts | Sanitize all prompts: strip home paths, usernames, personal filenames |
| API costs / rate limits | Cache recent AI responses in SQLite (TTL-based). Batch system snapshots into single prompts |
| No internet | Graceful degradation to rule-based recommendations. AI features show "offline" badge |
| Process kill causing issues | Never allow killing system processes. Require double-confirm |
| `sudo purge` privilege | Use AppleScript `do shell script ... with administrator privileges` |
| Memory pressure misreporting | Cross-validate `sysinfo` with `vm_stat` output |
| Feature creep | Phase-gate strictly. Each phase ships independently |
| Performance of monitoring loop | Profile tick loop. Batch SQLite writes. Drop frames if UI can't keep up |

---

## Success Metrics

- **Phase 1:** Dashboard loads in <200ms. Charts render at 60fps with 1s updates
- **Phase 2:** Process list shows within 500ms. Memory freed accurately reported
- **Phase 3:** All startup items detected. Maintenance scripts complete without error
- **Phase 4:** AI responds in <3s locally. Suggestions are actionable 80%+ of the time
- **Overall:** App RAM usage stays under 80MB (excluding AI model)
