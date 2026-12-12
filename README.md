# MKFZ Optimizer

Optimizador de PC **multiplataforma (Windows y Linux)** construido con **Rust + Tauri v2 + React/TypeScript**, enfocado principalmente en **Gaming**, **Rendimiento**, **Red** y **Privacidad**, con **Modo Simulación (Dry-Run)** y **reversión automática mediante backups JSON**.

---

## Características principales

- **Motor nativo en Rust** (`src-tauri/src/`):
  - **Windows** (`tweaks/windows.rs`): acceso directo al Registro con `winreg` (sin flasheo de ventanas CMD), Modo Juego, HAGS, GameDVR real, Optimizaciones de Pantalla Completa, MMCSS (`Tasks\Games`), prioridad CPU `High` vía IFEO solo para juegos (sin dañar `svchost.exe`), Plan de Energía Alto Rendimiento, limpieza de telemetría (registro, tareas exactas y servicios puros sin romper búsqueda ni USB) y control de Windows Update vía políticas oficiales (sin renombrar DLLs de `System32`).
  - **Linux** (`tweaks/linux.rs`): archivos drop-in en `/etc/sysctl.d/` (`vm.max_map_count` para Steam/Proton, `kernel.split_lock_mitigate=0`, `vm.swappiness=10`, `vm.vfs_cache_pressure=50`, `vm.dirty_ratio`, TCP `BBR` + `fq`), CPU governor `performance`, `fstrim.timer`, animaciones GNOME y gestión de servicios opcionales.
- **100% Reversible**: guarda automáticamente el valor original en `backups.json` antes de aplicar cualquier ajuste, con restauración individual o global en 1 clic, más creación de **Punto de Restauración (Windows)** o **Snapshot `sysctl` (Linux)**.
- **Modo Simulación (Dry-Run)**: permite probar perfiles y ajustes viendo exactamente qué se cambiaría en la pestaña **Consola** sin modificar el sistema.
- **Perfil dedicado `Streaming + Gaming (TikTok LIVE / OBS)` + detección automática de Laptop**:
  - Detecta si el equipo es portátil o de escritorio para evitar thermal throttling en CPUs serie H/HS.
  - Desactiva HAGS cuando transmites en directo (evita lag de codificación GPU/NVENC en tarjetas de 4–6 GB), mantiene `SystemResponsiveness = 10` y elimina choques de prioridad CPU entre Minecraft (`javaw.exe`) y OBS/TikTok LIVE Studio.
- **Limpiador de RAM nativo (estilo RAMMap + Auto-Purge ISLC)** (`src-tauri/src/ram_cleaner.rs`):
  - **Windows**: invoca directamente `NtSetSystemInformation` en `ntdll.dll` (sin depender de `RAMMap.exe` externo) para *Empty Standby List*, *Empty Priority 0 Standby List*, *Empty Working Sets*, *Empty Modified Page List* y *Empty System Working Set*.
  - **Linux**: ejecuta `sync` + `/proc/sys/vm/drop_caches` (`1`/`2`/`3`) y `/proc/sys/vm/compact_memory`.
  - **Auto-Limpieza Inteligente**: opción para purgar automáticamente Standby/PageCache cuando la RAM libre baja de tu umbral configurado mientras juegas.
- **Limpieza Segura**: escanea y muestra el tamaño real de temporales, cachés de shaders DirectX/Mesa, CrashDumps, DNS y `journalctl`/gestor de paquetes (excluye `Prefetch` por diseño).
- **Elevación integrada**: botón de elevación mediante **UAC** en Windows y **pkexec** en Linux.

---

## Descarga

Revisa la sección de **[Releases](https://github.com/MaickFeliz/MkFz-Optimizer/releases)** para descargar los instaladores compilados automáticamente para **Windows (`.exe` / `.msi`)** y **Linux (`.AppImage` / `.deb`)**.

---

## Compilar desde el código fuente

### Requisitos

- **Node.js 20+**
- **Rust (stable)** vía [rustup](https://rustup.rs)
- **Windows**: Visual Studio 2022 Build Tools (*Desktop development with C++*)
- **Linux (Ubuntu / Debian)**:
  ```bash
  sudo apt update
  sudo apt install -y libwebkit2gtk-4.1-dev build-essential curl wget file \
    libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev policykit-1
  ```

### Comandos

```bash
git clone https://github.com/MaickFeliz/MkFz-Optimizer.git
cd MkFz-Optimizer

# Instalar dependencias frontend
npm install

# Ejecutar en modo desarrollo (ventana nativa Tauri)
npm run tauri dev

# Compilar instaladores de producción (.exe/.msi en Windows, .AppImage/.deb en Linux)
npm run tauri build
```

---

## Contribuir

¡Las contribuciones son bienvenidas! Lee [CONTRIBUTING.md](CONTRIBUTING.md) para ver cómo agregar nuevos tweaks seguros y reversibles para Windows o Linux y abrir un Pull Request.

## Licencia

Distribuido bajo la licencia [MIT](LICENSE).
