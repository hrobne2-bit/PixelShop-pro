package com.pstouch.rebuild.ui.settings

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.pstouch.rebuild.ui.theme.LocalOklchColors

/** Main Settings Page (DESIGN.md §21). */
@Composable
fun SettingsScreen(
    onBack: () -> Unit = {},
    onOpenFontLibrary: () -> Unit = {},
    onOpenSavedLibraries: () -> Unit = {},
) {
    val colors = LocalOklchColors.current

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
        SettingsRow("Smooth Draw Default", "35% stabilization", colors.text, colors.textDim) {}
        SettingsRow("Keyboard & Mouse", "Radial menu on Tab / Right-click", colors.text, colors.textDim) {}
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
