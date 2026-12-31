package tv.jellybeam.ui.detail

import androidx.compose.ui.input.key.Key
import kotlin.random.Random
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import tv.jellybeam.i18n.ResourceUiStrings
import tv.jellybeam.ui.cards.testCard
import uniffi.jellybeam_core.Card
import uniffi.jellybeam_core.CollectionInfo
import uniffi.jellybeam_core.SeasonStats
import uniffi.jellybeam_core.SeriesPlayKind
import uniffi.jellybeam_core.SeriesPlayTarget

private val strings = ResourceUiStrings.default

/** Defaults callers don't care about, so each test's `MenuInput(...)` call shows only what matters.
 */
private fun movieInput(
    card: Card = testCard(id = "movie-1", itemType = "Movie"),
    primaryAction: DetailFormatting.PrimaryAction = DetailFormatting.resolvePrimaryAction(strings, card, null),
    isFavorite: Boolean = false,
    hasCollections: Boolean = false,
    isAdministrator: Boolean = false,
): MenuInput = MenuInput(
    card = card,
    itemType = card.itemType,
    scopeSeason = null,
    scopeEpisodes = emptyList(),
    seasonStats = emptyList(),
    seriesTarget = null,
    primaryAction = primaryAction,
    isFavorite = isFavorite,
    hasCollections = hasCollections,
    isAdministrator = isAdministrator,
    seriesCard = null,
)

private fun episodeInput(
    card: Card = testCard(id = "ep-1", itemType = "Episode"),
    isFavorite: Boolean = false,
    hasCollections: Boolean = false,
    isAdministrator: Boolean = false,
    seriesCard: Card? = null,
): MenuInput = MenuInput(
    card = card,
    itemType = card.itemType,
    scopeSeason = null,
    scopeEpisodes = emptyList(),
    seasonStats = emptyList(),
    seriesTarget = null,
    primaryAction = DetailFormatting.resolvePrimaryAction(strings, card, null),
    isFavorite = isFavorite,
    hasCollections = hasCollections,
    isAdministrator = isAdministrator,
    seriesCard = seriesCard,
)

private fun seriesInput(
    card: Card = testCard(id = "series-1", itemType = "Series"),
    scopeSeason: Card? = null,
    scopeEpisodes: List<Card> = emptyList(),
    seasonStats: List<SeasonStats> = emptyList(),
    seriesPlay: SeriesPlayTarget? = null,
    isFavorite: Boolean = false,
    hasCollections: Boolean = false,
    isAdministrator: Boolean = false,
    highlightedSeasonNumber: Int? = null,
): MenuInput = MenuInput(
    card = card,
    itemType = card.itemType,
    scopeSeason = scopeSeason,
    scopeEpisodes = scopeEpisodes,
    seasonStats = seasonStats,
    seriesTarget = seriesPlay?.episode,
    primaryAction = DetailFormatting.resolvePrimaryAction(strings, card, seriesPlay),
    isFavorite = isFavorite,
    hasCollections = hasCollections,
    isAdministrator = isAdministrator,
    seriesCard = null,
    highlightedSeasonNumber = highlightedSeasonNumber,
)

private fun MenuModel.rowsOf(group: MenuGroup): List<MenuRow> = groups.firstOrNull { it.group == group }?.rows.orEmpty()
private fun MenuModel.has(group: MenuGroup): Boolean = groups.any { it.group == group }
private fun MenuModel.firstRow(): MenuAction? = groups.flatMap { it.rows }.firstOrNull()?.action

class DetailMenuModelTest {

    // -- §1.1 This title: Movie/Episode single-item marks -------------------

    @Test
    fun `movie never played shows Mark as watched, not unwatched`() {
        val model = buildMenu(strings, movieInput(card = testCard(itemType = "Movie", played = false)))
        val thisTitle = model.rowsOf(MenuGroup.THIS_TITLE)
        assertTrue(thisTitle.any { it.action == MenuAction.MarkWatched })
        assertFalse(thisTitle.any { it.action == MenuAction.MarkUnwatched })
    }

