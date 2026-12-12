use crate::backup::{
    get_backup_for_tweak, has_backup_for_tweak, record_backup_if_absent, remove_backup_for_tweak,
};
use crate::models::{ExecutionResult, RiskLevel, TweakCategory, TweakInfo, TweakStatus};
use serde_json::json;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SYSCTL_DROPIN_DIR: &str = "/etc/sysctl.d";

fn read_sysctl(key: &str) -> Option<String> {
    let proc_path = format!("/proc/sys/{}", key.replace('.', "/"));
    fs::read_to_string(proc_path)
        .ok()
        .map(|s| s.trim().to_string())
}

fn check_sysctl_pairs(pairs: &[(&str, &str)]) -> TweakStatus {
    let mut supported = 0usize;
    let mut matched = 0usize;
    for (k, expected) in pairs {
        if let Some(current) = read_sysctl(k) {
            supported += 1;
            if current == *expected {
                matched += 1;
            }
        }
    }
    if supported == 0 {
        return TweakStatus::Unsupported;
    }
    if matched == supported {
        TweakStatus::Applied
    } else if matched == 0 {
        TweakStatus::NotApplied
    } else {
        TweakStatus::Partial
    }
}

fn apply_sysctl_group(
    tweak_id: &str,
    tweak_name: &str,
    filename: &str,
    pairs: &[(&str, &str)],
    dry_run: bool,
) -> ExecutionResult {
    let conf_path = Path::new(SYSCTL_DROPIN_DIR).join(filename);
    let mut logs = Vec::new();

    if dry_run {
        logs.push(format!("[DRY-RUN] Escribiría {}", conf_path.display()));
        for (k, v) in pairs {
            logs.push(format!("[DRY-RUN]   {} = {}", k, v));
        }
        logs.push("[DRY-RUN] sysctl --system".into());
        return ExecutionResult {
            tweak_id: tweak_id.into(),
            action: "apply".into(),
            success: true,
            dry_run: true,
            message: format!("[SIMULACIÓN] Se aplicaría {} vía sysctl.", tweak_name),
            logs,
            new_status: check_sysctl_pairs(pairs),
        };
    }

    let mut prev = HashMap::new();
    for (k, _) in pairs {
        if let Some(cur) = read_sysctl(k) {
            prev.insert((*k).to_string(), json!(cur));
        }
    }
    let _ = record_backup_if_absent(tweak_id, tweak_name, prev);

    let mut content = format!("# Generado por MKFZ Optimizer ({})\n", tweak_id);
    for (k, v) in pairs {
        content.push_str(&format!("{} = {}\n", k, v));
    }

    if let Err(e) = fs::write(&conf_path, &content) {
        return ExecutionResult {
            tweak_id: tweak_id.into(),
            action: "apply".into(),
            success: false,
            dry_run: false,
            message: format!("No se pudo escribir {} (requiere permisos root): {}", conf_path.display(), e),
            logs,
            new_status: check_sysctl_pairs(pairs),
        };
    }
    logs.push(format!("Escrito {}", conf_path.display()));

    let mut all_ok = true;
    for (k, v) in pairs {
        match Command::new("sysctl").args(["-w", &format!("{}={}", k, v)]).output() {
            Ok(out) if out.status.success() => {
                logs.push(format!("OK sysctl {}={}", k, v));
            }
            Ok(out) => {
                all_ok = false;
                logs.push(format!(
                    "ERROR sysctl {}={}: {}",
                    k,
                    v,
                    String::from_utf8_lossy(&out.stderr).trim()
                ));
            }
            Err(e) => {
                all_ok = false;
                logs.push(format!("ERROR sysctl: {}", e));
            }
        }
    }

    ExecutionResult {
        tweak_id: tweak_id.into(),
        action: "apply".into(),
        success: all_ok,
        dry_run: false,
        message: if all_ok {
            format!("{} aplicado y persistido en {}.", tweak_name, filename)
        } else {
            "Algunos parámetros sysctl no fueron aceptados por tu kernel.".into()
        },
        logs,
        new_status: check_sysctl_pairs(pairs),
    }
}

