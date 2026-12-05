package tv.jellybeam.ui.nav

import androidx.activity.compose.BackHandler
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.EaseIn
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.EaseOut
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.basicMarquee
import androidx.compose.foundation.clickable
import androidx.compose.foundation.focusGroup
import androidx.compose.foundation.gestures.LocalBringIntoViewSpec
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.MotionDurationScale
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.focus.FocusDirection
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.focusRestorer
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.ClipOp
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipRect
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.layout.onPlaced
import androidx.compose.ui.layout.positionInParent
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import androidx.compose.ui.util.lerp
import kotlin.math.floor
import tv.jellybeam.AppGraph
import tv.jellybeam.AccentScheme
import tv.jellybeam.JellybeamTheme
import tv.jellybeam.LocalAccent
import tv.jellybeam.R
import tv.jellybeam.i18n.uppercaseUi
import tv.jellybeam.nav.Screen
import tv.jellybeam.nav.screenForView
import tv.jellybeam.ui.focus.LocalFocusGate
import tv.jellybeam.ui.focus.LocalFocusSeat
import tv.jellybeam.ui.focus.ringClearBringIntoViewSpec
import tv.jellybeam.ui.focus.requestFocusUntilSuccess
import tv.jellybeam.ui.focus.requestFocusWithRetry
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import tv.jellybeam.ui.common.Glyph
import tv.jellybeam.ui.common.GlyphIcon
import tv.jellybeam.ui.common.archivo
import tv.jellybeam.ui.common.serverHostLabel
import tv.jellybeam.ui.common.strokePathGlyph
import tv.jellybeam.ui.library.isFavorites
import tv.jellybeam.ui.music.LocalMusicBarInset
import tv.jellybeam.ui.music.PannaB3
import tv.jellybeam.ui.music.rememberNowPlayingTitle
import tv.jellybeam.ui.theme.JellybeamHeaderLockup
import uniffi.jellybeam_core.AccountInfo
import uniffi.jellybeam_core.ViewSnapshot

internal val DRAWER_WIDTH = 200.dp
internal val DRAWER_ROW_HEIGHT = 26.dp

/** docs/29 §9 G3: the two-line Now playing row. */
private val NOW_PLAYING_ROW_HEIGHT = 36.dp
private val LABEL_HEIGHT = 26.5.dp
private val DIVIDER_HEIGHT = 13.dp
private val HEADER_TOP = 14.dp
private val HEADER_HEIGHT = 42.dp

/** docs/07 §5: the list viewport starts under the fixed header; its 1dp top padding puts the first row at 68dp. */
private val LIST_VIEWPORT_TOP = 67.dp
private val LIST_TOP_PADDING = 1.dp
/** docs/07 §5: the last row always ends at least 16dp above the bottom edge, so underscan never clips it. */
private val LIST_BOTTOM_PADDING = 16.dp
/** docs/07 §5: the list's left inset; 18dp keeps the bar, dots and icons clear of TV overscan. */
private val LIST_START = 18.dp
private val LIST_END = 12.dp
private val ROW_PADDING = 9.dp
private val ROW_CORNER = 7.dp
/** docs/07 §5: the focus bar's glide to the next row; motion, not a jump, so no frame is invented between rows. */
private const val BAR_SLIDE_MS = 100
private val CURRENT_DOT = 4.dp
private val END_DOT = 5.dp
private val END_DOT_ROOM = 12.dp

/** docs/07 §5: the focus bar's clock ignores the system animator scale, since at 0 the glide would be a jump again. */
private object FullMotion : MotionDurationScale {
    override val scaleFactor: Float get() = 1f
}

private val HomeGlyph = strokePathGlyph("M3 11 12 4l9 7v9h-6v-6H9v6H3z")
private val QuickViewGlyph = strokePathGlyph("M4 5h16v4H4zM4 11h16v4H4zM4 17h10v3H4z")
private val FavoritesGlyph = strokePathGlyph("M12 20s-7-4.5-7-10a4 4 0 0 1 7-2.6A4 4 0 0 1 19 10c0 5.5-7 10-7 10z")
private val DiscoverGlyph = strokePathGlyph("M12 3a9 9 0 1 0 .01 0zM15.5 8.5l-2 5-5 2 2-5z")
private val SearchGlyph = strokePathGlyph("M10.5 4a6.5 6.5 0 1 0 .01 0zM15.5 15.5 21 21")
private val TogetherGlyph = strokePathGlyph("M9 4a3.5 3.5 0 1 0 .01 0zM3 20c0-3.3 2.7-5.5 6-5.5s6 2.2 6 5.5M16 4.5a3.5 3.5 0 0 1 0 6.5M18 15c2 .6 3 2.4 3 5")
private val SettingsGlyph = strokePathGlyph(
    "M19.04 9.71L21.85 10.26L21.85 13.74L19.04 14.29L18.59 15.36L20.19 17.74L17.74 20.19L15.36 18.59L14.29 19.04L13.74 21.85L10.26 21.85L9.71 19.04L8.64 18.59L6.26 20.19L3.81 17.74L5.41 15.36L4.96 14.29L2.15 13.74L2.15 10.26L4.96 9.71L5.41 8.64L3.81 6.26L6.26 3.81L8.64 5.41L9.71 4.96L10.26 2.15L13.74 2.15L14.29 4.96L15.36 5.41L17.74 3.81L20.19 6.26L18.59 8.64ZM12 9a3 3 0 1 0 .01 0z",
)
private val ServerGlyph = strokePathGlyph("M12 3a9 9 0 1 0 .01 0zM12 7.2a3 3 0 1 0 .01 0zM6.6 18.6c1.1-2.2 3-3.4 5.4-3.4s4.3 1.2 5.4 3.4")
private val ManageGlyph = strokePathGlyph("M4 7h9M17 7h3M4 17h3M11 17h9M15 5v4M9 15v4")
private val PlusGlyph = strokePathGlyph("M12 5v14M5 12h14")
private val MinusGlyph = strokePathGlyph("M5 12h14")

