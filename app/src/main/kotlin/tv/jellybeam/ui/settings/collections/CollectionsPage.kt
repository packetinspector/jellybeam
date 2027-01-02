package tv.jellybeam.ui.settings.collections

import android.widget.Toast
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.focusable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.zIndex
import androidx.lifecycle.viewmodel.compose.viewModel
import kotlin.math.roundToInt
import kotlinx.coroutines.delay
import tv.jellybeam.AppGraph
import tv.jellybeam.JellybeamTheme
import tv.jellybeam.LocalAccent
import tv.jellybeam.R
import tv.jellybeam.i18n.uppercaseUi
import tv.jellybeam.ui.cards.CardArtImage
import tv.jellybeam.ui.cards.CardFormatting
import tv.jellybeam.ui.cards.focusRing
import tv.jellybeam.ui.common.GlyphIcon
import tv.jellybeam.ui.common.Pill
import tv.jellybeam.ui.common.PillMetrics
import tv.jellybeam.ui.common.QvLabel
import tv.jellybeam.ui.common.QvText
import tv.jellybeam.ui.common.archivo
import tv.jellybeam.ui.common.groupLabelStyle
import tv.jellybeam.ui.common.mono
import tv.jellybeam.ui.common.px
import tv.jellybeam.ui.common.pxSp
import tv.jellybeam.ui.common.strokePathGlyph
import tv.jellybeam.ui.focus.chooserScrollBy
import tv.jellybeam.ui.focus.focusKey
import tv.jellybeam.ui.music.MoveGlyph
import tv.jellybeam.ui.nav.OwnDrawerLeft
import tv.jellybeam.ui.settings.LocalSettingsFocusMemory
import tv.jellybeam.ui.settings.RowCard
import uniffi.jellybeam_core.Card
import uniffi.jellybeam_core.ImageKind
import uniffi.jellybeam_core.PickableCollection
import uniffi.jellybeam_core.ShelfSource

/** docs/15 §5: the page is one focus target, and the Settings row that opens it takes focus back by key. */
internal const val COLLECTIONS_PAGE_KEY = "home/collections_page"
internal const val COLLECTION_ROWS_KEY = "home/collection_rows"

private val PAGE_KEYS = setOf(
    Key.DirectionUp, Key.DirectionDown, Key.DirectionLeft, Key.DirectionRight, Key.DirectionCenter, Key.Enter, Key.NumPadEnter,
)
private const val LETTER_MS = 700L
private val RING_ROOM = 6.dp

/** Room above and below a lifted row for its carets. */
private val CARET_ROOM = 14.dp
private val TICK_SHAPE = RoundedCornerShape(10.px)
private val ROW_RADIUS = 18.px
private val PILL_METRICS = PillMetrics(height = 38.px, padding = 16.px, gap = 8.px, glyph = 20.px, text = 19.pxSp)
private val LockGlyph = strokePathGlyph("M7 11V8a5 5 0 0 1 10 0v3M6 11h12v9H6z")
private val CrossGlyph = strokePathGlyph("M6 6L18 18M18 6L6 18")

