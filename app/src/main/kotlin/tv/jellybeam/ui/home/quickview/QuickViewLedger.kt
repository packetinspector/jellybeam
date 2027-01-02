package tv.jellybeam.ui.home.quickview

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.focus.FocusDirection
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.drawscope.clipRect
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp
import tv.jellybeam.JellybeamTheme
import tv.jellybeam.LocalAccent
import tv.jellybeam.R
import tv.jellybeam.i18n.uppercaseUi
import tv.jellybeam.ui.cards.focusRing
import tv.jellybeam.ui.common.QvLabel
import tv.jellybeam.ui.common.QvText
import tv.jellybeam.ui.common.archivo
import tv.jellybeam.ui.common.groupedCount
import uniffi.jellybeam_core.LibrarySummary
import uniffi.jellybeam_core.QuickList
import uniffi.jellybeam_core.RuntimeBand
import tv.jellybeam.ui.common.mono
import tv.jellybeam.ui.common.px
import tv.jellybeam.ui.focus.bringZoneIntoView
import tv.jellybeam.ui.focus.zoneEdge

@Composable
internal fun LedgerZone(env: QvEnv) {
    val home = env.home
    if (home.chips.isEmpty() && !home.movieNight && home.libraries.isEmpty()) return
    // docs/32 §1.10: Down into the ledger lands on the first counted chip, else the first library.
    Column(
        modifier = Modifier
            .padding(top = 80.px)
            .bringZoneIntoView()
            .zoneEdge(env.memory, enterFrom = listOf(FocusDirection.Down), first = { home.firstChip() ?: home.firstLib() }),
        verticalArrangement = Arrangement.spacedBy(10.px),
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(bottom = 8.px),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(14.px),
        ) {
            QvText(stringResource(R.string.quickview_libraries_title), archivo(30, JellybeamTheme.Panna, FontWeight.Bold))
            Spacer(Modifier.weight(1f))
            QvLabel(stringResource(R.string.quickview_chips_caption).uppercaseUi(), mono(16, JellybeamTheme.Grigio), Modifier.padding(end = 6.px))
            // docs/32 §1.10: Up from the libraries lands on the first counted chip; Left and Right stop at the chips' ends.
            Row(
                Modifier.zoneEdge(
                    env.memory,
                    enterFrom = listOf(FocusDirection.Up),
                    first = { home.firstChip() },
                    stop = listOf(FocusDirection.Left, FocusDirection.Right),
                ),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(14.px),
            ) {
                home.chips.forEach { chip ->
                    val list = QuickList.Band(chip.band)
                    val label = stringResource(list.titleRes())
                    val count = groupedCount(chip.count.toLong())
                    if (chip.count == 0u) {
                        QvPill(label, focused = false, trailing = count, dim = true)
                    } else {
                        LedgerChip(env, chipKey(chip.band), label, trailing = count) { env.actions.onList(list) }
                    }
                }
                if (home.movieNight) MovieNightChip(env)
            }
        }
        ChipInfoLine(env)
        home.libraries.forEach { lib ->
            key(lib.view.id) { LibraryRow(env, lib) }
        }
    }
}

/** docs/32 §1.7: one focusable ledger chip. */
@Composable
private fun LedgerChip(env: QvEnv, target: String, label: String, detail: String? = null, trailing: String? = null, onClick: () -> Unit) {
    val focused by env.rememberFocused(target)
    Box(Modifier.qvTarget(env, target, onClick)) { QvPill(label, focused = focused, detail = detail, trailing = trailing) }
}

/** docs/32 §1.7: Movie night has no count; its label names the deadline OK will set, re-read each minute. */
@Composable
private fun MovieNightChip(env: QvEnv) {
    val endsBy = QuickViewFormatting.movieNightEndsBy(env.time)
    val detail = env.strings.get(R.string.quickview_chip_ends_by, env.time.timeFormat(endsBy))
    LedgerChip(env, MOVIE_NIGHT_KEY, stringResource(R.string.quickview_chip_movie_night), detail = detail) { env.actions.onMovieNight(endsBy) }
}

