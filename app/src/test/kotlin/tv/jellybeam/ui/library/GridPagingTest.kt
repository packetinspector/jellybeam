package tv.jellybeam.ui.library

import androidx.compose.ui.input.key.Key
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Assert.assertNull
import org.junit.Test
import tv.jellybeam.ui.library.GridPaging.VisibleCell

class GridPagingTest {

    private val columns = 8

    // ---- nextPage (#57) ----

    /** Presses with no page landing: each pages from focus by the rows measured then. */
    private fun singles(presses: Int, from: Int, rows: Int, forward: Boolean): Int =
        (1..presses).fold(from) { focused, _ ->
            GridPaging.nextPage(null, focused, 0, rows, itemCount = 200, columns = columns, forward = forward)!!.index
        }

    /**
     * #57 UAT: a burst lands before focus moves, and the scrolled layout fits more full rows (2) than
     * the resting one (1); the burst still moves exactly as far as the same presses one at a time.
     */
    @Test
    fun `a burst moves as far as the same presses one at a time`() {
        for (forward in listOf(true, false)) {
            val start = if (forward) 3 * columns + 3 else 12 * columns + 3
            var pending: GridPaging.PendingPage? = null
            for (measured in listOf(1, 2, 2)) {
                pending = GridPaging.nextPage(pending, start, 0, measured, itemCount = 200, columns = columns, forward = forward)
            }
            assertEquals(singles(3, start, rows = 1, forward = forward), pending!!.index)
        }
    }

    @Test
    fun `with nothing landing a press pages from focus, else the first visible poster`() {
        assertEquals(42 + 2 * columns, GridPaging.nextPage(null, 42, 40, 2, 200, columns, forward = true)!!.index)
        assertEquals(40 + 2 * columns, GridPaging.nextPage(null, null, 40, 2, 200, columns, forward = true)!!.index)
        assertEquals(GridPaging.PendingPage(58 + columns, 1), GridPaging.nextPage(GridPaging.PendingPage(58, 1), 42, 40, 3, 200, columns, forward = true))
        assertNull(GridPaging.nextPage(null, 3, 0, 2, 200, columns, forward = false))
    }

    // ---- targetIndex ----

    @Test
    fun `page down moves by rows times columns, same column`() {
        val target = GridPaging.targetIndex(current = 11, itemCount = 200, columns = columns, rows = 5, forward = true)
        assertEquals(6 * columns + 3, target)
    }

    @Test
    fun `page up moves by rows times columns, same column`() {
        val target = GridPaging.targetIndex(current = 83, itemCount = 200, columns = columns, rows = 5, forward = false)
        assertEquals(5 * columns + 3, target)
    }

    @Test
    fun `page down clamps to the last row, same column, when that row is full`() {
        val itemCount = columns * 3
        val target = GridPaging.targetIndex(current = 2, itemCount = itemCount, columns = columns, rows = 10, forward = true)
        val lastRow = (itemCount - 1) / columns
        assertEquals(lastRow * columns + 2, target)
    }

    @Test
    fun `page down clamps to lastIndex when the last row is partial`() {
        val itemCount = 19
        val target = GridPaging.targetIndex(current = 5, itemCount = itemCount, columns = columns, rows = 10, forward = true)
        assertEquals(itemCount - 1, target)
    }

    @Test
    fun `page up clamps to row 0, same column`() {
        val target = GridPaging.targetIndex(current = 20, itemCount = 200, columns = columns, rows = 10, forward = false)
        assertEquals(4, target)
    }

    @Test
    fun `same target as current index yields null`() {
        val target = GridPaging.targetIndex(current = 3, itemCount = 200, columns = columns, rows = 5, forward = false)
        assertNull(target)
    }

    @Test
    fun `empty grid yields null`() {
        assertNull(GridPaging.targetIndex(current = 0, itemCount = 0, columns = columns, rows = 5, forward = true))
    }

    @Test
    fun `degenerate columns or rows yields null`() {
        assertNull(GridPaging.targetIndex(current = 0, itemCount = 200, columns = 0, rows = 5, forward = true))
        assertNull(GridPaging.targetIndex(current = 0, itemCount = 200, columns = columns, rows = 0, forward = true))
    }

