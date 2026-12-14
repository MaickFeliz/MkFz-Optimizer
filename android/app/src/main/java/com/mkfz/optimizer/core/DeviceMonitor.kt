package com.mkfz.optimizer.core

import android.app.ActivityManager
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.ApplicationInfo
import android.content.pm.PackageManager
import android.hardware.display.DisplayManager
import android.os.BatteryManager
import android.os.Build
import android.os.Environment
import android.os.StatFs
import android.view.Display
import com.mkfz.optimizer.model.DeviceOverview
import com.mkfz.optimizer.model.InstalledAppInfo
import com.mkfz.optimizer.model.RamSnapshot
import java.io.File
import kotlin.math.roundToInt

object DeviceMonitor {

    /**
     * Pure JVM parser for Linux/Android /proc/meminfo — directly unit-testable.
     */
    fun parseProcMemInfo(content: String): RamSnapshot {
        val map = mutableMapOf<String, Long>()
        content.lineSequence().forEach { line ->
            val idx = line.indexOf(':')
            if (idx > 0) {
                val key = line.substring(0, idx).trim()
                val num = line.substring(idx + 1).trim().split(Regex("\\s+")).firstOrNull()?.toLongOrNull()
                if (num != null) {
                    map[key] = num * 1024L
                }
            }
        }
        val total = map["MemTotal"] ?: 0L
        val free = map["MemFree"] ?: 0L
        val avail = map["MemAvailable"] ?: free
        val buffers = map["Buffers"] ?: 0L
        val cached = map["Cached"] ?: 0L
        val sreclaim = map["SReclaimable"] ?: 0L
        val cachedTotal = (buffers + cached + sreclaim).coerceAtMost(total)
        val activeUsed = (total - avail).coerceAtLeast(0L)
        return RamSnapshot(
            totalBytes = total,
            activeUsedBytes = activeUsed,
            cachedBytes = cachedTotal,
            freeBytes = free,
            availableBytes = avail
        )
    }

    fun readRamSnapshot(context: Context): RamSnapshot {
        val procFile = File("/proc/meminfo")
        if (procFile.exists() && procFile.canRead()) {
            val parsed = runCatching { parseProcMemInfo(procFile.readText()) }.getOrNull()
            if (parsed != null && parsed.totalBytes > 0L) return parsed
        }
        val am = context.getSystemService(Context.ACTIVITY_SERVICE) as ActivityManager
        val mi = ActivityManager.MemoryInfo()
        am.getMemoryInfo(mi)
        val used = (mi.totalMem - mi.availMem).coerceAtLeast(0L)
        return RamSnapshot(
            totalBytes = mi.totalMem,
            activeUsedBytes = used,
            cachedBytes = 0L,
            freeBytes = mi.availMem,
            availableBytes = mi.availMem
        )
    }

    fun getDeviceOverview(context: Context, privilegeState: PrivilegeState): DeviceOverview {
        val ram = readRamSnapshot(context)

        val stat = StatFs(Environment.getDataDirectory().path)
        val storageTotal = stat.totalBytes
        val storageUsed = (stat.totalBytes - stat.availableBytes).coerceAtLeast(0L)

        val batteryIntent = context.registerReceiver(null, IntentFilter(Intent.ACTION_BATTERY_CHANGED))
        val level = batteryIntent?.getIntExtra(BatteryManager.EXTRA_LEVEL, -1) ?: 0
        val scale = batteryIntent?.getIntExtra(BatteryManager.EXTRA_SCALE, 100) ?: 100
        val batteryPct = if (scale > 0 && level >= 0) ((level * 100f) / scale).roundToInt() else 0
        val tempTenths = batteryIntent?.getIntExtra(BatteryManager.EXTRA_TEMPERATURE, 0) ?: 0
        val tempC = tempTenths / 10f
        val status = batteryIntent?.getIntExtra(BatteryManager.EXTRA_STATUS, -1) ?: -1
        val charging = status == BatteryManager.BATTERY_STATUS_CHARGING || status == BatteryManager.BATTERY_STATUS_FULL

        val dm = context.getSystemService(Context.DISPLAY_SERVICE) as DisplayManager
        val hz = dm.getDisplay(Display.DEFAULT_DISPLAY)?.refreshRate?.roundToInt() ?: 60

        val soc = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S && Build.SOC_MODEL.isNotBlank()) {
            Build.SOC_MODEL
        } else {
            Build.HARDWARE
        }

        return DeviceOverview(
            brand = Build.MANUFACTURER.replaceFirstChar { it.uppercase() },
            model = Build.MODEL,
            androidVersion = Build.VERSION.RELEASE,
            sdkInt = Build.VERSION.SDK_INT,
            socName = soc,
            ram = ram,
            storageTotalBytes = storageTotal,
            storageUsedBytes = storageUsed,
            batteryPercent = batteryPct,
            batteryTempC = tempC,
            isCharging = charging,
            refreshRateHz = hz,
            activeTier = privilegeState.activeTier,
            shizukuInstalled = privilegeState.shizukuInstalled,
            shizukuRunning = privilegeState.shizukuRunning,
            shizukuPermissionGranted = privilegeState.shizukuPermissionGranted,
            rootAvailable = privilegeState.rootAvailable,
            devOptionsEnabled = privilegeState.devOptionsEnabled,
            wirelessAdbEnabled = privilegeState.wirelessAdbEnabled
        )
    }

    fun scanInstalledApps(context: Context): List<InstalledAppInfo> {
        val pm = context.packageManager
        val packages = runCatching {
            pm.getInstalledApplications(PackageManager.GET_META_DATA)
        }.getOrDefault(emptyList())

        return packages
            .filterNot { SafetyGuard.isProtectedPackage(it.packageName) }
            .map { app ->
                val isSystem = (app.flags and ApplicationInfo.FLAG_SYSTEM) != 0
                val isGame = (app.category == ApplicationInfo.CATEGORY_GAME) ||
                    SafetyGuard.matchesGameHint(app.packageName)
                val isBloat = SafetyGuard.isKnownBloat(app.packageName)
                val label = runCatching { pm.getApplicationLabel(app).toString() }
                    .getOrDefault(app.packageName)
                InstalledAppInfo(
                    packageName = app.packageName,
                    label = label,
                    isGame = isGame,
                    isBloatCandidate = isBloat,
                    isSystemApp = isSystem,
                    isEnabled = app.enabled
                )
            }
            .filter { !it.isSystemApp || it.isGame || it.isBloatCandidate }
            .sortedWith(
                compareByDescending<InstalledAppInfo> { it.isGame }
                    .thenByDescending { it.isBloatCandidate }
                    .thenBy { it.label.lowercase() }
            )
    }
}
