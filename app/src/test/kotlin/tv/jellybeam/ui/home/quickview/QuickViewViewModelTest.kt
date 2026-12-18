package tv.jellybeam.ui.home.quickview

import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import tv.jellybeam.MainDispatcherRule
import tv.jellybeam.data.CoreGateway
import tv.jellybeam.data.FakeCoreGateway
import tv.jellybeam.data.SettingsStore
import tv.jellybeam.data.defaultTestSettings
import tv.jellybeam.i18n.ResourceUiStrings
import uniffi.jellybeam_core.ChangeEvent
import uniffi.jellybeam_core.Decade
import uniffi.jellybeam_core.GridFilters
import uniffi.jellybeam_core.GridSort
import uniffi.jellybeam_core.GridSortField
import uniffi.jellybeam_core.HomeLayout
import uniffi.jellybeam_core.HomeSnapshot
import uniffi.jellybeam_core.LibraryGridPrefs
import uniffi.jellybeam_core.SavedShuffleSource
import uniffi.jellybeam_core.Settings
import uniffi.jellybeam_core.ShuffleKind
import uniffi.jellybeam_core.ShufflePick
import uniffi.jellybeam_core.ShuffleSource
import uniffi.jellybeam_core.ShuffleSourceRef
import uniffi.jellybeam_core.StatusFilter
import uniffi.jellybeam_core.WatchedFilter

private const val ACCOUNT = "acct-test"
private val source = ShuffleSourceRef(ShuffleKind.COLLECTION, "col-1")
private val otherAccountEntry = SavedShuffleSource("acct-other", ShuffleSourceRef(ShuffleKind.GENRE, "genre-x"))

/**
 * The gateway calls QuickView makes, in order. A pick waits at [pickGate] as the blocking core call does, so a test
 * decides what happens while it runs; the core's pick saves nothing (quickview.rs `quickview_pick`), so only
 * [setSettings] records a saved source.
 */
private class QuickViewGateway(val fake: FakeCoreGateway = FakeCoreGateway()) : CoreGateway by fake {
    val calls = mutableListOf<String>()
    val picks = mutableListOf<ShuffleSourceRef>()
    val writes = mutableListOf<Settings>()
    var pickGate = CompletableDeferred<ShufflePick?>()
    var sourcesGate: CompletableDeferred<Unit>? = null
    var settings: Settings = defaultTestSettings().let { it.copy(quickview = it.quickview.copy(shuffleSources = listOf(otherAccountEntry))) }
    val events = MutableSharedFlow<ChangeEvent>(extraBufferCapacity = 8)

    override suspend fun homeSnapshot(layout: HomeLayout): HomeSnapshot {
        calls += "homeSnapshot"
        return HomeSnapshot.QuickView(
            EMPTY_QUICK_VIEW.copy(ready = true, hasShuffleSources = true, accountKey = ACCOUNT),
        )
    }

    override suspend fun quickViewShuffleSources(): List<ShuffleSource> {
        calls += "shuffleSources"
        sourcesGate?.await()
        return listOf(ShuffleSource(source, "Alpha", 2u, 0u))
    }

    override suspend fun quickViewPick(source: ShuffleSourceRef): ShufflePick? {
        calls += "pick"
        picks += source
        return pickGate.await()
    }

    override suspend fun getSettings(): Settings = settings

    override suspend fun setSettings(settings: Settings) {
        calls += "setSettings"
        writes += settings
        this.settings = settings
    }

    override suspend fun isSyncing(): Boolean = false

    override fun changeEvents(): Flow<ChangeEvent> = events
}

@OptIn(ExperimentalCoroutinesApi::class)
class QuickViewViewModelTest {
    @get:Rule
    val mainDispatcherRule = MainDispatcherRule()

    private class Rig(val gateway: QuickViewGateway, val vm: QuickViewViewModel, val launches: MutableList<Pair<String, Boolean>>)

