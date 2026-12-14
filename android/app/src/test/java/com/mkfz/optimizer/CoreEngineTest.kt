package com.mkfz.optimizer

import com.mkfz.optimizer.core.BackupStore
import com.mkfz.optimizer.core.CommandRunner
import com.mkfz.optimizer.core.DeviceMonitor
import com.mkfz.optimizer.core.SafetyGuard
import com.mkfz.optimizer.core.TweakEngine
import com.mkfz.optimizer.model.CommandOutput
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class CoreEngineTest {

    @get:Rule
    val tempFolder = TemporaryFolder()

    private class FakeRunner : CommandRunner {
        val shellLog = mutableListOf<String>()
        val rootLog = mutableListOf<String>()
        val settings = mutableMapOf(
            "global window_animation_scale" to "1.0",
            "global transition_animation_scale" to "1.0",
            "global animator_duration_scale" to "1.0"
        )

        override suspend fun execShell(command: String): CommandOutput {
            shellLog.add(command)
            if (command.startsWith("settings get ")) {
                val key = command.removePrefix("settings get ").trim()
                return CommandOutput(0, settings[key] ?: "null")
            }
            if (command.startsWith("settings put ")) {
                val parts = command.removePrefix("settings put ").trim().split(" ")
                if (parts.size >= 3) {
                    settings["${parts[0]} ${parts[1]}"] = parts[2]
                }
                return CommandOutput(0, "")
            }
            return CommandOutput(0, "OK")
        }

        override suspend fun execRoot(command: String): CommandOutput {
            rootLog.add(command)
            return CommandOutput(0, "60")
        }
    }

    @Test
    fun safetyGuardBlocksCriticalSystemPackages() {
        assertTrue(SafetyGuard.isProtectedPackage("android"))
        assertTrue(SafetyGuard.isProtectedPackage("com.android.systemui"))
        assertTrue(SafetyGuard.isProtectedPackage("com.mkfz.optimizer"))
        assertTrue(SafetyGuard.isProtectedPackage("moe.shizuku.privileged.api"))
        assertFalse(SafetyGuard.isSafePackageName("com.android.settings"))
        assertFalse(SafetyGuard.isSafePackageName("bad; rm -rf /"))
        assertTrue(SafetyGuard.isSafePackageName("com.mojang.minecraftpe"))
        assertTrue(SafetyGuard.isKnownBloat("com.facebook.services"))
    }

    @Test
    fun backupStorePreservesOriginalBaseline() {
        val store = BackupStore(tempFolder.newFile("backups.json"))
        val createdFirst = store.recordIfAbsent("and_fast_animations", "Animaciones", mapOf("scale" to "1.0"))
        val createdSecond = store.recordIfAbsent("and_fast_animations", "Animaciones", mapOf("scale" to "0.5"))

        assertTrue(createdFirst)
        assertFalse(createdSecond)
        assertEquals("1.0", store.getForTweak("and_fast_animations")?.previousValues?.get("scale"))

        store.removeForTweak("and_fast_animations")
        assertFalse(store.hasBackup("and_fast_animations"))
    }

    @Test
    fun parseProcMemInfoCalculatesActiveCachedAndFree() {
        val sample = """
            MemTotal:        8000000 kB
            MemFree:         1000000 kB
            MemAvailable:    3500000 kB
            Buffers:          200000 kB
            Cached:          2000000 kB
            SReclaimable:     300000 kB
        """.trimIndent()

        val snap = DeviceMonitor.parseProcMemInfo(sample)
        assertEquals(8000000L * 1024L, snap.totalBytes)
        assertEquals(4500000L * 1024L, snap.activeUsedBytes)
        assertEquals(2500000L * 1024L, snap.cachedBytes)
        assertEquals(1000000L * 1024L, snap.freeBytes)
    }

    @Test
    fun dryRunExecutesZeroMutatingCommandsAndApplyRevertRestoresOriginals() = runBlocking {
        val runner = FakeRunner()
        val store = BackupStore(tempFolder.newFile("tweak_backups.json"))
        val engine = TweakEngine(runner, store, sdkInt = 35)

        // Dry-run must NOT touch settings or invoke runner
        val dryRes = engine.applyTweak("and_fast_animations", dryRun = true)
        assertTrue(dryRes.success)
        assertTrue(dryRes.dryRun)
        assertTrue(runner.shellLog.isEmpty())
        assertFalse(store.hasBackup("and_fast_animations"))

        // Apply writes 0.5 and saves 1.0 in backup
        val applyRes = engine.applyTweak("and_fast_animations", dryRun = false)
        assertTrue(applyRes.success)
        assertEquals("0.5", runner.settings["global window_animation_scale"])
        assertTrue(store.hasBackup("and_fast_animations"))

        // Revert restores exact original 1.0 and removes backup
        val revertRes = engine.revertTweak("and_fast_animations", dryRun = false)
        assertTrue(revertRes.success)
        assertEquals("1.0", runner.settings["global window_animation_scale"])
        assertFalse(store.hasBackup("and_fast_animations"))
    }
}
