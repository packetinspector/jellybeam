package tv.jellybeam.ui.home.quickview

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import tv.jellybeam.JellybeamTheme
import tv.jellybeam.ui.cards.ArtSource
import tv.jellybeam.ui.cards.CardArtImage
import tv.jellybeam.ui.cards.CardFormatting
import tv.jellybeam.ui.common.Glyph
import tv.jellybeam.ui.common.Pill
import tv.jellybeam.ui.common.PillMetrics
import tv.jellybeam.ui.common.QvText
import tv.jellybeam.ui.common.archivo
import tv.jellybeam.ui.common.px
import tv.jellybeam.ui.common.pxSp
import uniffi.jellybeam_core.ImageKind

/**
 * The shared pill at QuickView's 56 px height, sized in drawn px: every button, chip and top-bar item. [textPx]
 * sizes the label, the glyph is four px larger, and [trailing] is a 16 px mono label (designer review S10). An empty
 * [label] drops the glyph's gap, so the glyph sits centred.
 */
@Composable
internal fun QvPill(
    label: String,
    focused: Boolean,
    modifier: Modifier = Modifier,
    primary: Boolean = false,
    glyph: Glyph? = null,
    detail: String? = null,
    trailing: String? = null,
    dim: Boolean = false,
    textPx: Int = 24,
    padHorizontalPx: Int = 24,
    weight: FontWeight = FontWeight.SemiBold,
    borderDp: Dp = 1.dp,
    maxWidth: Dp = Dp.Unspecified,
) {
    val metrics = PillMetrics(
        height = 56.px,
        padding = padHorizontalPx.px,
        gap = 10.px,
        glyph = (textPx + 4).px,
        text = textPx.pxSp,
        trailing = 16.pxSp,
        border = borderDp,
    )
    Pill(
        label = label,
        focused = focused,
        metrics = metrics,
        modifier = modifier,
        primary = primary,
        dim = dim,
        glyph = glyph,
        weight = if (primary || focused) FontWeight.Bold else weight,
        detail = detail,
        trailing = trailing,
        maxWidth = maxWidth,
    )
}

/** docs/32: one no-art tile everywhere: SURFACE with a HAIRLINE outline (designer review B16). */
@Composable
internal fun QvEmptyTile(modifier: Modifier = Modifier, content: @Composable () -> Unit = {}) {
    Box(
        modifier = modifier
            .background(JellybeamTheme.Surface, RoundedCornerShape(4.px))
            .border(1.dp, JellybeamTheme.Hairline, RoundedCornerShape(4.px)),
        contentAlignment = Alignment.BottomStart,
    ) { content() }
}

/** Art through the shared Coil path, or the empty tile, with the title for a poster. */
@Composable
internal fun QvArt(
    source: ArtSource,
    name: String,
    blurhash: String?,
    widthPx: Int,
    imageUrl: (itemId: String, kind: ImageKind, tag: String, width: UInt) -> String?,
    modifier: Modifier = Modifier,
    titleWhenEmpty: Boolean,
) {
    if (source == ArtSource.None) {
        QvEmptyTile(modifier) {
            if (titleWhenEmpty) {
                QvText(name, archivo(22, JellybeamTheme.Panna2, FontWeight.SemiBold), Modifier.padding(14.px), maxLines = 4)
            }
        }
        return
    }
    val density = LocalDensity.current
    val width = remember(widthPx, density) { CardFormatting.bucketedImageWidth(with(density) { widthPx.px.roundToPx() }) }
    val url = remember(width, imageUrl) { { id: String, kind: ImageKind, tag: String -> imageUrl(id, kind, tag, width) } }
    CardArtImage(source = source, imageUrl = url, itemName = name, contentAlpha = 1f, blurhash = blurhash, modifier = modifier)
}