    @Test
    fun `movie never played -- no position, no played flag -- carries NEVER PLAYED subtext`() {
        val model = buildMenu(strings, movieInput(card = testCard(itemType = "Movie", played = false, positionTicks = 0)))
        val row = model.rowsOf(MenuGroup.THIS_TITLE).first { it.action == MenuAction.MarkWatched }
        assertEquals("NEVER PLAYED", row.subtext)
    }

    @Test
    fun `movie with progress but not yet marked played carries no NEVER PLAYED subtext`() {
        val model = buildMenu(strings, movieInput(card = testCard(itemType = "Movie", played = false, positionTicks = 100L)))
        val row = model.rowsOf(MenuGroup.THIS_TITLE).first { it.action == MenuAction.MarkWatched }
        assertNull(row.subtext)
    }

    @Test
    fun `movie already watched shows Mark as unwatched, not watched`() {
        val model = buildMenu(strings, movieInput(card = testCard(itemType = "Movie", played = true)))
        val thisTitle = model.rowsOf(MenuGroup.THIS_TITLE)
        assertTrue(thisTitle.any { it.action == MenuAction.MarkUnwatched })
        assertFalse(thisTitle.any { it.action == MenuAction.MarkWatched })
    }

    @Test
    fun `favorite row shows Add when not a favorite, Remove when it is`() {
        val notFavorite = buildMenu(strings, movieInput(isFavorite = false)).rowsOf(MenuGroup.THIS_TITLE)
        assertTrue(notFavorite.any { it.action == MenuAction.AddFavorite })
        val favorite = buildMenu(strings, movieInput(isFavorite = true)).rowsOf(MenuGroup.THIS_TITLE)
        assertTrue(favorite.any { it.action == MenuAction.RemoveFavorite })
    }

    // -- §1.2 which row is predicted for focus -------------------------------

    @Test
    fun `movie never played predicts Mark as watched`() {
        val model = buildMenu(strings, movieInput(card = testCard(itemType = "Movie", positionTicks = 0, played = false)))
        assertEquals(MenuAction.MarkWatched, model.focusOn)
    }

    @Test
    fun `movie mid-progress predicts Play from the beginning`() {
        val model = buildMenu(strings, movieInput(card = testCard(itemType = "Movie", positionTicks = 5_000L)))
        val predicted = model.focusOn
        assertTrue(predicted is MenuAction.PlayFromBeginning)
        assertTrue(model.rowsOf(MenuGroup.PLAYBACK).any { it.action == predicted })
    }

    @Test
    fun `movie with progress but no Playback rows falls back to the first row instead of naming an absent one`() {
        // Virtual movie: Unavailable primary action means no Playback group, so
        // focusOn must be null (fall back to row 0), never name a row that wasn't built.
        val card = testCard(itemType = "Movie", isVirtual = true, positionTicks = 5_000L)
        val model = buildMenu(strings, movieInput(card = card, primaryAction = DetailFormatting.PrimaryAction.Unavailable("Coming soon")))
        assertFalse(model.has(MenuGroup.PLAYBACK))
        assertNull(model.focusOn)
        assertEquals(MenuAction.MarkWatched, model.firstRow())
    }

    // -- §1.1 Library: Add to collection / Refresh metadata ------------------

    @Test
    fun `Add to collection is absent when the session collections list is empty`() {
        val model = buildMenu(strings, movieInput(hasCollections = false, isAdministrator = true))
        assertFalse(model.rowsOf(MenuGroup.LIBRARY).any { it.action == MenuAction.AddToCollection })
    }

    @Test
    fun `Add to collection is present when the session collections list is non-empty`() {
        val model = buildMenu(strings, movieInput(hasCollections = true))
        assertTrue(model.rowsOf(MenuGroup.LIBRARY).any { it.action == MenuAction.AddToCollection })
    }

