use crate::models::{RamActionInfo, RamCleanResult, RamDetails};

#[cfg(target_os = "windows")]
mod imp {
    use super::*;
    use std::ffi::c_void;
    use std::mem::{size_of, zeroed};
    use std::ptr::null_mut;

    const TOKEN_ADJUST_PRIVILEGES: u32 = 0x0020;
    const TOKEN_QUERY: u32 = 0x0008;
    const SE_PRIVILEGE_ENABLED: u32 = 0x0000_0002;
    const ERROR_NOT_ALL_ASSIGNED: u32 = 1300;

    const SYSTEM_FILECACHE_INFORMATION: u32 = 21;
    const SYSTEM_MEMORY_LIST_INFORMATION: u32 = 80;

    const MEMORY_EMPTY_WORKING_SETS: u32 = 2;
    const MEMORY_FLUSH_MODIFIED_LIST: u32 = 3;
    const MEMORY_PURGE_STANDBY_LIST: u32 = 4;
    const MEMORY_PURGE_LOW_PRIORITY_STANDBY_LIST: u32 = 5;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Luid {
        low_part: u32,
        high_part: i32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct LuidAndAttributes {
        luid: Luid,
        attributes: u32,
    }

    #[repr(C)]
    struct TokenPrivileges {
        privilege_count: u32,
        privileges: [LuidAndAttributes; 1],
    }

    #[repr(C)]
    struct MemoryStatusEx {
        dw_length: u32,
        dw_memory_load: u32,
        ull_total_phys: u64,
        ull_avail_phys: u64,
        ull_total_page_file: u64,
        ull_avail_page_file: u64,
        ull_total_virtual: u64,
        ull_avail_virtual: u64,
        ull_avail_extended_virtual: u64,
    }

    #[repr(C)]
    struct PerformanceInformation {
        cb: u32,
        commit_total: usize,
        commit_limit: usize,
        commit_peak: usize,
        physical_total: usize,
        physical_available: usize,
        system_cache: usize,
        kernel_total: usize,
        kernel_paged: usize,
        kernel_nonpaged: usize,
        page_size: usize,
        handle_count: u32,
        process_count: u32,
        thread_count: u32,
    }

    #[repr(C)]
    struct SystemFileCacheInformation {
        current_size: usize,
        peak_size: usize,
        page_fault_count: u32,
        minimum_working_set: usize,
        maximum_working_set: usize,
        current_size_including_transition_in_pages: usize,
        peak_size_including_transition_in_pages: usize,
        transition_repurpose_count: u32,
        flags: u32,
    }

    type NtSetSystemInformationFn = unsafe extern "system" fn(u32, *mut c_void, u32) -> i32;

    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn CloseHandle(h_object: *mut c_void) -> i32;
        fn GetLastError() -> u32;
        fn GetModuleHandleW(lp_module_name: *const u16) -> *mut c_void;
        fn GetProcAddress(h_module: *mut c_void, lp_proc_name: *const u8) -> *const c_void;
        fn GlobalMemoryStatusEx(lp_buffer: *mut MemoryStatusEx) -> i32;
        fn K32GetPerformanceInfo(p_performance_information: *mut PerformanceInformation, cb: u32) -> i32;
    }

    #[link(name = "advapi32")]
    extern "system" {
        fn OpenProcessToken(
            process_handle: *mut c_void,
            desired_access: u32,
            token_handle: *mut *mut c_void,
        ) -> i32;
        fn LookupPrivilegeValueW(
            lp_system_name: *const u16,
            lp_name: *const u16,
            lp_luid: *mut Luid,
        ) -> i32;
        fn AdjustTokenPrivileges(
            token_handle: *mut c_void,
            disable_all_privileges: i32,
            new_state: *const TokenPrivileges,
            buffer_length: u32,
            previous_state: *mut c_void,
            return_length: *mut u32,
        ) -> i32;
    }

