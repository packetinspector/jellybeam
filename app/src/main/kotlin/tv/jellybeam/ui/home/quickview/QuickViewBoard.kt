package tv.jellybeam.ui.home.quickview

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipRect
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.drawText
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import tv.jellybeam.i18n.UiStrings
import tv.jellybeam.JellybeamTheme
import tv.jellybeam.LocalAccent
import tv.jellybeam.R
import tv.jellybeam.i18n.uppercaseUi
import tv.jellybeam.ui.cards.CardFormatting
import tv.jellybeam.ui.common.Glyph
import tv.jellybeam.ui.cards.PreloadOnDwell
import tv.jellybeam.ui.common.PlayGlyph
import tv.jellybeam.ui.common.QueueGlyph
import tv.jellybeam.ui.common.QvLabel
import tv.jellybeam.ui.common.QvText
import tv.jellybeam.ui.common.ReplayGlyph
import tv.jellybeam.ui.common.ShuffleGlyph
import tv.jellybeam.ui.common.archivo
import tv.jellybeam.ui.common.mono
import tv.jellybeam.ui.common.px
import tv.jellybeam.ui.common.pxSp
import tv.jellybeam.ui.music.NextGlyph
import uniffi.jellybeam_core.BoardRow
import uniffi.jellybeam_core.Card
import uniffi.jellybeam_core.EpisodeMap
import uniffi.jellybeam_core.RowAction
import uniffi.jellybeam_core.RowButton
import uniffi.jellybeam_core.RowKind
import uniffi.jellybeam_core.SeasonMap
import uniffi.jellybeam_core.SeasonSegment
import tv.jellybeam.ui.focus.bringIntoViewAtLeast
import tv.jellybeam.ui.focus.bringZoneIntoView
import tv.jellybeam.ui.nav.OwnDrawerLeft

@Composable
internal fun BoardZone(env: QvEnv) {
    val home = env.home
    Column(modifier = Modifier.padding(top = 18.px).bringZoneIntoView()) {
        Row(horizontalArrangement = Arrangement.spacedBy(24.px), verticalAlignment = Alignment.Bottom) {
            QvText(stringResource(R.string.quickview_in_progress), archivo(34, JellybeamTheme.Panna, FontWeight.Bold))
            QvLabel(stringResource(R.string.quickview_in_progress_caption).uppercaseUi(), mono(18, JellybeamTheme.Grigio), Modifier.padding(bottom = 4.px))
        }
        Spacer(Modifier.height(24.px))
        if (home.board.isEmpty() && home.caughtUp.isEmpty()) {
            QvText(stringResource(R.string.quickview_empty_board), archivo(24, JellybeamTheme.Panna2))
        } else {
            Column(verticalArrangement = Arrangement.spacedBy(6.px)) {
                home.board.forEach { row -> key(row.key) { BoardRowItem(row, env) } }
            }
        }
        if (home.caughtUp.isNotEmpty()) CaughtUpLine(home.caughtUp)
    }
}

/** docs/32 §1.2: not focusable; the shows are reachable from the libraries. */
@Composable
private fun CaughtUpLine(names: List<String>) {
    Column(Modifier.padding(top = 6.px)) {
        Box(Modifier.fillMaxWidth().height(1.dp).background(JellybeamTheme.Hairline))
        Row(
            modifier = Modifier.fillMaxWidth().height(56.px).padding(start = 12.px),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(20.px),
        ) {
            QvLabel(stringResource(R.string.quickview_caught_up).uppercaseUi(), mono(18, JellybeamTheme.Grigio))
            QvText(names.joinToString(" · "), archivo(24, JellybeamTheme.Panna2))
        }
    }
}

