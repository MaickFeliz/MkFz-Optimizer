use crate::models::{CleanResult, CleanTarget};
use std::fs;
use std::path::{Path, PathBuf};

fn dir_stats(path: &Path) -> (u64, u64) {
    let mut bytes = 0u64;
    let mut files = 0u64;
    if !path.exists() {
        return (0, 0);
    }
    let mut stack = vec![path.to_path_buf()];
    let mut visited = 0usize;
    while let Some(current) = stack.pop() {
        visited += 1;
        if visited > 40_000 {
            break;
        }
        let Ok(entries) = fs::read_dir(&current) else {
            continue;
        };
        for entry in entries.flatten() {
            let p = entry.path();
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if meta.is_file() {
                bytes = bytes.saturating_add(meta.len());
                files = files.saturating_add(1);
            } else if meta.is_dir() && !meta.file_type().is_symlink() {
                stack.push(p);
            }
        }
    }
    (bytes, files)
}

fn clean_directory_contents(path: &Path, dry_run: bool, logs: &mut Vec<String>) -> (u64, u64) {
    let mut freed = 0u64;
    let mut removed = 0u64;

    if !path.exists() {
        logs.push(format!("Ruta no encontrada (omitida): {}", path.display()));
        return (0, 0);
    }

    if dry_run {
        let (b, f) = dir_stats(path);
        logs.push(format!(
            "[DRY-RUN] Limpiaría {} ({} archivos, {:.2} MB)",
            path.display(),
            f,
            b as f64 / 1_048_576.0
        ));
        return (b, f);
    }

    let Ok(entries) = fs::read_dir(path) else {
        logs.push(format!("Sin permisos para leer {}", path.display()));
        return (0, 0);
    };

    for entry in entries.flatten() {
        let p = entry.path();
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if meta.is_file() {
            let len = meta.len();
            if fs::remove_file(&p).is_ok() {
                freed = freed.saturating_add(len);
                removed = removed.saturating_add(1);
            }
        } else if meta.is_dir() && !meta.file_type().is_symlink() {
            let (b, f) = dir_stats(&p);
            if fs::remove_dir_all(&p).is_ok() {
                freed = freed.saturating_add(b);
                removed = removed.saturating_add(f.max(1));
            }
        }
    }

    logs.push(format!(
        "Limpiado {}: {} elementos ({:.2} MB liberados)",
        path.display(),
        removed,
        freed as f64 / 1_048_576.0
    ));
    (freed, removed)
}