    @Test
    fun `Refresh metadata is absent for a non-admin, present for an admin`() {
        assertFalse(buildMenu(strings, movieInput(isAdministrator = false)).rowsOf(MenuGroup.LIBRARY).any { it.action == MenuAction.RefreshMetadata })
        assertTrue(buildMenu(strings, movieInput(isAdministrator = true)).rowsOf(MenuGroup.LIBRARY).any { it.action == MenuAction.RefreshMetadata })
    }

    @Test
    fun `the Library group is absent entirely when it would have no rows`() {
        val model = buildMenu(strings, movieInput(hasCollections = false, isAdministrator = false))
        assertFalse(model.has(MenuGroup.LIBRARY))
    }

    // -- §1.1 Episode: Go to series -------------------------------------------

    @Test
    fun `Go to series is absent when the episode has no resolvable series`() {
        val model = buildMenu(strings, episodeInput(seriesCard = null))
        assertFalse(model.rowsOf(MenuGroup.LIBRARY).any { it.action is MenuAction.GoToSeries })
    }

    @Test
    fun `Go to series carries the series name verbatim, never re-cased`() {
        val series = testCard(id = "series-9", itemType = "Series", name = "sample series title")
        val model = buildMenu(strings, episodeInput(seriesCard = series))
        val row = model.rowsOf(MenuGroup.LIBRARY).first { it.action is MenuAction.GoToSeries }
        assertEquals("sample series title", row.subtext)
        assertEquals("sample series title", (row.action as MenuAction.GoToSeries).series.name)
    }

    @Test
    fun `episode Play from the beginning is present only once positionTicks is greater than zero`() {
        val fresh = buildMenu(strings, episodeInput(card = testCard(itemType = "Episode", positionTicks = 0)))
        assertFalse(fresh.rowsOf(MenuGroup.PLAYBACK).any { it.action is MenuAction.PlayFromBeginning })
        val resumed = buildMenu(strings, episodeInput(card = testCard(itemType = "Episode", positionTicks = 500L)))
        assertTrue(resumed.rowsOf(MenuGroup.PLAYBACK).any { it.action is MenuAction.PlayFromBeginning })
    }

    @Test
    fun `Play another version is there only for a title with several`() {
        listOf(movieInput(), episodeInput()).forEach { input ->
            fun has(input: MenuInput) = buildMenu(strings, input).rowsOf(MenuGroup.PLAYBACK).any { it.action == MenuAction.PlayAnotherVersion }
            assertFalse(has(input))
            assertTrue(has(input.copy(severalVersions = true)))
        }
    }

    // -- §1.1 Series (whole-series scope): mark rows -------------------------

    @Test
    fun `series mark rows sum the core's real-episode counts over every season, and both coexist when part-watched`() {
        val stats = listOf(testStats("season-1", have = 1), testStats("season-2", have = 1, watched = 1, missing = 3))
        val model = buildMenu(strings, seriesInput(seasonStats = stats))
        val thisTitle = model.rowsOf(MenuGroup.THIS_TITLE)
        val watchedRow = thisTitle.first { it.action is MenuAction.MarkScopeWatched }
        val unwatchedRow = thisTitle.first { it.action is MenuAction.MarkScopeUnwatched }
        assertEquals(1, (watchedRow.action as MenuAction.MarkScopeWatched).count)
        assertEquals("1 EPISODE", watchedRow.subtext)
        assertEquals(1, (unwatchedRow.action as MenuAction.MarkScopeUnwatched).count)
        assertEquals("Mark series as watched", watchedRow.label)
        assertEquals("Mark series as unwatched", unwatchedRow.label)
        assertFalse((watchedRow.action as MenuAction.MarkScopeWatched).isSeason)
    }

    @Test
    fun `a fully watched series shows only the unwatched mark row`() {
        val thisTitle = buildMenu(strings, seriesInput(seasonStats = listOf(testStats(have = 1, watched = 1, anyProgress = true)))).rowsOf(MenuGroup.THIS_TITLE)
        assertFalse(thisTitle.any { it.action is MenuAction.MarkScopeWatched })
        assertTrue(thisTitle.any { it.action is MenuAction.MarkScopeUnwatched })
    }