/** A library row's icon (docs/07 §5), picked from the view's collectionType, never its name. */
internal enum class LibraryGlyph(path: String) {
    MOVIES("M4 4h16v16H4zM8 4v16M16 4v16M4 9h4M4 15h4M16 9h4M16 15h4"),
    TV_SHOWS("M3 5h18v12H3zM8 21h8"),
    BOX_SETS("M4 9h16v11H4zM6 6h12M8 3h8"),
    MUSIC("M9 18V5l11-2v13M9 18a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM20 16a3 3 0 1 1-6 0 3 3 0 0 1 6 0z"),
    MUSIC_VIDEOS("M3 4h18v13H3zM8 21h8M11.5 13.5a1.8 1.8 0 1 1-3.6 0 1.8 1.8 0 0 1 3.6 0zM11.5 13.5V8l4.5-1v5"),
    HOME_VIDEOS("M3 7h12v10H3zM15 11l6-3.5v9L15 13"),
    BOOKS("M3.5 5.5c2.8-1 5.6-1 8.5.8v13c-2.9-1.8-5.7-1.8-8.5-.8zM20.5 5.5c-2.8-1-5.6-1-8.5.8v13c2.9-1.8 5.7-1.8 8.5-.8z"),
    FOLDER("M3 6h6.5l2 2.2H21V19H3z"),
    ;

    val glyph: Glyph = strokePathGlyph(path)
}

/** docs/07 §5: `mixed`, untyped and unknown libraries all show the folder. */
internal fun libraryGlyphKey(collectionType: String?): LibraryGlyph = when (collectionType) {
    "movies" -> LibraryGlyph.MOVIES
    "tvshows" -> LibraryGlyph.TV_SHOWS
    "boxsets" -> LibraryGlyph.BOX_SETS
    "music" -> LibraryGlyph.MUSIC
    "musicvideos" -> LibraryGlyph.MUSIC_VIDEOS
    "homevideos" -> LibraryGlyph.HOME_VIDEOS
    "books" -> LibraryGlyph.BOOKS
    else -> LibraryGlyph.FOLDER
}

/**
 * One drawer row, resolved by the caller ([NavDrawerHost]'s `entries` builder): [onSelect] bakes
 * in navigate-vs-switch-server so the renderer never switches on the target, and [isCurrent]
 * marks a current [Screen] row or the active-account row. [header] is a group label drawn above
 * the row and [divider] a hairline break; [dotAtEnd] draws the right-end dot (the active account, or an update on Settings) in place
 * of the current mark; a row with [closes] false (the library fold rows) keeps the drawer open.
 */
internal data class DrawerEntry(
    val label: String,
    val glyph: Glyph,
    val isCurrent: Boolean,
    val subline: String? = null,
    val header: String? = null,
    val divider: Boolean = false,
    val dotAtEnd: Boolean = false,
    val closes: Boolean = true,
    val onSelect: () -> Unit,
)

private fun drawerRowHeight(entry: DrawerEntry) = if (entry.subline != null) NOW_PLAYING_ROW_HEIGHT else DRAWER_ROW_HEIGHT

private fun List<DrawerEntry>.withHeader(header: String) = mapIndexed { i, e -> if (i == 0) e.copy(header = header) else e }

private fun List<DrawerEntry>.withDivider() = mapIndexed { i, e -> if (i == 0) e.copy(divider = true) else e }

/** docs/07 §5: how many library rows fit on a [screenHeightDp] screen beside [otherRowsDp] of other rows, [labelCount] group labels and [dividerCount] dividers. */
internal fun drawerLibraryFit(screenHeightDp: Int, otherRowsDp: Float, labelCount: Int, dividerCount: Int = 0): Int {
    val available = screenHeightDp - (LIST_VIEWPORT_TOP + LIST_TOP_PADDING + LIST_BOTTOM_PADDING).value - otherRowsDp -
        labelCount * LABEL_HEIGHT.value - dividerCount * DIVIDER_HEIGHT.value
    return floor(available / DRAWER_ROW_HEIGHT.value).toInt().coerceAtLeast(0)
}

/** [drawerLibraryFit] for the [fixedRows] as built (their heights, headers and dividers), plus the Libraries label when [hasLibraries]. */
internal fun drawerLibraryFit(screenHeightDp: Int, fixedRows: List<DrawerEntry>, hasLibraries: Boolean): Int = drawerLibraryFit(
    screenHeightDp,
    otherRowsDp = fixedRows.fold(0f) { sum, row -> sum + drawerRowHeight(row).value },
    labelCount = fixedRows.count { it.header != null } + if (hasLibraries) 1 else 0,
    dividerCount = fixedRows.count { it.divider },
)

/** docs/07 §5: the row to refocus after the list changed under a focused [lastFocused] row; `null` when none was. */
internal fun refocusIndex(lastFocused: Int, size: Int): Int? = if (lastFocused < 0 || size == 0) null else minOf(lastFocused, size - 1)

/** docs/07 §5: every library when they fit or the fold is expanded, else `fit - 1` so the fold row takes the last slot. */
internal fun visibleLibraryCount(libraryCount: Int, fit: Int, expanded: Boolean): Int =
    if (libraryCount <= fit || expanded) libraryCount else (fit - 1).coerceAtLeast(0)

