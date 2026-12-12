use crate::backup::{
    get_backup_for_tweak, has_backup_for_tweak, record_backup_if_absent, remove_backup_for_tweak,
};
use crate::elevation::CREATE_NO_WINDOW;
use crate::models::{ExecutionResult, RiskLevel, TweakCategory, TweakInfo, TweakStatus};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::os::windows::process::CommandExt;
use std::process::Command;
use winreg::enums::*;
use winreg::RegKey;

#[derive(Clone, Copy)]
enum Hive {
    Hklm,
    Hkcu,
}

impl Hive {
    fn open(&self) -> RegKey {
        match self {
            Hive::Hklm => RegKey::predef(HKEY_LOCAL_MACHINE),
            Hive::Hkcu => RegKey::predef(HKEY_CURRENT_USER),
        }
    }

    fn prefix(&self) -> &'static str {
        match self {
            Hive::Hklm => "HKLM",
            Hive::Hkcu => "HKCU",
        }
    }
}

#[derive(Clone, Copy)]
enum RegVal {
    Dword(u32),
    Sz(&'static str),
}

impl RegVal {
    fn display(&self) -> String {
        match self {
            RegVal::Dword(v) => format!("REG_DWORD = {}", v),
            RegVal::Sz(s) => format!("REG_SZ = \"{}\"", s),
        }
    }
}

#[derive(Clone, Copy)]
struct RegSpec {
    hive: Hive,
    path: &'static str,
    name: &'static str,
    target: RegVal,
    default_on_revert: Option<RegVal>,
}

impl RegSpec {
    fn key_id(&self) -> String {
        format!("{}\\{}\\{}", self.hive.prefix(), self.path, self.name)
    }
}

fn read_reg_value(spec: &RegSpec) -> Option<Value> {
    let root = spec.hive.open();
    let key = root.open_subkey_with_flags(spec.path, KEY_READ).ok()?;
    match spec.target {
        RegVal::Dword(_) => key
            .get_value::<u32, _>(spec.name)
            .ok()
            .map(|v| json!({ "type": "dword", "value": v })),
        RegVal::Sz(_) => key
            .get_value::<String, _>(spec.name)
            .ok()
            .map(|v| json!({ "type": "sz", "value": v })),
    }
}

fn reg_matches(spec: &RegSpec) -> bool {
    let root = spec.hive.open();
    let Ok(key) = root.open_subkey_with_flags(spec.path, KEY_READ) else {
        return false;
    };
    match spec.target {
        RegVal::Dword(expected) => key
            .get_value::<u32, _>(spec.name)
            .map(|v| v == expected)
            .unwrap_or(false),
        RegVal::Sz(expected) => key
            .get_value::<String, _>(spec.name)
            .map(|v| v.eq_ignore_ascii_case(expected))
            .unwrap_or(false),
    }
}

fn check_reg_specs(specs: &[RegSpec]) -> TweakStatus {
    if specs.is_empty() {
        return TweakStatus::Unsupported;
    }
    let matched = specs.iter().filter(|s| reg_matches(s)).count();
    if matched == specs.len() {
        TweakStatus::Applied
    } else if matched == 0 {
        TweakStatus::NotApplied
    } else {
        TweakStatus::Partial
    }
}

fn write_reg_val(hive: Hive, path: &str, name: &str, val: RegVal) -> Result<(), String> {
    let root = hive.open();
    let (key, _) = root
        .create_subkey(path)
        .map_err(|e| format!("No se pudo abrir/crear {}\\{}: {}", hive.prefix(), path, e))?;
    match val {
        RegVal::Dword(v) => key
            .set_value(name, &v)
            .map_err(|e| format!("Error escribiendo DWORD {}: {}", name, e)),
        RegVal::Sz(s) => key
            .set_value(name, &s)
            .map_err(|e| format!("Error escribiendo SZ {}: {}", name, e)),
    }
}

fn delete_reg_val(hive: Hive, path: &str, name: &str) -> Result<(), String> {
    let root = hive.open();
    if let Ok(key) = root.open_subkey_with_flags(path, KEY_SET_VALUE) {
        let _ = key.delete_value(name);
    }
    Ok(())
}

fn apply_reg_specs(
    tweak_id: &str,
    tweak_name: &str,
    specs: &[RegSpec],
    dry_run: bool,
) -> ExecutionResult {
    let mut logs = Vec::new();

    if dry_run {
        for s in specs {
            logs.push(format!(
                "[DRY-RUN] SET {}\\{} -> {} ({})",
                s.hive.prefix(),
                s.path,
                s.name,
                s.target.display()
            ));
        }
        return ExecutionResult {
            tweak_id: tweak_id.into(),
            action: "apply".into(),
            success: true,
            dry_run: true,
            message: format!("[SIMULACIÓN] Se aplicarían {} claves de registro.", specs.len()),
            logs,
            new_status: check_reg_specs(specs),
        };
    }

    let mut previous = HashMap::new();
    for s in specs {
        let prev = read_reg_value(s).unwrap_or(Value::Null);
        previous.insert(s.key_id(), prev);
    }
    if let Ok(created) = record_backup_if_absent(tweak_id, tweak_name, previous) {
        if created {
            logs.push("Backup automático del estado original guardado en backups.json.".into());
        }
    }

    let mut errors = Vec::new();
    for s in specs {
        match write_reg_val(s.hive, s.path, s.name, s.target) {
            Ok(_) => logs.push(format!(
                "OK {}\\{} -> {} ({})",
                s.hive.prefix(),
                s.path,
                s.name,
                s.target.display()
            )),
            Err(e) => {
                logs.push(format!("ERROR: {}", e));
                errors.push(e);
            }
        }
    }

    let status = check_reg_specs(specs);
    if errors.is_empty() {
        ExecutionResult {
            tweak_id: tweak_id.into(),
            action: "apply".into(),
            success: true,
            dry_run: false,
            message: format!("{} aplicado correctamente.", tweak_name),
            logs,
            new_status: status,
        }
    } else {
        ExecutionResult {
            tweak_id: tweak_id.into(),
            action: "apply".into(),
            success: false,
            dry_run: false,
            message: format!(
                "Se produjeron {} errores (¿ejecutando como Administrador?).",
                errors.len()
            ),
            logs,
            new_status: status,
        }
    }
}

fn backup_matches_target(v: &Value, target: RegVal) -> bool {
    let Some(map) = v.as_object() else {
        return false;
    };
    let typ = map.get("type").and_then(|t| t.as_str()).unwrap_or("");
    match target {
        RegVal::Dword(expected) => {
            typ == "dword"
                && map
                    .get("value")
                    .and_then(|n| n.as_u64())
                    .map(|n| n as u32 == expected)
                    .unwrap_or(false)
        }
        RegVal::Sz(expected) => {
            typ == "sz"
                && map
                    .get("value")
                    .and_then(|s| s.as_str())
                    .map(|s| s.eq_ignore_ascii_case(expected))
                    .unwrap_or(false)
        }
    }
}

fn revert_reg_specs(tweak_id: &str, tweak_name: &str, specs: &[RegSpec], dry_run: bool) -> ExecutionResult {
    let mut logs = Vec::new();
    let backup = get_backup_for_tweak(tweak_id);

    if dry_run {
        for s in specs {
            let use_backup = backup
                .as_ref()
                .and_then(|b| b.previous_values.get(&s.key_id()))
                .filter(|v| !backup_matches_target(v, s.target));
            if let Some(v) = use_backup {
                if v.is_null() {
                    logs.push(format!(
                        "[DRY-RUN] DELETE {}\\{} -> {} (no existía originalmente)",
                        s.hive.prefix(),
                        s.path,
                        s.name
                    ));
                } else {
                    logs.push(format!(
                        "[DRY-RUN] RESTORE {}\\{} -> {} = {}",
                        s.hive.prefix(),
                        s.path,
                        s.name,
                        v
                    ));
                }
            } else if let Some(def) = s.default_on_revert {
                logs.push(format!(
                    "[DRY-RUN] DEFAULT {}\\{} -> {} ({})",
                    s.hive.prefix(),
                    s.path,
                    s.name,
                    def.display()
                ));
            } else {
                logs.push(format!(
                    "[DRY-RUN] DELETE {}\\{} -> {}",
                    s.hive.prefix(),
                    s.path,
                    s.name
                ));
            }
        }
        return ExecutionResult {
            tweak_id: tweak_id.into(),
            action: "revert".into(),
            success: true,
            dry_run: true,
            message: format!("[SIMULACIÓN] Se revertiría {}.", tweak_name),
            logs,
            new_status: check_reg_specs(specs),
        };
    }

    let mut errors = Vec::new();
    for s in specs {
        let usable_backup = backup
            .as_ref()
            .and_then(|b| b.previous_values.get(&s.key_id()))
            .filter(|v| !backup_matches_target(v, s.target));

        let res = if let Some(v) = usable_backup {
            match v {
                Value::Object(map) => {
                    let typ = map.get("type").and_then(|t| t.as_str()).unwrap_or("");
                    if typ == "dword" {
                        if let Some(n) = map.get("value").and_then(|v| v.as_u64()) {
                            write_reg_val(s.hive, s.path, s.name, RegVal::Dword(n as u32))
                        } else {
                            delete_reg_val(s.hive, s.path, s.name)
                        }
                    } else if typ == "sz" {
                        if let Some(st) = map.get("value").and_then(|v| v.as_str()) {
                            let root = s.hive.open();
                            root.create_subkey(s.path)
                                .and_then(|(k, _)| k.set_value(s.name, &st))
                                .map_err(|e| format!("Error restaurando SZ {}: {}", s.name, e))
                        } else {
                            delete_reg_val(s.hive, s.path, s.name)
                        }
                    } else {
                        delete_reg_val(s.hive, s.path, s.name)
                    }
                }
                _ => delete_reg_val(s.hive, s.path, s.name),
            }
        } else if let Some(def) = s.default_on_revert {
            write_reg_val(s.hive, s.path, s.name, def)
        } else {
            delete_reg_val(s.hive, s.path, s.name)
        };

        match res {
            Ok(_) => logs.push(format!("RESTAURADO {}\\{} -> {}", s.hive.prefix(), s.path, s.name)),
            Err(e) => {
                logs.push(format!("ERROR: {}", e));
                errors.push(e);
            }
        }
    }

    if errors.is_empty() {
        let _ = remove_backup_for_tweak(tweak_id);
    }

    ExecutionResult {
        tweak_id: tweak_id.into(),
        action: "revert".into(),
        success: errors.is_empty(),
        dry_run: false,
        message: if errors.is_empty() {
            format!("{} revertido correctamente.", tweak_name)
        } else {
            format!("{} errores al revertir (¿ejecutando como Administrador?).", errors.len())
        },
        logs,
        new_status: check_reg_specs(specs),
    }
}

fn run_cmd(program: &str, args: &[&str]) -> Result<(bool, String, String), String> {
    let mut cmd = Command::new(program);
    cmd.args(args).creation_flags(CREATE_NO_WINDOW);
    let out = cmd
        .output()
        .map_err(|e| format!("No se pudo ejecutar {}: {}", program, e))?;
    Ok((
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).trim().to_string(),
        String::from_utf8_lossy(&out.stderr).trim().to_string(),
    ))
}

