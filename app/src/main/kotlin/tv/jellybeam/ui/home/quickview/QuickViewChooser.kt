package tv.jellybeam.ui.home.quickview

import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.animateScrollBy
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import tv.jellybeam.JellybeamTheme
import tv.jellybeam.LocalAccent
import tv.jellybeam.R
import tv.jellybeam.i18n.uppercaseUi
import tv.jellybeam.ui.focus.ringClearScrollDistance
import uniffi.jellybeam_core.ShuffleSource
import uniffi.jellybeam_core.ShuffleSourceRef
import tv.jellybeam.ui.nav.OwnDrawerLeft

/**
 * docs/32 §1.8: a 660 px side panel over [sources], one focus target that never writes the focus memory; Up and
 * Down move the cursor, OK plays from its source, Left or Back close (§1.10).
 */
@Composable
internal fun ShuffleChooser(env: QvEnv, sources: List<ShuffleSource>, requester: FocusRequester) {
    val strings = env.strings
    val accent = LocalAccent.current
    val listState = rememberLazyListState()
    // docs/32 §1.8: the chooser opens on the saved source's row, else the first; a reloaded list starts again.
    var cursor by remember(sources) { mutableIntStateOf(chooserStart(sources, env.home.lastShuffle)) }
    OwnDrawerLeft()
    val listPad = 24.px
    val listPadPx = with(LocalDensity.current) { listPad.roundToPx() }
    LaunchedEffect(cursor) {
        val info = listState.layoutInfo
        val row = info.visibleItemsInfo.firstOrNull { it.index == cursor }
        val by = chooserScrollBy(row?.offset, row?.size ?: 0, info.viewportStartOffset, info.viewportEndOffset, listPadPx)
        if (by == null) listState.scrollToItem(cursor) else if (by != 0f) listState.animateScrollBy(by)
    }
    Box(Modifier.fillMaxSize(), contentAlignment = Alignment.CenterEnd) {
        Column(
            modifier = Modifier
                .fillMaxHeight()
                .width(660.px)
                .background(JellybeamTheme.SurfacePanel)
                .drawBehind { drawLine(JellybeamTheme.Hairline, Offset.Zero, Offset(0f, size.height), 1.dp.toPx()) }
                .focusRequester(requester)
                .onKeyEvent { event ->
                    event.type == KeyEventType.KeyDown && when (event.key) {
                        Key.DirectionUp -> true.also { cursor = (cursor - 1).coerceAtLeast(0) }
                        Key.DirectionDown -> true.also { cursor = (cursor + 1).coerceAtMost(sources.lastIndex) }
                        Key.DirectionLeft -> true.also { env.actions.onCloseChooser() }
                        Key.DirectionRight -> true
                        else -> false
                    }
                }
                .clickable(interactionSource = null, indication = null) {
                    sources.getOrNull(cursor)?.let { env.actions.onPick(it.source) }
                },
        ) {
            Column(
                modifier = Modifier.padding(start = 56.px, top = 84.px, end = 56.px, bottom = 28.px),
                verticalArrangement = Arrangement.spacedBy(12.px),
            ) {
                QvLabel(stringResource(R.string.music_shuffle).uppercaseUi(), mono(22, JellybeamTheme.Grigio))
                QvText(stringResource(R.string.quickview_shuffle_panel_title), archivo(32, JellybeamTheme.Panna, FontWeight.Bold), maxLines = 2)
                QvText(stringResource(R.string.quickview_shuffle_panel_hint), archivo(22, JellybeamTheme.Panna2), maxLines = 2)
            }
            Box(Modifier.fillMaxWidth().height(1.dp).background(JellybeamTheme.Hairline))
            LazyColumn(
                state = listState,
                modifier = Modifier.weight(1f),
                contentPadding = PaddingValues(vertical = listPad),
                verticalArrangement = Arrangement.spacedBy(4.px),
            ) {
                itemsIndexed(sources, key = { _, s -> "src:${s.source.kind}:${s.source.id}" }, contentType = { _, _ -> "source" }) { i, source ->
                    val focused = i == cursor
                    val ink = if (focused) accent.onAccent else JellybeamTheme.Panna
                    val sub = if (focused) accent.onAccent else JellybeamTheme.Grigio
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 20.px)
                            .height(72.px)
                            .then(if (focused) Modifier.background(accent.accent, RoundedCornerShape(50)) else Modifier)
                            .padding(horizontal = 36.px),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(18.px),
                    ) {
                        QvLabel(QuickViewFormatting.sourceKind(strings, source), mono(16, sub), Modifier.width(120.px))
                        QvText(QuickViewFormatting.sourceName(strings, source.source, source.name), archivo(28, ink, FontWeight.SemiBold), Modifier.weight(1f))
                        QvLabel(QuickViewFormatting.sourceCount(strings, source), mono(18, sub))
                    }
                }
            }
            Box(Modifier.padding(start = 56.px, end = 56.px, bottom = 56.px)) {
                Column {
                    Box(Modifier.fillMaxWidth().height(1.dp).background(JellybeamTheme.Hairline))
                    QvLabel(
                        stringResource(R.string.quickview_shuffle_panel_footer).uppercaseUi(),
                        mono(20, JellybeamTheme.Grigio),
                        Modifier.padding(top = 24.px),
                    )
                }
            }
        }
    }
}

/** docs/32 §1.8: the chooser opens on the saved source's row, else the first. */
internal fun chooserStart(sources: List<ShuffleSource>, last: ShuffleSourceRef?): Int {
    last ?: return 0
    return sources.indexOfFirst { it.source == last }.coerceAtLeast(0)
}

/**
 * docs/32 §1.8: pixels to scroll so the cursor row sits whole inside the list and clear of its [padding] (a row half
 * under the footer counts as hidden); null when the row isn't laid out, so the caller jumps to it.
 */
internal fun chooserScrollBy(rowOffset: Int?, rowSize: Int, viewportStart: Int, viewportEnd: Int, padding: Int): Float? {
    rowOffset ?: return null
    return ringClearScrollDistance((rowOffset - viewportStart).toFloat(), rowSize.toFloat(), (viewportEnd - viewportStart).toFloat(), padding.toFloat())
}
