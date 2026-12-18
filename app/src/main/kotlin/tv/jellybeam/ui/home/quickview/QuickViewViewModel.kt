package tv.jellybeam.ui.home.quickview

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Job
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import tv.jellybeam.data.CoreGateway
import tv.jellybeam.data.SettingsStore
import tv.jellybeam.data.runCatchingCancellable
import tv.jellybeam.i18n.UiStrings
import tv.jellybeam.player.PlaybackActivity
import tv.jellybeam.ui.home.common.HomeFeed
import tv.jellybeam.ui.home.common.HomeFeedState
import tv.jellybeam.ui.home.common.reuseIfUnchanged
import uniffi.jellybeam_core.GridSort
import uniffi.jellybeam_core.GridSortField
import uniffi.jellybeam_core.HomeLayout
import uniffi.jellybeam_core.HomeSnapshot
import uniffi.jellybeam_core.LibraryGridPrefs
import uniffi.jellybeam_core.NewGroup
import uniffi.jellybeam_core.QuickViewHome
import uniffi.jellybeam_core.SavedShuffleSource
import uniffi.jellybeam_core.Settings
import uniffi.jellybeam_core.ShuffleKind
import uniffi.jellybeam_core.ShufflePick
import uniffi.jellybeam_core.ShuffleSource
import uniffi.jellybeam_core.ShuffleSourceRef
import uniffi.jellybeam_core.WatchedFilter

/** docs/32 §2: everything QuickView draws: the shared feed's chrome and record, and the open chooser's sources (`null` while closed). */
internal data class QuickViewUiState(val feed: HomeFeedState<QuickViewHome>, val chooser: List<ShuffleSource>?)

/** The record before the first snapshot: not ready, so the screen draws its skeleton (docs/32 §3). */
internal val EMPTY_QUICK_VIEW = QuickViewHome(
    ready = false,
    board = emptyList(),
    caughtUp = emptyList(),
    newMovies = NewGroup(emptyList(), more = false),
    newShows = NewGroup(emptyList(), more = false),
    chips = emptyList(),
    movieNight = false,
    libraries = emptyList(),
    hasShuffleSources = false,
    lastShuffle = null,
    lastShuffleName = null,
    accountKey = "",
)

/**
 * docs/32 §2: QuickView's one owner: the shared [HomeFeed] plus one job that loads sources, runs a pick or opens Movie night.
 * [launch] starts playback (`PlaybackActivity.launch` in production).
 */
internal class QuickViewViewModel(
    private val gateway: CoreGateway,
    strings: UiStrings,
    private val settingsStore: SettingsStore,
    private val launch: (itemId: String, fromStart: Boolean) -> Unit = { id, fromStart -> PlaybackActivity.launch(id, fromStart) },
) : ViewModel() {

    private val feed = HomeFeed(
        scope = viewModelScope,
        gateway = gateway,
        layout = HomeLayout.QUICK_VIEW,
        initialContent = EMPTY_QUICK_VIEW,
        // docs/32 §2: the cold-start prefetch belongs to Home, never to QuickView.
        launchWarmup = null,
        strings = strings,
        extract = { (it as? HomeSnapshot.QuickView)?.home },
        reduce = ::reduceQuickView,
    )

    private val _chooser = MutableStateFlow<List<ShuffleSource>?>(null)

    /** docs/32 §1.8: a new request or going inactive cancels it, so a stale load or pick never publishes or plays. */
    private var shuffleJob: Job? = null

    val state: StateFlow<QuickViewUiState> = combine(feed.state, _chooser, ::QuickViewUiState)
        .stateIn(viewModelScope, SharingStarted.Eagerly, QuickViewUiState(feed.state.value, _chooser.value))

    fun setActive(active: Boolean) {
        feed.setActive(active)
        if (!active) closeChooser()
    }

    /** docs/32 §1.8: OK on Shuffle reads the sources and opens the chooser on them; none leaves it closed. */
    fun openChooser() = restart { loadSources() }

    /** docs/32 §1.8: one pick at a time; a pick closes the chooser, saves [source] and plays, nothing reloads the list. */
    fun pick(source: ShuffleSourceRef) {
        if (shuffleJob?.isActive == true) return
        restart {
            val pick = pickFrom(source) ?: return@restart loadSources()
            _chooser.value = null
            saveSource(source)
            launch(pick.itemId, pick.startFromBeginning)
        }
    }

    /** docs/32 §1.8: Left or Back closes the chooser and drops a running pick. */
    fun closeChooser() {
        shuffleJob?.cancel()
        _chooser.value = null
    }

    /** Focus left Shuffle before its sources arrived: the load stops, so no chooser opens behind the user. */
    fun shuffleBlurred() {
        if (_chooser.value == null) shuffleJob?.cancel()
    }

    /** docs/32 §1.3: Random episode picks through Shuffle's core function and saves no source. */
    fun randomEpisode(seriesId: String) =
        restart { pickFrom(ShuffleSourceRef(ShuffleKind.SERIES, seriesId))?.let { launch(it.itemId, it.startFromBeginning) } }

    /**
     * docs/32 §1.9: an All page ([viewId], the core's id) opens with [preset] applied to its saved sort and filters;
     * the prefs land before [open] so Library's first read sees them, and a failed write still opens the page.
     */
    fun openPage(viewId: String, preset: (LibraryGridPrefs) -> LibraryGridPrefs, open: () -> Unit) = restart {
        runCatchingCancellable { gateway.setLibraryGridPrefs(viewId, preset(gateway.getLibraryGridPrefs(viewId))) }
        open()
    }

    /** docs/32 §1.3: a play button plays at once and drops a pending pick, so one thing plays. */
    fun play(itemId: String, fromStart: Boolean) {
        shuffleJob?.cancel()
        launch(itemId, fromStart)
    }

    private fun restart(block: suspend () -> Unit) {
        shuffleJob?.cancel()
        shuffleJob = viewModelScope.launch { block() }
    }

    private suspend fun loadSources() {
        _chooser.value = runCatchingCancellable { gateway.quickViewShuffleSources() }.getOrDefault(emptyList()).ifEmpty { null }
    }

    /** "Nothing pickable" and "failed" are both `null`: either way the chooser reloads (docs/32 §1.8). */
    private suspend fun pickFrom(source: ShuffleSourceRef): ShufflePick? = runCatchingCancellable { gateway.quickViewPick(source) }.getOrNull()

    private fun saveSource(source: ShuffleSourceRef) {
        val accountKey = feed.state.value.content.accountKey
        viewModelScope.launch(start = CoroutineStart.UNDISPATCHED) {
            // docs/32 §1.8: the pick already played, so its source persists and refreshes even if the screen goes.
            withContext(NonCancellable) {
                settingsStore.update { it.withShuffleSource(accountKey, source) }
                feed.markDirty()
            }
        }
    }
}