/** docs/07 §1: choosing and ordering Home's collection rows; the view model owns every rule, this draws it and carries out its effects. */
@Composable
internal fun CollectionsPage(
    onOpenRail: () -> Unit,
    onLeave: () -> Unit,
    viewModel: CollectionsPageViewModel = viewModel { CollectionsPageViewModel(AppGraph.gateway, AppGraph.settingsStore) },
) {
    val latest by viewModel.state.collectAsState()
    // The view model outlives the page, so its last visit is never drawn before this open has reset it.
    var opened by remember { mutableStateOf(false) }
    LaunchedEffect(viewModel) {
        viewModel.open()
        opened = true
    }
    val state = if (opened) latest else CollectionsPageState()
    var focused by remember { mutableStateOf(false) }
    LaunchedEffect(state.jump, state.leftIndex) {
        if (state.jump != null) {
            delay(LETTER_MS)
            viewModel.letterShown()
        }
    }
    val context = LocalContext.current
    val noneChosen = stringResource(R.string.collections_page_none_chosen)
    val removedTemplate = stringResource(R.string.collections_page_removed)
    fun press(key: Key, repeatCount: Int) {
        when (val effect = viewModel.press(key, repeatCount)) {
            CollectionsEffect.OpenRail -> onOpenRail()
            CollectionsEffect.LeavePage -> onLeave()
            CollectionsEffect.ToastNoneChosen -> Toast.makeText(context, noneChosen, Toast.LENGTH_SHORT).show()
            is CollectionsEffect.Removed -> Toast.makeText(context, removedTemplate.format(effect.name), Toast.LENGTH_SHORT).show()
            null -> Unit
        }
    }
    OwnDrawerLeft(focused)
    BackHandler(enabled = focused) { press(Key.Back, 0) }
    val memory = LocalSettingsFocusMemory.current
    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(top = 74.px)
            .let { if (memory != null) it.focusKey(memory, COLLECTIONS_PAGE_KEY) else it }
            .onFocusChanged { focused = it.isFocused }
            .onPreviewKeyEvent { event ->
                if (event.key !in PAGE_KEYS) return@onPreviewKeyEvent false
                if (event.type == KeyEventType.KeyDown) press(event.key, event.nativeKeyEvent.repeatCount)
                true
            }
            .focusable(),
    ) {
        QvLabel("${stringResource(R.string.settings_section_home).uppercaseUi()} ›", mono(22, JellybeamTheme.Grigio))
        QvText(stringResource(R.string.library_type_collections), archivo(40, JellybeamTheme.Panna, FontWeight.ExtraBold))
        Box(Modifier.weight(1f).padding(top = 20.px, bottom = 8.px)) {
            when (state.load) {
                PageLoad.LOADING -> Unit
                PageLoad.FAILED -> QvText(stringResource(R.string.collections_page_failed), archivo(26, JellybeamTheme.Panna2))
                PageLoad.READY -> Row(horizontalArrangement = Arrangement.spacedBy(44.px)) {
                    AllCollections(state, focused && state.column == PageColumn.LEFT, Modifier.weight(540f))
                    HomeOrder(state, focused && state.column == PageColumn.RIGHT, viewModel::posters, Modifier.weight(740f))
                }
            }
        }
        QvText(pageHint(state, focused), mono(20, JellybeamTheme.Grigio), maxLines = 2)
    }
}

@Composable
private fun pageHint(state: CollectionsPageState, focused: Boolean): String = when {
    state.load != PageLoad.READY -> ""
    !focused -> stringResource(R.string.collections_page_hint_menu)
    state.lifted != null -> stringResource(R.string.collections_page_hint_moving)
    state.column == PageColumn.LEFT && state.added != null -> stringResource(R.string.collections_page_hint_added, state.chosen.size)
    state.column == PageColumn.LEFT -> stringResource(R.string.collections_page_hint_list)
    state.button == RowButton.MOVE -> stringResource(R.string.collections_page_hint_move)
    else -> stringResource(R.string.collections_page_hint_remove)
}.uppercaseUi()

@Composable
private fun AllCollections(state: CollectionsPageState, active: Boolean, modifier: Modifier) {
    val list = rememberLazyListState()
    KeepRowInView(list, state.leftIndex, state.collections, RING_ROOM)
    val whole by rememberWholeRows(list)
    val positions = remember(state.shown) { state.shown.withIndex().associate { (at, row) -> row.id to at + 1 } }
    Column(modifier) {
        val range = whole?.let { stringResource(R.string.collections_page_range, it.first + 1, it.last + 1, state.collections.size) }
        ColumnHead(stringResource(R.string.collections_page_all), range.orEmpty(), active)
        Box {
            LazyColumn(state = list, contentPadding = PaddingValues(vertical = RING_ROOM), verticalArrangement = Arrangement.spacedBy(8.px)) {
                itemsIndexed(state.collections, key = { _, row -> row.id }, contentType = { _, _ -> "collection" }) { at, row ->
                    CollectionRow(row, positions[row.id], isCursor = active && at == state.leftIndex)
                }
            }
            state.jump?.let { letter ->
                val card = RoundedCornerShape(28.px)
                val look = Modifier.size(180.px).background(JellybeamTheme.SurfacePanel, card).border(1.dp, JellybeamTheme.HairlineStrong, card)
                Box(Modifier.align(Alignment.Center).then(look), Alignment.Center) { QvLabel(letter, archivo(110, JellybeamTheme.Panna, FontWeight.ExtraBold)) }
            }
        }
    }
}

