package com.mkfz.optimizer.core

/**
 * Prevents MKFZ Optimizer from ever disabling or restricting critical Android system components.
 */
object SafetyGuard {

    private val protectedExactPackages = setOf(
        "android",
        "com.android.systemui",
        "com.android.settings",
        "com.android.phone",
        "com.android.providers.settings",
        "com.android.providers.telephony",
        "com.android.providers.media",
        "com.android.providers.media.module",
        "com.android.permissioncontroller",
        "com.google.android.permissioncontroller",
        "com.android.packageinstaller",
        "com.google.android.packageinstaller",
        "com.android.shell",
        "com.android.bluetooth",
        "com.android.nfc",
        "com.android.inputmethod.latin",
        "com.google.android.inputmethod.latin",
        "com.google.android.gms",
        "com.google.android.gsf",
        "com.android.vending",
        "com.mkfz.optimizer",
        "moe.shizuku.privileged.api",
        "com.topjohnwu.magisk",
        "me.weishu.kernelsu"
    )

    private val protectedPrefixes = listOf(
        "com.android.internal.",
        "com.android.networkstack",
        "com.android.wifi",
        "com.android.server."
    )

    // Curated list of common non-critical OEM/carrier bloatware packages that are safe to disable per user
    val knownBloatPackages = setOf(
        "com.facebook.katana",
        "com.facebook.system",
        "com.facebook.appmanager",
        "com.facebook.services",
        "com.miui.analytics",
        "com.miui.msa.global",
        "com.miui.daemon",
        "com.xiaomi.joyose",
        "com.xiaomi.mipicks",
        "com.samsung.android.bixby.agent",
        "com.samsung.android.app.spage",
        "com.samsung.android.game.gos",
        "com.heytap.market",
        "com.aura.oobe.samsung",
        "com.ironsource.appcloud.oobe"
    )

    val knownGamePackageHints = listOf(
        "com.mojang.minecraft",
        "net.kdt.pojavlaunch",
        "com.activision.callofduty",
        "com.dts.freefire",
        "com.tencent.ig",
        "com.pubg.",
        "com.miHoYo.",
        "com.HoYoverse.",
        "com.roblox.client",
        "com.supercell.",
        "com.riotgames.",
        "com.mobile.legends",
        "com.epicgames.",
        "org.ppsspp.",
        "xyz.aethersx2."
    )

    fun isProtectedPackage(packageName: String): Boolean {
        val pkg = packageName.trim()
        if (pkg.isEmpty()) return true
        if (pkg in protectedExactPackages) return true
        return protectedPrefixes.any { pkg.startsWith(it) }
    }

    fun isSafePackageName(packageName: String): Boolean {
        return Regex("^[a-zA-Z0-9._-]+$").matches(packageName) && !isProtectedPackage(packageName)
    }

    fun isKnownBloat(packageName: String): Boolean = packageName in knownBloatPackages

    fun matchesGameHint(packageName: String): Boolean =
        knownGamePackageHints.any { packageName.startsWith(it, ignoreCase = true) }
}