    @Test
    fun `a never-played series shows only the watched mark row`() {
        val thisTitle = buildMenu(strings, seriesInput(seasonStats = listOf(testStats(have = 1)))).rowsOf(MenuGroup.THIS_TITLE)
        assertTrue(thisTitle.any { it.action is MenuAction.MarkScopeWatched })
        assertFalse(thisTitle.any { it.action is MenuAction.MarkScopeUnwatched })
    }

    @Test
    fun `a series with zero episodes shows neither mark row, but still shows favorites`() {
        val thisTitle = buildMenu(strings, seriesInput(seasonStats = emptyList())).rowsOf(MenuGroup.THIS_TITLE)
        assertFalse(thisTitle.any { it.action is MenuAction.MarkScopeWatched })
        assertFalse(thisTitle.any { it.action is MenuAction.MarkScopeUnwatched })
        assertTrue(thisTitle.any { it.action == MenuAction.AddFavorite })
    }

    // -- §1.1 Series (season scope): mark rows use the season wording -------

    @Test
    fun `season scope mark rows read season, and count only that season's episodes`() {
        val season = testCard(id = "season-2", itemType = "Season", indexNumber = 2)
        val scopeEpisodes = listOf(
            testCard(id = "s2e1", itemType = "Episode", parentIndexNumber = 2, indexNumber = 1, played = false),
            testCard(id = "s2e2", itemType = "Episode", parentIndexNumber = 2, indexNumber = 2, played = true),
        )
        // A watched episode outside the scoped season must not leak into the count.
        val stats = listOf(testStats("season-1", have = 1, watched = 1), testStats("season-2", have = 2, watched = 1))
        val model = buildMenu(strings, seriesInput(scopeSeason = season, scopeEpisodes = scopeEpisodes, seasonStats = stats))
        val thisTitle = model.rowsOf(MenuGroup.THIS_TITLE)
        val watchedRow = thisTitle.first { it.action is MenuAction.MarkScopeWatched }
        val unwatchedRow = thisTitle.first { it.action is MenuAction.MarkScopeUnwatched }
        assertEquals("Mark season as watched", watchedRow.label)
        assertEquals("Mark season as unwatched", unwatchedRow.label)
        assertEquals(1, (watchedRow.action as MenuAction.MarkScopeWatched).count)
        assertEquals(1, (unwatchedRow.action as MenuAction.MarkScopeUnwatched).count)
        assertTrue((watchedRow.action as MenuAction.MarkScopeWatched).isSeason)
    }

    @Test
    fun `season scope counts the shown season, so its rows survive a failed or stale summary`() {
        val season = testCard(id = "season-2", itemType = "Season", indexNumber = 2)
        val shown = listOf(
            testCard(id = "s2e1", itemType = "Episode", parentIndexNumber = 2, indexNumber = 1, played = false),
            testCard(id = "s2e2", itemType = "Episode", parentIndexNumber = 2, indexNumber = 2, played = true),
            testCard(id = "s2e3", itemType = "Episode", parentIndexNumber = 2, indexNumber = 3, isVirtual = true),
        )
        val stale = listOf(testStats("season-2", have = 9, watched = 9))
        for (stats in listOf(emptyList(), stale)) {
            val model = buildMenu(strings, seriesInput(scopeSeason = season, scopeEpisodes = shown, seasonStats = stats))
            val actions = model.groups.flatMap { it.rows }.map { it.action }
            assertTrue(MenuAction.MarkScopeWatched(1, isSeason = true) in actions)
            assertTrue(MenuAction.MarkScopeUnwatched(1, isSeason = true) in actions)
            assertTrue(MenuAction.PlayRandom(2) in actions)
        }
        val empty = buildMenu(strings, seriesInput(scopeSeason = season, scopeEpisodes = emptyList(), seasonStats = stale))
        assertFalse(empty.rowsOf(MenuGroup.PLAYBACK).any { it.action is MenuAction.PlayRandom })
    }

    // -- §1.1 Playback: Play next unwatched subtext, both forms --------------

