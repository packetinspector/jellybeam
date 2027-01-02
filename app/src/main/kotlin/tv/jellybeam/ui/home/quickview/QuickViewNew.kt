package tv.jellybeam.ui.home.quickview

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusDirection
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import kotlin.math.max
import tv.jellybeam.JellybeamTheme
import tv.jellybeam.R
import tv.jellybeam.i18n.uppercaseUi
import tv.jellybeam.ui.cards.ArtBox
import tv.jellybeam.ui.cards.CardFormatting
import tv.jellybeam.ui.common.ChevronGlyph
import tv.jellybeam.ui.common.GlyphIcon
import uniffi.jellybeam_core.NewGroup
import uniffi.jellybeam_core.NewKind
import uniffi.jellybeam_core.QuickList
import tv.jellybeam.ui.common.QvLabel
import tv.jellybeam.ui.common.QvText
import tv.jellybeam.ui.common.archivo
import tv.jellybeam.ui.common.mono
import tv.jellybeam.ui.common.px
import tv.jellybeam.ui.focus.bringZoneIntoView
import tv.jellybeam.ui.focus.zoneEdge

@Composable
internal fun NewZone(env: QvEnv) {
    val home = env.home
    if (home.newMovies.cards.isEmpty() && home.newShows.cards.isEmpty()) return
    Column(modifier = Modifier.padding(top = 80.px).bringZoneIntoView(), verticalArrangement = Arrangement.spacedBy(18.px)) {
        Column(verticalArrangement = Arrangement.spacedBy(6.px)) {
            QvText(stringResource(R.string.quickview_new_title), archivo(30, JellybeamTheme.Panna, FontWeight.Bold))
            QvText(stringResource(R.string.quickview_new_caption).uppercaseUi(), mono(17, JellybeamTheme.Grigio))
        }
        BoxWithConstraints(Modifier.fillMaxWidth().padding(top = 6.px)) {
            val density = LocalDensity.current
            val cardWidth = with(density) {
                posterWidthPx(
                    availablePx = constraints.maxWidth.toFloat(),
                    groupGapPx = 48.px.toPx(),
                    cardGapPx = 20.px.toPx(),
                    movieCards = home.newMovies.cards.size + if (home.newMovies.more) 1 else 0,
                    showCards = home.newShows.cards.size + if (home.newShows.more) 1 else 0,
                    maxPx = 196.px.toPx(),
                ).toDp()
            }
            // docs/32 §1.10: Up or Down into New lands on its first card; Right stops at its last.
            Row(
                Modifier.zoneEdge(
                    env.memory,
                    enterFrom = listOf(FocusDirection.Up, FocusDirection.Down),
                    first = { home.firstNew(false) ?: home.firstNew(true) },
                    stop = listOf(FocusDirection.Right),
                ),
                horizontalArrangement = Arrangement.spacedBy(48.px),
            ) {
                NewGroupColumn(env, home.newMovies, shows = false, cardWidth)
                NewGroupColumn(env, home.newShows, shows = true, cardWidth)
            }
        }
        NewInfoLine(env)
    }
}