    fn wide_null(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn enable_privilege(priv_name: &str) -> Result<(), String> {
        unsafe {
            let mut token: *mut c_void = null_mut();
            if OpenProcessToken(
                GetCurrentProcess(),
                TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY,
                &mut token,
            ) == 0
            {
                return Err(format!("OpenProcessToken falló (código {})", GetLastError()));
            }

            let mut luid = Luid {
                low_part: 0,
                high_part: 0,
            };
            let wide = wide_null(priv_name);
            if LookupPrivilegeValueW(std::ptr::null(), wide.as_ptr(), &mut luid) == 0 {
                let err = GetLastError();
                CloseHandle(token);
                return Err(format!("LookupPrivilegeValueW({}) falló ({})", priv_name, err));
            }

            let tp = TokenPrivileges {
                privilege_count: 1,
                privileges: [LuidAndAttributes {
                    luid,
                    attributes: SE_PRIVILEGE_ENABLED,
                }],
            };

            let ok = AdjustTokenPrivileges(
                token,
                0,
                &tp,
                size_of::<TokenPrivileges>() as u32,
                null_mut(),
                null_mut(),
            );
            let last_err = GetLastError();
            CloseHandle(token);

            if ok == 0 || last_err == ERROR_NOT_ALL_ASSIGNED {
                return Err(format!(
                    "Se requiere ejecutar como Administrador para habilitar {} (código {})",
                    priv_name, last_err
                ));
            }
            Ok(())
        }
    }

    fn load_nt_set_system_information() -> Result<NtSetSystemInformationFn, String> {
        unsafe {
            let ntdll = wide_null("ntdll.dll");
            let hmod = GetModuleHandleW(ntdll.as_ptr());
            if hmod.is_null() {
                return Err("No se pudo obtener handle de ntdll.dll".into());
            }
            let proc = GetProcAddress(hmod, b"NtSetSystemInformation\0".as_ptr());
            if proc.is_null() {
                return Err("No se encontró NtSetSystemInformation en ntdll.dll".into());
            }
            Ok(std::mem::transmute::<*const c_void, NtSetSystemInformationFn>(proc))
        }
    }

    fn nt_memory_list_cmd(command: u32, label: &str) -> Result<String, String> {
        enable_privilege("SeProfileSingleProcessPrivilege")?;
        let nt_set = load_nt_set_system_information()?;
        let mut cmd = command;
        let status = unsafe {
            nt_set(
                SYSTEM_MEMORY_LIST_INFORMATION,
                (&mut cmd as *mut u32).cast::<c_void>(),
                size_of::<u32>() as u32,
            )
        };
        if status == 0 {
            Ok(format!("NTSTATUS 0x00000000 — {} completado.", label))
        } else {
            Err(format!(
                "{} devolvió NTSTATUS 0x{:08X} (requiere permisos de Administrador).",
                label, status as u32
            ))
        }
    }

    fn nt_empty_system_working_set() -> Result<String, String> {
        enable_privilege("SeIncreaseQuotaPrivilege")?;
        let nt_set = load_nt_set_system_information()?;
        let mut info: SystemFileCacheInformation = unsafe { zeroed() };
        info.minimum_working_set = usize::MAX;
        info.maximum_working_set = usize::MAX;
        let status = unsafe {
            nt_set(
                SYSTEM_FILECACHE_INFORMATION,
                (&mut info as *mut SystemFileCacheInformation).cast::<c_void>(),
                size_of::<SystemFileCacheInformation>() as u32,
            )
        };
        if status == 0 {
            Ok("NTSTATUS 0x00000000 — System Working Set vaciado.".into())
        } else {
            Err(format!(
                "Empty System Working Set devolvió NTSTATUS 0x{:08X} (requiere Administrador).",
                status as u32
            ))
        }
    }

    pub fn get_ram_details() -> RamDetails {
        unsafe {
            let mut ms: MemoryStatusEx = zeroed();
            ms.dw_length = size_of::<MemoryStatusEx>() as u32;
            let _ = GlobalMemoryStatusEx(&mut ms);

            let mut pi: PerformanceInformation = zeroed();
            pi.cb = size_of::<PerformanceInformation>() as u32;
            let has_pi = K32GetPerformanceInfo(&mut pi, pi.cb) != 0;

            let total_bytes = ms.ull_total_phys;
            let available_bytes = ms.ull_avail_phys;
            let active_used_bytes = total_bytes.saturating_sub(available_bytes);

            let (cached_standby_bytes, commit_used_bytes, commit_limit_bytes, process_count) =
                if has_pi {
                    let ps = pi.page_size as u64;
                    let cache = (pi.system_cache as u64).saturating_mul(ps).min(available_bytes);
                    let c_used = (pi.commit_total as u64).saturating_mul(ps);
                    let c_lim = (pi.commit_limit as u64).saturating_mul(ps);
                    (cache, c_used, c_lim, pi.process_count)
                } else {
                    (0, 0, 0, 0)
                };

            let free_bytes = available_bytes.saturating_sub(cached_standby_bytes);
            let usage_percent = if total_bytes > 0 {
                ((active_used_bytes as f64 / total_bytes as f64) * 100.0) as f32
            } else {
                ms.dw_memory_load as f32
            };

            RamDetails {
                os_family: "windows".into(),
                total_bytes,
                active_used_bytes,
                cached_standby_bytes,
                free_bytes,
                available_bytes,
                commit_used_bytes,
                commit_limit_bytes,
                usage_percent,
                process_count,
            }
        }
    }

    pub fn list_ram_actions() -> Vec<RamActionInfo> {
        vec![
            RamActionInfo {
                id: "win_standby_list".into(),
                name: "Vaciar Standby List (Recomendado Gaming)".into(),
                description: "Equivalente a 'Empty Standby List' en RAMMap. Libera páginas en espera que pueden provocar micro-stuttering en juegos de Windows 10/11.".into(),
                technical_cmd: "NtSetSystemInformation(SystemMemoryListInformation, MemoryPurgeStandbyList = 4)".into(),
                recommended: true,
                requires_admin: true,
            },
            RamActionInfo {
                id: "win_priority0_standby".into(),
                name: "Vaciar Priority 0 Standby List (Ultra Suave)".into(),
                description: "Equivalente a 'Empty Priority 0 Standby List' en RAMMap. Limpia solo las páginas en espera de menor prioridad sin afectar caché caliente.".into(),
                technical_cmd: "NtSetSystemInformation(SystemMemoryListInformation, MemoryPurgeLowPriorityStandbyList = 5)".into(),
                recommended: false,
                requires_admin: true,
            },
            RamActionInfo {
                id: "win_working_sets".into(),
                name: "Vaciar Working Sets de Procesos (Solo Sin Juegos Abiertos)".into(),
                description: "Equivalente a 'Empty Working Sets' en RAMMap. ⚠️ No lo uses mientras juegas (Minecraft) ni en directo (TikTok LIVE / OBS) porque provoca tirones temporales al recargar páginas de memoria.".into(),
                technical_cmd: "NtSetSystemInformation(SystemMemoryListInformation, MemoryEmptyWorkingSets = 2)".into(),
                recommended: false,
                requires_admin: true,
            },
            RamActionInfo {
                id: "win_modified_list".into(),
                name: "Vaciar Modified Page List".into(),
                description: "Equivalente a 'Empty Modified Page List' en RAMMap. Vuelca páginas modificadas pendientes al disco para dejarlas listas para liberación.".into(),
                technical_cmd: "NtSetSystemInformation(SystemMemoryListInformation, MemoryFlushModifiedList = 3)".into(),
                recommended: false,
                requires_admin: true,
            },
            RamActionInfo {
                id: "win_system_working_set".into(),
                name: "Vaciar System Working Set (Caché de Archivos)".into(),
                description: "Equivalente a 'Empty System Working Set' en RAMMap. Libera memoria usada por el caché de archivos del kernel.".into(),
                technical_cmd: "NtSetSystemInformation(SystemFileCacheInformation, Min/Max = MAX)".into(),
                recommended: false,
                requires_admin: true,
            },
        ]
    }

    pub fn execute_ram_clean(action_id: &str, dry_run: bool) -> RamCleanResult {
        let before = get_ram_details();
        let mut logs = Vec::new();

        if dry_run {
            let simulated_steps: Vec<&str> = match action_id {
                "full_rammap" | "win_full_rammap" => vec![
                    "[DRY-RUN] Habilitar SeProfileSingleProcessPrivilege y SeIncreaseQuotaPrivilege",
                    "[DRY-RUN] NtSetSystemInformation(80, MemoryEmptyWorkingSets=2)",
                    "[DRY-RUN] NtSetSystemInformation(80, MemoryFlushModifiedList=3)",
                    "[DRY-RUN] NtSetSystemInformation(21, SystemFileCacheInformation Min/Max=MAX)",
                    "[DRY-RUN] NtSetSystemInformation(80, MemoryPurgeStandbyList=4)",
                ],
                "win_standby_list" => vec![
                    "[DRY-RUN] NtSetSystemInformation(80, MemoryPurgeStandbyList=4)",
                ],
                "win_priority0_standby" => vec![
                    "[DRY-RUN] NtSetSystemInformation(80, MemoryPurgeLowPriorityStandbyList=5)",
                ],
                "win_working_sets" => vec![
                    "[DRY-RUN] NtSetSystemInformation(80, MemoryEmptyWorkingSets=2)",
                ],
                "win_modified_list" => vec![
                    "[DRY-RUN] NtSetSystemInformation(80, MemoryFlushModifiedList=3)",
                ],
                "win_system_working_set" => vec![
                    "[DRY-RUN] NtSetSystemInformation(21, SystemFileCacheInformation Min/Max=MAX)",
                ],
                _ => vec!["[DRY-RUN] Acción desconocida"],
            };
            return RamCleanResult {
                action_id: action_id.into(),
                success: true,
                dry_run: true,
                freed_bytes: 0,
                cache_cleared_bytes: 0,
                message: "[SIMULACIÓN] Se ejecutaría limpieza nativa de RAM estilo RAMMap.".into(),
                logs: simulated_steps.into_iter().map(String::from).collect(),
                before,
                after: get_ram_details(),
            };
        }

        let mut all_ok = true;
        match action_id {
            "full_rammap" | "win_full_rammap" => {
                let steps: Vec<Result<String, String>> = vec![
                    nt_memory_list_cmd(MEMORY_EMPTY_WORKING_SETS, "Empty Working Sets"),
                    nt_memory_list_cmd(MEMORY_FLUSH_MODIFIED_LIST, "Empty Modified Page List"),
                    nt_empty_system_working_set(),
                    nt_memory_list_cmd(MEMORY_PURGE_STANDBY_LIST, "Empty Standby List"),
                ];
                for res in steps {
                    match res {
                        Ok(m) => logs.push(format!("OK: {}", m)),
                        Err(e) => {
                            all_ok = false;
                            logs.push(format!("ERROR: {}", e));
                        }
                    }
                }
            }
            "win_standby_list" => match nt_memory_list_cmd(MEMORY_PURGE_STANDBY_LIST, "Empty Standby List") {
                Ok(m) => logs.push(format!("OK: {}", m)),
                Err(e) => {
                    all_ok = false;
                    logs.push(format!("ERROR: {}", e));
                }
            },
            "win_priority0_standby" => {
                match nt_memory_list_cmd(
                    MEMORY_PURGE_LOW_PRIORITY_STANDBY_LIST,
                    "Empty Priority 0 Standby List",
                ) {
                    Ok(m) => logs.push(format!("OK: {}", m)),
                    Err(e) => {
                        all_ok = false;
                        logs.push(format!("ERROR: {}", e));
                    }
                }
            }
            "win_working_sets" => {
                match nt_memory_list_cmd(MEMORY_EMPTY_WORKING_SETS, "Empty Working Sets") {
                    Ok(m) => logs.push(format!("OK: {}", m)),
                    Err(e) => {
                        all_ok = false;
                        logs.push(format!("ERROR: {}", e));
                    }
                }
            }
            "win_modified_list" => {
                match nt_memory_list_cmd(MEMORY_FLUSH_MODIFIED_LIST, "Empty Modified Page List") {
                    Ok(m) => logs.push(format!("OK: {}", m)),
                    Err(e) => {
                        all_ok = false;
                        logs.push(format!("ERROR: {}", e));
                    }
                }
            }
            "win_system_working_set" => match nt_empty_system_working_set() {
                Ok(m) => logs.push(format!("OK: {}", m)),
                Err(e) => {
                    all_ok = false;
                    logs.push(format!("ERROR: {}", e));
                }
            },
            _ => {
                all_ok = false;
                logs.push(format!("Acción de RAM desconocida: {}", action_id));
            }
        }

        // Small pause so kernel memory counters reflect the purge
        std::thread::sleep(std::time::Duration::from_millis(160));
        let after = get_ram_details();

        let freed_active = before.active_used_bytes.saturating_sub(after.active_used_bytes);
        let cache_cleared = before
            .cached_standby_bytes
            .saturating_sub(after.cached_standby_bytes);
        let free_gained = after.free_bytes.saturating_sub(before.free_bytes);
        let headline_freed = free_gained.max(freed_active).max(cache_cleared);

        let message = if all_ok {
            format!(
                "Limpieza RAM completada ({:.1} MB liberados / pasados a libre).",
                headline_freed as f64 / 1_048_576.0
            )
        } else {
            "No se pudo completar la limpieza de RAM. Ejecuta MKFZ Optimizer como Administrador.".into()
        };

        RamCleanResult {
            action_id: action_id.into(),
            success: all_ok,
            dry_run: false,
            freed_bytes: headline_freed,
            cache_cleared_bytes: cache_cleared,
            message,
            logs,
            before,
            after,
        }
    }
}

#[cfg(target_os = "linux")]
mod imp {
    use super::*;
    use std::collections::HashMap;
    use std::fs;
    use std::process::Command;

