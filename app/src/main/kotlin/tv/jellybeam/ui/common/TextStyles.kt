package tv.jellybeam.ui.common

import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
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

/** docs/07 §4: the one-line row label size of Settings' pane rows. */
internal val ROW_LABEL_SIZE = 16.sp

/** Quiet secondary copy: Settings notes and the nav drawer's Now playing subline. */
internal val NOTE_SIZE = 13.sp

/** docs/07 §4: a group label above rows (Settings sections, drawer groups): Grigio caps at 12sp SemiBold, 1sp tracking. */
internal fun groupLabelStyle() = archivo(JellybeamTheme.Grigio, 12.sp, FontWeight.SemiBold, letterSpacing = 1.sp)

// The designer's canvas is 1920x1080 px and 1 dp = 2 px: a size written `.px` is the drawn px value.
internal val Int.px: Dp get() = (this / 2f).dp
internal val Int.pxSp: TextUnit get() = (this / 2f).sp

/** The house Archivo at a drawn [px] size, untracked as the designer's specs draw it. */
internal fun archivo(px: Int, color: Color, weight: FontWeight = FontWeight.Normal) =
    archivo(color, px.pxSp, weight, letterSpacing = TextUnit.Unspecified)

internal fun mono(px: Int, color: Color, weight: FontWeight = FontWeight.Normal) = monoStyle(color, px.pxSp, weight)

@Composable
internal fun QvText(text: String, style: TextStyle, modifier: Modifier = Modifier, maxLines: Int = 1) {
    BasicText(text = text, modifier = modifier, style = style, maxLines = maxLines, overflow = TextOverflow.Ellipsis)
}

/** Mono labels are written to fit their column, so they are never ellipsized (designer review S6). */
@Composable
internal fun QvLabel(text: String, style: TextStyle, modifier: Modifier = Modifier) {
    BasicText(text = text, modifier = modifier, style = style, maxLines = 1, softWrap = false, overflow = TextOverflow.Visible)
}
