package com.mkfz.optimizer.model

enum class ThemeMode(val label: String) {
    OLED("Negro OLED"),
    LIGHT("Claro tenue")
}

enum class PrivilegeTier(val level: Int, val label: String) {
    BASIC(1, "Nivel 1 · Básico"),
    SHIZUKU(2, "Nivel 2 · Shizuku (ADB)"),
    ROOT(3, "Nivel 3 · Root")
}

enum class TweakCategory(val label: String) {
    GAMING("Gaming"),
    PERFORMANCE("Rendimiento"),
    BATTERY("Batería / 2.º Plano"),
    NETWORK("Red y DNS"),
    CLEANING("Limpieza"),
    KERNEL("RAM y Kernel")
}

enum class RiskLevel(val label: String) {
    SAFE("Seguro"),
    MODERATE("Moderado"),
    ADVANCED("Avanzado")
}

enum class TweakStatus(val label: String) {
    APPLIED("Aplicado"),
    NOT_APPLIED("No aplicado"),
    PARTIAL("Parcial"),
    LOCKED_SHIZUKU("Requiere Shizuku"),
    LOCKED_ROOT("Requiere Root"),
    UNSUPPORTED("No compatible")
}

data class RamSnapshot(
    val totalBytes: Long = 0L,
    val activeUsedBytes: Long = 0L,
    val cachedBytes: Long = 0L,
    val freeBytes: Long = 0L,
    val availableBytes: Long = 0L
) {
    val usagePercent: Float
        get() = if (totalBytes > 0L) (activeUsedBytes.toFloat() / totalBytes.toFloat()) * 100f else 0f
}

data class DeviceOverview(
    val brand: String = "",
    val model: String = "",
    val androidVersion: String = "",
    val sdkInt: Int = 0,
    val socName: String = "",
    val ram: RamSnapshot = RamSnapshot(),
    val storageTotalBytes: Long = 0L,
    val storageUsedBytes: Long = 0L,
    val batteryPercent: Int = 0,
    val batteryTempC: Float = 0f,
    val isCharging: Boolean = false,
    val refreshRateHz: Int = 60,
    val activeTier: PrivilegeTier = PrivilegeTier.BASIC,
    val shizukuInstalled: Boolean = false,
    val shizukuRunning: Boolean = false,
    val shizukuPermissionGranted: Boolean = false,
    val rootAvailable: Boolean = false,
    val devOptionsEnabled: Boolean = false,
    val wirelessAdbEnabled: Boolean = false
)

data class TweakItem(
    val id: String,
    val name: String,
    val description: String,
    val category: TweakCategory,
    val risk: RiskLevel,
    val requiredTier: PrivilegeTier,
    val minSdk: Int = 26,
    val status: TweakStatus,
    val details: List<String>,
    val hasBackup: Boolean = false
)

data class ExecutionResult(
    val tweakId: String,
    val action: String,
    val success: Boolean,
    val dryRun: Boolean,
    val message: String,
    val logs: List<String>
)

data class BackupRecord(
    val id: String,
    val tweakId: String,
    val tweakName: String,
    val timestampIso: String,
    val previousValues: Map<String, String>
)

data class InstalledAppInfo(
    val packageName: String,
    val label: String,
    val isGame: Boolean,
    val isBloatCandidate: Boolean,
    val isSystemApp: Boolean,
    val isEnabled: Boolean
)

data class ProfilePreset(
    val id: String,
    val name: String,
    val description: String,
    val badge: String,
    val requiredTier: PrivilegeTier,
    val tweakIds: List<String>
)

data class ConsoleEntry(
    val id: String,
    val time: String,
    val level: String, // info, success, warn, error, dry
    val title: String,
    val lines: List<String>
)

data class CommandOutput(
    val exitCode: Int,
    val output: String
) {
    val isSuccess: Boolean get() = exitCode == 0
}