fn revert_sysctl_group(
    tweak_id: &str,
    tweak_name: &str,
    filename: &str,
    pairs: &[(&str, &str)],
    dry_run: bool,
) -> ExecutionResult {
    let conf_path = Path::new(SYSCTL_DROPIN_DIR).join(filename);
    let mut logs = Vec::new();
    let backup = get_backup_for_tweak(tweak_id);

    if dry_run {
        logs.push(format!("[DRY-RUN] rm -f {}", conf_path.display()));
        if let Some(ref b) = backup {
            for (k, v) in &b.previous_values {
                if let Some(val) = v.as_str() {
                    logs.push(format!("[DRY-RUN] sysctl -w {}={}", k, val));
                }
            }
        }
        return ExecutionResult {
            tweak_id: tweak_id.into(),
            action: "revert".into(),
            success: true,
            dry_run: true,
            message: format!("[SIMULACIÓN] Se revertiría {}.", tweak_name),
            logs,
            new_status: check_sysctl_pairs(pairs),
        };
    }

    if conf_path.exists() {
        if let Err(e) = fs::remove_file(&conf_path) {
            return ExecutionResult {
                tweak_id: tweak_id.into(),
                action: "revert".into(),
                success: false,
                dry_run: false,
                message: format!("No se pudo eliminar {} (requiere root): {}", conf_path.display(), e),
                logs,
                new_status: check_sysctl_pairs(pairs),
            };
        }
        logs.push(format!("Eliminado {}", conf_path.display()));
    }

    if let Some(ref b) = backup {
        for (k, v) in &b.previous_values {
            if let Some(val) = v.as_str() {
                let _ = Command::new("sysctl")
                    .args(["-w", &format!("{}={}", k, val)])
                    .output();
                logs.push(format!("RESTAURADO {}={}", k, val));
            }
        }
    } else {
        let _ = Command::new("sysctl").arg("--system").output();
        logs.push("Recargada configuración sysctl del sistema.".into());
    }

    let _ = remove_backup_for_tweak(tweak_id);

    ExecutionResult {
        tweak_id: tweak_id.into(),
        action: "revert".into(),
        success: true,
        dry_run: false,
        message: format!("{} revertido correctamente.", tweak_name),
        logs,
        new_status: check_sysctl_pairs(pairs),
    }
}

fn check_cpu_governor() -> TweakStatus {
    let path = Path::new("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor");
    match fs::read_to_string(path) {
        Ok(val) => {
            if val.trim() == "performance" {
                TweakStatus::Applied
            } else {
                TweakStatus::NotApplied
            }
        }
        Err(_) => TweakStatus::Unsupported,
    }
}

fn set_cpu_governor(apply: bool, dry_run: bool) -> ExecutionResult {
    let target = if apply {
        "performance".to_string()
    } else {
        get_backup_for_tweak("linux_cpu_governor")
            .and_then(|b| b.previous_values.get("governor").and_then(|v| v.as_str().map(String::from)))
            .unwrap_or_else(|| "schedutil".to_string())
    };
    let action = if apply { "apply" } else { "revert" };
    let mut logs = Vec::new();

    if dry_run {
        logs.push(format!(
            "[DRY-RUN] Escribiría '{}' en /sys/devices/system/cpu/cpu*/cpufreq/scaling_governor",
            target
        ));
        return ExecutionResult {
            tweak_id: "linux_cpu_governor".into(),
            action: action.into(),
            success: true,
            dry_run: true,
            message: format!("[SIMULACIÓN] CPU Governor -> {}", target),
            logs,
            new_status: check_cpu_governor(),
        };
    }

    if apply {
        if let Ok(cur) = fs::read_to_string("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor") {
            let mut prev = HashMap::new();
            prev.insert("governor".into(), json!(cur.trim()));
            let _ = record_backup_if_absent("linux_cpu_governor", "CPU Governor Performance", prev);
        }
    }

    let mut written = 0usize;
    if let Ok(entries) = fs::read_dir("/sys/devices/system/cpu") {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("cpu") && name[3..].chars().all(|c| c.is_ascii_digit()) {
                let gov_file: PathBuf = entry.path().join("cpufreq/scaling_governor");
                if gov_file.exists() && fs::write(&gov_file, &target).is_ok() {
                    written += 1;
                }
            }
        }
    }

    if written > 0 {
        logs.push(format!("Governor '{}' aplicado en {} hilos CPU.", target, written));
        if !apply {
            let _ = remove_backup_for_tweak("linux_cpu_governor");
        }
    } else {
        logs.push("No se pudo escribir scaling_governor (requiere root o CPU sin cpufreq).".into());
    }

    ExecutionResult {
        tweak_id: "linux_cpu_governor".into(),
        action: action.into(),
        success: written > 0,
        dry_run: false,
        message: if written > 0 {
            format!("CPU Governor establecido en '{}'.", target)
        } else {
            "Error al cambiar CPU Governor (requiere permisos root).".into()
        },
        logs,
        new_status: check_cpu_governor(),
    }
}

