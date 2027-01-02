package tv.jellybeam.ui.home.quickview

import androidx.compose.ui.geometry.Rect
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import tv.jellybeam.ui.cards.shelfBringIntoViewScrollDistance
import tv.jellybeam.ui.cards.testCard
import tv.jellybeam.ui.focus.atLeastTall
import tv.jellybeam.ui.focus.chooserScrollBy
import uniffi.jellybeam_core.BoardRow
import uniffi.jellybeam_core.EpisodeMap
import uniffi.jellybeam_core.Fact
import uniffi.jellybeam_core.LibraryKind
import uniffi.jellybeam_core.LibrarySummary
import uniffi.jellybeam_core.NewCard
import uniffi.jellybeam_core.NewGroup
import uniffi.jellybeam_core.QuickViewHome
import uniffi.jellybeam_core.RowKind
import uniffi.jellybeam_core.RuntimeBand
import uniffi.jellybeam_core.RuntimeChip
import uniffi.jellybeam_core.ShuffleKind
import uniffi.jellybeam_core.ShuffleSource
import uniffi.jellybeam_core.ShuffleSourceRef
import uniffi.jellybeam_core.ViewKind
import uniffi.jellybeam_core.ViewSnapshot

/** docs/32 §1.10's rules the framework can't express: the restore fallback chain and the zone scroll. */
class QuickViewFocusTest {
    private fun row(key: String) = BoardRow(
        key = key, kind = RowKind.NEXT, item = testCard(id = "ep-$key", itemType = "Episode", name = "ep-$key"), lastPlayedDate = null, buttons = emptyList(), seasonMap = null,
        map = EpisodeMap(season = 1, episodeCount = 1u, binSize = 1u, unwatched = 1u, ticks = emptyList()), fact = Fact.LastOnes(1u),
    )

    private fun group(vararg ids: String) = NewGroup(ids.map { NewCard(testCard(id = it, itemType = "Episode", name = it), null, null, null) }, more = false)

    private fun lib(id: String) = LibrarySummary(ViewSnapshot(id, "Name", ViewKind.LIBRARY, null), LibraryKind.OTHER, 1u, 1u, 0u, 0u, emptyList())

    private val full = EMPTY_QUICK_VIEW.copy(
        ready = true,
        board = listOf(row("r0"), row("r1")),
        newMovies = group("m0", "m1"),
        newShows = group("s0", "s1"),
        chips = listOf(RuntimeChip(RuntimeBand.UNDER30, 3u), RuntimeChip(RuntimeBand.ABOUT_AN_HOUR, 0u)),
        movieNight = true,
        libraries = listOf(lib("l0"), lib("l1")),
    )
    private val noChips = full.chips.map { it.copy(count = 0u) }

    private fun fallback(lastKey: String?, home: QuickViewHome = full) = quickViewFallback(lastKey, home).first()

    @Test
    fun `initial focus is the first row, else New's first card, the first counted chip, the first library, Search`() {
        assertEquals(
            listOf("row:r0", "new:movies:m0", "chip:UNDER30", "lib:l0", KEY_SEARCH),
            quickViewFallback(null, full),
        )
        assertEquals("new:shows:s0", fallback(null, full.copy(board = emptyList(), newMovies = group())))
        assertEquals(KEY_SEARCH, fallback(null, EMPTY_QUICK_VIEW))
    }

    @Test
    fun `a row that left falls back to the first row, else the chain`() {
        assertEquals("row:r0", fallback("row:gone"))
        assertEquals("new:movies:m0", fallback("row:gone", full.copy(board = emptyList())))
    }

    @Test
    fun `a New card that left falls back to its own group's first, then the other group's, then the chain`() {
        assertEquals("new:shows:s0", fallback("new:shows:gone"))
        assertEquals("new:movies:m0", fallback("new:movies:gone"))
        assertEquals("new:movies:m0", fallback("new:shows:gone", full.copy(newShows = group())))
        assertEquals("new:shows:s0", fallback(newKey(false, NEW_MORE), full.copy(newMovies = group())))
        assertEquals("row:r0", fallback("new:movies:gone", full.copy(newMovies = group(), newShows = group())))
    }

    @Test
    fun `a chip that went to zero falls back to the next counted chip, then the first library, then the chain`() {
        assertEquals("chip:night", fallback("chip:UNDER30", full.copy(chips = full.chips.mapIndexed { i, c -> if (i == 0) c.copy(count = 0u) else c })))
        assertEquals("chip:night", fallback("chip:ABOUT_AN_HOUR"))
        assertEquals("lib:l0", fallback("chip:night"))
        assertEquals("row:r0", fallback("chip:night", full.copy(chips = noChips, libraries = emptyList())))
    }

    @Test
    fun `Movie night is the last chip, focusable without a count, and only when offered`() {
        assertEquals("chip:night", full.copy(chips = noChips).firstChip())
        assertEquals("chip:night", fallback("lib:gone", full.copy(chips = noChips, libraries = emptyList())))
        assertNull(full.copy(chips = noChips, movieNight = false).firstChip())
        assertEquals("lib:l0", fallback("chip:night", full.copy(movieNight = false)))
    }

    @Test
    fun `a library that left falls back to the first library, then the chips, then the chain`() {
        assertEquals("lib:l0", fallback("lib:gone"))
        assertEquals("chip:UNDER30", fallback("lib:gone", full.copy(libraries = emptyList())))
        assertEquals("row:r0", fallback("lib:gone", full.copy(libraries = emptyList(), chips = noChips, movieNight = false)))
    }