// ============================================================
// DECLARATIVE REGISTRY TWEAK DEFINITIONS (BUG-FIXED FROM .BAT)
// ============================================================

const SPEC_GAME_MODE: &[RegSpec] = &[RegSpec {
    hive: Hive::Hkcu,
    path: r"Software\Microsoft\GameBar",
    name: "AutoGameModeEnabled",
    target: RegVal::Dword(1),
    default_on_revert: Some(RegVal::Dword(0)),
}];

const SPEC_HAGS: &[RegSpec] = &[RegSpec {
    hive: Hive::Hklm,
    path: r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
    name: "HwSchMode",
    target: RegVal::Dword(2),
    default_on_revert: Some(RegVal::Dword(1)),
}];

const SPEC_DISABLE_GAMEDVR: &[RegSpec] = &[
    RegSpec {
        hive: Hive::Hkcu,
        path: r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
        name: "AppCaptureEnabled",
        target: RegVal::Dword(0),
        default_on_revert: Some(RegVal::Dword(1)),
    },
    RegSpec {
        hive: Hive::Hkcu,
        path: r"System\GameConfigStore",
        name: "GameDVR_Enabled",
        target: RegVal::Dword(0),
        default_on_revert: Some(RegVal::Dword(1)),
    },
    RegSpec {
        hive: Hive::Hklm,
        path: r"SOFTWARE\Policies\Microsoft\Windows\GameDVR",
        name: "AllowGameDVR",
        target: RegVal::Dword(0),
        default_on_revert: None,
    },
];

const SPEC_FULLSCREEN_OPT: &[RegSpec] = &[
    RegSpec {
        hive: Hive::Hkcu,
        path: r"System\GameConfigStore",
        name: "GameDVR_DXGIHonorFSEWindowsCompatible",
        target: RegVal::Dword(1),
        default_on_revert: Some(RegVal::Dword(0)),
    },
    RegSpec {
        hive: Hive::Hkcu,
        path: r"System\GameConfigStore",
        name: "GameDVR_FSEBehaviorMode",
        target: RegVal::Dword(2),
        default_on_revert: Some(RegVal::Dword(0)),
    },
];

const SPEC_MULTIMEDIA_GAMING: &[RegSpec] = &[
    RegSpec {
        hive: Hive::Hklm,
        path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile",
        name: "SystemResponsiveness",
        target: RegVal::Dword(10),
        default_on_revert: Some(RegVal::Dword(20)),
    },
    RegSpec {
        hive: Hive::Hklm,
        path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games",
        name: "GPU Priority",
        target: RegVal::Dword(8),
        default_on_revert: Some(RegVal::Dword(8)),
    },
    RegSpec {
        hive: Hive::Hklm,
        path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games",
        name: "Priority",
        target: RegVal::Dword(6),
        default_on_revert: Some(RegVal::Dword(2)),
    },
    RegSpec {
        hive: Hive::Hklm,
        path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games",
        name: "Scheduling Category",
        target: RegVal::Sz("High"),
        default_on_revert: Some(RegVal::Sz("Medium")),
    },
    RegSpec {
        hive: Hive::Hklm,
        path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games",
        name: "SFIO Priority",
        target: RegVal::Sz("High"),
        default_on_revert: Some(RegVal::Sz("Normal")),
    },
    RegSpec {
        hive: Hive::Hklm,
        path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games",
        name: "Background Only",
        target: RegVal::Sz("False"),
        default_on_revert: Some(RegVal::Sz("False")),
    },
];

// Safe IFEO CpuPriorityClass = 6 (Above Normal) for standalone games ONLY.
// Excludes javaw.exe, obs64.exe, svchost.exe and MsMpEng.exe so Minecraft + TikTok LIVE Studio / OBS never starve each other or DWM!
const SPEC_IFEO_GAMES: &[RegSpec] = &[
    RegSpec {
        hive: Hive::Hklm,
        path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\cs2.exe\PerfOptions",
        name: "CpuPriorityClass",
        target: RegVal::Dword(6),
        default_on_revert: None,
    },
    RegSpec {
        hive: Hive::Hklm,
        path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\FortniteClient-Win64-Shipping.exe\PerfOptions",
        name: "CpuPriorityClass",
        target: RegVal::Dword(6),
        default_on_revert: None,
    },
    RegSpec {
        hive: Hive::Hklm,
        path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\VALORANT-Win64-Shipping.exe\PerfOptions",
        name: "CpuPriorityClass",
        target: RegVal::Dword(6),
        default_on_revert: None,
    },
    RegSpec {
        hive: Hive::Hklm,
        path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\GTA5.exe\PerfOptions",
        name: "CpuPriorityClass",
        target: RegVal::Dword(6),
        default_on_revert: None,
    },
    RegSpec {
        hive: Hive::Hklm,
        path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\Minecraft.Windows.exe\PerfOptions",
        name: "CpuPriorityClass",
        target: RegVal::Dword(6),
        default_on_revert: None,
    },
];

const SPEC_NETWORK_THROTTLING: &[RegSpec] = &[RegSpec {
    hive: Hive::Hklm,
    path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile",
    name: "NetworkThrottlingIndex",
    target: RegVal::Dword(0xFFFF_FFFF),
    default_on_revert: Some(RegVal::Dword(10)),
}];

const SPEC_TELEMETRY_REG: &[RegSpec] = &[
    RegSpec {
        hive: Hive::Hklm,
        path: r"SOFTWARE\Policies\Microsoft\Windows\DataCollection",
        name: "AllowTelemetry",
        target: RegVal::Dword(0),
        default_on_revert: None,
    },
    RegSpec {
        hive: Hive::Hklm,
        path: r"SOFTWARE\Policies\Microsoft\Windows\DataCollection",
        name: "DoNotShowFeedbackNotifications",
        target: RegVal::Dword(1),
        default_on_revert: None,
    },
    RegSpec {
        hive: Hive::Hkcu,
        path: r"SOFTWARE\Microsoft\Siuf\Rules",
        name: "NumberOfSIUFInPeriod",
        target: RegVal::Dword(0),
        default_on_revert: None,
    },
    RegSpec {
        hive: Hive::Hkcu,
        path: r"SOFTWARE\Policies\Microsoft\Windows\CloudContent",
        name: "DisableTailoredExperiencesWithDiagnosticData",
        target: RegVal::Dword(1),
        default_on_revert: None,
    },
    RegSpec {
        hive: Hive::Hklm,
        path: r"SOFTWARE\Policies\Microsoft\Windows\AdvertisingInfo",
        name: "DisabledByGroupPolicy",
        target: RegVal::Dword(1),
        default_on_revert: None,
    },
    RegSpec {
        hive: Hive::Hklm,
        path: r"SOFTWARE\Microsoft\Windows\Windows Error Reporting",
        name: "Disabled",
        target: RegVal::Dword(1),
        default_on_revert: Some(RegVal::Dword(0)),
    },
];

