package com.pstouch.rebuild.ui.editor

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.input.key.*
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.pstouch.rebuild.ui.theme.LocalOklchColors
import kotlin.math.cos
import kotlin.math.roundToInt
import kotlin.math.sin

/** Keyboard shortcut handler for desktop/tablet/DeX (DESIGN.md §14). */
fun Modifier.editorKeyboardShortcuts(
    onSelectTool: (EditorTool) -> Unit,
    onUndo: () -> Unit,
    onRedo: () -> Unit,
    onToggleRadialMenu: () -> Unit,
): Modifier = this.onPreviewKeyEvent { event ->
    if (event.type != KeyEventType.KeyDown) return@onPreviewKeyEvent false
    val ctrl = event.isCtrlPressed || event.isMetaPressed
    when {
        ctrl && event.isShiftPressed && event.key == Key.Z -> { onRedo(); true }
        ctrl && event.key == Key.Z -> { onUndo(); true }
        event.key == Key.Tab -> { onToggleRadialMenu(); true }
        event.key == Key.V -> { onSelectTool(EditorTool.Move); true }
        event.key == Key.B -> { onSelectTool(EditorTool.Brush); true }
        event.key == Key.E -> { onSelectTool(EditorTool.Eraser); true }
        event.key == Key.W -> { onSelectTool(EditorTool.Wand); true }
        event.key == Key.C -> { onSelectTool(EditorTool.Crop); true }
        else -> false
    }
}

/** PC Compact Radial Menu (DESIGN.md §15). */
@Composable
fun CompactRadialMenu(
    visible: Boolean,
    onSelectTool: (EditorTool) -> Unit,
    onDismiss: () -> Unit,
) {
    if (!visible) return
    val colors = LocalOklchColors.current
    val tools = EditorTool.entries
    val radiusPx = 180f

    Box(
        modifier = Modifier
            .fillMaxSize()
            .clickable(onClick = onDismiss),
        contentAlignment = Alignment.Center,
    ) {
        Box(
            modifier = Modifier
                .size(56.dp)
                .clip(CircleShape)
                .background(colors.bgRaised),
            contentAlignment = Alignment.Center,
        ) {
            Text("Tools", color = colors.textDim, fontSize = 11.sp)
        }

        tools.forEachIndexed { index, tool ->
            val angle = (2.0 * Math.PI * index / tools.size) - (Math.PI / 2.0)
            val dx = (cos(angle) * radiusPx).roundToInt()
            val dy = (sin(angle) * radiusPx).roundToInt()
            Box(
                modifier = Modifier
                    .offset { IntOffset(dx, dy) }
                    .clip(RoundedCornerShape(16.dp))
                    .background(colors.bgSurface)
                    .clickable {
                        onSelectTool(tool)
                        onDismiss()
                    }
                    .padding(horizontal = 14.dp, vertical = 10.dp),
            ) {
                Text(tool.label, color = colors.text, fontSize = 12.sp)
            }
        }
    }
}