    /** The feed polls forever, so the view model's scope is cancelled before `runTest` ends. */
    private fun TestScope.withViewModel(gateway: QuickViewGateway = QuickViewGateway(), block: Rig.() -> Unit) {
        val launches = mutableListOf<Pair<String, Boolean>>()
        val vm = QuickViewViewModel(gateway, ResourceUiStrings.default, SettingsStore(gateway, backgroundScope)) { id, fromStart ->
            launches += id to fromStart
        }
        try {
            vm.setActive(true)
            runCurrent()
            Rig(gateway, vm, launches).block()
        } finally {
            vm.viewModelScope.cancel()
        }
    }

    @Test
    fun `a chooser pick plays its episode once, saves the source for this account, then refreshes`() = runTest {
        withViewModel {
            vm.openChooser()
            runCurrent()
            assertEquals(listOf(ShuffleSource(source, "Alpha", 2u, 0u)), vm.state.value.chooser)

            vm.pick(source)
            vm.pick(source)
            runCurrent()
            assertEquals("one pick for a double OK", listOf(source), gateway.picks)
            assertEquals(emptyList<Pair<String, Boolean>>(), launches)

            gateway.pickGate.complete(ShufflePick("ep-1", false))
            runCurrent()
            assertEquals(listOf("ep-1" to false), launches)
            assertEquals(
                listOf(otherAccountEntry, SavedShuffleSource(ACCOUNT, source)),
                gateway.writes.single().quickview.shuffleSources,
            )
            val written = gateway.calls.indexOf("setSettings")
            advanceTimeBy(1_000)
            runCurrent()
            assertTrue("a snapshot is read after the write: ${gateway.calls}", gateway.calls.drop(written + 1).contains("homeSnapshot"))
            assertNull(vm.state.value.chooser)
            assertEquals(listOf("ep-1" to false), launches)
        }
    }

    @Test
    fun `a pick that returns after the screen went inactive plays and saves nothing`() = runTest {
        withViewModel {
            vm.openChooser()
            runCurrent()
            vm.pick(source)
            runCurrent()
            vm.setActive(false)
            gateway.pickGate.complete(ShufflePick("ep-1", false))
            runCurrent()
            assertEquals(emptyList<Pair<String, Boolean>>(), launches)
            assertEquals(emptyList<Settings>(), gateway.writes)
            assertNull(vm.state.value.chooser)
        }
    }

    @Test
    fun `closing the chooser drops a running pick`() = runTest {
        withViewModel {
            vm.openChooser()
            runCurrent()
            vm.pick(source)
            runCurrent()
            vm.closeChooser()
            gateway.pickGate.complete(ShufflePick("ep-1", false))
            runCurrent()
            assertEquals(emptyList<Pair<String, Boolean>>(), launches)
            assertEquals(emptyList<Settings>(), gateway.writes)
            assertNull(vm.state.value.chooser)
        }
    }

    @Test
    fun `a pick that finds nothing reloads the list and keeps the chooser open`() = runTest {
        withViewModel {
            vm.openChooser()
            runCurrent()
            vm.pick(source)
            gateway.pickGate.complete(null)
            runCurrent()
            assertEquals(listOf("shuffleSources", "pick", "shuffleSources"), gateway.calls.filter { it != "homeSnapshot" && it != "setSettings" })
            assertEquals(listOf(ShuffleSource(source, "Alpha", 2u, 0u)), vm.state.value.chooser)
            assertEquals(emptyList<Pair<String, Boolean>>(), launches)
            assertEquals(emptyList<Settings>(), gateway.writes)
        }
    }

    @Test
    fun `focus leaving Shuffle before its sources arrive opens no chooser`() = runTest {
        withViewModel {
            gateway.sourcesGate = CompletableDeferred()
            vm.openChooser()
            runCurrent()
            vm.shuffleBlurred()
            gateway.sourcesGate!!.complete(Unit)
            runCurrent()
            assertNull(vm.state.value.chooser)
        }
    }

