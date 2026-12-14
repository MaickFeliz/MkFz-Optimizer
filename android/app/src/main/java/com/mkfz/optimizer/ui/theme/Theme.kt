package com.mkfz.optimizer.ui.theme

import android.app.Activity
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.platform.LocalView
import androidx.core.view.WindowCompat
import com.mkfz.optimizer.model.ThemeMode

data class MkfzPalette(
    val rootBg: Color,
    val surfaceCard: Color,
    val surfaceElevated: Color,
    val consoleBg: Color,
    val borderSubtle: Color,
    val borderAccent: Color,
    val textPrimary: Color,
    val textSecondary: Color,
    val textMuted: Color,
    val accent: Color,
    val accentDim: Color,
    val onAccent: Color,
    val cyan: Color,
    val cyanDim: Color,
    val amber: Color,
    val amberDim: Color,
    val danger: Color,
    val dangerDim: Color
)

private val OledPalette = MkfzPalette(
    rootBg = Color(0xFF000000),          // Pure OLED Black
    surfaceCard = Color(0xFF0B0C10),     // Deep Obsidian Card
    surfaceElevated = Color(0xFF141720), // Elevated Button/Chip
    consoleBg = Color(0xFF040507),
    borderSubtle = Color(0x1FFFFFFF),
    borderAccent = Color(0x6600E5A0),
    textPrimary = Color(0xFFF5F7FA),
    textSecondary = Color(0xFF9CA3AF),
    textMuted = Color(0xFF6B7280),
    accent = Color(0xFF00E5A0),
    accentDim = Color(0x2200E5A0),
    onAccent = Color(0xFF04100B),
    cyan = Color(0xFF38BDF8),
    cyanDim = Color(0x2438BDF8),
    amber = Color(0xFFF59E0B),
    amberDim = Color(0x26F59E0B),
    danger = Color(0xFFF43F5E),
    dangerDim = Color(0x26F43F5E)
)

private val SoftLightPalette = MkfzPalette(
    rootBg = Color(0xFFF2F4F7),          // Soft Off-White ("Blanco tenue")
    surfaceCard = Color(0xFFF9FAFB),     // Soft Milk Surface
    surfaceElevated = Color(0xFFE6EBF1), // Gentle Slate Control
    consoleBg = Color(0xFFECEFF4),
    borderSubtle = Color(0x1C0F172A),
    borderAccent = Color(0x6600A876),
    textPrimary = Color(0xFF111827),
    textSecondary = Color(0xFF4B5563),
    textMuted = Color(0xFF6B7280),
    accent = Color(0xFF00A876),
    accentDim = Color(0x1F00A876),
    onAccent = Color(0xFFF8FAFC),
    cyan = Color(0xFF0284C7),
    cyanDim = Color(0x1F0284C7),
    amber = Color(0xFFD97706),
    amberDim = Color(0x1FD97706),
    danger = Color(0xFFE11D48),
    dangerDim = Color(0x1CE11D48)
)

val LocalMkfzPalette = staticCompositionLocalOf { OledPalette }

@Composable
fun MkfzTheme(
    themeMode: ThemeMode,
    content: @Composable () -> Unit
) {
    val isDark = themeMode == ThemeMode.OLED
    val palette = if (isDark) OledPalette else SoftLightPalette

    val colorScheme = if (isDark) {
        darkColorScheme(
            primary = palette.accent,
            onPrimary = palette.onAccent,
            secondary = palette.cyan,
            background = palette.rootBg,
            onBackground = palette.textPrimary,
            surface = palette.surfaceCard,
            onSurface = palette.textPrimary,
            surfaceVariant = palette.surfaceElevated,
            onSurfaceVariant = palette.textSecondary,
            outline = palette.borderSubtle,
            error = palette.danger
        )
    } else {
        lightColorScheme(
            primary = palette.accent,
            onPrimary = palette.onAccent,
            secondary = palette.cyan,
            background = palette.rootBg,
            onBackground = palette.textPrimary,
            surface = palette.surfaceCard,
            onSurface = palette.textPrimary,
            surfaceVariant = palette.surfaceElevated,
            onSurfaceVariant = palette.textSecondary,
            outline = palette.borderSubtle,
            error = palette.danger
        )
    }

    val view = LocalView.current
    if (!view.isInEditMode) {
        SideEffect {
            val window = (view.context as? Activity)?.window
            if (window != null) {
                window.statusBarColor = palette.rootBg.toArgb()
                window.navigationBarColor = palette.surfaceCard.toArgb()
                val controller = WindowCompat.getInsetsController(window, view)
                controller.isAppearanceLightStatusBars = !isDark
                controller.isAppearanceLightNavigationBars = !isDark
            }
        }
    }

    CompositionLocalProvider(LocalMkfzPalette provides palette) {
        MaterialTheme(
            colorScheme = colorScheme,
            content = content
        )
    }
}