/**
 * docs/07 §5: the drawer in order, [libraries] folded to [fit] behind [foldRow] (current when it hides the
 * current library) or, [expanded], followed by [fewerRow]; the Libraries header opens whichever row comes first.
 */
internal fun drawerEntries(
    top: List<DrawerEntry>,
    libraries: List<DrawerEntry>,
    more: List<DrawerEntry>,
    servers: List<DrawerEntry>,
    librariesHeader: String,
    fit: Int,
    expanded: Boolean,
    foldRow: DrawerEntry,
    fewerRow: DrawerEntry,
): List<DrawerEntry> {
    val shown = visibleLibraryCount(libraries.size, fit, expanded)
    val libraryRows = when {
        libraries.size <= fit -> libraries
        shown < libraries.size -> libraries.take(shown) + foldRow.copy(isCurrent = libraries.drop(shown).any { it.isCurrent })
        else -> libraries + fewerRow
    }
    return top + libraryRows.withHeader(librariesHeader) + more + servers
}


/** [DrawerEntry.isCurrent] for a [Screen]-targeted row; a pure function, JVM-testable without a
 * Compose runtime.
 */
fun matchesCurrentScreen(entryScreen: Screen, current: Screen): Boolean = when (entryScreen) {
    is Screen.Library -> current is Screen.Library && current.view.id == entryScreen.view.id
    is Screen.MusicLibrary -> current is Screen.MusicLibrary && current.view.id == entryScreen.view.id
    else -> current == entryScreen
}

/** docs/13 Navigation: "user@Server Name", both verbatim; the host stands in until the server's name is known. */
fun accountDrawerLabel(account: AccountInfo): String =
    "${account.userName}@${account.serverName ?: serverHostLabel(account.serverUrl) ?: account.serverUrl}"

/** Whether selecting the Servers-section row for [index] should call `switchSession`; `false`
 * for the already-active row, since re-switching onto it would still force a pointless full app
 * reset (cleared ViewModelStores, a "Connecting…" flash, a redundant round trip).
 */
fun shouldSwitchServer(index: Int, activeAccountIndex: UInt?): Boolean = index.toUInt() != activeAccountIndex

/**
 * Optional hook for a screen with its own focus-memory machinery to run its own restore path on
 * drawer close instead of [NavDrawerHost]'s generic `contentFocusRequester`/`focusRestorer()`
 * default: [NavDrawerHost] provides one instance via [LocalDrawerFocusCoordinator], and a
 * participating screen overwrites [onDrawerOpened]/[onDrawerClosed] with its own logic (see
 * `HomeScreen`'s `SideEffect`). A screen that never reads it leaves both fields at their
 * no-op/`false` default, so [NavDrawerHost]'s generic restore keeps handling it.
 */
internal class DrawerFocusCoordinator {
    /**
     * The drawer just opened, before [DrawerPanel]'s initial-focus effect can steal focus onto a
     * drawer row. A screen freezes its focus-memory here so that stray grab can't corrupt the
     * record before the close-time restore reads it.
     */
    var onDrawerOpened: () -> Unit = {}

    /**
     * The drawer just closed. [navigatingAway] is false for Back/DPAD_RIGHT and an already-current
     * row (restore this content); a real navigation relies solely on the incoming screen's own
     * seed so an async retry can't steal focus back into the outgoing layer. Returns true when the
     * screen handled focus placement itself, so [NavDrawerHost] skips its fallback and the two
     * restores can't race.
     */
    var onDrawerClosed: (navigatingAway: Boolean) -> Boolean = { false }
}

/** See [DrawerFocusCoordinator]. `null` outside a drawer, where a screen never participates. */
internal val LocalDrawerFocusCoordinator = staticCompositionLocalOf<DrawerFocusCoordinator?> { null }

/**
 * docs/19-detail-action-menu.md §1.5: while the detail action panel is open, Left closes the panel
 * instead of opening the drawer. The panel is a focus trap, so `FocusManager.moveFocus` to the
 * left always fails inside it, which is the "true left edge" signal [NavDrawerHost] reads below.
 * A surface that owns Left sets this `true` while composed; `null` outside a host.
 */
internal val LocalDrawerLeftEdgeSuppressed = staticCompositionLocalOf<MutableState<Boolean>?> { null }

/** While composed with [owns], the content owns Left and the drawer's open-on-Left stands down; a non-owner never writes, so it can't clear another owner's flag. */
@Composable
internal fun OwnDrawerLeft(owns: Boolean = true) {
    val suppressed = LocalDrawerLeftEdgeSuppressed.current
    DisposableEffect(suppressed, owns) {
        if (owns) suppressed?.value = true
        onDispose { if (owns) suppressed?.value = false }
    }
}

/**
 * docs/29 §9 G3: whether the top layer's drawer is open, written by that layer's [NavDrawerHost] for the
 * music bar beside the layers, which starts at the drawer's edge and takes no focus then; `null` outside the root.
 */
internal val LocalDrawerOpenSink = staticCompositionLocalOf<MutableState<Boolean>?> { null }

/**
 * Wraps whichever screen's [content] is showing (every branch [tv.jellybeam.MainActivity] mounts
 * this around except Search) with a left-edge drawer: D-pad Left opens it once
 * `moveFocus(FocusDirection.Left)` fails inside [content] (a true left edge, not a guess);
 * DPAD_RIGHT or Back closes it and restores focus via `Modifier.focusRestorer()`; Enter on an
 * entry calls [onNavigate] and closes it. Not wrapped around [tv.jellybeam.ui.search.SearchScreen],
 * whose text field owns Left/Right for cursor movement; Search stays reachable as a destination.
 * [content] stays focusable while the drawer is open since disabling it would race
 * [focusRestorer]'s restore-on-request contract; open/close go through the key interception below
 * regardless. The closed drawer stays visible as the [MenuSpine] strip.
 */
