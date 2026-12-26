package tv.jellybeam.ui.home.quickview

import java.time.Instant
import java.time.ZoneId
import java.time.ZoneOffset
import java.time.format.DateTimeFormatter
import java.util.Locale
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import tv.jellybeam.i18n.ResourceUiStrings
import tv.jellybeam.i18n.UsLocaleRule
import tv.jellybeam.ui.cards.testCard
import uniffi.jellybeam_core.BoardRow
import uniffi.jellybeam_core.Card
import uniffi.jellybeam_core.EpisodeMap
import uniffi.jellybeam_core.Fact
import uniffi.jellybeam_core.LibraryKind
import uniffi.jellybeam_core.LibrarySummary
import uniffi.jellybeam_core.NewCard
import uniffi.jellybeam_core.RowAction
import uniffi.jellybeam_core.RowButton
import uniffi.jellybeam_core.RowKind
import uniffi.jellybeam_core.SeasonMap
import uniffi.jellybeam_core.SeasonSegment
import uniffi.jellybeam_core.ShuffleKind
import uniffi.jellybeam_core.ShuffleSource
import uniffi.jellybeam_core.ShuffleSourceRef
import uniffi.jellybeam_core.ViewKind
import uniffi.jellybeam_core.ViewSnapshot

/** docs/32 §1.2 to §1.8: every string QuickView words from the core's record, as the app ships it. */
class QuickViewFormattingTest {

    private val strings = ResourceUiStrings.default

    @get:Rule
    val usLocale = UsLocaleRule()

    private val now = Instant.parse("2026-11-24T21:41:00Z").toEpochMilli()
    // Android's getBestDateTimePattern answers from ICU's CLDR availableFormats (MMMd) for these locales.
    private val icuPatterns = mapOf(
        ("en" to "MMMd") to "MMM d",
        ("de" to "MMMd") to "d. MMM",
    )
    private val icu: (Locale, String) -> String = { locale, skeleton -> icuPatterns.getValue(locale.language to skeleton) }
    private fun clock(pattern: String): (Long) -> String = { ms ->
        DateTimeFormatter.ofPattern(pattern, Locale.US).format(Instant.ofEpochMilli(ms).atZone(ZoneOffset.UTC))
    }
    private val time12 = quickViewTime(now, ZoneOffset.UTC, Locale.US, clock("h:mm a"), icu)
    private val time24 = quickViewTime(now, ZoneOffset.UTC, Locale.US, clock("HH:mm"), icu)

    private fun minutes(m: Double): Long = (m * 600_000_000L).toLong()

    /** [action] as button [index] of a [kind] row whose own item is [item]; the buttons before it are fillers. */
    private fun label(action: RowAction, index: Int, kind: RowKind, item: Card = testCard(itemType = "Episode"), time: QuickViewTime) =
        QuickViewFormatting.buttonLabel(
            strings,
            BoardRow(
                key = "k", kind = kind, item = item, lastPlayedDate = null, buttons = List(index + 1) { RowButton(action, tick = null) },
                seasonMap = null, map = map(null, 1, 1), fact = null,
            ),
            index,
            time,
        )

    /** docs/18 §3: only a button that plays names an item, so Random and Details preload nothing. */
    @Test
    fun `itemOf names what a play button plays and nothing for the others`() {
        val own = testCard(id = "own", itemType = "Episode")
        val next = testCard(id = "next", itemType = "Episode")
        val row = BoardRow(
            key = "k", kind = RowKind.RESUME, item = own, lastPlayedDate = null, buttons = emptyList(),
            seasonMap = null, map = map(null, 1, 1), fact = null,
        )
        assertEquals(own, row.itemOf(RowAction.Resume))
        assertEquals(own, row.itemOf(RowAction.FromStart))
        assertEquals(next, row.itemOf(RowAction.Play(next, false)))
        assertNull(row.itemOf(RowAction.RandomEpisode("show")))
        assertNull(row.itemOf(RowAction.Details(own)))
    }

