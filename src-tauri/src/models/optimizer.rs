use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartupItem {
    pub id: String,
    pub name: String,
    pub path: String,
    pub kind: StartupItemKind,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StartupItemKind {
    LoginItem,
    LaunchAgent,
    LaunchDaemon,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaunchAgent {
    pub label: String,
    pub path: String,
    pub program: Option<String>,
    pub is_running: bool,
    pub kind: LaunchAgentKind,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LaunchAgentKind {
    UserAgent,
    GlobalAgent,
    GlobalDaemon,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizationRecommendation {
    pub id: String,
    pub title: String,
    pub description: String,
    pub impact: super::ai::Impact,
    pub category: super::ai::InsightCategory,
    pub estimated_savings: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaintenanceResult {
    pub script: String,
    pub success: bool,
    pub output: String,
}