    fn parse_meminfo() -> HashMap<String, u64> {
        let mut map = HashMap::new();
        if let Ok(content) = fs::read_to_string("/proc/meminfo") {
            for line in content.lines() {
                if let Some((k, rest)) = line.split_once(':') {
                    if let Some(num_str) = rest.split_whitespace().next() {
                        if let Ok(kb) = num_str.parse::<u64>() {
                            map.insert(k.trim().to_string(), kb.saturating_mul(1024));
                        }
                    }
                }
            }
        }
        map
    }

    pub fn get_ram_details() -> RamDetails {
        let m = parse_meminfo();
        let total = *m.get("MemTotal").unwrap_or(&0);
        let free = *m.get("MemFree").unwrap_or(&0);
        let avail = *m.get("MemAvailable").unwrap_or(&free);
        let buffers = *m.get("Buffers").unwrap_or(&0);
        let cached = *m.get("Cached").unwrap_or(&0);
        let sreclaim = *m.get("SReclaimable").unwrap_or(&0);
        let swap_total = *m.get("SwapTotal").unwrap_or(&0);
        let swap_free = *m.get("SwapFree").unwrap_or(&0);

        let cached_standby = buffers.saturating_add(cached).saturating_add(sreclaim);
        let active_used = total.saturating_sub(avail);
        let usage_percent = if total > 0 {
            ((active_used as f64 / total as f64) * 100.0) as f32
        } else {
            0.0
        };

        let proc_count = fs::read_dir("/proc")
            .map(|rd| {
                rd.flatten()
                    .filter(|e| e.file_name().to_string_lossy().chars().all(|c| c.is_ascii_digit()))
                    .count() as u32
            })
            .unwrap_or(0);

        RamDetails {
            os_family: "linux".into(),
            total_bytes: total,
            active_used_bytes: active_used,
            cached_standby_bytes: cached_standby,
            free_bytes: free,
            available_bytes: avail,
            commit_used_bytes: swap_total.saturating_sub(swap_free),
            commit_limit_bytes: swap_total,
            usage_percent,
            process_count: proc_count,
        }
    }

