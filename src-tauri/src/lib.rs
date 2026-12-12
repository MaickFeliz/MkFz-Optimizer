mod backup;
mod cleaner;
mod elevation;
mod models;
mod system_info;
mod tweaks;

use models::{
    BackupEntry, CleanResult, CleanTarget, ExecutionResult, ProfileInfo, SystemOverview, TweakInfo,
};

#[tauri::command]
fn get_system_overview() -> SystemOverview {
    system_info::get_system_overview()
}

#[tauri::command]
fn list_tweaks() -> Vec<TweakInfo> {
    tweaks::list_tweaks()
}

#[tauri::command]
fn list_profiles() -> Vec<ProfileInfo> {
    tweaks::list_profiles()
}

#[tauri::command]
fn apply_tweak(tweak_id: String, dry_run: bool) -> ExecutionResult {
    tweaks::apply_tweak(&tweak_id, dry_run)
}

#[tauri::command]
fn revert_tweak(tweak_id: String, dry_run: bool) -> ExecutionResult {
    tweaks::revert_tweak(&tweak_id, dry_run)
}

#[tauri::command]
fn apply_batch_tweaks(tweak_ids: Vec<String>, dry_run: bool) -> Vec<ExecutionResult> {
    tweak_ids
        .into_iter()
        .map(|id| tweaks::apply_tweak(&id, dry_run))
        .collect()
}

#[tauri::command]
fn revert_all_backed_up(dry_run: bool) -> Vec<ExecutionResult> {
    let entries = backup::load_backups();
    entries
        .into_iter()
        .map(|entry| tweaks::revert_tweak(&entry.tweak_id, dry_run))
        .collect()
}

#[tauri::command]
fn list_backups() -> Vec<BackupEntry> {
    backup::load_backups()
}

#[tauri::command]
fn get_backup_path() -> String {
    backup::get_backup_dir_display()
}

#[tauri::command]
fn create_system_snapshot(dry_run: bool) -> Result<(String, Vec<String>), String> {
    backup::create_system_snapshot(dry_run)
}

#[tauri::command]
fn scan_cleaner() -> Vec<CleanTarget> {
    cleaner::scan_clean_targets()
}

#[tauri::command]
fn run_cleaner(target_ids: Vec<String>, dry_run: bool) -> Vec<CleanResult> {
    target_ids
        .into_iter()
        .map(|id| cleaner::run_clean_target(&id, dry_run))
        .collect()
}

#[tauri::command]
fn request_elevation() -> Result<String, String> {
    elevation::relaunch_elevated()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_system_overview,
            list_tweaks,
            list_profiles,
            apply_tweak,
            revert_tweak,
            apply_batch_tweaks,
            revert_all_backed_up,
            list_backups,
            get_backup_path,
            create_system_snapshot,
            scan_cleaner,
            run_cleaner,
            request_elevation,
        ])
        .run(tauri::generate_context!())
        .expect("Error ejecutando MKFZ Optimizer");
}
