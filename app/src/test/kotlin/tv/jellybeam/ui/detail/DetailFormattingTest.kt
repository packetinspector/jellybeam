package tv.jellybeam.ui.detail

import tv.jellybeam.i18n.ResourceUiStrings
import tv.jellybeam.ui.cards.ArtSource
import tv.jellybeam.ui.cards.testCard
import java.io.File
import java.time.Instant
import java.util.Locale
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.jellybeam_core.AudioSpatialKind
import uniffi.jellybeam_core.Card
import uniffi.jellybeam_core.ChangeEvent
import uniffi.jellybeam_core.ImageKind
import uniffi.jellybeam_core.ItemDetail
import uniffi.jellybeam_core.MediaStreamInfo
import uniffi.jellybeam_core.MediaStreamKind
import uniffi.jellybeam_core.PersonInfo
import uniffi.jellybeam_core.Playability
import uniffi.jellybeam_core.PlayabilityReason
import uniffi.jellybeam_core.SeasonStats
import uniffi.jellybeam_core.SeriesPlayKind
import uniffi.jellybeam_core.SeriesPlayTarget
import uniffi.jellybeam_core.VersionRow

private val strings = ResourceUiStrings.default

/** [MediaStreamInfo] fixture builder; every field defaults to "unknown", same fail-open shape as
 * [testCard]. */
private fun testStream(
    streamType: MediaStreamKind,
    codec: String? = null,
    width: Int? = null,
    height: Int? = null,
    channels: Int? = null,
    bitRate: Int? = null,
    bitDepth: Int? = null,
    isDefault: Boolean = false,
    videoRange: String? = null,
    videoRangeType: String? = null,
    profile: String? = null,
    sampleRate: Int? = null,
    avgFrameRate: Float? = null,
    audioSpatial: AudioSpatialKind? = null,
    language: String? = null,
    title: String? = null,
    isTextSubtitle: Boolean = false,
): MediaStreamInfo = MediaStreamInfo(
    index = null,
    streamType = streamType,
    codec = codec,
    language = language,
    displayTitle = null,
    width = width,
    height = height,
    channels = channels,
    bitRate = bitRate,
    bitDepth = bitDepth,
    isDefault = isDefault,
    videoRange = videoRange,
    videoRangeType = videoRangeType,
    profile = profile,
    sampleRate = sampleRate,
    avgFrameRate = avgFrameRate,
    audioSpatial = audioSpatial,
    title = title,
    isTextSubtitle = isTextSubtitle,
)

private fun testPerson(
    id: String? = "person-1",
    name: String? = "Name",
    role: String? = null,
    personType: String? = "Actor",
    primaryImageTag: String? = "tag",
): PersonInfo = PersonInfo(id = id, name = name, role = role, personType = personType, primaryImageTag = primaryImageTag)

/** [ItemDetail] fixture builder; every field defaults to "unknown/empty", same fail-open shape as
 * [testCard]. */
private fun testItemDetail(
    id: String = "item-1",
    genres: List<String> = emptyList(),
    officialRating: String? = null,
    communityRating: Float? = null,
    criticRating: Float? = null,
    productionYear: Int? = null,
    endYear: Int? = null,
    status: String? = null,
    studios: List<String> = emptyList(),
    overview: String? = null,
    runTimeTicks: Long? = null,
    container: String? = null,
    people: List<PersonInfo> = emptyList(),
    mediaStreams: List<MediaStreamInfo> = emptyList(),
    playability: Playability = Playability.Unknown,
): ItemDetail = ItemDetail(
    id = id,
    name = "Item",
    itemType = "Movie",
    seriesName = null,
    parentIndexNumber = null,
    indexNumber = null,
    premiereDate = null,
    playCount = 0,
    lastPlayedDate = null,
    genres = genres,
    officialRating = officialRating,
    communityRating = communityRating,
    criticRating = criticRating,
    productionYear = productionYear,
    endYear = endYear,
    status = status,
    studios = studios,
    overview = overview,
    runTimeTicks = runTimeTicks,
    container = container,
    people = people,
    mediaStreams = mediaStreams,
    chapters = emptyList(),
    dateCreated = null,
    sizeBytes = null,
    recursiveItemCount = null,
    childCount = null,
    directors = emptyList(),
    writers = emptyList(),
    playability = playability,
)

class DetailFormattingTest {

    // -- heroPosterArtSource -------------------------------------------

    @Test
    fun `heroPosterArtSource omits the poster slot entirely for an Episode`() {
        val episode = testCard(itemType = "Episode", primaryTag = "own-tag")
        assertNull(DetailFormatting.heroPosterArtSource(episode))
    }

    @Test
    fun `heroPosterArtSource prefers the item's own primary tag`() {
        val movie = testCard(itemType = "Movie", id = "m1", primaryTag = "own-tag")
        assertEquals(
            ArtSource.Own("m1", "own-tag", ImageKind.PRIMARY),
            DetailFormatting.heroPosterArtSource(movie),
        )
    }

    @Test
    fun `heroPosterArtSource falls back to the series primary tag`() {
        val series = testCard(itemType = "Series", primaryTag = null, seriesId = "s1", seriesPrimaryTag = "series-tag")
        assertEquals(
            ArtSource.Fallback("s1", "series-tag", ImageKind.PRIMARY),
            DetailFormatting.heroPosterArtSource(series),
        )
    }

    @Test
    fun `heroPosterArtSource is None when nothing in the chain resolves`() {
        val series = testCard(itemType = "Series", primaryTag = null, seriesId = null, seriesPrimaryTag = null)
        assertEquals(ArtSource.None, DetailFormatting.heroPosterArtSource(series))
    }

    // -- movieMetaLine ---------------------------------------------------

    @Test
    fun `movieMetaLine joins year and runtime with the wide separator`() {
        assertEquals("2020  ·  1h 30m", DetailFormatting.movieMetaLine(strings, 2020, 9 * 10_000_000L * 60 * 10, null))
    }

    @Test
    fun `movieMetaLine drops a missing runtime instead of formatting a stray 0m -- the bug this pass fixes`() {
        assertEquals("2020", DetailFormatting.movieMetaLine(strings, 2020, null, null))
    }

    @Test
    fun `movieMetaLine drops a missing year`() {
        assertEquals("45m", DetailFormatting.movieMetaLine(strings, null, 45 * 60 * 10_000_000L, null))
    }

    /** docs/07 Several versions: the count alone, after year and length; nothing with one version. */
    @Test
    fun `movie and episode lines count several versions`() {
        val hour = 60 * 60 * 10_000_000L
        for (one in listOf(null, 0, 1)) {
            assertEquals("2020  ·  1h 0m", DetailFormatting.movieMetaLine(strings, 2020, hour, one))
            assertEquals(listOf("2020", "1h 0m", "TV-PG"), DetailFormatting.episodeHeaderItems(strings, 2020, hour, one, "TV-PG", emptyList()))
        }
        assertEquals("2020  ·  1h 0m  ·  4 versions", DetailFormatting.movieMetaLine(strings, 2020, hour, 4))
        assertEquals("1h 0m  ·  4 versions", DetailFormatting.movieMetaLine(strings, null, hour, 4))
        assertEquals("2020  ·  4 versions", DetailFormatting.movieMetaLine(strings, 2020, null, 4))
        assertEquals("4 versions", DetailFormatting.movieMetaLine(strings, null, null, 4))
        assertEquals(
            listOf("2020", "1h 0m", "2 versions", "TV-PG", "Comedy"),
            DetailFormatting.episodeHeaderItems(strings, 2020, hour, 2, "TV-PG", listOf("Comedy")),
        )
        assertEquals(listOf("2 versions"), DetailFormatting.episodeHeaderItems(strings, null, null, 2, null, emptyList()))
        val french = ResourceUiStrings(File("src/main/res/values-fr"))
        assertEquals("2020  ·  4 versions", DetailFormatting.movieMetaLine(french, 2020, null, 4))
    }

    @Test
    fun `movieMetaLine is null when both halves are missing`() {
        assertNull(DetailFormatting.movieMetaLine(strings, null, null, null))
    }

    // -- yearRangeLabel ----------------------------------------------------

    @Test
    fun `yearRangeLabel shows a real range once an end year is known`() {
        assertEquals("2007–2013", DetailFormatting.yearRangeLabel(2007, endYear = 2013, status = "Ended"))
    }

    @Test
    fun `yearRangeLabel trails a dash for a still-Continuing series with no end year yet`() {
        assertEquals("2020–", DetailFormatting.yearRangeLabel(2020, endYear = null, status = "Continuing"))
    }

    @Test
    fun `yearRangeLabel is a bare year for a series that ended without ever getting an EndDate`() {
        assertEquals("2020", DetailFormatting.yearRangeLabel(2020, endYear = null, status = "Ended"))
    }

    @Test
    fun `yearRangeLabel is a bare year before ItemDetail has loaded -- never assumes still-airing`() {
        assertEquals("2020", DetailFormatting.yearRangeLabel(2020))
    }

    @Test
    fun `yearRangeLabel is null with no production year to anchor a range to`() {
        assertNull(DetailFormatting.yearRangeLabel(null, endYear = 2013, status = "Ended"))
    }

    // -- resolvePrimaryAction: Movie/Episode -----------------------------

    @Test
    fun `an unstarted Movie resolves to plain Play`() {
        val movie = testCard(itemType = "Movie", id = "m1", positionTicks = 0)
        val action = DetailFormatting.resolvePrimaryAction(strings, movie, null)
        assertEquals(DetailFormatting.PrimaryAction.Playable("Play", "m1", hasProgress = false), action)
    }

    @Test
    fun `a Movie with progress resolves to Resume and carries hasProgress`() {
        val movie = testCard(itemType = "Movie", id = "m1", positionTicks = 500)
        val action = DetailFormatting.resolvePrimaryAction(strings, movie, null)
        assertEquals(DetailFormatting.PrimaryAction.Playable("Resume", "m1", hasProgress = true), action)
    }