    @Test
    fun `a top bar key falls back to the chain`() {
        assertEquals("row:r0", fallback(KEY_SHUFFLE))
    }

    @Test
    fun `a zone's top rests under the top bar unless its focused bottom would leave the screen`() {
        // Viewport 1080, top inset 150, bottom inset 54: a zone 600 below the top scrolls up by 450.
        assertEquals(450f, shelfBringIntoViewScrollDistance(offset = 600f, startMarginPx = 150f, size = 300f, containerSize = 1080f, endInsetPx = 54f))
        // Already under the top bar: no move.
        assertEquals(0f, shelfBringIntoViewScrollDistance(offset = 150f, startMarginPx = 150f, size = 300f, containerSize = 1080f, endInsetPx = 54f))
        // A zone above the viewport comes back down.
        assertEquals(-250f, shelfBringIntoViewScrollDistance(offset = -100f, startMarginPx = 150f, size = 300f, containerSize = 1080f, endInsetPx = 54f))
        // A long zone (the ledger down to a far library) keeps the focused bottom above the inset instead.
        assertEquals(474f, shelfBringIntoViewScrollDistance(offset = 150f, startMarginPx = 150f, size = 1350f, containerSize = 1080f, endInsetPx = 54f))
    }

    @Test
    fun `a closed row's focus asks for its open height so the move scrolls once`() {
        // A 96 px closed row about to open into a 357 px frame: the request already covers the open frame.
        assertEquals(Rect(0f, 500f, 1760f, 857f), atLeastTall(Rect(0f, 500f, 1760f, 596f), 357f))
        // Already open (or taller): the request is left alone.
        assertEquals(Rect(0f, 500f, 1760f, 900f), atLeastTall(Rect(0f, 500f, 1760f, 900f), 357f))
    }

    // Screen 0..1080 with the 124 px top bar; the guard reads these after a refresh that kept focus.
    private val screen = Rect(0f, 0f, 1920f, 1080f)

    private fun kept(key: String?, top: Float, bottom: Float, viewport: Rect? = screen) =
        quickViewKeptOutOfView(key, { Rect(80f, top, 1840f, bottom) }, viewport, topBarPx = 124f)

    @Test
    fun `a kept row that a refresh moved under the top bar is owed a scroll`() {
        // Row 8 played, came back first: its panel now starts above the bar's bottom with the page still scrolled.
        assertEquals("row:r8", kept("row:r8", top = 10f, bottom = 220f))
        assertEquals("row:r8", kept("row:r8", top = -400f, bottom = -190f))
    }

    @Test
    fun `a kept target pushed past the bottom is owed a scroll`() {
        assertEquals("lib:l0", kept("lib:l0", top = 1000f, bottom = 1100f))
    }

    @Test
    fun `a kept target wholly below the top bar and on screen stays put`() {
        assertNull(kept("row:r0", top = 150f, bottom = 360f))
        assertNull(kept("row:r0", top = 124f, bottom = 1080f))
    }

    @Test
    fun `the top bar, no focus, an unplaced target or an unmeasured screen never scroll`() {
        assertNull(kept(KEY_SEARCH, top = 30f, bottom = 90f))
        assertNull(kept(KEY_SHUFFLE, top = 30f, bottom = 90f))
        assertNull(kept(null, top = 10f, bottom = 220f))
        assertNull(quickViewKeptOutOfView("row:r8", { null }, screen, topBarPx = 124f))
        assertNull(kept("row:r8", top = 10f, bottom = 220f, viewport = null))
    }

    @Test
    fun `the viewport's own window offset moves the top bar line with it`() {
        val shifted = Rect(0f, 40f, 1920f, 1080f)
        assertEquals("row:r0", kept("row:r0", top = 150f, bottom = 360f, viewport = shifted))
        assertNull(kept("row:r0", top = 170f, bottom = 360f, viewport = shifted))
    }

    @Test
    fun `the chooser opens on the saved source, else the first row`() {
        val srcA = ShuffleSourceRef(ShuffleKind.COLLECTION, "a")
        val srcB = ShuffleSourceRef(ShuffleKind.GENRE, "b")
        val sources = listOf(ShuffleSource(srcA, "Alpha", 2u, 0u), ShuffleSource(srcB, "Beta", 3u, 0u))
        // The snapshot carries only the saved ref; the chooser's row matches by it, whatever its current name or count.
        assertEquals(1, chooserStart(sources, srcB))
        assertEquals(0, chooserStart(sources, null))
        assertEquals(0, chooserStart(sources, ShuffleSourceRef(ShuffleKind.GENRE, "gone")))
    }

    @Test
    fun `the shuffle chooser scrolls a row half under the footer fully into view`() {
        // A 600 px list with 24 px padding above and below (viewport offsets -24..576) and 72 px rows.
        val (start, end, pad) = Triple(-24, 576, 24)
        // Fully inside, clear of the padding: no scroll.
        assertEquals(0f, chooserScrollBy(0, 72, start, end, pad))
        assertEquals(0f, chooserScrollBy(480, 72, start, end, pad))
        // The cursor row shows only its top 24 px above the footer (the reported sliver): it scrolls its 48 hidden px
        // plus the 24 px padding into view.
        assertEquals(72f, chooserScrollBy(552, 72, start, end, pad))
        // A row cut at the top scrolls back down to clear the top padding.
        assertEquals(-30f, chooserScrollBy(-30, 72, start, end, pad))
        // Not laid out: the caller jumps to it.
        assertNull(chooserScrollBy(null, 0, start, end, pad))
    }
}