@Composable
fun NavDrawerHost(
    currentScreen: Screen,
    libraries: List<ViewSnapshot>,
    onNavigate: (Screen) -> Unit,
    /** Whether this retained layer is visible; hidden layers cancel any pending content restore. */
    isTop: Boolean = true,
    /** Every locally known account, verbatim; empty until [tv.jellybeam.MainActivity] loads them. */
    accounts: List<AccountInfo> = emptyList(),
    /** Index into [accounts] of the currently active session, or `null` before that's known. */
    activeAccountIndex: UInt? = null,
    /** Selecting a non-active Servers-section row; see [shouldSwitchServer]. */
    onSwitchServer: (UInt) -> Unit = {},
    /** Opens the destructive, confirmation-gated saved-server manager. */
    onManageServers: () -> Unit = {},
    /** docs/14-seerr-discover.md: Discover entry between libraries and Search, present only when
     * `seerr_status().configured`; re-evaluated on session swap and Settings connect/disconnect.
     */
    discoverConfigured: Boolean = false,
    /** Selecting the Discover row. */
    onOpenDiscover: () -> Unit = {},
    /** docs/29 §9 G3: selecting the Now playing row, present only while music holds playback. */
    onOpenNowPlaying: () -> Unit = {},
    content: @Composable () -> Unit,
) {
    var isOpen by remember { mutableStateOf(false) }
    // docs/07 §5: the library fold's expansion, reset by openDrawer() so every open starts collapsed.
    var expanded by remember { mutableStateOf(false) }
    val foldFocus = remember { FocusRequester() }
    val focusGate = LocalFocusGate.current
    val contentFocusRequester = remember { FocusRequester() }
    val focusManager = LocalFocusManager.current
    val leftEdgeSuppressed = remember { mutableStateOf(false) }
    val focusScope = rememberCoroutineScope()
    var contentRestoreJob by remember { mutableStateOf<Job?>(null) }
    // See [DrawerFocusCoordinator]. One instance per [NavDrawerHost] mount, provided to [content].
    val drawerFocusCoordinator = remember { DrawerFocusCoordinator() }

    LaunchedEffect(isTop) {
        if (!isTop) contentRestoreJob?.cancel()
    }

    val homeLabel = stringResource(R.string.drawer_home)
    val quickViewLabel = stringResource(R.string.drawer_quickview)
    val discoverLabel = stringResource(R.string.drawer_discover)
    val searchLabel = stringResource(R.string.search_chip)
    val togetherLabel = stringResource(R.string.drawer_watch_together)
    val updateAvailable by AppGraph.updateAvailable.collectAsState()
    val settingsLabel = stringResource(R.string.settings_chip)
    val librariesHeader = stringResource(R.string.drawer_group_libraries)
    val fewerLabel = stringResource(R.string.drawer_libraries_fewer)
    val serversSectionLabel = stringResource(R.string.drawer_servers_section)
    val manageServersLabel = stringResource(R.string.drawer_manage_servers)
    val nowPlayingLabel = stringResource(R.string.music_now_playing)
    val musicOwner by AppGraph.musicStarted
    val nowPlaying = rememberNowPlayingTitle(musicOwner)
    val nowPlayingLine = nowPlaying?.let { (title, artist) ->
        if (artist.isEmpty()) title else stringResource(R.string.music_now_playing_line, title, artist)
    }

    fun viewEntry(view: ViewSnapshot, glyph: Glyph): DrawerEntry {
        val screen = screenForView(view)
        return DrawerEntry(view.name, glyph, matchesCurrentScreen(screen, currentScreen)) { onNavigate(screen) }
    }

    // docs/07 §5: one list per group, so a library change never rebuilds the server rows and vice versa.
    val topEntries = remember(libraries, currentScreen, homeLabel, quickViewLabel, nowPlayingLine, onOpenNowPlaying) {
        buildList {
            add(DrawerEntry(homeLabel, HomeGlyph, matchesCurrentScreen(Screen.Home, currentScreen)) { onNavigate(Screen.Home) })
            // docs/32 §2: the preview's door, directly under Home.
            add(DrawerEntry(quickViewLabel, QuickViewGlyph, matchesCurrentScreen(Screen.QuickView, currentScreen)) { onNavigate(Screen.QuickView) })
            // docs/29 §9 G3: under QuickView, only while music plays or is paused.
            if (nowPlayingLine != null) add(DrawerEntry(nowPlayingLabel, LibraryGlyph.MUSIC.glyph, isCurrent = false, subline = nowPlayingLine, onSelect = onOpenNowPlaying))
            // docs/07 §5: Favorites, first among the views, stays in the top group.
            libraries.filter { it.isFavorites }.forEach { add(viewEntry(it, FavoritesGlyph)) }
        }
    }
    val libraryEntries = remember(libraries, currentScreen) {
        libraries.filterNot { it.isFavorites }.map { viewEntry(it, libraryGlyphKey(it.collectionType).glyph) }
    }
    val moreEntries = remember(currentScreen, discoverLabel, discoverConfigured, searchLabel, togetherLabel, settingsLabel, updateAvailable) {
        buildList {
            // docs/14-seerr-discover.md: between libraries and Search, only when configured.
            if (discoverConfigured) {
                add(DrawerEntry(discoverLabel, DiscoverGlyph, matchesCurrentScreen(Screen.Discover, currentScreen), onSelect = onOpenDiscover))
            }
            add(DrawerEntry(searchLabel, SearchGlyph, matchesCurrentScreen(Screen.Search, currentScreen)) { onNavigate(Screen.Search) })
            // docs/28 §1: a plain entry to the room list; nothing about a group runs until the screen opens.
            add(DrawerEntry(togetherLabel, TogetherGlyph, isCurrent = false) { onNavigate(Screen.WatchTogether(null, null)) })
            // docs/07 §5: the update dot, except on Settings itself, where the row keeps its current mark.
            val onSettings = matchesCurrentScreen(Screen.Settings, currentScreen)
            add(DrawerEntry(settingsLabel, SettingsGlyph, onSettings, dotAtEnd = updateAvailable && !onSettings) { onNavigate(Screen.Settings) })
        }.withDivider()
    }
    val serverEntries = remember(accounts, activeAccountIndex, manageServersLabel, serversSectionLabel) {
        buildList {
            accounts.forEachIndexed { index, account ->
                val active = index.toUInt() == activeAccountIndex
                add(
                    DrawerEntry(accountDrawerLabel(account), ServerGlyph, isCurrent = active, dotAtEnd = active) {
                        if (shouldSwitchServer(index, activeAccountIndex)) onSwitchServer(index.toUInt())
                    },
                )
            }
            add(DrawerEntry(manageServersLabel, ManageGlyph, isCurrent = false, onSelect = onManageServers))
        }.withHeader(serversSectionLabel)
    }
    // docs/07 §5: the whole window the panel fills; Configuration.screenHeightDp drops the status-bar inset and loses a row.
    val screenHeightDp = with(LocalDensity.current) { LocalWindowInfo.current.containerSize.height.toDp().value.toInt() }
    val fit = remember(topEntries, libraryEntries, moreEntries, serverEntries, screenHeightDp) {
        drawerLibraryFit(screenHeightDp, topEntries + moreEntries + serverEntries, hasLibraries = libraryEntries.isNotEmpty())
    }
    val folded = libraryEntries.size > fit
    val collapsedCount = visibleLibraryCount(libraryEntries.size, fit, expanded = false)
    val foldLabel = pluralStringResource(R.plurals.drawer_libraries_more, libraryEntries.size - collapsedCount, libraryEntries.size - collapsedCount)
    val entries = remember(topEntries, libraryEntries, moreEntries, serverEntries, librariesHeader, fit, expanded, foldLabel, fewerLabel) {
        drawerEntries(
            topEntries, libraryEntries, moreEntries, serverEntries, librariesHeader, fit, expanded,
            foldRow = DrawerEntry(foldLabel, PlusGlyph, isCurrent = false, closes = false) { expanded = true },
            // docs/07 §5: focus the fold slot before collapsing, so it lands on the fold row the slot becomes.
            fewerRow = DrawerEntry(fewerLabel, MinusGlyph, isCurrent = false, closes = false) {
                foldFocus.requestFocus()
                expanded = false
            },
        )
    }

    fun closeDrawer(navigatingAway: Boolean) {
        isOpen = false
        val handledByContent = drawerFocusCoordinator.onDrawerClosed(navigatingAway)
        contentRestoreJob?.cancel()
        if (!navigatingAway && !handledByContent) {
            contentRestoreJob = focusScope.launch {
                requestFocusUntilSuccess(focusGate) { contentFocusRequester.requestFocus() }
            }
        }
    }

    fun openDrawer() {
        contentRestoreJob?.cancel()
        expanded = false
        isOpen = true
        // Called synchronously (not from a LaunchedEffect) so it runs before DrawerPanel's
        // initial-focus effect can steal focus onto a drawer row.
        drawerFocusCoordinator.onDrawerOpened()
    }

    // docs/15 §4: a page that places nothing on the root's re-entry still opens the drawer on Left.
    val seat = LocalFocusSeat.current
    DisposableEffect(seat) {
        val edge: () -> Unit = { if (!isOpen) openDrawer() }
        seat?.leftEdge = edge
        onDispose { if (seat?.leftEdge === edge) seat.leftEdge = null }
    }

    // docs/29 §9 G3: the top layer publishes its drawer state; losing top or closing clears it.
    val drawerOpenSink = LocalDrawerOpenSink.current
    DisposableEffect(drawerOpenSink, isTop, isOpen) {
        if (isTop) drawerOpenSink?.value = isOpen
        onDispose { if (isTop) drawerOpenSink?.value = false }
    }

    // Registers later than MainActivity's back-stack-pop BackHandler, so it wins (LIFO): Back
    // closes the drawer instead of popping a screen; a hidden layer's drawer never takes Back.
    BackHandler(enabled = isTop && isOpen) { closeDrawer(navigatingAway = false) }

    Box(
        modifier = Modifier
            .fillMaxSize()
            .onPreviewKeyEvent { event ->
                if (event.type != KeyEventType.KeyDown) return@onPreviewKeyEvent false
                when {
                    !isOpen && event.key == Key.DirectionLeft -> {
                        // See [LocalDrawerLeftEdgeSuppressed]: the content owns Left right now.
                        if (leftEdgeSuppressed.value) return@onPreviewKeyEvent false
                        if (!focusManager.moveFocus(FocusDirection.Left)) openDrawer()
                        true
                    }
                    isOpen && event.key == Key.DirectionRight -> {
                        closeDrawer(navigatingAway = false)
                        true
                    }
                    else -> false
                }
            },
    ) {
        Box(
            modifier = Modifier
                .fillMaxSize()
                // docs/29 §8.4: the layer's bar room, outside every scroller in the page.
                .padding(bottom = LocalMusicBarInset.current)
                .focusRequester(contentFocusRequester)
                .focusRestorer()
                .focusGroup(),
        ) {
            // Makes [drawerFocusCoordinator] reachable from [content]; unaffected if unused.
            CompositionLocalProvider(
                LocalDrawerFocusCoordinator provides drawerFocusCoordinator,
                LocalDrawerLeftEdgeSuppressed provides leftEdgeSuppressed,
            ) {
                content()
            }
        }

        val scrimAlpha = animateFloatAsState(
            if (isOpen) 1f else 0f,
            animationSpec = tween(if (isOpen) MenuSpine.OPEN_MS else MenuSpine.CLOSE_MS),
            label = "drawerScrim",
        )
        Box(
            modifier = Modifier
                .fillMaxSize()
                .graphicsLayer { alpha = scrimAlpha.value }
                .background(JellybeamTheme.Notte.copy(alpha = 0.7f)),
        )

        DrawerPanel(
            entries = entries,
            isOpen = isOpen,
            foldSlot = if (folded) topEntries.size + collapsedCount else -1,
            foldFocus = foldFocus,
            onSelect = { entry ->
                // Current rows are no-ops (restore like Back/Right); other rows navigate away; fold rows stay open.
                if (entry.closes) closeDrawer(navigatingAway = !entry.isCurrent)
                entry.onSelect()
            },
        )
    }
}