    @Test
    fun `a plain Video resolves to Play and to Resume with progress`() {
        val fresh = testCard(itemType = "Video", id = "v1", positionTicks = 0)
        assertEquals(
            DetailFormatting.PrimaryAction.Playable("Play", "v1", hasProgress = false),
            DetailFormatting.resolvePrimaryAction(strings, fresh, null),
        )
        val started = testCard(itemType = "Video", id = "v1", positionTicks = 500)
        assertEquals(
            DetailFormatting.PrimaryAction.Playable("Resume", "v1", hasProgress = true),
            DetailFormatting.resolvePrimaryAction(strings, started, null),
        )
    }

    @Test
    fun `MusicVideo and Recording are playable single items, a folder is not`() {
        for (type in listOf("MusicVideo", "Recording")) {
            val card = testCard(itemType = type, id = "x1", positionTicks = 0)
            assertEquals(DetailFormatting.PrimaryAction.Playable("Play", "x1", hasProgress = false), DetailFormatting.resolvePrimaryAction(strings, card, null))
        }
        val folder = testCard(itemType = "ChannelFolderItem", id = "f1", positionTicks = 0)
        assertEquals(DetailFormatting.PrimaryAction.None, DetailFormatting.resolvePrimaryAction(strings, folder, null))
    }

    @Test
    fun `a virtual Episode is Unavailable with the virtual-status label, not Playable`() {
        val now = Instant.parse("2026-01-01T00:00:00Z")
        val episode = testCard(itemType = "Episode", isVirtual = true, premiereDate = "2026-03-04T00:00:00Z")
        val action = DetailFormatting.resolvePrimaryAction(strings, episode, null, now)
        assertEquals(DetailFormatting.PrimaryAction.Unavailable("Airs Mar 4"), action)
    }

    @Test
    fun `an unknown item type resolves to None`() {
        val boxSet = testCard(itemType = "BoxSet")
        assertEquals(DetailFormatting.PrimaryAction.None, DetailFormatting.resolvePrimaryAction(strings, boxSet, null))
    }

    // -- resolvePrimaryAction: Series (the pick is the core's, pinned in next_episode.rs) --

    @Test
    fun `a Series Resume pick labels Resume with a full S-E`() {
        val series = testCard(itemType = "Series")
        val resuming = testCard(id = "ep-6", itemType = "Episode", parentIndexNumber = 2, indexNumber = 6, positionTicks = 100)
        val action = DetailFormatting.resolvePrimaryAction(strings, series, testSeriesPlay(resuming))
        assertEquals(DetailFormatting.PrimaryAction.Playable("Resume S2 E6", "ep-6", hasProgress = true), action)
    }

    @Test
    fun `a Series resume target missing either S or E number degrades to plain Resume, never S question E`() {
        val series = testCard(itemType = "Series")
        val noSeason = testCard(id = "ep-6", itemType = "Episode", parentIndexNumber = null, indexNumber = 6, positionTicks = 100)
        val noEpisode = testCard(id = "ep-7", itemType = "Episode", parentIndexNumber = 2, indexNumber = null, positionTicks = 100)
        assertEquals(
            DetailFormatting.PrimaryAction.Playable("Resume", "ep-6", hasProgress = true),
            DetailFormatting.resolvePrimaryAction(strings, series, testSeriesPlay(noSeason)),
        )
        assertEquals(
            DetailFormatting.PrimaryAction.Playable("Resume", "ep-7", hasProgress = true),
            DetailFormatting.resolvePrimaryAction(strings, series, testSeriesPlay(noEpisode)),
        )
    }

    @Test
    fun `a Series NextUp pick is plain Play without progress`() {
        val series = testCard(itemType = "Series")
        val unplayed = testCard(id = "ep-2", itemType = "Episode", parentIndexNumber = 1, indexNumber = 2)
        val action = DetailFormatting.resolvePrimaryAction(strings, series, testSeriesPlay(unplayed, kind = SeriesPlayKind.NEXT_UP))
        assertEquals(DetailFormatting.PrimaryAction.Playable("Play", "ep-2", hasProgress = false), action)
    }

    @Test
    fun `a Series Replay pick or no pick resolves to None -- no rewatch pill is spec'd`() {
        val series = testCard(itemType = "Series")
        val watched = testCard(id = "ep-1", itemType = "Episode", parentIndexNumber = 1, indexNumber = 1, played = true)
        assertEquals(
            DetailFormatting.PrimaryAction.None,
            DetailFormatting.resolvePrimaryAction(strings, series, testSeriesPlay(watched, kind = SeriesPlayKind.REPLAY)),
        )
        assertEquals(DetailFormatting.PrimaryAction.None, DetailFormatting.resolvePrimaryAction(strings, series, null))
    }

    // -- defaultSeason ----------------------------------------------------

    @Test
    fun `defaultSeason skips a Specials season named exactly Specials`() {
        val specials = testCard(id = "s0", itemType = "Season", indexNumber = 0, name = "Specials")
        val season1 = testCard(id = "s1", itemType = "Season", indexNumber = 1, name = "Season 1")
        assertEquals(season1, DetailFormatting.defaultSeason(listOf(specials, season1)))
    }

    @Test
    fun `defaultSeason skips a season indexed 0 even if not named Specials`() {
        val season0 = testCard(id = "s0", itemType = "Season", indexNumber = 0, name = "Odd server data")
        val season1 = testCard(id = "s1", itemType = "Season", indexNumber = 1, name = "Season 1")
        assertEquals(season1, DetailFormatting.defaultSeason(listOf(season0, season1)))
    }

    @Test
    fun `defaultSeason falls back to the first season when every season is special`() {
        val specials = testCard(id = "s0", itemType = "Season", indexNumber = 0, name = "Specials")
        assertEquals(specials, DetailFormatting.defaultSeason(listOf(specials)))
    }

    @Test
    fun `defaultSeason is null for an empty season list`() {
        assertNull(DetailFormatting.defaultSeason(emptyList()))
    }

    // -- resolveResumeSeason (series page resume-season preselection) ----

    @Test
    fun `resolveResumeSeason lands on the Resume or NextUp pick's season`() {
        val season1 = testCard(id = "s1", itemType = "Season", indexNumber = 1)
        val season2 = testCard(id = "s2", itemType = "Season", indexNumber = 2)
        val season3 = testCard(id = "s3", itemType = "Season", indexNumber = 3)
        val s2e2 = testCard(id = "s2e2", itemType = "Episode", parentIndexNumber = 2, indexNumber = 2, positionTicks = 500)
        val s3e1 = testCard(id = "s3e1", itemType = "Episode", parentIndexNumber = 3, indexNumber = 1)
        val seasons = listOf(season1, season2, season3)
        assertEquals(season2, DetailFormatting.resolveResumeSeason(seasons, testSeriesPlay(s2e2, seasonId = "s2")))
        assertEquals(season3, DetailFormatting.resolveResumeSeason(seasons, testSeriesPlay(s3e1, seasonId = "s3", kind = SeriesPlayKind.NEXT_UP)))
    }

    @Test
    fun `resolveResumeSeason falls back to the first season for a fully-watched series -- documented, no rewatch target spec'd`() {
        val specials = testCard(id = "s0", itemType = "Season", indexNumber = 0, name = "Specials")
        val season1 = testCard(id = "s1", itemType = "Season", indexNumber = 1)
        val season2 = testCard(id = "s2", itemType = "Season", indexNumber = 2)
        val s2e1 = testCard(id = "s2e1", itemType = "Episode", parentIndexNumber = 2, indexNumber = 1, played = true)
        val replay = testSeriesPlay(s2e1, seasonId = "s2", kind = SeriesPlayKind.REPLAY)
        assertEquals(season1, DetailFormatting.resolveResumeSeason(listOf(specials, season1, season2), replay))
    }

    @Test
    fun `resolveResumeSeason with no pick falls back to each season's own unplayedCount`() {
        val season1 = testCard(id = "s1", itemType = "Season", indexNumber = 1, unplayedCount = 0)
        val season2 = testCard(id = "s2", itemType = "Season", indexNumber = 2, unplayedCount = 4)
        assertEquals(season2, DetailFormatting.resolveResumeSeason(listOf(season1, season2), null))
    }

    @Test
    fun `resolveResumeSeason treats a missing unplayedCount as eligible, not as fully watched`() {
        val season1 = testCard(id = "s1", itemType = "Season", indexNumber = 1, unplayedCount = null)
        val season2 = testCard(id = "s2", itemType = "Season", indexNumber = 2, unplayedCount = null)
        assertEquals(season1, DetailFormatting.resolveResumeSeason(listOf(season1, season2), null))
    }

    @Test
    fun `resolveResumeSeason skips a Specials season for the per-season fallback signal`() {
        val specials = testCard(id = "s0", itemType = "Season", indexNumber = 0, name = "Specials", unplayedCount = 3)
        val season1 = testCard(id = "s1", itemType = "Season", indexNumber = 1, unplayedCount = 0)
        val season2 = testCard(id = "s2", itemType = "Season", indexNumber = 2, unplayedCount = 5)
        assertEquals(season2, DetailFormatting.resolveResumeSeason(listOf(specials, season1, season2), null))
    }

    @Test
    fun `resolveResumeSeason is null for an empty season list`() {
        assertNull(DetailFormatting.resolveResumeSeason(emptyList(), null))
    }

    @Test
    fun `resolveResumeSeason falls back to defaultSeason when the pick's season isn't in the loaded list`() {
        val season1 = testCard(id = "s1", itemType = "Season", indexNumber = 1)
        val orphanEpisode = testCard(id = "e9", itemType = "Episode", parentIndexNumber = 9, indexNumber = 1, positionTicks = 100)
        assertEquals(season1, DetailFormatting.resolveResumeSeason(listOf(season1), testSeriesPlay(orphanEpisode, seasonId = "s9")))
    }

    // -- classify (spec strip emphasis tiers) -----------------------------

    @Test
    fun `classify tags an ordinary value baseline`() {
        assertEquals(DetailFormatting.SpecWeight.BASELINE, DetailFormatting.classify("1080P"))
        assertEquals(DetailFormatting.SpecWeight.BASELINE, DetailFormatting.classify("H264"))
        assertEquals(DetailFormatting.SpecWeight.BASELINE, DetailFormatting.classify("AC3"))
        assertEquals(DetailFormatting.SpecWeight.BASELINE, DetailFormatting.classify("MKV"))
    }