    @Test
    fun `whole-series Play next unwatched subtext is S s E n, even crossing into a different season`() {
        val target = testCard(id = "target", itemType = "Episode", parentIndexNumber = 3, indexNumber = 7, played = false)
        val model = buildMenu(strings, seriesInput(seriesPlay = testSeriesPlay(target, kind = SeriesPlayKind.NEXT_UP)))
        val row = model.rowsOf(MenuGroup.PLAYBACK).first { it.action is MenuAction.PlayNextUnwatched }
        assertEquals("S3 E7", row.subtext)
    }

    @Test
    fun `season-scope Play next unwatched subtext is E n only`() {
        val season = testCard(id = "season-2", itemType = "Season", indexNumber = 2)
        val target = testCard(id = "target", itemType = "Episode", parentIndexNumber = 2, indexNumber = 5, played = false)
        val model = buildMenu(strings, seriesInput(scopeSeason = season, scopeEpisodes = listOf(target)))
        val row = model.rowsOf(MenuGroup.PLAYBACK).first { it.action is MenuAction.PlayNextUnwatched }
        assertEquals("E5", row.subtext)
    }

    @Test
    fun `Play next unwatched subtext is absent when the episode number itself is missing`() {
        val target = testCard(id = "target", itemType = "Episode", parentIndexNumber = 3, indexNumber = null, played = false)
        val model = buildMenu(strings, seriesInput(seriesPlay = testSeriesPlay(target, kind = SeriesPlayKind.NEXT_UP)))
        val row = model.rowsOf(MenuGroup.PLAYBACK).first { it.action is MenuAction.PlayNextUnwatched }
        assertNull(row.subtext)
    }

    @Test
    fun `season scope prefers an in-progress episode over the first unplayed one`() {
        val season = testCard(id = "season-1", itemType = "Season", indexNumber = 1)
        val unplayedFirst = testCard(id = "e1", itemType = "Episode", parentIndexNumber = 1, indexNumber = 1, played = false)
        val inProgress = testCard(id = "e2", itemType = "Episode", parentIndexNumber = 1, indexNumber = 2, played = false, positionTicks = 500L)
        val scope = listOf(unplayedFirst, inProgress)
        val model = buildMenu(strings, seriesInput(scopeSeason = season, scopeEpisodes = scope))
        val row = model.rowsOf(MenuGroup.PLAYBACK).first { it.action is MenuAction.PlayNextUnwatched }
        assertEquals("e2", (row.action as MenuAction.PlayNextUnwatched).targetId)
    }

    // -- §1.1 Playback: Play from the beginning / Play something random -----

    @Test
    fun `series Play from the beginning is present only when the primary action is a resume`() {
        val playable = testCard(id = "e1", itemType = "Episode", played = false)
        val notResuming = buildMenu(strings, seriesInput(seriesPlay = testSeriesPlay(playable, kind = SeriesPlayKind.NEXT_UP)))
            .rowsOf(MenuGroup.PLAYBACK)
        assertFalse(notResuming.any { it.action is MenuAction.PlayFromBeginning })

        val resuming = testCard(id = "e1", itemType = "Episode", positionTicks = 100L)
        val model = buildMenu(strings, seriesInput(seriesPlay = testSeriesPlay(resuming)))
        assertTrue(model.rowsOf(MenuGroup.PLAYBACK).any { it.action is MenuAction.PlayFromBeginning })
    }

    @Test
    fun `season scope never shows Play from the beginning`() {
        val season = testCard(id = "season-1", itemType = "Season", indexNumber = 1)
        val resuming = testCard(id = "e1", itemType = "Episode", parentIndexNumber = 1, positionTicks = 100L)
        val model = buildMenu(strings, seriesInput(scopeSeason = season, scopeEpisodes = listOf(resuming)))
        assertFalse(model.rowsOf(MenuGroup.PLAYBACK).any { it.action is MenuAction.PlayFromBeginning })
    }

