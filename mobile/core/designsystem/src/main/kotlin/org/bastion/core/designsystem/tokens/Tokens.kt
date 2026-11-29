// GENERATED from design/tokens.json by tools/gen-tokens.mjs. Do not edit.
@file:Suppress("MagicNumber")

package org.bastion.core.designsystem.tokens

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp

object ColorTokens {
    val Background = Color(0xFF0B0E14)
    val Surface = Color(0xFF121620)
    val SurfaceRaised = Color(0xFF1B2130)
    val Border = Color(0xFF2A3243)
    val BorderActive = Color(0xFF3A4458)
    val TextPrimary = Color(0xFFE6E9EF)
    val TextSecondary = Color(0xFFA0A8B8)
    val TextTertiary = Color(0xFF7D879B)
    val Accent = Color(0xFFF5B23D)
    val OnAccent = Color(0xFF0B0E14)
    val Danger = Color(0xFFF87171)
    val Success = Color(0xFF4ADE80)
    val Warning = Color(0xFFFB923C)
    val Inactive = Color(0xFF5B6478)
}

object SpacingTokens {
    val Xxs = 4.dp
    val Xs = 8.dp
    val Sm = 12.dp
    val Md = 16.dp
    val Lg = 24.dp
    val Xl = 32.dp
    val Xxl = 48.dp
}

object RadiusTokens {
    val Sm = 8.dp
    val Md = 12.dp
    val Lg = 20.dp
    val Xl = 28.dp
}

object BorderTokens {
    val Width = 1.dp
}

data class TypeToken(val size: Float, val lineHeight: Float, val weight: Int, val tracking: Float)

object TypeScaleTokens {
    val Display = TypeToken(size = 32f, lineHeight = 40f, weight = 600, tracking = -0.4f)
    val Title = TypeToken(size = 20f, lineHeight = 28f, weight = 600, tracking = -0.2f)
    val Body = TypeToken(size = 15f, lineHeight = 22f, weight = 400, tracking = 0f)
    val Label = TypeToken(size = 13f, lineHeight = 18f, weight = 500, tracking = 0.1f)
    val Caption = TypeToken(size = 12f, lineHeight = 16f, weight = 400, tracking = 0.2f)
}

object MotionTokens {
    const val FastMillis = 120
    const val StandardMillis = 160
    const val SlowMillis = 200
    val Easing = floatArrayOf(0f, 0f, 0.2f, 1f)
}

object SizeTokens {
    val TouchTargetMin = 48.dp
}

object FontTokens {
    const val SANS = "Inter"
    const val DISPLAY = "Space Grotesk"
    const val MONO = "JetBrains Mono"
}