fn check_systemd_enabled(unit: &str) -> TweakStatus {
    match Command::new("systemctl").args(["is-enabled", unit]).output() {
        Ok(out) => {
            let txt = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if txt == "enabled" {
                TweakStatus::Applied
            } else if txt.is_empty() {
                TweakStatus::Unsupported
            } else {
                TweakStatus::NotApplied
            }
        }
        Err(_) => TweakStatus::Unsupported,
    }
}

fn toggle_systemd_unit(tweak_id: &str, name: &str, unit: &str, enable: bool, dry_run: bool) -> ExecutionResult {
    let sub = if enable { "enable" } else { "disable" };
    let action = if enable { "apply" } else { "revert" };
    if dry_run {
        return ExecutionResult {
            tweak_id: tweak_id.into(),
            action: action.into(),
            success: true,
            dry_run: true,
            message: format!("[SIMULACIÓN] systemctl {} --now {}", sub, unit),
            logs: vec![format!("[DRY-RUN] systemctl {} --now {}", sub, unit)],
            new_status: check_systemd_enabled(unit),
        };
    }

    let mut logs = Vec::new();
    match Command::new("systemctl").args([sub, "--now", unit]).output() {
        Ok(out) => {
            let ok = out.status.success();
            logs.push(String::from_utf8_lossy(&out.stdout).trim().to_string());
            logs.push(String::from_utf8_lossy(&out.stderr).trim().to_string());
            if ok && enable {
                let mut prev = HashMap::new();
                prev.insert(unit.into(), json!("disabled"));
                let _ = record_backup_if_absent(tweak_id, name, prev);
            } else if ok && !enable {
                let _ = remove_backup_for_tweak(tweak_id);
            }
            ExecutionResult {
                tweak_id: tweak_id.into(),
                action: action.into(),
                success: ok,
                dry_run: false,
                message: if ok {
                    format!("Unidad {} actualizada ({}).", unit, sub)
                } else {
                    format!("No se pudo modificar {} (requiere root).", unit)
                },
                logs,
                new_status: check_systemd_enabled(unit),
            }
        }
        Err(e) => ExecutionResult {
            tweak_id: tweak_id.into(),
            action: action.into(),
            success: false,
            dry_run: false,
            message: format!("Error ejecutando systemctl: {}", e),
            logs,
            new_status: check_systemd_enabled(unit),
        },
    }
}

fn check_gnome_animations() -> TweakStatus {
    match Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "enable-animations"])
        .output()
    {
        Ok(out) if out.status.success() => {
            let txt = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if txt == "false" {
                TweakStatus::Applied
            } else {
                TweakStatus::NotApplied
            }
        }
        _ => TweakStatus::Unsupported,
    }
}