const SPEC_WIFI_SENSE: &[RegSpec] = &[
    RegSpec {
        hive: Hive::Hklm,
        path: r"SOFTWARE\Microsoft\PolicyManager\default\WiFi\AllowWiFiHotSpotReporting",
        name: "Value",
        target: RegVal::Dword(0),
        default_on_revert: Some(RegVal::Dword(1)),
    },
    RegSpec {
        hive: Hive::Hklm,
        path: r"SOFTWARE\Microsoft\PolicyManager\default\WiFi\AllowAutoConnectToWiFiSenseHotspots",
        name: "Value",
        target: RegVal::Dword(0),
        default_on_revert: Some(RegVal::Dword(1)),
    },
];

// Bug-fixed Background Apps (original .bat wrote to Authentication\LogonUI by mistake!)
const SPEC_BACKGROUND_APPS: &[RegSpec] = &[
    RegSpec {
        hive: Hive::Hkcu,
        path: r"Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications",
        name: "GlobalUserDisabled",
        target: RegVal::Dword(1),
        default_on_revert: Some(RegVal::Dword(0)),
    },
    RegSpec {
        hive: Hive::Hklm,
        path: r"SOFTWARE\Policies\Microsoft\Windows\AppPrivacy",
        name: "LetAppsRunInBackground",
        target: RegVal::Dword(2),
        default_on_revert: None,
    },
];

// Bug-fixed Visual Performance (MenuShowDelay is REG_SZ, not overwritten with REG_DWORD!)
const SPEC_VISUAL_PERF: &[RegSpec] = &[
    RegSpec {
        hive: Hive::Hkcu,
        path: r"SOFTWARE\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        name: "EnableTransparency",
        target: RegVal::Dword(0),
        default_on_revert: Some(RegVal::Dword(1)),
    },
    RegSpec {
        hive: Hive::Hkcu,
        path: r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
        name: "TaskbarAnimations",
        target: RegVal::Dword(0),
        default_on_revert: Some(RegVal::Dword(1)),
    },
    RegSpec {
        hive: Hive::Hkcu,
        path: r"Software\Microsoft\Windows\DWM",
        name: "EnableAeroPeek",
        target: RegVal::Dword(0),
        default_on_revert: Some(RegVal::Dword(1)),
    },
    RegSpec {
        hive: Hive::Hkcu,
        path: r"Control Panel\Desktop",
        name: "MenuShowDelay",
        target: RegVal::Sz("50"),
        default_on_revert: Some(RegVal::Sz("400")),
    },
];

const SPEC_CLEAN_TASKBAR: &[RegSpec] = &[
    RegSpec {
        hive: Hive::Hkcu,
        path: r"SOFTWARE\Policies\Microsoft\Windows\Windows Feeds",
        name: "EnableFeeds",
        target: RegVal::Dword(0),
        default_on_revert: None,
    },
    RegSpec {
        hive: Hive::Hkcu,
        path: r"Software\Microsoft\Windows\CurrentVersion\Feeds",
        name: "ShellFeedsTaskbarViewMode",
        target: RegVal::Dword(2),
        default_on_revert: Some(RegVal::Dword(0)),
    },
    RegSpec {
        hive: Hive::Hkcu,
        path: r"Software\Microsoft\Windows\CurrentVersion\Policies\Explorer",
        name: "HideSCAMeetNow",
        target: RegVal::Dword(1),
        default_on_revert: None,
    },
    RegSpec {
        hive: Hive::Hkcu,
        path: r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
        name: "TaskbarDa",
        target: RegVal::Dword(0),
        default_on_revert: Some(RegVal::Dword(1)),
    },
];

const SPEC_LONG_PATHS: &[RegSpec] = &[RegSpec {
    hive: Hive::Hklm,
    path: r"SYSTEM\CurrentControlSet\Control\FileSystem",
    name: "LongPathsEnabled",
    target: RegVal::Dword(1),
    default_on_revert: Some(RegVal::Dword(0)),
}];

// Safe Windows Update control via official Group Policy — NEVER renames System32 DLLs!
const SPEC_UPDATES_NOTIFY_ONLY: &[RegSpec] = &[
    RegSpec {
        hive: Hive::Hklm,
        path: r"SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU",
        name: "NoAutoUpdate",
        target: RegVal::Dword(0),
        default_on_revert: None,
    },
    RegSpec {
        hive: Hive::Hklm,
        path: r"SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU",
        name: "AUOptions",
        target: RegVal::Dword(2),
        default_on_revert: None,
    },
    RegSpec {
        hive: Hive::Hklm,
        path: r"SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU",
        name: "NoAutoRebootWithLoggedOnUsers",
        target: RegVal::Dword(1),
        default_on_revert: None,
    },
];

// ============================================================
// CUSTOM COMMAND TWEAKS (POWER PLAN, TEREDO, TASKS, SERVICES)
// ============================================================

const HIGH_PERF_GUID: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";
const BALANCED_GUID: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";

fn check_high_perf_power() -> TweakStatus {
    match run_cmd("powercfg", &["/getactivescheme"]) {
        Ok((true, stdout, _)) => {
            let lower = stdout.to_lowercase();
            if lower.contains(HIGH_PERF_GUID)
                || lower.contains("e9a42b02-d5df-448d-aa00-03f14749eb61")
            {
                TweakStatus::Applied
            } else {
                TweakStatus::NotApplied
            }
        }
        _ => TweakStatus::Unsupported,
    }
}

fn apply_high_perf_power(dry_run: bool) -> ExecutionResult {
    if dry_run {
        return ExecutionResult {
            tweak_id: "win_high_perf_power".into(),
            action: "apply".into(),
            success: true,
            dry_run: true,
            message: "[SIMULACIÓN] Se activaría el plan de energía Alto Rendimiento.".into(),
            logs: vec![format!("[DRY-RUN] powercfg /setactive {}", HIGH_PERF_GUID)],
            new_status: check_high_perf_power(),
        };
    }

    let mut logs = Vec::new();
    if let Ok((true, out, _)) = run_cmd("powercfg", &["/getactivescheme"]) {
        let mut prev = HashMap::new();
        prev.insert("active_scheme_raw".into(), json!(out));
        let _ = record_backup_if_absent("win_high_perf_power", "Plan de Energía Alto Rendimiento", prev);
    }

    // Only duplicate if High Performance GUID is not already present (prevents duplicate plans)
    let has_high_perf = run_cmd("powercfg", &["/list"])
        .map(|(_, out, _)| out.to_lowercase().contains(HIGH_PERF_GUID))
        .unwrap_or(false);
    if !has_high_perf {
        let _ = run_cmd("powercfg", &["/duplicatescheme", HIGH_PERF_GUID]);
    }
    match run_cmd("powercfg", &["/setactive", HIGH_PERF_GUID]) {
        Ok((true, out, _)) => {
            if !out.is_empty() {
                logs.push(out);
            }
            logs.push("Plan de energía cambiado a Alto Rendimiento.".into());
            ExecutionResult {
                tweak_id: "win_high_perf_power".into(),
                action: "apply".into(),
                success: true,
                dry_run: false,
                message: "Plan de energía Alto Rendimiento activado.".into(),
                logs,
                new_status: check_high_perf_power(),
            }
        }
        Ok((false, out, err)) => {
            logs.push(out);
            logs.push(err);
            ExecutionResult {
                tweak_id: "win_high_perf_power".into(),
                action: "apply".into(),
                success: false,
                dry_run: false,
                message: "No se pudo activar el plan (algunos portátiles con Modern Standby restringen planes clásicos).".into(),
                logs,
                new_status: check_high_perf_power(),
            }
        }
        Err(e) => ExecutionResult {
            tweak_id: "win_high_perf_power".into(),
            action: "apply".into(),
            success: false,
            dry_run: false,
            message: e,
            logs,
            new_status: check_high_perf_power(),
        },
    }
}

fn revert_high_perf_power(dry_run: bool) -> ExecutionResult {
    if dry_run {
        return ExecutionResult {
            tweak_id: "win_high_perf_power".into(),
            action: "revert".into(),
            success: true,
            dry_run: true,
            message: "[SIMULACIÓN] Se restauraría el plan Equilibrado.".into(),
            logs: vec![format!("[DRY-RUN] powercfg /setactive {}", BALANCED_GUID)],
            new_status: check_high_perf_power(),
        };
    }

    let mut logs = Vec::new();
    match run_cmd("powercfg", &["/setactive", BALANCED_GUID]) {
        Ok((ok, out, err)) => {
            if !out.is_empty() {
                logs.push(out);
            }
            if !err.is_empty() {
                logs.push(err);
            }
            if ok {
                let _ = remove_backup_for_tweak("win_high_perf_power");
            }
            ExecutionResult {
                tweak_id: "win_high_perf_power".into(),
                action: "revert".into(),
                success: ok,
                dry_run: false,
                message: if ok {
                    "Plan de energía restaurado a Equilibrado.".into()
                } else {
                    "No se pudo restaurar el plan Equilibrado.".into()
                },
                logs,
                new_status: check_high_perf_power(),
            }
        }
        Err(e) => ExecutionResult {
            tweak_id: "win_high_perf_power".into(),
            action: "revert".into(),
            success: false,
            dry_run: false,
            message: e,
            logs,
            new_status: check_high_perf_power(),
        },
    }
}