/** docs/32 §1.2: one focus target per row, open or closed; the open row's focused button is its own state. */
@Composable
private fun BoardRowItem(row: BoardRow, env: QvEnv) {
    val key = rowKey(row.key)
    val open by remember(env.ui, key) { derivedStateOf { env.ui.openRow == key } }
    val focused by env.rememberFocused(key)
    // docs/32 §1.10: opening the row, or a new episode or kind on it, starts at the first button.
    var button by remember(row.item.id, row.kind, open) { mutableIntStateOf(0) }
    val caret = if (button < row.buttons.size) button else 0
    // docs/18 §3: resting on a button that plays negotiates ahead of the press, as Classic's cards do.
    val playId = if (focused) row.buttons.getOrNull(caret)?.action?.let(row::itemOf)?.id else null
    if (playId != null) {
        DisposableEffect(playId) {
            PreloadOnDwell.default.onPlayableFocused(playId)
            onDispose { PreloadOnDwell.default.onCardUnfocused(playId) }
        }
    }
    OwnDrawerLeft(focused && caret > 0)
    BackHandler(enabled = env.backEnabled && focused && caret > 0) { button = 0 }
    val frameHeight = with(LocalDensity.current) { frameOf(row.kind).height.px.toPx() }
    Box(
        Modifier
            .fillMaxWidth()
            // docs/32 §1.10: focus asks for the open frame's height up front, so a move scrolls once, not again on growth.
            .bringIntoViewAtLeast(frameHeight)
            .onKeyEvent { event ->
                event.type == KeyEventType.KeyDown && when (event.key) {
                    Key.DirectionRight -> true.also { button = minOf(caret + 1, row.buttons.lastIndex).coerceAtLeast(0) }
                    Key.DirectionLeft -> (caret > 0).also { if (it) button = caret - 1 }
                    else -> false
                }
            }
            .qvTarget(env, key) {
                val action = row.buttons.getOrNull(caret)?.action ?: return@qvTarget
                // docs/32 §1.3: after a play button focus returns to the first; Details keeps its place for Detail's return.
                if (action !is RowAction.Details) button = 0
                env.actions.runButton(row, action)
            },
    ) {
        if (open) OpenRowPanel(row, caret, focused, env) else ClosedRowLine(row, env)
    }
}

/** docs/32 §1.3: what a row's button does; Random episode goes through Shuffle's core function. */
private fun QuickViewActions.runButton(row: BoardRow, action: RowAction) = when (action) {
    RowAction.Resume -> onPlay(row.item.id, false)
    RowAction.FromStart -> onPlay(row.item.id, true)
    is RowAction.Play -> onPlay(action.item.id, false)
    is RowAction.RandomEpisode -> onRandomEpisode(action.seriesId)
    is RowAction.Details -> onOpenDetail(action.card)
}

/** docs/32 §1.2: a closed row, 96 px tall; its map marks the episode the first button plays (designer review S8). */
@Composable
private fun ClosedRowLine(row: BoardRow, env: QvEnv) {
    val strings = env.strings
    Row(
        modifier = Modifier.fillMaxWidth().height(96.px).padding(start = 12.px, end = 28.px),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(32.px),
    ) {
        RowThumb(row, env)
        Column(Modifier.width(500.px), verticalArrangement = Arrangement.spacedBy(4.px)) {
            QvText(row.item.titleOf(row), archivo(28, JellybeamTheme.Panna, FontWeight.SemiBold))
            QvText(
                QuickViewFormatting.closedLine(strings, row.kind, row.item, env.time),
                archivo(23, JellybeamTheme.Panna2),
            )
        }
        Column(Modifier.width(380.px), verticalArrangement = Arrangement.spacedBy(10.px)) {
            EpisodeMapBar(row.map, barHeight = 10.px, caretTick = null, markTick = row.episodeTick(row.buttons.firstOrNull()), caretRoom = false, modifier = Modifier.fillMaxWidth())
            QvLabel(mapCaption(env, row, row.item.indexNumber), mono(16, JellybeamTheme.Grigio))
        }
        QvText(QuickViewFormatting.factLine(strings, row.fact, row.item).orEmpty(), archivo(24, JellybeamTheme.Panna2), Modifier.weight(1f))
        QvLabel(
            QuickViewFormatting.whenLabel(strings, row.lastPlayedDate, env.time).orEmpty(),
            mono(18, JellybeamTheme.Grigio).copy(textAlign = TextAlign.End),
            // docs/32 §1.2: at least 150 px; a longer label ("IL Y A 6 JOURS") takes its room from the fact line, never the edge.
            Modifier.widthIn(min = 150.px),
        )
    }
}