    // ---- whenLabel (§1.2) ---------------------------------------------------

    @Test
    fun `whenLabel says TONIGHT for the same local day`() {
        assertEquals("TONIGHT", QuickViewFormatting.whenLabel(strings, "2026-11-24T08:00:00.0000000Z", time12))
        assertEquals("TONIGHT", QuickViewFormatting.whenLabel(strings, "2026-11-24T00:00:00Z", time12))
    }

    @Test
    fun `whenLabel counts calendar days not hours`() {
        val justAfterMidnight = time12.copy(nowMillis = Instant.parse("2026-11-24T00:01:00Z").toEpochMilli())
        assertEquals("YESTERDAY", QuickViewFormatting.whenLabel(strings, "2026-11-23T23:59:00Z", justAfterMidnight))
        assertEquals("YESTERDAY", QuickViewFormatting.whenLabel(strings, "2026-11-23T00:00:00Z", time12))
    }

    @Test
    fun `whenLabel reads N DAYS AGO from two to six days`() {
        assertEquals("2 DAYS AGO", QuickViewFormatting.whenLabel(strings, "2026-11-22T12:00:00Z", time12))
        assertEquals("6 DAYS AGO", QuickViewFormatting.whenLabel(strings, "2026-11-18T12:00:00Z", time12))
    }

    @Test
    fun `whenLabel falls back to a short date at seven days`() {
        assertEquals("NOV 17", QuickViewFormatting.whenLabel(strings, "2026-11-17T12:00:00Z", time12))
        assertEquals("OCT 5", QuickViewFormatting.whenLabel(strings, "2026-10-05T12:00:00Z", time12))
    }

    @Test
    fun `whenLabel's short date follows the locale's day and month order`() {
        val german = quickViewTime(now, ZoneOffset.UTC, Locale.GERMANY, clock("HH:mm"), icu)
        val label = QuickViewFormatting.whenLabel(strings, "2026-11-17T12:00:00Z", german)
        assertTrue("$label", label!!.startsWith("17. "))
    }

    @Test
    fun `whenLabel follows the zone for the day boundary`() {
        val zone = ZoneId.of("Pacific/Auckland")
        val local = time12.copy(zone = zone)
        // 2026-11-23T20:00Z is already 2026-11-24 09:00 in Auckland, and now is 2026-11-25 10:41 there.
        assertEquals("YESTERDAY", QuickViewFormatting.whenLabel(strings, "2026-11-23T20:00:00Z", local))
    }

    @Test
    fun `whenLabel is null without a parseable date and TONIGHT for the future`() {
        assertNull(QuickViewFormatting.whenLabel(strings, null, time12))
        assertNull(QuickViewFormatting.whenLabel(strings, "not a date", time12))
        assertEquals("TONIGHT", QuickViewFormatting.whenLabel(strings, "2026-11-26T00:00:00Z", time12))
    }

    // ---- ends (§1.3), through the label that shows it ------------------------

    @Test
    fun `an end time past midnight carries the next-day suffix`() {
        val movie = testCard(itemType = "Movie", runtimeTicks = minutes(200.0), positionTicks = minutes(50.0))
        assertEquals("Resume · ends 12:11 AM +1", label(RowAction.Resume, 0, RowKind.MOVIE, movie, time12))
        assertEquals("Resume · ends 00:11 +1", label(RowAction.Resume, 0, RowKind.MOVIE, movie, time24))
    }

    // ---- about ----------------------------------------------------------------

    @Test
    fun `about rounds to ten minutes`() {
        assertEquals("about 2h 50m", QuickViewFormatting.about(strings, minutes(170.0)))
        assertEquals("about 2h 50m", QuickViewFormatting.about(strings, minutes(167.0)))
        assertEquals("about 2h 40m", QuickViewFormatting.about(strings, minutes(164.0)))
        assertEquals("about 2h 50m", QuickViewFormatting.about(strings, minutes(165.0)))
        assertEquals("about 40m", QuickViewFormatting.about(strings, minutes(41.0)))
        assertEquals("about 10m", QuickViewFormatting.about(strings, minutes(3.0)))
    }

