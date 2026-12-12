# Contribuir a MKFZ Optimizer

¡Gracias por tu interés en mejorar **MKFZ Optimizer**! Este proyecto busca ser un optimizador **transparente, seguro y 100% reversible** para **Windows y Linux**, escrito en **Rust + Tauri v2 + React/TypeScript**.

## Filosofía de optimizaciones (Reglas para PRs)

Antes de proponer un tweak, asegúrate de cumplir estos principios:

1. **Nada de placebo ni cambios destructivos**: cada optimización debe tener un efecto técnico verificable. No se aceptan tweaks que corrompan archivos del sistema (como renombrar DLLs de `System32`), borren `Prefetch` por defecto o bajen la prioridad de `svchost.exe`.
2. **100% reversible con backup**: todo tweak debe implementar:
   - Detección de estado real en vivo (`Applied` / `NotApplied` / `Partial` / `Unsupported`).
   - Guardado del estado previo con `record_backup_if_absent(...)` antes de aplicar.
   - Reversión fiel al estado original (o valor por defecto del SO si no había backup).
3. **Soporte obligatorio de Modo Simulación (`dry_run`)**: cuando `dry_run == true`, nunca debe modificarse el registro, `sysctl`, servicios ni archivos; solo devolver los logs exactos de lo que se haría.
4. **Nivel de riesgo honesto**: clasifica el cambio en `RiskLevel::Safe`, `RiskLevel::Moderate` o `RiskLevel::Advanced`.

## Estructura del proyecto

```text
mkfz-optimizer/
├── src/                      # Frontend React + TypeScript + Vite
│   ├── App.tsx               # Panel, Optimizaciones, Limpieza, Backups y Consola
│   ├── api.ts                # Invocaciones IPC a Tauri
│   ├── types.ts              # Tipos compartidos con Rust
│   └── styles.css            # Estilos tema oscuro
├── src-tauri/src/            # Motor nativo en Rust
│   ├── lib.rs                # Comandos Tauri registrados
│   ├── models.rs             # Structs y enums serializados
│   ├── system_info.rs        # Telemetría CPU/RAM/Disco/SO (sysinfo)
│   ├── backup.rs             # Persistencia de respaldos JSON y snapshots
│   ├── cleaner.rs            # Escáner y limpiador multiplataforma
│   ├── elevation.rs          # Detección y elevación UAC / pkexec
│   └── tweaks/
│       ├── mod.rs            # Perfiles y dispatcher multiplataforma
│       ├── windows.rs        # Tweaks nativos Windows (winreg / powercfg / sc)
│       └── linux.rs          # Tweaks nativos Linux (sysctl / systemctl / cpufreq)
└── .github/workflows/        # CI (Windows + Linux) y Release automático
```

## Cómo agregar una nueva optimización

### En Windows (`src-tauri/src/tweaks/windows.rs`)
1. Si es un ajuste de Registro, define una constante `const SPEC_MI_TWEAK: &[RegSpec]`.
2. Registra su metadata en `list_tweaks()`.
3. Añade el `match` en `apply_tweak()` y `revert_tweak()` usando `apply_reg_specs` / `revert_reg_specs`.

### En Linux (`src-tauri/src/tweaks/linux.rs`)
1. Si es un parámetro de kernel, define una constante `const SYSCTL_MI_TWEAK: &[(&str, &str)]`.
2. Registra su metadata en `list_tweaks()`.
3. Añade el `match` en `apply_tweak()` y `revert_tweak()` usando `apply_sysctl_group` / `revert_sysctl_group` (escribe un archivo aislado en `/etc/sysctl.d/99-mkfz-*.conf`).

## Desarrollo local

```bash
npm install
npm run tauri dev
```

Verifica antes de abrir tu Pull Request:

```bash
npm run build
cargo check --manifest-path src-tauri/Cargo.toml
```
