package tv.jellybeam.ui.common

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import tv.jellybeam.JellybeamTheme

/** Archivo at [size], the house -0.01em tracking unless [letterSpacing] says otherwise; [weight] defaults to bold. */
internal fun archivo(color: Color, size: TextUnit, weight: FontWeight = FontWeight.Bold, letterSpacing: TextUnit = (-0.01).em) =
    TextStyle(fontFamily = JellybeamTheme.Archivo, fontWeight = weight, color = color, fontSize = size, letterSpacing = letterSpacing)

/** Martian Mono at [size], the house -0.02em tracking. */
internal fun monoStyle(color: Color, size: TextUnit, weight: FontWeight = FontWeight.Normal) =
    TextStyle(fontFamily = JellybeamTheme.MartianMono, fontWeight = weight, color = color, fontSize = size, letterSpacing = (-0.02).em)

internal fun monoStyle(color: Color, sizeSp: Int, weight: FontWeight = FontWeight.Normal) = monoStyle(color, sizeSp.sp, weight)