@Composable
private fun CollectionRow(collection: PickableCollection, position: Int?, isCursor: Boolean) {
    val accent = LocalAccent.current
    val box = if (position != null) Modifier.background(accent.accent, TICK_SHAPE) else Modifier.border(3.px, JellybeamTheme.HairlineStrong, TICK_SHAPE)
    RowCard(isFocused = isCursor, height = 68.px) {
        NumberMark(position?.toString().orEmpty(), 20, accent.onAccent, box)
        QvText(
            collection.name,
            archivo(26, JellybeamTheme.Panna, if (isCursor) FontWeight.Bold else FontWeight.Medium),
            Modifier.weight(1f).padding(horizontal = 18.px),
        )
        if (collection.count > 0u) QvLabel(collection.count.toString(), archivo(20, JellybeamTheme.Grigio))
    }
}

@Composable
private fun HomeOrder(state: CollectionsPageState, active: Boolean, readPosters: suspend (String) -> List<Card>, modifier: Modifier) {
    val rows = state.shown
    val list = rememberLazyListState()
    // Held here, not per row, so a row's posters don't blink when the cursor leaves it.
    val posters = remember { mutableStateMapOf<String, List<Card>>() }
    val inView = rows.indexOfFirst { it.id == state.added }.takeIf { it >= 0 } ?: state.rightIndex.takeIf { state.column == PageColumn.RIGHT }
    if (inView != null) KeepRowInView(list, inView, rows, CARET_ROOM)
    val whole by rememberWholeRows(list)
    val counts = remember(state.collections) { state.collections.associate { it.id to it.count.toInt() } }
    Column(modifier) {
        ColumnHead(stringResource(R.string.collections_page_order), pluralStringResource(R.plurals.collections_page_count, rows.size, rows.size), active)
        val (latest, top) = state.alwaysFirst.partition { it is ShelfSource.Latest }
        listOf(top, latest).filter { it.isNotEmpty() }.forEach { LockedLine(it) }
        if (rows.isEmpty()) {
            Column(Modifier.fillMaxWidth().padding(top = 34.px).dashedBorder(JellybeamTheme.HairlineStrong).padding(horizontal = 28.px, vertical = 30.px)) {
                QvText(stringResource(R.string.collections_page_empty), archivo(24, JellybeamTheme.Panna2), maxLines = 3)
                QvText(stringResource(R.string.collections_page_empty_action), archivo(24, JellybeamTheme.Panna), maxLines = 3)
            }
            return@Column
        }
        QvLabel(moreText("▲", whole?.first ?: 0), mono(18, JellybeamTheme.Panna2), Modifier.align(Alignment.End).padding(end = 8.px))
        LazyColumn(
            state = list,
            modifier = Modifier.weight(1f, fill = false),
            contentPadding = PaddingValues(vertical = CARET_ROOM),
            verticalArrangement = Arrangement.spacedBy(10.px),
        ) {
            itemsIndexed(rows, key = { _, row -> row.id }, contentType = { _, _ -> "chosen" }) { at, row ->
                LaunchedEffect(row.id) { if (row.id !in posters) posters[row.id] = readPosters(row.id) }
                val isCursor = active && at == state.rightIndex
                val lifted = state.lifted != null && at == state.rightIndex
                val gone = state.isDeleted(row.id)
                val titles = counts[row.id] ?: 0
                ChosenRow(
                    row = row,
                    number = at + 1,
                    line = when {
                        lifted -> stringResource(R.string.collections_page_moving, at + 1, rows.size).uppercaseUi()
                        gone -> stringResource(R.string.collections_page_gone)
                        titles > 0 -> pluralStringResource(R.plurals.collection_title_count, titles, titles)
                        else -> null
                    },
                    isGone = gone,
                    isAdded = row.id == state.added,
                    isCursor = isCursor,
                    isLifted = lifted,
                    button = state.button.takeIf { isCursor && !lifted },
                    posters = posters[row.id],
                )
            }
        }
        QvLabel(moreText("▼", whole?.let { rows.lastIndex - it.last } ?: 0), mono(18, JellybeamTheme.Panna2), Modifier.align(Alignment.End).padding(end = 8.px))
    }
}