    pub fn list_ram_actions() -> Vec<RamActionInfo> {
        vec![
            RamActionInfo {
                id: "linux_all_caches".into(),
                name: "Vaciar PageCache + Slab (Equivalente RAMMap)".into(),
                description: "Sincroniza buffers a disco (`sync`) y vacía PageCache, dentries e inodes (`drop_caches = 3`).".into(),
                technical_cmd: "sync && echo 3 > /proc/sys/vm/drop_caches".into(),
                recommended: true,
                requires_admin: true,
            },
            RamActionInfo {
                id: "linux_pagecache".into(),
                name: "Vaciar solo PageCache".into(),
                description: "Limpia únicamente caché de archivos en RAM manteniendo objetos slab del kernel (`drop_caches = 1`).".into(),
                technical_cmd: "sync && echo 1 > /proc/sys/vm/drop_caches".into(),
                recommended: false,
                requires_admin: true,
            },
            RamActionInfo {
                id: "linux_slab".into(),
                name: "Vaciar Objetos Slab (Dentries e Inodes)".into(),
                description: "Libera caché de metadatos del sistema de archivos (`drop_caches = 2`).".into(),
                technical_cmd: "sync && echo 2 > /proc/sys/vm/drop_caches".into(),
                recommended: false,
                requires_admin: true,
            },
            RamActionInfo {
                id: "linux_compact_memory".into(),
                name: "Compactar Memoria RAM".into(),
                description: "Reduce la fragmentación de páginas de memoria para mejorar asignaciones grandes (juegos/HugePages).".into(),
                technical_cmd: "echo 1 > /proc/sys/vm/compact_memory".into(),
                recommended: false,
                requires_admin: true,
            },
        ]
    }