    @Test
    fun `classify tags 4K, HDR, and HEVC notable`() {
        assertEquals(DetailFormatting.SpecWeight.NOTABLE, DetailFormatting.classify("4K"))
        assertEquals(DetailFormatting.SpecWeight.NOTABLE, DetailFormatting.classify("HDR10"))
        assertEquals(DetailFormatting.SpecWeight.NOTABLE, DetailFormatting.classify("HEVC"))
    }

    @Test
    fun `classify tags lossless codec names notable, matched as whole words`() {
        assertEquals(DetailFormatting.SpecWeight.NOTABLE, DetailFormatting.classify("FLAC STEREO"))
        // "PCMA" contains "PCM" but isn't a whole-word match.
        assertEquals(DetailFormatting.SpecWeight.BASELINE, DetailFormatting.classify("PCMA"))
    }

    @Test
    fun `classify tags Dolby Vision, Atmos, and 10-bit-plus best-in-class`() {
        assertEquals(DetailFormatting.SpecWeight.BEST_IN_CLASS, DetailFormatting.classify("DOLBY VISION"))
        assertEquals(DetailFormatting.SpecWeight.BEST_IN_CLASS, DetailFormatting.classify("TRUEHD 7.1 ATMOS"))
        assertEquals(DetailFormatting.SpecWeight.BEST_IN_CLASS, DetailFormatting.classify("10-BIT"))
        assertEquals(DetailFormatting.SpecWeight.BEST_IN_CLASS, DetailFormatting.classify("12-BIT"))
    }

    @Test
    fun `classify never promotes 8-bit -- only 10-bit and up`() {
        assertEquals(DetailFormatting.SpecWeight.BASELINE, DetailFormatting.classify("8-BIT"))
    }

    // -- resolutionLabel ---------------------------------------------------

    @Test
    fun `resolutionLabel classifies a widescreen crop by width, not height`() {
        assertEquals("1080p", DetailFormatting.resolutionLabel(1920, 960))
        assertEquals("1080p", DetailFormatting.resolutionLabel(1920, 800))
        assertEquals("4K", DetailFormatting.resolutionLabel(3840, 1600))
    }

    @Test
    fun `resolutionLabel still promotes 4-3 content by height`() {
        assertEquals("1080p", DetailFormatting.resolutionLabel(1440, 1080))
    }

    @Test
    fun `resolutionLabel is null with no usable height`() {
        assertNull(DetailFormatting.resolutionLabel(1920, null))
        assertNull(DetailFormatting.resolutionLabel(1920, 0))
    }

    // -- hdrLabel -----------------------------------------------------------

    @Test
    fun `hdrLabel collapses every Dolby Vision variant to one label`() {
        assertEquals("Dolby Vision", DetailFormatting.hdrLabel(null, "DOVI"))
        assertEquals("Dolby Vision", DetailFormatting.hdrLabel(null, "DOVIWithHDR10"))
    }

    @Test
    fun `hdrLabel reads HDR10, HDR10Plus and HLG from the precise type field`() {
        assertEquals("HDR10", DetailFormatting.hdrLabel("HDR", "HDR10"))
        assertEquals("HDR10+", DetailFormatting.hdrLabel("HDR", "HDR10Plus"))
        assertEquals("HLG", DetailFormatting.hdrLabel("HDR", "HLG"))
    }

    @Test
    fun `hdrLabel falls back to the coarse videoRange when there's no precise type`() {
        assertEquals("HDR", DetailFormatting.hdrLabel("HDR", null))
    }

    @Test
    fun `hdrLabel is null for SDR content`() {
        assertNull(DetailFormatting.hdrLabel("SDR", null))
        assertNull(DetailFormatting.hdrLabel(null, null))
    }

    // -- channelLabel / audioLabel -------------------------------------------

    @Test
    fun `channelLabel names common layouts, else falls back to a bare count`() {
        assertEquals("Stereo", DetailFormatting.channelLabel(strings, 2))
        assertEquals("5.1", DetailFormatting.channelLabel(strings, 6))
        assertEquals("7.1", DetailFormatting.channelLabel(strings, 8))
        assertEquals("3 ch", DetailFormatting.channelLabel(strings, 3))
        assertNull(DetailFormatting.channelLabel(strings, null))
    }

    @Test
    fun `audioLabel appends the channel layout to the codec name`() {
        assertEquals("AAC 5.1", DetailFormatting.audioLabel(strings, "AAC", 6))
    }

    @Test
    fun `audioLabel is bare codec when the channel count is unknown`() {
        assertEquals("TRUEHD", DetailFormatting.audioLabel(strings, "TRUEHD", null))
    }

    @Test
    fun `audioLabel is null with no codec`() {
        assertNull(DetailFormatting.audioLabel(strings, null, 2))
    }

    @Test
    fun `audioLabel appends the object-based format after the channels`() {
        assertEquals("TRUEHD 7.1 Atmos", DetailFormatting.audioLabel(strings, "TRUEHD", 8, AudioSpatialKind.DOLBY_ATMOS))
        assertEquals("EAC3 5.1 Atmos", DetailFormatting.audioLabel(strings, "EAC3", 6, AudioSpatialKind.DOLBY_ATMOS))
        assertEquals("DTS 7.1 DTS:X", DetailFormatting.audioLabel(strings, "DTS", 8, AudioSpatialKind.DTS_X))
    }

    @Test
    fun `a spatial audio stream lands the strip's audio cell in the best-in-class tier`() {
        val detail = testItemDetail(
            mediaStreams = listOf(
                testStream(MediaStreamKind.AUDIO, codec = "eac3", channels = 6, isDefault = true, audioSpatial = AudioSpatialKind.DOLBY_ATMOS),
            ),
        )

        val audio = DetailFormatting.specStripFields(strings, detail, locale = Locale.US).single()

        assertEquals("EAC3 5.1 ATMOS", audio.value)
        assertEquals(DetailFormatting.SpecWeight.BEST_IN_CLASS, audio.weight)
    }

    // -- playabilityField (docs/18 §6) ---------------------------------------

    private fun playabilityCell(playability: Playability, streams: List<MediaStreamInfo> = emptyList()) =
        DetailFormatting.playabilityField(
            strings,
            playability,
            streams,
            locale = Locale.US,
        )

    private val dolbyVisionVideo = testStream(
        MediaStreamKind.VIDEO, codec = "hevc", width = 3840, height = 2160, bitRate = 80_000_000,
        profile = "Main 10", videoRangeType = "DOVI",
    )
    private val eac3Audio = testStream(MediaStreamKind.AUDIO, codec = "eac3", channels = 6, isDefault = true)

    @Test
    fun `playabilityField words each state and tiers it`() {
        val cases = listOf(
            Playability.DirectPlay to DetailFormatting.SpecField("DIRECT PLAY", DetailFormatting.SpecWeight.NOTABLE),
            Playability.WillTranscode(reason = null, value = null) to DetailFormatting.SpecField("WILL TRANSCODE", DetailFormatting.SpecWeight.BASELINE),
            Playability.WillTranscode(PlayabilityReason.VIDEO_CODEC, "hevc") to
                DetailFormatting.SpecField("WILL TRANSCODE (HEVC)", DetailFormatting.SpecWeight.BASELINE),
            Playability.WontPlay(PlayabilityReason.VIDEO_CODEC, "hevc") to
                DetailFormatting.SpecField("WON'T PLAY (HEVC)", DetailFormatting.SpecWeight.WARNING),
            Playability.WontPlay(PlayabilityReason.NO_SERVER_TRANSCODING, null) to
                DetailFormatting.SpecField("WON'T PLAY (NO SERVER TRANSCODING)", DetailFormatting.SpecWeight.WARNING),
        )
        for ((playability, expected) in cases) {
            assertEquals(playability.toString(), expected, playabilityCell(playability, listOf(dolbyVisionVideo)))
        }
    }

    @Test
    fun `playabilityField is absent while the verdict is Unknown`() {
        assertNull(playabilityCell(Playability.Unknown, listOf(dolbyVisionVideo)))
    }

    @Test
    fun `playabilityField names the judged fact in the capsule's own vocabulary`() {
        val streams = listOf(dolbyVisionVideo, eac3Audio)
        val labels = listOf(
            Triple(PlayabilityReason.VIDEO_CODEC, "hevc", "WON'T PLAY (HEVC)"),
            Triple(PlayabilityReason.VIDEO_PROFILE, "Main 10", "WON'T PLAY (MAIN 10)"),
            Triple(PlayabilityReason.RESOLUTION, "3840", "WON'T PLAY (4K)"),
            Triple(PlayabilityReason.VIDEO_RANGE, "DOVI", "WON'T PLAY (DOLBY VISION)"),
            Triple(PlayabilityReason.VIDEO_BITRATE, "80000000", "WON'T PLAY (80.0 MBPS)"),
            Triple(PlayabilityReason.AUDIO_CODEC, "eac3", "WON'T PLAY (EAC3)"),
        )
        for ((reason, value, expected) in labels) {
            assertEquals(reason.name, expected, playabilityCell(Playability.WontPlay(reason, value), streams)?.value)
        }
    }

    @Test
    fun `playabilityField names the track Rust judged, not the page's default track`() {
        // The server's DefaultAudioStreamIndex picked wmav2 while the page's flagged default is EAC3.
        val cell = playabilityCell(Playability.WontPlay(PlayabilityReason.AUDIO_CODEC, "wmav2"), listOf(dolbyVisionVideo, eac3Audio))
        assertEquals("WON'T PLAY (WMAV2)", cell?.value)
    }

    @Test
    fun `playabilityField drops the brackets when the fact is missing`() {
        assertEquals("WON'T PLAY", playabilityCell(Playability.WontPlay(PlayabilityReason.VIDEO_LEVEL, "186"), listOf(dolbyVisionVideo))?.value)
        assertEquals("WILL TRANSCODE", playabilityCell(Playability.WillTranscode(PlayabilityReason.AUDIO_CODEC, null))?.value)
    }