@Composable
private fun moreText(caret: String, rows: Int): String =
    if (rows > 0) "$caret ${stringResource(R.string.collections_page_more, rows).uppercaseUi()}" else ""

/** One row of Home's order: [button] is the marked Move or Remove, shown in place of the posters on the cursor's row; null [posters] are still loading. */
@Composable
private fun ChosenRow(
    row: ChosenCollection,
    number: Int,
    line: String?,
    isGone: Boolean,
    isAdded: Boolean,
    isCursor: Boolean,
    isLifted: Boolean,
    button: RowButton?,
    posters: List<Card>?,
) {
    val accent = LocalAccent.current
    val shape = RoundedCornerShape(ROW_RADIUS)
    val ink = if (isLifted) accent.onAccent else if (isGone) JellybeamTheme.Grigio else JellybeamTheme.Panna
    val caretInk = if (isLifted) accent.onAccent else if (isCursor) accent.accentInk else JellybeamTheme.Grigio
    Box(Modifier.zIndex(if (isCursor || isLifted) 1f else 0f)) {
        Row(
            modifier = Modifier
                .offset(x = if (isLifted) 16.px else 0.dp)
                .fillMaxWidth()
                .heightIn(min = 88.px)
                .focusRing(isCursor, ROW_RADIUS, if (isLifted) accent.accentSheen else accent.accentInk)
                .background(if (isLifted) accent.accent else JellybeamTheme.SurfaceRaised, shape)
                .then(if (isAdded) Modifier.border(1.dp, accent.accentInk, shape) else Modifier)
                .padding(start = 18.px, end = 20.px, top = 4.px, bottom = 4.px),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(18.px),
        ) {
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                QvLabel("▲", archivo(13, caretInk))
                val badge = if (isLifted) accent.onAccent else JellybeamTheme.SurfacePanel
                NumberMark(number.toString(), 21, if (isLifted) accent.accent else JellybeamTheme.Panna, Modifier.background(badge, CircleShape))
                QvLabel("▼", archivo(13, caretInk))
            }
            Column(Modifier.weight(1f)) {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.px)) {
                    QvText(row.name, archivo(28, ink, if (isCursor) FontWeight.ExtraBold else FontWeight.SemiBold), Modifier.weight(1f, fill = false))
                    if (isAdded) {
                        val tag = Modifier.background(accent.accent, RoundedCornerShape(6.px)).padding(horizontal = 10.px, vertical = 3.px)
                        QvLabel(stringResource(R.string.music_tag_added).uppercaseUi(), mono(16, accent.onAccent), tag)
                    }
                }
                if (line != null) {
                    QvText(line, if (isLifted) mono(18, ink) else archivo(20, if (isGone) ink else JellybeamTheme.Panna2), Modifier.padding(top = 4.px))
                }
            }
            if (button != null) {
                Row(horizontalArrangement = Arrangement.spacedBy(16.px)) {
                    Pill(stringResource(R.string.music_move), button == RowButton.MOVE, PILL_METRICS, glyph = MoveGlyph)
                    Pill(stringResource(R.string.music_remove), button == RowButton.REMOVE, PILL_METRICS, glyph = CrossGlyph)
                }
            } else {
                PosterStrip(posters)
            }
        }
        if (isLifted) {
            QvLabel("▲", archivo(26, accent.accentInk), Modifier.align(Alignment.TopCenter).offset(y = (-30).px))
            QvLabel("▼", archivo(26, accent.accentInk), Modifier.align(Alignment.BottomCenter).offset(y = 30.px))
        }
    }
}

/** Keeps four posters' width while [posters] is null (still loading), so the name beside it never moves. */
@Composable
private fun PosterStrip(posters: List<Card>?) {
    val density = LocalDensity.current
    val imageUrl = remember(density) {
        val width = CardFormatting.bucketedImageWidth(with(density) { 34.px.roundToPx() });
        { id: String, kind: ImageKind, tag: String -> AppGraph.gateway.imageUrl(id, kind, tag, width) }
    }
    Row(Modifier.defaultMinSize(154.px, 51.px), horizontalArrangement = Arrangement.spacedBy(6.px, Alignment.End)) {
        val frame = Modifier.size(34.px, 51.px).clip(RoundedCornerShape(3.px))
        posters?.forEach { CardArtImage(CardFormatting.posterArtSource(it), imageUrl, it.name, contentAlpha = 1f, modifier = frame) }
    }
}

