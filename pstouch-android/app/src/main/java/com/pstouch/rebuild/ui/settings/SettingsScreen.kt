package com.pstouch.rebuild.ui.settings

import android.content.Context
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.pstouch.rebuild.ui.theme.LocalOklchColors

/** Main Settings Page with SharedPreferences persistence (DESIGN.md §21). */
@Composable
fun SettingsScreen(
    onBack: () -> Unit = {},
    onOpenFontLibrary: () -> Unit = {},
    onOpenSavedLibraries: () -> Unit = {},
) {
    val colors = LocalOklchColors.current
    val context = LocalContext.current
    val prefs = remember { context.getSharedPreferences("pstouch_prefs", Context.MODE_PRIVATE) }
    var smoothDrawPct by remember { mutableIntStateOf(prefs.getInt("smooth_draw", 35)) }
    var radialEnabled by remember { mutableStateOf(prefs.getBoolean("radial_menu", true)) }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(colors.bgCanvas)
            .systemBarsPadding()
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().height(48.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Text("Settings", color = colors.text, fontSize = 20.sp)
            Text("Done", color = colors.accent, fontSize = 14.sp, modifier = Modifier.clickable(onClick = onBack).padding(8.dp))
        }

        SettingsRow("Theme & OKLCH Accent", "Dynamic Material You", colors.text, colors.textDim) {}
        SettingsRow("Smooth Draw Default", "$smoothDrawPct% stabilization (tap to cycle)", colors.text, colors.textDim) {
            smoothDrawPct = (smoothDrawPct + 15) % 100
            prefs.edit().putInt("smooth_draw", smoothDrawPct).apply()
        }
        SettingsRow("Keyboard & Mouse", if (radialEnabled) "Radial menu enabled (Tab)" else "Radial menu disabled", colors.text, colors.textDim) {
            radialEnabled = !radialEnabled
            prefs.edit().putBoolean("radial_menu", radialEnabled).apply()
        }
        SettingsRow("Font Library Manager", "Manage bundled & custom fonts", colors.text, colors.textDim, onOpenFontLibrary)
        SettingsRow("Saved Libraries", "Brushes, palettes, styles", colors.text, colors.textDim, onOpenSavedLibraries)
    }
}

@Composable
private fun SettingsRow(
    title: String,
    subtitle: String,
    textColor: androidx.compose.ui.graphics.Color,
    dimColor: androidx.compose.ui.graphics.Color,
    onClick: () -> Unit,
) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .clickable(onClick = onClick)
            .padding(vertical = 10.dp),
    ) {
        Text(title, color = textColor, fontSize = 15.sp)
        Text(subtitle, color = dimColor, fontSize = 12.sp)
    }
}