    @Test
    fun `the capsule ends with the playability cell after the extra fields`() {
        val detail = testItemDetail(mediaStreams = listOf(dolbyVisionVideo), playability = Playability.DirectPlay)
        val size = DetailFormatting.SpecField("2.0 GB", DetailFormatting.SpecWeight.BASELINE)

        val fields = DetailFormatting.specCapsuleFields(strings, detail, extraFields = listOf(size))

        assertEquals(listOf(size, DetailFormatting.SpecField("DIRECT PLAY", DetailFormatting.SpecWeight.NOTABLE)), fields.takeLast(2))
        assertEquals(1, fields.count { it.value == "DIRECT PLAY" })
    }

    // -- specStripFields -----------------------------------------------------

    @Test
    fun `specStripFields follows the spec's field order and omits SIZE outright`() {
        val detail = testItemDetail(
            container = "mkv",
            mediaStreams = listOf(
                testStream(
                    MediaStreamKind.VIDEO, codec = "hevc", width = 1920, height = 1080,
                    bitDepth = 10, bitRate = 8_500_000, videoRangeType = "HDR10",
                ),
                testStream(MediaStreamKind.AUDIO, codec = "aac", channels = 6, isDefault = true),
            ),
        )
        val values = DetailFormatting.specStripFields(strings, detail, locale = Locale.US).map { it.value }
        assertEquals(listOf("1080P", "HEVC", "10-BIT", "HDR10", "AAC 5.1", "8.5 MBPS", "MKV"), values)
    }

    @Test
    fun `specStripFields omits unknown fields rather than placeholdering them`() {
        val detail = testItemDetail(
            mediaStreams = listOf(testStream(MediaStreamKind.VIDEO, codec = "h264")),
        )
        assertEquals(listOf("H264"), DetailFormatting.specStripFields(strings, detail, locale = Locale.US).map { it.value })
    }

    @Test
    fun `specStripFields is empty for a Series -- no MediaStreams to read`() {
        assertTrue(DetailFormatting.specStripFields(strings, testItemDetail(), locale = Locale.US).isEmpty())
    }

    @Test
    fun `specStripFields prefers the default-flagged audio track over the first`() {
        val detail = testItemDetail(
            mediaStreams = listOf(
                testStream(MediaStreamKind.AUDIO, codec = "ac3", channels = 2),
                testStream(MediaStreamKind.AUDIO, codec = "dts", channels = 6, isDefault = true),
            ),
        )
        assertEquals(listOf("DTS 5.1"), DetailFormatting.specStripFields(strings, detail, locale = Locale.US).map { it.value })
    }

    @Test
    fun `specStripFields carries each field's classify tier`() {
        val detail = testItemDetail(
            mediaStreams = listOf(testStream(MediaStreamKind.VIDEO, width = 3840, height = 2160)),
        )
        val fields = DetailFormatting.specStripFields(strings, detail, locale = Locale.US)
        assertEquals(DetailFormatting.SpecWeight.NOTABLE, fields.single().weight)
    }

    // -- castMembers ---------------------------------------------------------

    @Test
    fun `castMembers skips anyone missing an id or a portrait -- never a gray placeholder circle`() {
        val withPortrait = testPerson(id = "p1", primaryImageTag = "tag1")
        val noPortrait = testPerson(id = "p2", primaryImageTag = null)
        val noId = testPerson(id = null, primaryImageTag = "tag3")

        assertEquals(listOf(withPortrait), DetailFormatting.castMembers(listOf(withPortrait, noPortrait, noId)))
    }

    @Test
    fun `castMembers is empty, not a crash, when nobody has a portrait`() {
        assertTrue(DetailFormatting.castMembers(listOf(testPerson(primaryImageTag = null))).isEmpty())
    }

    // -- dedupeById (bug 1: crash-safe lazy-container keys) ------------------

    @Test
    fun `dedupeById keeps the first occurrence of a repeated id`() {
        val first = testCard(id = "dup", name = "First")
        val second = testCard(id = "dup", name = "Second")
        val unique = testCard(id = "unique")
        val result = DetailFormatting.dedupeById(listOf(first, second, unique)) { it.id }
        assertEquals(listOf(first, unique), result)
    }

    @Test
    fun `dedupeById is a no-op when every id is already unique`() {
        val a = testCard(id = "a")
        val b = testCard(id = "b")
        assertEquals(listOf(a, b), DetailFormatting.dedupeById(listOf(a, b)) { it.id })
    }

    @Test
    fun `dedupeById on an empty list is empty, not a crash`() {
        assertTrue(DetailFormatting.dedupeById(emptyList<Card>()) { it.id }.isEmpty())
    }

    // -- containerLabel (bug 7: spec strip CONTAINER cell) --------------------

    @Test
    fun `containerLabel takes only the first candidate from the server's whole compatibility list`() {
        assertEquals("MOV", DetailFormatting.containerLabel("mov,mp4,m4a,3gp,3g2,mj2"))
    }

    @Test
    fun `containerLabel uppercases and trims a single-value container`() {
        assertEquals("MKV", DetailFormatting.containerLabel(" mkv "))
    }

    @Test
    fun `containerLabel is null for a missing or blank container`() {
        assertNull(DetailFormatting.containerLabel(null))
        assertNull(DetailFormatting.containerLabel("  "))
    }

    // -- seriesCardFrom (bug 8: Episode page "View Series" navigation) -------

    @Test
    fun `seriesCardFrom builds a Series card from an episode's own series fields`() {
        val episode = testCard(
            id = "ep-1",
            itemType = "Episode",
            seriesId = "series-1",
            seriesName = "The Show",
            seriesPrimaryTag = "series-tag",
            libraryId = "lib-1",
        )
        val seriesCard = DetailFormatting.seriesCardFrom(episode)
        assertEquals("series-1", seriesCard?.id)
        assertEquals("Series", seriesCard?.itemType)
        assertEquals("The Show", seriesCard?.name)
        assertEquals("lib-1", seriesCard?.libraryId)
        assertEquals(
            ArtSource.Own("series-1", "series-tag", ImageKind.PRIMARY),
            seriesCard?.let { DetailFormatting.heroPosterArtSource(it) },
        )
    }

    @Test
    fun `seriesCardFrom carries the episode's parent-backdrop pair so the View-Series page isn't art-less`() {
        // §D.1: parentBackdrop fields carry the series' own backdrop art through to the card.
        val episode = testCard(
            id = "ep-1",
            itemType = "Episode",
            seriesId = "series-1",
            seriesName = "The Show",
            parentBackdropItemId = "series-1",
            parentBackdropTag = "series-backdrop-tag",
        )
        val seriesCard = DetailFormatting.seriesCardFrom(episode)
        assertEquals("series-1", seriesCard?.parentBackdropItemId)
        assertEquals("series-backdrop-tag", seriesCard?.parentBackdropTag)
        assertEquals(
            ArtSource.Fallback("series-1", "series-backdrop-tag", ImageKind.BACKDROP),
            seriesCard?.let { tv.jellybeam.ui.cards.CardFormatting.backdropArtSource(it) },
        )
    }

    @Test
    fun `seriesCardFrom is null when the episode carries no seriesId at all`() {
        val episode = testCard(id = "ep-1", itemType = "Episode", seriesId = null)
        assertNull(DetailFormatting.seriesCardFrom(episode))
    }

    @Test
    fun `seriesCardFrom never carries an overview -- bug 3, DetailScreen's SeriesDetailScreen must read detail first`() {
        // The synthesized card carries no overview; DetailScreen must read `detail?.overview`
        // first and fall back to `card.overview` only for an ordinarily-reached series.
        val episode = testCard(id = "ep-1", itemType = "Episode", seriesId = "series-1", seriesName = "The Show", overview = "An episode synopsis.")
        val seriesCard = DetailFormatting.seriesCardFrom(episode)
        assertNull(seriesCard?.overview)
    }

    @Test
    fun `overview prefers the item record and falls back to the card`() {
        val stripped = testCard(id = "movie-1", itemType = "Movie", overview = null)
        val full = testCard(id = "movie-1", itemType = "Movie", overview = "Card synopsis.")

        assertEquals("Record synopsis.", DetailFormatting.overview(stripped, testItemDetail(overview = "Record synopsis.")))
        assertEquals("Card synopsis.", DetailFormatting.overview(full, null))
        assertEquals("Card synopsis.", DetailFormatting.overview(full, testItemDetail(overview = null)))
        assertNull(DetailFormatting.overview(stripped, null))
    }

    // -- shortDate / runtimeAndDateLine --------------------------------------

    @Test
    fun `shortDate formats an RFC3339 timestamp as a short US date`() {
        assertEquals("Mar 6, 2014", DetailFormatting.shortDate("2014-03-06T00:00:00Z", locale = Locale.US))
    }

    @Test
    fun `shortDate is null for an absent or unparseable timestamp`() {
        assertNull(DetailFormatting.shortDate(null, locale = Locale.US))
        assertNull(DetailFormatting.shortDate("not a date", locale = Locale.US))
    }

    @Test
    fun `runtimeAndDateLine joins runtime and air date with the thin separator`() {
        assertEquals("20m · Mar 6, 2014", DetailFormatting.runtimeAndDateLine(strings, 20 * 60 * 10_000_000L, "2014-03-06T00:00:00Z", locale = Locale.US))
    }

    @Test
    fun `runtimeAndDateLine drops a missing date`() {
        assertEquals("20m", DetailFormatting.runtimeAndDateLine(strings, 20 * 60 * 10_000_000L, null, locale = Locale.US))
    }

    @Test
    fun `runtimeAndDateLine drops a missing runtime`() {
        assertEquals("Mar 6, 2014", DetailFormatting.runtimeAndDateLine(strings, null, "2014-03-06T00:00:00Z", locale = Locale.US))
    }

    @Test
    fun `runtimeAndDateLine is null when both halves are missing`() {
        assertNull(DetailFormatting.runtimeAndDateLine(strings, null, null, locale = Locale.US))
    }

    // -- episodeEyebrow / episodeHeaderItems -----------------------------------

    @Test
    fun `episodeEyebrow joins series name and season-episode label`() {
        assertEquals("Series Alpha · S7 E17", DetailFormatting.episodeEyebrow(strings, "Series Alpha", 7, 17))
    }