fn set_gnome_animations(disable: bool, dry_run: bool) -> ExecutionResult {
    let val = if disable { "false" } else { "true" };
    let action = if disable { "apply" } else { "revert" };
    if dry_run {
        return ExecutionResult {
            tweak_id: "linux_gnome_animations".into(),
            action: action.into(),
            success: true,
            dry_run: true,
            message: format!("[SIMULACIÓN] gsettings enable-animations {}", val),
            logs: vec![format!(
                "[DRY-RUN] gsettings set org.gnome.desktop.interface enable-animations {}",
                val
            )],
            new_status: check_gnome_animations(),
        };
    }

    match Command::new("gsettings")
        .args(["set", "org.gnome.desktop.interface", "enable-animations", val])
        .output()
    {
        Ok(out) if out.status.success() => {
            if disable {
                let mut prev = HashMap::new();
                prev.insert("enable-animations".into(), json!("true"));
                let _ = record_backup_if_absent("linux_gnome_animations", "Animaciones GNOME", prev);
            } else {
                let _ = remove_backup_for_tweak("linux_gnome_animations");
            }
            ExecutionResult {
                tweak_id: "linux_gnome_animations".into(),
                action: action.into(),
                success: true,
                dry_run: false,
                message: format!("Animaciones GNOME establecidas en {}.", val),
                logs: vec![format!("OK enable-animations = {}", val)],
                new_status: check_gnome_animations(),
            }
        }
        _ => ExecutionResult {
            tweak_id: "linux_gnome_animations".into(),
            action: action.into(),
            success: false,
            dry_run: false,
            message: "gsettings no disponible (solo aplica a entornos GNOME/GTK).".into(),
            logs: vec![],
            new_status: check_gnome_animations(),
        },
    }
}

const OPTIONAL_LINUX_SERVICES: &[&str] = &["ModemManager.service", "cups-browsed.service"];
const APPORT_SERVICES: &[&str] = &["apport.service", "whoopsie.service"];

fn check_services_off(units: &[&str]) -> TweakStatus {
    let mut existing = 0usize;
    let mut disabled = 0usize;
    for u in units {
        if let Ok(out) = Command::new("systemctl").args(["is-enabled", u]).output() {
            let txt = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !txt.is_empty() && !txt.contains("not-found") {
                existing += 1;
                if txt == "disabled" || txt == "masked" || txt == "static" {
                    disabled += 1;
                }
            }
        }
    }
    if existing == 0 {
        return TweakStatus::Unsupported;
    }
    if disabled == existing {
        TweakStatus::Applied
    } else if disabled == 0 {
        TweakStatus::NotApplied
    } else {
        TweakStatus::Partial
    }
}

fn toggle_services_off(
    tweak_id: &str,
    tweak_name: &str,
    units: &[&str],
    disable: bool,
    dry_run: bool,
) -> ExecutionResult {
    let sub = if disable { "disable" } else { "enable" };
    let action = if disable { "apply" } else { "revert" };
    let mut logs = Vec::new();

    if dry_run {
        for u in units {
            logs.push(format!("[DRY-RUN] systemctl {} --now {}", sub, u));
        }
        return ExecutionResult {
            tweak_id: tweak_id.into(),
            action: action.into(),
            success: true,
            dry_run: true,
            message: format!("[SIMULACIÓN] Se actualizaría {}.", tweak_name),
            logs,
            new_status: check_services_off(units),
        };
    }

    let mut changed = 0usize;
    for u in units {
        if let Ok(out) = Command::new("systemctl").args([sub, "--now", u]).output() {
            if out.status.success() {
                changed += 1;
                logs.push(format!("OK {} -> {}", u, sub));
            } else {
                logs.push(format!("Omitido/Error {}: {}", u, String::from_utf8_lossy(&out.stderr).trim()));
            }
        }
    }

    if changed > 0 && disable {
        let mut prev = HashMap::new();
        prev.insert("units".into(), json!(units));
        let _ = record_backup_if_absent(tweak_id, tweak_name, prev);
    } else if changed > 0 && !disable {
        let _ = remove_backup_for_tweak(tweak_id);
    }

    ExecutionResult {
        tweak_id: tweak_id.into(),
        action: action.into(),
        success: changed > 0,
        dry_run: false,
        message: if changed > 0 {
            format!("{} actualizado.", tweak_name)
        } else {
            "Servicios no instalados en tu distro o se requiere root.".into()
        },
        logs,
        new_status: check_services_off(units),
    }
}