fn check_teredo_disabled() -> TweakStatus {
    match run_cmd("netsh", &["interface", "teredo", "show", "state"]) {
        Ok((true, out, _)) => {
            let lower = out.to_lowercase();
            if lower.contains("disabled") || lower.contains("deshabilitado") {
                TweakStatus::Applied
            } else {
                TweakStatus::NotApplied
            }
        }
        _ => TweakStatus::NotApplied,
    }
}

fn set_teredo(disable: bool, dry_run: bool) -> ExecutionResult {
    let state = if disable { "disabled" } else { "default" };
    let action = if disable { "apply" } else { "revert" };
    if dry_run {
        return ExecutionResult {
            tweak_id: "win_disable_teredo".into(),
            action: action.into(),
            success: true,
            dry_run: true,
            message: format!("[SIMULACIÓN] netsh interface teredo set state {}", state),
            logs: vec![format!("[DRY-RUN] netsh interface teredo set state {}", state)],
            new_status: check_teredo_disabled(),
        };
    }

    match run_cmd("netsh", &["interface", "teredo", "set", "state", state]) {
        Ok((ok, out, err)) => {
            let mut logs = Vec::new();
            if !out.is_empty() {
                logs.push(out);
            }
            if !err.is_empty() {
                logs.push(err);
            }
            if ok && disable {
                let mut prev = HashMap::new();
                prev.insert("teredo".into(), json!("default"));
                let _ = record_backup_if_absent("win_disable_teredo", "Desactivar Túnel Teredo", prev);
            } else if ok && !disable {
                let _ = remove_backup_for_tweak("win_disable_teredo");
            }
            ExecutionResult {
                tweak_id: "win_disable_teredo".into(),
                action: action.into(),
                success: ok,
                dry_run: false,
                message: if ok {
                    format!("Teredo establecido en '{}'.", state)
                } else {
                    "Error cambiando estado de Teredo (requiere Administrador).".into()
                },
                logs,
                new_status: check_teredo_disabled(),
            }
        }
        Err(e) => ExecutionResult {
            tweak_id: "win_disable_teredo".into(),
            action: action.into(),
            success: false,
            dry_run: false,
            message: e,
            logs: vec![],
            new_status: check_teredo_disabled(),
        },
    }
}

const TELEMETRY_TASKS: &[&str] = &[
    r"\Microsoft\Windows\Application Experience\Microsoft Compatibility Appraiser",
    r"\Microsoft\Windows\Application Experience\ProgramDataUpdater",
    r"\Microsoft\Windows\Autochk\Proxy",
    r"\Microsoft\Windows\Customer Experience Improvement Program\Consolidator",
    r"\Microsoft\Windows\Customer Experience Improvement Program\UsbCeip",
    r"\Microsoft\Windows\DiskDiagnostic\Microsoft-Windows-DiskDiagnosticDataCollector",
    r"\Microsoft\Windows\Feedback\Siuf\DmClient",
    r"\Microsoft\Windows\Feedback\Siuf\DmClientOnScenarioDownload",
    r"\Microsoft\Windows\Windows Error Reporting\QueueReporting",
    r"\Microsoft\Windows\Maps\MapsUpdateTask",
];

fn check_telemetry_tasks() -> TweakStatus {
    // Lightweight check via first key task using schtasks /Query
    let mut disabled = 0usize;
    let mut checked = 0usize;
    for task in TELEMETRY_TASKS.iter().take(4) {
        if let Ok((true, out, _)) = run_cmd("schtasks", &["/Query", "/TN", task, "/FO", "LIST"]) {
            checked += 1;
            let lower = out.to_lowercase();
            if lower.contains("disabled") || lower.contains("deshabilitado") {
                disabled += 1;
            }
        }
    }
    if checked == 0 {
        return TweakStatus::NotApplied;
    }
    if disabled == checked {
        TweakStatus::Applied
    } else if disabled == 0 {
        TweakStatus::NotApplied
    } else {
        TweakStatus::Partial
    }
}

fn set_telemetry_tasks(disable: bool, dry_run: bool) -> ExecutionResult {
    let flag = if disable { "/Disable" } else { "/Enable" };
    let action = if disable { "apply" } else { "revert" };
    let mut logs = Vec::new();

    if dry_run {
        for task in TELEMETRY_TASKS {
            logs.push(format!("[DRY-RUN] schtasks /Change /TN \"{}\" {}", task, flag));
        }
        return ExecutionResult {
            tweak_id: "win_telemetry_tasks".into(),
            action: action.into(),
            success: true,
            dry_run: true,
            message: format!(
                "[SIMULACIÓN] Se procesarían {} tareas de telemetría ({}).",
                TELEMETRY_TASKS.len(),
                flag
            ),
            logs,
            new_status: check_telemetry_tasks(),
        };
    }

    if disable {
        let mut prev = HashMap::new();
        prev.insert("tasks".into(), json!(TELEMETRY_TASKS));
        let _ = record_backup_if_absent("win_telemetry_tasks", "Desactivar Tareas de Telemetría", prev);
    }

    let mut ok_count = 0usize;
    for task in TELEMETRY_TASKS {
        match run_cmd("schtasks", &["/Change", "/TN", task, flag]) {
            Ok((true, _, _)) => {
                ok_count += 1;
                logs.push(format!("OK {} {}", task, flag));
            }
            Ok((false, _, err)) => {
                logs.push(format!("Omitida/Error {}: {}", task, err));
            }
            Err(e) => logs.push(format!("Error {}: {}", task, e)),
        }
    }

    if !disable && ok_count > 0 {
        let _ = remove_backup_for_tweak("win_telemetry_tasks");
    }

    ExecutionResult {
        tweak_id: "win_telemetry_tasks".into(),
        action: action.into(),
        success: ok_count > 0,
        dry_run: false,
        message: format!(
            "{} de {} tareas de telemetría actualizadas.",
            ok_count,
            TELEMETRY_TASKS.len()
        ),
        logs,
        new_status: check_telemetry_tasks(),
    }
}

// Pure telemetry services ONLY (never touches WSearch, FontCache, ShellHWDetection or Defender!)
const TELEMETRY_SERVICES: &[(&str, u32)] = &[
    ("DiagTrack", 2),        // Default Auto (2)
    ("dmwappushservice", 3), // Default Manual (3)
    ("WerSvc", 3),           // Default Manual (3)
];

fn read_service_start(svc: &str) -> Option<u32> {
    let root = RegKey::predef(HKEY_LOCAL_MACHINE);
    let path = format!(r"SYSTEM\CurrentControlSet\Services\{}", svc);
    let key = root.open_subkey_with_flags(&path, KEY_READ).ok()?;
    key.get_value::<u32, _>("Start").ok()
}

