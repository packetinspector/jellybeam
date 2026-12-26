package tv.jellybeam.ui.cards

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import tv.jellybeam.i18n.rememberUiStrings
import uniffi.jellybeam_core.Card
import uniffi.jellybeam_core.ImageKind
import uniffi.jellybeam_core.ResumeArt

/**
 * A Continue Watching / Next Up tile (docs/07 §1): every card is uniform 16:9 at [rowHeight],
 * using [CardFormatting.resumeArtSource]'s chain for [art] rather than a movie's 2:3 poster. Per
 * §7, the remaining-time/virtual-status pill lives on the art ([TimingPill]); below it sits a
 * fixed 2-line title plus one
 * series/season line. No `rowDim` param (§0.4): the ring alone carries focus.
 */
@Composable
fun ResumeCard(
    card: Card,
    isFocused: Boolean,
    rowHeight: Dp,
    imageUrl: (itemId: String, kind: ImageKind, tag: String) -> String?,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    art: ResumeArt = ResumeArt.EPISODE,
) {
    val isEpisode = card.itemType == "Episode"
    val width = rowHeight * (16f / 9f)
    // Computed inline, not remembered: a refreshed Card with the same id must recompute
    // rather than show the first composition's stale value (docs/07-home-browse-behavior.md §1).
    val artSource = CardFormatting.resumeArtSource(card, art)
    val progress = CardFormatting.watchProgress(card)
    val indicator = CardFormatting.watchIndicator(card, progress)
    val strings = rememberUiStrings()
    val timingLabel = CardFormatting.resumeTimingLabel(strings, card)
    val seriesSeasonLine = CardFormatting.resumeSeriesSeasonLine(strings, card)
    val title = if (isEpisode) CardFormatting.episodeTitle(strings, card.name, card.indexNumber) else card.name

    Column(
        modifier = modifier.clickable(onClick = onClick),
        verticalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        ArtBox(width = width, height = rowHeight, isFocused = isFocused) {
            CardArtImage(
                source = artSource,
                imageUrl = imageUrl,
                itemName = card.name,
                contentAlpha = if (card.isVirtual) 0.4f else 1f,
                blurhash = card.blurhash,
                modifier = Modifier.fillMaxSize(),
                aspect = WIDE_ART_ASPECT,
            )
            timingLabel?.let { TimingPill(it) }
            progress?.let { WatchProgressBar(it) }
            WatchBadge(indicator)
        }
        PosterTitleBlock(width = width, title = title, meta = seriesSeasonLine, isFocused = isFocused, metaSize = 11.5.sp)
    }
}