    @Test
    fun `episodeEyebrow drops a missing series name`() {
        assertEquals("S7 E17", DetailFormatting.episodeEyebrow(strings, null, 7, 17))
    }

    @Test
    fun `episodeEyebrow is null when both halves are missing`() {
        assertNull(DetailFormatting.episodeEyebrow(strings, null, null, null))
    }

    @Test
    fun `episodeHeaderItems is year, runtime, rating and genres, omitting every absent part`() {
        assertEquals(
            listOf("2014", "20m", "TV-PG", "Comedy, Romance"),
            DetailFormatting.episodeHeaderItems(strings, 2014, 20 * 60 * 10_000_000L, null, "TV-PG", listOf("Comedy", "Romance")),
        )
        assertEquals(emptyList<String>(), DetailFormatting.episodeHeaderItems(strings, null, null, null, null, emptyList()))
    }

    // -- seriesHeaderItems ------------------------------------------------------

    @Test
    fun `seriesHeaderItems singularizes a single season and episode`() {
        assertEquals(
            listOf("2020", "1 season", "1 episode"),
            DetailFormatting.seriesHeaderItems(strings, 2020, null, null, 1, 1, null, emptyList()),
        )
    }

    @Test
    fun `seriesHeaderItems omits season and episode counts before ItemDetail resolves them`() {
        assertEquals(listOf("2020"), DetailFormatting.seriesHeaderItems(strings, 2020, null, null, null, null, null, emptyList()))
    }

    @Test
    fun `seriesHeaderItems is year range, season and episode counts, rating and up to two genres`() {
        assertEquals(
            listOf("2007–2019", "13 seasons", "279 episodes", "TV-PG", "Comedy, Drama"),
            DetailFormatting.seriesHeaderItems(strings,
                productionYear = 2007,
                endYear = 2019,
                status = "Ended",
                seasonCount = 13,
                episodeCount = 279,
                officialRating = "TV-PG",
                genres = listOf("Comedy", "Drama", "Family"),
            ),
        )
        assertEquals(emptyList<String>(), DetailFormatting.seriesHeaderItems(strings, null, null, null, null, null, null, emptyList()))
    }

    // -- seasonSummaryItems -------------------------------------------------

    @Test
    fun `seasonSummaryItems uppercases the season name and counts watched episodes`() {
        val watched1 = testCard(id = "e1", itemType = "Episode", played = true)
        val watched2 = testCard(id = "e2", itemType = "Episode", played = true)
        val unwatched = testCard(id = "e3", itemType = "Episode", played = false)
        assertEquals(
            listOf("SEASON 1", "3 EPISODES", "2 WATCHED"),
            DetailFormatting.seasonSummaryItems(strings, "Season 1", listOf(watched1, watched2, unwatched)),
        )
    }

    @Test
    fun `seasonSummaryItems handles zero watched episodes`() {
        val unwatched = testCard(id = "e1", itemType = "Episode", played = false)
        assertEquals(listOf("SPECIALS", "1 EPISODE", "0 WATCHED"), DetailFormatting.seasonSummaryItems(strings, "Specials", listOf(unwatched)))
    }

    // -- showSeasonsLabel (§D.5 season-selector one-row fix) --------------

    @Test
    fun `showSeasonsLabel is true for a typical season count`() {
        assertTrue(DetailFormatting.showSeasonsLabel(1))
        assertTrue(DetailFormatting.showSeasonsLabel(10))
    }

    @Test
    fun `showSeasonsLabel drops past the many-seasons threshold`() {
        assertEquals(false, DetailFormatting.showSeasonsLabel(11))
        assertEquals(false, DetailFormatting.showSeasonsLabel(25))
    }

    // -- the version picker (docs/07 Several versions) --------------------------

    private val uhd = testStream(
        MediaStreamKind.VIDEO, codec = "hevc", width = 3840, height = 2160, bitDepth = 10, videoRange = "HDR", videoRangeType = "HDR10",
    )
    private val hd = testStream(MediaStreamKind.VIDEO, codec = "h264", width = 1920, height = 1080, bitDepth = 8, videoRange = "SDR", videoRangeType = "SDR")
    private fun sound(
        language: String?, codec: String = "eac3", channels: Int = 8, title: String? = null, profile: String? = null,
        spatial: AudioSpatialKind? = null, main: Boolean = false,
    ) = testStream(
        MediaStreamKind.AUDIO, codec = codec, channels = channels, isDefault = main, profile = profile, audioSpatial = spatial,
        language = language, title = title,
    )
    private fun subtitle(language: String?, text: Boolean) = testStream(MediaStreamKind.SUBTITLE, language = language, isTextSubtitle = text)
    private val gigabyte = 1024L * 1024 * 1024
    private val hour = 36_000_000_000L
    private fun version(
        vararg streams: MediaStreamInfo, runtimeTicks: Long? = 2 * hour, sizeBytes: Long? = gigabyte,
        playability: Playability = Playability.Unknown, resumeTicks: Long? = null,
    ) = VersionRow("id", "Some.File.Name", streams.toList(), "mkv", 4_700_000, runtimeTicks, sizeBytes, playability, false, resumeTicks)
    private fun lines(vararg versions: VersionRow) = DetailFormatting.versionLines(strings, versions.toList())
    private fun details(version: VersionRow) =
        DetailFormatting.versionDetails(strings, version, Locale.US).associate { it.label to it.lines + listOfNotNull(it.more) }

    @Test
    fun `the picker heading counts the versions and where they resume`() {
        fun heading(vararg spots: Long?, fromStart: Boolean = false) =
            DetailFormatting.versionHeading(strings, spots.map { version(uhd, resumeTicks = it) }, fromStart)
        val spot = 10_210_000_000L
        assertEquals("2 versions · resume at 17:01", heading(spot, spot))
        assertEquals("3 versions · 2 resume at 17:01", heading(0L, spot, spot))
        assertEquals("2 versions · 1 resumes at 17:01", heading(spot, 0L))
        assertEquals("2 versions", heading(null, null))
        assertEquals("2 versions", heading(spot, spot, fromStart = true))
    }

    @Test
    fun `a version row says its picture and main sound, never its name`() {
        val rows = lines(
            version(uhd, sound("eng", main = true)),
            version(hd, sound("fre"), sound("eng", codec = "dts", profile = "DTS-HD MA", main = true)),
            version(uhd, sound("eng", codec = "truehd", spatial = AudioSpatialKind.DOLBY_ATMOS)),
            version(hd, sound(null, codec = "aac", channels = 2)),
            version(uhd),
        )
        assertEquals(
            listOf("4K HDR10|English EAC3 7.1", "1080p SDR|English DTS-HD MA 7.1", "4K HDR10|English TrueHD Atmos", "1080p SDR|AAC Stereo", "4K HDR10|"),
            rows.map { "${it.headline}|${it.sound}" },
        )
        assertEquals(List(5) { null }, rows.map { it.fact })
    }

    @Test
    fun `rows that read the same add the first of length, codec and size that differs`() {
        val eac3 = sound("eng")
        val avc = uhd.copy(codec = "h264")
        fun facts(vararg versions: VersionRow) = lines(*versions).map { it.fact }
        assertEquals(listOf("2h 0m", "3h 0m"), facts(version(uhd, eac3), version(avc, eac3, runtimeTicks = 3 * hour)))
        assertEquals(listOf("HEVC", "H264"), facts(version(uhd, eac3), version(avc, eac3, sizeBytes = 2 * gigabyte)))
        assertEquals(listOf("1.0 GB", "2.0 GB"), facts(version(uhd, eac3), version(uhd, eac3, sizeBytes = 2 * gigabyte)))
        assertEquals(listOf(null, null), facts(version(uhd, eac3), version(uhd, eac3)))
        assertEquals("an unknown length tells nothing", listOf(null, null), facts(version(uhd, eac3), version(uhd, eac3, runtimeTicks = null)))
        assertEquals(
            "three alike, and one that isn't",
            listOf("2h 0m", null, "2h 0m", "3h 0m"),
            facts(version(uhd, eac3), version(hd, eac3), version(avc, eac3), version(uhd, eac3, runtimeTicks = 3 * hour)),
        )
    }

    @Test
    fun `a version the server never probed says so, with its size`() {
        val row = version(runtimeTicks = null)
        assertEquals(DetailFormatting.VersionLine("Not analysed yet", "", "1.0 GB"), lines(row, version(uhd)).first())
        assertEquals(
            mapOf(
                "Not analysed yet" to listOf("No picture, sound or subtitle details yet.", "It can still be played."),
                "File" to listOf("MKV · 4.7 Mbps · 1.0 GB"),
            ),
            details(row),
        )
        assertEquals(emptyList<String>(), details(row.copy(container = null, bitrate = null, sizeBytes = null))["File"])
    }

    @Test
    fun `the details list three tracks, the main one first, and sum up the rest by language`() {
        val main = sound("eng", codec = "truehd", spatial = AudioSpatialKind.DOLBY_ATMOS, title = "Surround", main = true)
        val more = listOf(sound("ger"), sound("ger"), sound(null), sound("ita"))
        val seven = version(uhd, sound("eng", codec = "ac3", channels = 6, title = "a Commentary"), sound("fre", channels = 6), main, *more.toTypedArray())
        assertEquals(
            listOf("English · TrueHD Atmos", "English · AC3 5.1 · a Commentary", "French · EAC3 5.1", "+4 more: German, Italian"),
            details(seven)["Sound · 7 tracks"],
        )
        val four = version(uhd, sound(null, title = "x"), sound(null, title = ""), sound("eng"), sound(null))
        assertEquals(listOf("EAC3 7.1", "EAC3 7.1", "English · EAC3 7.1", "+1 more"), details(four)["Sound · 4 tracks"])
        assertEquals(listOf("English · EAC3 7.1"), details(version(uhd, sound("eng")))["Sound · 1 track"])
    }

    @Test
    fun `the details name the picture, and the subtitles by kind`() {
        assertEquals(listOf("4K · HDR10 · HEVC 10-bit · 2h 0m"), details(version(uhd))["Picture"])
        assertEquals(listOf("None"), details(version(uhd))["Subtitles · 0"])
        assertEquals(listOf("None"), details(version(uhd))["Sound · 0 tracks"])
        val both = version(hd, subtitle("fre", false), subtitle("eng", true), subtitle("eng", true), subtitle("spa", true))
        assertEquals(listOf("Text: English, Spanish", "Image: French"), details(both)["Subtitles · 4"])
        assertEquals(listOf("Image"), details(version(hd, subtitle(null, false)))["Subtitles · 1"])
    }