fn check_services_disabled(list: &[(&str, u32)]) -> TweakStatus {
    let mut existing = 0usize;
    let mut disabled = 0usize;
    for (svc, _) in list {
        if let Some(start) = read_service_start(svc) {
            existing += 1;
            if start == 4 {
                disabled += 1;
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

fn set_telemetry_services(disable: bool, dry_run: bool) -> ExecutionResult {
    let action = if disable { "apply" } else { "revert" };
    let mut logs = Vec::new();

    if dry_run {
        for (svc, def_start) in TELEMETRY_SERVICES {
            let mode = if disable {
                "disabled"
            } else if *def_start == 2 {
                "auto"
            } else {
                "demand"
            };
            logs.push(format!("[DRY-RUN] sc config {} start= {}", svc, mode));
        }
        return ExecutionResult {
            tweak_id: "win_disable_telemetry_services".into(),
            action: action.into(),
            success: true,
            dry_run: true,
            message: "[SIMULACIÓN] Se actualizarían servicios puros de telemetría.".into(),
            logs,
            new_status: check_services_disabled(TELEMETRY_SERVICES),
        };
    }

    if disable {
        let mut prev = HashMap::new();
        for (svc, _) in TELEMETRY_SERVICES {
            if let Some(s) = read_service_start(svc) {
                prev.insert((*svc).to_string(), json!(s));
            }
        }
        let _ = record_backup_if_absent(
            "win_disable_telemetry_services",
            "Desactivar Servicios de Telemetría",
            prev,
        );
    }

    let backup = get_backup_for_tweak("win_disable_telemetry_services");
    let mut errors = 0usize;
    for (svc, def_start) in TELEMETRY_SERVICES {
        if read_service_start(svc).is_none() {
            logs.push(format!("Servicio {} no existe en este equipo (omitido).", svc));
            continue;
        }
        let target_mode = if disable {
            "disabled"
        } else {
            let start_num = backup
                .as_ref()
                .and_then(|b| b.previous_values.get(*svc))
                .and_then(|v| v.as_u64())
                .map(|v| v as u32)
                .unwrap_or(*def_start);
            match start_num {
                2 => "auto",
                3 => "demand",
                _ => "demand",
            }
        };

        if disable {
            let _ = run_cmd("sc", &["stop", svc]);
        }
        match run_cmd("sc", &["config", svc, "start=", target_mode]) {
            Ok((true, _, _)) => logs.push(format!("OK {} -> start={}", svc, target_mode)),
            Ok((false, out, err)) => {
                errors += 1;
                logs.push(format!("ERROR {}: {} {}", svc, out, err));
            }
            Err(e) => {
                errors += 1;
                logs.push(format!("ERROR {}: {}", svc, e));
            }
        }
    }

    if !disable && errors == 0 {
        let _ = remove_backup_for_tweak("win_disable_telemetry_services");
    }

    ExecutionResult {
        tweak_id: "win_disable_telemetry_services".into(),
        action: action.into(),
        success: errors == 0,
        dry_run: false,
        message: if errors == 0 {
            if disable {
                "Servicios de telemetría deshabilitados (sin afectar búsqueda ni USB).".into()
            } else {
                "Servicios de telemetría restaurados.".into()
            }
        } else {
            "Alguno de los servicios falló (requiere Administrador).".into()
        },
        logs,
        new_status: check_services_disabled(TELEMETRY_SERVICES),
    }
}

// Safe optional services -> Manual (demand)
const SAFE_MANUAL_SERVICES: &[&str] = &[
    "Fax",
    "MapsBroker",
    "RetailDemo",
    "RemoteRegistry",
    "WMPNetworkSvc",
    "XblAuthManager",
    "XblGameSave",
    "XboxGipSvc",
    "XboxNetApiSvc",
    "wisvc",
    "WerSvc",
    "PhoneSvc",
    "WalletService",
];

fn check_safe_services_manual() -> TweakStatus {
    let mut existing = 0usize;
    let mut manual_or_off = 0usize;
    for svc in SAFE_MANUAL_SERVICES {
        if let Some(start) = read_service_start(svc) {
            existing += 1;
            if start == 3 || start == 4 {
                manual_or_off += 1;
            }
        }
    }
    if existing == 0 {
        return TweakStatus::Unsupported;
    }
    if manual_or_off == existing {
        TweakStatus::Applied
    } else if manual_or_off == 0 {
        TweakStatus::NotApplied
    } else {
        TweakStatus::Partial
    }
}

fn set_safe_services_manual(apply: bool, dry_run: bool) -> ExecutionResult {
    let action = if apply { "apply" } else { "revert" };
    let mut logs = Vec::new();

    if dry_run {
        for svc in SAFE_MANUAL_SERVICES {
            logs.push(format!(
                "[DRY-RUN] sc config {} start= {}",
                svc,
                if apply { "demand" } else { "(estado previo)" }
            ));
        }
        return ExecutionResult {
            tweak_id: "win_services_manual".into(),
            action: action.into(),
            success: true,
            dry_run: true,
            message: "[SIMULACIÓN] Se configurarían servicios opcionales en modo Manual.".into(),
            logs,
            new_status: check_safe_services_manual(),
        };
    }

    if apply {
        let mut prev = HashMap::new();
        for svc in SAFE_MANUAL_SERVICES {
            if let Some(s) = read_service_start(svc) {
                prev.insert((*svc).to_string(), json!(s));
            }
        }
        let _ = record_backup_if_absent(
            "win_services_manual",
            "Servicios Opcionales en Manual",
            prev,
        );

        let mut errors = 0usize;
        for svc in SAFE_MANUAL_SERVICES {
            let Some(current) = read_service_start(svc) else {
                continue;
            };
            if current == 3 || current == 4 {
                logs.push(format!("{} ya está en Manual/Deshabilitado.", svc));
                continue;
            }
            match run_cmd("sc", &["config", svc, "start=", "demand"]) {
                Ok((true, _, _)) => logs.push(format!("OK {} -> Manual", svc)),
                Ok((false, out, err)) => {
                    errors += 1;
                    logs.push(format!("ERROR {}: {} {}", svc, out, err));
                }
                Err(e) => {
                    errors += 1;
                    logs.push(format!("ERROR {}: {}", svc, e));
                }
            }
        }
        return ExecutionResult {
            tweak_id: "win_services_manual".into(),
            action: "apply".into(),
            success: errors == 0,
            dry_run: false,
            message: if errors == 0 {
                "Servicios opcionales establecidos en modo Manual.".into()
            } else {
                format!("{} errores (requiere Administrador).", errors)
            },
            logs,
            new_status: check_safe_services_manual(),
        };
    }

    // Revert from backup
    let backup = get_backup_for_tweak("win_services_manual");
    let Some(b) = backup else {
        return ExecutionResult {
            tweak_id: "win_services_manual".into(),
            action: "revert".into(),
            success: false,
            dry_run: false,
            message: "No existe backup previo de estos servicios para restaurar.".into(),
            logs,
            new_status: check_safe_services_manual(),
        };
    };

    let mut errors = 0usize;
    for (svc, val) in &b.previous_values {
        let mode = match val.as_u64().unwrap_or(3) {
            2 => "auto",
            3 => "demand",
            4 => "disabled",
            _ => "demand",
        };
        match run_cmd("sc", &["config", svc, "start=", mode]) {
            Ok((true, _, _)) => logs.push(format!("RESTAURADO {} -> {}", svc, mode)),
            Ok((false, out, err)) => {
                errors += 1;
                logs.push(format!("ERROR {}: {} {}", svc, out, err));
            }
            Err(e) => {
                errors += 1;
                logs.push(format!("ERROR {}: {}", svc, e));
            }
        }
    }
    if errors == 0 {
        let _ = remove_backup_for_tweak("win_services_manual");
    }

    ExecutionResult {
        tweak_id: "win_services_manual".into(),
        action: "revert".into(),
        success: errors == 0,
        dry_run: false,
        message: if errors == 0 {
            "Servicios restaurados a su configuración original.".into()
        } else {
            format!("{} errores restaurando servicios.", errors)
        },
        logs,
        new_status: check_safe_services_manual(),
    }
}

// ============================================================
// STREAMING-SAFE MODE (MINECRAFT / ONECLIENT + TIKTOK LIVE / OBS)
// ============================================================

const STREAMING_IFEO_CLEANUP_PATHS: &[&str] = &[
    r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\javaw.exe\PerfOptions",
    r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\java.exe\PerfOptions",
    r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\obs64.exe\PerfOptions",
];

fn read_hklm_dword(path: &str, name: &str) -> Option<u32> {
    let root = RegKey::predef(HKEY_LOCAL_MACHINE);
    let key = root.open_subkey_with_flags(path, KEY_READ).ok()?;
    key.get_value::<u32, _>(name).ok()
}

fn check_streaming_mode() -> TweakStatus {
    let mut checks_ok = 0usize;
    let total = 4usize;

    // 1. HAGS disabled (HwSchMode == 1)
    if read_hklm_dword(r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "HwSchMode") == Some(1) {
        checks_ok += 1;
    }
    // 2. SystemResponsiveness >= 10 (never 0)
    if read_hklm_dword(
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile",
        "SystemResponsiveness",
    )
    .map(|v| v >= 10)
    .unwrap_or(true)
    {
        checks_ok += 1;
    }
    // 3. No forced High (3) priority on javaw.exe / java.exe / obs64.exe
    let has_high_conflict = STREAMING_IFEO_CLEANUP_PATHS
        .iter()
        .any(|p| read_hklm_dword(p, "CpuPriorityClass") == Some(3));
    if !has_high_conflict {
        checks_ok += 1;
    }
    // 4. Balanced power plan active (avoids laptop thermal throttling during live streams)
    if let Ok((true, out, _)) = run_cmd("powercfg", &["/getactivescheme"]) {
        if out.to_lowercase().contains(BALANCED_GUID) {
            checks_ok += 1;
        }
    }

    if checks_ok == total {
        TweakStatus::Applied
    } else if checks_ok == 0 {
        TweakStatus::NotApplied
    } else {
        TweakStatus::Partial
    }
}

fn apply_streaming_mode(dry_run: bool) -> ExecutionResult {
    let mut logs = Vec::new();
    if dry_run {
        logs.push(r"[DRY-RUN] SET HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers\HwSchMode = 1 (HAGS OFF para OBS/TikTok LIVE)".into());
        logs.push(r"[DRY-RUN] SET HKLM\...\Multimedia\SystemProfile\SystemResponsiveness = 10".into());
        logs.push("[DRY-RUN] DELETE CpuPriorityClass de IFEO\\javaw.exe, java.exe y obs64.exe".into());
        logs.push(format!("[DRY-RUN] powercfg /setactive {} (Equilibrado)", BALANCED_GUID));
        return ExecutionResult {
            tweak_id: "win_streaming_mode".into(),
            action: "apply".into(),
            success: true,
            dry_run: true,
            message: "[SIMULACIÓN] Se configuraría Modo Streaming Estable (TikTok LIVE / OBS).".into(),
            logs,
            new_status: check_streaming_mode(),
        };
    }

    let mut prev = HashMap::new();
    if let Some(h) = read_hklm_dword(r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "HwSchMode") {
        prev.insert("HwSchMode".into(), json!(h));
    }
    if let Some(sr) = read_hklm_dword(
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile",
        "SystemResponsiveness",
    ) {
        prev.insert("SystemResponsiveness".into(), json!(sr));
    }
    let _ = record_backup_if_absent(
        "win_streaming_mode",
        "Modo Streaming Estable (TikTok LIVE / OBS)",
        prev,
    );

    let mut errors = 0usize;
    match write_reg_val(
        Hive::Hklm,
        r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
        "HwSchMode",
        RegVal::Dword(1),
    ) {
        Ok(_) => logs.push("OK HwSchMode = 1 (HAGS desactivado para evitar lag en OBS/TikTok LIVE — reinicia para aplicar).".into()),
        Err(e) => {
            errors += 1;
            logs.push(format!("ERROR HAGS: {}", e));
        }
    }

    match write_reg_val(
        Hive::Hklm,
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile",
        "SystemResponsiveness",
        RegVal::Dword(10),
    ) {
        Ok(_) => logs.push("OK SystemResponsiveness = 10 (evita ahogar OBS/TikTok LIVE/Java GC).".into()),
        Err(e) => {
            errors += 1;
            logs.push(format!("ERROR SystemResponsiveness: {}", e));
        }
    }

    for path in STREAMING_IFEO_CLEANUP_PATHS {
        if read_hklm_dword(path, "CpuPriorityClass").is_some() {
            match delete_reg_val(Hive::Hklm, path, "CpuPriorityClass") {
                Ok(_) => logs.push(format!("OK eliminado CpuPriorityClass en {}", path)),
                Err(e) => {
                    errors += 1;
                    logs.push(format!("ERROR limpiando {}: {}", path, e));
                }
            }
        }
    }

    match run_cmd("powercfg", &["/setactive", BALANCED_GUID]) {
        Ok((true, _, _)) => logs.push("OK Plan de energía establecido en Equilibrado (evita thermal throttling en laptop).".into()),
        Ok((false, out, err)) => logs.push(format!("Aviso powercfg: {} {}", out, err)),
        Err(e) => logs.push(format!("Aviso powercfg: {}", e)),
    }

    ExecutionResult {
        tweak_id: "win_streaming_mode".into(),
        action: "apply".into(),
        success: errors == 0,
        dry_run: false,
        message: if errors == 0 {
            "Modo Streaming Estable aplicado. Reinicia tu PC para que HAGS OFF surta efecto completo.".into()
        } else {
            format!("{} errores (ejecuta MKFZ Optimizer como Administrador).", errors)
        },
        logs,
        new_status: check_streaming_mode(),
    }
}

fn revert_streaming_mode(dry_run: bool) -> ExecutionResult {
    if dry_run {
        return ExecutionResult {
            tweak_id: "win_streaming_mode".into(),
            action: "revert".into(),
            success: true,
            dry_run: true,
            message: "[SIMULACIÓN] Se restauraría HwSchMode=2 y SystemResponsiveness=20.".into(),
            logs: vec![
                "[DRY-RUN] SET HwSchMode = 2".into(),
                "[DRY-RUN] SET SystemResponsiveness = 20".into(),
            ],
            new_status: check_streaming_mode(),
        };
    }

    let mut logs = Vec::new();
    let mut errors = 0usize;
    if let Err(e) = write_reg_val(
        Hive::Hklm,
        r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
        "HwSchMode",
        RegVal::Dword(2),
    ) {
        errors += 1;
        logs.push(format!("ERROR: {}", e));
    } else {
        logs.push("OK HwSchMode restaurado a 2.".into());
    }
    if let Err(e) = write_reg_val(
        Hive::Hklm,
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile",
        "SystemResponsiveness",
        RegVal::Dword(20),
    ) {
        errors += 1;
        logs.push(format!("ERROR: {}", e));
    } else {
        logs.push("OK SystemResponsiveness restaurado a 20.".into());
    }

    if errors == 0 {
        let _ = remove_backup_for_tweak("win_streaming_mode");
    }

    ExecutionResult {
        tweak_id: "win_streaming_mode".into(),
        action: "revert".into(),
        success: errors == 0,
        dry_run: false,
        message: if errors == 0 {
            "Modo Streaming revertido (HAGS reactivado).".into()
        } else {
            "Error al revertir (requiere Administrador).".into()
        },
        logs,
        new_status: check_streaming_mode(),
    }
}

// ============================================================
// PUBLIC CATALOG & DISPATCHER
// ============================================================

pub fn list_tweaks() -> Vec<TweakInfo> {
    vec![
        // --- GAMING ---
        TweakInfo {
            id: "win_streaming_mode".into(),
            name: "Modo Streaming Estable (TikTok LIVE Studio / OBS + Minecraft)".into(),
            description: "Optimiza el equipo para jugar y hacer directo a la vez: apaga HAGS (evita lag GPU/NVENC en GTX 1650/4-6GB), deja SystemResponsiveness=10, quita choques de prioridad en javaw.exe/obs64.exe y usa Plan Equilibrado contra throttling.".into(),
            category: TweakCategory::Gaming,
            risk: RiskLevel::Safe,
            requires_admin: true,
            requires_reboot: true,
            status: check_streaming_mode(),
            details: vec![
                r"HKLM\...\GraphicsDrivers\HwSchMode = 1 (HAGS OFF para streaming)".into(),
                r"HKLM\...\Multimedia\SystemProfile\SystemResponsiveness = 10".into(),
                "Elimina IFEO CpuPriorityClass en javaw.exe, java.exe y obs64.exe".into(),
                "Plan de energía: Equilibrado (evita thermal throttling en laptops)".into(),
            ],
            os: "windows".into(),
            has_backup: has_backup_for_tweak("win_streaming_mode"),
        },
        TweakInfo {
            id: "win_game_mode".into(),
            name: "Activar Modo Juego de Windows".into(),
            description: "Prioriza recursos de CPU/GPU al juego en primer plano y reduce interrupciones de Windows Update durante sesiones de juego.".into(),
            category: TweakCategory::Gaming,
            risk: RiskLevel::Safe,
            requires_admin: false,
            requires_reboot: false,
            status: check_reg_specs(SPEC_GAME_MODE),
            details: vec![r"HKCU\Software\Microsoft\GameBar\AutoGameModeEnabled = 1".into()],
            os: "windows".into(),
            has_backup: has_backup_for_tweak("win_game_mode"),
        },
        TweakInfo {
            id: "win_hags".into(),
            name: "Aceleración de GPU por Hardware (HAGS — Solo Sin Directo)".into(),
            description: "Habilita Frame Generation/baja latencia si NO haces streaming. ⚠️ Si transmites en TikTok LIVE Studio u OBS (especialmente GPUs de 4-6 GB), déjalo desactivado o usa 'Modo Streaming Estable'.".into(),
            category: TweakCategory::Gaming,
            risk: RiskLevel::Moderate,
            requires_admin: true,
            requires_reboot: true,
            status: check_reg_specs(SPEC_HAGS),
            details: vec![r"HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers\HwSchMode = 2".into()],
            os: "windows".into(),
            has_backup: has_backup_for_tweak("win_hags"),
        },
        TweakInfo {
            id: "win_disable_gamedvr".into(),
            name: "Desactivar GameDVR (Grabación en Segundo Plano)".into(),
            description: "Apaga la captura continua de Xbox GameDVR que consume GPU/VRAM y genera stuttering. (Corregido frente al .bat original).".into(),
            category: TweakCategory::Gaming,
            risk: RiskLevel::Safe,
            requires_admin: true,
            requires_reboot: false,
            status: check_reg_specs(SPEC_DISABLE_GAMEDVR),
            details: vec![
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\GameDVR\AppCaptureEnabled = 0".into(),
                r"HKCU\System\GameConfigStore\GameDVR_Enabled = 0".into(),
                r"HKLM\SOFTWARE\Policies\Microsoft\Windows\GameDVR\AllowGameDVR = 0".into(),
            ],
            os: "windows".into(),
            has_backup: has_backup_for_tweak("win_disable_gamedvr"),
        },
        TweakInfo {
            id: "win_fullscreen_opt".into(),
            name: "Desactivar Optimizaciones de Pantalla Completa".into(),
            description: "Fuerza modo pantalla completa exclusivo clásico en juegos DX9/DX11 antiguos para reducir input lag.".into(),
            category: TweakCategory::Gaming,
            risk: RiskLevel::Moderate,
            requires_admin: false,
            requires_reboot: false,
            status: check_reg_specs(SPEC_FULLSCREEN_OPT),
            details: vec![
                r"HKCU\System\GameConfigStore\GameDVR_DXGIHonorFSEWindowsCompatible = 1".into(),
                r"HKCU\System\GameConfigStore\GameDVR_FSEBehaviorMode = 2".into(),
            ],
            os: "windows".into(),
            has_backup: has_backup_for_tweak("win_fullscreen_opt"),
        },
        TweakInfo {
            id: "win_multimedia_gaming".into(),
            name: "Perfil Multimedia Gaming Seguro (MMCSS)".into(),
            description: "Optimiza SystemProfile\\Tasks\\Games para prioridad alta de GPU/audio manteniendo SystemResponsiveness=10 para no ahogar Discord, OBS ni TikTok LIVE Studio.".into(),
            category: TweakCategory::Gaming,
            risk: RiskLevel::Safe,
            requires_admin: true,
            requires_reboot: true,
            status: check_reg_specs(SPEC_MULTIMEDIA_GAMING),
            details: vec![
                "SystemResponsiveness = 10 (seguro para streaming/multitarea)".into(),
                "Tasks\\Games: GPU Priority = 8, Priority = 6, Scheduling Category = High, SFIO Priority = High".into(),
            ],
            os: "windows".into(),
            has_backup: has_backup_for_tweak("win_multimedia_gaming"),
        },
        TweakInfo {
            id: "win_ifeo_games".into(),
            name: "Prioridad Above Normal CPU para Juegos (Opcional)".into(),
            description: "Aplica CpuPriorityClass=6 (Por encima de lo normal) solo a juegos competitivos. Excluye javaw.exe, obs64.exe y svchost.exe para no causar lag en directo.".into(),
            category: TweakCategory::Gaming,
            risk: RiskLevel::Moderate,
            requires_admin: true,
            requires_reboot: false,
            status: check_reg_specs(SPEC_IFEO_GAMES),
            details: vec![
                "IFEO\\<juego>\\PerfOptions\\CpuPriorityClass = 6 (Above Normal)".into(),
                "Juegos: cs2.exe, Fortnite, VALORANT, GTA5, Minecraft.Windows (NO toca javaw/obs64)".into(),
            ],
            os: "windows".into(),
            has_backup: has_backup_for_tweak("win_ifeo_games"),
        },
        // --- PERFORMANCE ---
        TweakInfo {
            id: "win_high_perf_power".into(),
            name: "Plan de Energía: Alto Rendimiento (Solo PC Escritorio)".into(),
            description: "Mantiene frecuencias mínimas al 100%. ⚠️ En laptops (ej. Intel serie H) aumenta el calor y provoca thermal throttling al jugar + transmitir; en portátil usa Equilibrado.".into(),
            category: TweakCategory::Performance,
            risk: RiskLevel::Moderate,
            requires_admin: false,
            requires_reboot: false,
            status: check_high_perf_power(),
            details: vec![format!("powercfg /setactive {} (sin duplicar planes)", HIGH_PERF_GUID)],
            os: "windows".into(),
            has_backup: has_backup_for_tweak("win_high_perf_power"),
        },
        TweakInfo {
            id: "win_background_apps".into(),
            name: "Desactivar Apps en Segundo Plano (Corregido)".into(),
            description: "Evita que aplicaciones UWP de Microsoft Store consuman RAM/CPU cuando no las usas. Corrige el bug de LogonUI del .bat original.".into(),
            category: TweakCategory::Performance,
            risk: RiskLevel::Safe,
            requires_admin: true,
            requires_reboot: false,
            status: check_reg_specs(SPEC_BACKGROUND_APPS),
            details: vec![
                r"HKCU\...\BackgroundAccessApplications\GlobalUserDisabled = 1".into(),
                r"HKLM\SOFTWARE\Policies\Microsoft\Windows\AppPrivacy\LetAppsRunInBackground = 2".into(),
            ],
            os: "windows".into(),
            has_backup: has_backup_for_tweak("win_background_apps"),
        },
        // --- NETWORK ---
        TweakInfo {
            id: "win_network_throttling".into(),
            name: "Desactivar Limitación de Red Multimedia".into(),
            description: "Elimina el límite de paquetes por milisegundo (NetworkThrottlingIndex = 0xFFFFFFFF) durante reproducción multimedia o gaming online.".into(),
            category: TweakCategory::Network,
            risk: RiskLevel::Safe,
            requires_admin: true,
            requires_reboot: true,
            status: check_reg_specs(SPEC_NETWORK_THROTTLING),
            details: vec![r"HKLM\...\Multimedia\SystemProfile\NetworkThrottlingIndex = 0xFFFFFFFF".into()],
            os: "windows".into(),
            has_backup: has_backup_for_tweak("win_network_throttling"),
        },
        TweakInfo {
            id: "win_disable_teredo".into(),
            name: "Desactivar Túnel IPv6 Teredo".into(),
            description: "Apaga el adaptador heredado Teredo. Nota: actívalo de nuevo si juegas títulos antiguos de Xbox Live que dependan de Teredo.".into(),
            category: TweakCategory::Network,
            risk: RiskLevel::Moderate,
            requires_admin: true,
            requires_reboot: false,
            status: check_teredo_disabled(),
            details: vec!["netsh interface teredo set state disabled".into()],
            os: "windows".into(),
            has_backup: has_backup_for_tweak("win_disable_teredo"),
        },
        // --- PRIVACY ---
        TweakInfo {
            id: "win_telemetry_reg".into(),
            name: "Desactivar Telemetría, Publicidad y Reportes".into(),
            description: "Minimiza el envío de datos de diagnóstico, notificaciones de feedback, experiencias personalizadas e ID de publicidad.".into(),
            category: TweakCategory::Privacy,
            risk: RiskLevel::Safe,
            requires_admin: true,
            requires_reboot: false,
            status: check_reg_specs(SPEC_TELEMETRY_REG),
            details: vec![
                "Policies\\DataCollection: AllowTelemetry=0, DoNotShowFeedbackNotifications=1".into(),
                "AdvertisingInfo\\DisabledByGroupPolicy=1, Windows Error Reporting\\Disabled=1".into(),
            ],
            os: "windows".into(),
            has_backup: has_backup_for_tweak("win_telemetry_reg"),
        },
        TweakInfo {
            id: "win_telemetry_tasks".into(),
            name: "Desactivar Tareas Programadas de Telemetría".into(),
            description: "Detiene tareas periódicas como Compatibility Appraiser, Consolidator, UsbCeip y DmClient que consumen disco en segundo plano.".into(),
            category: TweakCategory::Privacy,
            risk: RiskLevel::Safe,
            requires_admin: true,
            requires_reboot: false,
            status: check_telemetry_tasks(),
            details: vec![
                "Deshabilita 10 tareas exactas de telemetría (sin wildcards rotos).".into(),
            ],
            os: "windows".into(),
            has_backup: has_backup_for_tweak("win_telemetry_tasks"),
        },
        TweakInfo {
            id: "win_disable_wifi_sense".into(),
            name: "Desactivar Wi-Fi Sense".into(),
            description: "Evita la conexión automática y reporte de puntos de acceso Wi-Fi compartidos.".into(),
            category: TweakCategory::Privacy,
            risk: RiskLevel::Safe,
            requires_admin: true,
            requires_reboot: false,
            status: check_reg_specs(SPEC_WIFI_SENSE),
            details: vec![
                "PolicyManager\\default\\WiFi\\AllowWiFiHotSpotReporting = 0".into(),
                "PolicyManager\\default\\WiFi\\AllowAutoConnectToWiFiSenseHotspots = 0".into(),
            ],
            os: "windows".into(),
            has_backup: has_backup_for_tweak("win_disable_wifi_sense"),
        },
        // --- INTERFACE ---
        TweakInfo {
            id: "win_visual_perf".into(),
            name: "Optimizar Fluidez Visual y Transparencias".into(),
            description: "Desactiva transparencia DWM, animaciones de barra de tareas y Aero Peek, y acelera MenuShowDelay a 50ms (tipo REG_SZ correcto).".into(),
            category: TweakCategory::Interface,
            risk: RiskLevel::Safe,
            requires_admin: false,
            requires_reboot: false,
            status: check_reg_specs(SPEC_VISUAL_PERF),
            details: vec![
                "EnableTransparency = 0, TaskbarAnimations = 0, EnableAeroPeek = 0".into(),
                "MenuShowDelay = \"50\" (REG_SZ)".into(),
            ],
            os: "windows".into(),
            has_backup: has_backup_for_tweak("win_visual_perf"),
        },
        TweakInfo {
            id: "win_clean_taskbar".into(),
            name: "Limpiar Barra de Tareas (Widgets, Noticias y Meet Now)".into(),
            description: "Oculta Feeds/Noticias, botón de Widgets y Meet Now para ahorrar procesos en segundo plano de Edge WebView.".into(),
            category: TweakCategory::Interface,
            risk: RiskLevel::Safe,
            requires_admin: false,
            requires_reboot: false,
            status: check_reg_specs(SPEC_CLEAN_TASKBAR),
            details: vec![
                "EnableFeeds = 0, ShellFeedsTaskbarViewMode = 2, TaskbarDa = 0, HideSCAMeetNow = 1".into(),
            ],
            os: "windows".into(),
            has_backup: has_backup_for_tweak("win_clean_taskbar"),
        },
        // --- SERVICES ---
        TweakInfo {
            id: "win_services_manual".into(),
            name: "Servicios Opcionales en Modo Manual".into(),
            description: "Cambia a inicio 'Manual' (bajo demanda) una lista curada de servicios seguros (Fax, RetailDemo, MapsBroker, Xbox, RemoteRegistry, etc.).".into(),
            category: TweakCategory::Services,
            risk: RiskLevel::Moderate,
            requires_admin: true,
            requires_reboot: true,
            status: check_safe_services_manual(),
            details: vec![
                "13 servicios seguros a start=demand con respaldo del estado previo de cada uno.".into(),
            ],
            os: "windows".into(),
            has_backup: has_backup_for_tweak("win_services_manual"),
        },
        TweakInfo {
            id: "win_disable_telemetry_services".into(),
            name: "Deshabilitar Servicios de Telemetría (DiagTrack / WerSvc)".into(),
            description: "Deshabilita únicamente servicios de telemetría y reportes de error sin romper búsqueda (WSearch), fuentes (FontCache) ni USB.".into(),
            category: TweakCategory::Services,
            risk: RiskLevel::Moderate,
            requires_admin: true,
            requires_reboot: false,
            status: check_services_disabled(TELEMETRY_SERVICES),
            details: vec!["DiagTrack, dmwappushservice, WerSvc -> start=disabled".into()],
            os: "windows".into(),
            has_backup: has_backup_for_tweak("win_disable_telemetry_services"),
        },
        // --- SYSTEM / ADVANCED ---
        TweakInfo {
            id: "win_long_paths".into(),
            name: "Habilitar Rutas Largas NTFS (>260 caracteres)".into(),
            description: "Evita errores en compiladores, Node/Rust y juegos con rutas profundas habilitando LongPathsEnabled.".into(),
            category: TweakCategory::System,
            risk: RiskLevel::Safe,
            requires_admin: true,
            requires_reboot: false,
            status: check_reg_specs(SPEC_LONG_PATHS),
            details: vec![r"HKLM\SYSTEM\CurrentControlSet\Control\FileSystem\LongPathsEnabled = 1".into()],
            os: "windows".into(),
            has_backup: has_backup_for_tweak("win_long_paths"),
        },
        TweakInfo {
            id: "win_updates_notify".into(),
            name: "Windows Update: Notificar Antes de Descargar (Seguro)".into(),
            description: "Evita descargas/reinicios sorpresa durante partidas usando políticas oficiales de Windows (NO renombra ni corrompe DLLs de System32).".into(),
            category: TweakCategory::System,
            risk: RiskLevel::Advanced,
            requires_admin: true,
            requires_reboot: false,
            status: check_reg_specs(SPEC_UPDATES_NOTIFY_ONLY),
            details: vec![
                r"HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU\AUOptions = 2".into(),
                "NoAutoRebootWithLoggedOnUsers = 1".into(),
            ],
            os: "windows".into(),
            has_backup: has_backup_for_tweak("win_updates_notify"),
        },
    ]
}

pub fn apply_tweak(tweak_id: &str, dry_run: bool) -> ExecutionResult {
    match tweak_id {
        "win_streaming_mode" => apply_streaming_mode(dry_run),
        "win_game_mode" => apply_reg_specs(tweak_id, "Modo Juego de Windows", SPEC_GAME_MODE, dry_run),
        "win_hags" => apply_reg_specs(tweak_id, "Aceleración GPU (HAGS)", SPEC_HAGS, dry_run),
        "win_disable_gamedvr" => apply_reg_specs(tweak_id, "Desactivar GameDVR", SPEC_DISABLE_GAMEDVR, dry_run),
        "win_fullscreen_opt" => apply_reg_specs(tweak_id, "Desactivar Opt. Pantalla Completa", SPEC_FULLSCREEN_OPT, dry_run),
        "win_multimedia_gaming" => apply_reg_specs(tweak_id, "Perfil Multimedia Gaming", SPEC_MULTIMEDIA_GAMING, dry_run),
        "win_ifeo_games" => apply_reg_specs(tweak_id, "Prioridad Alta CPU Juegos", SPEC_IFEO_GAMES, dry_run),
        "win_high_perf_power" => apply_high_perf_power(dry_run),
        "win_background_apps" => apply_reg_specs(tweak_id, "Desactivar Apps Segundo Plano", SPEC_BACKGROUND_APPS, dry_run),
        "win_network_throttling" => apply_reg_specs(tweak_id, "Desactivar Network Throttling", SPEC_NETWORK_THROTTLING, dry_run),
        "win_disable_teredo" => set_teredo(true, dry_run),
        "win_telemetry_reg" => apply_reg_specs(tweak_id, "Desactivar Telemetría Registro", SPEC_TELEMETRY_REG, dry_run),
        "win_telemetry_tasks" => set_telemetry_tasks(true, dry_run),
        "win_disable_wifi_sense" => apply_reg_specs(tweak_id, "Desactivar Wi-Fi Sense", SPEC_WIFI_SENSE, dry_run),
        "win_visual_perf" => apply_reg_specs(tweak_id, "Optimizar Fluidez Visual", SPEC_VISUAL_PERF, dry_run),
        "win_clean_taskbar" => apply_reg_specs(tweak_id, "Limpiar Barra de Tareas", SPEC_CLEAN_TASKBAR, dry_run),
        "win_services_manual" => set_safe_services_manual(true, dry_run),
        "win_disable_telemetry_services" => set_telemetry_services(true, dry_run),
        "win_long_paths" => apply_reg_specs(tweak_id, "Habilitar Rutas Largas NTFS", SPEC_LONG_PATHS, dry_run),
        "win_updates_notify" => apply_reg_specs(tweak_id, "Windows Update Solo Notificar", SPEC_UPDATES_NOTIFY_ONLY, dry_run),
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
        "win_streaming_mode" => revert_streaming_mode(dry_run),
        "win_game_mode" => revert_reg_specs(tweak_id, "Modo Juego de Windows", SPEC_GAME_MODE, dry_run),
        "win_hags" => revert_reg_specs(tweak_id, "Aceleración GPU (HAGS)", SPEC_HAGS, dry_run),
        "win_disable_gamedvr" => revert_reg_specs(tweak_id, "Desactivar GameDVR", SPEC_DISABLE_GAMEDVR, dry_run),
        "win_fullscreen_opt" => revert_reg_specs(tweak_id, "Desactivar Opt. Pantalla Completa", SPEC_FULLSCREEN_OPT, dry_run),
        "win_multimedia_gaming" => revert_reg_specs(tweak_id, "Perfil Multimedia Gaming", SPEC_MULTIMEDIA_GAMING, dry_run),
        "win_ifeo_games" => revert_reg_specs(tweak_id, "Prioridad Alta CPU Juegos", SPEC_IFEO_GAMES, dry_run),
        "win_high_perf_power" => revert_high_perf_power(dry_run),
        "win_background_apps" => revert_reg_specs(tweak_id, "Desactivar Apps Segundo Plano", SPEC_BACKGROUND_APPS, dry_run),
        "win_network_throttling" => revert_reg_specs(tweak_id, "Desactivar Network Throttling", SPEC_NETWORK_THROTTLING, dry_run),
        "win_disable_teredo" => set_teredo(false, dry_run),
        "win_telemetry_reg" => revert_reg_specs(tweak_id, "Desactivar Telemetría Registro", SPEC_TELEMETRY_REG, dry_run),
        "win_telemetry_tasks" => set_telemetry_tasks(false, dry_run),
        "win_disable_wifi_sense" => revert_reg_specs(tweak_id, "Desactivar Wi-Fi Sense", SPEC_WIFI_SENSE, dry_run),
        "win_visual_perf" => revert_reg_specs(tweak_id, "Optimizar Fluidez Visual", SPEC_VISUAL_PERF, dry_run),
        "win_clean_taskbar" => revert_reg_specs(tweak_id, "Limpiar Barra de Tareas", SPEC_CLEAN_TASKBAR, dry_run),
        "win_services_manual" => set_safe_services_manual(false, dry_run),
        "win_disable_telemetry_services" => set_telemetry_services(false, dry_run),
        "win_long_paths" => revert_reg_specs(tweak_id, "Habilitar Rutas Largas NTFS", SPEC_LONG_PATHS, dry_run),
        "win_updates_notify" => revert_reg_specs(tweak_id, "Windows Update Solo Notificar", SPEC_UPDATES_NOTIFY_ONLY, dry_run),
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