/**
 * The drawer panel and, closed, the [MenuSpine] (docs/07 §5): one box laid out at [DRAWER_WIDTH] whose
 * drawn width follows the open animation, so no layout changes in any state. [foldFocus] is the
 * requester of the row at [foldSlot], the slot the fold row holds (-1: no fold).
 */
@OptIn(androidx.compose.foundation.ExperimentalFoundationApi::class)
@Composable
private fun DrawerPanel(
    entries: List<DrawerEntry>,
    isOpen: Boolean,
    foldSlot: Int,
    foldFocus: FocusRequester,
    onSelect: (DrawerEntry) -> Unit,
) {
    val open = animateFloatAsState(
        if (isOpen) 1f else 0f,
        animationSpec = tween(
            durationMillis = if (isOpen) MenuSpine.OPEN_MS else MenuSpine.CLOSE_MS,
            easing = if (isOpen) EaseOut else EaseIn,
        ),
        label = "drawerOpen",
    )
    val chevron = remember { Path() }
    val animating by remember { derivedStateOf { open.value > 0f } }

    val entryFocusRequesters = remember(entries) { entries.map { FocusRequester() } }
    fun requesterAt(index: Int) = if (index == foldSlot) foldFocus else entryFocusRequesters[index]

    // Initial-focus target only, not what drives each row's dot. Two entries can be `isCurrent`
    // at once (the on-screen row and the active-account row are independent), so `indexOfFirst`
    // deliberately lands on the nav entry first: the drawer opens from an on-screen section.
    val currentIndex = remember(entries) { entries.indexOfFirst { it.isCurrent } }

    var lastFocused by remember { mutableIntStateOf(-1) }
    var panelHasFocus by remember { mutableStateOf(false) }
    // docs/15 §4: under the layer's gate, so a drawer opened from a page holding no focus still lands a row;
    // each retry reads the newest rows, since a track change can rebuild every requester mid-wait.
    val focusGate = LocalFocusGate.current
    val focusCurrent by rememberUpdatedState {
        val target = currentIndex.takeIf { it >= 0 } ?: 0
        target < entries.size && requesterAt(target).requestFocus()
    }
    LaunchedEffect(isOpen) {
        if (isOpen) requestFocusUntilSuccess(focusGate) { focusCurrent() } else lastFocused = -1
    }

    // docs/07 §5: rows removed under focus while open (music stops, a library goes) put it back on the nearest
    // row rather than leaving it to fall behind the scrim.
    LaunchedEffect(entries) {
        val target = if (isOpen && !panelHasFocus) refocusIndex(lastFocused, entries.size) else null
        // Through the layer's gate, like the open: focus cleared to the root can only re-enter the layer that way.
        if (target != null) requestFocusWithRetry(focusGate) { panelHasFocus || requesterAt(target).requestFocus() }
    }

    Box(
        modifier = Modifier
            .width(DRAWER_WIDTH)
            .fillMaxHeight()
            .drawWithContent {
                val p = open.value
                val spineWidth = MenuSpine.WIDTH.toPx()
                val panelWidth = lerp(spineWidth, size.width, p)
                // One device pixel, whatever the density: a 1dp line reads as a bar on a TV.
                val hairline = MenuSpine.HAIRLINE.toPx().coerceAtLeast(1f)

                drawRect(
                    color = lerp(JellybeamTheme.SurfacePanel, JellybeamTheme.Surface, p).copy(alpha = lerp(MenuSpine.CLOSED_FILL_ALPHA, 1f, p)),
                    size = Size(panelWidth, size.height),
                )
                clipRect(right = panelWidth) { this@drawWithContent.drawContent() }
                drawRect(
                    color = JellybeamTheme.Hairline,
                    topLeft = Offset(panelWidth - hairline, 0f),
                    size = Size(hairline, size.height),
                )

                val chevronAlpha = spineChevronAlpha(p)
                if (chevronAlpha > 0f) {
                    // Never the accent: accent means focus everywhere else, and this can't take it.
                    val box = MenuSpine.CHEVRON_SIZE.toPx()
                    val left = (spineWidth - box) / 2f
                    val top = (size.height - box) / 2f
                    chevron.reset()
                    chevron.moveTo(left + box * 0.625f, top + box * 0.25f)
                    chevron.lineTo(left + box * 0.375f, top + box * 0.5f)
                    chevron.lineTo(left + box * 0.625f, top + box * 0.75f)
                    drawPath(
                        path = chevron,
                        color = JellybeamTheme.Grigio,
                        alpha = chevronAlpha,
                        style = Stroke(width = MenuSpine.CHEVRON_STROKE.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round),
                    )
                }
            },
    ) {
        Box(Modifier.fillMaxSize().graphicsLayer { alpha = drawerContentAlpha(open.value) }) {
            // docs/07 §5: the lockup composes only while the panel shows, so the closed spine costs no image.
            if (isOpen || animating) {
                // docs/07 §5: the lockup is centred in the 14..56dp header band, so the logo's centre sits at 35dp.
                Box(Modifier.padding(top = HEADER_TOP, start = LIST_START + 6.dp).height(HEADER_HEIGHT), contentAlignment = Alignment.CenterStart) {
                    JellybeamHeaderLockup(mascotHeight = 31.dp, wordmarkSize = 19.sp)
                }
            }
            // docs/07 §5: the list scrolls a row ahead and keeps the focused row out of the title-safe strip.
            val marginPx = with(LocalDensity.current) { (LIST_BOTTOM_PADDING + DRAWER_ROW_HEIGHT).toPx() }
            val plainSpec = remember(marginPx) { ringClearBringIntoViewSpec(marginPx) }
            val scroll = rememberScrollState()
            val accent = LocalAccent.current
            val bar = remember { DrawerBar() }
            // Each row's (top, bottom) in list content coordinates, written on placement.
            val rowSpans = remember { mutableStateMapOf<Int, Pair<Float, Float>>() }
            val target = rowSpans[lastFocused]?.takeIf { panelHasFocus }
            // docs/07 §5: the bar glides from row to row; it appears in place and snaps when the rows themselves move.
            LaunchedEffect(lastFocused, target) {
                if (target == null) {
                    bar.shown = false
                    return@LaunchedEffect
                }
                val (top, bottom) = target
                val slide = bar.shown && bar.index != lastFocused
                bar.index = lastFocused
                bar.shown = true
                if (slide) {
                    withContext(FullMotion) {
                        launch { bar.bottom.animateTo(bottom, tween(BAR_SLIDE_MS, easing = FastOutSlowInEasing)) }
                        bar.top.animateTo(top, tween(BAR_SLIDE_MS, easing = FastOutSlowInEasing))
                    }
                } else {
                    bar.top.snapTo(top)
                    bar.bottom.snapTo(bottom)
                }
            }
            CompositionLocalProvider(LocalBringIntoViewSpec provides plainSpec) {
                Column(
                    modifier = Modifier
                        .fillMaxSize()
                        .padding(top = LIST_VIEWPORT_TOP)
                        .drawWithContent {
                            drawContent()
                            if (scroll.value > 0) drawRect(JellybeamTheme.Hairline, size = Size(size.width, MenuSpine.HAIRLINE.toPx().coerceAtLeast(1f)))
                        }
                        .onFocusChanged { panelHasFocus = it.hasFocus }
                        .verticalScroll(scroll)
                        .padding(start = LIST_START, end = LIST_END, top = LIST_TOP_PADDING, bottom = LIST_BOTTOM_PADDING)
                        .drawBehind {
                            if (bar.shown) {
                                val top = bar.top.value
                                drawRoundRect(
                                    color = accent.accent,
                                    topLeft = Offset(0f, top),
                                    size = Size(size.width, bar.bottom.value - top),
                                    cornerRadius = CornerRadius(ROW_CORNER.toPx()),
                                )
                            }
                        },
                ) {
                    // docs/07 §5: rows compose only while the panel shows, so a closed spine on every layer costs nothing.
                    // Positional rows: a fold toggle keeps the focused slot's node, so focus stays on it.
                    if (isOpen || animating) entries.forEachIndexed { index, entry ->
                        entry.header?.let { DrawerSectionLabel(it) }
                        if (entry.divider) DrawerDivider()
                        DrawerRow(
                            entry = entry,
                            enabled = isOpen,
                            bar = bar,
                            rowTop = { rowSpans[index]?.first ?: 0f },
                            modifier = Modifier
                                .focusRequester(requesterAt(index))
                                .onFocusChanged { if (it.isFocused) lastFocused = index }
                                .onPlaced {
                                    val top = it.positionInParent().y
                                    val span = top to top + it.size.height
                                    if (rowSpans[index] != span) rowSpans[index] = span
                                },
                            onClick = { onSelect(entry) },
                        )
                    }
                }
            }
        }
    }
}

