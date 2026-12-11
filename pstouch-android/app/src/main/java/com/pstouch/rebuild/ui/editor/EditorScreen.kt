package com.pstouch.rebuild.ui.editor

import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.spring
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.pstouch.rebuild.ui.theme.LocalOklchColors

enum class EditorTool(val label: String) {
    Move("Move"),
    Brush("Brush"),
    Eraser("Eraser"),
    Wand("Wand"),
    Crop("Crop"),
    Layers("Layers"),
}

@Composable
fun EditorScreen(
    documentTitle: String = "Untitled",
    onBack: () -> Unit = {},
    onUndo: () -> Unit = {},
    onRedo: () -> Unit = {},
    onExport: () -> Unit = {},
) {
    val colors = LocalOklchColors.current
    var activeTool by remember { mutableStateOf(EditorTool.Brush) }
    var brushSize by remember { mutableFloatStateOf(24f) }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(colors.bgCanvas)
            .systemBarsPadding(),
    ) {
        // Top bar: back · title · undo redo · export (DESIGN.md §4)
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .height(52.dp)
                .background(colors.bgSurface)
                .padding(horizontal = 12.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Text(
                text = "Back",
                color = colors.textDim,
                fontSize = 14.sp,
                modifier = Modifier.clickable(onClick = onBack).padding(8.dp),
            )
            Text(text = documentTitle, color = colors.text, fontSize = 16.sp)
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Text("Undo", color = colors.textDim, fontSize = 14.sp, modifier = Modifier.clickable(onClick = onUndo).padding(8.dp))
                Text("Redo", color = colors.textDim, fontSize = 14.sp, modifier = Modifier.clickable(onClick = onRedo).padding(8.dp))
                Box(
                    modifier = Modifier
                        .clip(RoundedCornerShape(20.dp))
                        .background(colors.accent)
                        .clickable(onClick = onExport)
                        .padding(horizontal = 14.dp, vertical = 6.dp),
                ) {
                    Text("Export", color = colors.bgCanvas, fontSize = 13.sp)
                }
            }
        }

        // Canvas (hero)
        Box(
            modifier = Modifier
                .weight(1f)
                .fillMaxWidth()
                .background(colors.bgCanvas),
            contentAlignment = Alignment.Center,
        ) {
            Text("CANVAS (wgpu Vulkan)", color = colors.textDim, fontSize = 12.sp)
        }

        // Context strip (tool options, one row)
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .height(44.dp)
                .background(colors.bgSurface)
                .padding(horizontal = 16.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Text(text = "${activeTool.label} · Size ${brushSize.toInt()}px", color = colors.text, fontSize = 12.sp)
            Text(text = "Smooth Draw: 35%", color = colors.textDim, fontSize = 12.sp)
        }

        // Tool dock (5 visible, Material You Expressive morphing active shape)
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .height(64.dp)
                .background(colors.bgSurface)
                .padding(horizontal = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceEvenly,
        ) {
            listOf(EditorTool.Move, EditorTool.Brush, EditorTool.Eraser, EditorTool.Wand, EditorTool.Layers).forEach { tool ->
                val selected = tool == activeTool
                val cornerRadius by animateDpAsState(
                    targetValue = if (selected) 14.dp else 24.dp,
                    animationSpec = spring(stiffness = 500f, dampingRatio = Spring.DampingRatioLowBouncy),
                    label = "toolMorph",
                )
                Box(
                    modifier = Modifier
                        .size(48.dp)
                        .clip(RoundedCornerShape(cornerRadius))
                        .background(if (selected) colors.accentContainer else colors.bgSurface)
                        .clickable { activeTool = tool },
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        text = tool.label,
                        color = if (selected) colors.accent else colors.textDim,
                        fontSize = 11.sp,
                    )
                }
            }
        }
    }
}