    @Test
    fun `the status line words Play as the page does, and says what starts over`() {
        fun status(playability: Playability, spot: Long?, fromStart: Boolean = false) =
            DetailFormatting.versionStatus(strings, version(uhd, playability = playability, resumeTicks = spot), fromStart)
        val direct = DetailFormatting.SpecField("DIRECT PLAY", DetailFormatting.SpecWeight.NOTABLE)
        val wont = DetailFormatting.SpecField("WON'T PLAY (HEVC)", DetailFormatting.SpecWeight.WARNING)
        val over = DetailFormatting.SpecField("Starts over", DetailFormatting.SpecWeight.NOTABLE)
        val hevc = Playability.WontPlay(PlayabilityReason.VIDEO_CODEC, "hevc")
        assertEquals(listOf(direct, over), status(Playability.DirectPlay, 0L))
        assertEquals(listOf(direct), status(Playability.DirectPlay, 0L, fromStart = true))
        assertEquals(listOf(wont), status(hevc, hour))
        assertEquals(listOf(wont, over), status(hevc, 0L))
        assertEquals(emptyList<DetailFormatting.SpecField>(), status(Playability.Unknown, null))
    }

    @Test
    fun `the picker's window moves only when focus leaves it`() {
        fun walk(count: Int, vararg focused: Int) =
            focused.fold(listOf(DetailFormatting.versionWindow(0, 0, count))) { seen, at -> seen + DetailFormatting.versionWindow(seen.last().first, at, count) }
        assertEquals(listOf(0 to 2, 0 to 2, 1 to 1, 2 to 0, 2 to 0, 1 to 1, 0 to 2), walk(6, 3, 4, 5, 2, 1, 0))
        assertEquals("opened on the last row", 2 to 0, DetailFormatting.versionWindow(0, 5, 6))
        assertEquals(listOf(0 to 0, 0 to 0), walk(2, 1))
    }

    // -- formatFileSize --------------------------------------------------------

    @Test
    fun `formatFileSize renders one decimal GB above the 1024MB threshold`() {
        assertEquals("7.2 GB", DetailFormatting.formatFileSize((7.2 * 1024 * 1024 * 1024).toLong(), locale = Locale.US))
    }

    @Test
    fun `formatFileSize renders a whole-number MB count below the GB threshold`() {
        assertEquals("512 MB", DetailFormatting.formatFileSize(512L * 1024 * 1024, locale = Locale.US))
    }

    @Test
    fun `formatFileSize is null for an absent or non-positive size`() {
        assertNull(DetailFormatting.formatFileSize(null, locale = Locale.US))
        assertNull(DetailFormatting.formatFileSize(0L, locale = Locale.US))
        assertNull(DetailFormatting.formatFileSize(-5L, locale = Locale.US))
    }

    // -- relativeAddedClause / movieEyebrow -------------------------------------

    @Test
    fun `relativeAddedClause reports Today for a same-day timestamp`() {
        val now = Instant.parse("2026-08-29T12:00:00Z")
        assertEquals("Today", DetailFormatting.relativeAddedClause(strings, "2026-08-29T02:00:00Z", now, locale = Locale.US))
    }

    @Test
    fun `relativeAddedClause reports Yesterday for a one-day-old timestamp`() {
        val now = Instant.parse("2026-08-29T12:00:00Z")
        assertEquals("Yesterday", DetailFormatting.relativeAddedClause(strings, "2026-08-28T23:00:00Z", now, locale = Locale.US))
    }

    @Test
    fun `relativeAddedClause counts days for anything under a month old`() {
        val now = Instant.parse("2026-08-29T12:00:00Z")
        assertEquals("5 days ago", DetailFormatting.relativeAddedClause(strings, "2026-08-24T12:00:00Z", now, locale = Locale.US))
    }

    @Test
    fun `relativeAddedClause falls back to a bare date once it's more than a month old`() {
        val now = Instant.parse("2026-08-29T12:00:00Z")
        assertEquals("Jul 1, 2026", DetailFormatting.relativeAddedClause(strings, "2026-07-01T12:00:00Z", now, locale = Locale.US))
    }

    @Test
    fun `relativeAddedClause is null for an absent or unparseable timestamp`() {
        assertNull(DetailFormatting.relativeAddedClause(strings, null, locale = Locale.US))
        assertNull(DetailFormatting.relativeAddedClause(strings, "not a date", locale = Locale.US))
    }

    private fun eyebrow(library: String?, endsAt: String?, created: String?): List<EyebrowPart> =
        DetailFormatting.movieEyebrow(strings, library, endsAt, created, Instant.parse("2026-08-29T12:00:00Z"), Locale.US)

    @Test
    fun `movieEyebrow orders library then ENDS then ADDED with only generated text uppercased`() {
        assertEquals(
            listOf(
                EyebrowPart(EyebrowKind.LIBRARY, "My Movies"),
                EyebrowPart(EyebrowKind.STATUS, "ENDS 11:24 PM +1"),
                EyebrowPart(EyebrowKind.STATUS, "ADDED 2 DAYS AGO"),
            ),
            eyebrow("My Movies", "11:24 pm +1", "2026-08-27T12:00:00Z"),
        )
    }

    @Test
    fun `movieEyebrow keeps the library name verbatim`() {
        assertEquals(
            listOf(EyebrowPart(EyebrowKind.LIBRARY, "my Movies - 4k remux")),
            eyebrow("my Movies - 4k remux", null, null),
        )
    }

    @Test
    fun `movieEyebrow drops whichever part is missing`() {
        val added = EyebrowPart(EyebrowKind.STATUS, "ADDED TODAY")
        val ends = EyebrowPart(EyebrowKind.STATUS, "ENDS 21:30")
        val library = EyebrowPart(EyebrowKind.LIBRARY, "Films")
        assertEquals(listOf(library, ends), eyebrow("Films", "21:30", null))
        assertEquals(listOf(library, added), eyebrow("Films", null, "2026-08-29T00:00:00Z"))
        assertEquals(listOf(ends, added), eyebrow(null, "21:30", "2026-08-29T00:00:00Z"))
        assertEquals(listOf(ends), eyebrow("  ", "21:30", null))
    }

    @Test
    fun `movieEyebrow is empty when every part is absent`() {
        assertEquals(emptyList<EyebrowPart>(), eyebrow(null, null, null))
    }

    // -- creditsLines / specCapsuleFields (docs/11 §Loading state) --------------

    @Test
    fun `creditsLines is empty only when no segment has anything`() {
        assertTrue(DetailFormatting.creditsLines(strings, emptyList(), emptyList(), emptyList()).isEmpty)
        assertTrue(DetailFormatting.creditsLines(strings, null, null, null).isEmpty)
        assertTrue(DetailFormatting.creditsLines(strings, listOf(" "), emptyList(), listOf("")).isEmpty)
    }

    @Test
    fun `creditsLines keeps names verbatim and uppercases only the studio`() {
        val lines = DetailFormatting.creditsLines(strings, listOf("Dana Director"), listOf("Wes Writer", "Pat Producer"), listOf("Acme Pictures"))
        assertEquals(listOf("Dana Director"), lines.directors)
        assertEquals(listOf("Wes Writer", "Pat Producer"), lines.writers)
        assertEquals("ACME PICTURES", lines.studio)
        assertEquals(false, lines.isEmpty)
    }

    @Test
    fun `creditsLines is not empty when only the studio is set`() {
        assertEquals(false, DetailFormatting.creditsLines(strings, null, null, listOf("Acme Pictures")).isEmpty)
    }

    // -- creditsFit / creditsNames (docs/23 Rule 3) ----------------------------

    // Label 10, each name 20, comma 2, separator 6, "+N" 8: a 1-of-2 group is 10+20+8 = 38.
    private fun group(names: Int) = DetailFormatting.CreditsGroupWidths(label = 10f, names = List(names) { 20f })
    private fun fit(directors: Int, writers: Int, studio: Float?, maxWidth: Float) =
        DetailFormatting.creditsFit(group(directors), group(writers), studio, comma = 2f, separator = 6f, more = { 8f }, maxWidth = maxWidth)

    @Test
    fun `creditsFit shows everything when the line has room`() {
        assertEquals(DetailFormatting.CreditsFit(2, 4, true), fit(2, 4, studio = 30f, maxWidth = 1000f))
    }

    @Test
    fun `creditsFit drops the studio before any name`() {
        // 2 directors 52 + sep 6 + 2 writers 52 = 110; the studio needs 6+30 more.
        assertEquals(DetailFormatting.CreditsFit(2, 2, false), fit(2, 2, studio = 30f, maxWidth = 120f))
    }

    @Test
    fun `creditsFit gives directors their room before writers`() {
        // Directors 2 (52) + sep + writers 1 of 4 (38) = 96; a second writer would need 22 more.
        assertEquals(DetailFormatting.CreditsFit(2, 1, false), fit(2, 4, studio = null, maxWidth = 100f))
    }

    @Test
    fun `creditsFit keeps one name per segment even when that overflows`() {
        assertEquals(DetailFormatting.CreditsFit(1, 1, false, fits = false), fit(3, 3, studio = 30f, maxWidth = 10f))
    }

    @Test
    fun `creditsFit shows a lone studio however narrow the line`() {
        assertEquals(DetailFormatting.CreditsFit(0, 0, true, fits = false), fit(0, 0, studio = 30f, maxWidth = 10f))
    }

    @Test
    fun `creditsFit boundary is inclusive`() {
        assertEquals(DetailFormatting.CreditsFit(2, 0, false), fit(2, 0, studio = null, maxWidth = 52f))
        assertEquals(DetailFormatting.CreditsFit(1, 0, false), fit(2, 0, studio = null, maxWidth = 51f))
    }