    @Test
    fun `Play something random counts every real episode in scope, watched or not`() {
        val model = buildMenu(strings, seriesInput(seasonStats = listOf(testStats(have = 2, watched = 1, missing = 1))))
        val row = model.rowsOf(MenuGroup.PLAYBACK).first { it.action is MenuAction.PlayRandom }
        assertEquals(2, (row.action as MenuAction.PlayRandom).count)
        assertEquals("FROM 2", row.subtext)
    }

    @Test
    fun `Play something random is absent when the scope has no non-virtual episodes`() {
        val model = buildMenu(strings, seriesInput(seasonStats = listOf(testStats(missing = 1))))
        assertFalse(model.rowsOf(MenuGroup.PLAYBACK).any { it.action is MenuAction.PlayRandom })
    }

    // -- §1.1 Library: season scope drops Add to collection ------------------

    @Test
    fun `season scope never shows Add to collection, even with collections available`() {
        val season = testCard(id = "season-1", itemType = "Season", indexNumber = 1)
        val model = buildMenu(strings, seriesInput(scopeSeason = season, hasCollections = true, isAdministrator = true))
        val library = model.rowsOf(MenuGroup.LIBRARY)
        assertFalse(library.any { it.action == MenuAction.AddToCollection })
        assertTrue(library.any { it.action == MenuAction.RefreshMetadata })
    }

    @Test
    fun `season scope marks favorites and refresh metadata SERIES -- both still act on the whole series`() {
        val season = testCard(id = "season-1", itemType = "Season", indexNumber = 1)
        val model = buildMenu(strings, seriesInput(scopeSeason = season, isFavorite = true, isAdministrator = true))
        val favoriteRow = model.rowsOf(MenuGroup.THIS_TITLE).first { it.action == MenuAction.RemoveFavorite }
        val refreshRow = model.rowsOf(MenuGroup.LIBRARY).first { it.action == MenuAction.RefreshMetadata }
        assertEquals("SERIES", favoriteRow.subtext)
        assertEquals("SERIES", refreshRow.subtext)
    }

    @Test
    fun `whole-series scope never carries the SERIES subtext on favorites or refresh metadata`() {
        val model = buildMenu(strings, seriesInput(isFavorite = true, isAdministrator = true))
        val favoriteRow = model.rowsOf(MenuGroup.THIS_TITLE).first { it.action == MenuAction.RemoveFavorite }
        val refreshRow = model.rowsOf(MenuGroup.LIBRARY).first { it.action == MenuAction.RefreshMetadata }
        assertNull(favoriteRow.subtext)
        assertNull(refreshRow.subtext)
    }

    // -- §1.2 series/season focusOn: "played OR positionTicks" --------------

    @Test
    fun `fully watched series has no Play next unwatched row, so focus falls back to the first row`() {
        // Fully watched: no resume or next-unwatched target, but Play-random still
        // counts the episode so Playback exists; docs/19 §1.2's predicted row is
        // absent, so focusOn is null (row 0).
        val model = buildMenu(strings, seriesInput(seasonStats = listOf(testStats(have = 1, watched = 1, anyProgress = true))))
        assertTrue(model.has(MenuGroup.PLAYBACK))
        assertNull(model.focusOn)
    }

    @Test
    fun `series with no progress anywhere predicts Mark series as watched even though Playback exists`() {
        // Playback group exists (an unplayed episode), but nothing has progress,
        // so focusOn must not guess a Playback row.
        val model = buildMenu(strings, seriesInput(seasonStats = listOf(testStats(have = 1))))
        assertTrue(model.has(MenuGroup.PLAYBACK))
        assertTrue(model.focusOn is MenuAction.MarkScopeWatched)
    }

    @Test
    fun `episode predicts Play from the beginning when it exists, else falls back to the first row`() {
        val resuming = buildMenu(strings, episodeInput(card = testCard(itemType = "Episode", positionTicks = 100L)))
        assertTrue(resuming.focusOn is MenuAction.PlayFromBeginning)

        val fresh = buildMenu(strings, episodeInput(card = testCard(itemType = "Episode", positionTicks = 0, played = false)))
        assertNull(fresh.focusOn)
        assertEquals(MenuAction.MarkWatched, fresh.firstRow())
    }