    // ---- factLine (§1.5) ----------------------------------------------------

    @Test
    fun `factLine part way through a season`() {
        assertEquals(
            "8 to watch in season 7 · about 2h 50m",
            QuickViewFormatting.factLine(strings, Fact.LeftInSeason(left = 8u, season = 7, remainingTicks = minutes(170.0)), testCard(itemType = "Episode")),
        )
    }

    @Test
    fun `factLine drops the about half when a runtime is unknown`() {
        assertEquals(
            "8 to watch in season 7",
            QuickViewFormatting.factLine(strings, Fact.LeftInSeason(left = 8u, season = 7, remainingTicks = null), testCard(itemType = "Episode")),
        )
    }

    @Test
    fun `factLine for the provably last episodes and for skipped ones`() {
        assertEquals("4 left · then the show is over", QuickViewFormatting.factLine(strings, Fact.LastOnes(left = 4u), testCard(itemType = "Episode")))
        assertEquals(
            "19 to watch in season 5, 3 of them skipped",
            QuickViewFormatting.factLine(strings, Fact.LeftWithSkipped(left = 19u, season = 5, skipped = 3u), testCard(itemType = "Episode")),
        )
    }

    @Test
    fun `factLine for a movie is its year and runtime, not the time left`() {
        val movie = testCard(itemType = "Movie", runtimeTicks = minutes(105.0), positionTicks = minutes(43.0)).copy(productionYear = 2019)
        assertEquals("2019 · 1h 45m", QuickViewFormatting.factLine(strings, Fact.Movie, movie))
        assertEquals("1h 45m", QuickViewFormatting.factLine(strings, Fact.Movie, movie.copy(productionYear = null)))
        assertEquals("Movie", QuickViewFormatting.factLine(strings, Fact.Movie, testCard(itemType = "Movie")))
    }

    @Test
    fun `factLine is absent when a Pending row has nothing left to watch`() {
        assertNull(QuickViewFormatting.factLine(strings, null, testCard(itemType = "Episode")))
    }

    // ---- buttonLabel (§1.3) -------------------------------------------------

    private val e17 = testCard(itemType = "Episode", parentIndexNumber = 7, indexNumber = 17, runtimeTicks = minutes(22.0), positionTicks = minutes(10.0))

    @Test
    fun `resume and restart name the episode`() {
        assertEquals(
            "Resume E17 · 12m left",
            label(RowAction.Resume, 0, RowKind.RESUME, e17, time12),
        )
        assertEquals(
            "Restart E17",
            label(RowAction.FromStart, 1, RowKind.RESUME, e17, time12),
        )
    }

    @Test
    fun `the primary play button says Play and later ones are bare episode times`() {
        val e10 = testCard(itemType = "Episode", parentIndexNumber = 7, indexNumber = 10, runtimeTicks = minutes(21.5))
        val e11 = testCard(itemType = "Episode", parentIndexNumber = 7, indexNumber = 11, runtimeTicks = minutes(22.0))
        assertEquals("Play E10 · 22m", label(RowAction.Play(e10, false), 0, RowKind.NEXT, time = time12))
        assertEquals("E11 · 22m", label(RowAction.Play(e11, false), 1, RowKind.NEXT, time = time12))
    }

    @Test
    fun `a missing runtime drops the runtime half`() {
        val e10 = testCard(itemType = "Episode", parentIndexNumber = 7, indexNumber = 10)
        assertEquals("Play E10", label(RowAction.Play(e10, false), 0, RowKind.NEXT, time = time12))
        assertEquals("E10", label(RowAction.Play(e10, false), 1, RowKind.NEXT, time = time12))
    }

