use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TweakCategory {
    Gaming,
    Performance,
    Network,
    Privacy,
    Services,
    Interface,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RiskLevel {
    Safe,
    Moderate,
    Advanced,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TweakStatus {
    Applied,
    NotApplied,
    Partial,
    Unsupported,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TweakInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: TweakCategory,
    pub risk: RiskLevel,
    pub requires_admin: bool,
    pub requires_reboot: bool,
    pub status: TweakStatus,
    pub details: Vec<String>,
    pub os: String,
    pub has_backup: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemOverview {
    pub os_family: String,
    pub os_name: String,
    pub os_version: String,
    pub kernel_version: String,
    pub hostname: String,
    pub cpu_brand: String,
    pub cpu_cores: usize,
    pub cpu_usage: f32,
    pub ram_total_gb: f64,
    pub ram_used_gb: f64,
    pub ram_usage_percent: f32,
    pub disk_total_gb: f64,
    pub disk_used_gb: f64,
    pub disk_usage_percent: f32,
    pub uptime_hours: f64,
    pub is_elevated: bool,
    pub is_laptop: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExecutionResult {
    pub tweak_id: String,
    pub action: String,
    pub success: bool,
    pub dry_run: bool,
    pub message: String,
    pub logs: Vec<String>,
    pub new_status: TweakStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupEntry {
    pub id: String,
    pub tweak_id: String,
    pub tweak_name: String,
    pub timestamp: String,
    pub os: String,
    pub previous_values: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub badge: String,
    pub tweak_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanTarget {
    pub id: String,
    pub name: String,
    pub description: String,
    pub path_hint: String,
    pub size_bytes: u64,
    pub file_count: u64,
    pub requires_admin: bool,
    pub safe: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanResult {
    pub target_id: String,
    pub success: bool,
    pub dry_run: bool,
    pub freed_bytes: u64,
    pub files_removed: u64,
    pub message: String,
    pub logs: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RamDetails {
    pub os_family: String,
    pub total_bytes: u64,
    pub active_used_bytes: u64,
    pub cached_standby_bytes: u64,
    pub free_bytes: u64,
    pub available_bytes: u64,
    pub commit_used_bytes: u64,
    pub commit_limit_bytes: u64,
    pub usage_percent: f32,
    pub process_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RamActionInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub technical_cmd: String,
    pub recommended: bool,
    pub requires_admin: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RamCleanResult {
    pub action_id: String,
    pub success: bool,
    pub dry_run: bool,
    pub freed_bytes: u64,
    pub cache_cleared_bytes: u64,
    pub message: String,
    pub logs: Vec<String>,
    pub before: RamDetails,
    pub after: RamDetails,
}