    // -- §1.3 Add to collection: alreadyIn -----------------------------------

    @Test
    fun `buildCollectionRows marks alreadyIn only for a collection id present in memberOfCollections`() {
        val collections = listOf(CollectionInfo(id = "c1", name = "Christmas"), CollectionInfo(id = "c2", name = "Date Night"))
        val rows = buildCollectionRows(collections, memberOfCollections = setOf("c2"))
        assertFalse(rows.first { it.collection.id == "c1" }.alreadyIn)
        assertTrue(rows.first { it.collection.id == "c2" }.alreadyIn)
    }

    @Test
    fun `buildCollectionRows preserves the server's own order and names verbatim`() {
        val collections = listOf(CollectionInfo(id = "c1", name = "sample collection name"))
        val rows = buildCollectionRows(collections, memberOfCollections = emptySet())
        assertEquals("sample collection name", rows.single().collection.name)
    }

    @Test
    fun `pickRandom never returns a virtual episode`() {
        val episodes = listOf(
            testCard(id = "virtual", itemType = "Episode", isVirtual = true),
            testCard(id = "real", itemType = "Episode", isVirtual = false),
        )
        repeat(20) {
            val picked = pickRandom(episodes, Random(it))
            assertEquals("real", picked?.id)
        }
    }

    @Test
    fun `pickRandom returns null when there is nothing pickable`() {
        assertNull(pickRandom(emptyList(), Random(0)))
        assertNull(pickRandom(listOf(testCard(id = "only-virtual", itemType = "Episode", isVirtual = true)), Random(0)))
    }
    @Test
    fun `play next unwatched reads E-only when the target sits in the highlighted season, even without an explicit scope`() {
        val target = testCard(id = "e2", itemType = "Episode", played = false, parentIndexNumber = 1, indexNumber = 2)
        val play = testSeriesPlay(target, kind = SeriesPlayKind.NEXT_UP)
        val highlighted = buildMenu(strings, seriesInput(seriesPlay = play, highlightedSeasonNumber = 1))
        assertEquals("E2", highlighted.rowsOf(MenuGroup.PLAYBACK).first { it.action is MenuAction.PlayNextUnwatched }.subtext)
        val other = buildMenu(strings, seriesInput(seriesPlay = play, highlightedSeasonNumber = 3))
        assertEquals("S1 E2", other.rowsOf(MenuGroup.PLAYBACK).first { it.action is MenuAction.PlayNextUnwatched }.subtext)
    }

    // -- docs/19 §Collection: the BoxSet scope -----------------------------

    private fun boxSetInput(isFavorite: Boolean = false, hasCollections: Boolean = true, isAdministrator: Boolean = false): MenuInput {
        val card = testCard(id = "box-1", itemType = "BoxSet")
        return MenuInput(
            card = card,
            itemType = "BoxSet",
            scopeSeason = null,
            scopeEpisodes = emptyList(),
            seasonStats = emptyList(),
            seriesTarget = null,
            primaryAction = DetailFormatting.resolvePrimaryAction(strings, card, null),
            isFavorite = isFavorite,
            hasCollections = hasCollections,
            isAdministrator = isAdministrator,
            seriesCard = null,
        )
    }

    @Test
    fun `a collection offers only the favorite toggle for a regular user`() {
        val menu = buildMenu(strings, boxSetInput())
        assertEquals(listOf(MenuAction.AddFavorite), menu.groups.flatMap { it.rows }.map { it.action })
        assertNull(menu.focusOn)
    }

    @Test
    fun `a collection flips to Remove from favorites and never offers watched marks, play rows or Add to collection`() {
        val actions = buildMenu(strings, boxSetInput(isFavorite = true, hasCollections = true)).groups.flatMap { it.rows }.map { it.action }
        assertEquals(listOf(MenuAction.RemoveFavorite), actions)
    }

