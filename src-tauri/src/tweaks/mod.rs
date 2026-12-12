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
        vec![
            ProfileInfo {
                id: "gaming_pro".into(),
                name: "Gaming Pro".into(),
                description: "Máxima fluidez en juegos: Modo Juego, HAGS, GameDVR desactivado, prioridad multimedia/CPU para juegos (sin tocar svchost), red sin throttling y plan Alto Rendimiento.".into(),
                badge: "Recomendado Gaming".into(),
                tweak_ids: vec![
                    "win_game_mode".into(),
                    "win_hags".into(),
                    "win_disable_gamedvr".into(),
                    "win_multimedia_gaming".into(),
                    "win_ifeo_games".into(),
                    "win_network_throttling".into(),
                    "win_high_perf_power".into(),
                    "win_background_apps".into(),
                ],
            },
            ProfileInfo {
                id: "balanced_safe".into(),
                name: "Equilibrado y Seguro".into(),
                description: "Ajustes de riesgo bajo para uso diario y gaming ligero: privacidad básica, menos bloat visual, rutas largas y Modo Juego sin modificar servicios críticos.".into(),
                badge: "100% Seguro".into(),
                tweak_ids: vec![
                    "win_game_mode".into(),
                    "win_telemetry_reg".into(),
                    "win_clean_taskbar".into(),
                    "win_background_apps".into(),
                    "win_long_paths".into(),
                ],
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
                id: "gaming_pro".into(),
                name: "Linux Gaming Pro".into(),
                description: "Optimizado para Steam/Proton y baja latencia: vm.max_map_count alto, split_lock_mitigate=0, CPU governor performance, swappiness=10 y TCP BBR.".into(),
                badge: "Recomendado Gaming".into(),
                tweak_ids: vec![
                    "linux_max_map_count".into(),
                    "linux_split_lock".into(),
                    "linux_cpu_governor".into(),
                    "linux_swappiness".into(),
                    "linux_tcp_bbr".into(),
                ],
            },
            ProfileInfo {
                id: "balanced_safe".into(),
                name: "Equilibrado y Seguro".into(),
                description: "Mejoras seguras para escritorio y SSD: swappiness optimizado, caché de escritura limpia, TCP BBR y fstrim.timer.".into(),
                badge: "100% Seguro".into(),
                tweak_ids: vec![
                    "linux_swappiness".into(),
                    "linux_dirty_ratios".into(),
                    "linux_tcp_bbr".into(),
                    "linux_fstrim_timer".into(),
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