    @Test
    fun `a skipped episode reads skipped`() {
        val e4 = testCard(itemType = "Episode", parentIndexNumber = 5, indexNumber = 4, runtimeTicks = minutes(22.0))
        assertEquals("E4 · skipped", label(RowAction.Play(e4, true), 1, RowKind.NEXT, time = time12))
    }

    @Test
    fun `random, all episodes for a show and details for a movie`() {
        assertEquals("Random episode", label(RowAction.RandomEpisode("s"), 3, RowKind.NEXT, time = time12))
        assertEquals("All episodes", label(RowAction.Details(testCard(itemType = "Series")), 4, RowKind.NEXT, time = time12))
        assertEquals("Details", label(RowAction.Details(testCard(itemType = "Movie")), 2, RowKind.MOVIE, time = time12))
    }

    @Test
    fun `only Random episode draws its glyph alone, its words kept as its accessible name`() {
        assertTrue(QuickViewFormatting.iconOnly(RowAction.RandomEpisode("s")))
        val others = listOf(RowAction.Resume, RowAction.FromStart, RowAction.Play(e17, false), RowAction.Details(testCard(itemType = "Series")))
        assertEquals(emptyList<RowAction>(), others.filter(QuickViewFormatting::iconOnly))
    }

    // ---- Movie night chip (§1.7) ------------------------------------------

    private fun at(instant: String) = quickViewTime(Instant.parse(instant).toEpochMilli(), ZoneOffset.UTC, Locale.US, clock("h:mm a"), icu)

    @Test
    fun `Movie night ends by the first half-hour mark at least two hours out`() {
        assertEquals(Instant.parse("2026-11-25T00:00:00Z").toEpochMilli(), QuickViewFormatting.movieNightEndsBy(time12))
        assertEquals(Instant.parse("2026-11-24T22:30:00Z").toEpochMilli(), QuickViewFormatting.movieNightEndsBy(at("2026-11-24T20:01:00Z")))
    }

    @Test
    fun `Movie night two hours short of a mark ends by that mark, a moment later by the next`() {
        assertEquals(Instant.parse("2026-11-24T23:00:00Z").toEpochMilli(), QuickViewFormatting.movieNightEndsBy(at("2026-11-24T21:00:00Z")))
        assertEquals(Instant.parse("2026-11-24T23:30:00Z").toEpochMilli(), QuickViewFormatting.movieNightEndsBy(at("2026-11-24T21:00:00.001Z")))
    }

    @Test
    fun `a movie resumes with its end time and restarts from the beginning`() {
        val movie = testCard(itemType = "Movie", runtimeTicks = minutes(105.0), positionTicks = minutes(43.0))
        assertEquals("Resume · ends 10:43 PM", label(RowAction.Resume, 0, RowKind.MOVIE, movie, time12))
        assertEquals("Resume · ends 22:43", label(RowAction.Resume, 0, RowKind.MOVIE, movie, time24))
        assertEquals("Play from the beginning", label(RowAction.FromStart, 1, RowKind.MOVIE, movie, time12))
    }

    // ---- closedLine (§1.2) --------------------------------------------------

    @Test
    fun `closedLine for each row kind`() {
        val movie = testCard(itemType = "Movie", runtimeTicks = minutes(105.0), positionTicks = minutes(43.0))
        assertEquals("Resume S7 E17 · 12m left", QuickViewFormatting.closedLine(strings, RowKind.RESUME, e17, time12))
        assertEquals("Next S7 E10", QuickViewFormatting.closedLine(strings, RowKind.NEXT, testCard(itemType = "Episode", parentIndexNumber = 7, indexNumber = 10), time12))
        assertEquals("Resume · 1h 2m left · ends 10:43 PM", QuickViewFormatting.closedLine(strings, RowKind.MOVIE, movie, time12))
    }

    // ---- map labels (§1.4) --------------------------------------------------

