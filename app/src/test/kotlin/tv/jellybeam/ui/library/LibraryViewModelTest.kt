package tv.jellybeam.ui.library

import androidx.lifecycle.ViewModelStore
import tv.jellybeam.MainDispatcherRule
import tv.jellybeam.data.CoreGateway
import tv.jellybeam.data.FakeCoreGateway
import tv.jellybeam.ui.cards.testCard
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import uniffi.jellybeam_core.Card
import uniffi.jellybeam_core.ChangeEvent
import uniffi.jellybeam_core.Decade
import uniffi.jellybeam_core.GridCounts
import uniffi.jellybeam_core.GridFilters
import uniffi.jellybeam_core.GridGroup
import uniffi.jellybeam_core.GridSort
import uniffi.jellybeam_core.GridSortField
import uniffi.jellybeam_core.LibraryGridPrefs
import uniffi.jellybeam_core.LiveSort
import uniffi.jellybeam_core.StatusFilter
import uniffi.jellybeam_core.ViewKind
import uniffi.jellybeam_core.ViewSnapshot
import uniffi.jellybeam_core.WatchedFilter

private fun noFilters(): GridFilters = GridFilters(
    watched = WatchedFilter.ANY,
    genre = null,
    decade = null,
    status = StatusFilter.ANY,
)

/** docs/16 §4.6: the library grid's first read, 64 rows at 8 columns. */
private val FIRST_PAGE = GridPaging.firstPageSize(GRID_COLUMNS)

private fun nameAsc(): GridSort = GridSort(GridSortField.NAME, descending = false)

class LibraryViewModelTest {

    @get:Rule
    val mainDispatcherRule = MainDispatcherRule()

    /**
     * docs/16 §4.6, docs/17 §6: [LibraryViewModel.changeRefreshScheduler]'s `while(true)` loop
     * (non-live views only) must be cancelled before `runTest` ends or its cleanup phase hangs
     * advancing virtual time forever; use `runCurrent()`, never `advanceUntilIdle()`, mid-test.
     * CHANNEL/CHANNEL_FOLDER views never create the scheduler, so those tests build the
     * ViewModel directly, unwrapped.
     */
    private inline fun withLibraryViewModel(
        gateway: CoreGateway,
        view: ViewSnapshot,
        block: (LibraryViewModel) -> Unit,
    ) {
        val viewModel = LibraryViewModel(gateway, view, CoroutineScope(SupervisorJob() + Dispatchers.Main))
        // On screen: a hidden library only marks itself dirty (docs/16 §4.6).
        viewModel.setActive(true)
        try {
            block(viewModel)
        } finally {
            val store = ViewModelStore()
            store.put("library", viewModel)
            store.clear()
        }
    }

    @Test
    fun `loads the first bounded page with default sort and filters`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val items = listOf(testCard(id = "b", name = "Beta"), testCard(id = "a", name = "Alpha"))
        val gateway = FakeCoreGateway(libraryGridByView = mapOf("view-1" to items))

