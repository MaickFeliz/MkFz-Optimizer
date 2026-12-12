use crate::elevation::is_elevated;
use crate::models::SystemOverview;
use sysinfo::{Disks, System};

fn detect_is_laptop() -> bool {
    #[cfg(target_os = "windows")]
    {
        #[repr(C)]
        struct SystemPowerStatus {
            ac_line_status: u8,
            battery_flag: u8,
            battery_life_percent: u8,
            system_status_flag: u8,
            battery_life_time: u32,
            battery_full_life_time: u32,
        }

        #[link(name = "kernel32")]
        extern "system" {
            fn GetSystemPowerStatus(lp_system_power_status: *mut SystemPowerStatus) -> i32;
        }

        let mut status = SystemPowerStatus {
            ac_line_status: 0,
            battery_flag: 128,
            battery_life_percent: 255,
            system_status_flag: 0,
            battery_life_time: u32::MAX,
            battery_full_life_time: u32::MAX,
        };
        let ok = unsafe { GetSystemPowerStatus(&mut status) };
        if ok != 0 {
            // 128 = No system battery, 255 = Unknown status
            return status.battery_flag != 128 && status.battery_flag != 255;
        }
        false
    }

    #[cfg(target_os = "linux")]
    {
        if let Ok(entries) = std::fs::read_dir("/sys/class/power_supply") {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_uppercase();
                if name.starts_with("BAT") {
                    return true;
                }
            }
        }
        false
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        false
    }
}

pub fn get_system_overview() -> SystemOverview {
    let mut sys = System::new_all();
    sys.refresh_cpu_all();
    std::thread::sleep(std::time::Duration::from_millis(120));
    sys.refresh_cpu_all();
    sys.refresh_memory();

    let cpu_brand = sys
        .cpus()
        .first()
        .map(|c| c.brand().trim().to_string())
        .unwrap_or_else(|| "CPU desconocida".to_string());
    let cpu_cores = sys.cpus().len();
    let cpu_usage = sys.global_cpu_usage();

    let ram_total_bytes = sys.total_memory() as f64;
    let ram_used_bytes = sys.used_memory() as f64;
    let ram_total_gb = ram_total_bytes / 1_073_741_824.0;
    let ram_used_gb = ram_used_bytes / 1_073_741_824.0;
    let ram_usage_percent = if ram_total_bytes > 0.0 {
        ((ram_used_bytes / ram_total_bytes) * 100.0) as f32
    } else {
        0.0
    };

    let disks = Disks::new_with_refreshed_list();
    let (disk_total_bytes, disk_avail_bytes) = disks
        .list()
        .iter()
        .find(|d| {
            let mp = d.mount_point().to_string_lossy();
            mp == "C:\\" || mp == "/"
        })
        .or_else(|| disks.list().first())
        .map(|d| (d.total_space() as f64, d.available_space() as f64))
        .unwrap_or((0.0, 0.0));

    let disk_used_bytes = (disk_total_bytes - disk_avail_bytes).max(0.0);
    let disk_total_gb = disk_total_bytes / 1_073_741_824.0;
    let disk_used_gb = disk_used_bytes / 1_073_741_824.0;
    let disk_usage_percent = if disk_total_bytes > 0.0 {
        ((disk_used_bytes / disk_total_bytes) * 100.0) as f32
    } else {
        0.0
    };

    let os_family = if cfg!(target_os = "windows") {
        "windows".to_string()
    } else if cfg!(target_os = "linux") {
        "linux".to_string()
    } else {
        std::env::consts::OS.to_string()
    };

    SystemOverview {
        os_family,
        os_name: System::name().unwrap_or_else(|| std::env::consts::OS.to_string()),
        os_version: System::os_version().unwrap_or_else(|| "N/A".to_string()),
        kernel_version: System::kernel_version().unwrap_or_else(|| "N/A".to_string()),
        hostname: System::host_name().unwrap_or_else(|| "PC".to_string()),
        cpu_brand,
        cpu_cores,
        cpu_usage,
        ram_total_gb,
        ram_used_gb,
        ram_usage_percent,
        disk_total_gb,
        disk_used_gb,
        disk_usage_percent,
        uptime_hours: System::uptime() as f64 / 3600.0,
        is_elevated: is_elevated(),
        is_laptop: detect_is_laptop(),
    }
}
