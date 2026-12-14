package com.mkfz.optimizer.ui

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.Settings
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.AutoAwesome
import androidx.compose.material.icons.rounded.BatteryChargingFull
import androidx.compose.material.icons.rounded.Bolt
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.CleaningServices
import androidx.compose.material.icons.rounded.ContentCopy
import androidx.compose.material.icons.rounded.DarkMode
import androidx.compose.material.icons.rounded.Dashboard
import androidx.compose.material.icons.rounded.ExpandLess
import androidx.compose.material.icons.rounded.ExpandMore
import androidx.compose.material.icons.rounded.History
import androidx.compose.material.icons.rounded.LightMode
import androidx.compose.material.icons.rounded.Lock
import androidx.compose.material.icons.rounded.Memory
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material.icons.rounded.Restore
import androidx.compose.material.icons.rounded.Shield
import androidx.compose.material.icons.rounded.SportsEsports
import androidx.compose.material.icons.rounded.Storage
import androidx.compose.material.icons.rounded.Terminal
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.material.icons.rounded.Wifi
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FilterChipDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.NavigationBarItemDefaults
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.mkfz.optimizer.core.PrivilegeManager
import com.mkfz.optimizer.model.DeviceOverview
import com.mkfz.optimizer.model.InstalledAppInfo
import com.mkfz.optimizer.model.PrivilegeTier
import com.mkfz.optimizer.model.RiskLevel
import com.mkfz.optimizer.model.ThemeMode
import com.mkfz.optimizer.model.TweakItem
import com.mkfz.optimizer.model.TweakStatus
import com.mkfz.optimizer.ui.theme.LocalMkfzPalette
import com.mkfz.optimizer.ui.theme.MkfzPalette

private fun formatBytes(bytes: Long): String {
    if (bytes <= 0L) return "0 B"
    val units = arrayOf("B", "KB", "MB", "GB")
    var v = bytes.toDouble()
    var i = 0
    while (v >= 1024.0 && i < units.lastIndex) {
        v /= 1024.0
        i++
    }
    return if (i >= 2) String.format("%.2f %s", v, units[i]) else String.format("%.0f %s", v, units[i])
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun MainScreen(vm: MainViewModel) {
    val p = LocalMkfzPalette.current
    val context = LocalContext.current
    val snackbarHostState = remember { SnackbarHostState() }

    var selectedTab by remember { mutableIntStateOf(0) }
    var showTierSheet by remember { mutableStateOf(false) }

    LaunchedEffect(vm.toastMessage) {
        val msg = vm.toastMessage
        if (msg != null) {
            snackbarHostState.showSnackbar(msg)
            vm.clearToast()
        }
    }

    Scaffold(
        containerColor = p.rootBg,
        snackbarHost = { SnackbarHost(snackbarHostState) },
        topBar = {
            TopAppBar(
                colors = TopAppBarDefaults.topAppBarColors(
                    containerColor = p.rootBg,
                    titleContentColor = p.textPrimary
                ),
                title = {
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        Box(
                            modifier = Modifier
                                .size(30.dp)
                                .clip(RoundedCornerShape(8.dp))
                                .background(p.accent),
                            contentAlignment = Alignment.Center
                        ) {
                            Icon(Icons.Rounded.Bolt, contentDescription = null, tint = p.onAccent, modifier = Modifier.size(18.dp))
                        }
                        Column {
                            Text("MKFZ Optimizer", fontSize = 15.sp, fontWeight = FontWeight.ExtraBold)
                            Text(
                                text = "${vm.overview.activeTier.label} · v1.3",
                                fontSize = 11.sp,
                                color = if (vm.overview.activeTier == PrivilegeTier.BASIC) p.amber else p.accent
                            )
                        }
                    }
                },
                actions = {
                    IconButton(onClick = { vm.toggleDryRun() }) {
                        Icon(
                            Icons.Rounded.AutoAwesome,
                            contentDescription = "Simulación Dry-Run",
                            tint = if (vm.dryRun) p.cyan else p.textSecondary
                        )
                    }
                    IconButton(onClick = { vm.toggleTheme() }) {
                        Icon(
                            if (vm.themeMode == ThemeMode.OLED) Icons.Rounded.LightMode else Icons.Rounded.DarkMode,
                            contentDescription = "Cambiar tema OLED / Claro tenue",
                            tint = p.textPrimary
                        )
                    }
                    IconButton(onClick = { showTierSheet = true }) {
                        Icon(
                            Icons.Rounded.Wifi,
                            contentDescription = "ADB Inalámbrica / Shizuku",
                            tint = if (vm.overview.activeTier == PrivilegeTier.BASIC) p.amber else p.accent
                        )
                    }
                    IconButton(onClick = { vm.refreshAll() }, enabled = !vm.busy) {
                        Icon(Icons.Rounded.Refresh, contentDescription = "Actualizar", tint = p.textSecondary)
                    }
                }
            )
        },
        bottomBar = {
            NavigationBar(containerColor = p.surfaceCard, tonalElevation = 0.dp) {
                val items = listOf(
                    Triple("Panel", Icons.Rounded.Dashboard, 0),
                    Triple("Tweaks", Icons.Rounded.Tune, 1),
                    Triple("Juegos", Icons.Rounded.SportsEsports, 2),
                    Triple("RAM", Icons.Rounded.Memory, 3),
                    Triple("Logs", Icons.Rounded.Terminal, 4)
                )
                items.forEach { (label, icon, idx) ->
                    NavigationBarItem(
                        selected = selectedTab == idx,
                        onClick = { selectedTab = idx },
                        icon = { Icon(icon, contentDescription = label) },
                        label = { Text(label, fontSize = 11.sp) },
                        colors = NavigationBarItemDefaults.colors(
                            selectedIconColor = p.accent,
                            selectedTextColor = p.accent,
                            indicatorColor = p.accentDim,
                            unselectedIconColor = p.textSecondary,
                            unselectedTextColor = p.textSecondary
                        )
                    )
                }
            }
        }
    ) { innerPadding ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(innerPadding)
        ) {
            if (vm.dryRun) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .background(p.cyanDim)
                        .padding(horizontal = 14.dp, vertical = 7.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    Icon(Icons.Rounded.AutoAwesome, contentDescription = null, tint = p.cyan, modifier = Modifier.size(16.dp))
                    Text(
                        "Modo Simulación (Dry-Run) activo: no se modifica el sistema, solo registra comandos.",
                        fontSize = 12.sp,
                        color = p.cyan,
                        fontWeight = FontWeight.SemiBold
                    )
                }
            }

            when (selectedTab) {
                0 -> DashboardTab(vm, p, onOpenTierSheet = { showTierSheet = true })
                1 -> TweaksTab(vm, p, onOpenTierSheet = { showTierSheet = true })
                2 -> GamesAndAppsTab(vm, p, onOpenTierSheet = { showTierSheet = true })
                3 -> RamCleanerTab(vm, p, onOpenTierSheet = { showTierSheet = true })
                4 -> BackupsAndConsoleTab(vm, p)
            }
        }
    }

    if (showTierSheet) {
        ModalBottomSheet(
            onDismissRequest = { showTierSheet = false },
            containerColor = p.surfaceCard,
            contentColor = p.textPrimary
        ) {
            WirelessAdbAndTiersSheet(
                overview = vm.overview,
                p = p,
                context = context,
                onRequestShizuku = { vm.requestShizukuPermission() },
                onRefresh = { vm.refreshAll() },
                onToast = { vm.showToast(it) }
            )
        }
    }
}

