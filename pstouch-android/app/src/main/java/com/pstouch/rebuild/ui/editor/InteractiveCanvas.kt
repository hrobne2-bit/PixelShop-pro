package com.pstouch.rebuild.ui.editor

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.detectTransformGestures
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import com.pstouch.rebuild.ui.theme.LocalOklchColors

/**
 * Interactive Canvas with 1:1 pan/pinch-zoom/rotate (DESIGN.md §7)
 * and touch-to-paint stroke capture.
 */
@Composable
fun InteractiveCanvas(
    bitmap: ImageBitmap?,
    activeTool: EditorTool,
    brushSize: Float,
    brushColor: Color,
    onStrokePoint: (x: Float, y: Float) -> Unit = { _, _ -> },
    modifier: Modifier = Modifier,
) {
    val colors = LocalOklchColors.current
    var scale by remember { mutableFloatStateOf(1f) }
    var rotation by remember { mutableFloatStateOf(0f) }
    var offset by remember { mutableStateOf(Offset.Zero) }
    val previewPoints = remember { mutableStateListOf<Offset>() }

    Canvas(
        modifier = modifier
            .fillMaxSize()
            .background(colors.bgCanvas)
            .pointerInput(activeTool) {
                if (activeTool == EditorTool.Move) {
                    detectTransformGestures { _, pan, zoom, rot ->
                        scale = (scale * zoom).coerceIn(0.25f, 8f)
                        rotation += rot
                        offset += pan
                    }
                } else if (activeTool == EditorTool.Brush || activeTool == EditorTool.Eraser) {
                    detectDragGestures(
                        onDragStart = { pos ->
                            previewPoints.clear()
                            previewPoints.add(pos)
                            onStrokePoint(pos.x, pos.y)
                        },
                        onDrag = { change, _ ->
                            change.consume()
                            previewPoints.add(change.position)
                            onStrokePoint(change.position.x, change.position.y)
                        },
                        onDragEnd = { previewPoints.clear() },
                    )
                }
            }
            .graphicsLayer {
                scaleX = scale
                scaleY = scale
                rotationZ = rotation
                translationX = offset.x
                translationY = offset.y
            },
    ) {
        if (bitmap != null) {
            drawImage(bitmap)
        }
        for (i in 1 until previewPoints.size) {
            drawLine(
                color = if (activeTool == EditorTool.Eraser) colors.bgCanvas else brushColor,
                start = previewPoints[i - 1],
                end = previewPoints[i],
                strokeWidth = brushSize,
                cap = StrokeCap.Round,
            )
        }
    }
}