    private fun map(season: Int?, count: Int, bin: Int, unwatched: Int = 0) =
        EpisodeMap(season = season, episodeCount = count.toUInt(), binSize = bin.toUInt(), unwatched = unwatched.toUInt(), ticks = emptyList())

    @Test
    fun `mapLabel reads the season, episode and count with no server note`() {
        assertEquals("S7 · E17 OF 24", QuickViewFormatting.mapLabel(strings, map(7, 24, 1), 17))
        assertEquals("S1 · E4 OF 7", QuickViewFormatting.mapLabel(strings, map(1, 7, 1), 4))
    }

    @Test
    fun `mapLabel adds the tick size for a binned season`() {
        assertEquals("S1 · E141 OF 260 · 1 TICK = 7 EPS", QuickViewFormatting.mapLabel(strings, map(1, 260, 7), 141))
    }

    @Test
    fun `the open row's mapLabel says how many are left to watch, never zero`() {
        assertEquals("S33 · E9 OF 24 · 15 TO WATCH", QuickViewFormatting.mapLabel(strings, map(33, 24, 1, unwatched = 15), 9, toWatch = true))
        assertEquals("S33 · E24 OF 24", QuickViewFormatting.mapLabel(strings, map(33, 24, 1, unwatched = 0), 24, toWatch = true))
        assertEquals("S33 · E9 OF 24", QuickViewFormatting.mapLabel(strings, map(33, 24, 1, unwatched = 15), 9))
    }

    @Test
    fun `movieMapLabel is minutes in over the runtime`() {
        assertEquals("43M IN OF 1H 45M", QuickViewFormatting.movieMapLabel(strings, minutes(43.0), minutes(105.0)))
        assertEquals("43M IN", QuickViewFormatting.movieMapLabel(strings, minutes(43.0), null))
    }

    // ---- season map (§1.4) -------------------------------------------------

    /** A [SeasonMap] over [n] seasons with the row on season [c], its window as the core cuts it. */
    private fun seasonMap(n: Int, c: Int, watched: Int = 0, total: Int = 10): SeasonMap {
        val end = minOf(n, maxOf(1, c - 1) + 11)
        val start = maxOf(1, end - 11)
        val columns = if (n > 1) (start..end).map { SeasonSegment(it, 10u, 0u, it == c) } else emptyList()
        return SeasonMap(watched.toUInt(), total.toUInt(), columns, 10u, (c - 1).toUInt(), (n - c).toUInt())
    }

    @Test
    fun `the score rounds but never claims none or all unless exact`() {
        assertEquals("50%", QuickViewFormatting.scorePercent(seasonMap(3, 1, watched = 517, total = 1034)))
        assertEquals("99%", QuickViewFormatting.scorePercent(seasonMap(3, 1, watched = 287, total = 288)))
        assertEquals("1%", QuickViewFormatting.scorePercent(seasonMap(3, 1, watched = 1, total = 288)))
        assertEquals("0%", QuickViewFormatting.scorePercent(seasonMap(3, 1, watched = 0, total = 288)))
        assertEquals("100%", QuickViewFormatting.scorePercent(seasonMap(3, 1, watched = 288, total = 288)))
        assertEquals("519 OF 1,034\nEPISODES", QuickViewFormatting.scoreEpisodes(strings, seasonMap(3, 1, watched = 519, total = 1034)))
    }