    @Test
    fun `a collection adds Refresh metadata for an administrator only`() {
        val admin = buildMenu(strings, boxSetInput(isAdministrator = true)).groups.flatMap { it.rows }.map { it.action }
        assertEquals(listOf(MenuAction.AddFavorite, MenuAction.RefreshMetadata), admin)
        assertFalse(buildMenu(strings, boxSetInput(isAdministrator = false)).has(MenuGroup.LIBRARY))
    }

    // -- docs/28 §1: Watch together -------------------------------------------------

    private fun MenuModel.watchTogether(): MenuAction.WatchTogether? =
        rowsOf(MenuGroup.PLAYBACK).map { it.action }.filterIsInstance<MenuAction.WatchTogether>().singleOrNull()

    @Test
    fun `watch together holds a playable movie or episode with its resume position`() {
        val fresh = testCard(id = "movie-1", itemType = "Movie")
        assertEquals(MenuAction.WatchTogether("movie-1", 0L), buildMenu(strings, movieInput(card = fresh)).watchTogether())
        val resumed = testCard(id = "movie-2", itemType = "Movie", positionTicks = 9_000L)
        assertEquals(MenuAction.WatchTogether("movie-2", 9_000L), buildMenu(strings, movieInput(card = resumed)).watchTogether())
        val episode = testCard(id = "ep-1", itemType = "Episode", positionTicks = 7_000L)
        assertEquals(MenuAction.WatchTogether("ep-1", 7_000L), buildMenu(strings, episodeInput(card = episode)).watchTogether())
    }

    @Test
    fun `watch together on a series holds the episode its play action targets`() {
        val episodes = listOf(
            testCard(id = "e1", itemType = "Episode", played = true),
            testCard(id = "e2", itemType = "Episode", positionTicks = 5_000L, parentIndexNumber = 1, indexNumber = 2),
        )
        val input = seriesInput(seriesPlay = testSeriesPlay(episodes[1]))
        assertEquals(MenuAction.WatchTogether("e2", 5_000L), buildMenu(strings, input).watchTogether())
    }

    @Test
    fun `watch together is absent without a playable target and on a collection`() {
        val virtual = testCard(itemType = "Movie", isVirtual = true)
        assertNull(buildMenu(strings, movieInput(card = virtual, primaryAction = DetailFormatting.PrimaryAction.Unavailable("Coming soon"))).watchTogether())
        assertNull(buildMenu(strings, movieInput(primaryAction = DetailFormatting.PrimaryAction.None)).watchTogether())
        assertNull(buildMenu(strings, seriesInput(seasonStats = listOf(testStats(have = 1, watched = 1, anyProgress = true)))).watchTogether())
        val boxSet = testCard(id = "set-1", itemType = "BoxSet")
        val playable = DetailFormatting.PrimaryAction.Playable("Play", "member-1", hasProgress = false)
        assertNull(buildMenu(strings, movieInput(card = boxSet, primaryAction = playable)).watchTogether())
    }

    @Test
    fun `the hold that opened the panel selects nothing, a fresh press does`() {
        val gate = ConfirmGate()
        // The row's hold: its first repeat opened the panel, so the panel sees only the rest of it.
        assertTrue("repeat", gate.swallow(Key.DirectionCenter, down = true, repeatCount = 2))
        assertTrue("release", gate.swallow(Key.DirectionCenter, down = false, repeatCount = 0))
        assertFalse("fresh press", gate.swallow(Key.DirectionCenter, down = true, repeatCount = 0))
        assertFalse("its release", gate.swallow(Key.DirectionCenter, down = false, repeatCount = 0))
        assertFalse("Enter after arming", gate.swallow(Key.Enter, down = true, repeatCount = 1))
        assertFalse("other keys pass", ConfirmGate().swallow(Key.DirectionDown, down = true, repeatCount = 3))
    }

    @Test
    fun `leaving the panel disarms it`() {
        val gate = ConfirmGate()
        gate.swallow(Key.Enter, down = true, repeatCount = 0)
        gate.reset()
        assertTrue(gate.swallow(Key.NumPadEnter, down = false, repeatCount = 0))
    }
}