@Composable
private fun NewGroupColumn(env: QvEnv, group: NewGroup, shows: Boolean, cardWidth: Dp) {
    if (group.cards.isEmpty()) return
    Column(verticalArrangement = Arrangement.spacedBy(14.px)) {
        // Designer review B13: group labels are GRIGIO mono; the accent is kept for focus and state.
        QvLabel(
            stringResource(if (shows) R.string.quickview_new_shows else R.string.quickview_new_movies).uppercaseUi(),
            mono(17, JellybeamTheme.Grigio),
        )
        Row(horizontalArrangement = Arrangement.spacedBy(20.px)) {
            group.cards.forEach { card ->
                key(card.item.id) {
                    val target = newKey(shows, card.item.id)
                    val focused by env.rememberFocused(target)
                    Column(
                        Modifier.width(cardWidth).qvTarget(env, target) { env.actions.onOpenDetail(card.item) },
                        verticalArrangement = Arrangement.spacedBy(12.px),
                    ) {
                        ArtBox(width = cardWidth, height = cardWidth * 1.5f, isFocused = focused) {
                            QvArt(
                                source = CardFormatting.posterArtSource(card.item),
                                name = card.item.name,
                                blurhash = card.item.blurhash,
                                widthPx = 196,
                                imageUrl = env.imageUrl,
                                modifier = Modifier.fillMaxSize(),
                                titleWhenEmpty = true,
                            )
                        }
                        QvLabel(QuickViewFormatting.newCardMeta(env.strings, card), mono(16, JellybeamTheme.Grigio))
                    }
                }
            }
            if (group.more) {
                val target = newKey(shows, NEW_MORE)
                val focused by env.rememberFocused(target)
                Column(Modifier.width(cardWidth).qvTarget(env, target) { env.actions.onList(QuickList.All(if (shows) NewKind.SHOWS else NewKind.MOVIES)) }) {
                    ArtBox(width = cardWidth, height = cardWidth * 1.5f, isFocused = focused) {
                        QvEmptyTile(Modifier.fillMaxSize()) {
                            Column(
                                modifier = Modifier.fillMaxSize(),
                                horizontalAlignment = Alignment.CenterHorizontally,
                                verticalArrangement = Arrangement.spacedBy(6.px, Alignment.CenterVertically),
                            ) {
                                GlyphIcon(ChevronGlyph, JellybeamTheme.Panna, 48.px)
                                QvLabel(
                                    stringResource(if (shows) R.string.quickview_more_shows else R.string.quickview_more_movies).uppercaseUi(),
                                    mono(15, JellybeamTheme.Grigio),
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}

/** docs/32 §1.6: the focused card's title and facts; blank, at the same height, while focus is outside New (designer review M4). */
@Composable
private fun NewInfoLine(env: QvEnv) {
    val home = env.home
    val focused = env.ui.focused
    val card = listOf(false to home.newMovies, true to home.newShows)
        .firstNotNullOfOrNull { (shows, group) -> group.cards.firstOrNull { newKey(shows, it.item.id) == focused } }
    val moreShows = listOf(false, true).firstOrNull { newKey(it, NEW_MORE) == focused }
    val title: String
    val facts: String
    when {
        card != null -> {
            title = card.item.name
            facts = QuickViewFormatting.newInfoLine(env.strings, card, env.time)
        }
        moreShows != null -> {
            title = stringResource(if (moreShows) R.string.quickview_more_shows_title else R.string.quickview_more_movies_title)
            facts = stringResource(R.string.quickview_more_facts).uppercaseUi()
        }
        else -> {
            title = ""
            facts = ""
        }
    }
    Column {
        Box(Modifier.fillMaxWidth().height(1.dp).background(JellybeamTheme.Hairline))
        Row(
            modifier = Modifier.fillMaxWidth().height(64.px).padding(top = 8.px),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(20.px),
        ) {
            QvText(title, archivo(28, JellybeamTheme.Panna, FontWeight.Bold), Modifier.weight(1f, fill = false))
            QvLabel(facts, mono(18, JellybeamTheme.Panna2))
        }
    }
}

/** The width of one poster so both New groups fit one line: the drawn 196 px, less when 4 + More fill both. */
internal fun posterWidthPx(availablePx: Float, groupGapPx: Float, cardGapPx: Float, movieCards: Int, showCards: Int, maxPx: Float): Float {
    val total = movieCards + showCards
    if (total == 0) return maxPx
    val groups = (if (movieCards > 0) 1 else 0) + (if (showCards > 0) 1 else 0)
    val gaps = cardGapPx * (max(movieCards - 1, 0) + max(showCards - 1, 0)) + groupGapPx * (groups - 1)
    return ((availablePx - gaps) / total).coerceAtMost(maxPx)
}