    @Test
    fun `the counts show on every multi-season show, never earlier on season one, never more on the last season or a full window's last three columns`() {
        assertEquals(null to "44 more ▶", counts(seasonMap(45, 1)))
        assertEquals("◀ 32 earlier" to "12 more ▶", counts(seasonMap(45, 33)))
        assertEquals("◀ 39 earlier" to "5 more ▶", counts(seasonMap(45, 40)))
        assertEquals("◀ 41 earlier" to "3 more ▶", counts(seasonMap(45, 42)))
        assertEquals("◀ 42 earlier" to null, counts(seasonMap(45, 43)))
        assertEquals("◀ 43 earlier" to null, counts(seasonMap(45, 44)))
        assertEquals("◀ 44 earlier" to null, counts(seasonMap(45, 45)))
        assertEquals("◀ 4 earlier" to "7 more ▶", counts(seasonMap(12, 5)))
        assertEquals("◀ 10 earlier" to null, counts(seasonMap(12, 11)))
        assertEquals("a short window never collides", "◀ 2 earlier" to "1 more ▶", counts(seasonMap(4, 3)))
        assertEquals("◀ 1 earlier" to null, counts(seasonMap(2, 2)))
        assertEquals(null to null, counts(seasonMap(1, 1)))
    }

    private fun counts(map: SeasonMap) = QuickViewFormatting.seasonsEarlier(strings, map) to QuickViewFormatting.seasonsMore(strings, map)

    // ---- Recently added (§1.6) ------------------------------------------

    private fun newCard(movie: Boolean, runtime: Long?, seasons: Int? = null, episodes: Int? = null, firstRuntime: Long? = null) = NewCard(
        item = testCard(itemType = if (movie) "Movie" else "Series", runtimeTicks = runtime),
        seasons = seasons?.toUInt(),
        episodes = episodes?.toUInt(),
        firstRuntimeTicks = firstRuntime,
    )

    @Test
    fun `newCardMeta is the runtime for a movie and the season count for a show`() {
        assertEquals("2H 29M", QuickViewFormatting.newCardMeta(strings, newCard(true, minutes(149.0))))
        assertEquals("2 SEASONS", QuickViewFormatting.newCardMeta(strings, newCard(false, null, seasons = 2)))
        assertEquals("1 SEASON", QuickViewFormatting.newCardMeta(strings, newCard(false, null, seasons = 1)))
    }

    @Test
    fun `newInfoLine for a movie ends at now plus its runtime`() {
        assertEquals(
            "MOVIE · 2H 29M · ENDS 12:10 AM +1",
            QuickViewFormatting.newInfoLine(strings, newCard(true, minutes(149.0)), time12),
        )
        assertEquals("MOVIE", QuickViewFormatting.newInfoLine(strings, newCard(true, null), time12))
    }

    @Test
    fun `newInfoLine for a show ends its first episode`() {
        assertEquals(
            "SHOW · 1 SEASON · 8 EPISODES · E1 ENDS 10:30 PM",
            QuickViewFormatting.newInfoLine(strings, newCard(false, null, seasons = 1, episodes = 8, firstRuntime = minutes(49.0)), time12),
        )
        assertEquals(
            "SHOW · 2 SEASONS · 16 EPISODES",
            QuickViewFormatting.newInfoLine(strings, newCard(false, null, seasons = 2, episodes = 16), time12),
        )
    }

    // ---- libraries (§1.7) and Shuffle (§1.8) --------------------------------

    private fun library(kind: LibraryKind, total: Int, watchable: Int, watched: Int, inProgress: Int, names: List<String> = emptyList()) =
        LibrarySummary(
            view = ViewSnapshot("v", "Name", ViewKind.LIBRARY, null), kind = kind, total = total.toUInt(), watchable = watchable.toUInt(),
            watched = watched.toUInt(), inProgress = inProgress.toUInt(), collectionNames = names,
        )

    @Test
    fun `a movies or other library reads watched and not`() {
        assertEquals("892 WATCHED · 312 NOT", QuickViewFormatting.libraryWatched(strings, library(LibraryKind.OTHER, 1204, 1204, 892, 2)))
    }

    @Test
    fun `a shows library reads percent watched of its episodes`() {
        assertEquals(
            "38% OF 14,220 EPISODES",
            QuickViewFormatting.libraryWatched(strings, library(LibraryKind.SHOWS, 318, 14220, 5404, 6)),
        )
        assertEquals("0% OF 1 EPISODE", QuickViewFormatting.libraryWatched(strings, library(LibraryKind.SHOWS, 1, 1, 0, 0)))
    }

