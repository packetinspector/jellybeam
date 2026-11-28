package tv.jellybeam.ui.common

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import tv.jellybeam.JellybeamTheme
import tv.jellybeam.LocalAccent
import tv.jellybeam.ui.cards.focusRing

/** One pill family's measurements: [text] sizes the label and detail, [trailing] the mono trailing label. */
internal data class PillMetrics(
    val height: Dp,
    val padding: Dp,
    val gap: Dp,
    val glyph: Dp,
    val text: TextUnit,
    val tracking: TextUnit = TextUnit.Unspecified,
    val trailing: TextUnit = TextUnit.Unspecified,
    val border: Dp = 1.dp,
)

internal val PILL_SHAPE = RoundedCornerShape(50)

/**
 * The pill every button, chip and action row draws: an accent fill when [focused] or [primary], else a hairline
 * outline ([selected] a SurfacePanel fill instead, never accent), with the sheen ring on focus. [action] sits inside
 * the look and outside the padding, so a click target covers the whole pill. [detail] follows [label] and is the only
 * part shortened when the pill hits [maxWidth]; an empty [label] draws no text, so no gap; [leading] replaces [glyph] (a spinner) in the same box.
 */
@Composable
internal fun Pill(
    label: String,
    focused: Boolean,
    metrics: PillMetrics,
    modifier: Modifier = Modifier,
    action: Modifier = Modifier,
    primary: Boolean = false,
    selected: Boolean = false,
    dim: Boolean = false,
    glyph: Glyph? = null,
    leading: (@Composable (ink: Color) -> Unit)? = null,
    weight: FontWeight = FontWeight.SemiBold,
    detail: String? = null,
    trailing: String? = null,
    maxWidth: Dp = Dp.Unspecified,
) {
    val accent = LocalAccent.current
    val filled = focused || primary
    val ink = when {
        filled -> accent.onAccent
        dim -> JellybeamTheme.Grigio
        else -> JellybeamTheme.Panna
    }
    val look = when {
        filled -> Modifier.background(accent.accent, PILL_SHAPE)
        selected -> Modifier.background(JellybeamTheme.SurfacePanel, PILL_SHAPE).border(metrics.border, JellybeamTheme.Hairline, PILL_SHAPE)
        else -> Modifier.border(metrics.border, JellybeamTheme.Hairline, PILL_SHAPE)
    }
    val textStyle = archivo(ink, metrics.text, weight, metrics.tracking)
    Row(
        modifier = modifier
            .height(metrics.height)
            .widthIn(max = maxWidth)
            .focusRing(focused, cornerRadius = metrics.height / 2, color = accent.accentSheen)
            .then(look)
            .then(action)
            .padding(horizontal = metrics.padding),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(metrics.gap),
    ) {
        if (leading != null) {
            Box(Modifier.size(metrics.glyph), contentAlignment = Alignment.Center) { leading(ink) }
        } else if (glyph != null) {
            GlyphIcon(glyph, ink, metrics.glyph)
        }
        if (label.isNotEmpty()) BasicText(label, style = textStyle, maxLines = 1, softWrap = false)
        if (detail != null) {
            BasicText("· $detail", style = textStyle, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f, fill = false))
        }
        if (trailing != null) {
            BasicText(
                trailing,
                style = monoStyle(if (filled) accent.onAccent else JellybeamTheme.Grigio, metrics.trailing),
                maxLines = 1,
                softWrap = false,
                overflow = TextOverflow.Visible,
            )
        }
    }
}