/** docs/32 §1.8: [source] becomes [accountKey]'s saved Shuffle source; other accounts' entries stay. */
internal fun Settings.withShuffleSource(accountKey: String, source: ShuffleSourceRef): Settings {
    val others = quickview.shuffleSources.filter { it.accountKey != accountKey }
    return copy(quickview = quickview.copy(shuffleSources = others + SavedShuffleSource(accountKey, source)))
}

/** Every section diffed against held state, so a no-op refresh hands Compose the same instances. */
private fun reduceQuickView(current: QuickViewHome, incoming: QuickViewHome): QuickViewHome = QuickViewHome(
    ready = incoming.ready,
    board = reuseIfUnchanged(current.board, incoming.board),
    caughtUp = reuseIfUnchanged(current.caughtUp, incoming.caughtUp),
    newMovies = reuseIfUnchanged(current.newMovies, incoming.newMovies),
    newShows = reuseIfUnchanged(current.newShows, incoming.newShows),
    chips = reuseIfUnchanged(current.chips, incoming.chips),
    movieNight = incoming.movieNight,
    libraries = reuseIfUnchanged(current.libraries, incoming.libraries),
    hasShuffleSources = incoming.hasShuffleSources,
    lastShuffle = reuseIfUnchanged(current.lastShuffle, incoming.lastShuffle),
    lastShuffleName = incoming.lastShuffleName,
    accountKey = incoming.accountKey,
).let { reuseIfUnchanged(current, it) }

internal class QuickViewViewModelFactory(
    private val gateway: CoreGateway,
    private val strings: UiStrings,
    private val settingsStore: SettingsStore,
) : ViewModelProvider.Factory {
    @Suppress("UNCHECKED_CAST")
    override fun <T : ViewModel> create(modelClass: Class<T>): T {
        require(modelClass.isAssignableFrom(QuickViewViewModel::class.java))
        return QuickViewViewModel(gateway, strings, settingsStore) as T
    }
}

/** docs/32 §1.7: Movie night opens unwatched and ending by [endsByMs], its other saved sort and filters kept. */
internal fun movieNightPrefs(prefs: LibraryGridPrefs, endsByMs: Long) =
    prefs.copy(filters = prefs.filters.copy(watched = WatchedFilter.UNWATCHED, endsByMs = endsByMs))

/** docs/32 §1.6: More opens newest added first and unwatched, with no deadline; other saved filters kept. */
internal fun newestPrefs(prefs: LibraryGridPrefs) =
    LibraryGridPrefs(GridSort(GridSortField.DATE_ADDED, descending = true), prefs.filters.copy(watched = WatchedFilter.UNWATCHED, endsByMs = null))