/** A drawer group label (docs/07 §5): Grigio caps, 26.5dp tall with the text on its bottom edge; not focusable. */
@Composable
private fun DrawerSectionLabel(text: String) {
    BasicText(
        text = text.uppercaseUi(),
        maxLines = 1,
        overflow = TextOverflow.Ellipsis,
        modifier = Modifier
            .height(LABEL_HEIGHT)
            .padding(start = 9.dp, top = 12.dp, bottom = 4.dp)
            .wrapContentHeight(Alignment.Bottom, unbounded = true),
        style = archivo(JellybeamTheme.Grigio, 10.sp, FontWeight.SemiBold, letterSpacing = 0.14.em),
    )
}

/** docs/07 §5: the hairline that opens the group after the libraries; 1px, inset 9dp, 6dp clear above and below. */
@Composable
private fun DrawerDivider() {
    Canvas(Modifier.fillMaxWidth().height(DIVIDER_HEIGHT).padding(horizontal = 9.dp)) {
        drawRect(JellybeamTheme.Hairline, topLeft = Offset(0f, center.y), size = Size(size.width, MenuSpine.HAIRLINE.toPx().coerceAtLeast(1f)))
    }
}

/** The drawer's one focus bar (docs/07 §5), in list content coordinates; rows read it at draw time only. */
private class DrawerBar {
    val top = Animatable(0f)
    val bottom = Animatable(0f)
    var shown by mutableStateOf(false)
    var index by mutableIntStateOf(-1)
}