    @Test
    fun `creditsNames joins the shown names and counts the rest`() {
        val names = listOf("Ann Lee", "Bo Park", "Cy Moss", "Di Hart")
        assertEquals("Ann Lee, Bo Park +2", DetailFormatting.creditsNames(names, 2) { " +$it" })
        assertEquals("Ann Lee, Bo Park, Cy Moss, Di Hart", DetailFormatting.creditsNames(names, 4) { " +$it" })
    }

    @Test
    fun `specCapsuleFields is empty before the detail record resolves, even with extra fields`() {
        val extra = listOf(DetailFormatting.SpecField("1 GB", DetailFormatting.SpecWeight.BASELINE))
        assertTrue(DetailFormatting.specCapsuleFields(strings, null, extra).isEmpty())
    }

    @Test
    fun `specCapsuleFields appends the extra fields after the stream fields`() {
        val detail = testItemDetail(mediaStreams = listOf(testStream(MediaStreamKind.VIDEO, codec = "h264")))
        val extra = listOf(DetailFormatting.SpecField("1 GB", DetailFormatting.SpecWeight.BASELINE))
        assertEquals(listOf("H264", "1 GB"), DetailFormatting.specCapsuleFields(strings, detail, extra).map { it.value })
    }

    @Test
    fun `specCapsuleFields is empty for a detail with no streams, container or extras`() {
        assertTrue(DetailFormatting.specCapsuleFields(strings, testItemDetail()).isEmpty())
    }

    // -- peopleLine / studioSummary ----------------------------------------

    @Test
    fun `peopleLine joins names verbatim, comma-separated`() {
        assertEquals("Dana Director, Pat Producer", DetailFormatting.peopleLine(listOf("Dana Director", "Pat Producer")))
    }

    @Test
    fun `peopleLine is null for an empty list`() {
        assertNull(DetailFormatting.peopleLine(emptyList()))
    }

    @Test
    fun `studioSummary is the bare name for a single studio`() {
        assertEquals("Studio One", DetailFormatting.studioSummary(strings, listOf("Studio One")))
    }

    @Test
    fun `studioSummary appends a plus-N-more count for additional studios`() {
        assertEquals("Studio One +2 more", DetailFormatting.studioSummary(strings, listOf("Studio One", "Studio Two", "Studio Three")))
    }

    @Test
    fun `studioSummary is null for an empty list`() {
        assertNull(DetailFormatting.studioSummary(strings, emptyList()))
    }

    @Test
    fun `only a playable primary pill takes focus, so a missing item seeds the door`() {
        assertTrue(DetailFormatting.primaryTakesFocus(DetailFormatting.PrimaryAction.Playable("Play", "item-1", hasProgress = false)))
        assertFalse(DetailFormatting.primaryTakesFocus(DetailFormatting.PrimaryAction.Unavailable("Missing")))
        assertFalse(DetailFormatting.primaryTakesFocus(DetailFormatting.PrimaryAction.None))
    }

    @Test
    fun `resolveFocusSeedTarget prefers the primary target when both are available`() {
        assertEquals(DetailFormatting.FocusSeedTarget.PRIMARY, DetailFormatting.resolveFocusSeedTarget(hasPrimary = true, hasSecondary = true))
    }

    @Test
    fun `resolveFocusSeedTarget prefers the primary target when only it is available`() {
        assertEquals(DetailFormatting.FocusSeedTarget.PRIMARY, DetailFormatting.resolveFocusSeedTarget(hasPrimary = true, hasSecondary = false))
    }

    @Test
    fun `resolveFocusSeedTarget falls back to the secondary target when there is no primary`() {
        assertEquals(DetailFormatting.FocusSeedTarget.SECONDARY, DetailFormatting.resolveFocusSeedTarget(hasPrimary = false, hasSecondary = true))
    }

    @Test
    fun `resolveFocusSeedTarget is NONE when neither target is available`() {
        assertEquals(DetailFormatting.FocusSeedTarget.NONE, DetailFormatting.resolveFocusSeedTarget(hasPrimary = false, hasSecondary = false))
    }

    @Test
    fun `resolveSeriesSeed picks the primary the moment it exists, even before anything else settles`() {
        assertEquals(
            DetailFormatting.FocusSeedTarget.PRIMARY,
            DetailFormatting.resolveSeriesSeed(hasPrimary = true, primarySettled = false, hasChips = true, seasonsSettled = false),
        )
        assertEquals(
            DetailFormatting.FocusSeedTarget.PRIMARY,
            DetailFormatting.resolveSeriesSeed(hasPrimary = true, primarySettled = true, hasChips = true, seasonsSettled = true),
        )
    }

    @Test
    fun `resolveSeriesSeed waits when the chips arrive before the primary action settles`() {
        assertNull(DetailFormatting.resolveSeriesSeed(hasPrimary = false, primarySettled = false, hasChips = true, seasonsSettled = true))
        assertNull(DetailFormatting.resolveSeriesSeed(hasPrimary = false, primarySettled = false, hasChips = false, seasonsSettled = true))
    }

    @Test
    fun `resolveSeriesSeed falls to the chip only once the primary settled absent`() {
        assertEquals(
            DetailFormatting.FocusSeedTarget.SECONDARY,
            DetailFormatting.resolveSeriesSeed(hasPrimary = false, primarySettled = true, hasChips = true, seasonsSettled = true),
        )
    }

    @Test
    fun `resolveSeriesSeed waits for seasons before settling on the door`() {
        assertNull(DetailFormatting.resolveSeriesSeed(hasPrimary = false, primarySettled = true, hasChips = false, seasonsSettled = false))
        assertEquals(
            DetailFormatting.FocusSeedTarget.NONE,
            DetailFormatting.resolveSeriesSeed(hasPrimary = false, primarySettled = true, hasChips = false, seasonsSettled = true),
        )
    }

    // -- fittingItemCount (docs/19-detail-action-menu.md §1.5 FIX B/C) ------

    @Test
    fun `fittingItemCount keeps every item when they all fit`() {
        assertEquals(3, DetailFormatting.fittingItemCount(listOf(10f, 20f, 15f), separatorWidth = 5f, maxWidth = 100f))
    }

    @Test
    fun `fittingItemCount drops the last item once it no longer fits`() {
        // 10 + 5 + 20 = 35 fits in 40; +5 +15 = 55 doesn't.
        assertEquals(2, DetailFormatting.fittingItemCount(listOf(10f, 20f, 15f), separatorWidth = 5f, maxWidth = 40f))
    }

    @Test
    fun `fittingItemCount drops several trailing items`() {
        assertEquals(1, DetailFormatting.fittingItemCount(listOf(10f, 20f, 15f, 30f), separatorWidth = 5f, maxWidth = 12f))
    }

    @Test
    fun `fittingItemCount is 1 when even the first item alone is too wide`() {
        assertEquals(1, DetailFormatting.fittingItemCount(listOf(500f, 20f), separatorWidth = 5f, maxWidth = 100f))
    }

    @Test
    fun `fittingItemCount is 0 for an empty item list`() {
        assertEquals(0, DetailFormatting.fittingItemCount(emptyList(), separatorWidth = 5f, maxWidth = 100f))
    }

    @Test
    fun `fittingItemCount counts an exact-fit boundary as fitting`() {
        // 10 + 5 + 20 == 35 exactly.
        assertEquals(2, DetailFormatting.fittingItemCount(listOf(10f, 20f), separatorWidth = 5f, maxWidth = 35f))
    }

    // -- wholeCardCount (docs/19-detail-action-menu.md §1.5 FIX D) ----------

    @Test
    fun `wholeCardCount fits three episode cards in the panel-open content width`() {
        assertEquals(3, DetailFormatting.wholeCardCount(contentWidthDp = 630f, startMarginDp = 40f, cardWidthDp = 172f, gapDp = 15f))
    }

    @Test
    fun `wholeCardCount fits five cards at the full closed-panel screen width`() {
        assertEquals(5, DetailFormatting.wholeCardCount(contentWidthDp = 960f, startMarginDp = 40f, cardWidthDp = 172f, gapDp = 15f))
    }

    @Test
    fun `wholeCardCount fits four cards at an exact-fit content width`() {
        assertEquals(4, DetailFormatting.wholeCardCount(contentWidthDp = 773f, startMarginDp = 40f, cardWidthDp = 172f, gapDp = 15f))
    }

    @Test
    fun `wholeCardCount drops to three just under that exact-fit boundary`() {
        assertEquals(3, DetailFormatting.wholeCardCount(contentWidthDp = 772.9f, startMarginDp = 40f, cardWidthDp = 172f, gapDp = 15f))
    }

    @Test
    fun `wholeCardCount never returns fewer than one card, even at a tiny width`() {
        assertEquals(1, DetailFormatting.wholeCardCount(contentWidthDp = 0f, startMarginDp = 40f, cardWidthDp = 172f, gapDp = 15f))
    }

    @Test
    fun `visibleEpisodes shows virtual episodes only while the flag is on, unknown hides them`() {
        val real = testCard(id = "real", itemType = "Episode")
        val ghost = testCard(id = "ghost", itemType = "Episode", isVirtual = true)
        assertEquals(listOf(real, ghost), DetailFormatting.visibleEpisodes(listOf(real, ghost), showVirtualEpisodes = true))
        assertEquals(listOf(real), DetailFormatting.visibleEpisodes(listOf(real, ghost), showVirtualEpisodes = false))
        assertEquals(listOf(real), DetailFormatting.visibleEpisodes(listOf(real, ghost), showVirtualEpisodes = null))
    }

    // -- seasonAvailability (docs/11 §12 season chip fill bar; the counts are the core's, pinned in next_episode.rs) ----

    private val availabilitySeason = testCard(id = "s2", itemType = "Season", indexNumber = 2)

    private fun stats(have: Int, missing: Int, seasonId: String = "s2") =
        SeasonStats(seasonId = seasonId, have = have.toUInt(), watched = 0u, missing = missing.toUInt(), anyProgress = false)

    @Test
    fun `seasonAvailability is All when every episode is real`() {
        val a = DetailFormatting.seasonAvailability(availabilitySeason, stats(have = 2, missing = 0))
        assertEquals(SeasonAvailability(have = 2, total = 2), a)
        assertEquals(SeasonFill.All, a?.fill)
    }