    @Test
    fun `a movie pick plays from the beginning and an episode pick resumes`() = runTest {
        withViewModel {
            vm.pick(source)
            runCurrent()
            gateway.pickGate.complete(ShufflePick("film-1", true))
            runCurrent()
            assertEquals(listOf("film-1" to true), launches)
        }
        withViewModel {
            vm.pick(source)
            runCurrent()
            gateway.pickGate.complete(ShufflePick("ep-1", false))
            runCurrent()
            assertEquals(listOf("ep-1" to false), launches)
        }
    }

    @Test
    fun `Random episode passes the pick's start flag through`() = runTest {
        withViewModel {
            vm.randomEpisode("series-s")
            runCurrent()
            gateway.pickGate.complete(ShufflePick("film-r", true))
            runCurrent()
            assertEquals(listOf("film-r" to true), launches)
        }
    }

    @Test
    fun `a row's Random episode picks from its series and plays without saving a source`() = runTest {
        withViewModel {
            vm.randomEpisode("series-s")
            runCurrent()
            assertEquals(listOf(ShuffleSourceRef(ShuffleKind.SERIES, "series-s")), gateway.picks)
            gateway.pickGate.complete(ShufflePick("ep-r", false))
            runCurrent()
            assertEquals(listOf("ep-r" to false), launches)
            assertEquals(emptyList<Settings>(), gateway.writes)
        }
    }

    @Test
    fun `a new Shuffle request cancels a running Random episode`() = runTest {
        withViewModel {
            vm.randomEpisode("series-s")
            runCurrent()
            vm.openChooser()
            gateway.pickGate.complete(ShufflePick("ep-r", false))
            runCurrent()
            assertEquals(emptyList<Pair<String, Boolean>>(), launches)
            assertEquals(listOf(ShuffleSource(source, "Alpha", 2u, 0u)), vm.state.value.chooser)
        }
    }

    @Test
    fun `Movie night keeps its saved sort and genre, sets unwatched and the deadline, and opens after the write`() = runTest {
        val sort = GridSort(GridSortField.RUNTIME, descending = true)
        val saved = GridFilters(watched = WatchedFilter.WATCHED, genre = "Drama", decade = Decade.D1990S, status = StatusFilter.ANY)
        val fake = FakeCoreGateway(libraryGridPrefsByView = mutableMapOf("quickview:movies" to LibraryGridPrefs(sort, saved)))
        val deadline = 1_800_000_000_000L
        withViewModel(QuickViewGateway(fake)) {
            fake.setLibraryGridPrefsGate = CompletableDeferred()
            var opened = 0
            vm.openPage("quickview:movies", { movieNightPrefs(it, deadline) }) { opened++ }
            runCurrent()
            assertEquals("not opened while the prefs write runs", 0, opened)

            fake.setLibraryGridPrefsGate!!.complete(Unit)
            runCurrent()
            assertEquals(1, opened)
            assertEquals(
                FakeCoreGateway.SetLibraryGridPrefsCall(
                    "quickview:movies",
                    LibraryGridPrefs(sort, saved.copy(watched = WatchedFilter.UNWATCHED, endsByMs = deadline)),
                ),
                fake.setLibraryGridPrefsCalls.single(),
            )
        }
    }

    @Test
    fun `More opens newest added first and unwatched, drops the deadline, keeps the genre`() {
        val saved = LibraryGridPrefs(
            GridSort(GridSortField.NAME, descending = false),
            GridFilters(watched = WatchedFilter.WATCHED, genre = "Drama", decade = null, status = StatusFilter.ANY, endsByMs = 1L),
        )
        assertEquals(
            LibraryGridPrefs(
                GridSort(GridSortField.DATE_ADDED, descending = true),
                GridFilters(watched = WatchedFilter.UNWATCHED, genre = "Drama", decade = null, status = StatusFilter.ANY, endsByMs = null),
            ),
            newestPrefs(saved),
        )
    }

    @Test
    fun `a play button plays at once and drops a pending Random episode`() = runTest {
        withViewModel {
            vm.randomEpisode("series-s")
            runCurrent()
            vm.play("ep-2", fromStart = true)
            gateway.pickGate.complete(ShufflePick("ep-r", false))
            runCurrent()
            assertEquals(listOf("ep-2" to true), launches)
        }
    }
}