        withLibraryViewModel(gateway, view) { viewModel ->
            assertEquals(items, viewModel.state.value.items)
            assertFalse(viewModel.state.value.isLoading)

            val call = gateway.libraryGridCalls.single()
            assertEquals("view-1", call.viewId)
            assertEquals(nameAsc(), call.sort)
            assertEquals(noFilters(), call.filters)
            assertEquals(0u, call.offset)
            assertEquals(FIRST_PAGE.toUInt(), call.limit)
        }
    }

    @Test
    fun `prefs are loaded before the first query and used in it`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val savedSort = GridSort(GridSortField.YEAR, descending = true)
        val savedFilters = noFilters().copy(watched = WatchedFilter.UNWATCHED)
        val gateway = FakeCoreGateway(
            libraryGridByView = mapOf("view-1" to emptyList()),
            libraryGridPrefsByView = mutableMapOf("view-1" to LibraryGridPrefs(savedSort, savedFilters)),
        )

        withLibraryViewModel(gateway, view) { viewModel ->
            assertEquals(savedSort, viewModel.state.value.sort)
            assertEquals(savedFilters, viewModel.state.value.filters)

            val call = gateway.libraryGridCalls.single()
            assertEquals(savedSort, call.sort)
            assertEquals(savedFilters, call.filters)
        }
    }

    @Test
    fun `the favorites page loads its type options and filters by type`() = runTest {
        val view = ViewSnapshot(id = "favorites", name = "Favorites", kind = ViewKind.LIBRARY, collectionType = "favorites")
        val gateway = FakeCoreGateway(libraryGridByView = mapOf("favorites" to listOf(testCard(id = "a"))))
        gateway.favoriteItemTypesResult = listOf("Movie", "Episode")

        withLibraryViewModel(gateway, view) { viewModel ->
            assertEquals(listOf("Movie", "Episode"), viewModel.state.value.itemTypes)

            viewModel.setItemType("Episode")
            runCurrent()

            assertEquals("Episode", viewModel.state.value.filters.itemType)
        }
    }

    @Test
    fun `a saved type filter no favorite has any more is cleared and saved`() = runTest {
        val view = ViewSnapshot(id = "favorites", name = "Favorites", kind = ViewKind.LIBRARY, collectionType = "favorites")
        val gateway = FakeCoreGateway(
            libraryGridByView = mapOf("favorites" to listOf(testCard(id = "a"))),
            libraryGridPrefsByView = mutableMapOf("favorites" to LibraryGridPrefs(nameAsc(), noFilters().copy(itemType = "Episode"))),
        )
        gateway.favoriteItemTypesResult = listOf("Movie")

        withLibraryViewModel(gateway, view) { viewModel ->
            runCurrent()

            assertEquals(null, viewModel.state.value.filters.itemType)
            assertEquals(null, gateway.getLibraryGridPrefs("favorites").filters.itemType)
        }
    }

    @Test
    fun `a QuickView list re-queries on any upsert or removal`() = runTest {
        val view = ViewSnapshot(id = "quickview:band:under30", name = "Under 30 min", kind = ViewKind.LIBRARY, collectionType = "quickview")
        val fake = FakeCoreGateway(libraryGridByView = mapOf(view.id to listOf(testCard(id = "a"))))
        val changes = MutableSharedFlow<ChangeEvent>(extraBufferCapacity = 4)
        val gateway = object : CoreGateway by fake {
            override fun changeEvents(): Flow<ChangeEvent> = changes
        }

        withLibraryViewModel(gateway, view) {
            assertEquals(1, fake.libraryGridCalls.size)

            // A title that just arrived elsewhere may now belong to the list.
            changes.tryEmit(ChangeEvent.Upserted(ids = listOf("new-elsewhere"), libraryId = "films"))
            runCurrent()
            assertEquals(2, fake.libraryGridCalls.size)

            // Past the scheduler's 500 ms rest, so the removal gets its own refresh.
            advanceTimeBy(600)
            changes.tryEmit(ChangeEvent.Removed(ids = listOf("gone-elsewhere"), libraryId = "films"))
            runCurrent()
            assertEquals(3, fake.libraryGridCalls.size)
            // docs/16 §4.1: nothing draws a summary, rail or genre panel here, so none is read.
            assertEquals(0, fake.libraryGridCountsCalls.size)
            assertEquals(0, fake.libraryGridGroupsCalls.size)
            assertEquals(0, fake.libraryGenresCalls.size)
        }
    }

    @Test
    fun `a library view never asks for favorite types`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val gateway = FakeCoreGateway(libraryGridByView = mapOf("view-1" to listOf(testCard(id = "a"))))
        gateway.favoriteItemTypesResult = listOf("Movie")

        withLibraryViewModel(gateway, view) { viewModel ->
            assertEquals(emptyList<String>(), viewModel.state.value.itemTypes)
        }
    }

    @Test
    fun `the first load also fetches counts groups and genres`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val counts = GridCounts(filtered = 3uL, total = 5uL)
        val groups = listOf(GridGroup(key = "A", count = 3uL))
        val genres = listOf("Action", "Comedy")
        val gateway = FakeCoreGateway(
            libraryGridByView = mapOf("view-1" to listOf(testCard(id = "a"))),
            libraryGridCountsByView = mapOf("view-1" to counts),
            libraryGridGroupsByView = mapOf("view-1" to groups),
            libraryGenresByView = mapOf("view-1" to genres),
        )

        withLibraryViewModel(gateway, view) { viewModel ->
            assertEquals(counts, viewModel.state.value.counts)
            assertEquals(groups, viewModel.state.value.groups)
            assertEquals(genres, viewModel.state.value.genres)
            assertEquals(1, gateway.libraryGenresCalls.size)
        }
    }

    @Test
    fun `counts default to filtered equal to total equal to the list size`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val items = listOf(testCard(id = "a"), testCard(id = "b"))
        val gateway = FakeCoreGateway(libraryGridByView = mapOf("view-1" to items))

        withLibraryViewModel(gateway, view) { viewModel ->
            assertEquals(GridCounts(filtered = 2uL, total = 2uL), viewModel.state.value.counts)
        }
    }

    // ---- docs/16 §4.6: a null query result fails soft --------------------

    @Test
    fun `a refresh that returns null keeps the last good items counts groups and hasMore`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val items = listOf(testCard(id = "a", name = "Alpha"))
        val counts = GridCounts(filtered = 1uL, total = 1uL)
        val groups = listOf(GridGroup(key = "A", count = 1uL))
        val fake = FakeCoreGateway(
            libraryGridByView = mapOf("view-1" to items),
            libraryGridCountsByView = mapOf("view-1" to counts),
            libraryGridGroupsByView = mapOf("view-1" to groups),
        )
        val changes = MutableSharedFlow<ChangeEvent>(extraBufferCapacity = 4)
        val gateway = object : CoreGateway by fake {
            override fun changeEvents(): Flow<ChangeEvent> = changes
        }

        withLibraryViewModel(gateway, view) { viewModel ->
            assertEquals(items, viewModel.state.value.items)
            assertEquals(counts, viewModel.state.value.counts)
            assertEquals(groups, viewModel.state.value.groups)
            val hasMoreBefore = viewModel.state.value.hasMore

            fake.libraryGridFails = true
            changes.tryEmit(ChangeEvent.Refresh)
            runCurrent()

            assertEquals(items, viewModel.state.value.items)
            assertEquals(counts, viewModel.state.value.counts)
            assertEquals(groups, viewModel.state.value.groups)
            assertEquals(hasMoreBefore, viewModel.state.value.hasMore)
            assertFalse(viewModel.state.value.isLoading)
        }
    }

    @Test
    fun `a refresh that returns a genuinely empty list still clears the grid`() = runTest {
        // docs/16 §4.6: emptyList() (Some(vec![])) is a real result, not a failure -- replaces the
        // prior page.
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val items = listOf(testCard(id = "a", name = "Alpha"))
        val fake = FakeCoreGateway(libraryGridByView = mapOf("view-1" to items))
        val changes = MutableSharedFlow<ChangeEvent>(extraBufferCapacity = 4)
        val gateway = object : CoreGateway by fake {
            override fun changeEvents(): Flow<ChangeEvent> = changes
        }

        withLibraryViewModel(gateway, view) { viewModel ->
            assertEquals(items, viewModel.state.value.items)

            fake.libraryGridByView = mapOf("view-1" to emptyList())
            changes.tryEmit(ChangeEvent.Refresh)
            runCurrent()

            assertEquals(emptyList<Any>(), viewModel.state.value.items)
            assertFalse(viewModel.state.value.hasMore)
        }
    }

    @Test
    fun `a sort intent that fails at the gateway keeps prior items counts and groups but still applies the new sort`() = runTest {
        // Pins: requery() (sort/filter path) shares refresh()'s null-retention behavior (docs/16
        // §4.6).
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val items = listOf(testCard(id = "a", name = "Alpha"))
        val counts = GridCounts(filtered = 1uL, total = 1uL)
        val groups = listOf(GridGroup(key = "A", count = 1uL))
        val gateway = FakeCoreGateway(
            libraryGridByView = mapOf("view-1" to items),
            libraryGridCountsByView = mapOf("view-1" to counts),
            libraryGridGroupsByView = mapOf("view-1" to groups),
        )

        withLibraryViewModel(gateway, view) { viewModel ->
            assertEquals(items, viewModel.state.value.items)

            gateway.libraryGridFails = true
            viewModel.setSort(GridSortField.YEAR)
            runCurrent()

            // Sort applies synchronously in applyIntent, before the failed requery() runs.
            assertEquals(GridSort(GridSortField.YEAR, descending = true), viewModel.state.value.sort)
            assertEquals(items, viewModel.state.value.items)
            assertEquals(counts, viewModel.state.value.counts)
            assertEquals(groups, viewModel.state.value.groups)
        }
    }

    // ---- setSort ------------------------------------------------------------

    @Test
    fun `setSort on an inactive field activates it in its natural direction`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val gateway = FakeCoreGateway(libraryGridByView = mapOf("view-1" to emptyList()))

        withLibraryViewModel(gateway, view) { viewModel ->
            viewModel.setSort(GridSortField.YEAR)
            runCurrent()

            // Year's natural direction is descending (GridSummaryFormat.naturalDescending).
            assertEquals(GridSort(GridSortField.YEAR, descending = true), viewModel.state.value.sort)
        }
    }

    @Test
    fun `setSort on the already-active field flips its direction`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val gateway = FakeCoreGateway(libraryGridByView = mapOf("view-1" to emptyList()))

        withLibraryViewModel(gateway, view) { viewModel ->
            viewModel.setSort(GridSortField.NAME) // already active (Name asc is the default)
            runCurrent()
            assertEquals(GridSort(GridSortField.NAME, descending = true), viewModel.state.value.sort)

            viewModel.setSort(GridSortField.NAME)
            runCurrent()
            assertEquals(GridSort(GridSortField.NAME, descending = false), viewModel.state.value.sort)
        }
    }

    // ---- cycleWatched ---------------------------------------------------------

    @Test
    fun `cycleWatched on a Movies library wraps Any to Unwatched to Watched to Any, skipping Has unwatched`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val gateway = FakeCoreGateway(libraryGridByView = mapOf("view-1" to emptyList()))

        withLibraryViewModel(gateway, view) { viewModel ->
            viewModel.cycleWatched()
            runCurrent()
            assertEquals(WatchedFilter.UNWATCHED, viewModel.state.value.filters.watched)

            viewModel.cycleWatched()
            runCurrent()
            assertEquals(WatchedFilter.WATCHED, viewModel.state.value.filters.watched)

            viewModel.cycleWatched()
            runCurrent()
            assertEquals(WatchedFilter.ANY, viewModel.state.value.filters.watched)
        }
    }

    @Test
    fun `cycleWatched on a TV library wraps Any to Unwatched to Has unwatched to Watched to Any`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Shows", kind = ViewKind.LIBRARY, collectionType = "tvshows")
        val gateway = FakeCoreGateway(libraryGridByView = mapOf("view-1" to emptyList()))

        withLibraryViewModel(gateway, view) { viewModel ->
            viewModel.cycleWatched()
            runCurrent()
            assertEquals(WatchedFilter.UNWATCHED, viewModel.state.value.filters.watched)

            viewModel.cycleWatched()
            runCurrent()
            assertEquals(WatchedFilter.HAS_UNWATCHED, viewModel.state.value.filters.watched)

            viewModel.cycleWatched()
            runCurrent()
            assertEquals(WatchedFilter.WATCHED, viewModel.state.value.filters.watched)

            viewModel.cycleWatched()
            runCurrent()
            assertEquals(WatchedFilter.ANY, viewModel.state.value.filters.watched)
        }
    }

    // ---- setGenre / setDecade / cycleStatus ---------------------------------

    @Test
    fun `setGenre sets and clears the genre filter`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val gateway = FakeCoreGateway(libraryGridByView = mapOf("view-1" to emptyList()))

        withLibraryViewModel(gateway, view) { viewModel ->
            viewModel.setGenre("Comedy")
            runCurrent()
            assertEquals("Comedy", viewModel.state.value.filters.genre)

            viewModel.setGenre(null)
            runCurrent()
            assertNull(viewModel.state.value.filters.genre)
        }
    }

    @Test
    fun `setDecade sets and clears the decade filter`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val gateway = FakeCoreGateway(libraryGridByView = mapOf("view-1" to emptyList()))

        withLibraryViewModel(gateway, view) { viewModel ->
            viewModel.setDecade(Decade.D1990S)
            runCurrent()
            assertEquals(Decade.D1990S, viewModel.state.value.filters.decade)

            viewModel.setDecade(null)
            runCurrent()
            assertNull(viewModel.state.value.filters.decade)
        }
    }

    @Test
    fun `setEndsBy queries and saves the Movie night deadline, and Any clears it`() = runTest {
        val view = ViewSnapshot(id = "quickview:movies", name = "Movie night", kind = ViewKind.LIBRARY, collectionType = "movies")
        val gateway = FakeCoreGateway(libraryGridByView = mapOf(view.id to emptyList()))
        val deadline = 1_800_000_000_000L

        withLibraryViewModel(gateway, view) { viewModel ->
            viewModel.setEndsBy(deadline)
            runCurrent()
            assertEquals(deadline, gateway.libraryGridCalls.last().filters.endsByMs)
            assertEquals(deadline, gateway.setLibraryGridPrefsCalls.last().prefs.filters.endsByMs)

            viewModel.setEndsBy(null)
            runCurrent()
            assertNull(gateway.libraryGridCalls.last().filters.endsByMs)
            assertNull(gateway.setLibraryGridPrefsCalls.last().prefs.filters.endsByMs)
        }
    }

    @Test
    fun `resetSortAndFilters clears the Ends by deadline`() = runTest {
        val view = ViewSnapshot(id = "quickview:movies", name = "Movie night", kind = ViewKind.LIBRARY, collectionType = "movies")
        val gateway = FakeCoreGateway(libraryGridByView = mapOf(view.id to emptyList()))

        withLibraryViewModel(gateway, view) { viewModel ->
            viewModel.setEndsBy(1_800_000_000_000L)
            runCurrent()
            viewModel.resetSortAndFilters()
            runCurrent()
            assertNull(viewModel.state.value.filters.endsByMs)
            assertNull(gateway.setLibraryGridPrefsCalls.last().prefs.filters.endsByMs)
        }
    }

    @Test
    fun `cycleStatus wraps Any to Continuing to Ended to Any`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Shows", kind = ViewKind.LIBRARY, collectionType = "tvshows")
        val gateway = FakeCoreGateway(libraryGridByView = mapOf("view-1" to emptyList()))

        withLibraryViewModel(gateway, view) { viewModel ->
            viewModel.cycleStatus()
            runCurrent()
            assertEquals(StatusFilter.CONTINUING, viewModel.state.value.filters.status)

            viewModel.cycleStatus()
            runCurrent()
            assertEquals(StatusFilter.ENDED, viewModel.state.value.filters.status)

            viewModel.cycleStatus()
            runCurrent()
            assertEquals(StatusFilter.ANY, viewModel.state.value.filters.status)
        }
    }

    // ---- resetSortAndFilters -------------------------------------------------

    @Test
    fun `resetSortAndFilters restores defaults and persists them`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val gateway = FakeCoreGateway(libraryGridByView = mapOf("view-1" to emptyList()))

        withLibraryViewModel(gateway, view) { viewModel ->
            viewModel.setSort(GridSortField.YEAR)
            runCurrent()
            viewModel.cycleWatched()
            runCurrent()
            viewModel.setGenre("Comedy")
            runCurrent()

            viewModel.resetSortAndFilters()
            runCurrent()

            assertEquals(nameAsc(), viewModel.state.value.sort)
            assertEquals(noFilters(), viewModel.state.value.filters)

            val lastPersisted = gateway.setLibraryGridPrefsCalls.last()
            assertEquals("view-1", lastPersisted.viewId)
            assertEquals(nameAsc(), lastPersisted.prefs.sort)
            assertEquals(noFilters(), lastPersisted.prefs.filters)
        }
    }

    // ---- every intent persists exactly once and re-queries from offset 0 -----

    @Test
    fun `every intent persists exactly once per call and re-queries from offset 0`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Shows", kind = ViewKind.LIBRARY, collectionType = "tvshows")
        val gateway = FakeCoreGateway(libraryGridByView = mapOf("view-1" to emptyList()))

        withLibraryViewModel(gateway, view) { viewModel ->
            val persistedBefore = gateway.setLibraryGridPrefsCalls.size
            val queriesBefore = gateway.libraryGridCalls.size

            val intents: List<() -> Unit> = listOf(
                { viewModel.setSort(GridSortField.DATE_ADDED) },
                { viewModel.cycleWatched() },
                { viewModel.cycleWatched() },
                { viewModel.setGenre("Drama") },
                { viewModel.setDecade(Decade.D2010S) },
                { viewModel.cycleStatus() },
                { viewModel.resetSortAndFilters() },
            )

            intents.forEachIndexed { index, intent ->
                intent()
                runCurrent()
                assertEquals("persist count after intent $index", persistedBefore + index + 1, gateway.setLibraryGridPrefsCalls.size)
                val lastQuery = gateway.libraryGridCalls.last()
                assertEquals(0u, lastQuery.offset)
                assertEquals(FIRST_PAGE.toUInt(), lastQuery.limit)
            }
            assertEquals(queriesBefore + intents.size, gateway.libraryGridCalls.size)
        }
    }

    @Test
    fun `an intent also refreshes counts and groups but not genres`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val gateway = FakeCoreGateway(libraryGridByView = mapOf("view-1" to emptyList()))

        withLibraryViewModel(gateway, view) { viewModel ->
            val genreCallsBefore = gateway.libraryGenresCalls.size
            val countsCallsBefore = gateway.libraryGridCountsCalls.size
            val groupsCallsBefore = gateway.libraryGridGroupsCalls.size

            viewModel.cycleWatched()
            runCurrent()

            assertEquals(countsCallsBefore + 1, gateway.libraryGridCountsCalls.size)
            assertEquals(groupsCallsBefore + 1, gateway.libraryGridGroupsCalls.size)
            assertEquals(genreCallsBefore, gateway.libraryGenresCalls.size)
        }
    }

    // ---- stale query discard (K1: a generation bump inside applyIntent) -----

    @Test
    fun `a refresh blocked in the gateway does not overwrite a newer sort's results`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val nameItems = listOf(testCard(id = "a", name = "Alpha"))
        val fake = FakeCoreGateway(libraryGridByView = mapOf("view-1" to nameItems))
        val changes = MutableSharedFlow<ChangeEvent>(extraBufferCapacity = 4)
        val gateway = object : CoreGateway by fake {
            override fun changeEvents(): Flow<ChangeEvent> = changes
        }

        withLibraryViewModel(gateway, view) { viewModel ->
            assertEquals(nameItems, viewModel.state.value.items)
            assertEquals(1, fake.libraryGridCalls.size)

            fake.libraryGridGate = CompletableDeferred()
            changes.tryEmit(ChangeEvent.Refresh)
            runCurrent()
            assertEquals(2, fake.libraryGridCalls.size)

            val yearItems = listOf(testCard(id = "b", name = "Beta"))
            fake.libraryGridByView = mapOf("view-1" to yearItems)
            viewModel.setSort(GridSortField.YEAR)
            runCurrent()
            assertEquals(3, fake.libraryGridCalls.size)
            assertEquals(GridSortField.YEAR, viewModel.state.value.sort.field)

            fake.libraryGridGate!!.complete(Unit)
            runCurrent()

            assertEquals(yearItems, viewModel.state.value.items)
            assertEquals(GridSortField.YEAR, viewModel.state.value.sort.field)
        }
    }

    @Test
    fun `a page append started under the old sort is discarded after an intent`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val nameItems = (0 until 250).map { testCard(id = "name-$it", name = "Item $it") }
        val fake = FakeCoreGateway(libraryGridByView = mapOf("view-1" to nameItems))

        withLibraryViewModel(fake, view) { viewModel ->
            assertEquals(FIRST_PAGE, viewModel.state.value.items.size)

            fake.libraryGridGate = CompletableDeferred()
            viewModel.loadNextPage()
            runCurrent()
            assertEquals(2, fake.libraryGridCalls.size)
            assertTrue(viewModel.state.value.isLoadingMore)

            val yearItems = listOf(testCard(id = "y0", name = "Y0"))
            fake.libraryGridByView = mapOf("view-1" to yearItems)
            viewModel.setSort(GridSortField.YEAR)
            runCurrent()
            assertEquals(3, fake.libraryGridCalls.size)

            fake.libraryGridGate!!.complete(Unit)
            runCurrent()

            assertEquals(yearItems, viewModel.state.value.items)
            assertFalse(viewModel.state.value.isLoadingMore)
        }
    }

    // ---- ensureLoadedThrough --------------------------------------------------

    @Test
    fun `ensureLoadedThrough is a no-op when the offset is already covered`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val items = (0 until 200).map { testCard(id = "item-$it", name = "Item $it") }
        val gateway = FakeCoreGateway(libraryGridByView = mapOf("view-1" to items))

        withLibraryViewModel(gateway, view) { viewModel ->
            val callsBefore = gateway.libraryGridCalls.size

            viewModel.ensureLoadedThrough(50)

            assertEquals(callsBefore, gateway.libraryGridCalls.size)
        }
    }

    @Test
    fun `ensureLoadedThrough reads only the missing tail`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val items = (0 until 500).map { testCard(id = "item-$it", name = "Item $it") }
        val gateway = FakeCoreGateway(libraryGridByView = mapOf("view-1" to items))

        withLibraryViewModel(gateway, view) { viewModel ->
            assertEquals(FIRST_PAGE, viewModel.state.value.items.size)

            viewModel.ensureLoadedThrough(350)

            // offset 350 needs rows up to 350 + PAGE_SIZE(200) = 550: the 486 after the loaded 64,
            // clamped to the 500 items available.
            assertEquals(500, viewModel.state.value.items.size)
            assertEquals(items.map { it.id }, viewModel.state.value.items.map { it.id })
            assertFalse(viewModel.state.value.hasMore)
            val call = gateway.libraryGridCalls.last()
            assertEquals(FIRST_PAGE.toUInt(), call.offset)
            assertEquals(486u, call.limit)
        }
    }

    @Test
    fun `ensureLoadedThrough is a no-op when nothing more exists`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val items = (0 until 50).map { testCard(id = "item-$it", name = "Item $it") }
        val gateway = FakeCoreGateway(libraryGridByView = mapOf("view-1" to items))

        withLibraryViewModel(gateway, view) { viewModel ->
            assertFalse(viewModel.state.value.hasMore) // only 50 items, less than a first page
            val callsBefore = gateway.libraryGridCalls.size

            val result = viewModel.ensureLoadedThrough(1000)

            assertEquals(callsBefore, gateway.libraryGridCalls.size)
            assertFalse(result)
        }
    }

    // ---- ensureLoadedThrough / loadNextPage serialization (K2) ---------------

    @Test
    fun `ensureLoadedThrough waits for a blocked page load, then returns true covering the offset`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val items = (0 until 500).map { testCard(id = "item-$it", name = "Item $it") }
        val fake = FakeCoreGateway(libraryGridByView = mapOf("view-1" to items))

        withLibraryViewModel(fake, view) { viewModel ->
            assertEquals(FIRST_PAGE, viewModel.state.value.items.size)

            // Block the next-page load in flight.
            fake.libraryGridGate = CompletableDeferred()
            viewModel.loadNextPage()
            runCurrent()
            assertTrue(viewModel.state.value.isLoadingMore)

            var result: Boolean? = null
            val job = launch { result = viewModel.ensureLoadedThrough(250) }
            runCurrent()
            // Waits on loadNextPage's mutex hold, not an isLoadingMore early return.
            assertNull(result)

            fake.libraryGridGate!!.complete(Unit)
            runCurrent()
            job.join()

            assertEquals(true, result)
            assertTrue(viewModel.state.value.items.size > 250)
            assertFalse(viewModel.state.value.isLoadingMore)
        }
    }

    // ---- loadNextPage passes sort/filters -------------------------------------

    @Test
    fun `loadNextPage appends a bounded second page`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val items = (0 until 250).map { testCard(id = "item-$it", name = "Item $it") }
        val gateway = FakeCoreGateway(libraryGridByView = mapOf(view.id to items))

        withLibraryViewModel(gateway, view) { viewModel ->
            assertEquals(FIRST_PAGE, viewModel.state.value.items.size)
            viewModel.loadNextPage()
            runCurrent()

            assertEquals(250, viewModel.state.value.items.size)
            assertFalse(viewModel.state.value.hasMore)
            assertEquals(FIRST_PAGE.toUInt(), gateway.libraryGridCalls.last().offset)
            assertEquals(200u, gateway.libraryGridCalls.last().limit)
        }
    }

    /** docs/16 §4.6: a change refresh re-reads everything loaded, not just a first page. */
    @Test
    fun `a change refresh after an append re-reads the whole loaded prefix`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val items = (0 until 500).map { testCard(id = "item-$it", name = "Item $it") }
        val fake = FakeCoreGateway(libraryGridByView = mapOf(view.id to items))
        val changes = MutableSharedFlow<ChangeEvent>(extraBufferCapacity = 4)
        val gateway = object : CoreGateway by fake {
            override fun changeEvents(): Flow<ChangeEvent> = changes
        }

        withLibraryViewModel(gateway, view) { viewModel ->
            viewModel.loadNextPage()
            runCurrent()
            assertEquals(FIRST_PAGE + 200, viewModel.state.value.items.size)

            changes.tryEmit(ChangeEvent.Refresh)
            runCurrent()

            val call = fake.libraryGridCalls.last()
            assertEquals(0u, call.offset)
            assertEquals((FIRST_PAGE + 200).toUInt(), call.limit)
            assertEquals(items.take(FIRST_PAGE + 200).map { it.id }, viewModel.state.value.items.map { it.id })
            assertTrue(viewModel.state.value.hasMore)
        }
    }

    @Test
    fun `loadNextPage passes the current sort and filters`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val items = (0 until 250).map { testCard(id = "item-$it", name = "Item $it") }
        val gateway = FakeCoreGateway(libraryGridByView = mapOf(view.id to items))

        withLibraryViewModel(gateway, view) { viewModel ->
            viewModel.setSort(GridSortField.YEAR)
            runCurrent()
            viewModel.cycleWatched()
            runCurrent()

            viewModel.loadNextPage()
            runCurrent()

            val call = gateway.libraryGridCalls.last()
            assertEquals(GridSort(GridSortField.YEAR, descending = true), call.sort)
            assertEquals(WatchedFilter.UNWATCHED, call.filters.watched)
        }
    }

    @Test
    fun `loadNextPage discards a null page, leaving items and hasMore unchanged for a later retry`() = runTest {
        // docs/16 §4.6: a null page (failure) leaves hasMore alone, unlike a short page
        // (page.size < PAGE_SIZE) which legitimately sets hasMore = false.
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val items = (0 until 250).map { testCard(id = "item-$it", name = "Item $it") }
        val gateway = FakeCoreGateway(libraryGridByView = mapOf(view.id to items))

        withLibraryViewModel(gateway, view) { viewModel ->
            assertEquals(FIRST_PAGE, viewModel.state.value.items.size)
            assertTrue(viewModel.state.value.hasMore)

            gateway.libraryGridFails = true
            viewModel.loadNextPage()
            runCurrent()

            assertEquals(FIRST_PAGE, viewModel.state.value.items.size)
            assertTrue(viewModel.state.value.hasMore)
            assertFalse(viewModel.state.value.isLoadingMore)
        }
    }

    // ---- mirror change events --------------------------------------------------

    @Test
    fun `a mirror change event refreshes the grid immediately, no debounce wait`() = runTest {
        // changeRefreshScheduler's leading edge fires on the first event, not after a debounce
        // window.
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val fake = FakeCoreGateway(libraryGridByView = mapOf("view-1" to listOf(testCard(id = "a", name = "Alpha"))))
        val changes = MutableSharedFlow<ChangeEvent>(extraBufferCapacity = 4)
        val gateway = object : CoreGateway by fake {
            override fun changeEvents(): Flow<ChangeEvent> = changes
        }

        withLibraryViewModel(gateway, view) {
            assertEquals(1, fake.libraryGridCalls.size)

            changes.tryEmit(ChangeEvent.Upserted(ids = listOf("a"), libraryId = null))
            runCurrent()

            assertEquals(2, fake.libraryGridCalls.size)
        }
    }

    @Test
    fun `a change event re-queries with the current sort and filters and refreshes counts groups and genres`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val fake = FakeCoreGateway(libraryGridByView = mapOf("view-1" to listOf(testCard(id = "a", name = "Alpha"))))
        val changes = MutableSharedFlow<ChangeEvent>(extraBufferCapacity = 4)
        val gateway = object : CoreGateway by fake {
            override fun changeEvents(): Flow<ChangeEvent> = changes
        }

        withLibraryViewModel(gateway, view) { viewModel ->
            viewModel.setSort(GridSortField.RUNTIME)
            runCurrent()
            viewModel.cycleStatus()
            runCurrent()

            val countsCallsBefore = fake.libraryGridCountsCalls.size
            val groupsCallsBefore = fake.libraryGridGroupsCalls.size
            val genresCallsBefore = fake.libraryGenresCalls.size

            changes.tryEmit(ChangeEvent.Refresh)
            runCurrent()

            val lastQuery = fake.libraryGridCalls.last()
            assertEquals(GridSort(GridSortField.RUNTIME, descending = true), lastQuery.sort)
            assertEquals(StatusFilter.CONTINUING, lastQuery.filters.status)
            assertEquals(countsCallsBefore + 1, fake.libraryGridCountsCalls.size)
            assertEquals(groupsCallsBefore + 1, fake.libraryGridGroupsCalls.size)
            assertEquals(genresCallsBefore + 1, fake.libraryGenresCalls.size)
        }
    }

    @Test
    fun `an item synced into this library reloads its genres`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val fake = FakeCoreGateway(libraryGridByView = mapOf("view-1" to listOf(testCard(id = "a", name = "Alpha"))))
        val changes = MutableSharedFlow<ChangeEvent>(extraBufferCapacity = 4)
        val gateway = object : CoreGateway by fake {
            override fun changeEvents(): Flow<ChangeEvent> = changes
        }

        withLibraryViewModel(gateway, view) { _ ->
            runCurrent()
            val genresCallsBefore = fake.libraryGenresCalls.size

            changes.tryEmit(ChangeEvent.Upserted(ids = listOf("new-movie"), libraryId = "view-1"))
            runCurrent()

            assertEquals(genresCallsBefore + 1, fake.libraryGenresCalls.size)
        }
    }

    @Test
    fun `a change event for an unrelated id does not trigger a refetch`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val fake = FakeCoreGateway(libraryGridByView = mapOf("view-1" to listOf(testCard(id = "a", name = "Alpha"))))
        val changes = MutableSharedFlow<ChangeEvent>(extraBufferCapacity = 4)
        val gateway = object : CoreGateway by fake {
            override fun changeEvents(): Flow<ChangeEvent> = changes
        }

        withLibraryViewModel(gateway, view) {
            assertEquals(1, fake.libraryGridCalls.size)

            changes.tryEmit(ChangeEvent.Upserted(ids = listOf("some-other-library-item"), libraryId = null))
            runCurrent()

            assertEquals(1, fake.libraryGridCalls.size)
        }
    }

    @Test
    fun `a Refresh event always re-queries, even with no id to check`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val fake = FakeCoreGateway(libraryGridByView = mapOf("view-1" to listOf(testCard(id = "a", name = "Alpha"))))
        val changes = MutableSharedFlow<ChangeEvent>(extraBufferCapacity = 4)
        val gateway = object : CoreGateway by fake {
            override fun changeEvents(): Flow<ChangeEvent> = changes
        }

        withLibraryViewModel(gateway, view) {
            assertEquals(1, fake.libraryGridCalls.size)

            changes.tryEmit(ChangeEvent.Refresh)
            runCurrent()

            assertEquals(2, fake.libraryGridCalls.size)
        }
    }

    @Test
    fun `a Removed event for an item already on screen triggers a refetch`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val fake = FakeCoreGateway(libraryGridByView = mapOf("view-1" to listOf(testCard(id = "a", name = "Alpha"))))
        val changes = MutableSharedFlow<ChangeEvent>(extraBufferCapacity = 4)
        val gateway = object : CoreGateway by fake {
            override fun changeEvents(): Flow<ChangeEvent> = changes
        }

        withLibraryViewModel(gateway, view) {
            assertEquals(1, fake.libraryGridCalls.size)

            changes.tryEmit(ChangeEvent.Removed(ids = listOf("a"), libraryId = null))
            runCurrent()

            assertEquals(2, fake.libraryGridCalls.size)
        }
    }

    @Test
    fun `ViewsChanged refetches so a revoked open library clears`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val fake = FakeCoreGateway(libraryGridByView = mapOf("view-1" to listOf(testCard(id = "a", name = "Alpha"))))
        val changes = MutableSharedFlow<ChangeEvent>(extraBufferCapacity = 4)
        val gateway = object : CoreGateway by fake {
            override fun changeEvents(): Flow<ChangeEvent> = changes
        }

        withLibraryViewModel(gateway, view) {
            assertEquals(1, fake.libraryGridCalls.size)

            changes.tryEmit(ChangeEvent.ViewsChanged)
            runCurrent()

            assertEquals(2, fake.libraryGridCalls.size)
        }
    }

    @Test
    fun `an Upserted event always refetches an empty grid, even for an unrelated id`() = runTest {
        // No items loaded yet, so no cheap id-containment check to skip the refetch with.
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val fake = FakeCoreGateway()
        val changes = MutableSharedFlow<ChangeEvent>(extraBufferCapacity = 4)
        val gateway = object : CoreGateway by fake {
            override fun changeEvents(): Flow<ChangeEvent> = changes
        }

        withLibraryViewModel(gateway, view) {
            assertEquals(1, fake.libraryGridCalls.size)

            changes.tryEmit(ChangeEvent.Upserted(ids = listOf("brand-new-item"), libraryId = "view-1"))
            runCurrent()

            assertEquals(2, fake.libraryGridCalls.size)
        }
    }

    @Test
    fun `an empty library renders as an empty grid, not a crash`() = runTest {
        val view = ViewSnapshot(id = "view-empty", name = "Home Videos", kind = ViewKind.LIBRARY)
        val gateway = FakeCoreGateway()

        withLibraryViewModel(gateway, view) { viewModel ->
            assertEquals(emptyList<Any>(), viewModel.state.value.items)
            assertFalse(viewModel.state.value.isLoading)
        }
    }

    // ---- ViewKind.CHANNEL (plugin channel views, e.g. TVHeadend recordings) ----
    // changeRefreshScheduler is null for a live view (no mirror ChangeEvent stream), so no
    // withLibraryViewModel wrapper or advanceUntilIdle() is needed below.

    @Test
    fun `a CHANNEL view loads its first page via liveChildren, not libraryGrid`() = runTest {
        val view = ViewSnapshot(id = "channel-1", name = "Recordings", kind = ViewKind.CHANNEL)
        val items = listOf(testCard(id = "rec-1", name = "Recording 1"))
        val gateway = FakeCoreGateway(liveChildrenByParent = mapOf("channel-1" to items))

        val viewModel = LibraryViewModel(gateway, view, CoroutineScope(SupervisorJob() + Dispatchers.Main))

        assertEquals(items, viewModel.state.value.items)
        assertFalse(viewModel.state.value.isLoading)
        assertEquals(0, gateway.childrenCalls.size)
        assertEquals(0, gateway.libraryGridCalls.size)

        val call = gateway.liveChildrenCalls.single()
        assertEquals("channel-1", call.parentId)
        assertEquals(0u, call.startIndex)
        assertEquals(200u, call.limit)
    }

    @Test
    fun `a CHANNEL view requests NAME_ASC`() = runTest {
        val view = ViewSnapshot(id = "channel-1", name = "Recordings", kind = ViewKind.CHANNEL)
        val gateway = FakeCoreGateway(liveChildrenByParent = mapOf("channel-1" to listOf(testCard(id = "rec-1"))))

        LibraryViewModel(gateway, view)

        assertEquals(LiveSort.NAME_ASC, gateway.liveChildrenCalls.single().sort)
    }

    @Test
    fun `a CHANNEL_FOLDER view requests NEWEST_FIRST and pages with it`() = runTest {
        val view = ViewSnapshot(id = "folder-1", name = "Aug 30", kind = ViewKind.CHANNEL_FOLDER)
        val items = (0 until 250).map { testCard(id = "rec-$it", name = "Recording $it") }
        val gateway = FakeCoreGateway(liveChildrenByParent = mapOf("folder-1" to items))
        val viewModel = LibraryViewModel(gateway, view, CoroutineScope(SupervisorJob() + Dispatchers.Main))

        assertEquals(LiveSort.NEWEST_FIRST, gateway.liveChildrenCalls.single().sort)

        viewModel.loadNextPage()

        assertEquals(LiveSort.NEWEST_FIRST, gateway.liveChildrenCalls.last().sort)
        assertEquals(200u, gateway.liveChildrenCalls.last().startIndex)
        assertEquals(200u, gateway.liveChildrenCalls.last().limit)
    }

    @Test
    fun `loadNextPage on a CHANNEL view pages liveChildren by offset`() = runTest {
        val view = ViewSnapshot(id = "channel-1", name = "Recordings", kind = ViewKind.CHANNEL)
        val items = (0 until 250).map { testCard(id = "rec-$it", name = "Recording $it") }
        val gateway = FakeCoreGateway(liveChildrenByParent = mapOf("channel-1" to items))
        val viewModel = LibraryViewModel(gateway, view, CoroutineScope(SupervisorJob() + Dispatchers.Main))

        assertEquals(200, viewModel.state.value.items.size)
        viewModel.loadNextPage()

        assertEquals(250, viewModel.state.value.items.size)
        assertFalse(viewModel.state.value.hasMore)
        assertEquals(200u, gateway.liveChildrenCalls.last().startIndex)
        assertEquals(200u, gateway.liveChildrenCalls.last().limit)
    }

    @Test
    fun `a failed live fetch keeps the last good items and clears loading`() = runTest {
        val view = ViewSnapshot(id = "channel-1", name = "Recordings", kind = ViewKind.CHANNEL)
        val items = listOf(testCard(id = "rec-1", name = "Recording 1"))
        val gateway = FakeCoreGateway(liveChildrenByParent = mapOf("channel-1" to items))
        val viewModel = LibraryViewModel(gateway, view, CoroutineScope(SupervisorJob() + Dispatchers.Main))
        assertEquals(items, viewModel.state.value.items)

        gateway.liveChildrenError = RuntimeException("server unreachable")
        viewModel.onBecameTop()

        assertEquals(items, viewModel.state.value.items)
        assertFalse(viewModel.state.value.isLoading)
        assertFalse(viewModel.state.value.isLoadingMore)
    }

    @Test
    fun `onBecameTop refreshes a CHANNEL view once the initial load has completed`() = runTest {
        val view = ViewSnapshot(id = "channel-1", name = "Recordings", kind = ViewKind.CHANNEL)
        val items = listOf(testCard(id = "rec-1", name = "Recording 1"))
        val gateway = FakeCoreGateway(liveChildrenByParent = mapOf("channel-1" to items))
        val viewModel = LibraryViewModel(gateway, view, CoroutineScope(SupervisorJob() + Dispatchers.Main))
        assertEquals(1, gateway.liveChildrenCalls.size)

        viewModel.onBecameTop()

        assertEquals(2, gateway.liveChildrenCalls.size)
    }

    /** Coming back from a title far down a live list must not cut the list off above it. */
    @Test
    fun `onBecameTop re-reads a live view as far as it was loaded`() = runTest {
        val view = ViewSnapshot(id = "channel-1", name = "Recordings", kind = ViewKind.CHANNEL)
        val gateway = FakeCoreGateway(liveChildrenByParent = mapOf("channel-1" to (1..450).map { testCard(id = "rec-$it", name = "Recording $it") }))
        val viewModel = LibraryViewModel(gateway, view, CoroutineScope(SupervisorJob() + Dispatchers.Main))
        viewModel.loadNextPage()
        assertEquals(400, viewModel.state.value.items.size)

        viewModel.onBecameTop()

        assertEquals(400, viewModel.state.value.items.size)
        assertTrue(viewModel.state.value.hasMore)
    }

    @Test
    fun `onBecameTop refreshes a CHANNEL_FOLDER view too`() = runTest {
        val view = ViewSnapshot(id = "folder-1", name = "Aug 30", kind = ViewKind.CHANNEL_FOLDER)
        val items = listOf(testCard(id = "rec-1", name = "Recording 1"))
        val gateway = FakeCoreGateway(liveChildrenByParent = mapOf("folder-1" to items))
        val viewModel = LibraryViewModel(gateway, view, CoroutineScope(SupervisorJob() + Dispatchers.Main))
        assertEquals(1, gateway.liveChildrenCalls.size)

        viewModel.onBecameTop()

        assertEquals(2, gateway.liveChildrenCalls.size)
    }

    @Test
    fun `onBecameTop is a no-op for a LIBRARY view`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val gateway = FakeCoreGateway(libraryGridByView = mapOf("view-1" to listOf(testCard(id = "a", name = "Alpha"))))

        withLibraryViewModel(gateway, view) { viewModel ->
            assertEquals(1, gateway.libraryGridCalls.size)

            viewModel.onBecameTop()

            assertEquals(1, gateway.libraryGridCalls.size)
            assertEquals(0, gateway.liveChildrenCalls.size)
        }
    }

    @Test
    fun `a CHANNEL view never subscribes to mirror change events`() = runTest {
        val view = ViewSnapshot(id = "channel-1", name = "Recordings", kind = ViewKind.CHANNEL)
        val fake = FakeCoreGateway(liveChildrenByParent = mapOf("channel-1" to listOf(testCard(id = "rec-1", name = "Recording 1"))))
        var subscribed = false
        val changes = MutableSharedFlow<ChangeEvent>(extraBufferCapacity = 4)
        val gateway = object : CoreGateway by fake {
            override fun changeEvents(): Flow<ChangeEvent> {
                subscribed = true
                return changes
            }
        }

        LibraryViewModel(gateway, view)

        assertFalse(subscribed)
    }

    @Test
    fun `a CHANNEL view never calls getLibraryGridPrefs`() = runTest {
        val view = ViewSnapshot(id = "channel-1", name = "Recordings", kind = ViewKind.CHANNEL)
        var prefsReads = 0
        val fake = FakeCoreGateway(liveChildrenByParent = mapOf("channel-1" to listOf(testCard(id = "rec-1"))))
        val gateway = object : CoreGateway by fake {
            override suspend fun getLibraryGridPrefs(viewId: String): LibraryGridPrefs {
                prefsReads++
                return fake.getLibraryGridPrefs(viewId)
            }
        }

        LibraryViewModel(gateway, view, CoroutineScope(SupervisorJob() + Dispatchers.Main))

        assertEquals(0, prefsReads)
    }

    // -- docs/07 §Collection card: lazy member previews --------------------

    @Test
    fun `a collection preview loads every member once and caches them by id`() = runTest {
        val view = ViewSnapshot(id = "boxsets", name = "Collections", kind = ViewKind.LIBRARY)
        val members = listOf("a", "b", "c", "d").map { testCard(id = it) }
        val gateway = FakeCoreGateway(libraryGridByView = mapOf("boxsets" to emptyList()), childrenByParent = mapOf("box" to members))

        withLibraryViewModel(gateway, view) { viewModel ->
            viewModel.loadCollectionPreview("box")
            viewModel.loadCollectionPreview("box")
            runCurrent()

            assertEquals(listOf("a", "b", "c", "d"), viewModel.collectionPreview("box").first()?.map { it.id })
            assertNull(viewModel.collectionPreview("other").first())
            assertEquals(1, gateway.childrenCalls.count { it.parentId == "box" })
        }
    }

    @Test
    fun `a change to a held member re-reads that collection's preview`() = runTest {
        val view = ViewSnapshot(id = "boxsets", name = "Collections", kind = ViewKind.LIBRARY)
        val fake = FakeCoreGateway(
            libraryGridByView = mapOf("boxsets" to listOf(testCard(id = "box", itemType = "BoxSet"))),
            childrenByParent = mapOf("box" to listOf(testCard(id = "member"))),
        )
        val changes = MutableSharedFlow<ChangeEvent>(extraBufferCapacity = 4)
        val gateway = object : CoreGateway by fake {
            override fun changeEvents(): Flow<ChangeEvent> = changes
        }

        withLibraryViewModel(gateway, view) { viewModel ->
            viewModel.loadCollectionPreview("box")
            runCurrent()
            assertEquals(1, fake.childrenCalls.count { it.parentId == "box" })

            // The member lives in another library, so only its preview membership ties it here.
            changes.tryEmit(ChangeEvent.Upserted(ids = listOf("member"), libraryId = "films"))
            runCurrent()

            assertEquals(2, fake.childrenCalls.count { it.parentId == "box" })
        }
    }

    @Test
    fun `a change re-reads only the stacks it touches and drops stacks that left the grid`() = runTest {
        val view = ViewSnapshot(id = "boxsets", name = "Collections", kind = ViewKind.LIBRARY)
        val grid = mutableListOf(testCard(id = "boxA", itemType = "BoxSet"), testCard(id = "boxB", itemType = "BoxSet"))
        val fake = FakeCoreGateway(
            libraryGridByView = mapOf("boxsets" to grid),
            childrenByParent = mapOf("boxA" to listOf(testCard(id = "a1")), "boxB" to listOf(testCard(id = "b1"))),
        )
        val changes = MutableSharedFlow<ChangeEvent>(extraBufferCapacity = 4)
        val gateway = object : CoreGateway by fake {
            override fun changeEvents(): Flow<ChangeEvent> = changes
        }

        withLibraryViewModel(gateway, view) { viewModel ->
            viewModel.loadCollectionPreview("boxA")
            viewModel.loadCollectionPreview("boxB")
            runCurrent()

            changes.tryEmit(ChangeEvent.Upserted(ids = listOf("a1"), libraryId = "films"))
            runCurrent()
            assertEquals(2, fake.childrenCalls.count { it.parentId == "boxA" })
            assertEquals(1, fake.childrenCalls.count { it.parentId == "boxB" })

            // boxB leaves the grid: a full refresh re-reads boxA and evicts boxB's members.
            fake.libraryGridByView = mapOf("boxsets" to grid.take(1))
            advanceTimeBy(1_000)
            changes.tryEmit(ChangeEvent.Refresh)
            advanceUntilIdle()
            assertEquals(3, fake.childrenCalls.count { it.parentId == "boxA" })
            assertEquals(1, fake.childrenCalls.count { it.parentId == "boxB" })
            assertNull(viewModel.collectionPreview("boxB").first())
        }
    }

    // ---- tail reads dropped when a requery replaced the items (identity guard) ----

    @Test
    fun `a next-page tail in flight across a requery is dropped, leaving a prefix of the new order`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val nameOrder = (0 until 500).map { testCard(id = "name-$it", name = "Item $it") }
        val fake = FakeCoreGateway(libraryGridByView = mapOf("view-1" to nameOrder))

        withLibraryViewModel(fake, view) { viewModel ->
            assertEquals(FIRST_PAGE, viewModel.state.value.items.size)

            val tailGate = CompletableDeferred<Unit>()
            fake.libraryGridGate = tailGate
            viewModel.loadNextPage()
            runCurrent()
            assertTrue(viewModel.state.value.isLoadingMore)

            // The requery runs ungated and lands first, under the new order.
            val yearOrder = (0 until 500).map { testCard(id = "year-$it", name = "Item $it") }
            fake.libraryGridGate = null
            fake.libraryGridByView = mapOf("view-1" to yearOrder)
            viewModel.setSort(GridSortField.YEAR)
            runCurrent()
            assertEquals(yearOrder.take(FIRST_PAGE).map { it.id }, viewModel.state.value.items.map { it.id })

            tailGate.complete(Unit)
            runCurrent()

            assertEquals(yearOrder.take(FIRST_PAGE).map { it.id }, viewModel.state.value.items.map { it.id })
            assertTrue(viewModel.state.value.hasMore)
            assertFalse(viewModel.state.value.isLoadingMore)
        }
    }

    @Test
    fun `a rail-jump tail in flight across a requery is dropped, leaving a prefix of the new order`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val nameOrder = (0 until 500).map { testCard(id = "name-$it", name = "Item $it") }
        val fake = FakeCoreGateway(libraryGridByView = mapOf("view-1" to nameOrder))

        withLibraryViewModel(fake, view) { viewModel ->
            assertEquals(FIRST_PAGE, viewModel.state.value.items.size)

            val tailGate = CompletableDeferred<Unit>()
            fake.libraryGridGate = tailGate
            var covered: Boolean? = null
            val jump = launch { covered = viewModel.ensureLoadedThrough(250) }
            runCurrent()
            assertNull(covered)

            val yearOrder = (0 until 500).map { testCard(id = "year-$it", name = "Item $it") }
            fake.libraryGridGate = null
            fake.libraryGridByView = mapOf("view-1" to yearOrder)
            viewModel.setSort(GridSortField.YEAR)
            runCurrent()

            tailGate.complete(Unit)
            runCurrent()
            jump.join()

            assertEquals(yearOrder.take(FIRST_PAGE).map { it.id }, viewModel.state.value.items.map { it.id })
            // Coverage is reported against the new result, which stops short of the offset.
            assertEquals(false, covered)
            assertFalse(viewModel.state.value.isLoadingMore)
        }
    }

    // ---- refresh summary ordering (refreshSeq) ---------------------------------

    @Test
    fun `an older refresh's counts and groups never land after a newer refresh's`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val fake = FakeCoreGateway(libraryGridByView = mapOf("view-1" to listOf(testCard(id = "a"))))
        val changes = MutableSharedFlow<ChangeEvent>(extraBufferCapacity = 4)
        val firstSummaryGate = CompletableDeferred<Unit>()
        var countsCalls = 0
        val oldCounts = GridCounts(filtered = 1uL, total = 1uL)
        val newCounts = GridCounts(filtered = 2uL, total = 2uL)
        val oldGroups = listOf(GridGroup(key = "OLD", count = 1uL))
        val newGroups = listOf(GridGroup(key = "NEW", count = 2uL))
        val gateway = object : CoreGateway by fake {
            override fun changeEvents(): Flow<ChangeEvent> = changes

            // The first refresh's summary is held; the second's answers at once with newer data.
            override suspend fun libraryGridCounts(viewId: String, filters: GridFilters): GridCounts? {
                if (++countsCalls == 1) {
                    firstSummaryGate.await()
                    return oldCounts
                }
                return newCounts
            }

            // The first refresh only reaches its groups read after the gate opens.
            override suspend fun libraryGridGroups(viewId: String, sort: GridSort, filters: GridFilters): List<GridGroup>? =
                if (firstSummaryGate.isCompleted) oldGroups else newGroups
        }

        withLibraryViewModel(gateway, view) { viewModel ->
            // Init refresh published its items and is parked on its summary read.
            assertEquals(1, countsCalls)
            assertEquals(listOf("a"), viewModel.state.value.items.map { it.id })

            changes.tryEmit(ChangeEvent.Refresh)
            runCurrent()
            assertEquals(newCounts, viewModel.state.value.counts)
            assertEquals(newGroups, viewModel.state.value.groups)

            firstSummaryGate.complete(Unit)
            runCurrent()

            assertEquals(newCounts, viewModel.state.value.counts)
            assertEquals(newGroups, viewModel.state.value.groups)
        }
    }

    // ---- docs/16 §4.6: one items publish sequence across requery and refresh ------------

    /** A gateway whose grid reads, once [holding], each park on their own deferred so a test
     * completes them in any order; [started] lists them in the order they began.
     */
    private class HeldGrid(val fake: FakeCoreGateway, val changes: MutableSharedFlow<ChangeEvent>) : CoreGateway by fake {
        class Read(val sort: GridSort, val result: CompletableDeferred<List<Card>?> = CompletableDeferred())

        var holding = false
        val started = mutableListOf<Read>()

        override fun changeEvents(): Flow<ChangeEvent> = changes

        override suspend fun libraryGrid(viewId: String, sort: GridSort, filters: GridFilters, offset: UInt, limit: UInt): List<Card>? {
            if (!holding) return fake.libraryGrid(viewId, sort, filters, offset, limit)
            val read = Read(sort)
            started += read
            return read.result.await()
        }
    }

    /** A sort intent's requery and a mirror-event refresh both in flight, started in the given
     * order and completed in the given order: the grid ends on the current sort and the items of
     * whichever read started last.
     */
    private fun TestScope.lastStartedWins(requeryFirst: Boolean, lastStartedCompletesFirst: Boolean) {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val fake = FakeCoreGateway(libraryGridByView = mapOf("view-1" to listOf(testCard(id = "init"))))
        val grid = HeldGrid(fake, MutableSharedFlow(extraBufferCapacity = 4))
        withLibraryViewModel(grid, view) { viewModel ->
            grid.holding = true
            val startRequery = { viewModel.setSort(GridSortField.YEAR); runCurrent() }
            val startRefresh = { grid.changes.tryEmit(ChangeEvent.Refresh); runCurrent() }
            if (requeryFirst) { startRequery(); startRefresh() } else { startRefresh(); startRequery() }
            assertEquals(2, grid.started.size)

            val older = listOf(testCard(id = "older-started"))
            val newest = listOf(testCard(id = "last-started"))
            val (first, second) = grid.started
            val completions = listOf(first to older, second to newest)
            (if (lastStartedCompletesFirst) completions.reversed() else completions).forEach { (read, items) ->
                read.result.complete(items)
                runCurrent()
            }

            assertEquals(GridSortField.YEAR, viewModel.state.value.sort.field)
            assertEquals(newest.map { it.id }, viewModel.state.value.items.map { it.id })
        }
    }

    @Test
    fun `a requery then a refresh, the refresh landing first, ends on the refresh's items`() = runTest {
        lastStartedWins(requeryFirst = true, lastStartedCompletesFirst = true)
    }

    @Test
    fun `a requery then a refresh, the requery landing first, ends on the refresh's items`() = runTest {
        lastStartedWins(requeryFirst = true, lastStartedCompletesFirst = false)
    }

    @Test
    fun `a refresh then a requery, the requery landing first, ends on the requery's items`() = runTest {
        lastStartedWins(requeryFirst = false, lastStartedCompletesFirst = true)
    }

    @Test
    fun `a refresh then a requery, the refresh landing first, ends on the requery's items`() = runTest {
        lastStartedWins(requeryFirst = false, lastStartedCompletesFirst = false)
    }

    // ---- docs/16 §5: prefs persist beside the requery, not before it ---------------------

    @Test
    fun `a slow prefs write does not delay the requery`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val fake = FakeCoreGateway(libraryGridByView = mapOf("view-1" to listOf(testCard(id = "name-order"))))

        withLibraryViewModel(fake, view) { viewModel ->
            val queriesBefore = fake.libraryGridCalls.size
            val writeGate = CompletableDeferred<Unit>()
            fake.setLibraryGridPrefsGate = writeGate
            fake.libraryGridByView = mapOf("view-1" to listOf(testCard(id = "year-order")))

            viewModel.setSort(GridSortField.YEAR)
            runCurrent()

            assertEquals("the write has begun", 1, fake.setLibraryGridPrefsCalls.size)
            assertEquals("the requery ran while the write is still parked", queriesBefore + 1, fake.libraryGridCalls.size)
            assertEquals(GridSortField.YEAR, fake.libraryGridCalls.last().sort.field)
            assertEquals(listOf("year-order"), viewModel.state.value.items.map { it.id })

            writeGate.complete(Unit)
            runCurrent()
            assertEquals(GridSortField.YEAR, fake.setLibraryGridPrefsCalls.single().prefs.sort.field)
        }
    }
    // ---- docs/16 §4.3: genres load once any read settles, whichever read superseded the first ----

    /** Entries that supersede the first load's read, and where that first read is held. */
    private enum class Superseder { SCHEDULER_REFRESH, REQUERY }

    private fun genresSettleAfterSupersededFirstLoad(superseder: Superseder, summaryInFlight: Boolean) = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val fake = FakeCoreGateway(
            libraryGridByView = mapOf("view-1" to listOf(testCard(id = "a"))),
            libraryGenresByView = mapOf("view-1" to listOf("Action", "Comedy")),
        )
        val changes = MutableSharedFlow<ChangeEvent>(extraBufferCapacity = 4)
        val countsGate = CompletableDeferred<Unit>()
        val gateway = object : CoreGateway by fake {
            override fun changeEvents(): Flow<ChangeEvent> = changes

            override suspend fun libraryGridCounts(viewId: String, filters: GridFilters): GridCounts? {
                if (summaryInFlight) countsGate.await()
                return fake.libraryGridCounts(viewId, filters)
            }
        }
        val itemsGate = CompletableDeferred<Unit>()
        if (!summaryInFlight) fake.libraryGridGate = itemsGate

        withLibraryViewModel(gateway, view) { viewModel ->
            runCurrent()
            when (superseder) {
                Superseder.SCHEDULER_REFRESH -> changes.tryEmit(ChangeEvent.Upserted(ids = listOf("a"), libraryId = null))
                Superseder.REQUERY -> viewModel.setSort(GridSortField.YEAR)
            }
            runCurrent()
            countsGate.complete(Unit)
            itemsGate.complete(Unit)
            runCurrent()

            assertEquals("$superseder summaryInFlight=$summaryInFlight", listOf("Action", "Comedy"), viewModel.state.value.genres)
        }
    }

    @Test
    fun `genres load after the first read is superseded by a scheduler refresh with its summary in flight`() =
        genresSettleAfterSupersededFirstLoad(Superseder.SCHEDULER_REFRESH, summaryInFlight = true)

    @Test
    fun `genres load after the first read is superseded by a scheduler refresh with its items in flight`() =
        genresSettleAfterSupersededFirstLoad(Superseder.SCHEDULER_REFRESH, summaryInFlight = false)

    @Test
    fun `genres load after the first read is superseded by a requery with its summary in flight`() =
        genresSettleAfterSupersededFirstLoad(Superseder.REQUERY, summaryInFlight = true)

    @Test
    fun `genres load after the first read is superseded by a requery with its items in flight`() =
        genresSettleAfterSupersededFirstLoad(Superseder.REQUERY, summaryInFlight = false)

    @Test
    fun `the latest sort intent is persisted though the screen is cleared before the write lands`() = runTest {
        val view = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")
        val fake = FakeCoreGateway(libraryGridByView = mapOf("view-1" to listOf(testCard(id = "a"))))
        val persistScope = CoroutineScope(SupervisorJob() + Dispatchers.Main)
        val viewModel = LibraryViewModel(fake, view, persistScope)
        val writeGate = CompletableDeferred<Unit>()
        fake.setLibraryGridPrefsGate = writeGate

        viewModel.setSort(GridSortField.YEAR)
        runCurrent()
        viewModel.setSort(GridSortField.RUNTIME)
        runCurrent()
        val store = ViewModelStore()
        store.put("library", viewModel)
        store.clear()
        writeGate.complete(Unit)
        runCurrent()

        assertEquals(GridSortField.RUNTIME, fake.getLibraryGridPrefs("view-1").sort.field)
    }
}
