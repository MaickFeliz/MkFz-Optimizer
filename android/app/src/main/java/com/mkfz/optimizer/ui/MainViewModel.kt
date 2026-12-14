package com.mkfz.optimizer.ui

import android.app.Application
import android.content.Context
import android.os.Build
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.mkfz.optimizer.core.BackupStore
import com.mkfz.optimizer.core.DeviceMonitor
import com.mkfz.optimizer.core.PrivilegeManager
import com.mkfz.optimizer.core.TweakEngine
import com.mkfz.optimizer.model.BackupRecord
import com.mkfz.optimizer.model.ConsoleEntry
import com.mkfz.optimizer.model.DeviceOverview
import com.mkfz.optimizer.model.InstalledAppInfo
import com.mkfz.optimizer.model.ProfilePreset
import com.mkfz.optimizer.model.ThemeMode
import com.mkfz.optimizer.model.TweakItem
import com.mkfz.optimizer.model.TweakStatus
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.io.File
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

class MainViewModel(application: Application) : AndroidViewModel(application) {

    private val appContext: Context = application.applicationContext
    private val prefs = appContext.getSharedPreferences("mkfz_prefs", Context.MODE_PRIVATE)
    val privilegeManager = PrivilegeManager(appContext)
    val backupStore = BackupStore(File(appContext.filesDir, "backups.json"))
    private val engine = TweakEngine(privilegeManager, backupStore, Build.VERSION.SDK_INT)

    var themeMode by mutableStateOf(loadSavedTheme())
        private set
    var dryRun by mutableStateOf(false)
        private set
    var busy by mutableStateOf(false)
        private set
    var overview by mutableStateOf(DeviceOverview())
        private set
    var tweaks by mutableStateOf<List<TweakItem>>(emptyList())
        private set
    var profiles by mutableStateOf<List<ProfilePreset>>(engine.listProfiles())
        private set
    var apps by mutableStateOf<List<InstalledAppInfo>>(emptyList())
        private set
    var backups by mutableStateOf<List<BackupRecord>>(emptyList())
        private set
    var logs by mutableStateOf<List<ConsoleEntry>>(emptyList())
        private set
    var toastMessage by mutableStateOf<String?>(null)
        private set

    init {
        refreshAll()
    }

    private fun loadSavedTheme(): ThemeMode {
        val saved = prefs.getString("theme_mode", ThemeMode.OLED.name)
        return runCatching { ThemeMode.valueOf(saved ?: ThemeMode.OLED.name) }
            .getOrDefault(ThemeMode.OLED)
    }

    fun toggleTheme() {
        val next = if (themeMode == ThemeMode.OLED) ThemeMode.LIGHT else ThemeMode.OLED
        themeMode = next
        prefs.edit().putString("theme_mode", next.name).apply()
    }

    fun toggleDryRun() {
        dryRun = !dryRun
        showToast(if (dryRun) "Modo Simulación (Dry-Run) activado." else "Modo Simulación desactivado.")
    }

    fun clearToast() {
        toastMessage = null
    }

    fun clearLogs() {
        logs = emptyList()
    }

    fun showToast(msg: String) {
        toastMessage = msg
    }

    private fun pushLog(level: String, title: String, lines: List<String>) {
        val time = SimpleDateFormat("HH:mm:ss", Locale.getDefault()).format(Date())
        val entry = ConsoleEntry(
            id = "${System.currentTimeMillis()}-${logs.size}",
            time = time,
            level = level,
            title = title,
            lines = lines.filter { it.isNotBlank() }
        )
        logs = listOf(entry) + logs.take(150)
    }

    fun refreshAll() {
        viewModelScope.launch {
            busy = true
            try {
                val priv = privilegeManager.detectState()
                val dev = withContext(Dispatchers.IO) { DeviceMonitor.getDeviceOverview(appContext, priv) }
                val tw = withContext(Dispatchers.IO) { engine.listTweaks(priv.activeTier) }
                val bks = withContext(Dispatchers.IO) { backupStore.loadAll() }
                val installed = withContext(Dispatchers.IO) { DeviceMonitor.scanInstalledApps(appContext) }
                overview = dev
                tweaks = tw
                backups = bks
                apps = installed
            } catch (e: Exception) {
                pushLog("error", "Error leyendo estado del equipo", listOf(e.message ?: "Error"))
            } finally {
                busy = false
            }
        }
    }

    fun requestShizukuPermission() {
        val sent = privilegeManager.requestShizukuPermission()
        if (sent) {
            pushLog("info", "Permiso Shizuku", listOf("Solicitud enviada al servicio Shizuku."))
        } else {
            showToast("Inicia primero el servicio Shizuku usando Depuración inalámbrica.")
        }
    }

    fun toggleTweak(item: TweakItem) {
        viewModelScope.launch {
            busy = true
            try {
                val shouldRevert = item.status == TweakStatus.APPLIED
                val res = withContext(Dispatchers.IO) {
                    if (shouldRevert) {
                        engine.revertTweak(item.id, dryRun)
                    } else {
                        engine.applyTweak(item.id, dryRun, overview.refreshRateHz)
                    }
                }
                pushLog(
                    level = when {
                        res.dryRun -> "dry"
                        res.success -> "success"
                        else -> "error"
                    },
                    title = "${if (shouldRevert) "Revertir" else "Aplicar"}: ${item.name}",
                    lines = listOf(res.message) + res.logs
                )
                showToast(res.message)
                refreshAll()
            } finally {
                busy = false
            }
        }
    }

