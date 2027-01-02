package tv.jellybeam.ui.home.quickview

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.LocalBringIntoViewSpec
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.State
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusDirection
import androidx.compose.ui.input.key.type
import androidx.compose.ui.input.key.onKeyEvent
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.layout.boundsInWindow
import androidx.compose.ui.layout.onPlaced
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLifecycleOwner
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import java.time.ZoneId
import java.util.Date
import kotlinx.coroutines.launch
import tv.jellybeam.JellybeamTheme
import tv.jellybeam.R
import tv.jellybeam.i18n.AppLocale
import tv.jellybeam.i18n.UiStrings
import tv.jellybeam.i18n.rememberUiStrings
import tv.jellybeam.ui.cards.SkeletonBlock
import tv.jellybeam.ui.cards.rememberShelfBringIntoViewSpec
import tv.jellybeam.ui.cards.rememberSkeletonPulseAlpha
import tv.jellybeam.ui.common.ShuffleGlyph
import tv.jellybeam.ui.common.px
import tv.jellybeam.ui.common.rememberMinuteClock
import tv.jellybeam.ui.focus.FocusMemory
import tv.jellybeam.ui.focus.FocusRestorer
import tv.jellybeam.ui.focus.FocusTarget
import tv.jellybeam.ui.focus.LocalFocusGate
import tv.jellybeam.ui.focus.LocalFocusSeat
import tv.jellybeam.ui.focus.asFocusTarget
import tv.jellybeam.ui.focus.focusKey
import tv.jellybeam.ui.focus.placeByKeys
import tv.jellybeam.ui.focus.rememberFocusMemory
import tv.jellybeam.ui.focus.rememberRefreshRestoreOwner
import tv.jellybeam.ui.focus.requestFocusWithRetry
import tv.jellybeam.ui.focus.restoreNow
import tv.jellybeam.ui.focus.restoreOnRefresh
import tv.jellybeam.ui.focus.withPlacement
import tv.jellybeam.ui.home.common.DrawerFocusRestore
import tv.jellybeam.ui.home.common.HomeClock
import tv.jellybeam.ui.theme.JellybeamHeaderLockup
import uniffi.jellybeam_core.Card
import uniffi.jellybeam_core.ImageKind
import uniffi.jellybeam_core.LibrarySummary
import uniffi.jellybeam_core.QuickList
import uniffi.jellybeam_core.QuickViewHome
import uniffi.jellybeam_core.ResumeArt
import uniffi.jellybeam_core.RuntimeBand
import uniffi.jellybeam_core.ShuffleSource
import uniffi.jellybeam_core.ShuffleSourceRef
import tv.jellybeam.ui.focus.zoneEdge

internal val TOP_BAR_HEIGHT = 124.px
internal val PAGE_MARGIN = 80.px
private val HEADING_INSET = 150.px

// docs/32 §1.10: focus stays two closed rows (2 × 102 px) above the 54 px title-safe margin, so more content shows below it.
private val BOTTOM_INSET = 258.px

// docs/15: focus keys are identities (show, item, library, band), never positions, so a reorder can't re-aim a restore.
private const val TOP = "top:"
internal const val KEY_SHUFFLE = "${TOP}shuffle"
internal const val KEY_SEARCH = "${TOP}search"
private const val ROW = "row:"
private const val CHIP = "chip:"
private const val LIB = "lib:"
private const val NEW = "new:"

/** A New group's More card, after its posters. */
internal const val NEW_MORE = "more"

internal fun rowKey(showKey: String) = ROW + showKey

internal fun newKey(shows: Boolean, itemId: String) = "$NEW${if (shows) "shows" else "movies"}:$itemId"

internal fun chipKey(band: RuntimeBand) = "$CHIP$band"

/** docs/32 §1.7: Movie night opens the All movies page, not a band, so its chip has its own key. */
internal val MOVIE_NIGHT_KEY = "${CHIP}night"