/**
 * docs/32 §1.2 (F1 wide): the focused row, opened in place on PANEL with a HAIRLINE outline in its kind's fixed [OpenFrame]:
 * a show keeps one 357 px frame for its season map, a movie shrinks to its content; positions are px in the content box.
 */
@Composable
private fun OpenRowPanel(row: BoardRow, button: Int, focused: Boolean, env: QvEnv) {
    val strings = env.strings
    val panel = RoundedCornerShape(14.px)
    val caret = row.buttons.getOrNull(button)
    val frame = frameOf(row.kind)
    Box(
        Modifier
            .fillMaxWidth()
            .height(frame.height.px)
            .background(JellybeamTheme.SurfacePanel, panel)
            .border(2.px, JellybeamTheme.Hairline, panel)
            .padding(start = 12.px, end = 28.px),
    ) {
        RowPoster(row, env, frame.posterWidth, Modifier.offset(0.px, FRAME_MARGIN.px))
        Column(Modifier.offset(frame.titleX.px, frame.titleY.px).width((MAP_X - frame.titleX - 32).px), verticalArrangement = Arrangement.spacedBy(2.px)) {
            QvText(row.item.titleOf(row), archivo(32, JellybeamTheme.Panna, FontWeight.Bold).copy(lineHeight = 40.pxSp))
            CardFormatting.withVersions(strings, QuickViewFormatting.factLine(strings, row.fact, row.item), row.item)?.let { QvText(it, archivo(24, JellybeamTheme.Panna2).copy(lineHeight = 30.pxSp)) }
        }
        row.seasonMap?.let { SeasonMapBlock(it, strings) }
        Column(Modifier.offset(MAP_X.px, (frame.stripTop - CARET_AREA).px).width(STRIP_WIDTH.px), verticalArrangement = Arrangement.spacedBy(8.px)) {
            EpisodeMapBar(row.map, barHeight = 22.px, caretTick = row.episodeTick(caret), markTick = null, caretRoom = true, modifier = Modifier.fillMaxWidth())
            val episode = caret?.action?.let(row::itemOf)?.indexNumber ?: row.item.indexNumber
            QvText(mapCaption(env, row, episode, toWatch = true), mono(24, JellybeamTheme.Panna2).copy(lineHeight = 28.pxSp), Modifier.fillMaxWidth())
        }
        Row(Modifier.offset((frame.titleX - 12).px, frame.buttonsY.px), horizontalArrangement = Arrangement.spacedBy(16.px), verticalAlignment = Alignment.CenterVertically) {
            row.buttons.forEachIndexed { j, b ->
                val label = QuickViewFormatting.buttonLabel(strings, row, j, env.time)
                val iconOnly = QuickViewFormatting.iconOnly(b.action)
                QvPill(
                    label = if (iconOnly) "" else label,
                    focused = focused && j == button,
                    modifier = if (iconOnly) Modifier.semantics { contentDescription = label } else Modifier,
                    primary = j == 0,
                    glyph = glyphFor(b.action, j),
                    padHorizontalPx = if (iconOnly) 14 else 24,
                )
            }
        }
        QvLabel(
            QuickViewFormatting.whenLabel(strings, row.lastPlayedDate, env.time).orEmpty(),
            mono(20, JellybeamTheme.Grigio).copy(textAlign = TextAlign.End),
            Modifier.align(Alignment.TopEnd).offset(0.px, (frame.buttonsY + 16).px),
        )
    }
}

/**
 * docs/32 §1.2: one open-row kind's geometry in px. The poster fills the frame's height less [FRAME_MARGIN] top and
 * bottom at 2:3; the strip's bar starts at [stripTop]; its caption ends at least 18 px above the buttons so a focus
 * ring (12 px outset) never touches it.
 */
private class OpenFrame(val height: Int, val titleX: Int, val titleY: Int, val stripTop: Int, val buttonsY: Int) {
    val posterWidth get() = (height - 2 * FRAME_MARGIN) * 2 / 3
}

private fun frameOf(kind: RowKind) = if (kind == RowKind.MOVIE) MOVIE_FRAME else SHOW_FRAME