    fun applyProfile(profile: ProfilePreset) {
        viewModelScope.launch {
            busy = true
            try {
                val lines = mutableListOf<String>()
                var okCount = 0
                for (id in profile.tweakIds) {
                    val res = withContext(Dispatchers.IO) {
                        engine.applyTweak(id, dryRun, overview.refreshRateHz)
                    }
                    if (res.success) okCount++
                    lines.add("${if (res.success) "✔" else "✖"} [$id] ${res.message}")
                    lines.addAll(res.logs.map { "  $it" })
                }
                pushLog(
                    level = when {
                        dryRun -> "dry"
                        okCount == profile.tweakIds.size -> "success"
                        else -> "warn"
                    },
                    title = "Perfil ${profile.name} ($okCount/${profile.tweakIds.size})",
                    lines = lines
                )
                showToast(
                    if (dryRun) "Simulación completada. Revisa Logs."
                    else "${profile.name}: $okCount/${profile.tweakIds.size} aplicados."
                )
                refreshAll()
            } finally {
                busy = false
            }
        }
    }

    fun runSingleById(tweakId: String, title: String) {
        viewModelScope.launch {
            busy = true
            try {
                val res = withContext(Dispatchers.IO) {
                    engine.applyTweak(tweakId, dryRun, overview.refreshRateHz)
                }
                pushLog(
                    level = if (res.dryRun) "dry" else if (res.success) "success" else "error",
                    title = title,
                    lines = listOf(res.message) + res.logs
                )
                showToast(res.message)
                refreshAll()
            } finally {
                busy = false
            }
        }
    }

    fun optimizeGame(app: InstalledAppInfo) {
        viewModelScope.launch {
            busy = true
            try {
                val res = withContext(Dispatchers.IO) {
                    engine.optimizeGamePackage(app.packageName, dryRun)
                }
                pushLog(
                    level = if (res.dryRun) "dry" else if (res.success) "success" else "error",
                    title = "Optimizar Juego: ${app.label}",
                    lines = listOf(res.message) + res.logs
                )
                showToast(res.message)
            } finally {
                busy = false
            }
        }
    }

    fun toggleBackgroundRestrict(app: InstalledAppInfo, restrict: Boolean) {
        viewModelScope.launch {
            busy = true
            try {
                val res = withContext(Dispatchers.IO) {
                    engine.setAppBackgroundRestricted(app.packageName, restrict, dryRun)
                }
                pushLog(
                    level = if (res.dryRun) "dry" else if (res.success) "success" else "error",
                    title = "${if (restrict) "Restringir" else "Restaurar"} 2.º plano: ${app.label}",
                    lines = listOf(res.message) + res.logs
                )
                showToast(res.message)
                refreshAll()
            } finally {
                busy = false
            }
        }
    }

    fun toggleDisablePackage(app: InstalledAppInfo) {
        viewModelScope.launch {
            busy = true
            try {
                val res = withContext(Dispatchers.IO) {
                    if (app.isEnabled) engine.disablePackage(app.packageName, dryRun)
                    else engine.enablePackage(app.packageName, dryRun)
                }
                pushLog(
                    level = if (res.dryRun) "dry" else if (res.success) "success" else "error",
                    title = "${if (app.isEnabled) "Congelar" else "Reactivar"}: ${app.label}",
                    lines = listOf(res.message) + res.logs
                )
                showToast(res.message)
                refreshAll()
            } finally {
                busy = false
            }
        }
    }

    fun revertBackup(record: BackupRecord) {
        viewModelScope.launch {
            busy = true
            try {
                val res = withContext(Dispatchers.IO) { engine.revertTweak(record.tweakId, dryRun) }
                pushLog(
                    level = if (res.dryRun) "dry" else if (res.success) "success" else "error",
                    title = "Restaurar: ${record.tweakName}",
                    lines = listOf(res.message) + res.logs
                )
                showToast(res.message)
                refreshAll()
            } finally {
                busy = false
            }
        }
    }

    fun revertAllBackups() {
        viewModelScope.launch {
            busy = true
            try {
                val current = backupStore.loadAll()
                if (current.isEmpty()) {
                    showToast("No hay backups pendientes de restaurar.")
                    return@launch
                }
                var ok = 0
                val lines = mutableListOf<String>()
                for (b in current) {
                    val res = withContext(Dispatchers.IO) { engine.revertTweak(b.tweakId, dryRun) }
                    if (res.success) ok++
                    lines.add("${if (res.success) "✔" else "✖"} [${b.tweakName}] ${res.message}")
                }
                pushLog(
                    level = if (dryRun) "dry" else if (ok == current.size) "success" else "warn",
                    title = "Restaurar Todo ($ok/${current.size})",
                    lines = lines
                )
                showToast("Restaurados $ok/${current.size} ajustes.")
                refreshAll()
            } finally {
                busy = false
            }
        }
    }

    override fun onCleared() {
        privilegeManager.cleanup()
        super.onCleared()
    }
}
