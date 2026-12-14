# MKFZ Optimizer

Optimizador **multiplataforma (Windows, Linux y Android)** en un solo repositorio, enfocado en **Gaming**, **Streaming**, **Rendimiento**, **RAM** y **Privacidad**, con **Modo Simulación (Dry-Run)**, **reversión automática en JSON** y temas **Negro OLED** + **Claro Tenue**.

---

## Estructura del Monorepo

- **Escritorio (Windows y Linux)** — `src/` + `src-tauri/` (**Rust + Tauri v2 + React/TypeScript**)
- **Android** — `android/` (**Kotlin + Jetpack Compose + Material 3 + Shizuku ADB / Root**)

---

## Características principales

### Windows & Linux (Desktop — Rust + Tauri v2)
- **Temas Negro OLED (`#000000`) y Claro Tenue (`#F2F4F7`)** intercambiables desde la barra superior.
- **Perfil `Streaming + Gaming (TikTok LIVE / OBS)` + detección automática de Laptop**: evita thermal throttling en portátiles, apaga HAGS para evitar lag de codificación GPU/NVENC en GPUs de 4–6 GB, mantiene `SystemResponsiveness = 10` y elimina choques de prioridad en `javaw.exe`/`obs64.exe`.
- **Limpiador de RAM nativo (estilo RAMMap + Auto-Purge ISLC)**: usa `NtSetSystemInformation` en `ntdll.dll` (Windows) y `/proc/sys/vm/drop_caches` (Linux) sin dependencias externas.
- **100% Reversible**: backups automáticos en `backups.json` + Punto de Restauración (Windows) / Snapshot `sysctl` (Linux).

### Android (`android/` — Kotlin + Jetpack Compose)
- **Temas Negro OLED (`#000000`) y Claro Tenue (`#F2F4F7`)**.
- **Arquitectura por 3 Niveles de Permisos**:
  - **Nivel 1 (Básico / Sin Root)**: monitor en vivo de RAM (`/proc/meminfo`), almacenamiento, batería, temperatura (°C), Hz de pantalla, auditoría de juegos/bloatware y asistente paso a paso de **Depuración Inalámbrica (ADB Wi-Fi)**.
  - **Nivel 2 (Shizuku / ADB Inalámbrica — Sin Root)**: animaciones `0.5x`/`0x`, **Compilación ART `speed-profile` + Game Mode API** por juego, Fixed Performance Mode, App Freezer nativo (Android 11+), DNS Privado (Cloudflare / AdGuard), control de 2.º plano (`AppOps`), debloat reversible con `SafetyGuard` y limpieza global oficial (`pm trim-caches`).
  - **Nivel 3 (Root opcional)**: purga de RAM estilo RAMMap (`drop_caches=3` + `compact_memory`), `vm.swappiness` y `sm fstrim`.

---

## Descarga

Descarga los instaladores compilados automáticamente en **[Releases](https://github.com/MaickFeliz/MkFz-Optimizer/releases)**:
- **Windows**: `.exe` (NSIS) / `.msi`
- **Linux**: `.AppImage` / `.deb`
- **Android**: `.apk`

---

## Compilar desde el código fuente

### Desktop (Windows / Linux)
```bash
npm install
npm run tauri dev      # Desarrollo
npm run tauri build    # Producción
```

### Android
Requiere **JDK 21** y **Android SDK 35**:
```bash
cd android
./gradlew testDebugUnitTest
./gradlew assembleRelease
```

---

## Contribuir y Licencia

Lee [CONTRIBUTING.md](CONTRIBUTING.md) para ver la filosofía y cómo enviar Pull Requests. Distribuido bajo licencia [MIT](LICENSE).