/** Designer review M1: every open-row button carries a mark; a later episode skips forward, Details lists. */
private fun glyphFor(action: RowAction, index: Int): Glyph = when (action) {
    RowAction.Resume -> PlayGlyph
    RowAction.FromStart -> ReplayGlyph
    is RowAction.Play -> if (index == 0) PlayGlyph else NextGlyph
    is RowAction.RandomEpisode -> ShuffleGlyph
    is RowAction.Details -> QueueGlyph
}

/** The episode or movie [action] plays: Resume and Restart play the row's own item. */
internal fun BoardRow.itemOf(action: RowAction): Card? = when (action) {
    RowAction.Resume, RowAction.FromStart -> item
    is RowAction.Play -> action.item
    is RowAction.RandomEpisode, is RowAction.Details -> null
}

/** A series row is titled by its series; a movie by itself. */
private fun Card.titleOf(row: BoardRow): String =
    if (row.kind == RowKind.MOVIE) name else seriesName?.takeIf { it.isNotBlank() } ?: name

private fun mapCaption(env: QvEnv, row: BoardRow, episode: Int?, toWatch: Boolean = false): String =
    if (row.map.season == null) {
        QuickViewFormatting.movieMapLabel(env.strings, row.item.positionTicks, row.item.runtimeTicks)
    } else {
        QuickViewFormatting.mapLabel(env.strings, row.map, episode, toWatch)
    }

/** docs/32 §1.2: the open row's 2:3 poster (the series poster for an episode); the episode's blurhash would mismatch. */
@Composable
private fun RowPoster(row: BoardRow, env: QvEnv, widthPx: Int, modifier: Modifier = Modifier) {
    QvArt(
        source = CardFormatting.posterArtSource(row.item),
        name = row.item.titleOf(row),
        blurhash = row.item.blurhash.takeIf { row.kind == RowKind.MOVIE },
        widthPx = widthPx,
        imageUrl = env.imageUrl,
        modifier = modifier.width(widthPx.px).height((widthPx * 3 / 2).px).clip(RoundedCornerShape(6.px)),
        titleWhenEmpty = true,
    )
}

/** docs/32 §1.2: the closed row's 128x72 resume art, badged for a movie. */
@Composable
private fun RowThumb(row: BoardRow, env: QvEnv) {
    val widthPx = 128
    val shape = RoundedCornerShape(4.px)
    Box(Modifier.width(widthPx.px).height(72.px)) {
        QvArt(
            source = CardFormatting.resumeArtSource(row.item, env.resumeArt),
            name = row.item.name,
            blurhash = row.item.blurhash,
            widthPx = widthPx,
            imageUrl = env.imageUrl,
            modifier = Modifier.fillMaxSize().clip(shape),
            titleWhenEmpty = false,
        )
        if (row.kind == RowKind.MOVIE) {
            QvLabel(
                stringResource(R.string.quickview_movie).uppercaseUi(),
                mono(13, JellybeamTheme.Panna),
                Modifier
                    .align(Alignment.BottomStart)
                    .padding(6.px)
                    .background(JellybeamTheme.Notte, RoundedCornerShape(3.px))
                    .padding(horizontal = 6.px, vertical = 2.px),
            )
        }
    }
}

/**
 * docs/32 §1.4: this season's ticks as one canvas, the caret above the tick the focused button plays, or on a
 * closed row a 2 px PANNA outline on the tick its first button plays.
 */