    @Test
    fun `a collections library lists its names verbatim and hides the bar`() {
        val lib = library(LibraryKind.COLLECTIONS, 12, 12, 0, 0, names = listOf("Weeknight Picks", "Slow Burners"))
        assertNull(QuickViewFormatting.libraryWatched(strings, lib))
        assertEquals("Weeknight Picks · Slow Burners · …", QuickViewFormatting.libraryNames(lib) { true })
        val all = library(LibraryKind.COLLECTIONS, 2, 2, 0, 0, names = listOf("Weeknight Picks", "Slow Burners"))
        assertEquals("Weeknight Picks · Slow Burners", QuickViewFormatting.libraryNames(all) { true })
    }

    @Test
    fun `collection names that do not fit are left out whole, never cut mid-word`() {
        val all = library(LibraryKind.COLLECTIONS, 2, 2, 0, 0, names = listOf("Weeknight Picks", "Slow Burners"))
        assertEquals("Weeknight Picks · …", QuickViewFormatting.libraryNames(all) { it.length <= 20 })
        assertEquals("…", QuickViewFormatting.libraryNames(all) { it.length <= 5 })
    }

    @Test
    fun `libraryFact counts what is in progress`() {
        assertEquals("6 in progress", QuickViewFormatting.libraryFact(strings, library(LibraryKind.SHOWS, 1, 1, 0, 6)))
        assertEquals("1,180 unwatched", QuickViewFormatting.libraryFact(strings, library(LibraryKind.OTHER, 1204, 1204, 24, 0)))
    }

    @Test
    fun `shuffle source words favourites and keeps other names verbatim`() {
        val fav = ShuffleSource(ShuffleSourceRef(ShuffleKind.FAVORITES, ""), "", 3u, 0u)
        val genre = ShuffleSource(ShuffleSourceRef(ShuffleKind.GENRE, "Comedy"), "Comedy", 31u, 0u)
        val one = ShuffleSource(ShuffleSourceRef(ShuffleKind.COLLECTION, "c1"), "Slow Burners", 1u, 0u)
        assertEquals("Favorites", QuickViewFormatting.sourceName(strings, fav.source, fav.name))
        assertEquals("Comedy", QuickViewFormatting.sourceName(strings, genre.source, genre.name))
        assertEquals("FAVORITES", QuickViewFormatting.sourceKind(strings, fav))
        assertEquals("COLLECTION", QuickViewFormatting.sourceKind(strings, one))
        assertEquals("GENRE", QuickViewFormatting.sourceKind(strings, genre))
        assertEquals("31 SHOWS", QuickViewFormatting.sourceCount(strings, genre))
        assertEquals("1 SHOW", QuickViewFormatting.sourceCount(strings, one))
        assertEquals("2 SHOWS · 1 MOVIE", QuickViewFormatting.sourceCount(strings, one.copy(seriesCount = 2u, movieCount = 1u)))
        assertEquals("3 MOVIES", QuickViewFormatting.sourceCount(strings, one.copy(seriesCount = 0u, movieCount = 3u)))
    }

    @Test
    fun `the Shuffle button names the saved source from the snapshot or stays plain`() {
        fun ref(kind: ShuffleKind) = ShuffleSourceRef(kind, "id")
        assertNull(QuickViewFormatting.shuffleSourceName(strings, null, null))
        assertEquals("Slow Burners", QuickViewFormatting.shuffleSourceName(strings, ref(ShuffleKind.COLLECTION), "Slow Burners"))
        assertEquals("Favorites", QuickViewFormatting.shuffleSourceName(strings, ref(ShuffleKind.FAVORITES), null))
        assertNull(QuickViewFormatting.shuffleSourceName(strings, ref(ShuffleKind.GENRE), ""))
    }
}
