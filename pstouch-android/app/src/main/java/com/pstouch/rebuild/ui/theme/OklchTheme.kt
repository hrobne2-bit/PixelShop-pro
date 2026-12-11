package com.pstouch.rebuild.ui.theme

import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import kotlin.math.cos
import kotlin.math.pow
import kotlin.math.sin

@Immutable
data class OklchColors(
    val bgCanvas: Color,
    val bgSurface: Color,
    val bgRaised: Color,
    val line: Color,
    val text: Color,
    val textDim: Color,
    val accent: Color,
    val accentContainer: Color,
    val danger: Color,
)

fun oklchToColor(l: Float, c: Float, hDeg: Float, alpha: Float = 1f): Color {
    val hRad = Math.toRadians(hDeg.toDouble())
    val aOk = c * cos(hRad).toFloat()
    val bOk = c * sin(hRad).toFloat()

    val l_ = l + 0.39633778f * aOk + 0.21580376f * bOk
    val m_ = l - 0.105561346f * aOk - 0.06385417f * bOk
    val s_ = l - 0.08948418f * aOk - 1.2914855f * bOk

    val l3 = l_ * l_ * l_
    val m3 = m_ * m_ * m_
    val s3 = s_ * s_ * s_

    fun toSrgb(v: Float): Float {
        val clamped = v.coerceIn(0f, 1f)
        return if (clamped <= 0.0031308f) 12.92f * clamped
        else 1.055f * clamped.pow(1f / 2.4f) - 0.055f
    }

    val r = toSrgb(4.0767417f * l3 - 3.3077116f * m3 + 0.23096994f * s3)
    val g = toSrgb(-1.268438f * l3 + 2.6097574f * m3 - 0.34131938f * s3)
    val b = toSrgb(-0.0041960863f * l3 - 0.7034186f * m3 + 1.7076147f * s3)
    return Color(r, g, b, alpha.coerceIn(0f, 1f))
}

fun darkOklchPalette(seedHue: Float = 265f): OklchColors = OklchColors(
    bgCanvas = oklchToColor(0.16f, 0.005f, seedHue),
    bgSurface = oklchToColor(0.20f, 0.008f, seedHue),
    bgRaised = oklchToColor(0.25f, 0.010f, seedHue),
    line = oklchToColor(0.32f, 0.010f, seedHue, alpha = 0.6f),
    text = oklchToColor(0.96f, 0.004f, seedHue),
    textDim = oklchToColor(0.72f, 0.010f, seedHue),
    accent = oklchToColor(0.76f, 0.15f, seedHue),
    accentContainer = oklchToColor(0.34f, 0.07f, seedHue),
    danger = oklchToColor(0.70f, 0.19f, 25f),
)

val LocalOklchColors = staticCompositionLocalOf { darkOklchPalette() }

@Composable
fun PsTouchTheme(
    seedHue: Float = 265f,
    content: @Composable () -> Unit,
) {
    val palette = darkOklchPalette(seedHue)
    androidx.compose.runtime.CompositionLocalProvider(
        LocalOklchColors provides palette,
        content = content,
    )
}