internal fun libKey(viewId: String) = LIB + viewId

internal fun QuickViewHome.firstNew(shows: Boolean): String? = (if (shows) newShows else newMovies).cards.firstOrNull()?.let { newKey(shows, it.item.id) }

/** docs/32 §1.7: the first focusable chip after the one keyed [after]: a counted band chip, then Movie night when offered. */
internal fun QuickViewHome.firstChip(after: String? = null): String? {
    val all = chips.map { chipKey(it.band) to (it.count > 0u) } + (MOVIE_NIGHT_KEY to movieNight)
    return all.drop(all.indexOfFirst { it.first == after } + 1).firstOrNull { it.second }?.first
}

internal fun QuickViewHome.firstLib(): String? = libraries.firstOrNull()?.let { libKey(it.view.id) }

/**
 * docs/32 §1.10: where focus falls back once [lastKey]'s element left, best first. A New card tries its own group then
 * the other, a chip the next counted chip then the first library, a library the first library then the chips; every
 * chain ends in the initial-focus chain (first row, New, chips, libraries, Search).
 */
internal fun quickViewFallback(lastKey: String?, home: QuickViewHome): List<String> {
    val zone = when {
        lastKey == null -> emptyList()
        lastKey.startsWith(newKey(true, "")) -> listOf(home.firstNew(true), home.firstNew(false))
        lastKey.startsWith(newKey(false, "")) -> listOf(home.firstNew(false), home.firstNew(true))
        lastKey.startsWith(CHIP) -> listOf(home.firstChip(after = lastKey), home.firstLib())
        lastKey.startsWith(LIB) -> listOf(home.firstLib(), home.firstChip())
        else -> emptyList()
    }
    val initial = listOf(home.board.firstOrNull()?.let { rowKey(it.key) }, home.firstNew(false) ?: home.firstNew(true), home.firstChip(), home.firstLib(), KEY_SEARCH)
    return (zone + initial).filterNotNull()
}

/** What a press does; the screen holds no view model (docs/32 §2), so every outcome leaves through here. */
internal data class QuickViewActions(
    val onSearch: () -> Unit,
    /** docs/32 §1.8: Shuffle, its chooser and Random episode share the view model's one Shuffle job. */
    val onShuffle: () -> Unit,
    val onShuffleBlurred: () -> Unit,
    val onPick: (ShuffleSourceRef) -> Unit,
    val onCloseChooser: () -> Unit,
    val onRandomEpisode: (seriesId: String) -> Unit,
    val onPlay: (itemId: String, fromStart: Boolean) -> Unit,
    val onOpenDetail: (Card) -> Unit,
    /** docs/32 §1.9: a More card or a runtime chip opens its list. */
    val onList: (QuickList) -> Unit,
    /** docs/32 §1.7: the Movie night chip opens its list unwatched and ending by this epoch-ms mark. */
    val onMovieNight: (endsByMs: Long) -> Unit,
    val onLibrary: (LibrarySummary) -> Unit,
)

/** The screen's focus state, written only by [QvEnv.onFocus]. */
@Stable
internal class QvUi {
    var focused: String? by mutableStateOf(null)

    /** docs/32 §1.2: the open board row's key; focus elsewhere in the screen closes it, focus outside it keeps it. */
    var openRow: String? by mutableStateOf(null)

    /** Whether focus is anywhere inside the screen, from the root's combined focus state; the refresh guard reads it. */
    var hasFocus = false

    /** The screen's bounds in its window, top bar included; the refresh guard reads it. */
    var viewport: Rect? = null
}