    // ---- pageRows ----

    /** Cells of grid rows [rows] at row pitch 300 (280 tall, 20 gap), the first row's top at [firstTop]. */
    private fun layout(rows: IntRange, firstTop: Int): List<VisibleCell> = rows.flatMap { r ->
        (0 until columns).map { c -> VisibleCell(index = r * columns + c, top = firstTop + (r - rows.first) * 300, height = 280) }
    }

    /** #57 UAT: at the top (no partial row above) and mid-grid the page is the same size. */
    @Test
    fun `a page is the same number of rows at the top of the grid and mid-grid`() {
        for ((viewportEnd, want) in listOf(560 to 1, 640 to 2, 940 to 3)) {
            val top = GridPaging.pageRows(layout(0..3, firstTop = 8), columns, viewportStart = -8, viewportEnd = viewportEnd)
            val mid = GridPaging.pageRows(layout(4..7, firstTop = -150), columns, viewportStart = -8, viewportEnd = viewportEnd)
            assertEquals(want, top)
            assertEquals(want, mid)
        }
    }

    @Test
    fun `a page is at least 1 row, and 1 until two rows give the pitch`() {
        assertEquals(1, GridPaging.pageRows(emptyList(), columns, viewportStart = 0, viewportEnd = 300))
        assertEquals(1, GridPaging.pageRows(layout(0..0, firstTop = 0), columns, viewportStart = 0, viewportEnd = 900))
        assertEquals(1, GridPaging.pageRows(layout(0..2, firstTop = 0), columns, viewportStart = 0, viewportEnd = 100))
    }

    /** Single presses from the top of the grid and from mid-grid move the same rows per press. */
    @Test
    fun `single presses move the same rows from the top and mid-grid`() {
        val atTop = GridPaging.pageRows(layout(0..3, firstTop = 8), columns, -8, 560)
        val midGrid = GridPaging.pageRows(layout(4..7, firstTop = -150), columns, -8, 560)
        assertEquals(singles(3, 1 * columns, rows = atTop, forward = true) - columns, singles(3, 5 * columns, rows = midGrid, forward = true) - 5 * columns)
    }

    @Test
    fun `PageUp and ChannelUp page toward the top, PageDown and ChannelDown toward the bottom`() {
        for (key in listOf(Key.PageUp, Key.ChannelUp)) {
            assertTrue(GridPaging.isPagingKey(key))
            assertFalse(GridPaging.isForward(key))
        }
        for (key in listOf(Key.PageDown, Key.ChannelDown)) {
            assertTrue(GridPaging.isPagingKey(key))
            assertTrue(GridPaging.isForward(key))
        }
        for (key in listOf(Key.DirectionUp, Key.DirectionDown, Key.Back, Key.MediaNext)) assertFalse(GridPaging.isPagingKey(key))
    }

    // ---- rowStart ----

    @Test
    fun `rowStart floors to the row's first column`() {
        assertEquals(16, GridPaging.rowStart(19, columns))
        assertEquals(0, GridPaging.rowStart(5, columns))
        assertEquals(24, GridPaging.rowStart(24, columns))
    }

    // ---- read sizes (docs/16 §4.6) ----

    @Test
    fun `the first read covers eight rows, about three screens of the grid`() {
        assertEquals(64, GridPaging.firstPageSize(columns))
    }

    @Test
    fun `later pages stay sized for throughput`() {
        assertEquals(200, GridPaging.PAGE_SIZE)
    }

    @Test
    fun `a refresh re-reads at least a first page`() {
        assertEquals(64, GridPaging.refreshSize(loaded = 0, columns = columns))
        assertEquals(64, GridPaging.refreshSize(loaded = 30, columns = columns))
    }

    @Test
    fun `a refresh re-reads the whole loaded prefix past the first page`() {
        assertEquals(264, GridPaging.refreshSize(loaded = 264, columns = columns))
    }

    @Test
    fun `a rail jump reads the missing tail through one page past its offset`() {
        assertEquals(486, GridPaging.tailSize(loaded = 64, offset = 350))
        assertEquals(200, GridPaging.tailSize(loaded = 64, offset = 10))
    }
}