const SYSCTL_MAX_MAP: &[(&str, &str)] = &[("vm.max_map_count", "2147483642")];
const SYSCTL_SPLIT_LOCK: &[(&str, &str)] = &[("kernel.split_lock_mitigate", "0")];
const SYSCTL_SWAPPINESS: &[(&str, &str)] = &[("vm.swappiness", "10"), ("vm.vfs_cache_pressure", "50")];
const SYSCTL_DIRTY: &[(&str, &str)] = &[("vm.dirty_ratio", "10"), ("vm.dirty_background_ratio", "5")];
const SYSCTL_BBR: &[(&str, &str)] = &[
    ("net.core.default_qdisc", "fq"),
    ("net.ipv4.tcp_congestion_control", "bbr"),
];

pub fn list_tweaks() -> Vec<TweakInfo> {
    vec![
        TweakInfo {
            id: "linux_max_map_count".into(),
            name: "Aumentar vm.max_map_count (Steam / Proton)".into(),
            description: "Eleva el límite de mapeos de memoria a 2147483642 (estándar SteamOS/Fedora) para evitar cierres en juegos modernos vía Proton/Wine.".into(),
            category: TweakCategory::Gaming,
            risk: RiskLevel::Safe,
            requires_admin: true,
            requires_reboot: false,
            status: check_sysctl_pairs(SYSCTL_MAX_MAP),
            details: vec!["/etc/sysctl.d/99-mkfz-maxmap.conf -> vm.max_map_count = 2147483642".into()],
            os: "linux".into(),
            has_backup: has_backup_for_tweak("linux_max_map_count"),
        },
        TweakInfo {
            id: "linux_split_lock".into(),
            name: "Desactivar Split-Lock Mitigate (FPS en Proton)".into(),
            description: "Evita la penalización artificial del kernel sobre instrucciones split-lock usadas por juegos de Windows ejecutados en Proton.".into(),
            category: TweakCategory::Gaming,
            risk: RiskLevel::Moderate,
            requires_admin: true,
            requires_reboot: false,
            status: check_sysctl_pairs(SYSCTL_SPLIT_LOCK),
            details: vec!["/etc/sysctl.d/99-mkfz-splitlock.conf -> kernel.split_lock_mitigate = 0".into()],
            os: "linux".into(),
            has_backup: has_backup_for_tweak("linux_split_lock"),
        },
        TweakInfo {
            id: "linux_cpu_governor".into(),
            name: "CPU Governor en Modo Performance".into(),
            description: "Mantiene los núcleos en su frecuencia óptima para reducir micro-stuttering y mejorar frametimes en juegos.".into(),
            category: TweakCategory::Gaming,
            risk: RiskLevel::Safe,
            requires_admin: true,
            requires_reboot: false,
            status: check_cpu_governor(),
            details: vec!["/sys/devices/system/cpu/cpu*/cpufreq/scaling_governor = performance".into()],
            os: "linux".into(),
            has_backup: has_backup_for_tweak("linux_cpu_governor"),
        },
        TweakInfo {
            id: "linux_swappiness".into(),
            name: "Optimizar Swappiness y Caché RAM".into(),
            description: "Reduce el intercambio agresivo a disco (vm.swappiness=10) y conserva mejor la caché de directorios/archivos (vfs_cache_pressure=50).".into(),
            category: TweakCategory::Performance,
            risk: RiskLevel::Safe,
            requires_admin: true,
            requires_reboot: false,
            status: check_sysctl_pairs(SYSCTL_SWAPPINESS),
            details: vec!["vm.swappiness = 10, vm.vfs_cache_pressure = 50".into()],
            os: "linux".into(),
            has_backup: has_backup_for_tweak("linux_swappiness"),
        },
        TweakInfo {
            id: "linux_dirty_ratios".into(),
            name: "Optimizar Caché de Escritura en Disco".into(),
            description: "Reduce tirones de I/O al vaciar páginas sucias en lotes más pequeños y frecuentes (dirty_ratio=10, dirty_background_ratio=5).".into(),
            category: TweakCategory::Performance,
            risk: RiskLevel::Safe,
            requires_admin: true,
            requires_reboot: false,
            status: check_sysctl_pairs(SYSCTL_DIRTY),
            details: vec!["vm.dirty_ratio = 10, vm.dirty_background_ratio = 5".into()],
            os: "linux".into(),
            has_backup: has_backup_for_tweak("linux_dirty_ratios"),
        },
        TweakInfo {
            id: "linux_fstrim_timer".into(),
            name: "Activar TRIM Automático para SSD (fstrim.timer)".into(),
            description: "Habilita el mantenimiento semanal de bloques en SSD/NVMe para conservar velocidad de escritura.".into(),
            category: TweakCategory::Performance,
            risk: RiskLevel::Safe,
            requires_admin: true,
            requires_reboot: false,
            status: check_systemd_enabled("fstrim.timer"),
            details: vec!["systemctl enable --now fstrim.timer".into()],
            os: "linux".into(),
            has_backup: has_backup_for_tweak("linux_fstrim_timer"),
        },
        TweakInfo {
            id: "linux_tcp_bbr".into(),
            name: "Activar Congestión TCP BBR + Fair Queue".into(),
            description: "Mejora estabilidad de red, latencia bajo carga y rendimiento de descargas usando el algoritmo BBR de Google en el kernel Linux.".into(),
            category: TweakCategory::Network,
            risk: RiskLevel::Safe,
            requires_admin: true,
            requires_reboot: false,
            status: check_sysctl_pairs(SYSCTL_BBR),
            details: vec!["net.core.default_qdisc = fq, net.ipv4.tcp_congestion_control = bbr".into()],
            os: "linux".into(),
            has_backup: has_backup_for_tweak("linux_tcp_bbr"),
        },
        TweakInfo {
            id: "linux_gnome_animations".into(),
            name: "Desactivar Animaciones de Escritorio (GNOME)".into(),
            description: "Elimina transiciones de ventanas en GNOME para una respuesta instantánea.".into(),
            category: TweakCategory::Interface,
            risk: RiskLevel::Safe,
            requires_admin: false,
            requires_reboot: false,
            status: check_gnome_animations(),
            details: vec!["gsettings set org.gnome.desktop.interface enable-animations false".into()],
            os: "linux".into(),
            has_backup: has_backup_for_tweak("linux_gnome_animations"),
        },
        TweakInfo {
            id: "linux_disable_apport".into(),
            name: "Desactivar Reportes de Telemetría (Apport / Whoopsie)".into(),
            description: "Apaga los demonios de reporte automático de fallos en distribuciones basadas en Ubuntu/Debian.".into(),
            category: TweakCategory::Privacy,
            risk: RiskLevel::Safe,
            requires_admin: true,
            requires_reboot: false,
            status: check_services_off(APPORT_SERVICES),
            details: vec!["systemctl disable --now apport.service whoopsie.service".into()],
            os: "linux".into(),
            has_backup: has_backup_for_tweak("linux_disable_apport"),
        },
        TweakInfo {
            id: "linux_disable_optional_services".into(),
            name: "Desactivar Servicios Opcionales (ModemManager / cups-browsed)".into(),
            description: "Acelera el arranque deteniendo servicios de módems celulares e impresoras de red automáticas si no los utilizas.".into(),
            category: TweakCategory::Services,
            risk: RiskLevel::Moderate,
            requires_admin: true,
            requires_reboot: false,
            status: check_services_off(OPTIONAL_LINUX_SERVICES),
            details: vec!["systemctl disable --now ModemManager.service cups-browsed.service".into()],
            os: "linux".into(),
            has_backup: has_backup_for_tweak("linux_disable_optional_services"),
        },
    ]
}