@Stable
internal class QvEnv(
    val ui: QvUi,
    val memory: FocusMemory,
    val home: QuickViewHome,
    val strings: UiStrings,
    val time: QuickViewTime,
    val actions: QuickViewActions,
    val imageUrl: (itemId: String, kind: ImageKind, tag: String, width: UInt) -> String?,
    val resumeArt: ResumeArt,
    val backEnabled: Boolean,
) {
    /** The one funnel for focus events: a row opens on focus, any other target in the screen closes it. */
    fun onFocus(key: String, has: Boolean) {
        if (has) {
            ui.focused = key
            ui.openRow = key.takeIf { it.startsWith(ROW) }
        } else if (ui.focused == key) {
            ui.focused = null
            if (key == KEY_SHUFFLE) actions.onShuffleBlurred()
        }
    }

    fun focus(key: String?) {
        key?.let(memory::target)?.requestFocus()
    }

    fun fallback(): FocusTarget? = quickViewFallback(memory.lastKey, home).firstNotNullOfOrNull(memory::target)
}

@Composable
internal fun QvEnv.rememberFocused(key: String): State<Boolean> =
    remember(ui, key) { derivedStateOf { ui.focused == key } }

/** One focus target: registered in the memory by key, reporting focus to [QvEnv.onFocus], OK runs [onClick]. */
internal fun Modifier.qvTarget(env: QvEnv, key: String, onClick: () -> Unit): Modifier = this
    .focusKey(env.memory, key)
    .onFocusChanged { env.onFocus(key, it.hasFocus) }
    .clickable(interactionSource = null, indication = null, onClick = onClick)

/**
 * docs/32 §1.10: [focusedKey] when a refresh kept it but left it under the top bar or past [viewport]'s bottom, so the
 * guard scrolls its zone back under the bar; the top bar's own keys sit outside the scroller.
 */
internal fun quickViewKeptOutOfView(focusedKey: String?, bounds: (key: String) -> Rect?, viewport: Rect?, topBarPx: Float): String? {
    if (focusedKey == null || focusedKey.startsWith(TOP) || viewport == null) return null
    val rect = bounds(focusedKey) ?: return null
    return focusedKey.takeIf { rect.top < viewport.top + topBarPx || rect.bottom > viewport.bottom }
}

/**
 * docs/32 §1: QuickView drawn from [home], already decided by the core; [chooser] is the open chooser's sources.
 * [loading] draws the skeleton; [backEnabled] is [isTop] without the drawer open.
 */