/** docs/07 §5: the band of a row the focus bar covers, in row coordinates; (0, 0) when it misses. */
internal fun barSpanInRow(rowTop: Float, rowHeight: Float, barTop: Float, barBottom: Float): Pair<Float, Float> {
    val from = (barTop - rowTop).coerceIn(0f, rowHeight)
    val to = (barBottom - rowTop).coerceIn(0f, rowHeight)
    return if (to > from) from to to else 0f to 0f
}

/**
 * One drawer row, styled per docs/07 §5. `enabled` follows the drawer's open state, since `clickable`'s
 * `enabled` also gates focusability and a closing row must drop out of focus search.
 */
@Composable
private fun DrawerRow(
    entry: DrawerEntry,
    enabled: Boolean,
    bar: DrawerBar,
    rowTop: () -> Float,
    modifier: Modifier = Modifier,
    onClick: () -> Unit,
) {
    var focused by remember { mutableStateOf(false) }
    // docs/07 §5: measured while unfocused (the marquee lays out unbounded), so only a cut-off label ever scrolls.
    var labelOverflows by remember(entry.label) { mutableStateOf(false) }
    val accent = LocalAccent.current
    val marked = entry.isCurrent && !entry.dotAtEnd
    val rest = when {
        !entry.closes -> JellybeamTheme.Grigio
        marked -> JellybeamTheme.Panna
        else -> JellybeamTheme.Panna2
    }
    val marquee = focused && labelOverflows
    fun span(height: Float) = if (bar.shown) barSpanInRow(rowTop(), height, bar.top.value, bar.bottom.value) else 0f to 0f

    Box(
        modifier = modifier
            .fillMaxWidth()
            .height(drawerRowHeight(entry))
            .onFocusChanged { focused = it.isFocused }
            .clickable(interactionSource = null, indication = null, enabled = enabled, onClick = onClick),
    ) {
        // docs/07 §5: the row drawn twice, rest ink outside the bar and on-accent ink inside it, so text stays crisp as the bar glides.
        DrawerRowContent(
            entry, drawerRowPaint(focused = false, rest, accent), currentDot = if (marked) accent.accentInk else null, marked, marquee,
            onOverflow = { if (!focused) labelOverflows = it },
            modifier = Modifier.drawWithContent {
                val (from, to) = span(size.height)
                clipRect(top = from, bottom = to, clipOp = ClipOp.Difference) { this@drawWithContent.drawContent() }
            },
        )
        DrawerRowContent(
            entry, drawerRowPaint(focused = true, rest, accent), currentDot = null, marked, marquee,
            onOverflow = {},
            modifier = Modifier.drawWithContent {
                val (from, to) = span(size.height)
                if (to > from) clipRect(top = from, bottom = to) { this@drawWithContent.drawContent() }
            },
        )
    }
}