pub fn scan_clean_targets() -> Vec<CleanTarget> {
    let mut targets = Vec::new();

    #[cfg(target_os = "windows")]
    {
        if let Ok(temp) = std::env::var("TEMP") {
            let p = PathBuf::from(&temp);
            let (size_bytes, file_count) = dir_stats(&p);
            targets.push(CleanTarget {
                id: "win_user_temp".into(),
                name: "Archivos Temporales del Usuario".into(),
                description: "Archivos temporales creados por programas en tu sesión (%TEMP%). Seguro y no borra Prefetch.".into(),
                path_hint: temp,
                size_bytes,
                file_count,
                requires_admin: false,
                safe: true,
            });
        }

        let win_temp = PathBuf::from(r"C:\Windows\Temp");
        let (size_bytes, file_count) = dir_stats(&win_temp);
        targets.push(CleanTarget {
            id: "win_system_temp".into(),
            name: "Temporales del Sistema (Windows\\Temp)".into(),
            description: "Archivos temporales globales de instaladores y servicios del sistema.".into(),
            path_hint: r"C:\Windows\Temp".into(),
            size_bytes,
            file_count,
            requires_admin: true,
            safe: true,
        });

        if let Some(local_app) = dirs::data_local_dir() {
            let dx_cache = local_app.join("D3DSCache");
            let (size_bytes, file_count) = dir_stats(&dx_cache);
            targets.push(CleanTarget {
                id: "win_dx_shader_cache".into(),
                name: "Caché de Shaders DirectX (D3DSCache)".into(),
                description: "Útil si notas stuttering tras actualizar drivers de GPU. Los juegos regeneran shaders al abrir.".into(),
                path_hint: dx_cache.to_string_lossy().to_string(),
                size_bytes,
                file_count,
                requires_admin: false,
                safe: true,
            });

            let crash_dumps = local_app.join("CrashDumps");
            let (size_bytes, file_count) = dir_stats(&crash_dumps);
            targets.push(CleanTarget {
                id: "win_crash_dumps".into(),
                name: "Volcados de Fallo (CrashDumps)".into(),
                description: "Archivos .dmp antiguos generados cuando alguna aplicación se cerró inesperadamente.".into(),
                path_hint: crash_dumps.to_string_lossy().to_string(),
                size_bytes,
                file_count,
                requires_admin: false,
                safe: true,
            });
        }

        targets.push(CleanTarget {
            id: "win_dns_cache".into(),
            name: "Caché DNS de Windows".into(),
            description: "Limpia entradas DNS antiguas ejecutando ipconfig /flushdns.".into(),
            path_hint: "ipconfig /flushdns".into(),
            size_bytes: 0,
            file_count: 0,
            requires_admin: false,
            safe: true,
        });
    }

    #[cfg(target_os = "linux")]
    {
        if let Some(cache_dir) = dirs::cache_dir() {
            let thumbs = cache_dir.join("thumbnails");
            let (size_bytes, file_count) = dir_stats(&thumbs);
            targets.push(CleanTarget {
                id: "linux_thumbnails".into(),
                name: "Caché de Miniaturas".into(),
                description: "Miniaturas acumuladas en ~/.cache/thumbnails por el gestor de archivos.".into(),
                path_hint: thumbs.to_string_lossy().to_string(),
                size_bytes,
                file_count,
                requires_admin: false,
                safe: true,
            });

            let mesa_cache = cache_dir.join("mesa_shader_cache");
            let (size_bytes, file_count) = dir_stats(&mesa_cache);
            targets.push(CleanTarget {
                id: "linux_mesa_shaders".into(),
                name: "Caché de Shaders Mesa/Vulkan".into(),
                description: "Útil tras actualizar drivers gráficos o Proton para evitar stuttering por caché obsoleta.".into(),
                path_hint: mesa_cache.to_string_lossy().to_string(),
                size_bytes,
                file_count,
                requires_admin: false,
                safe: true,
            });
        }

        let journal_dir = PathBuf::from("/var/log/journal");
        let (size_bytes, file_count) = dir_stats(&journal_dir);
        targets.push(CleanTarget {
            id: "linux_journal_logs".into(),
            name: "Logs antiguos de systemd (journalctl)".into(),
            description: "Reduce el registro de systemd manteniendo solo los últimos 7 días (journalctl --vacuum-time=7d).".into(),
            path_hint: "/var/log/journal".into(),
            size_bytes,
            file_count,
            requires_admin: true,
            safe: true,
        });

        targets.push(CleanTarget {
            id: "linux_pkg_cache".into(),
            name: "Caché del Gestor de Paquetes (apt / dnf / pacman)".into(),
            description: "Elimina paquetes descargados obsoletos según la distribución detectada.".into(),
            path_hint: "apt clean / dnf clean all / pacman -Sc".into(),
            size_bytes: 0,
            file_count: 0,
            requires_admin: true,
            safe: true,
        });
    }

    targets
}