@OptIn(ExperimentalFoundationApi::class)
@Composable
internal fun QuickViewScreen(
    home: QuickViewHome,
    loading: Boolean,
    chooser: List<ShuffleSource>?,
    showClock: Boolean,
    resumeArt: ResumeArt,
    isTop: Boolean,
    backEnabled: Boolean,
    imageUrl: (itemId: String, kind: ImageKind, tag: String, width: UInt) -> String?,
    actions: QuickViewActions,
) {
    val strings = rememberUiStrings()
    val context = LocalContext.current
    // docs/32 §1.2: time labels re-read each minute only while top, so a hidden QuickView runs no timer.
    val nowMillis = rememberMinuteClock(active = isTop)
    val clock = remember(context) { android.text.format.DateFormat.getTimeFormat(context) }
    val time = remember(nowMillis, clock) {
        quickViewTime(nowMillis, ZoneId.systemDefault(), AppLocale.format, timeFormat = { clock.format(Date(it)) })
    }
    val ui = remember { QvUi() }
    val memory = rememberFocusMemory()
    val env = remember(ui, memory, home, strings, time, actions, imageUrl, resumeArt, backEnabled) {
        QvEnv(ui, memory, home, strings, time, actions, imageUrl, resumeArt, backEnabled)
    }
    val chooserOpen = chooser != null
    val chooserRequester = remember { FocusRequester() }
    val focusGate = LocalFocusGate.current
    val scrollState = rememberScrollState()
    val scope = rememberCoroutineScope()
    val ready = !loading && home.ready

    FocusRestorer(
        memory = memory,
        isTop = isTop,
        ready = ready,
        fallback = env::fallback,
        tag = "quickview",
        modal = { if (chooserOpen) chooserRequester.asFocusTarget() else null },
    )
    QuickViewRefreshFocus(env, isTop, ready)

    // docs/32 §1.8: the chooser is the modal target while shown; closing returns focus to Shuffle (Search when
    // Shuffle is gone, as its key is then unregistered), only while top.
    val chooserWasOpen = remember { BooleanArray(1) }
    val latestIsTop by rememberUpdatedState(isTop)
    LaunchedEffect(chooserOpen) {
        if (chooserOpen) {
            chooserWasOpen[0] = true
            memory.withPlacement { requestFocusWithRetry(focusGate) { chooserRequester.requestFocus() } }
        } else if (chooserWasOpen[0]) {
            chooserWasOpen[0] = false
            if (latestIsTop) memory.withPlacement { memory.placeByKeys(listOf(KEY_SHUFFLE, KEY_SEARCH), focusGate) }
        }
    }

    QuickViewBack(env, chooserOpen)

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(JellybeamTheme.Notte)
            .onFocusChanged { ui.hasFocus = it.hasFocus }
            .onPlaced { ui.viewport = it.boundsInWindow() },
    ) {
        // docs/32 §1.10: the view scrolls so the focused zone sits under the top bar.
        CompositionLocalProvider(LocalBringIntoViewSpec provides rememberShelfBringIntoViewSpec(HEADING_INSET, endInset = BOTTOM_INSET)) {
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .verticalScroll(scrollState)
                    .padding(top = TOP_BAR_HEIGHT, start = PAGE_MARGIN, end = PAGE_MARGIN, bottom = 120.px),
            ) {
                if (ready) {
                    BoardZone(env)
                    NewZone(env)
                    LedgerZone(env)
                } else {
                    QuickViewSkeleton()
                }
            }
        }
        // The top bar sits outside the scroller, so no bring-into-view reaches it: its focus returns the page to the top.
        // docs/32 §1.1: a covered QuickView drops its clock, so no minute timer runs while hidden.
        TopBar(env, showClock && isTop, Modifier.onFocusChanged { if (it.hasFocus) scope.launch { scrollState.animateScrollTo(0) } })
        if (chooser != null) ShuffleChooser(env, chooser, chooserRequester)
    }
}

/**
 * docs/15 §3 for QuickView: a refresh that dropped the focused element (a row left the board, a card or chip
 * went) restores through memory, then the §1.10 fallback chain; only while top and nothing else holds focus.
 * One that kept it but moved it out of view (a played row coming first) scrolls it back under the top bar.
 */
@Composable
private fun QuickViewRefreshFocus(env: QvEnv, isTop: Boolean, ready: Boolean) {
    val focusGate = LocalFocusGate.current
    val scope = rememberCoroutineScope()
    val refreshOwner = rememberRefreshRestoreOwner(isTop)
    val lifecycleOwner = LocalLifecycleOwner.current
    val seat = LocalFocusSeat.current
    val latestIsTop by rememberUpdatedState(isTop)
    val latestEnv by rememberUpdatedState(env)
    val topBarPx by rememberUpdatedState(with(LocalDensity.current) { TOP_BAR_HEIGHT.toPx() })
    LaunchedEffect(env.home, ready) {
        if (!ready) return@LaunchedEffect
        refreshOwner.restoreOnRefresh(
            scope = scope,
            memory = env.memory,
            lifecycle = lifecycleOwner.lifecycle,
            seat = seat,
            isTop = { latestIsTop },
            screenHasFocus = { latestEnv.ui.hasFocus },
            keptOutOfView = {
                quickViewKeptOutOfView(env.memory.focusedKey, { env.memory.target(it)?.boundsInWindow() }, latestEnv.ui.viewport, topBarPx)
            },
            restore = { env.memory.restoreNow(focusGate, fallback = { latestEnv.fallback() }, tag = "quickview-refresh") },
        )
    }
    DrawerFocusRestore(env.memory, tag = "quickview-drawer", onOpened = refreshOwner::ownershipLost, fallback = env::fallback)
}

