package com.mkfz.optimizer.core

import com.mkfz.optimizer.model.CommandOutput
import com.mkfz.optimizer.model.ExecutionResult
import com.mkfz.optimizer.model.PrivilegeTier
import com.mkfz.optimizer.model.ProfilePreset
import com.mkfz.optimizer.model.RiskLevel
import com.mkfz.optimizer.model.TweakCategory
import com.mkfz.optimizer.model.TweakItem
import com.mkfz.optimizer.model.TweakStatus

data class SettingPair(
    val namespace: String, // global, system, secure
    val key: String,
    val targetValue: String,
    val defaultValue: String? // null -> delete on revert
)

class TweakEngine(
    private val runner: CommandRunner,
    private val backupStore: BackupStore,
    private val sdkInt: Int
) {
    private val fastAnimSpecs = listOf(
        SettingPair("global", "window_animation_scale", "0.5", "1.0"),
        SettingPair("global", "transition_animation_scale", "0.5", "1.0"),
        SettingPair("global", "animator_duration_scale", "0.5", "1.0")
    )

    private val zeroAnimSpecs = listOf(
        SettingPair("global", "window_animation_scale", "0", "1.0"),
        SettingPair("global", "transition_animation_scale", "0", "1.0"),
        SettingPair("global", "animator_duration_scale", "0", "1.0")
    )

    private val appFreezerSpecs = listOf(
        SettingPair("global", "cached_apps_freezer", "enabled", "default")
    )

    private val dnsCloudflareSpecs = listOf(
        SettingPair("global", "private_dns_mode", "hostname", "opportunistic"),
        SettingPair("global", "private_dns_specifier", "one.one.one.one", null)
    )

    private val dnsAdGuardSpecs = listOf(
        SettingPair("global", "private_dns_mode", "hostname", "opportunistic"),
        SettingPair("global", "private_dns_specifier", "dns.adguard-dns.com", null)
    )

    fun listProfiles(): List<ProfilePreset> = listOf(
        ProfilePreset(
            id = "android_gaming",
            name = "Gaming Pro (Sin Root)",
            description = "Animaciones a 0.5x, App Freezer nativo (Android 11+), Fixed Performance Mode, DNS Cloudflare (1.1.1.1) y limpieza global de caché.",
            badge = "Nivel 2 · Shizuku",
            requiredTier = PrivilegeTier.SHIZUKU,
            tweakIds = listOf(
                "and_fast_animations",
                "and_app_freezer",
                "and_fixed_perf_mode",
                "and_private_dns_cf",
                "and_trim_caches"
            )
        ),
        ProfilePreset(
            id = "android_smooth_battery",
            name = "Fluidez y Batería",
            description = "Reduce animaciones, activa App Freezer para congelar procesos en caché, DNS AdGuard (bloqueo de anuncios/rastreadores) y limpia cachés.",
            badge = "Seguro · Shizuku",
            requiredTier = PrivilegeTier.SHIZUKU,
            tweakIds = listOf(
                "and_fast_animations",
                "and_app_freezer",
                "and_private_dns_adguard",
                "and_trim_caches"
            )
        ),
        ProfilePreset(
            id = "android_root_boost",
            name = "Kernel & RAM Boost (Root)",
            description = "Optimiza vm.swappiness/vfs_cache_pressure, ejecuta purga de caché RAM estilo RAMMap (drop_caches) y mantenimiento fstrim en almacenamiento UFS.",
            badge = "Nivel 3 · Root",
            requiredTier = PrivilegeTier.ROOT,
            tweakIds = listOf(
                "and_root_swappiness",
                "and_root_drop_caches",
                "and_root_fstrim"
            )
        )
    )

    suspend fun listTweaks(activeTier: PrivilegeTier): List<TweakItem> {
        val hasShizuku = activeTier.level >= PrivilegeTier.SHIZUKU.level
        val hasRoot = activeTier.level >= PrivilegeTier.ROOT.level

        return listOf(
            TweakItem(
                id = "and_fast_animations",
                name = "Animaciones Rápidas (0.5x)",
                description = "Duplica la velocidad de transiciones y ventanas del sistema para una respuesta más ágil sin perder fluidez visual.",
                category = TweakCategory.PERFORMANCE,
                risk = RiskLevel.SAFE,
                requiredTier = PrivilegeTier.SHIZUKU,
                status = if (!hasShizuku) TweakStatus.LOCKED_SHIZUKU else checkSettings(fastAnimSpecs),
                details = fastAnimSpecs.map { "settings put ${it.namespace} ${it.key} ${it.targetValue}" },
                hasBackup = backupStore.hasBackup("and_fast_animations")
            ),
            TweakItem(
                id = "and_zero_animations",
                name = "Desactivar Animaciones por Completo (0x)",
                description = "Elimina animaciones de ventanas y transiciones. Ideal en teléfonos de gama baja/media para máxima inmediatez.",
                category = TweakCategory.PERFORMANCE,
                risk = RiskLevel.SAFE,
                requiredTier = PrivilegeTier.SHIZUKU,
                status = if (!hasShizuku) TweakStatus.LOCKED_SHIZUKU else checkSettings(zeroAnimSpecs),
                details = zeroAnimSpecs.map { "settings put ${it.namespace} ${it.key} ${it.targetValue}" },
                hasBackup = backupStore.hasBackup("and_zero_animations")
            ),
            TweakItem(
                id = "and_fixed_perf_mode",
                name = "Fixed Performance Mode (Gaming)",
                description = "Activa el modo de rendimiento fijo de Android 11+ para estabilizar relojes de CPU/GPU y reducir caídas de FPS en partidas.",
                category = TweakCategory.GAMING,
                risk = RiskLevel.MODERATE,
                requiredTier = PrivilegeTier.SHIZUKU,
                minSdk = 30,
                status = when {
                    sdkInt < 30 -> TweakStatus.UNSUPPORTED
                    !hasShizuku -> TweakStatus.LOCKED_SHIZUKU
                    backupStore.hasBackup("and_fixed_perf_mode") -> TweakStatus.APPLIED
                    else -> TweakStatus.NOT_APPLIED
                },
                details = listOf("cmd power set-fixed-performance-mode-enabled true"),
                hasBackup = backupStore.hasBackup("and_fixed_perf_mode")
            ),
            TweakItem(
                id = "and_app_freezer",
                name = "Congelador Nativo de Apps en Caché (App Freezer)",
                description = "Congela procesos en segundo plano en caché (Android 11+) evitando que consuman CPU y batería mientras juegas.",
                category = TweakCategory.BATTERY,
                risk = RiskLevel.SAFE,
                requiredTier = PrivilegeTier.SHIZUKU,
                minSdk = 30,
                status = when {
                    sdkInt < 30 -> TweakStatus.UNSUPPORTED
                    !hasShizuku -> TweakStatus.LOCKED_SHIZUKU
                    else -> checkSettings(appFreezerSpecs)
                },
                details = listOf("settings put global cached_apps_freezer enabled"),
                hasBackup = backupStore.hasBackup("and_app_freezer")
            ),
            TweakItem(
                id = "and_peak_refresh",
                name = "Forzar Tasa Máxima de Refresco (90/120 Hz)",
                description = "Solicita al sistema mantener la tasa máxima de refresco (peak_refresh_rate) reduciendo caídas bruscas a 60 Hz en menús.",
                category = TweakCategory.GAMING,
                risk = RiskLevel.MODERATE,
                requiredTier = PrivilegeTier.SHIZUKU,
                status = when {
                    !hasShizuku -> TweakStatus.LOCKED_SHIZUKU
                    backupStore.hasBackup("and_peak_refresh") -> TweakStatus.APPLIED
                    else -> TweakStatus.NOT_APPLIED
                },
                details = listOf(
                    "settings put system peak_refresh_rate 120.0",
                    "settings put system min_refresh_rate 90.0 (adaptado según pantalla)"
                ),
                hasBackup = backupStore.hasBackup("and_peak_refresh")
            ),
            TweakItem(
                id = "and_trim_caches",
                name = "Limpieza Global Oficial de Cachés",
                description = "Invoca el gestor de paquetes de Android (`pm trim-caches`) para liberar cachés temporales de todas las apps sin borrar tus datos ni sesiones.",
                category = TweakCategory.CLEANING,
                risk = RiskLevel.SAFE,
                requiredTier = PrivilegeTier.SHIZUKU,
                status = if (!hasShizuku) TweakStatus.LOCKED_SHIZUKU else TweakStatus.NOT_APPLIED,
                details = listOf("pm trim-caches 999999999999"),
                hasBackup = false
            ),
            TweakItem(
                id = "and_private_dns_cf",
                name = "DNS Privado Rápido — Cloudflare (1.1.1.1)",
                description = "Configura DNS sobre TLS (DoT) con Cloudflare para menor latencia de resolución y mayor privacidad sin VPN.",
                category = TweakCategory.NETWORK,
                risk = RiskLevel.SAFE,
                requiredTier = PrivilegeTier.SHIZUKU,
                minSdk = 28,
                status = when {
                    sdkInt < 28 -> TweakStatus.UNSUPPORTED
                    !hasShizuku -> TweakStatus.LOCKED_SHIZUKU
                    else -> checkSettings(dnsCloudflareSpecs)
                },
                details = listOf(
                    "settings put global private_dns_mode hostname",
                    "settings put global private_dns_specifier one.one.one.one"
                ),
                hasBackup = backupStore.hasBackup("and_private_dns_cf")
            ),
            TweakItem(
                id = "and_private_dns_adguard",
                name = "DNS Privado Anti-Anuncios — AdGuard DNS",
                description = "Bloquea anuncios y rastreadores a nivel de red en apps y navegador usando DNS Privado oficial (sin app en 2.º plano).",
                category = TweakCategory.NETWORK,
                risk = RiskLevel.SAFE,
                requiredTier = PrivilegeTier.SHIZUKU,
                minSdk = 28,
                status = when {
                    sdkInt < 28 -> TweakStatus.UNSUPPORTED
                    !hasShizuku -> TweakStatus.LOCKED_SHIZUKU
                    else -> checkSettings(dnsAdGuardSpecs)
                },
                details = listOf(
                    "settings put global private_dns_mode hostname",
                    "settings put global private_dns_specifier dns.adguard-dns.com"
                ),
                hasBackup = backupStore.hasBackup("and_private_dns_adguard")
            ),
            TweakItem(
                id = "and_root_drop_caches",
                name = "Purgar Cachés RAM (Estilo RAMMap · Root)",
                description = "Ejecuta sync + drop_caches=3 + compact_memory=1 en el kernel Linux de Android para liberar memoria en caché y reducir fragmentación.",
                category = TweakCategory.KERNEL,
                risk = RiskLevel.MODERATE,
                requiredTier = PrivilegeTier.ROOT,
                status = if (!hasRoot) TweakStatus.LOCKED_ROOT else TweakStatus.NOT_APPLIED,
                details = listOf(
                    "sync",
                    "echo 3 > /proc/sys/vm/drop_caches",
                    "echo 1 > /proc/sys/vm/compact_memory"
                ),
                hasBackup = false
            ),
            TweakItem(
                id = "and_root_swappiness",
                name = "Ajustar VM Swappiness y Caché Kernel (Root)",
                description = "Reduce el intercambio excesivo a ZRAM (vm.swappiness=20, vfs_cache_pressure=60) para mantener apps y juegos en RAM física.",
                category = TweakCategory.KERNEL,
                risk = RiskLevel.ADVANCED,
                requiredTier = PrivilegeTier.ROOT,
                status = if (!hasRoot) TweakStatus.LOCKED_ROOT else checkRootSysctl("vm.swappiness", "20"),
                details = listOf(
                    "sysctl -w vm.swappiness=20",
                    "sysctl -w vm.vfs_cache_pressure=60"
                ),
                hasBackup = backupStore.hasBackup("and_root_swappiness")
            ),
            TweakItem(
                id = "and_root_fstrim",
                name = "Mantenimiento Almacenamiento UFS / eMMC (fstrim)",
                description = "Ejecuta `sm fstrim` para recuperar velocidad de escritura en memorias flash llenas o con uso intenso.",
                category = TweakCategory.KERNEL,
                risk = RiskLevel.SAFE,
                requiredTier = PrivilegeTier.ROOT,
                status = if (!hasRoot) TweakStatus.LOCKED_ROOT else TweakStatus.NOT_APPLIED,
                details = listOf("sm fstrim"),
                hasBackup = false
            )
        )
    }

    private suspend fun checkSettings(specs: List<SettingPair>): TweakStatus {
        var matched = 0
        for (s in specs) {
            val out = runner.execShell("settings get ${s.namespace} ${s.key}")
            if (out.isSuccess && normalizeSettingVal(out.output) == normalizeSettingVal(s.targetValue)) {
                matched++
            }
        }
        return when (matched) {
            specs.size -> TweakStatus.APPLIED
            0 -> TweakStatus.NOT_APPLIED
            else -> TweakStatus.PARTIAL
        }
    }

    private fun normalizeSettingVal(raw: String): String {
        val t = raw.trim()
        return if (t == "0.0") "0" else t
    }

    private suspend fun checkRootSysctl(key: String, expected: String): TweakStatus {
        val procPath = "/proc/sys/${key.replace('.', '/')}"
        val out = runner.execRoot("cat $procPath")
        return if (out.isSuccess && out.output.trim() == expected) {
            TweakStatus.APPLIED
        } else {
            TweakStatus.NOT_APPLIED
        }
    }

    suspend fun applyTweak(tweakId: String, dryRun: Boolean, refreshHz: Int = 120): ExecutionResult {
        return when (tweakId) {
            "and_fast_animations" -> applySettings(tweakId, "Animaciones Rápidas (0.5x)", fastAnimSpecs, dryRun)
            "and_zero_animations" -> applySettings(tweakId, "Animaciones Desactivadas (0x)", zeroAnimSpecs, dryRun)
            "and_app_freezer" -> applySettings(tweakId, "App Freezer Nativo", appFreezerSpecs, dryRun)
            "and_private_dns_cf" -> applySettings(tweakId, "DNS Privado Cloudflare", dnsCloudflareSpecs, dryRun)
            "and_private_dns_adguard" -> applySettings(tweakId, "DNS Privado AdGuard", dnsAdGuardSpecs, dryRun)
            "and_fixed_perf_mode" -> runSimpleShell(
                tweakId = tweakId,
                name = "Fixed Performance Mode",
                command = "cmd power set-fixed-performance-mode-enabled true",
                recordBackup = true,
                dryRun = dryRun
            )
            "and_peak_refresh" -> {
                val targetHz = refreshHz.coerceAtLeast(60)
                val specs = listOf(
                    SettingPair("system", "peak_refresh_rate", "$targetHz.0", "60.0"),
                    SettingPair("system", "min_refresh_rate", "$targetHz.0", "60.0")
                )
                applySettings(tweakId, "Tasa Máxima de Refresco (${targetHz}Hz)", specs, dryRun)
            }
            "and_trim_caches" -> runSimpleShell(
                tweakId = tweakId,
                name = "Limpieza Global de Caché",
                command = "pm trim-caches 999999999999",
                recordBackup = false,
                dryRun = dryRun
            )
            "and_root_drop_caches" -> runRootCommand(
                tweakId = tweakId,
                name = "Purgar Cachés RAM (RAMMap)",
                command = "sync && echo 3 > /proc/sys/vm/drop_caches && (echo 1 > /proc/sys/vm/compact_memory 2>/dev/null || true)",
                dryRun = dryRun
            )
            "and_root_swappiness" -> applyRootSwappiness(dryRun)
            "and_root_fstrim" -> runRootCommand(
                tweakId = tweakId,
                name = "Mantenimiento fstrim",
                command = "sm fstrim",
                dryRun = dryRun
            )
            else -> ExecutionResult(tweakId, "apply", false, dryRun, "Tweak desconocido: $tweakId", emptyList())
        }
    }

    suspend fun revertTweak(tweakId: String, dryRun: Boolean): ExecutionResult {
        return when (tweakId) {
            "and_fast_animations" -> revertSettings(tweakId, "Animaciones Rápidas (0.5x)", fastAnimSpecs, dryRun)
            "and_zero_animations" -> revertSettings(tweakId, "Animaciones Desactivadas (0x)", zeroAnimSpecs, dryRun)
            "and_app_freezer" -> revertSettings(tweakId, "App Freezer Nativo", appFreezerSpecs, dryRun)
            "and_private_dns_cf" -> revertSettings(tweakId, "DNS Privado Cloudflare", dnsCloudflareSpecs, dryRun)
            "and_private_dns_adguard" -> revertSettings(tweakId, "DNS Privado AdGuard", dnsAdGuardSpecs, dryRun)
            "and_fixed_perf_mode" -> {
                val cmd = "cmd power set-fixed-performance-mode-enabled false"
                if (dryRun) {
                    return ExecutionResult(tweakId, "revert", true, true, "[SIMULACIÓN] $cmd", listOf("[DRY-RUN] $cmd"))
                }
                val out = runner.execShell(cmd)
                if (out.isSuccess) backupStore.removeForTweak(tweakId)
                ExecutionResult(
                    tweakId,
                    "revert",
                    out.isSuccess,
                    false,
                    if (out.isSuccess) "Fixed Performance Mode desactivado." else "Error: ${out.output}",
                    listOf(cmd, out.output).filter { it.isNotBlank() }
                )
            }
            "and_peak_refresh" -> {
                val specs = listOf(
                    SettingPair("system", "peak_refresh_rate", "120.0", null),
                    SettingPair("system", "min_refresh_rate", "120.0", null)
                )
                revertSettings(tweakId, "Tasa Máxima de Refresco", specs, dryRun)
            }
            "and_root_swappiness" -> revertRootSwappiness(dryRun)
            else -> {
                // Support reverting dynamic app debloat / background backups by ID prefix
                when {
                    tweakId.startsWith("debloat:") -> enablePackage(tweakId.removePrefix("debloat:"), dryRun)
                    tweakId.startsWith("bg:") -> setAppBackgroundRestricted(tweakId.removePrefix("bg:"), false, dryRun)
                    else -> ExecutionResult(tweakId, "revert", false, dryRun, "Esta acción no requiere reversión.", emptyList())
                }
            }
        }
    }

    // ---- PER-GAME & PER-APP OPTIMIZATIONS (SHIZUKU / ROOT) ----

    suspend fun optimizeGamePackage(packageName: String, dryRun: Boolean): ExecutionResult {
        if (!SafetyGuard.isSafePackageName(packageName)) {
            return ExecutionResult("game:$packageName", "apply", false, dryRun, "Paquete bloqueado por SafetyGuard.", emptyList())
        }
        val cmds = buildList {
            if (sdkInt >= 31) add("cmd game mode performance $packageName")
            add("cmd package compile -m speed-profile -f $packageName")
        }
        if (dryRun) {
            return ExecutionResult(
                "game:$packageName",
                "apply",
                true,
                true,
                "[SIMULACIÓN] Se optimizaría $packageName (Game Mode + Compilación ART).",
                cmds.map { "[DRY-RUN] $it" }
            )
        }
        val logs = mutableListOf<String>()
        var anyOk = false
        for (c in cmds) {
            val res = runner.execShell(c)
            logs.add("$c -> ${if (res.isSuccess) "OK" else "ERR"} ${res.output}".trim())
            if (res.isSuccess) anyOk = true
        }
        return ExecutionResult(
            "game:$packageName",
            "apply",
            anyOk,
            false,
            if (anyOk) "Juego $packageName compilado y priorizado correctamente." else "Requiere Shizuku autorizado.",
            logs
        )
    }

    suspend fun setAppBackgroundRestricted(
        packageName: String,
        restrict: Boolean,
        dryRun: Boolean
    ): ExecutionResult {
        if (!SafetyGuard.isSafePackageName(packageName)) {
            return ExecutionResult("bg:$packageName", "apply", false, dryRun, "Paquete protegido por SafetyGuard.", emptyList())
        }
        val cmds = if (restrict) {
            listOf(
                "cmd appops set $packageName RUN_ANY_IN_BACKGROUND ignore",
                "am set-standby-bucket $packageName restricted"
            )
        } else {
            listOf(
                "cmd appops set $packageName RUN_ANY_IN_BACKGROUND allow",
                "am set-standby-bucket $packageName active"
            )
        }
        val action = if (restrict) "apply" else "revert"
        if (dryRun) {
            return ExecutionResult(
                "bg:$packageName",
                action,
                true,
                true,
                "[SIMULACIÓN] ${if (restrict) "Restringiría" else "Restauraría"} 2.º plano de $packageName.",
                cmds.map { "[DRY-RUN] $it" }
            )
        }
        if (restrict) {
            backupStore.recordIfAbsent("bg:$packageName", "2.º plano: $packageName", mapOf("mode" to "allow"))
        }
        val logs = mutableListOf<String>()
        var ok = true
        for (c in cmds) {
            val r = runner.execShell(c)
            logs.add("$c -> ${if (r.isSuccess) "OK" else r.output}")
            if (!r.isSuccess) ok = false
        }
        if (!restrict && ok) backupStore.removeForTweak("bg:$packageName")
        return ExecutionResult(
            "bg:$packageName",
            action,
            ok,
            false,
            if (ok) {
                if (restrict) "2.º plano restringido para $packageName." else "2.º plano restaurado para $packageName."
            } else {
                "Error aplicando restricción (requiere Shizuku)."
            },
            logs
        )
    }

    suspend fun disablePackage(packageName: String, dryRun: Boolean): ExecutionResult {
        if (!SafetyGuard.isSafePackageName(packageName)) {
            return ExecutionResult("debloat:$packageName", "apply", false, dryRun, "Paquete crítico protegido por SafetyGuard.", emptyList())
        }
        val cmd = "pm disable-user --user 0 $packageName"
        if (dryRun) {
            return ExecutionResult("debloat:$packageName", "apply", true, true, "[SIMULACIÓN] $cmd", listOf("[DRY-RUN] $cmd"))
        }
        backupStore.recordIfAbsent("debloat:$packageName", "Congelar app: $packageName", mapOf("state" to "enabled"))
        val res = runner.execShell(cmd)
        return ExecutionResult(
            "debloat:$packageName",
            "apply",
            res.isSuccess,
            false,
            if (res.isSuccess) "$packageName congelada (100% reversible en Backups)." else "Error: ${res.output}",
            listOf(cmd, res.output).filter { it.isNotBlank() }
        )
    }

    suspend fun enablePackage(packageName: String, dryRun: Boolean): ExecutionResult {
        val cmd = "pm enable $packageName"
        if (dryRun) {
            return ExecutionResult("debloat:$packageName", "revert", true, true, "[SIMULACIÓN] $cmd", listOf("[DRY-RUN] $cmd"))
        }
        val res = runner.execShell(cmd)
        if (res.isSuccess) backupStore.removeForTweak("debloat:$packageName")
        return ExecutionResult(
            "debloat:$packageName",
            "revert",
            res.isSuccess,
            false,
            if (res.isSuccess) "$packageName reactivada correctamente." else "Error: ${res.output}",
            listOf(cmd, res.output).filter { it.isNotBlank() }
        )
    }

    // ---- INTERNAL HELPERS ----

    private suspend fun applySettings(
        tweakId: String,
        tweakName: String,
        specs: List<SettingPair>,
        dryRun: Boolean
    ): ExecutionResult {
        val logs = mutableListOf<String>()
        if (dryRun) {
            specs.forEach { logs.add("[DRY-RUN] settings put ${it.namespace} ${it.key} ${it.targetValue}") }
            return ExecutionResult(tweakId, "apply", true, true, "[SIMULACIÓN] Se aplicarían ${specs.size} ajustes.", logs)
        }

        val prev = mutableMapOf<String, String>()
        for (s in specs) {
            val read = runner.execShell("settings get ${s.namespace} ${s.key}")
            prev["${s.namespace}:${s.key}"] = if (read.isSuccess) read.output.trim() else "null"
        }
        if (backupStore.recordIfAbsent(tweakId, tweakName, prev)) {
            logs.add("Backup original guardado en backups.json.")
        }

        var errors = 0
        for (s in specs) {
            val cmd = "settings put ${s.namespace} ${s.key} ${s.targetValue}"
            val out = runner.execShell(cmd)
            if (out.isSuccess) {
                logs.add("OK $cmd")
            } else {
                errors++
                logs.add("ERROR $cmd -> ${out.output}")
            }
        }
        return ExecutionResult(
            tweakId = tweakId,
            action = "apply",
            success = errors == 0,
            dryRun = false,
            message = if (errors == 0) "$tweakName aplicado correctamente." else "Error aplicando $tweakName (verifica permisos Shizuku).",
            logs = logs
        )
    }

    private suspend fun revertSettings(
        tweakId: String,
        tweakName: String,
        specs: List<SettingPair>,
        dryRun: Boolean
    ): ExecutionResult {
        val logs = mutableListOf<String>()
        val backup = backupStore.getForTweak(tweakId)

        if (dryRun) {
            specs.forEach { s ->
                val saved = backup?.previousValues?.get("${s.namespace}:${s.key}")
                val restoreVal = resolveRestoreValue(saved, s)
                if (restoreVal == null) {
                    logs.add("[DRY-RUN] settings delete ${s.namespace} ${s.key}")
                } else {
                    logs.add("[DRY-RUN] settings put ${s.namespace} ${s.key} $restoreVal")
                }
            }
            return ExecutionResult(tweakId, "revert", true, true, "[SIMULACIÓN] Se revertiría $tweakName.", logs)
        }

        var errors = 0
        for (s in specs) {
            val saved = backup?.previousValues?.get("${s.namespace}:${s.key}")
            val restoreVal = resolveRestoreValue(saved, s)
            val cmd = if (restoreVal == null) {
                "settings delete ${s.namespace} ${s.key}"
            } else {
                "settings put ${s.namespace} ${s.key} $restoreVal"
            }
            val out = runner.execShell(cmd)
            if (out.isSuccess) logs.add("RESTAURADO $cmd")
            else {
                errors++
                logs.add("ERROR $cmd -> ${out.output}")
            }
        }
        if (errors == 0) backupStore.removeForTweak(tweakId)
        return ExecutionResult(
            tweakId = tweakId,
            action = "revert",
            success = errors == 0,
            dryRun = false,
            message = if (errors == 0) "$tweakName revertido." else "Error revirtiendo $tweakName.",
            logs = logs
        )
    }

    private fun resolveRestoreValue(saved: String?, spec: SettingPair): String? {
        if (saved != null && saved.isNotBlank() && saved != "null" &&
            normalizeSettingVal(saved) != normalizeSettingVal(spec.targetValue)
        ) {
            return saved
        }
        return spec.defaultValue
    }

    private suspend fun runSimpleShell(
        tweakId: String,
        name: String,
        command: String,
        recordBackup: Boolean,
        dryRun: Boolean
    ): ExecutionResult {
        if (dryRun) {
            return ExecutionResult(tweakId, "apply", true, true, "[SIMULACIÓN] $command", listOf("[DRY-RUN] $command"))
        }
        if (recordBackup) {
            backupStore.recordIfAbsent(tweakId, name, mapOf("enabled" to "false"))
        }
        val out: CommandOutput = runner.execShell(command)
        return ExecutionResult(
            tweakId = tweakId,
            action = "apply",
            success = out.isSuccess,
            dryRun = false,
            message = if (out.isSuccess) "$name ejecutado correctamente." else "Error: ${out.output}",
            logs = listOf(command, out.output).filter { it.isNotBlank() }
        )
    }

    private suspend fun runRootCommand(
        tweakId: String,
        name: String,
        command: String,
        dryRun: Boolean
    ): ExecutionResult {
        if (dryRun) {
            return ExecutionResult(tweakId, "apply", true, true, "[SIMULACIÓN] su -c \"$command\"", listOf("[DRY-RUN] $command"))
        }
        val out = runner.execRoot(command)
        return ExecutionResult(
            tweakId = tweakId,
            action = "apply",
            success = out.isSuccess,
            dryRun = false,
            message = if (out.isSuccess) "$name completado." else "Requiere Root (su): ${out.output}",
            logs = listOf(command, out.output).filter { it.isNotBlank() }
        )
    }

    private suspend fun applyRootSwappiness(dryRun: Boolean): ExecutionResult {
        val cmds = listOf("sysctl -w vm.swappiness=20", "sysctl -w vm.vfs_cache_pressure=60")
        if (dryRun) {
            return ExecutionResult("and_root_swappiness", "apply", true, true, "[SIMULACIÓN] Ajustaría VM swappiness.", cmds.map { "[DRY-RUN] $it" })
        }
        val prevSwap = runner.execRoot("cat /proc/sys/vm/swappiness").output.trim().ifBlank { "60" }
        val prevPress = runner.execRoot("cat /proc/sys/vm/vfs_cache_pressure").output.trim().ifBlank { "100" }
        backupStore.recordIfAbsent(
            "and_root_swappiness",
            "VM Swappiness (Root)",
            mapOf("vm.swappiness" to prevSwap, "vm.vfs_cache_pressure" to prevPress)
        )
        val out = runner.execRoot("echo 20 > /proc/sys/vm/swappiness && echo 60 > /proc/sys/vm/vfs_cache_pressure")
        return ExecutionResult(
            "and_root_swappiness",
            "apply",
            out.isSuccess,
            false,
            if (out.isSuccess) "VM Swappiness optimizado (20 / 60)." else "Error Root: ${out.output}",
            listOf("vm.swappiness=20, vm.vfs_cache_pressure=60", out.output).filter { it.isNotBlank() }
        )
    }

    private suspend fun revertRootSwappiness(dryRun: Boolean): ExecutionResult {
        val backup = backupStore.getForTweak("and_root_swappiness")
        val origSwap = backup?.previousValues?.get("vm.swappiness") ?: "60"
        val origPress = backup?.previousValues?.get("vm.vfs_cache_pressure") ?: "100"
        val cmd = "echo $origSwap > /proc/sys/vm/swappiness && echo $origPress > /proc/sys/vm/vfs_cache_pressure"
        if (dryRun) {
            return ExecutionResult("and_root_swappiness", "revert", true, true, "[SIMULACIÓN] Restauraría swappiness=$origSwap", listOf("[DRY-RUN] $cmd"))
        }
        val out = runner.execRoot(cmd)
        if (out.isSuccess) backupStore.removeForTweak("and_root_swappiness")
        return ExecutionResult(
            "and_root_swappiness",
            "revert",
            out.isSuccess,
            false,
            if (out.isSuccess) "VM Swappiness restaurado ($origSwap / $origPress)." else "Error Root: ${out.output}",
            listOf(cmd, out.output).filter { it.isNotBlank() }
        )
    }
}