@Composable
private fun EpisodeMapBar(map: EpisodeMap, barHeight: Dp, caretTick: Int?, markTick: Int?, caretRoom: Boolean, modifier: Modifier = Modifier) {
    val accent = LocalAccent.current.accentInk
    // The open row keeps the caret's room on every button, so moving to Random or Details doesn't shift the panel.
    val caretArea = if (caretRoom) CARET_AREA.px else 0.dp
    Canvas(modifier.height(caretArea + barHeight)) {
        val ticks = map.ticks
        if (ticks.isEmpty()) return@Canvas
        // docs/32 §1.4: the open row's ticks part by 6 px up to twelve, 4 px above; the closed row's by 4, or 2 past thirty.
        val gap = when {
            caretRoom -> if (ticks.size <= 12) 6.px else 4.px
            else -> if (ticks.size > 30) 2.px else 4.px
        }.toPx()
        val width = (size.width - gap * (ticks.size - 1)) / ticks.size
        val top = caretArea.toPx()
        val height = barHeight.toPx()
        val radius = CornerRadius(1.dp.toPx())
        val trackSize = Size(width, height)
        ticks.forEachIndexed { i, tick ->
            val x = i * (width + gap)
            val progress = tick.progress
            when {
                progress != null -> {
                    drawRoundRect(JellybeamTheme.SeasonSomeFilled, Offset(x, top), trackSize, radius)
                    clipRect(x, top, x + width * progress.coerceIn(0f, 1f), top + height) {
                        drawRoundRect(accent, Offset(x, top), trackSize, radius)
                    }
                }
                tick.hollow -> {
                    val stroke = 2.px.toPx()
                    drawRoundRect(
                        JellybeamTheme.Panna2,
                        Offset(x + stroke / 2, top + stroke / 2),
                        Size(width - stroke, height - stroke),
                        radius,
                        style = Stroke(stroke),
                    )
                }
                else -> {
                    drawRoundRect(JellybeamTheme.SeasonSomeFilled, Offset(x, top), trackSize, radius)
                    // docs/brand.md: a part-filled bin is two rectangles, never a gradient.
                    if (tick.played > 0f) {
                        clipRect(x, top, x + width * tick.played.coerceIn(0f, 1f), top + height) {
                            drawRoundRect(JellybeamTheme.Panna2, Offset(x, top), trackSize, radius)
                        }
                    }
                }
            }
        }
        if (markTick != null && markTick in ticks.indices) {
            val stroke = 2.px.toPx()
            drawRoundRect(
                JellybeamTheme.Panna,
                Offset(markTick * (width + gap) - stroke / 2, top - stroke / 2),
                Size(width + stroke, height + stroke),
                radius,
                style = Stroke(stroke),
            )
        }
        if (caretTick != null && caretTick in ticks.indices) {
            val cx = caretTick * (width + gap) + width / 2
            // docs/32 §1.4: a 22 x 12 px caret whose top sits 17 px above the strip.
            val halfWidth = 11.px.toPx()
            val baseY = top - CARET_AREA.px.toPx()
            val tipY = baseY + 12.px.toPx()
            val path = Path().apply {
                moveTo(cx - halfWidth, baseY)
                lineTo(cx + halfWidth, baseY)
                lineTo(cx, tipY)
                close()
            }
            drawPath(path, accent)
        }
    }
}

/**
 * docs/32 §1.4: the score at the strip's left edge, then up to twelve season columns (height by episode count, fill by
 * share watched, the row's season ringed in the accent) and the counts line under them; one season shows the score alone.
 */
@Composable
private fun SeasonMapBlock(map: SeasonMap, strings: UiStrings) {
    val accent = LocalAccent.current.accentInk
    val measurer = rememberTextMeasurer()
    val current = map.columns.indexOfFirst { it.current }
    val counts = remember(map, accent, measurer) {
        val style = archivo(24, JellybeamTheme.Panna2)
        listOf(
            QuickViewFormatting.seasonsEarlier(strings, map)?.let { measurer.measure(it, style) },
            map.columns.getOrNull(current)?.let { measurer.measure(strings.get(R.string.quickview_season_label, it.number), archivo(24, accent, FontWeight.Bold)) },
            QuickViewFormatting.seasonsMore(strings, map)?.let { measurer.measure(it, style) },
        )
    }
    Column(Modifier.offset(MAP_X.px, 24.px).width((COLUMNS_X - MAP_X).px), verticalArrangement = Arrangement.spacedBy(10.px)) {
        QvText(
            QuickViewFormatting.scorePercent(map),
            archivo(58, JellybeamTheme.Panna, FontWeight.ExtraBold).copy(letterSpacing = (-0.03).em, lineHeight = 52.pxSp),
        )
        QvText(QuickViewFormatting.scoreEpisodes(strings, map), mono(20, JellybeamTheme.Panna2).copy(lineHeight = 21.pxSp), maxLines = 2)
    }
    if (current < 0) return
    SeasonColumns(map.columns, map.longestSeason, accent, Modifier.offset(COLUMNS_X.px, 22.px).width(COLUMNS_WIDTH.px).height(100.px))
    Canvas(Modifier.offset(0.px, 140.px).width((COLUMNS_X + COLUMNS_WIDTH).px).height(32.px)) {
        val (earlier, label, more) = counts
        val pitch = slotWidth(COLUMNS_WIDTH.px.toPx(), COLUMN_GAP.px.toPx()) + COLUMN_GAP.px.toPx()
        val baseline = 24.px.toPx()
        val labelX = COLUMNS_X.px.toPx() + current * pitch
        label?.let { drawText(it, topLeft = Offset(labelX, baseline - it.firstBaseline)) }
        earlier?.let { drawText(it, topLeft = Offset(labelX - 20.px.toPx() - it.size.width, baseline - it.firstBaseline)) }
        more?.let {
            val lastRight = COLUMNS_X.px.toPx() + map.columns.size * pitch - COLUMN_GAP.px.toPx()
            val x = maxOf(lastRight - it.size.width, labelX + MORE_CLEARANCE.px.toPx())
            // A short window's late season would push it past the row's edge; its few seasons are on screen anyway.
            if (x + it.size.width <= size.width) drawText(it, topLeft = Offset(x, baseline - it.firstBaseline))
        }
    }
}