/** A drawer row's icon, label and dots in one [paint] (docs/07 §5); weight follows the current page only. */
@Composable
private fun DrawerRowContent(
    entry: DrawerEntry,
    paint: DrawerRowPaint,
    currentDot: Color?,
    marked: Boolean,
    marquee: Boolean,
    onOverflow: (Boolean) -> Unit,
    modifier: Modifier,
) {
    Row(
        modifier = modifier
            .fillMaxSize()
            .drawBehind {
                if (currentDot != null) drawCircle(currentDot, CURRENT_DOT.toPx() / 2f, Offset(CURRENT_DOT.toPx() / 2f, center.y))
                if (entry.dotAtEnd) {
                    val r = END_DOT.toPx() / 2f
                    drawCircle(paint.endDot, r, Offset(size.width - ROW_PADDING.toPx() - r, center.y))
                }
            }
            .padding(horizontal = ROW_PADDING),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(9.dp),
    ) {
        GlyphIcon(entry.glyph, paint.ink, 13.dp)
        Column(modifier = Modifier.weight(1f).padding(end = if (entry.dotAtEnd) END_DOT_ROOM else 0.dp)) {
            BasicText(
                text = entry.label,
                maxLines = 1,
                overflow = if (marquee) TextOverflow.Clip else TextOverflow.Ellipsis,
                modifier = if (marquee) Modifier.basicMarquee(iterations = 1) else Modifier,
                onTextLayout = { onOverflow(it.hasVisualOverflow) },
                // docs/07 §5: tracking 0, not the house -0.01em, which squeezed the drawer's words.
                style = archivo(paint.ink, 13.sp, if (marked) FontWeight.Bold else FontWeight.Medium, letterSpacing = 0.sp),
            )
            if (entry.subline != null) {
                BasicText(
                    text = entry.subline,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    style = archivo(paint.subInk, 11.sp, FontWeight.Normal, letterSpacing = 0.sp),
                )
            }
        }
    }
}

/** A drawer row's inks on the panel or on the focus bar (docs/07 §5). */
internal data class DrawerRowPaint(val ink: Color, val subInk: Color, val endDot: Color)

/** docs/07 §5: [rest] ink on the panel, on-accent inks on the bar. */
internal fun drawerRowPaint(focused: Boolean, rest: Color, accent: AccentScheme): DrawerRowPaint =
    if (focused) DrawerRowPaint(accent.onAccent, accent.onAccentMuted, accent.onAccent)
    else DrawerRowPaint(rest, PannaB3, accent.accentInk)