    pub fn execute_ram_clean(action_id: &str, dry_run: bool) -> RamCleanResult {
        let before = get_ram_details();
        let mut logs = Vec::new();

        if dry_run {
            let cmd = match action_id {
                "full_rammap" | "linux_all_caches" => "sync && echo 3 > /proc/sys/vm/drop_caches && echo 1 > /proc/sys/vm/compact_memory",
                "linux_pagecache" => "sync && echo 1 > /proc/sys/vm/drop_caches",
                "linux_slab" => "sync && echo 2 > /proc/sys/vm/drop_caches",
                "linux_compact_memory" => "echo 1 > /proc/sys/vm/compact_memory",
                _ => "Acción desconocida",
            };
            logs.push(format!("[DRY-RUN] {}", cmd));
            return RamCleanResult {
                action_id: action_id.into(),
                success: true,
                dry_run: true,
                freed_bytes: 0,
                cache_cleared_bytes: 0,
                message: "[SIMULACIÓN] Se ejecutaría limpieza de cachés de RAM en Linux.".into(),
                logs,
                before,
                after: get_ram_details(),
            };
        }

        let _ = Command::new("sync").status();
        logs.push("OK: sync completado.".into());

        let mut ok = true;
        let write_proc = |path: &str, val: &str, logs: &mut Vec<String>| -> bool {
            match fs::write(path, val) {
                Ok(_) => {
                    logs.push(format!("OK: escrito '{}' en {}", val.trim(), path));
                    true
                }
                Err(e) => {
                    logs.push(format!("ERROR escribiendo {} (requiere root): {}", path, e));
                    false
                }
            }
        };

        match action_id {
            "full_rammap" => {
                ok &= write_proc("/proc/sys/vm/drop_caches", "3\n", &mut logs);
                let _ = write_proc("/proc/sys/vm/compact_memory", "1\n", &mut logs);
            }
            "linux_all_caches" => {
                ok &= write_proc("/proc/sys/vm/drop_caches", "3\n", &mut logs);
            }
            "linux_pagecache" => {
                ok &= write_proc("/proc/sys/vm/drop_caches", "1\n", &mut logs);
            }
            "linux_slab" => {
                ok &= write_proc("/proc/sys/vm/drop_caches", "2\n", &mut logs);
            }
            "linux_compact_memory" => {
                ok &= write_proc("/proc/sys/vm/compact_memory", "1\n", &mut logs);
            }
            _ => {
                ok = false;
                logs.push(format!("Acción desconocida: {}", action_id));
            }
        }

        std::thread::sleep(std::time::Duration::from_millis(120));
        let after = get_ram_details();
        let cache_cleared = before
            .cached_standby_bytes
            .saturating_sub(after.cached_standby_bytes);
        let free_gained = after.free_bytes.saturating_sub(before.free_bytes);
        let headline = free_gained.max(cache_cleared);

        RamCleanResult {
            action_id: action_id.into(),
            success: ok,
            dry_run: false,
            freed_bytes: headline,
            cache_cleared_bytes: cache_cleared,
            message: if ok {
                format!(
                    "Cachés de RAM liberadas ({:.1} MB pasados a memoria libre).",
                    headline as f64 / 1_048_576.0
                )
            } else {
                "Error limpiando RAM (requiere ejecutar con permisos de root / pkexec).".into()
            },
            logs,
            before,
            after,
        }
    }
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
mod imp {
    use super::*;
    pub fn get_ram_details() -> RamDetails {
        RamDetails {
            os_family: std::env::consts::OS.into(),
            total_bytes: 0,
            active_used_bytes: 0,
            cached_standby_bytes: 0,
            free_bytes: 0,
            available_bytes: 0,
            commit_used_bytes: 0,
            commit_limit_bytes: 0,
            usage_percent: 0.0,
            process_count: 0,
        }
    }
    pub fn list_ram_actions() -> Vec<RamActionInfo> {
        vec![]
    }
    pub fn execute_ram_clean(action_id: &str, dry_run: bool) -> RamCleanResult {
        let d = get_ram_details();
        RamCleanResult {
            action_id: action_id.into(),
            success: false,
            dry_run,
            freed_bytes: 0,
            cache_cleared_bytes: 0,
            message: "No soportado en este sistema operativo.".into(),
            logs: vec![],
            before: d.clone(),
            after: d,
        }
    }
}

pub use imp::{execute_ram_clean, get_ram_details, list_ram_actions};