/**
 * docs/32 §1.10 Back: the chooser closes; anything but the first row climbs to it, whose first button leaves (an open
 * row's later button resets itself first). A child, so a focus move recomposes only this.
 */
@Composable
private fun QuickViewBack(env: QvEnv, chooserOpen: Boolean) {
    val firstRow = env.home.board.firstOrNull()?.let { rowKey(it.key) }
    val focused = env.ui.focused
    BackHandler(enabled = env.backEnabled && (chooserOpen || (focused != null && firstRow != null && focused != firstRow))) {
        if (chooserOpen) env.actions.onCloseChooser() else env.focus(firstRow)
    }
}

// ---- top bar -------------------------------------------------------------------------------

/** docs/32 §1.1: a solid 124 px band; content scrolls under it. Right stops at its last button (§1.10). */
@Composable
private fun TopBar(env: QvEnv, showClock: Boolean, modifier: Modifier = Modifier) {
    Box(
        modifier = modifier
            .fillMaxWidth()
            .height(TOP_BAR_HEIGHT)
            .background(JellybeamTheme.Notte),
    ) {
        Row(
            modifier = Modifier
                .fillMaxSize()
                .padding(horizontal = PAGE_MARGIN)
                // docs/32 §1.10: Down enters the page at its initial-focus target; the band is drawn over the
                // scroller, where the framework's geometric search finds nothing below it.
                .onKeyEvent { event ->
                    event.type == KeyEventType.KeyDown && event.key == Key.DirectionDown &&
                        quickViewFallback(null, env.home).firstOrNull { it != KEY_SEARCH }?.let(env.memory::target)?.requestFocus() == true
                }
                .zoneEdge(env.memory, stop = listOf(FocusDirection.Right)),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(14.px),
        ) {
            JellybeamHeaderLockup()
            Spacer(Modifier.weight(1f))
            if (env.home.hasShuffleSources) {
                val focused by env.rememberFocused(KEY_SHUFFLE)
                Box(Modifier.qvTarget(env, KEY_SHUFFLE, env.actions.onShuffle)) {
                    QvPill(
                        label = stringResource(R.string.music_shuffle),
                        detail = QuickViewFormatting.shuffleSourceName(env.strings, env.home.lastShuffle, env.home.lastShuffleName),
                        focused = focused,
                        glyph = ShuffleGlyph,
                        textPx = 26,
                        padHorizontalPx = 28,
                        weight = FontWeight.Bold,
                        borderDp = 0.5.dp,
                        maxWidth = 560.px,
                    )
                }
            }
            val searchFocused by env.rememberFocused(KEY_SEARCH)
            Box(Modifier.qvTarget(env, KEY_SEARCH, env.actions.onSearch)) {
                QvPill(
                    label = stringResource(R.string.search_chip),
                    focused = searchFocused,
                    textPx = 26,
                    padHorizontalPx = 28,
                    weight = FontWeight.Bold,
                    borderDp = 0.5.dp,
                )
            }
            if (showClock) HomeClock(Modifier.padding(start = 14.px))
        }
    }
}

/** docs/32 §3: until the core says ready, row-shaped blocks hold the board's place; nothing in them takes focus. */
@Composable
private fun QuickViewSkeleton() {
    val pulse = rememberSkeletonPulseAlpha()
    Column(Modifier.padding(top = 18.px), verticalArrangement = Arrangement.spacedBy(24.px)) {
        SkeletonBlock(pulse, 6.px, Modifier.width(320.px).height(40.px))
        repeat(4) {
            Row(horizontalArrangement = Arrangement.spacedBy(32.px), verticalAlignment = Alignment.CenterVertically) {
                SkeletonBlock(pulse, 4.px, Modifier.width(128.px).height(72.px))
                SkeletonBlock(pulse, 4.px, Modifier.width(500.px).height(28.px))
                SkeletonBlock(pulse, 4.px, Modifier.width(380.px).height(10.px))
            }
        }
    }
}
