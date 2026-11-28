package tv.jellybeam.ui.library

import java.time.Duration
import java.time.LocalDateTime
import java.time.ZoneId
import java.time.ZonedDateTime
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import tv.jellybeam.i18n.ResourceUiStrings
import uniffi.jellybeam_core.Decade
import uniffi.jellybeam_core.GridCounts
import uniffi.jellybeam_core.GridFilters
import uniffi.jellybeam_core.GridSort
import uniffi.jellybeam_core.GridSortField
import uniffi.jellybeam_core.StatusFilter
import uniffi.jellybeam_core.ViewKind
import uniffi.jellybeam_core.ViewSnapshot
import uniffi.jellybeam_core.WatchedFilter

/** docs/16 §4.2/§4.3: the Movie night page's Ends by chip, its half-hour marks and where it shows. */
class EndsByTest {
    private val newYork = ZoneId.of("America/New_York")

    private fun at(local: String, zone: ZoneId = newYork) = ZonedDateTime.of(LocalDateTime.parse(local), zone)

    /** Each mark as local wall time in the zone of [now]. */
    private fun wall(now: ZonedDateTime) = endsByMarks(now).map { it.atZone(now.zone).toLocalTime().toString() }

    @Test
    fun `six half-hour marks from the first one at least an hour out`() {
        assertEquals(listOf("21:30", "22:00", "22:30", "23:00", "23:30", "00:00"), wall(at("2026-11-24T20:10")))
        assertEquals(listOf("22:00", "22:30", "23:00", "23:30", "00:00", "00:30"), wall(at("2026-11-24T20:59")))
        assertEquals("21:00", wall(at("2026-11-24T20:00")).first())
    }

    @Test
    fun `a time exactly an hour before a mark starts on that mark, a moment later on the next`() {
        assertEquals("21:30", wall(at("2026-11-24T20:30:00")).first())
        assertEquals("22:00", wall(at("2026-11-24T20:30:00.001")).first())
    }

    @Test
    fun `spring forward skips the missing hour without losing a real half hour`() {
        // 2026-03-08: New York jumps from 02:00 EST to 03:00 EDT.
        val marks = endsByMarks(at("2026-03-08T00:40"))
        assertEquals(listOf("03:00", "03:30", "04:00", "04:30", "05:00", "05:30"), marks.map { it.atZone(newYork).toLocalTime().toString() })
        assertEquals(Duration.ofMinutes(30), Duration.between(at("2026-03-08T01:30").toInstant(), marks.first()))
    }

    @Test
    fun `fall back repeats a wall time but every mark is a distinct half hour`() {
        // 2026-11-01: New York falls back from 02:00 EDT to 01:00 EST.
        val marks = endsByMarks(at("2026-11-01T00:10"))
        assertEquals(listOf("01:30", "01:00", "01:30", "02:00", "02:30", "03:00"), marks.map { it.atZone(newYork).toLocalTime().toString() })
        assertTrue(marks.zipWithNext().all { (a, b) -> Duration.between(a, b) == Duration.ofMinutes(30) })
    }

    @Test
    fun `marks land on the local hour and half hour in a half-hour offset zone`() {
        assertEquals(listOf("21:30", "22:00", "22:30", "23:00", "23:30", "00:00"), wall(at("2026-11-24T20:10", ZoneId.of("Asia/Kolkata"))))
    }

    private val now = 1_000L
    private val clock = { ms: Long -> "t$ms" }
    private val none = GridFilters(watched = WatchedFilter.ANY, genre = null, decade = null, status = StatusFilter.ANY)

    private fun segments(filters: GridFilters) = GridSummaryFormat.segments(
        ResourceUiStrings.default,
        GridCounts(filtered = 2uL, total = 7uL),
        GridSort(GridSortField.NAME, descending = false),
        filters,
        GridNoun.MOVIES,
        now,
        clock,
    )

    @Test
    fun `a future Ends by deadline reads as filtered and adds an ENDS BY segment after the other filters`() {
        val segments = segments(none.copy(decade = Decade.D2020S, endsByMs = now + 1))
        assertEquals(listOf("2 OF 7", "NAME ↑", "2020s", "ENDS BY T1001"), segments)
    }

    @Test
    fun `a deadline at or before now is no filter, no segment and a plain chip label`() {
        for (deadline in listOf(now, now - 1)) {
            val filters = none.copy(endsByMs = deadline)
            assertNull(filters.liveEndsBy(now))
            assertFalse(filters.isAnyActive(now))
            assertEquals(listOf("7 MOVIES", "NAME ↑"), segments(filters))
            assertEquals("Ends by", GridSummaryFormat.endsByLabel(ResourceUiStrings.default, filters.liveEndsBy(now), clock))
        }
    }

    @Test
    fun `a future deadline is active and the chip label carries its clock time`() {
        val filters = none.copy(endsByMs = now + 1)
        assertEquals(now + 1, filters.liveEndsBy(now))
        assertTrue(filters.isAnyActive(now))
        assertEquals("Ends by t1001", GridSummaryFormat.endsByLabel(ResourceUiStrings.default, filters.liveEndsBy(now), clock))
    }

    @Test
    fun `only the Movie night page offers Ends by, and it keeps the strip and the cross-library refresh`() {
        val night = ViewSnapshot(id = "quickview:movies", name = "Movie night", kind = ViewKind.LIBRARY, collectionType = "movies")
        val band = ViewSnapshot(id = "quickview:band:under30", name = "Under 30 min", kind = ViewKind.LIBRARY, collectionType = "quickview")
        val movies = ViewSnapshot(id = "view-1", name = "Movies", kind = ViewKind.LIBRARY, collectionType = "movies")

        assertTrue(night.isMovieNight)
        assertFalse(band.isMovieNight)
        assertFalse(movies.isMovieNight)

        assertTrue(night.supportsSortFilter)
        assertFalse(band.supportsSortFilter)

        assertTrue(night.isQuickList)
        assertTrue(band.isQuickList)
        assertFalse(movies.isQuickList)
    }
}