/** docs/32 §1.4: twelve bottom-aligned slots, left-aligned when fewer; no text on a column. */
@Composable
private fun SeasonColumns(columns: List<SeasonSegment>, longest: UInt, accent: Color, modifier: Modifier) {
    Canvas(modifier) {
        val gap = COLUMN_GAP.px.toPx()
        val slot = slotWidth(size.width, gap)
        val tallest = longest.coerceAtLeast(1u).toFloat()
        val floor = 30.px.toPx()
        val radius = CornerRadius(3.px.toPx())
        columns.forEachIndexed { i, season ->
            val x = i * (slot + gap)
            val height = (size.height * season.episodes.toFloat() / tallest).coerceIn(floor, size.height)
            val top = size.height - height
            val column = Size(slot, height)
            drawRoundRect(JellybeamTheme.SeasonSomeFilled, Offset(x, top), column, radius)
            val share = if (season.episodes == 0u) 0f else season.played.toFloat() / season.episodes.toFloat()
            if (share > 0f) {
                clipRect(x, size.height - height * share.coerceAtMost(1f), x + slot, size.height) {
                    drawRoundRect(JellybeamTheme.Panna2, Offset(x, top), column, radius)
                }
            }
            if (season.current) {
                val stroke = 3.px.toPx()
                drawRoundRect(
                    accent,
                    Offset(x - stroke / 2, top - stroke / 2),
                    Size(slot + stroke, height + stroke),
                    CornerRadius(radius.x + stroke / 2),
                    style = Stroke(stroke),
                )
            }
        }
    }
}

/** docs/32 §1.4: one of the twelve season slots across [width]. */
private fun slotWidth(width: Float, gap: Float) = (width - gap * (SEASON_SLOTS - 1)) / SEASON_SLOTS

// docs/32 §1.2/§1.4: the open row's F1 geometry in px; the core's window holds as many seasons as there are slots.
private const val FRAME_MARGIN = 24
private val SHOW_FRAME = OpenFrame(height = 357, titleX = 238, titleY = 100, stripTop = 196, buttonsY = 272)
private val MOVIE_FRAME = OpenFrame(height = 240, titleX = 160, titleY = 24, stripTop = 33, buttonsY = 156)
private const val MAP_X = 910
private const val COLUMNS_X = 1090
private const val STRIP_WIDTH = 810
private const val CARET_AREA = 17
private const val MORE_CLEARANCE = 300
private const val SEASON_SLOTS = 12
private const val COLUMNS_WIDTH = 628
private const val COLUMN_GAP = 8

/** docs/32 §1.4: the caret and the next-episode outline mark an episode; a movie's one bar takes neither. */
private fun BoardRow.episodeTick(button: RowButton?): Int? =
    if (kind == RowKind.MOVIE) null else button?.tick?.toInt()