pub fn apply_tweak(tweak_id: &str, dry_run: bool) -> ExecutionResult {
    match tweak_id {
        "linux_max_map_count" => apply_sysctl_group(tweak_id, "vm.max_map_count Gaming", "99-mkfz-maxmap.conf", SYSCTL_MAX_MAP, dry_run),
        "linux_split_lock" => apply_sysctl_group(tweak_id, "Split-Lock Mitigate Off", "99-mkfz-splitlock.conf", SYSCTL_SPLIT_LOCK, dry_run),
        "linux_cpu_governor" => set_cpu_governor(true, dry_run),
        "linux_swappiness" => apply_sysctl_group(tweak_id, "Swappiness Optimizado", "99-mkfz-swappiness.conf", SYSCTL_SWAPPINESS, dry_run),
        "linux_dirty_ratios" => apply_sysctl_group(tweak_id, "Caché de Escritura Disco", "99-mkfz-dirty.conf", SYSCTL_DIRTY, dry_run),
        "linux_fstrim_timer" => toggle_systemd_unit(tweak_id, "TRIM Automático SSD", "fstrim.timer", true, dry_run),
        "linux_tcp_bbr" => apply_sysctl_group(tweak_id, "TCP BBR + FQ", "99-mkfz-bbr.conf", SYSCTL_BBR, dry_run),
        "linux_gnome_animations" => set_gnome_animations(true, dry_run),
        "linux_disable_apport" => toggle_services_off(tweak_id, "Reportes Apport/Whoopsie", APPORT_SERVICES, true, dry_run),
        "linux_disable_optional_services" => toggle_services_off(tweak_id, "Servicios Opcionales", OPTIONAL_LINUX_SERVICES, true, dry_run),
        _ => ExecutionResult {
            tweak_id: tweak_id.into(),
            action: "apply".into(),
            success: false,
            dry_run,
            message: format!("Tweak desconocido: {}", tweak_id),
            logs: vec![],
            new_status: TweakStatus::Unsupported,
        },
    }
}