/** docs/32 §1.7: what the focused chip lists; blank, at the same height, while focus is elsewhere. */
@Composable
private fun ChipInfoLine(env: QvEnv) {
    val focused = env.ui.focused
    val text = when (focused) {
        chipKey(RuntimeBand.UNDER30) -> stringResource(R.string.quickview_chip_under30_info)
        chipKey(RuntimeBand.ABOUT_AN_HOUR) -> stringResource(R.string.quickview_chip_hour_info)
        MOVIE_NIGHT_KEY -> env.strings.get(R.string.quickview_chip_movie_night_info, env.time.timeFormat(QuickViewFormatting.movieNightEndsBy(env.time)))
        else -> ""
    }
    QvText(text, archivo(22, JellybeamTheme.Panna2).copy(textAlign = TextAlign.End), Modifier.fillMaxWidth().height(32.px).padding(end = 6.px))
}

/** docs/32 §1.7: one ledger row; OK opens the library as the side menu does. */
@Composable
private fun LibraryRow(env: QvEnv, lib: LibrarySummary) {
    val strings = env.strings
    val target = libKey(lib.view.id)
    val focused by env.rememberFocused(target)
    val accent = LocalAccent.current
    val shape = RoundedCornerShape(12.px)
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .height(92.px)
            .qvTarget(env, target) { env.actions.onLibrary(lib) }
            .focusRing(focused, cornerRadius = 12.px, color = accent.accentSheen)
            .then(if (focused) Modifier.background(JellybeamTheme.SurfacePanel, shape) else Modifier.drawBehind { drawLine(JellybeamTheme.Hairline, Offset.Zero, Offset(size.width, 0f), 1.dp.toPx()) })
            .padding(horizontal = 28.px),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(36.px),
    ) {
        // Designer review B13: library names are PANNA; the accent is kept for focus and state.
        QvText(lib.view.name, mono(20, JellybeamTheme.Panna), Modifier.width(220.px))
        QvLabel(
            groupedCount(lib.total.toLong()),
            mono(34, JellybeamTheme.Panna).copy(textAlign = TextAlign.End),
            Modifier.width(150.px),
        )
        Column(Modifier.width(300.px), verticalArrangement = Arrangement.spacedBy(8.px)) {
            val caption = QuickViewFormatting.libraryWatched(strings, lib)
            if (caption != null) {
                val share = if (lib.watchable == 0u) 0f else lib.watched.toFloat() / lib.watchable.toFloat()
                Canvas(Modifier.fillMaxWidth().height(8.px)) {
                    val radius = CornerRadius(1.dp.toPx())
                    drawRoundRect(JellybeamTheme.Hairline, Offset.Zero, size, radius)
                    clipRect(0f, 0f, size.width * share.coerceIn(0f, 1f), size.height) {
                        drawRoundRect(JellybeamTheme.PannaTertiary, Offset.Zero, size, radius)
                    }
                }
                QvLabel(caption, mono(15, JellybeamTheme.Grigio))
            } else {
                Spacer(Modifier.height(8.px))
                CollectionNames(lib)
            }
        }
        QvText(QuickViewFormatting.libraryFact(strings, lib), archivo(24, JellybeamTheme.Panna2), Modifier.weight(1f))
    }
}

/** docs/32 §1.7: a collections library's names, whole names only, then "…" (device finding D3). */
@Composable
private fun CollectionNames(lib: LibrarySummary) {
    val style = mono(15, JellybeamTheme.Grigio)
    val measurer = rememberTextMeasurer()
    BoxWithConstraints(Modifier.fillMaxWidth()) {
        val width = constraints.maxWidth
        val text = remember(lib, width, style, measurer) {
            QuickViewFormatting.libraryNames(lib) { candidate ->
                !measurer.measure(candidate, style, maxLines = 1, softWrap = false, constraints = Constraints(maxWidth = width)).hasVisualOverflow
            }
        }
        QvLabel(text, style)
    }
}
