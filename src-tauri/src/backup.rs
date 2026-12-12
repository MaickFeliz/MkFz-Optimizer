use crate::models::BackupEntry;
use chrono::Utc;
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

fn backup_file_path() -> PathBuf {
    let base = dirs::config_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("mkfz-optimizer").join("backups.json")
}

pub fn load_backups() -> Vec<BackupEntry> {
    let path = backup_file_path();
    if !path.exists() {
        return Vec::new();
    }
    match fs::read_to_string(&path) {
        Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}

pub fn save_backups(entries: &[BackupEntry]) -> Result<(), String> {
    let path = backup_file_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("No se pudo crear directorio de backups: {}", e))?;
    }
    let json = serde_json::to_string_pretty(entries)
        .map_err(|e| format!("Error serializando backups: {}", e))?;
    fs::write(&path, json).map_err(|e| format!("Error escribiendo archivo de backups: {}", e))
}

/// Saves the original state for a tweak only if no backup already exists for that tweak
/// (preserving the true pre-optimization baseline).
pub fn record_backup_if_absent(
    tweak_id: &str,
    tweak_name: &str,
    previous_values: HashMap<String, Value>,
) -> Result<bool, String> {
    let mut entries = load_backups();
    if entries.iter().any(|b| b.tweak_id == tweak_id) {
        return Ok(false);
    }

    let entry = BackupEntry {
        id: format!("{}-{}", tweak_id, Utc::now().timestamp()),
        tweak_id: tweak_id.to_string(),
        tweak_name: tweak_name.to_string(),
        timestamp: Utc::now().to_rfc3339(),
        os: std::env::consts::OS.to_string(),
        previous_values,
    };

    entries.push(entry);
    save_backups(&entries)?;
    Ok(true)
}

pub fn get_backup_for_tweak(tweak_id: &str) -> Option<BackupEntry> {
    load_backups()
        .into_iter()
        .find(|b| b.tweak_id == tweak_id)
}

pub fn has_backup_for_tweak(tweak_id: &str) -> bool {
    load_backups().iter().any(|b| b.tweak_id == tweak_id)
}

pub fn remove_backup_for_tweak(tweak_id: &str) -> Result<(), String> {
    let mut entries = load_backups();
    entries.retain(|b| b.tweak_id != tweak_id);
    save_backups(&entries)
}

pub fn get_backup_dir_display() -> String {
    backup_file_path().to_string_lossy().to_string()
}

/// Creates a system-level restore snapshot:
/// - Windows: PowerShell System Restore Point (`Checkpoint-Computer`)
/// - Linux: Copies `/etc/sysctl.d/` and `/etc/sysctl.conf` to `~/.config/mkfz-optimizer/linux-snapshots/<timestamp>/`
pub fn create_system_snapshot(dry_run: bool) -> Result<(String, Vec<String>), String> {
    #[cfg(target_os = "windows")]
    {
        use crate::elevation::CREATE_NO_WINDOW;
        use std::os::windows::process::CommandExt;
        use std::process::Command;

        let script = r#"
            $drive = $env:SystemDrive
            Enable-ComputerRestore -Drive $drive -ErrorAction SilentlyContinue
            Checkpoint-Computer -Description 'MKFZ Optimizer Snapshot' -RestorePointType 'MODIFY_SETTINGS'
        "#;

        if dry_run {
            return Ok((
                "[SIMULACIÓN] Se crearía un Punto de Restauración de Windows.".into(),
                vec![
                    "[DRY-RUN] PowerShell: Enable-ComputerRestore -Drive $env:SystemDrive".into(),
                    "[DRY-RUN] PowerShell: Checkpoint-Computer -Description 'MKFZ Optimizer Snapshot'".into(),
                ],
            ));
        }

        let mut cmd = Command::new("powershell");
        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", script])
            .creation_flags(CREATE_NO_WINDOW);
        let out = cmd
            .output()
            .map_err(|e| format!("No se pudo ejecutar PowerShell: {}", e))?;

        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let mut logs = Vec::new();
        if !stdout.is_empty() {
            logs.push(stdout);
        }
        if !stderr.is_empty() {
            logs.push(stderr.clone());
        }

        if out.status.success() {
            logs.push("Punto de restauración 'MKFZ Optimizer Snapshot' creado correctamente.".into());
            Ok(("Punto de restauración de Windows creado.".into(), logs))
        } else {
            Err(format!(
                "No se pudo crear el punto de restauración (requiere Administrador y Windows permite 1 cada 24h por defecto): {}",
                stderr
            ))
        }
    }

    #[cfg(target_os = "linux")]
    {
        let ts = Utc::now().format("%Y%m%d-%H%M%S").to_string();
        let dest = dirs::config_dir()
            .or_else(dirs::home_dir)
            .unwrap_or_else(|| PathBuf::from("."))
            .join("mkfz-optimizer")
            .join("linux-snapshots")
            .join(&ts);

        if dry_run {
            return Ok((
                format!("[SIMULACIÓN] Se copiaría /etc/sysctl.d y /etc/sysctl.conf en {}", dest.display()),
                vec![format!("[DRY-RUN] mkdir -p {} && cp /etc/sysctl.conf /etc/sysctl.d/*", dest.display())],
            ));
        }

        fs::create_dir_all(&dest)
            .map_err(|e| format!("No se pudo crear carpeta de snapshot: {}", e))?;

        let mut logs = Vec::new();
        if PathBuf::from("/etc/sysctl.conf").exists() {
            if fs::copy("/etc/sysctl.conf", dest.join("sysctl.conf")).is_ok() {
                logs.push("Copiado /etc/sysctl.conf".into());
            }
        }
        if let Ok(entries) = fs::read_dir("/etc/sysctl.d") {
            let sub = dest.join("sysctl.d");
            let _ = fs::create_dir_all(&sub);
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_file() {
                    if let Some(name) = p.file_name() {
                        if fs::copy(&p, sub.join(name)).is_ok() {
                            logs.push(format!("Copiado {}", p.display()));
                        }
                    }
                }
            }
        }
        Ok((format!("Snapshot Linux guardado en {}", dest.display()), logs))
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        let _ = dry_run;
        Err("Snapshots no implementados en este sistema.".into())
    }
}
