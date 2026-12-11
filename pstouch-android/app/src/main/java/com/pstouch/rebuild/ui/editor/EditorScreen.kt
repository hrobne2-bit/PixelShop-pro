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
    var showLayers by remember { mutableStateOf(false) }
    var showFilters by remember { mutableStateOf(false) }
    var showRadial by remember { mutableStateOf(false) }
    val layers = remember { mutableStateListOf("Layer 1") }

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(colors.bgCanvas)
            .systemBarsPadding()
            .editorKeyboardShortcuts(
                onSelectTool = { activeTool = it },
                onUndo = onUndo,
                onRedo = onRedo,
                onToggleRadialMenu = { showRadial = !showRadial },
            ),
    ) {
        Column(modifier = Modifier.fillMaxSize()) {
            // Top bar: back · title · fx · undo redo · export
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
                    text = "Settings",
                    color = colors.textDim,
                    fontSize = 13.sp,
                    modifier = Modifier.clickable(onClick = onBack).padding(8.dp),
                )
                Text(text = documentTitle, color = colors.text, fontSize = 15.sp)
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
                    Text("FX", color = colors.accent, fontSize = 13.sp, modifier = Modifier.clickable { showFilters = !showFilters }.padding(6.dp))
                    Text("Undo", color = colors.textDim, fontSize = 13.sp, modifier = Modifier.clickable(onClick = onUndo).padding(6.dp))
                    Text("Redo", color = colors.textDim, fontSize = 13.sp, modifier = Modifier.clickable(onClick = onRedo).padding(6.dp))
                    Box(
                        modifier = Modifier
                            .clip(RoundedCornerShape(20.dp))
                            .background(colors.accent)
                            .clickable(onClick = onExport)
                            .padding(horizontal = 12.dp, vertical = 6.dp),
                    ) {
                        Text("Export", color = colors.bgCanvas, fontSize = 12.sp)
                    }
                }
            }

            // Live Interactive Canvas
            InteractiveCanvas(
                bitmap = null,
                activeTool = activeTool,
                brushSize = brushSize,
                brushColor = colors.accent,
                modifier = Modifier.weight(1f).fillMaxWidth(),
            )

            // Context strip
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

            // Tool dock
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
                            .clickable {
                                activeTool = tool
                                if (tool == EditorTool.Layers) showLayers = !showLayers
                            },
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

        // Layers Sheet
        if (showLayers) {
            Column(
                modifier = Modifier
                    .align(Alignment.BottomEnd)
                    .padding(end = 12.dp, bottom = 116.dp)
                    .width(200.dp)
                    .clip(RoundedCornerShape(16.dp))
                    .background(colors.bgRaised)
                    .padding(12.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                    Text("Layers", color = colors.text, fontSize = 14.sp)
                    Text("+ Add", color = colors.accent, fontSize = 13.sp, modifier = Modifier.clickable {
                        layers.add("Layer ${layers.size + 1}")
                    })
                }
                layers.forEach { name ->
                    Text(name, color = colors.textDim, fontSize = 12.sp)
                }
            }
        }

        // Filters / Adjustments Sheet
        if (showFilters) {
            Column(
                modifier = Modifier
                    .align(Alignment.TopEnd)
                    .padding(top = 60.dp, end = 12.dp)
                    .width(200.dp)
                    .clip(RoundedCornerShape(16.dp))
                    .background(colors.bgRaised)
                    .padding(12.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Text("Adjustments & FX", color = colors.text, fontSize = 14.sp)
                listOf("Brightness/Contrast", "Saturation", "Levels", "HDR Look", "Box Blur", "Sharpen", "Sepia", "Drop Shadow", "Invert").forEach { fx ->
                    Text(fx, color = colors.textDim, fontSize = 12.sp, modifier = Modifier.clickable { showFilters = false }.padding(vertical = 2.dp))
                }
            }
        }

        CompactRadialMenu(
            visible = showRadial,
            onSelectTool = { activeTool = it },
            onDismiss = { showRadial = false },
        )
    }
}