@Composable
private fun DashboardTab(vm: MainViewModel, p: MkfzPalette, onOpenTierSheet: () -> Unit) {
    val dev = vm.overview
    val appliedCount = vm.tweaks.count { it.status == TweakStatus.APPLIED }

    LazyColumn(
        contentPadding = PaddingValues(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        // Privilege Tier Card (Always front & center for Android)
        item {
            Card(
                colors = CardDefaults.cardColors(containerColor = p.surfaceCard),
                border = BorderStroke(
                    1.dp,
                    if (dev.activeTier == PrivilegeTier.BASIC) p.amber.copy(alpha = 0.5f) else p.borderAccent
                ),
                shape = RoundedCornerShape(14.dp)
            ) {
                Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Row(
                        Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            Icon(
                                Icons.Rounded.Shield,
                                contentDescription = null,
                                tint = if (dev.activeTier == PrivilegeTier.BASIC) p.amber else p.accent
                            )
                            Text(dev.activeTier.label, fontWeight = FontWeight.Bold, fontSize = 15.sp, color = p.textPrimary)
                        }
                        PillBadge(
                            text = if (dev.activeTier == PrivilegeTier.BASIC) "Configurar ADB Wi-Fi" else "Listo",
                            bg = if (dev.activeTier == PrivilegeTier.BASIC) p.amberDim else p.accentDim,
                            fg = if (dev.activeTier == PrivilegeTier.BASIC) p.amber else p.accent
                        )
                    }
                    Text(
                        text = when (dev.activeTier) {
                            PrivilegeTier.BASIC -> "En Nivel 1 solo ves diagnóstico. Activa Depuración inalámbrica + Shizuku (sin Root) para desbloquear Gaming, Animaciones, Compilación ART, Debloat y Limpieza global."
                            PrivilegeTier.SHIZUKU -> "Shizuku conectado (sin Root). Todos los ajustes de Nivel 1 y Nivel 2 están desbloqueados y son 100% reversibles."
                            PrivilegeTier.ROOT -> "Acceso Root detectado. Todos los niveles (1, 2 y 3 Kernel/RAMMap) están desbloqueados."
                        },
                        fontSize = 12.5.sp,
                        color = p.textSecondary
                    )
                    OutlinedButton(
                        onClick = onOpenTierSheet,
                        border = BorderStroke(1.dp, p.borderAccent),
                        shape = RoundedCornerShape(10.dp)
                    ) {
                        Icon(Icons.Rounded.Wifi, contentDescription = null, tint = p.accent, modifier = Modifier.size(16.dp))
                        Spacer(Modifier.width(6.dp))
                        Text("Asistente ADB Inalámbrica / Shizuku / Niveles", color = p.accent, fontSize = 12.5.sp)
                    }
                }
            }
        }

        // Hardware Stats Grid (2x2)
        item {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                MetricTile(
                    modifier = Modifier.weight(1f),
                    title = "Memoria RAM",
                    value = "${dev.ram.usagePercent.toInt()}%",
                    sub = "${formatBytes(dev.ram.activeUsedBytes)} / ${formatBytes(dev.ram.totalBytes)}",
                    progress = (dev.ram.usagePercent / 100f).coerceIn(0f, 1f),
                    accent = p.accent,
                    p = p
                )
                val storagePct = if (dev.storageTotalBytes > 0) {
                    (dev.storageUsedBytes.toFloat() / dev.storageTotalBytes.toFloat()).coerceIn(0f, 1f)
                } else 0f
                MetricTile(
                    modifier = Modifier.weight(1f),
                    title = "Almacenamiento",
                    value = "${(storagePct * 100).toInt()}%",
                    sub = "${formatBytes(dev.storageUsedBytes)} / ${formatBytes(dev.storageTotalBytes)}",
                    progress = storagePct,
                    accent = p.cyan,
                    p = p
                )
            }
        }

        item {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                MetricTile(
                    modifier = Modifier.weight(1f),
                    title = "Batería / Temp",
                    value = "${dev.batteryPercent}% · ${String.format("%.1f", dev.batteryTempC)}°C",
                    sub = if (dev.isCharging) "Cargando · ${dev.refreshRateHz} Hz" else "En batería · ${dev.refreshRateHz} Hz",
                    progress = (dev.batteryPercent / 100f).coerceIn(0f, 1f),
                    accent = if (dev.batteryTempC >= 41f) p.danger else p.amber,
                    p = p
                )
                MetricTile(
                    modifier = Modifier.weight(1f),
                    title = "Optimizaciones",
                    value = "$appliedCount / ${vm.tweaks.size}",
                    sub = "${dev.brand} ${dev.model} · Android ${dev.androidVersion}",
                    progress = if (vm.tweaks.isNotEmpty()) appliedCount.toFloat() / vm.tweaks.size else 0f,
                    accent = p.accent,
                    p = p
                )
            }
        }

        item {
            Text(
                "Perfiles Rápidos (1 Toque)",
                fontSize = 15.sp,
                fontWeight = FontWeight.Bold,
                color = p.textPrimary,
                modifier = Modifier.padding(top = 4.dp)
            )
        }

        items(vm.profiles, key = { it.id }) { prof ->
            val unlocked = dev.activeTier.level >= prof.requiredTier.level
            Card(
                colors = CardDefaults.cardColors(containerColor = p.surfaceCard),
                border = BorderStroke(1.dp, p.borderSubtle),
                shape = RoundedCornerShape(14.dp)
            ) {
                Column(Modifier.padding(15.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Row(
                        Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text(prof.name, fontWeight = FontWeight.Bold, fontSize = 14.5.sp, color = p.textPrimary)
                        PillBadge(
                            text = prof.badge,
                            bg = if (prof.requiredTier == PrivilegeTier.ROOT) p.dangerDim else p.accentDim,
                            fg = if (prof.requiredTier == PrivilegeTier.ROOT) p.danger else p.accent
                        )
                    }
                    Text(prof.description, fontSize = 12.5.sp, color = p.textSecondary)
                    Row(
                        Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text("${prof.tweakIds.size} ajustes incluidos", fontSize = 11.5.sp, color = p.textMuted)
                        Button(
                            onClick = {
                                if (unlocked || vm.dryRun) vm.applyProfile(prof)
                                else onOpenTierSheet()
                            },
                            enabled = !vm.busy,
                            colors = ButtonDefaults.buttonColors(
                                containerColor = if (unlocked || vm.dryRun) p.accent else p.surfaceElevated,
                                contentColor = if (unlocked || vm.dryRun) p.onAccent else p.textPrimary
                            ),
                            shape = RoundedCornerShape(9.dp),
                            contentPadding = PaddingValues(horizontal = 14.dp, vertical = 6.dp)
                        ) {
                            Icon(
                                if (unlocked || vm.dryRun) Icons.Rounded.PlayArrow else Icons.Rounded.Lock,
                                contentDescription = null,
                                modifier = Modifier.size(16.dp)
                            )
                            Spacer(Modifier.width(5.dp))
                            Text(
                                when {
                                    vm.dryRun -> "Simular"
                                    unlocked -> "Aplicar"
                                    else -> "Desbloquear"
                                },
                                fontSize = 12.5.sp,
                                fontWeight = FontWeight.Bold
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun TweaksTab(vm: MainViewModel, p: MkfzPalette, onOpenTierSheet: () -> Unit) {
    var tierFilter by remember { mutableStateOf<PrivilegeTier?>(null) }
    var expandedIds by remember { mutableStateOf<Set<String>>(emptySet()) }

    val filtered = remember(vm.tweaks, tierFilter) {
        vm.tweaks.filter { tierFilter == null || it.requiredTier == tierFilter }
    }

    Column(Modifier.fillMaxSize()) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .horizontalScroll(rememberScrollState())
                .padding(horizontal = 16.dp, vertical = 10.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            listOf(
                null to "Todos (${vm.tweaks.size})",
                PrivilegeTier.SHIZUKU to "Nivel 2 · Shizuku",
                PrivilegeTier.ROOT to "Nivel 3 · Root"
            ).forEach { (tier, label) ->
                FilterChip(
                    selected = tierFilter == tier,
                    onClick = { tierFilter = tier },
                    label = { Text(label, fontSize = 12.sp) },
                    colors = FilterChipDefaults.filterChipColors(
                        selectedContainerColor = p.accentDim,
                        selectedLabelColor = p.accent,
                        containerColor = p.surfaceCard,
                        labelColor = p.textSecondary
                    ),
                    border = FilterChipDefaults.filterChipBorder(
                        enabled = true,
                        selected = tierFilter == tier,
                        borderColor = p.borderSubtle,
                        selectedBorderColor = p.borderAccent
                    )
                )
            }
        }

        LazyColumn(
            contentPadding = PaddingValues(start = 16.dp, end = 16.dp, bottom = 20.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            items(filtered, key = { it.id }) { item ->
                val isApplied = item.status == TweakStatus.APPLIED
                val isLocked = item.status == TweakStatus.LOCKED_SHIZUKU || item.status == TweakStatus.LOCKED_ROOT
                val expanded = item.id in expandedIds

                Card(
                    colors = CardDefaults.cardColors(containerColor = p.surfaceCard),
                    border = BorderStroke(1.dp, if (isApplied) p.borderAccent else p.borderSubtle),
                    shape = RoundedCornerShape(14.dp)
                ) {
                    Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        Row(
                            Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.Top
                        ) {
                            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                                Text(item.name, fontWeight = FontWeight.Bold, fontSize = 14.sp, color = p.textPrimary)
                                Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                                    PillBadge(
                                        text = item.requiredTier.label,
                                        bg = if (item.requiredTier == PrivilegeTier.ROOT) p.dangerDim else p.cyanDim,
                                        fg = if (item.requiredTier == PrivilegeTier.ROOT) p.danger else p.cyan
                                    )
                                    PillBadge(
                                        text = item.risk.label,
                                        bg = when (item.risk) {
                                            RiskLevel.SAFE -> p.accentDim
                                            RiskLevel.MODERATE -> p.amberDim
                                            RiskLevel.ADVANCED -> p.dangerDim
                                        },
                                        fg = when (item.risk) {
                                            RiskLevel.SAFE -> p.accent
                                            RiskLevel.MODERATE -> p.amber
                                            RiskLevel.ADVANCED -> p.danger
                                        }
                                    )
                                    PillBadge(
                                        text = item.status.label,
                                        bg = if (isApplied) p.accentDim else p.surfaceElevated,
                                        fg = if (isApplied) p.accent else p.textSecondary
                                    )
                                }
                            }
                            IconButton(
                                onClick = {
                                    expandedIds = if (expanded) expandedIds - item.id else expandedIds + item.id
                                },
                                modifier = Modifier.size(32.dp)
                            ) {
                                Icon(
                                    if (expanded) Icons.Rounded.ExpandLess else Icons.Rounded.ExpandMore,
                                    contentDescription = "Detalles",
                                    tint = p.textSecondary
                                )
                            }
                        }

                        Text(item.description, fontSize = 12.5.sp, color = p.textSecondary)

                        if (expanded) {
                            Column(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .clip(RoundedCornerShape(8.dp))
                                    .background(p.consoleBg)
                                    .padding(10.dp),
                                verticalArrangement = Arrangement.spacedBy(3.dp)
                            ) {
                                item.details.forEach { d ->
                                    Text(d, fontSize = 11.sp, fontFamily = FontFamily.Monospace, color = p.textSecondary)
                                }
                            }
                        }

                        Row(
                            Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Text(
                                text = if (item.hasBackup) "Backup guardado · ${item.category.label}" else item.category.label,
                                fontSize = 11.5.sp,
                                color = if (item.hasBackup) p.cyan else p.textMuted
                            )

                            Button(
                                onClick = {
                                    if (isLocked && !vm.dryRun) onOpenTierSheet()
                                    else vm.toggleTweak(item)
                                },
                                enabled = !vm.busy && item.status != TweakStatus.UNSUPPORTED,
                                colors = ButtonDefaults.buttonColors(
                                    containerColor = when {
                                        isApplied -> p.dangerDim
                                        isLocked && !vm.dryRun -> p.surfaceElevated
                                        else -> p.accent
                                    },
                                    contentColor = when {
                                        isApplied -> p.danger
                                        isLocked && !vm.dryRun -> p.textPrimary
                                        else -> p.onAccent
                                    }
                                ),
                                shape = RoundedCornerShape(9.dp),
                                contentPadding = PaddingValues(horizontal = 13.dp, vertical = 6.dp)
                            ) {
                                Text(
                                    text = when {
                                        isLocked && !vm.dryRun -> "Requiere permiso"
                                        isApplied && vm.dryRun -> "Simular revertir"
                                        isApplied -> "Revertir"
                                        vm.dryRun -> "Simular"
                                        else -> "Aplicar"
                                    },
                                    fontSize = 12.sp,
                                    fontWeight = FontWeight.Bold
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun GamesAndAppsTab(vm: MainViewModel, p: MkfzPalette, onOpenTierSheet: () -> Unit) {
    var mode by remember { mutableIntStateOf(0) } // 0 = Juegos, 1 = 2do Plano / Debloat
    val hasShizuku = vm.overview.activeTier.level >= PrivilegeTier.SHIZUKU.level
    val list = remember(vm.apps, mode) {
        if (mode == 0) vm.apps.filter { it.isGame }
        else vm.apps.filter { !it.isGame }
    }

    Column(Modifier.fillMaxSize()) {
        Row(
            Modifier
                .fillMaxWidth()
                .padding(horizontal = 16.dp, vertical = 10.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            FilterChip(
                selected = mode == 0,
                onClick = { mode = 0 },
                label = { Text("Juegos (${vm.apps.count { it.isGame }})") },
                colors = FilterChipDefaults.filterChipColors(
                    selectedContainerColor = p.accentDim,
                    selectedLabelColor = p.accent,
                    containerColor = p.surfaceCard,
                    labelColor = p.textSecondary
                )
            )
            FilterChip(
                selected = mode == 1,
                onClick = { mode = 1 },
                label = { Text("Apps / Debloat (${vm.apps.count { !it.isGame }})") },
                colors = FilterChipDefaults.filterChipColors(
                    selectedContainerColor = p.accentDim,
                    selectedLabelColor = p.accent,
                    containerColor = p.surfaceCard,
                    labelColor = p.textSecondary
                )
            )
        }

        if (!hasShizuku && !vm.dryRun) {
            Card(
                modifier = Modifier.padding(horizontal = 16.dp, vertical = 4.dp),
                colors = CardDefaults.cardColors(containerColor = p.amberDim),
                border = BorderStroke(1.dp, p.amber.copy(alpha = 0.4f))
            ) {
                Row(
                    Modifier
                        .fillMaxWidth()
                        .clickable { onOpenTierSheet() }
                        .padding(12.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(10.dp)
                ) {
                    Icon(Icons.Rounded.Wifi, contentDescription = null, tint = p.amber)
                    Text(
                        "Conecta Shizuku (Depuración inalámbrica) para compilar juegos ART, restringir 2.º plano o congelar bloatware.",
                        fontSize = 12.sp,
                        color = p.textPrimary
                    )
                }
            }
        }

        LazyColumn(
            contentPadding = PaddingValues(16.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            if (list.isEmpty()) {
                item {
                    Text(
                        if (mode == 0) "No se detectaron juegos instalados con categoría Gaming."
                        else "No hay apps de usuario listadas.",
                        color = p.textMuted,
                        fontSize = 13.sp
                    )
                }
            }
            items(list, key = { it.packageName }) { app ->
                AppOptimizationCard(
                    app = app,
                    isGameTab = mode == 0,
                    hasShizuku = hasShizuku || vm.dryRun,
                    busy = vm.busy,
                    dryRun = vm.dryRun,
                    p = p,
                    onOptimizeGame = { vm.optimizeGame(app) },
                    onRestrictBg = { vm.toggleBackgroundRestrict(app, true) },
                    onToggleFreeze = { vm.toggleDisablePackage(app) },
                    onNeedPermission = onOpenTierSheet
                )
            }
        }
    }
}

@Composable
private fun AppOptimizationCard(
    app: InstalledAppInfo,
    isGameTab: Boolean,
    hasShizuku: Boolean,
    busy: Boolean,
    dryRun: Boolean,
    p: MkfzPalette,
    onOptimizeGame: () -> Unit,
    onRestrictBg: () -> Unit,
    onToggleFreeze: () -> Unit,
    onNeedPermission: () -> Unit
) {
    Card(
        colors = CardDefaults.cardColors(containerColor = p.surfaceCard),
        border = BorderStroke(1.dp, p.borderSubtle),
        shape = RoundedCornerShape(12.dp)
    ) {
        Column(Modifier.padding(13.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                Column(Modifier.weight(1f)) {
                    Text(app.label, fontWeight = FontWeight.Bold, fontSize = 14.sp, color = p.textPrimary, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    Text(app.packageName, fontSize = 11.sp, color = p.textMuted, maxLines = 1, overflow = TextOverflow.Ellipsis)
                }
                if (app.isBloatCandidate) {
                    PillBadge("Bloatware", p.amberDim, p.amber)
                } else if (!app.isEnabled) {
                    PillBadge("Congelada", p.cyanDim, p.cyan)
                }
            }

            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                if (isGameTab) {
                    Button(
                        onClick = { if (hasShizuku) onOptimizeGame() else onNeedPermission() },
                        enabled = !busy,
                        colors = ButtonDefaults.buttonColors(containerColor = p.accent, contentColor = p.onAccent),
                        shape = RoundedCornerShape(8.dp),
                        contentPadding = PaddingValues(horizontal = 12.dp, vertical = 6.dp)
                    ) {
                        Text(if (dryRun) "Simular ART + Game Mode" else "Optimizar (ART + Game Mode)", fontSize = 12.sp, fontWeight = FontWeight.Bold)
                    }
                } else {
                    OutlinedButton(
                        onClick = { if (hasShizuku) onRestrictBg() else onNeedPermission() },
                        enabled = !busy,
                        border = BorderStroke(1.dp, p.borderSubtle),
                        shape = RoundedCornerShape(8.dp),
                        contentPadding = PaddingValues(horizontal = 10.dp, vertical = 5.dp)
                    ) {
                        Text("Limitar 2.º plano", fontSize = 11.5.sp, color = p.textPrimary)
                    }
                    Button(
                        onClick = { if (hasShizuku) onToggleFreeze() else onNeedPermission() },
                        enabled = !busy,
                        colors = ButtonDefaults.buttonColors(
                            containerColor = if (app.isEnabled) p.dangerDim else p.accentDim,
                            contentColor = if (app.isEnabled) p.danger else p.accent
                        ),
                        shape = RoundedCornerShape(8.dp),
                        contentPadding = PaddingValues(horizontal = 10.dp, vertical = 5.dp)
                    ) {
                        Text(if (app.isEnabled) "Congelar" else "Reactivar", fontSize = 11.5.sp, fontWeight = FontWeight.Bold)
                    }
                }
            }
        }
    }
}

@Composable
private fun RamCleanerTab(vm: MainViewModel, p: MkfzPalette, onOpenTierSheet: () -> Unit) {
    val ram = vm.overview.ram
    val hasShizuku = vm.overview.activeTier.level >= PrivilegeTier.SHIZUKU.level
    val hasRoot = vm.overview.activeTier.level >= PrivilegeTier.ROOT.level

    LazyColumn(
        contentPadding = PaddingValues(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        item {
            Card(
                colors = CardDefaults.cardColors(containerColor = p.surfaceCard),
                border = BorderStroke(1.dp, p.borderSubtle),
                shape = RoundedCornerShape(14.dp)
            ) {
                Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    Text(
                        "Memoria Física (${formatBytes(ram.totalBytes)})",
                        fontWeight = FontWeight.ExtraBold,
                        fontSize = 15.sp,
                        color = p.textPrimary
                    )

                    if (ram.totalBytes > 0L) {
                        val activeW = (ram.activeUsedBytes.toFloat() / ram.totalBytes).coerceIn(0.02f, 1f)
                        val cacheW = (ram.cachedBytes.toFloat() / ram.totalBytes).coerceIn(0f, 1f - activeW)
                        val freeW = (1f - activeW - cacheW).coerceAtLeast(0.02f)

                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .height(16.dp)
                                .clip(RoundedCornerShape(999.dp))
                                .background(p.surfaceElevated)
                        ) {
                            Box(Modifier.weight(activeW).fillMaxHeight().background(p.accent))
                            if (cacheW > 0.01f) {
                                Box(Modifier.weight(cacheW).fillMaxHeight().background(p.amber))
                            }
                            Box(Modifier.weight(freeW).fillMaxHeight().background(p.cyanDim))
                        }
                    }

                    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                        LegendRow("En uso activo", formatBytes(ram.activeUsedBytes), p.accent, p)
                        LegendRow("Caché / PageCache", formatBytes(ram.cachedBytes), p.amber, p)
                        LegendRow("Libre real", formatBytes(ram.freeBytes), p.cyan, p)
                    }
                }
            }
        }

        // Shizuku Global App Cache Trim
        item {
            Card(
                colors = CardDefaults.cardColors(containerColor = p.surfaceCard),
                border = BorderStroke(1.dp, p.borderAccent),
                shape = RoundedCornerShape(14.dp)
            ) {
                Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                        Icon(Icons.Rounded.CleaningServices, contentDescription = null, tint = p.accent)
                        Text("Limpieza Global de Caché (Sin Root)", fontWeight = FontWeight.Bold, fontSize = 14.5.sp, color = p.textPrimary)
                    }
                    Text(
                        "Usa el mecanismo oficial de Android (pm trim-caches) vía Shizuku para liberar cachés de todas las apps sin borrar tus cuentas ni datos.",
                        fontSize = 12.5.sp,
                        color = p.textSecondary
                    )
                    Button(
                        onClick = {
                            if (hasShizuku || vm.dryRun) vm.runSingleById("and_trim_caches", "Limpieza Global de Caché")
                            else onOpenTierSheet()
                        },
                        enabled = !vm.busy,
                        colors = ButtonDefaults.buttonColors(containerColor = p.accent, contentColor = p.onAccent),
                        shape = RoundedCornerShape(10.dp)
                    ) {
                        Text(if (vm.dryRun) "Simular pm trim-caches" else "Limpiar Caché de Todas las Apps", fontWeight = FontWeight.Bold)
                    }
                }
            }
        }

        // Root RAMMap-style Drop Caches
        item {
            Card(
                colors = CardDefaults.cardColors(containerColor = p.surfaceCard),
                border = BorderStroke(1.dp, p.borderSubtle),
                shape = RoundedCornerShape(14.dp)
            ) {
                Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Text("Purgar RAM estilo RAMMap", fontWeight = FontWeight.Bold, fontSize = 14.5.sp, color = p.textPrimary)
                        PillBadge("Nivel 3 · Root", p.dangerDim, p.danger)
                    }
                    Text(
                        "Ejecuta sync + drop_caches=3 + compact_memory=1 en el kernel Linux de Android. Requiere dispositivo con Root (Magisk / KernelSU).",
                        fontSize = 12.5.sp,
                        color = p.textSecondary
                    )
                    OutlinedButton(
                        onClick = {
                            if (hasRoot || vm.dryRun) vm.runSingleById("and_root_drop_caches", "Purgar RAM (drop_caches)")
                            else onOpenTierSheet()
                        },
                        enabled = !vm.busy,
                        border = BorderStroke(1.dp, if (hasRoot) p.accent else p.borderSubtle),
                        shape = RoundedCornerShape(10.dp)
                    ) {
                        Text(
                            if (hasRoot || vm.dryRun) "Ejecutar Drop Caches + Compact" else "Requiere Root (Nivel 3)",
                            color = if (hasRoot || vm.dryRun) p.accent else p.textSecondary
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun BackupsAndConsoleTab(vm: MainViewModel, p: MkfzPalette) {
    LazyColumn(
        contentPadding = PaddingValues(16.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp)
    ) {
        item {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                Text("Backups Guardados (${vm.backups.size})", fontWeight = FontWeight.Bold, fontSize = 15.sp, color = p.textPrimary)
                OutlinedButton(
                    onClick = { vm.revertAllBackups() },
                    enabled = !vm.busy && vm.backups.isNotEmpty(),
                    border = BorderStroke(1.dp, p.danger.copy(alpha = 0.5f)),
                    shape = RoundedCornerShape(8.dp)
                ) {
                    Icon(Icons.Rounded.Restore, contentDescription = null, tint = p.danger, modifier = Modifier.size(16.dp))
                    Spacer(Modifier.width(4.dp))
                    Text("Restaurar Todo", color = p.danger, fontSize = 12.sp)
                }
            }
        }

        if (vm.backups.isEmpty()) {
            item {
                Text("Aún no hay backups. Cada tweak reversible guarda aquí su estado original.", fontSize = 12.5.sp, color = p.textMuted)
            }
        } else {
            items(vm.backups, key = { it.id }) { b ->
                Card(
                    colors = CardDefaults.cardColors(containerColor = p.surfaceCard),
                    border = BorderStroke(1.dp, p.borderSubtle),
                    shape = RoundedCornerShape(12.dp)
                ) {
                    Row(
                        Modifier.fillMaxWidth().padding(12.dp),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Column(Modifier.weight(1f)) {
                            Text(b.tweakName, fontWeight = FontWeight.Bold, fontSize = 13.5.sp, color = p.textPrimary)
                            Text(b.previousValues.entries.joinToString { "${it.key}=${it.value}" }, fontSize = 11.sp, color = p.textMuted, maxLines = 2)
                        }
                        OutlinedButton(
                            onClick = { vm.revertBackup(b) },
                            enabled = !vm.busy,
                            border = BorderStroke(1.dp, p.danger.copy(alpha = 0.4f)),
                            contentPadding = PaddingValues(horizontal = 10.dp, vertical = 4.dp)
                        ) {
                            Text("Revertir", fontSize = 11.5.sp, color = p.danger)
                        }
                    }
                }
            }
        }

        item {
            Spacer(Modifier.height(6.dp))
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                Text("Consola en Vivo (${vm.logs.size})", fontWeight = FontWeight.Bold, fontSize = 15.sp, color = p.textPrimary)
                OutlinedButton(
                    onClick = { vm.clearLogs() },
                    enabled = vm.logs.isNotEmpty(),
                    border = BorderStroke(1.dp, p.borderSubtle),
                    contentPadding = PaddingValues(horizontal = 10.dp, vertical = 4.dp)
                ) {
                    Text("Limpiar", fontSize = 11.5.sp, color = p.textSecondary)
                }
            }
        }

        items(vm.logs, key = { it.id }) { entry ->
            val color = when (entry.level) {
                "success" -> p.accent
                "dry" -> p.cyan
                "warn" -> p.amber
                "error" -> p.danger
                else -> p.textSecondary
            }
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(10.dp))
                    .background(p.consoleBg)
                    .padding(11.dp),
                verticalArrangement = Arrangement.spacedBy(3.dp)
            ) {
                Text("[${entry.time}] ${entry.title}", fontSize = 12.sp, fontWeight = FontWeight.Bold, color = color, fontFamily = FontFamily.Monospace)
                entry.lines.forEach { line ->
                    Text(line, fontSize = 11.sp, color = p.textSecondary, fontFamily = FontFamily.Monospace)
                }
            }
        }
    }
}

@Composable
private fun WirelessAdbAndTiersSheet(
    overview: DeviceOverview,
    p: MkfzPalette,
    context: Context,
    onRequestShizuku: () -> Unit,
    onRefresh: () -> Unit,
    onToast: (String) -> Unit
) {
    val pcCmd = "adb shell sh /sdcard/Android/data/moe.shizuku.privileged.api/start.sh"

    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 20.dp, vertical = 8.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        Text("Niveles de Permisos & ADB Inalámbrica", fontWeight = FontWeight.ExtraBold, fontSize = 17.sp, color = p.textPrimary)
        Text(
            "Para optimizar Android de verdad sin Root, activa Depuración inalámbrica (Android 11+) y conecta Shizuku. Así MKFZ Optimizer ejecuta ajustes oficiales de shell (UID 2000).",
            fontSize = 12.5.sp,
            color = p.textSecondary
        )

        StepStatusRow("1. Opciones de desarrollador", overview.devOptionsEnabled, p) {
            val intent = Intent(Settings.ACTION_APPLICATION_DEVELOPMENT_SETTINGS)
            runCatching { context.startActivity(intent) }.onFailure {
                runCatching { context.startActivity(Intent(Settings.ACTION_DEVICE_INFO_SETTINGS)) }
                onToast("Toca 7 veces en 'Número de compilación' para activar Opciones de desarrollador.")
            }
        }

        StepStatusRow("2. Depuración inalámbrica (ADB Wi-Fi)", overview.wirelessAdbEnabled, p) {
            val intent = Intent(Settings.ACTION_APPLICATION_DEVELOPMENT_SETTINGS)
            runCatching { context.startActivity(intent) }.onFailure {
                onToast("Abre Ajustes > Opciones de desarrollador > Depuración inalámbrica.")
            }
        }

        StepStatusRow(
            title = if (overview.shizukuRunning) "3. Servicio Shizuku activo" else "3. App Shizuku instalada",
            done = overview.shizukuRunning,
            p = p
        ) {
            val launch = context.packageManager.getLaunchIntentForPackage(PrivilegeManager.SHIZUKU_PACKAGE)
            if (launch != null) {
                context.startActivity(launch)
            } else {
                val web = Intent(Intent.ACTION_VIEW, Uri.parse("https://shizuku.rikka.app/download/"))
                runCatching { context.startActivity(web) }
            }
        }

        StepStatusRow("4. Autorizar MKFZ en Shizuku", overview.shizukuPermissionGranted, p) {
            onRequestShizuku()
        }

        // Optional PC USB fallback command
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(10.dp))
                .background(p.consoleBg)
                .padding(12.dp),
            verticalArrangement = Arrangement.spacedBy(6.dp)
        ) {
            Text("¿Android 8–10 o prefieres activar por cable USB desde PC?", fontSize = 11.5.sp, fontWeight = FontWeight.Bold, color = p.textPrimary)
            Text(pcCmd, fontSize = 11.sp, fontFamily = FontFamily.Monospace, color = p.cyan)
            OutlinedButton(
                onClick = {
                    val cm = context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
                    cm.setPrimaryClip(ClipData.newPlainText("Shizuku ADB", pcCmd))
                    onToast("Comando ADB copiado al portapapeles.")
                },
                border = BorderStroke(1.dp, p.borderSubtle),
                contentPadding = PaddingValues(horizontal = 10.dp, vertical = 4.dp)
            ) {
                Icon(Icons.Rounded.ContentCopy, contentDescription = null, modifier = Modifier.size(14.dp), tint = p.textPrimary)
                Spacer(Modifier.width(6.dp))
                Text("Copiar comando ADB", fontSize = 11.5.sp, color = p.textPrimary)
            }
        }

        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
            Text(
                text = if (overview.rootAvailable) "Nivel 3 · Root detectado" else "Nivel 3 · Root no detectado (opcional)",
                fontSize = 12.sp,
                color = if (overview.rootAvailable) p.accent else p.textMuted
            )
            Button(
                onClick = onRefresh,
                colors = ButtonDefaults.buttonColors(containerColor = p.accent, contentColor = p.onAccent)
            ) {
                Text("Verificar estado", fontWeight = FontWeight.Bold)
            }
        }

        Spacer(Modifier.height(16.dp))
    }
}

@Composable
private fun StepStatusRow(title: String, done: Boolean, p: MkfzPalette, onClick: () -> Unit) {
    Surface(
        onClick = onClick,
        color = p.surfaceElevated,
        shape = RoundedCornerShape(10.dp),
        border = BorderStroke(1.dp, if (done) p.borderAccent else p.borderSubtle)
    ) {
        Row(
            Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 10.dp),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically
        ) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Icon(
                    if (done) Icons.Rounded.CheckCircle else Icons.Rounded.BatteryChargingFull,
                    contentDescription = null,
                    tint = if (done) p.accent else p.amber,
                    modifier = Modifier.size(18.dp)
                )
                Text(title, fontSize = 13.sp, fontWeight = FontWeight.SemiBold, color = p.textPrimary)
            }
            Text(if (done) "Listo" else "Abrir", fontSize = 12.sp, fontWeight = FontWeight.Bold, color = if (done) p.accent else p.cyan)
        }
    }
}

@Composable
private fun MetricTile(
    modifier: Modifier,
    title: String,
    value: String,
    sub: String,
    progress: Float,
    accent: Color,
    p: MkfzPalette
) {
    Card(
        modifier = modifier,
        colors = CardDefaults.cardColors(containerColor = p.surfaceCard),
        border = BorderStroke(1.dp, p.borderSubtle),
        shape = RoundedCornerShape(14.dp)
    ) {
        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            Text(title, fontSize = 11.5.sp, color = p.textSecondary, fontWeight = FontWeight.SemiBold)
            Text(value, fontSize = 18.sp, fontWeight = FontWeight.ExtraBold, color = p.textPrimary, maxLines = 1)
            LinearProgressIndicator(
                progress = { progress },
                modifier = Modifier.fillMaxWidth().height(5.dp).clip(RoundedCornerShape(999.dp)),
                color = accent,
                trackColor = p.surfaceElevated
            )
            Text(sub, fontSize = 10.5.sp, color = p.textMuted, maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
    }
}

@Composable
private fun LegendRow(label: String, value: String, dotColor: Color, p: MkfzPalette) {
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            Box(Modifier.size(9.dp).clip(CircleShape).background(dotColor))
            Text(label, fontSize = 12.5.sp, color = p.textSecondary)
        }
        Text(value, fontSize = 12.5.sp, fontWeight = FontWeight.Bold, color = p.textPrimary)
    }
}

@Composable
private fun PillBadge(text: String, bg: Color, fg: Color) {
    Box(
        modifier = Modifier
            .clip(RoundedCornerShape(999.dp))
            .background(bg)
            .padding(horizontal = 8.dp, vertical = 3.dp)
    ) {
        Text(text, fontSize = 10.5.sp, fontWeight = FontWeight.Bold, color = fg)
    }
}
