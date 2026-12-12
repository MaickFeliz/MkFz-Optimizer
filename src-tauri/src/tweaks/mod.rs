use crate::models::{ExecutionResult, ProfileInfo, TweakInfo};

#[cfg(target_os = "windows")]
pub mod windows;

#[cfg(target_os = "linux")]
pub mod linux;

pub fn list_tweaks() -> Vec<TweakInfo> {
    #[cfg(target_os = "windows")]
    {
        windows::list_tweaks()
    }

    #[cfg(target_os = "linux")]
    {
        linux::list_tweaks()
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        Vec::new()
    }
}

pub fn apply_tweak(tweak_id: &str, dry_run: bool) -> ExecutionResult {
    #[cfg(target_os = "windows")]
    {
        windows::apply_tweak(tweak_id, dry_run)
    }

    #[cfg(target_os = "linux")]
    {
        linux::apply_tweak(tweak_id, dry_run)
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        ExecutionResult {
            tweak_id: tweak_id.into(),
            action: "apply".into(),
            success: false,
            dry_run,
            message: "Sistema operativo no soportado.".into(),
            logs: vec![],
            new_status: crate::models::TweakStatus::Unsupported,
        }
    }
}

pub fn revert_tweak(tweak_id: &str, dry_run: bool) -> ExecutionResult {
    #[cfg(target_os = "windows")]
    {
        windows::revert_tweak(tweak_id, dry_run)
    }

    #[cfg(target_os = "linux")]
    {
        linux::revert_tweak(tweak_id, dry_run)
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        ExecutionResult {
            tweak_id: tweak_id.into(),
            action: "revert".into(),
            success: false,
            dry_run,
            message: "Sistema operativo no soportado.".into(),
            logs: vec![],
            new_status: crate::models::TweakStatus::Unsupported,
        }
    }
}

pub fn list_profiles() -> Vec<ProfileInfo> {
    #[cfg(target_os = "windows")]
    {
        let is_laptop = crate::system_info::get_system_overview().is_laptop;
        let mut gaming_ids = vec![
            "win_game_mode".into(),
            "win_disable_gamedvr".into(),
            "win_multimedia_gaming".into(),
            "win_network_throttling".into(),
            "win_background_apps".into(),
            "win_clean_taskbar".into(),
        ];
        if !is_laptop {
            gaming_ids.push("win_hags".into());
            gaming_ids.push("win_high_perf_power".into());
        }

        vec![
            ProfileInfo {
                id: "streaming_gaming".into(),
                name: "Streaming + Gaming (TikTok LIVE / OBS)".into(),
                description: "Diseñado para jugar y transmitir en el mismo PC (Minecraft, OneClient, TikTok LIVE Studio, OBS): apaga HAGS para evitar lag de GPU/codificación, deja SystemResponsiveness=10, quita choques de prioridad en javaw/obs64 y mantiene plan Equilibrado sin throttling.".into(),
                badge: "Ideal Directos".into(),
                tweak_ids: vec![
                    "win_streaming_mode".into(),
                    "win_game_mode".into(),
                    "win_disable_gamedvr".into(),
                    "win_network_throttling".into(),
                    "win_background_apps".into(),
                    "win_clean_taskbar".into(),
                ],
            },
            ProfileInfo {
                id: "gaming_pro".into(),
                name: if is_laptop {
                    "Gaming Pro (Adaptado a Laptop)".into()
                } else {
                    "Gaming Pro (Escritorio)".into()
                },
                description: if is_laptop {
                    "Optimizado para jugar sin hacer directo en laptop: Modo Juego, GameDVR off, MMCSS seguro (SystemResponsiveness=10), red sin throttling y menos bloat, manteniendo control térmico sin forzar Alto Rendimiento.".into()
                } else {
                    "Máxima fluidez para jugar sin streaming en PC de escritorio: Modo Juego, HAGS, GameDVR off, MMCSS seguro, red sin throttling y Plan Alto Rendimiento.".into()
                },
                badge: "Gaming".into(),
                tweak_ids: gaming_ids,
            },
            ProfileInfo {
                id: "privacy_max".into(),
                name: "Privacidad y Telemetría".into(),
                description: "Desactiva telemetría de Windows, tareas de diagnóstico, Wi-Fi Sense, apps en segundo plano y servicios de rastreo (DiagTrack).".into(),
                badge: "Privacidad".into(),
                tweak_ids: vec![
                    "win_telemetry_reg".into(),
                    "win_telemetry_tasks".into(),
                    "win_disable_wifi_sense".into(),
                    "win_background_apps".into(),
                    "win_disable_telemetry_services".into(),
                    "win_clean_taskbar".into(),
                ],
            },
        ]
    }

    #[cfg(target_os = "linux")]
    {
        vec![
            ProfileInfo {
                id: "streaming_gaming".into(),
                name: "Streaming + Gaming (OBS / Linux)".into(),
                description: "Estabilidad para jugar y transmitir en Linux: vm.max_map_count alto para Proton/Minecraft, swappiness=10, caché de escritura fluida y TCP BBR sin sobrecalentar el CPU.".into(),
                badge: "Ideal Directos".into(),
                tweak_ids: vec![
                    "linux_max_map_count".into(),
                    "linux_swappiness".into(),
                    "linux_dirty_ratios".into(),
                    "linux_tcp_bbr".into(),
                ],
            },
            ProfileInfo {
                id: "gaming_pro".into(),
                name: "Linux Gaming Pro".into(),
                description: "Optimizado para Steam/Proton y baja latencia: vm.max_map_count alto, split_lock_mitigate=0, CPU governor performance, swappiness=10 y TCP BBR.".into(),
                badge: "Gaming".into(),
                tweak_ids: vec![
                    "linux_max_map_count".into(),
                    "linux_split_lock".into(),
                    "linux_cpu_governor".into(),
                    "linux_swappiness".into(),
                    "linux_tcp_bbr".into(),
                ],
            },
            ProfileInfo {
                id: "privacy_minimal".into(),
                name: "Ligero y Privacidad".into(),
                description: "Reduce animaciones de escritorio, apaga telemetría/reportes de fallos (apport/whoopsie) y deshabilita servicios opcionales en segundo plano.".into(),
                badge: "Ligero".into(),
                tweak_ids: vec![
                    "linux_gnome_animations".into(),
                    "linux_disable_apport".into(),
                    "linux_disable_optional_services".into(),
                ],
            },
        ]
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        vec![]
    }
}
