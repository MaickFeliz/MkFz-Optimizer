use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
pub const CREATE_NO_WINDOW: u32 = 0x08000000;

/// Checks if the current process is running with Administrator (Windows) or root (Linux) privileges.
pub fn is_elevated() -> bool {
    #[cfg(target_os = "windows")]
    {
        // `net session` succeeds only when running with elevated Administrator privileges.
        let mut cmd = Command::new("cmd");
        cmd.args(["/C", "net", "session"])
            .creation_flags(CREATE_NO_WINDOW);
        match cmd.output() {
            Ok(out) => out.status.success(),
            Err(_) => false,
        }
    }

    #[cfg(target_os = "linux")]
    {
        match Command::new("id").arg("-u").output() {
            Ok(out) => String::from_utf8_lossy(&out.stdout).trim() == "0",
            Err(_) => false,
        }
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        false
    }
}

/// Relaunches the current executable with elevated privileges (UAC on Windows, pkexec on Linux).
pub fn relaunch_elevated() -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| format!("No se pudo ubicar el ejecutable: {}", e))?;
    let exe_str = exe.to_string_lossy().to_string();

    #[cfg(target_os = "windows")]
    {
        let escaped = exe_str.replace('\'', "''");
        let ps_cmd = format!("Start-Process -FilePath '{}' -Verb RunAs", escaped);
        let mut cmd = Command::new("powershell");
        cmd.args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps_cmd])
            .creation_flags(CREATE_NO_WINDOW);
        cmd.spawn()
            .map_err(|e| format!("No se pudo solicitar elevación UAC: {}", e))?;
        Ok("Solicitud UAC enviada. Acepta el diálogo de Windows para abrir como Administrador.".into())
    }

    #[cfg(target_os = "linux")]
    {
        let display = std::env::var("DISPLAY").unwrap_or_else(|_| ":0".into());
        let xauth = std::env::var("XAUTHORITY").unwrap_or_default();
        let mut cmd = Command::new("pkexec");
        cmd.arg("env")
            .arg(format!("DISPLAY={}", display))
            .arg(format!("XAUTHORITY={}", xauth))
            .arg(&exe_str);
        cmd.spawn()
            .map_err(|e| format!("No se pudo iniciar pkexec (instala polkit o ejecuta con sudo): {}", e))?;
        Ok("Solicitud pkexec enviada. Ingresa tu contraseña para abrir con permisos de root.".into())
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        Err("Elevación automática no soportada en este sistema operativo.".into())
    }
}
