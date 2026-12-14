package com.mkfz.optimizer.core

import android.content.ComponentName
import android.content.Context
import android.content.ServiceConnection
import android.content.pm.PackageManager
import android.os.Build
import android.os.IBinder
import android.provider.Settings
import com.mkfz.optimizer.IShellService
import com.mkfz.optimizer.model.CommandOutput
import com.mkfz.optimizer.model.PrivilegeTier
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeoutOrNull
import rikka.shizuku.Shizuku
import java.io.BufferedReader
import java.io.InputStreamReader

interface CommandRunner {
    suspend fun execShell(command: String): CommandOutput
    suspend fun execRoot(command: String): CommandOutput
}

data class PrivilegeState(
    val activeTier: PrivilegeTier = PrivilegeTier.BASIC,
    val shizukuInstalled: Boolean = false,
    val shizukuRunning: Boolean = false,
    val shizukuPermissionGranted: Boolean = false,
    val rootAvailable: Boolean = false,
    val devOptionsEnabled: Boolean = false,
    val wirelessAdbEnabled: Boolean = false
)

class PrivilegeManager(private val context: Context) : CommandRunner {

    companion object {
        const val SHIZUKU_PACKAGE = "moe.shizuku.privileged.api"
        const val SHIZUKU_REQUEST_CODE = 1001
    }

    @Volatile
    private var shellService: IShellService? = null

    @Volatile
    private var pendingConnection: CompletableDeferred<IShellService?>? = null

    private val userServiceArgs by lazy {
        Shizuku.UserServiceArgs(ComponentName(context.packageName, ShellUserService::class.java.name))
            .daemon(false)
            .processNameSuffix("mkfz_shell")
            .debuggable(false)
            .version(1)
    }

    private val connection = object : ServiceConnection {
        override fun onServiceConnected(name: ComponentName?, service: IBinder?) {
            val bound = if (service != null && service.pingBinder()) {
                IShellService.Stub.asInterface(service)
            } else null
            shellService = bound
            pendingConnection?.complete(bound)
            pendingConnection = null
        }

        override fun onServiceDisconnected(name: ComponentName?) {
            shellService = null
        }
    }

    suspend fun detectState(): PrivilegeState = withContext(Dispatchers.IO) {
        val shizukuInstalled = runCatching {
            context.packageManager.getPackageInfo(SHIZUKU_PACKAGE, 0)
            true
        }.getOrDefault(false)

        val shizukuRunning = runCatching { Shizuku.pingBinder() }.getOrDefault(false)
        val shizukuGranted = if (shizukuRunning) {
            runCatching {
                !Shizuku.isPreV11() && Shizuku.checkSelfPermission() == PackageManager.PERMISSION_GRANTED
            }.getOrDefault(false)
        } else {
            false
        }

        val rootAvailable = checkRootFast()

        val devEnabled = runCatching {
            Settings.Global.getInt(context.contentResolver, Settings.Global.DEVELOPMENT_SETTINGS_ENABLED, 0) == 1
        }.getOrDefault(false)

        val wifiAdb = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            runCatching {
                Settings.Global.getInt(context.contentResolver, "adb_wifi_enabled", 0) == 1
            }.getOrDefault(false)
        } else {
            false
        }

        val activeTier = when {
            rootAvailable -> PrivilegeTier.ROOT
            shizukuRunning && shizukuGranted -> PrivilegeTier.SHIZUKU
            else -> PrivilegeTier.BASIC
        }

        PrivilegeState(
            activeTier = activeTier,
            shizukuInstalled = shizukuInstalled,
            shizukuRunning = shizukuRunning,
            shizukuPermissionGranted = shizukuGranted,
            rootAvailable = rootAvailable,
            devOptionsEnabled = devEnabled,
            wirelessAdbEnabled = wifiAdb
        )
    }

    fun requestShizukuPermission(): Boolean {
        return runCatching {
            if (Shizuku.pingBinder() && Shizuku.checkSelfPermission() != PackageManager.PERMISSION_GRANTED) {
                Shizuku.requestPermission(SHIZUKU_REQUEST_CODE)
                true
            } else {
                false
            }
        }.getOrDefault(false)
    }

    private fun checkRootFast(): Boolean {
        return try {
            val proc = ProcessBuilder("su", "-c", "id").redirectErrorStream(true).start()
            val out = BufferedReader(InputStreamReader(proc.inputStream)).use { it.readText() }
            val code = proc.waitFor()
            code == 0 && out.contains("uid=0")
        } catch (_: Exception) {
            false
        }
    }

    private suspend fun ensureShizukuService(): IShellService? {
        val existing = shellService
        if (existing != null && existing.asBinder().pingBinder()) return existing
        if (!runCatching { Shizuku.pingBinder() }.getOrDefault(false)) return null
        if (runCatching { Shizuku.checkSelfPermission() }.getOrDefault(-1) != PackageManager.PERMISSION_GRANTED) {
            return null
        }

        val deferred = CompletableDeferred<IShellService?>()
        pendingConnection = deferred
        withContext(Dispatchers.Main) {
            runCatching { Shizuku.bindUserService(userServiceArgs, connection) }
                .onFailure { deferred.complete(null) }
        }
        return withTimeoutOrNull(4000L) { deferred.await() }
    }

    override suspend fun execShell(command: String): CommandOutput = withContext(Dispatchers.IO) {
        // Prefer Root if available (can run everything shell can + more)
        if (checkRootFast()) {
            return@withContext execRoot(command)
        }
        val svc = ensureShizukuService()
            ?: return@withContext CommandOutput(
                exitCode = 126,
                output = "Shizuku no está conectado o autorizado. Activa Depuración inalámbrica e inicia Shizuku."
            )
        return@withContext try {
            val raw = svc.exec(command)
            parseEncodedOutput(raw)
        } catch (e: Exception) {
            shellService = null
            CommandOutput(1, "Error comunicando con Shizuku: ${e.message}")
        }
    }

    override suspend fun execRoot(command: String): CommandOutput = withContext(Dispatchers.IO) {
        try {
            val proc = ProcessBuilder("su", "-c", command).redirectErrorStream(true).start()
            val out = BufferedReader(InputStreamReader(proc.inputStream)).use { it.readText().trim() }
            val code = proc.waitFor()
            CommandOutput(code, out)
        } catch (e: Exception) {
            CommandOutput(126, "Root (su) no disponible: ${e.message}")
        }
    }

    private fun parseEncodedOutput(raw: String): CommandOutput {
        val firstNl = raw.indexOf('\n')
        return if (raw.startsWith("EXIT:") && firstNl > 5) {
            val code = raw.substring(5, firstNl).trim().toIntOrNull() ?: 1
            val body = raw.substring(firstNl + 1).trim()
            CommandOutput(code, body)
        } else {
            CommandOutput(0, raw.trim())
        }
    }

    fun cleanup() {
        runCatching { Shizuku.unbindUserService(userServiceArgs, connection, true) }
        shellService = null
    }
}