pub fn revert_tweak(tweak_id: &str, dry_run: bool) -> ExecutionResult {
    match tweak_id {
        "linux_max_map_count" => revert_sysctl_group(tweak_id, "vm.max_map_count Gaming", "99-mkfz-maxmap.conf", SYSCTL_MAX_MAP, dry_run),
        "linux_split_lock" => revert_sysctl_group(tweak_id, "Split-Lock Mitigate Off", "99-mkfz-splitlock.conf", SYSCTL_SPLIT_LOCK, dry_run),
        "linux_cpu_governor" => set_cpu_governor(false, dry_run),
        "linux_swappiness" => revert_sysctl_group(tweak_id, "Swappiness Optimizado", "99-mkfz-swappiness.conf", SYSCTL_SWAPPINESS, dry_run),
        "linux_dirty_ratios" => revert_sysctl_group(tweak_id, "Caché de Escritura Disco", "99-mkfz-dirty.conf", SYSCTL_DIRTY, dry_run),
        "linux_fstrim_timer" => toggle_systemd_unit(tweak_id, "TRIM Automático SSD", "fstrim.timer", false, dry_run),
        "linux_tcp_bbr" => revert_sysctl_group(tweak_id, "TCP BBR + FQ", "99-mkfz-bbr.conf", SYSCTL_BBR, dry_run),
        "linux_gnome_animations" => set_gnome_animations(false, dry_run),
        "linux_disable_apport" => toggle_services_off(tweak_id, "Reportes Apport/Whoopsie", APPORT_SERVICES, false, dry_run),
        "linux_disable_optional_services" => toggle_services_off(tweak_id, "Servicios Opcionales", OPTIONAL_LINUX_SERVICES, false, dry_run),
        _ => ExecutionResult {
            tweak_id: tweak_id.into(),
            action: "revert".into(),
            success: false,
            dry_run,
            message: format!("Tweak desconocido: {}", tweak_id),
            logs: vec![],
            new_status: TweakStatus::Unsupported,
        },
    }
}