/** docs/07 §1: one line for the rows a choice can't move, named as Home names them. */
@Composable
private fun LockedLine(sources: List<ShelfSource>) {
    Row(
        modifier = Modifier.padding(bottom = 8.px).fillMaxWidth().heightIn(min = 56.px).dashedBorder(JellybeamTheme.Hairline).padding(horizontal = 20.px),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(16.px),
    ) {
        GlyphIcon(LockGlyph, JellybeamTheme.Grigio, 22.px)
        val names = sources.map { source ->
            when (source) {
                ShelfSource.ContinueWatching -> stringResource(R.string.shelf_continue_watching)
                ShelfSource.NextUp -> stringResource(R.string.shelf_next_up)
                ShelfSource.Favorites -> stringResource(R.string.shelf_favorites)
                is ShelfSource.Latest -> stringResource(R.string.shelf_latest_in, source.viewName)
                is ShelfSource.Collection -> source.card.name
            }
        }
        QvText(names.joinToString(" · "), archivo(24, JellybeamTheme.Grigio), Modifier.weight(1f))
        QvLabel(stringResource(R.string.collections_page_always_first).uppercaseUi(), mono(16, JellybeamTheme.Grigio))
    }
}

@Composable
private fun ColumnHead(title: String, detail: String, active: Boolean) {
    Row(Modifier.fillMaxWidth().padding(start = 4.px, end = 4.px, bottom = 8.px), verticalAlignment = Alignment.CenterVertically) {
        val ink = if (active) LocalAccent.current.accentInk else JellybeamTheme.Grigio
        QvText(title.uppercaseUi(), groupLabelStyle().copy(color = ink), Modifier.weight(1f))
        QvLabel(detail.uppercaseUi(), mono(18, JellybeamTheme.Panna2))
    }
}

@Composable
private fun NumberMark(text: String, textPx: Int, ink: Color, look: Modifier) {
    Box(Modifier.defaultMinSize(40.px, 40.px).then(look), contentAlignment = Alignment.Center) { QvLabel(text, mono(textPx, ink, FontWeight.Bold)) }
}

private fun Modifier.dashedBorder(color: Color): Modifier = drawBehind {
    val dash = PathEffect.dashPathEffect(floatArrayOf(4.dp.toPx(), 3.dp.toPx()))
    drawRoundRect(color, cornerRadius = CornerRadius(7.dp.toPx()), style = Stroke(1.dp.toPx(), pathEffect = dash))
}

/** The rows drawn whole, so "1–9 of 60" and "3 more" never count a cut one; null before the first layout. */
@Composable
private fun rememberWholeRows(list: LazyListState): State<IntRange?> = remember(list) {
    derivedStateOf {
        val info = list.layoutInfo
        val whole = info.visibleItemsInfo.filter { it.offset >= info.viewportStartOffset && it.offset + it.size <= info.viewportEndOffset }
        if (whole.isEmpty()) null else whole.first().index..whole.last().index
    }
}

/**
 * docs/07 §1: [row] stays whole with [room] around it, unanimated so a held key keeps up. Asked for before this frame's
 * layout, since a list left alone follows its first row's key and a moved row would drag it along.
 */
@Composable
private fun KeepRowInView(list: LazyListState, row: Int, rows: List<Any>, room: Dp) {
    val roomPx = with(LocalDensity.current) { room.roundToPx() }
    DisposableEffect(list, row, rows) {
        val info = list.layoutInfo
        val at = info.visibleItemsInfo.firstOrNull { it.index == row }
        val by = chooserScrollBy(at?.offset, at?.size ?: 0, info.viewportStartOffset, info.viewportEndOffset, roomPx)
        if (by == null) {
            list.requestScrollToItem((row - 2).coerceAtLeast(0))
        } else {
            list.requestScrollToItem(list.firstVisibleItemIndex, list.firstVisibleItemScrollOffset + by.roundToInt())
        }
        onDispose {}
    }
}