    @Test
    fun `seasonAvailability is Some with real and missing episodes`() {
        val a = DetailFormatting.seasonAvailability(availabilitySeason, stats(have = 1, missing = 1))
        assertEquals(SeasonAvailability(have = 1, total = 2), a)
        assertEquals(SeasonFill.Some, a?.fill)
        assertEquals(0.5f, a?.tankFraction)
    }

    @Test
    fun `seasonAvailability is None when only missing episodes exist`() {
        val a = DetailFormatting.seasonAvailability(availabilitySeason, stats(have = 0, missing = 2))
        assertEquals(SeasonAvailability(have = 0, total = 2), a)
        assertEquals(SeasonFill.None, a?.fill)
    }

    @Test
    fun `seasonAvailability has no value with no real and no missing episode, or no stats`() {
        assertNull(DetailFormatting.seasonAvailability(availabilitySeason, stats(have = 0, missing = 0)))
        assertNull(DetailFormatting.seasonAvailability(availabilitySeason, null))
    }

    @Test
    fun `seasonAvailability tank fraction is have over total`() {
        assertEquals(0.75f, DetailFormatting.seasonAvailability(availabilitySeason, stats(have = 3, missing = 1))?.tankFraction)
    }

    @Test
    fun `seasonAvailability has no value for Specials by name or by index zero`() {
        val byName = testCard(id = "sp", itemType = "Season", name = "Specials", indexNumber = 2)
        val byIndex = testCard(id = "s0", itemType = "Season", name = "Extras", indexNumber = 0)
        assertNull(DetailFormatting.seasonAvailability(byName, stats(have = 1, missing = 1, seasonId = "sp")))
        assertNull(DetailFormatting.seasonAvailability(byIndex, stats(have = 1, missing = 1, seasonId = "s0")))
    }

    private fun change(event: ChangeEvent, isSeries: Boolean = true, known: Set<String> = setOf("known"), libraryId: String? = "lib-a") =
        DetailFormatting.collectionChange(event, "series-1", isSeries, known, libraryId)

    @Test
    fun `collectionChange on a series probes unknown ids instead of refreshing`() {
        val up = ChangeEvent.Upserted(ids = listOf("new-ep", "known", "series-1"), libraryId = "lib-a")
        // Any known or own id wins outright.
        assertEquals(DetailFormatting.CollectionChange.Affects, change(up))
        val unknown = ChangeEvent.Upserted(ids = listOf("new-ep", "other"), libraryId = "lib-a")
        assertEquals(DetailFormatting.CollectionChange.AffectsIfChildOf(listOf("new-ep", "other")), change(unknown))
    }

    @Test
    fun `collectionChange passes own id and an empty known set`() {
        val own = ChangeEvent.Upserted(ids = listOf("series-1"), libraryId = null)
        assertEquals(DetailFormatting.CollectionChange.Affects, change(own))
        val x = ChangeEvent.Upserted(ids = listOf("x"), libraryId = null)
        assertEquals(DetailFormatting.CollectionChange.Affects, change(x, known = emptySet()))
    }

    @Test
    fun `collectionChange ignores an empty upsert and a known-or-own removal always affects`() {
        assertEquals(DetailFormatting.CollectionChange.Ignores, change(ChangeEvent.Upserted(emptyList(), null)))
        assertEquals(DetailFormatting.CollectionChange.Affects, change(ChangeEvent.Removed(listOf("known"), null)))
        assertEquals(DetailFormatting.CollectionChange.Affects, change(ChangeEvent.Removed(listOf("series-1"), null)))
    }

    @Test
    fun `collectionChange refreshes a series on an unknown removal in its library, never another library's`() {
        assertEquals(DetailFormatting.CollectionChange.Affects, change(ChangeEvent.Removed(listOf("x"), "lib-a")))
        assertEquals(DetailFormatting.CollectionChange.Affects, change(ChangeEvent.Removed(listOf("x"), null)))
        assertEquals(DetailFormatting.CollectionChange.Affects, change(ChangeEvent.Removed(listOf("x"), "lib-b"), libraryId = null))
        assertEquals(DetailFormatting.CollectionChange.Ignores, change(ChangeEvent.Removed(listOf("x"), "lib-b")))
        assertEquals(DetailFormatting.CollectionChange.Ignores, change(ChangeEvent.Removed(emptyList(), "lib-a")))
        assertEquals(DetailFormatting.CollectionChange.Ignores, change(ChangeEvent.Removed(listOf("x"), "lib-a"), isSeries = false))
    }

    @Test
    fun `collectionChange refreshes on Refresh and ignores ViewsChanged`() {
        assertEquals(DetailFormatting.CollectionChange.Affects, change(ChangeEvent.Refresh))
        assertEquals(DetailFormatting.CollectionChange.Ignores, change(ChangeEvent.ViewsChanged))
    }

    @Test
    fun `collectionChange on a boxset never probes`() {
        val unknown = ChangeEvent.Upserted(ids = listOf("new"), libraryId = "lib-a")
        assertEquals(DetailFormatting.CollectionChange.Ignores, change(unknown, isSeries = false))
        val known = ChangeEvent.Upserted(ids = listOf("known"), libraryId = null)
        assertEquals(DetailFormatting.CollectionChange.Affects, change(known, isSeries = false))
    }

    @Test
    fun `isChildOfSeries matches on seriesId`() {
        val ep = testCard(id = "e", itemType = "Episode", seriesId = "series-1")
        val other = testCard(id = "o", itemType = "Episode", seriesId = "series-2")
        assertTrue(DetailFormatting.isChildOfSeries(listOf(other, ep), "series-1"))
        assertFalse(DetailFormatting.isChildOfSeries(listOf(other), "series-1"))
        assertFalse(DetailFormatting.isChildOfSeries(emptyList(), "series-1"))
    }

    @Test
    fun `reconcileSelectedSeason keeps a surviving or absent selection`() {
        val s1 = testCard(id = "s1", itemType = "Season", indexNumber = 1)
        val s2 = testCard(id = "s2", itemType = "Season", indexNumber = 2)
        assertEquals("s2", DetailFormatting.reconcileSelectedSeason("s2", listOf(s1, s2), null, settled = true))
        assertNull(DetailFormatting.reconcileSelectedSeason(null, listOf(s1, s2), null, settled = false))
    }

    @Test
    fun `reconcileSelectedSeason moves a removed pick to the resume season`() {
        val s1 = testCard(id = "s1", itemType = "Season", indexNumber = 1)
        val s3 = testCard(id = "s3", itemType = "Season", indexNumber = 3)
        val s3Ep = testCard(id = "e3", itemType = "Episode", parentIndexNumber = 3, indexNumber = 1, played = false)
        val play = testSeriesPlay(s3Ep, seasonId = "s3", kind = SeriesPlayKind.NEXT_UP)
        assertEquals("s3", DetailFormatting.reconcileSelectedSeason("gone", listOf(s1, s3), play, settled = true))
    }

    @Test
    fun `reconcileSelectedSeason falls to the first season, and keeps a pick when no seasons came back`() {
        val s1 = testCard(id = "s1", itemType = "Season", indexNumber = 1)
        assertEquals("s1", DetailFormatting.reconcileSelectedSeason("gone", listOf(s1), null, settled = true))
        assertEquals("gone", DetailFormatting.reconcileSelectedSeason("gone", emptyList(), null, settled = false))
    }

    @Test
    fun `reconcileSelectedSeason fills a null selection only once settled`() {
        val s1 = testCard(id = "s1", itemType = "Season", indexNumber = 1)
        val s3 = testCard(id = "s3", itemType = "Season", indexNumber = 3)
        val s3Ep = testCard(id = "e3", itemType = "Episode", parentIndexNumber = 3, indexNumber = 1, played = false)
        val play = testSeriesPlay(s3Ep, seasonId = "s3", kind = SeriesPlayKind.NEXT_UP)
        assertNull(DetailFormatting.reconcileSelectedSeason(null, listOf(s1, s3), play, settled = false))
        assertEquals("s3", DetailFormatting.reconcileSelectedSeason(null, listOf(s1, s3), play, settled = true))
        assertEquals("s1", DetailFormatting.reconcileSelectedSeason(null, listOf(s1), null, settled = true))
        assertNull(DetailFormatting.reconcileSelectedSeason(null, emptyList(), null, settled = true))
    }

    @Test
    fun `reconcileSelectedSeason never falls back provisionally before the per-episode signal`() {
        val s1 = testCard(id = "s1", itemType = "Season", indexNumber = 1)
        val s2 = testCard(id = "s2", itemType = "Season", indexNumber = 2)
        assertNull(DetailFormatting.reconcileSelectedSeason("gone", listOf(s1, s2), null, settled = false))
        assertEquals("s1", DetailFormatting.reconcileSelectedSeason("gone", listOf(s1, s2), null, settled = true))
        assertEquals("gone", DetailFormatting.reconcileSelectedSeason("gone", emptyList(), null, settled = false))
    }

    @Test
    fun `the tank fill is clamped so a sliver still reads as some and a near-complete season never as all`() {
        assertEquals(0.15f, SeasonAvailability(have = 1, total = 24).tankFraction)
        assertEquals(0.85f, SeasonAvailability(have = 23, total = 24).tankFraction)
        assertEquals(0.52f, SeasonAvailability(have = 12, total = 23).tankFraction)
        assertEquals(0.75f, SeasonAvailability(have = 18, total = 24).tankFraction)
    }
}

/** A core Play pick for tests (synthetic ids); [seasonId] defaults to `"season-<parentIndexNumber>"`. */
internal fun testSeriesPlay(
    episode: Card,
    seasonId: String = "season-${episode.parentIndexNumber}",
    kind: SeriesPlayKind = SeriesPlayKind.RESUME,
): SeriesPlayTarget = SeriesPlayTarget(episode, seasonId, kind)

/** A season's core counts for tests (docs/11 §12); the counting rules are pinned in next_episode.rs. */
internal fun testStats(seasonId: String = "season-1", have: Int = 0, watched: Int = 0, missing: Int = 0, anyProgress: Boolean = false): SeasonStats =
    SeasonStats(seasonId, have.toUInt(), watched.toUInt(), missing.toUInt(), anyProgress)