pub fn run_clean_target(target_id: &str, dry_run: bool) -> CleanResult {
    let mut logs = Vec::new();

    #[cfg(target_os = "windows")]
    {
        use crate::elevation::CREATE_NO_WINDOW;
        use std::os::windows::process::CommandExt;
        use std::process::Command;

        match target_id {
            "win_user_temp" => {
                let temp = std::env::var("TEMP").unwrap_or_default();
                let (freed, count) = clean_directory_contents(Path::new(&temp), dry_run, &mut logs);
                return CleanResult {
                    target_id: target_id.into(),
                    success: true,
                    dry_run,
                    freed_bytes: freed,
                    files_removed: count,
                    message: "Temporales del usuario procesados.".into(),
                    logs,
                };
            }
            "win_system_temp" => {
                let (freed, count) =
                    clean_directory_contents(Path::new(r"C:\Windows\Temp"), dry_run, &mut logs);
                return CleanResult {
                    target_id: target_id.into(),
                    success: true,
                    dry_run,
                    freed_bytes: freed,
                    files_removed: count,
                    message: "Temporales de Windows procesados.".into(),
                    logs,
                };
            }
            "win_dx_shader_cache" => {
                let p = dirs::data_local_dir()
                    .unwrap_or_default()
                    .join("D3DSCache");
                let (freed, count) = clean_directory_contents(&p, dry_run, &mut logs);
                return CleanResult {
                    target_id: target_id.into(),
                    success: true,
                    dry_run,
                    freed_bytes: freed,
                    files_removed: count,
                    message: "Caché de shaders DirectX procesada.".into(),
                    logs,
                };
            }
            "win_crash_dumps" => {
                let p = dirs::data_local_dir()
                    .unwrap_or_default()
                    .join("CrashDumps");
                let (freed, count) = clean_directory_contents(&p, dry_run, &mut logs);
                return CleanResult {
                    target_id: target_id.into(),
                    success: true,
                    dry_run,
                    freed_bytes: freed,
                    files_removed: count,
                    message: "Volcados de fallo procesados.".into(),
                    logs,
                };
            }
            "win_dns_cache" => {
                if dry_run {
                    logs.push("[DRY-RUN] ipconfig /flushdns".into());
                    return CleanResult {
                        target_id: target_id.into(),
                        success: true,
                        dry_run: true,
                        freed_bytes: 0,
                        files_removed: 0,
                        message: "[SIMULACIÓN] Se limpiaría la caché DNS.".into(),
                        logs,
                    };
                }
                let mut cmd = Command::new("ipconfig");
                cmd.arg("/flushdns").creation_flags(CREATE_NO_WINDOW);
                match cmd.output() {
                    Ok(out) => {
                        logs.push(String::from_utf8_lossy(&out.stdout).trim().to_string());
                        return CleanResult {
                            target_id: target_id.into(),
                            success: out.status.success(),
                            dry_run: false,
                            freed_bytes: 0,
                            files_removed: 0,
                            message: "Caché DNS limpiada.".into(),
                            logs,
                        };
                    }
                    Err(e) => {
                        logs.push(format!("Error: {}", e));
                        return CleanResult {
                            target_id: target_id.into(),
                            success: false,
                            dry_run: false,
                            freed_bytes: 0,
                            files_removed: 0,
                            message: format!("Error limpiando DNS: {}", e),
                            logs,
                        };
                    }
                }
            }
            _ => {}
        }
    }

    #[cfg(target_os = "linux")]
    {
        use std::process::Command;

        match target_id {
            "linux_thumbnails" => {
                let p = dirs::cache_dir().unwrap_or_default().join("thumbnails");
                let (freed, count) = clean_directory_contents(&p, dry_run, &mut logs);
                return CleanResult {
                    target_id: target_id.into(),
                    success: true,
                    dry_run,
                    freed_bytes: freed,
                    files_removed: count,
                    message: "Caché de miniaturas procesada.".into(),
                    logs,
                };
            }
            "linux_mesa_shaders" => {
                let p = dirs::cache_dir()
                    .unwrap_or_default()
                    .join("mesa_shader_cache");
                let (freed, count) = clean_directory_contents(&p, dry_run, &mut logs);
                return CleanResult {
                    target_id: target_id.into(),
                    success: true,
                    dry_run,
                    freed_bytes: freed,
                    files_removed: count,
                    message: "Caché de shaders Mesa procesada.".into(),
                    logs,
                };
            }
            "linux_journal_logs" => {
                if dry_run {
                    logs.push("[DRY-RUN] journalctl --vacuum-time=7d".into());
                    return CleanResult {
                        target_id: target_id.into(),
                        success: true,
                        dry_run: true,
                        freed_bytes: 0,
                        files_removed: 0,
                        message: "[SIMULACIÓN] Se limpiarían logs de systemd > 7 días.".into(),
                        logs,
                    };
                }
                match Command::new("journalctl").arg("--vacuum-time=7d").output() {
                    Ok(out) => {
                        logs.push(String::from_utf8_lossy(&out.stdout).trim().to_string());
                        logs.push(String::from_utf8_lossy(&out.stderr).trim().to_string());
                        return CleanResult {
                            target_id: target_id.into(),
                            success: out.status.success(),
                            dry_run: false,
                            freed_bytes: 0,
                            files_removed: 0,
                            message: if out.status.success() {
                                "Logs de systemd reducidos a 7 días.".into()
                            } else {
                                "Requiere permisos root para journalctl --vacuum-time=7d.".into()
                            },
                            logs,
                        };
                    }
                    Err(e) => {
                        return CleanResult {
                            target_id: target_id.into(),
                            success: false,
                            dry_run: false,
                            freed_bytes: 0,
                            files_removed: 0,
                            message: format!("Error ejecutando journalctl: {}", e),
                            logs,
                        };
                    }
                }
            }
            "linux_pkg_cache" => {
                let (bin, args): (&str, Vec<&str>) = if Path::new("/usr/bin/apt-get").exists() {
                    ("apt-get", vec!["clean"])
                } else if Path::new("/usr/bin/dnf").exists() {
                    ("dnf", vec!["clean", "all"])
                } else if Path::new("/usr/bin/pacman").exists() {
                    ("pacman", vec!["-Sc", "--noconfirm"])
                } else {
                    return CleanResult {
                        target_id: target_id.into(),
                        success: false,
                        dry_run,
                        freed_bytes: 0,
                        files_removed: 0,
                        message: "No se detectó apt, dnf ni pacman.".into(),
                        logs,
                    };
                };

                if dry_run {
                    logs.push(format!("[DRY-RUN] {} {}", bin, args.join(" ")));
                    return CleanResult {
                        target_id: target_id.into(),
                        success: true,
                        dry_run: true,
                        freed_bytes: 0,
                        files_removed: 0,
                        message: format!("[SIMULACIÓN] Se ejecutaría {} {}", bin, args.join(" ")),
                        logs,
                    };
                }

                match Command::new(bin).args(&args).output() {
                    Ok(out) => {
                        logs.push(String::from_utf8_lossy(&out.stdout).trim().to_string());
                        logs.push(String::from_utf8_lossy(&out.stderr).trim().to_string());
                        return CleanResult {
                            target_id: target_id.into(),
                            success: out.status.success(),
                            dry_run: false,
                            freed_bytes: 0,
                            files_removed: 0,
                            message: if out.status.success() {
                                format!("Caché de {} limpiada.", bin)
                            } else {
                                format!("Error ejecutando {} (requiere root).", bin)
                            },
                            logs,
                        };
                    }
                    Err(e) => {
                        return CleanResult {
                            target_id: target_id.into(),
                            success: false,
                            dry_run: false,
                            freed_bytes: 0,
                            files_removed: 0,
                            message: format!("Error ejecutando {}: {}", bin, e),
                            logs,
                        };
                    }
                }
            }
            _ => {}
        }
    }

    CleanResult {
        target_id: target_id.into(),
        success: false,
        dry_run,
        freed_bytes: 0,
        files_removed: 0,
        message: format!("Objetivo de limpieza desconocido: {}", target_id),
        logs,
    }
}
