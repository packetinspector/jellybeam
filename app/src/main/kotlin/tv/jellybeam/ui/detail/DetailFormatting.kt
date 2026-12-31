package tv.jellybeam.ui.detail

import java.time.Instant
import java.time.OffsetDateTime
import java.time.ZoneOffset
import java.time.format.DateTimeFormatter
import java.time.temporal.ChronoUnit
import java.util.Locale
import kotlin.math.floor
import kotlin.math.max
import kotlin.math.roundToLong
import tv.jellybeam.R
import tv.jellybeam.i18n.AppLocale
import tv.jellybeam.i18n.mediumDateFormatter
import tv.jellybeam.i18n.UiStrings
import tv.jellybeam.i18n.uppercaseUi
import tv.jellybeam.player.PlaybackTimeFormat
import tv.jellybeam.player.TrackChoiceText
import tv.jellybeam.player.playingAudio
import tv.jellybeam.ui.cards.ArtSource
import tv.jellybeam.ui.cards.CardFormatting
import uniffi.jellybeam_core.AudioSpatialKind
import uniffi.jellybeam_core.Card
import uniffi.jellybeam_core.ChangeEvent
import uniffi.jellybeam_core.ImageKind
import uniffi.jellybeam_core.ItemDetail
import kotlin.math.roundToInt
import uniffi.jellybeam_core.MediaStreamInfo
import uniffi.jellybeam_core.MediaStreamKind
import uniffi.jellybeam_core.PersonInfo
import uniffi.jellybeam_core.Playability
import uniffi.jellybeam_core.PlayabilityReason
import uniffi.jellybeam_core.SeasonStats
import uniffi.jellybeam_core.SeriesPlayKind
import uniffi.jellybeam_core.SeriesPlayTarget
import uniffi.jellybeam_core.VersionRow

/** docs/11 §4 item 3: [LIBRARY] is the server's name (Pistacchio, verbatim); [STATUS] is generated text (Panna2). */
enum class EyebrowKind { LIBRARY, STATUS }

data class EyebrowPart(val kind: EyebrowKind, val text: String)

/** docs/11 §12: how a season chip reads: [All] plain, [Some] a part-filled tank, [None] a dashed outline. */
enum class SeasonFill { All, Some, None }

/** docs/11 §12: [have] of [total] aired episodes are on the server; [total] is never 0. */
data class SeasonAvailability(val have: Int, val total: Int) {
    val fill: SeasonFill get() = when {
        have >= total -> SeasonFill.All
        have == 0 -> SeasonFill.None
        else -> SeasonFill.Some
    }
    /** The tank's filled share, clamped to 15-85% so 1 of 24 still reads as some and 23 of 24 never as all. */
    val tankFraction: Float get() = (have * 100f / total).roundToInt().coerceIn(15, 85) / 100f
}

/** Pure Kotlin, Detail-screen-only formatting/resolution rules for `docs/11-detail-ux-spec.md`,
 * free of any Compose/Android dependency, same discipline as [CardFormatting].
 */
object DetailFormatting {

    /** How a mirror change bears on a Series/BoxSet page; see [collectionChange]. */
    sealed interface CollectionChange {
        data object Affects : CollectionChange
        data object Ignores : CollectionChange

        /** Refresh only if the mirror says one of [unknownIds] is a child of the series. */
        data class AffectsIfChildOf(val unknownIds: List<String>) : CollectionChange
    }

    /**
     * Series/BoxSet change filter (docs/11 item 11). An unknown upserted id refreshes a Series page
     * only once the mirror confirms it belongs there, so unrelated sync or userdata upserts never
     * re-query the page. A Series page holds only the shown season's ids, and a removed id can't be
     * probed, so an unknown removal in the series' library ([libraryId]; unknown on either side
     * counts) refreshes it: the summary's counts may have moved.
     */
    fun collectionChange(
        event: ChangeEvent,
        cardId: String,
        isSeries: Boolean,
        knownIds: Set<String>,
        libraryId: String? = null,
    ): CollectionChange = when (event) {
        is ChangeEvent.Upserted -> when {
            knownIds.isEmpty() || event.ids.any { it == cardId || it in knownIds } -> CollectionChange.Affects
            !isSeries -> CollectionChange.Ignores
            else -> event.ids.filter { it !in knownIds && it != cardId }
                .takeIf { it.isNotEmpty() }
                ?.let { CollectionChange.AffectsIfChildOf(it) }
                ?: CollectionChange.Ignores
        }
        is ChangeEvent.Removed -> when {
            event.ids.any { it == cardId || it in knownIds } -> CollectionChange.Affects
            isSeries && event.ids.isNotEmpty() && (event.libraryId == null || libraryId == null || event.libraryId == libraryId) ->
                CollectionChange.Affects
            else -> CollectionChange.Ignores
        }
        ChangeEvent.Refresh -> CollectionChange.Affects
        ChangeEvent.ViewsChanged -> CollectionChange.Ignores
    }

    /** Seasons and episodes both carry their series id. */
    fun isChildOfSeries(cards: List<Card>, seriesId: String): Boolean = cards.any { it.seriesId == seriesId }

    private const val SERIES_ITEM_TYPE = "Series"
    private const val MOVIE_ITEM_TYPE = "Movie"
    private const val EPISODE_ITEM_TYPE = "Episode"

    /** Single-file video kinds that aren't a Movie/Episode (`Video`, `MusicVideo`, `Recording`);
     * same resume semantics as a Movie.
     */
    private val OTHER_SINGLE_VIDEO_ITEM_TYPES = setOf("Video", "MusicVideo", "Recording")

    /** Compared against server-provided season names, never displayed as our own text. */
    private const val SPECIALS_SEASON_NAME = "Specials"

    /**
     * The detail header's meta-line separator -- Tier-2 item 6 calls for a wider gap than
     * [CardFormatting.detailMetaLine]'s `" · "`. Non-private (docs/19 §1.5): [ItemBoundaryLine]
     * needs this exact string to join whatever prefix of items fits.
     */
    const val META_SEPARATOR = "  ·  "

    /** Tier-2 item 6's Movie/Episode header meta line: `"{year}{sep}{runtime}{sep}{n} versions"`,
     * dropping whichever part is missing rather than formatting a literal zero.
     */
    fun movieMetaLine(strings: UiStrings, productionYear: Int?, runtimeTicks: Long?, versionCount: Int?): String? {
        val yearPart = productionYear?.toString()
        val runtimePart = runtimeTicks?.let { CardFormatting.formatRuntime(strings, it) }
        return join(join(yearPart, runtimePart, META_SEPARATOR), CardFormatting.versionCount(strings, versionCount), META_SEPARATOR)
    }

    /**
     * docs/11 item 10's year-range rule: `"{year}–{endYear}"` once a Series has finished airing
     * with a known end date, `"{year}–"` while `Continuing`, else the bare year -- never a
     * dangling dash for a series that ended with no recorded `EndDate`. `null` with no
     * [productionYear]. [endYear]/[status] default `null` so a caller without [ItemDetail] loaded
     * yet degrades to the bare-year case rather than assuming either state.
     */
    fun yearRangeLabel(productionYear: Int?, endYear: Int? = null, status: String? = null): String? {
        val year = productionYear ?: return null
        return when {
            endYear != null -> "$year–$endYear"
            status == STATUS_CONTINUING -> "$year–"
            else -> "$year"
        }
    }

    private const val STATUS_CONTINUING = "Continuing"

    /**
     * Spec item 6's hero poster fallback chain: own PRIMARY, else the series' PRIMARY. `null` for
     * an Episode -- the poster slot is omitted entirely rather than stretching a landscape still
     * into a 2:3 box.
     */
    fun heroPosterArtSource(card: Card): ArtSource? {
        if (card.itemType == EPISODE_ITEM_TYPE) return null
        card.primaryTag?.let { return ArtSource.Own(card.id, it, ImageKind.PRIMARY) }
        val seriesId = card.seriesId
        val seriesTag = card.seriesPrimaryTag
        return if (seriesId != null && seriesTag != null) {
            ArtSource.Fallback(seriesId, seriesTag, ImageKind.PRIMARY)
        } else {
            ArtSource.None
        }
    }

    /** What the Detail screen's primary action pill should show, and what it does when pressed. */
    sealed interface PrimaryAction {
        /** [targetId]: the card itself for Movie/Episode, the resolved episode's id for a Series.
         * [hasProgress] gates the "Start from beginning" secondary pill (spec item 11).
         */
        data class Playable(val label: String, val targetId: String, val hasProgress: Boolean) : PrimaryAction

        /** Virtual item -- not yet on disk; [label] is the airing/missing status standing in for
         * "Play".
         */
        data class Unavailable(val label: String) : PrimaryAction

        /** Nothing resolvable to play: an unknown item type, or a Series with no usable episode
         * loaded yet.
         */
        data object None : PrimaryAction
    }

    /** docs/15 §2 rule 3: only a Playable pill can seed focus; an Unavailable one is disabled, so seeding it focuses nothing. */
    fun primaryTakesFocus(action: PrimaryAction): Boolean = action is PrimaryAction.Playable

    /**
     * Spec item 11's resume semantics, a pure function (JVM-testable, no ViewModel/Compose).
     *
     * Movie/Episode (and [OTHER_SINGLE_VIDEO_ITEM_TYPES]): virtual -> [PrimaryAction.Unavailable]
     * with the virtual-status label; else "Resume" once `positionTicks > 0`, else "Play".
     *
     * Series: labels the core's [seriesPlay] pick (docs/11 item 11, `pick_series_play`): Resume ->
     * `"Resume S{n} E{n}"` (plain `"Resume"` when either number is missing), NextUp -> `"Play"`;
     * Replay or no target -> [PrimaryAction.None], the spec defines no "rewatch" pill.
     */
    fun resolvePrimaryAction(strings: UiStrings, card: Card, seriesPlay: SeriesPlayTarget?, now: Instant = Instant.now()): PrimaryAction =
        when (card.itemType) {
            MOVIE_ITEM_TYPE, EPISODE_ITEM_TYPE -> resolveSingleItemAction(strings, card, now)
            in OTHER_SINGLE_VIDEO_ITEM_TYPES -> resolveSingleItemAction(strings, card, now)
            SERIES_ITEM_TYPE -> resolveSeriesAction(strings, seriesPlay)
            else -> PrimaryAction.None
        }

    private fun resolveSingleItemAction(strings: UiStrings, card: Card, now: Instant): PrimaryAction {
        if (card.isVirtual) return PrimaryAction.Unavailable(CardFormatting.virtualStatusLabel(strings, card.premiereDate, now))
        val resuming = card.positionTicks > 0
        return PrimaryAction.Playable(
            label = strings.get(if (resuming) R.string.detail_resume else R.string.detail_play),
            targetId = card.id,
            hasProgress = resuming,
        )
    }

    private fun resolveSeriesAction(strings: UiStrings, seriesPlay: SeriesPlayTarget?): PrimaryAction {
        val episode = seriesPlay?.episode ?: return PrimaryAction.None
        return when (seriesPlay.kind) {
            SeriesPlayKind.RESUME -> {
                val seasonEpisode = strictSeasonEpisode(strings, episode.parentIndexNumber, episode.indexNumber)
                val label = if (seasonEpisode != null) strings.get(R.string.detail_resume_episode, seasonEpisode) else strings.get(R.string.detail_resume)
                PrimaryAction.Playable(label, episode.id, hasProgress = true)
            }
            SeriesPlayKind.NEXT_UP -> PrimaryAction.Playable(strings.get(R.string.detail_play), episode.id, hasProgress = false)
            SeriesPlayKind.REPLAY -> PrimaryAction.None
        }
    }

    /** `"S{n} E{n}"`, but unlike [CardFormatting.seasonEpisodeLabel] degrades to `null` the moment
     * either half is missing -- spec item 11 bans a partial "S2"/"E6" here.
     */
    private fun strictSeasonEpisode(strings: UiStrings, parentIndexNumber: Int?, indexNumber: Int?): String? =
        if (parentIndexNumber != null && indexNumber != null) {
            strings.get(R.string.detail_season_episode, parentIndexNumber, indexNumber)
        } else {
            null
        }

    /**
     * The pure "which target should this screen's initial focus seed land on" decision: primary
     * wins, secondary only as a fallback. [FocusSeedTarget.NONE] means nothing is focusable yet
     * (both inputs false) -- the caller's seed effect must not claim its "seeded once" latch in
     * that case, or a still-loading screen can get permanently stuck with a dead remote once its
     * data does arrive, since nothing is left to retry the seed.
     */
    enum class FocusSeedTarget { PRIMARY, SECONDARY, NONE }

    fun resolveFocusSeedTarget(hasPrimary: Boolean, hasSecondary: Boolean): FocusSeedTarget = when {
        hasPrimary -> FocusSeedTarget.PRIMARY
        hasSecondary -> FocusSeedTarget.SECONDARY
        else -> FocusSeedTarget.NONE
    }

    /**
     * docs/15 §2 rule 3 for a series page: the primary pill wins whenever one exists, the selected
     * season chip only when the settled primary action is absent, the door last. `null` = not
     * decidable yet, so a fast-arriving chip row cannot pre-empt a Play/Resume still resolving.
     */
    fun resolveSeriesSeed(
        hasPrimary: Boolean,
        primarySettled: Boolean,
        hasChips: Boolean,
        seasonsSettled: Boolean,
    ): FocusSeedTarget? = when {
        hasPrimary -> FocusSeedTarget.PRIMARY
        !primarySettled -> null
        hasChips -> FocusSeedTarget.SECONDARY
        !seasonsSettled -> null
        else -> FocusSeedTarget.NONE
    }

    internal fun isSpecialSeason(season: Card): Boolean = season.name == SPECIALS_SEASON_NAME || season.indexNumber == 0

    /** Spec item 3: prefers the first season that's neither named "Specials" nor indexed 0, falling
     * back to the literal first season only if every one fails that check.
     */
    fun defaultSeason(seasons: List<Card>): Card? = seasons.firstOrNull { !isSpecialSeason(it) } ?: seasons.firstOrNull()

    /** docs/09 `show_virtual_episodes`: a season's virtual episodes show only while the flag is on (unknown hides them). */
    fun visibleEpisodes(episodes: List<Card>, showVirtualEpisodes: Boolean?): List<Card> =
        if (showVirtualEpisodes == true) episodes else episodes.filterNot { it.isVirtual }

    /**
     * docs/11 §12: a season chip's availability from the core's [stats] for it, per docs/24 (an
     * unaired virtual counts for nothing). `null` for Specials, a season without stats, or one with
     * no real and no missing episodes.
     */
    fun seasonAvailability(season: Card, stats: SeasonStats?): SeasonAvailability? {
        if (isSpecialSeason(season) || stats == null) return null
        val have = stats.have.toInt()
        val total = have + stats.missing.toInt()
        return if (total == 0) null else SeasonAvailability(have, total)
    }

    /**
     * Selection after the season list was replaced (docs/15 §5): kept while it is in [seasons] or
     * [seasons] is empty (an empty read also means mirror-unavailable, never "all removed"); a
     * removed pick, or none once [settled] with seasons present, falls to the resume season, else
     * the first. Before [settled] a null stays null, and a removed pick is also null, so the resume
     * pick is never provisional (docs/15 §5).
     */
    fun reconcileSelectedSeason(selectedId: String?, seasons: List<Card>, seriesPlay: SeriesPlayTarget?, settled: Boolean): String? {
        if (selectedId == null && !settled) return null
        if (selectedId != null && (seasons.isEmpty() || seasons.any { it.id == selectedId })) return selectedId
        if (!settled) return null
        return (resolveResumeSeason(seasons, seriesPlay) ?: seasons.firstOrNull())?.id
    }

    /**
     * docs/15 §5 initial season-chip preselection, matching the primary pill: the season of the
     * core's Resume/NextUp [seriesPlay] pick; a Replay pick (fully watched: no "rewatch" target is
     * spec'd) or a season not in [seasons] -> [defaultSeason]; no pick at all (no playable episode,
     * or the read failed) -> the first non-Specials season with unplayed episodes, else [defaultSeason].
     */
    fun resolveResumeSeason(seasons: List<Card>, seriesPlay: SeriesPlayTarget?): Card? {
        if (seasons.isEmpty()) return null
        if (seriesPlay != null) {
            if (seriesPlay.kind == SeriesPlayKind.REPLAY) return defaultSeason(seasons)
            return seasons.firstOrNull { it.id == seriesPlay.seasonId } ?: defaultSeason(seasons)
        }
        return seasons.firstOrNull { !isSpecialSeason(it) && it.unplayedCount != 0L } ?: defaultSeason(seasons)
    }

    // -- Spec strip (docs/11 tier 1 item 1) -------------------------------

    /** docs/11 item 1's DATA-DRIVEN emphasis tiers -- see [classify]; WARNING is docs/18 §6's
     * "won't play" cell. Never hard-coded per call site.
     */
    enum class SpecWeight { BASELINE, NOTABLE, BEST_IN_CLASS, WARNING }

    /** One pill cell: a value string (already display-ready, e.g. `"1080P"`, `"HEVC"`) plus its
     * [classify]-derived tier.
     */
    data class SpecField(val value: String, val weight: SpecWeight)

    private val BEST_IN_CLASS_TERMS = listOf("DOLBY VISION", "ATMOS", "DTS:X", "DTS-HD", "TRUEHD", "DTSHD")
    private val NOTABLE_TERMS = listOf("4K", "8K", "2160P", "4320P", "HDR", "HLG", "HEVC", "AV1")
    private val LOSSLESS_WORDS = setOf("FLAC", "PCM", "ALAC")
    private val WORD_SPLIT = Regex("[^A-Z0-9]+")

    /** Ranked strongest-first so a value qualifying for two tiers lands on the higher one. Expects
     * an already-uppercased value.
     */
    fun classify(value: String): SpecWeight {
        if (BEST_IN_CLASS_TERMS.any { value.contains(it) }) return SpecWeight.BEST_IN_CLASS
        val bitDepthDigits = value.removeSuffix("-BIT")
        if (bitDepthDigits != value && (bitDepthDigits.toIntOrNull() ?: -1) >= 10) return SpecWeight.BEST_IN_CLASS
        if (NOTABLE_TERMS.any { value.contains(it) }) return SpecWeight.NOTABLE
        if (value.contains("LOSSLESS")) return SpecWeight.NOTABLE
        if (value.split(WORD_SPLIT).any { it in LOSSLESS_WORDS }) return SpecWeight.NOTABLE
        return SpecWeight.BASELINE
    }

    /** Resolution ladder that promotes on either axis (matching jellyfin-web) so a widescreen crop
     * doesn't get demoted the way a height-first ladder would.
     */
    fun resolutionLabel(width: Int?, height: Int?): String? {
        val h = height?.takeIf { it > 0 } ?: return null
        val w = width ?: 0
        return when {
            w >= 7000 || h >= 4000 -> "8K"
            w >= 3500 || h >= 2000 -> "4K"
            w >= 2400 || h >= 1400 -> "1440p"
            w >= 1800 || h >= 1000 -> "1080p"
            w >= 1200 || h >= 700 -> "720p"
            w >= 1000 || h >= 560 -> "576p"
            else -> "SD"
        }
    }

    /** Every Dolby Vision `videoRangeType` variant collapses to `"Dolby Vision"`; falls back to the
     * coarse `videoRange`'s "HDR"/"SDR" split otherwise.
     */
    private val DOLBY_VISION_TYPES = setOf(
        "DOVI", "DOVIWithHDR10", "DOVIWithHLG", "DOVIWithSDR", "DOVIWithEL", "DOVIWithHDR10Plus", "DOVIWithELHDR10Plus",
    )

    fun hdrLabel(videoRange: String?, videoRangeType: String?): String? {
        val fromType = when {
            videoRangeType == "HDR10" -> "HDR10"
            videoRangeType == "HDR10Plus" -> "HDR10+"
            videoRangeType == "HLG" -> "HLG"
            videoRangeType in DOLBY_VISION_TYPES -> "Dolby Vision"
            else -> null
        }
        return fromType ?: if (videoRange == "HDR") "HDR" else null
    }

    /**
     * The server's raw channel count only: [MediaStreamInfo] carries no `ChannelLayout` string, so
     * a mix that isn't exactly 6/8 channels falls to `"N CH"`. TODO: named layouts need
     * `ChannelLayout` added to the FFI's `MediaStreamInfo`.
     */
    fun channelLabel(strings: UiStrings, channels: Int?): String? = when (channels) {
        1 -> strings.get(R.string.detail_channels_mono)
        2 -> strings.get(R.string.detail_channels_stereo)
        6 -> "5.1"
        8 -> "7.1"
        else -> channels?.takeIf { it > 0 }?.let { strings.get(R.string.detail_channels_count, it) }
    }

    /**
     * `"AAC 5.1"`, `"TRUEHD 7.1 Atmos"` -- [codec] as the caller cases it, the channel layout, and the
     * object-based format when the core found one (never repeated if the codec already names it).
     */
    fun audioLabel(strings: UiStrings, codec: String?, channels: Int?, spatial: AudioSpatialKind? = null): String? {
        val name = codec?.takeIf { it.isNotBlank() } ?: return null
        val suffix = when (spatial) {
            AudioSpatialKind.DOLBY_ATMOS -> "Atmos"
            AudioSpatialKind.DTS_X -> "DTS:X"
            null -> null
        }?.takeUnless { name.contains(it, ignoreCase = true) }
        return listOfNotNull(name, channelLabel(strings, channels), suffix).joinToString(" ")
    }

    private fun formatMbps(bitRate: Int?, locale: Locale): String? =
        bitRate?.takeIf { it > 0 }?.let { String.format(locale, "%.1f Mbps", it / 1_000_000.0) }

    /** The video and audio streams the capsule labels: the first video, the default (else first) audio. */
    private fun capsuleStreams(streams: List<MediaStreamInfo>): Pair<MediaStreamInfo?, MediaStreamInfo?> =
        streams.firstOrNull { it.streamType == MediaStreamKind.VIDEO } to playingAudio(streams, index = null)

    private fun bitDepthLabel(video: MediaStreamInfo?): String? = video?.bitDepth?.let { "$it-bit" }

    internal fun upperOrNull(codec: String?): String? = codec?.takeIf { it.isNotBlank() }?.uppercase()

    /**
     * docs/11 item 1's field order: RESOLUTION │ VIDEO CODEC │ BIT DEPTH │ HDR │ AUDIO(+ch) │
     * BITRATE │ CONTAINER. SIZE is omitted: [ItemDetail] carries no file-size field (TODO: needs
     * `MediaSourceInfo.size`). BITRATE reads the video stream's own bit rate as the closest
     * available stand-in for an overall source bitrate. Unknown fields are omitted, never
     * placeholdered.
     */
    fun specStripFields(strings: UiStrings, detail: ItemDetail, locale: Locale = AppLocale.format): List<SpecField> {
        val (video, audio) = capsuleStreams(detail.mediaStreams)
        return listOfNotNull(
            resolutionLabel(video?.width, video?.height),
            video?.codec?.takeIf { it.isNotBlank() },
            bitDepthLabel(video),
            hdrLabel(video?.videoRange, video?.videoRangeType),
            audioLabel(strings, audio?.codec, audio?.channels, audio?.audioSpatial),
            formatMbps(video?.bitRate, locale),
            containerLabel(detail.container),
        ).map { it.uppercase() }.map { SpecField(it, classify(it)) }
    }

    /**
     * docs/18 §6: the capsule's last cell, what Play will do on this TV; null while [Playability] is
     * Unknown. Tiers are set here, not by [classify], so the French text and an `X` like "HEVC" can't
     * move them. `X` is the failing property as the capsule already labels it, omitted when the
     * stream doesn't carry it (the stream info has no level).
     */
    fun playabilityField(
        strings: UiStrings,
        verdict: Playability,
        streams: List<MediaStreamInfo>,
        locale: Locale = AppLocale.format,
    ): SpecField? {
        fun cell(plain: Int, withReason: Int, reason: PlayabilityReason?, value: String?, weight: SpecWeight): SpecField {
            val label = reason?.let { playabilityReasonLabel(strings, streams, it, value, locale)?.uppercase() }
            return SpecField(if (label == null) strings.get(plain) else strings.get(withReason, label), weight)
        }
        return when (verdict) {
            Playability.DirectPlay -> SpecField(strings.get(R.string.detail_playability_direct_play), SpecWeight.NOTABLE)
            is Playability.WillTranscode -> cell(
                R.string.detail_playability_will_transcode, R.string.detail_playability_will_transcode_reason,
                verdict.reason, verdict.value, SpecWeight.BASELINE,
            )
            is Playability.WontPlay -> cell(
                R.string.detail_playability_wont_play, R.string.detail_playability_wont_play_reason,
                verdict.reason, verdict.value, SpecWeight.WARNING,
            )
            Playability.Unknown -> null
        }
    }

    /** docs/18 §6: [value] is the judged version's own fact; a resolution miss names one axis, so the label reads the video in [streams]. */
    private fun playabilityReasonLabel(
        strings: UiStrings,
        streams: List<MediaStreamInfo>,
        reason: PlayabilityReason,
        value: String?,
        locale: Locale,
    ): String? =
        when (reason) {
            PlayabilityReason.VIDEO_CODEC, PlayabilityReason.VIDEO_PROFILE, PlayabilityReason.AUDIO_CODEC -> upperOrNull(value)
            PlayabilityReason.VIDEO_LEVEL -> null
            PlayabilityReason.RESOLUTION -> capsuleStreams(streams).first?.let { resolutionLabel(it.width, it.height) }
            PlayabilityReason.VIDEO_RANGE -> value?.let { hdrLabel(null, it) ?: upperOrNull(it) }
            PlayabilityReason.VIDEO_BITRATE -> formatMbps(value?.toIntOrNull(), locale)
            PlayabilityReason.NO_SERVER_TRANSCODING -> strings.get(R.string.detail_playability_no_server_transcoding)
        }

    // docs/07 Several versions: the picker. Every string is mixed case; the panel upper-cases its mono lines.

    /** A picker row; [fact] tells it from the rows that would read the same. Never a file or server name. */
    data class VersionLine(val headline: String, val sound: String = "", val fact: String? = null)

    /** One block of the focused version's details; [more] sums up what [lines] leave out. */
    data class VersionSection(val label: String, val lines: List<String>, val more: String? = null)

    /** How many rows the picker shows at once, and how many sound tracks its details list. */
    const val VERSION_WINDOW = 4
    private const val VERSION_TRACKS = 3

    /** The picker's rows out of view above and below, once [focused] moved the list that hid [above]. */
    fun versionWindow(above: Int, focused: Int, count: Int): Pair<Int, Int> {
        val first = above.coerceIn(focused - VERSION_WINDOW + 1, focused)
        return first to (count - first - VERSION_WINDOW).coerceAtLeast(0)
    }

    fun versionHeading(strings: UiStrings, versions: List<VersionRow>, fromStart: Boolean): String {
        val count = strings.plural(R.plurals.version_picker_count, versions.size, versions.size)
        val spots = versions.mapNotNull { it.resumeTicks }.filter { it > 0L && !fromStart }
        val at = PlaybackTimeFormat.format((spots.firstOrNull() ?: return count) / 10_000)
        if (spots.size == versions.size) return strings.get(R.string.version_picker_resume, count, at)
        return strings.plural(R.plurals.version_picker_some_resume, spots.size, count, spots.size, at)
    }

    /** Rows with the same picture and sound add the first of length, codec and size that differs among them. */
    fun versionLines(strings: UiStrings, versions: List<VersionRow>): List<VersionLine> {
        val lines = versions.map { version ->
            val (video, audio) = capsuleStreams(version.streams)
            if (version.streams.isEmpty()) {
                VersionLine(strings.get(R.string.version_picker_unanalysed), fact = formatFileSize(version.sizeBytes))
            } else {
                VersionLine(pictureLabels(video).joinToString(" "), trackLabels(strings, audio).joinToString(" "))
            }
        }
        val facts = listOf<(VersionRow) -> String?>(
            { version -> version.runtimeTicks?.let { CardFormatting.formatRuntime(strings, it) } },
            { upperOrNull(capsuleStreams(it.streams).first?.codec) },
            { formatFileSize(it.sizeBytes) },
        )
        return lines.mapIndexed { index, line ->
            val alike = versions.filterIndexed { other, _ -> lines[other] == line }
            val telling = facts.firstOrNull { fact -> alike.mapNotNull(fact).distinct().size > 1 }
            line.copy(fact = line.fact ?: telling?.invoke(versions[index]))
        }
    }

    fun versionDetails(strings: UiStrings, version: VersionRow, locale: Locale = AppLocale.format): List<VersionSection> {
        val file = VersionSection(
            strings.get(R.string.version_picker_file),
            listOfNotNull(
                listOfNotNull(containerLabel(version.container), formatMbps(version.bitrate, locale), formatFileSize(version.sizeBytes, locale))
                    .joinToString(THIN_SEPARATOR).ifEmpty { null },
            ),
        )
        if (version.streams.isEmpty()) {
            val lines = listOf(R.string.version_picker_unanalysed_details, R.string.version_picker_unanalysed_plays).map { strings.get(it) }
            return listOf(VersionSection(strings.get(R.string.version_picker_unanalysed), lines), file)
        }
        val (video, main) = capsuleStreams(version.streams)
        val codec = listOfNotNull(upperOrNull(video?.codec), bitDepthLabel(video)).joinToString(" ").ifEmpty { null }
        val picture = pictureLabels(video) + listOfNotNull(codec, version.runtimeTicks?.let { CardFormatting.formatRuntime(strings, it) })
        val others = version.streams.filter { it.streamType == MediaStreamKind.AUDIO && it !== main }
        val tracks = listOfNotNull(main) + others
        val hidden = tracks.drop(VERSION_TRACKS)
        val sound = tracks.take(VERSION_TRACKS).map { track ->
            (trackLabels(strings, track) + listOfNotNull(track.title?.takeIf { track !== main && it.isNotBlank() })).joinToString(THIN_SEPARATOR)
        }
        val none = listOf(strings.get(R.string.version_picker_none))
        val subtitles = version.streams.filter { it.streamType == MediaStreamKind.SUBTITLE }
        val kinds = subtitles.groupBy { it.isTextSubtitle }.toSortedMap(reverseOrder()).map { (text, streams) ->
            languageList(strings, strings.get(if (text) R.string.version_picker_text else R.string.version_picker_image), streams)
        }
        return listOf(
            VersionSection(strings.get(R.string.version_picker_picture), listOf(picture.joinToString(THIN_SEPARATOR))),
            VersionSection(
                strings.plural(R.plurals.version_picker_sound, tracks.size, tracks.size),
                sound.ifEmpty { none },
                hidden.ifEmpty { null }?.let { languageList(strings, "+" + strings.get(R.string.version_picker_more, it.size), it) },
            ),
            VersionSection(
                strings.get(R.string.version_picker_subtitles, subtitles.size),
                kinds.ifEmpty { none },
            ),
            file,
        )
    }

    /** What Play does with this version, worded as the page's capsule, and that it starts over; empty when neither is known. */
    fun versionStatus(strings: UiStrings, version: VersionRow, fromStart: Boolean): List<SpecField> = listOfNotNull(
        playabilityField(strings, version.playability, version.streams),
        SpecField(strings.get(R.string.version_picker_starts_over), SpecWeight.NOTABLE).takeIf { version.resumeTicks == 0L && !fromStart },
    )

    private fun pictureLabels(video: MediaStreamInfo?): List<String> = listOfNotNull(
        resolutionLabel(video?.width, video?.height),
        hdrLabel(video?.videoRange, video?.videoRangeType) ?: video?.videoRange?.takeIf { it == "SDR" },
    )

    /** `[English, TrueHD Atmos]`: DTS-HD only shows in the profile, and an object-based mix has no channel count to name. */
    private fun trackLabels(strings: UiStrings, audio: MediaStreamInfo?): List<String> {
        val codec = audio?.profile?.takeIf { it.startsWith("DTS-HD") }?.substringBefore(" +")
            ?: upperOrNull(audio?.codec)?.replace("TRUEHD", "TrueHD")
        val label = audioLabel(strings, codec, audio?.channels.takeIf { audio?.audioSpatial == null }, audio?.audioSpatial)
        return listOfNotNull(TrackChoiceText.languageName(audio?.language, AppLocale.text), label)
    }

    /** `"Text: English, Spanish"`, the [label] alone when no stream names its language. */
    private fun languageList(strings: UiStrings, label: String, streams: List<MediaStreamInfo>): String {
        val names = streams.mapNotNull { TrackChoiceText.languageName(it.language, AppLocale.text) }.distinct()
        return if (names.isEmpty()) label else strings.get(R.string.version_picker_list, label, names.joinToString(", "))
    }

    // docs/11 tier 2 item 9: cast row.

    /**
     * Item 9: "skip anyone without a portrait -- no gray placeholder circles." Both an id and a
     * primary-image tag are required, the same "resolves to a real image or is dropped" gate
     * of its own -- a cast member has no ancestor image to fall back to.
     */
    fun castMembers(people: List<PersonInfo>): List<PersonInfo> = people.filter { it.id != null && it.primaryImageTag != null }

    /**
     * `LazyColumn/Row`/`LazyVerticalGrid` throw when two items in the same container share a key.
     * For a [Card] list, a repeated id is a data error, not something legitimate (unlike people --
     * see [castMembers]'s call site, which widens its key instead). Keeps the first occurrence,
     * same semantics as [kotlin.collections.distinctBy].
     */
    fun <T> dedupeById(items: List<T>, id: (T) -> String): List<T> = items.distinctBy(id)

    /**
     * The server's `Container` field is a comma-joined list of every extension the file could be
     * served as; a file has exactly one actual container, so this shows only the first candidate.
     */
    fun containerLabel(container: String?): String? {
        val trimmed = container?.trim()?.takeIf { it.isNotEmpty() } ?: return null
        return trimmed.substringBefore(',').trim().takeIf { it.isNotEmpty() }?.uppercase(Locale.US)
    }

    /**
     * docs/11: the synopsis every Detail page draws: the item record's, else the card's, since a
     * stripped list card (a failed mirror read, docs/07 §5) or a synthesized series card has none.
     */
    fun overview(card: Card, detail: ItemDetail?): String? = detail?.overview ?: card.overview

    /**
     * Builds a synthetic Series [Card] from an Episode's own fields for the "View Series" pill
     * (no new FFI): `seriesId`/`seriesName`/`seriesPrimaryTag` remap onto the card, so the poster
     * resolves immediately. [parentBackdropItemId]/[parentBackdropTag] are carried over because
     * Jellyfin resolves them to the nearest ancestor with backdrop art (usually the Series), and
     * [CardFormatting.backdropArtSource] falls back to them while `backdropTag` is `null`.
     * `null` when the episode carries no `seriesId`; callers must hide the pill.
     */
    fun seriesCardFrom(episode: Card): Card? {
        val seriesId = episode.seriesId ?: return null
        return Card(
            id = seriesId,
            itemType = SERIES_ITEM_TYPE,
            name = episode.seriesName.orEmpty(),
            primaryTag = episode.seriesPrimaryTag,
            backdropTag = null,
            thumbTag = null,
            blurhash = null,
            played = false,
            positionTicks = 0,
            runtimeTicks = null,
            unplayedCount = null,
            productionYear = null,
            indexNumber = null,
            premiereDate = null,
            parentIndexNumber = null,
            seriesId = seriesId,
            seriesPrimaryTag = episode.seriesPrimaryTag,
            parentBackdropItemId = episode.parentBackdropItemId,
            parentBackdropTag = episode.parentBackdropTag,
            seriesName = episode.seriesName,
            lastPlayedDate = null,
            overview = null,
            isVirtual = false,
            libraryId = episode.libraryId,
        )
    }

    // Pure formatters backing the Episode/Series/Movie detail screens (see DetailScreen.kt's
    // per-screen composables).

    /** A tighter separator than [META_SEPARATOR]: micro card-level text rather than a hero's header
     * meta line.
     */
    const val THIN_SEPARATOR = " · "

    /** Joins with [separator], dropping whichever half is missing. */
    private fun join(first: String?, second: String?, separator: String): String? =
        listOfNotNull(first, second).takeIf { it.isNotEmpty() }?.joinToString(separator)

    private fun mediumDateFormat(locale: Locale): DateTimeFormatter = mediumDateFormatter(locale)

    /** `"Mar 6, 2014"` from an RFC3339 timestamp, `null` if absent/unparseable. Shared by
     * [runtimeAndDateLine] and [relativeAddedClause]'s "older than a month" fallback.
     */
    fun shortDate(dateStr: String?, locale: Locale = AppLocale.format): String? =
        dateStr?.let { runCatching { OffsetDateTime.parse(it) }.getOrNull() }?.let { mediumDateFormat(locale).format(it) }

    /** §3 item 7 / §2 item 5's episode-grid-cell/Up-Next-panel meta line: `"{runtime} · {date}"`,
     * dropping whichever half is missing.
     */
    fun runtimeAndDateLine(strings: UiStrings, runtimeTicks: Long?, premiereDate: String?, locale: Locale = AppLocale.format): String? {
        val runtimePart = runtimeTicks?.let { CardFormatting.formatRuntime(strings, it) }
        val datePart = shortDate(premiereDate, locale)
        return join(runtimePart, datePart, THIN_SEPARATOR)
    }

    /** §2 item 2's Episode eyebrow: `"{seriesName} · S{p} E{i}"`, dropping whichever half is
     * missing (reuses [CardFormatting.seasonEpisodeLabel]'s "never S? E?" rule).
     */
    fun episodeEyebrow(strings: UiStrings, seriesName: String?, parentIndexNumber: Int?, indexNumber: Int?): String? {
        val namePart = seriesName?.takeIf { it.isNotBlank() }
        val sePart = CardFormatting.seasonEpisodeLabel(strings, parentIndexNumber, indexNumber)
        return join(namePart, sePart, THIN_SEPARATOR)
    }

    /** §2 item 2's Episode header line as constituent parts -- docs/19 §1.5's [ItemBoundaryLine]
     * needs individual items to drop trailing ones whole.
     */
    fun episodeHeaderItems(strings: UiStrings, productionYear: Int?, runtimeTicks: Long?, versionCount: Int?, officialRating: String?, genres: List<String>): List<String> {
        val yearPart = productionYear?.toString()
        val runtimePart = runtimeTicks?.let { CardFormatting.formatRuntime(strings, it) }
        val ratingPart = officialRating?.takeIf { it.isNotBlank() }
        val genrePart = genres.filter { it.isNotBlank() }.takeIf { it.isNotEmpty() }?.joinToString(", ")
        return listOfNotNull(yearPart, runtimePart, CardFormatting.versionCount(strings, versionCount), ratingPart, genrePart)
    }

    /**
     * §3 item 4's Series header line: `"{yearRange} · {n} seasons · {n} episodes · {rating} ·
     * {genres}"`. Season count from [ItemDetail.childCount], episode count from
     * [ItemDetail.recursiveItemCount] -- both `null` until the fetch resolves, omitting those
     * clauses rather than placeholdering. Genres capped at 2.
     */
    fun seriesHeaderItems(
        strings: UiStrings,
        productionYear: Int?,
        endYear: Int?,
        status: String?,
        seasonCount: Int?,
        episodeCount: Int?,
        officialRating: String?,
        genres: List<String>,
    ): List<String> {
        val yearPart = yearRangeLabel(productionYear, endYear, status)
        val seasonPart = seasonCount?.takeIf { it > 0 }?.let { strings.plural(R.plurals.detail_season_count, it, it) }
        val episodePart = episodeCount?.takeIf { it > 0 }?.let { strings.plural(R.plurals.detail_episode_count, it, it) }
        val ratingPart = officialRating?.takeIf { it.isNotBlank() }
        val genrePart = genres.filter { it.isNotBlank() }.take(2).takeIf { it.isNotEmpty() }?.joinToString(", ")
        return listOfNotNull(yearPart, seasonPart, episodePart, ratingPart, genrePart)
    }

    /**
     * §3 item 6's season-selector summary, `"{SEASON NAME} · {n} EPISODES · {n} WATCHED"`, computed
     * from the loaded episode list, never a server field. [seasonName] is uppercased for this one
     * badge's display register only -- the season chip itself still shows the server's name
     * verbatim. Unjoined: docs/19 §1.5's [ItemBoundaryLine] drops parts end-first as the panel
     * reflow narrows. Never empty, unlike the other `*Items`: always `[name, count, watched]`.
     */
    fun seasonSummaryItems(strings: UiStrings, seasonName: String, episodes: List<Card>): List<String> {
        val watched = episodes.count { it.played }
        return listOf(
            seasonName.uppercaseUi(),
            strings.plural(R.plurals.detail_episode_count_caps, episodes.size, episodes.size),
            strings.get(R.string.detail_watched_count, watched),
        )
    }

    /** §4 item 7's file-size cell: `"7.2 GB"` / `"512 MB"` -- GB at one decimal once >= 1024MB,
     * else whole-number MB. Binary (1024-based) units. `null` for absent/non-positive.
     */
    fun formatFileSize(bytes: Long?, locale: Locale = AppLocale.format): String? {
        val value = bytes?.takeIf { it > 0 } ?: return null
        val megabytes = value / (1024.0 * 1024.0)
        return if (megabytes >= 1024.0) {
            String.format(locale, "%.1f GB", megabytes / 1024.0)
        } else {
            "${megabytes.roundToLong()} MB"
        }
    }

    /**
     * ADDED row's relative clause: `"Today"` / `"Yesterday"` / `"N days ago"` (2-30 days), else
     * the bare [shortDate] once more than a month old. `null` when unparseable. Day boundaries use
     * each timestamp's own UTC-normalized date, not the system zone, keeping this deterministic.
     */
    fun relativeAddedClause(strings: UiStrings, dateCreated: String?, now: Instant = Instant.now(), locale: Locale = AppLocale.format): String? {
        val added = dateCreated?.let { runCatching { OffsetDateTime.parse(it) }.getOrNull() } ?: return null
        val addedDate = added.toLocalDate()
        val today = OffsetDateTime.ofInstant(now, ZoneOffset.UTC).toLocalDate()
        val days = ChronoUnit.DAYS.between(addedDate, today)
        return when {
            days <= 0L -> strings.get(R.string.detail_added_today)
            days == 1L -> strings.get(R.string.detail_added_yesterday)
            days <= 30L -> strings.plural(R.plurals.detail_added_days_ago, days.toInt(), days.toInt())
            else -> mediumDateFormat(locale).format(added)
        }
    }

    /** docs/11 §4 item 3's Movie eyebrow parts, in order: library, `ENDS {endsAt}`, `ADDED {clause}`;
     * a missing part drops out. Only the generated text is uppercased -- [libraryName] stays verbatim.
     */
    fun movieEyebrow(
        strings: UiStrings,
        libraryName: String?,
        endsAt: String?,
        dateCreated: String?,
        now: Instant = Instant.now(),
        locale: Locale = AppLocale.format,
    ): List<EyebrowPart> = listOfNotNull(
        libraryName?.takeIf { it.isNotBlank() }?.let { EyebrowPart(EyebrowKind.LIBRARY, it) },
        endsAt?.let { EyebrowPart(EyebrowKind.STATUS, strings.get(R.string.detail_ends_clause, it.uppercaseUi())) },
        relativeAddedClause(strings, dateCreated, now, locale)
            ?.let { EyebrowPart(EyebrowKind.STATUS, strings.get(R.string.detail_added_clause, it.uppercaseUi())) },
    )

    /** §D.5: past this many seasons, the "SEASONS" label drops so the chip row keeps its one-row
     * layout instead of wrapping. A season-count heuristic, not a measured fit check.
     */
    private const val MANY_SEASONS_LABEL_DROP_THRESHOLD = 10

    fun showSeasonsLabel(seasonCount: Int): Boolean = seasonCount <= MANY_SEASONS_LABEL_DROP_THRESHOLD

    /** §4 item 6's DIRECTOR/WRITER detail-panel rows: server names verbatim, comma-joined; `null`
     * when empty.
     */
    fun peopleLine(names: List<String>): String? =
        names.filter { it.isNotBlank() }.takeIf { it.isNotEmpty() }?.joinToString(", ")

    /** §4 item 6's STUDIO row: the first studio's name plus a "+N more" count -- never the whole
     * list verbatim (the panel's single-line budget can't fit it).
     */
    fun studioSummary(strings: UiStrings, studios: List<String>): String? {
        val clean = studios.filter { it.isNotBlank() }
        if (clean.isEmpty()) return null
        val extra = clean.size - 1
        return if (extra > 0) strings.plural(R.plurals.detail_studio_more, extra, clean.first(), extra) else clean.first()
    }

    /** The credits line's three segments: names verbatim (empty when none) and the studio summary. */
    data class CreditsLines(val directors: List<String>, val writers: List<String>, val studio: String?) {
        val isEmpty: Boolean get() = directors.isEmpty() && writers.isEmpty() && studio == null
    }

    /** docs/23 Rule 3's director / writer / studio segments; empty means the line is absent. */
    fun creditsLines(strings: UiStrings, directors: List<String>?, writers: List<String>?, studios: List<String>?): CreditsLines =
        CreditsLines(
            directors = directors.orEmpty().filter { it.isNotBlank() },
            writers = writers.orEmpty().filter { it.isNotBlank() },
            studio = studioSummary(strings, studios.orEmpty())?.uppercaseUi(),
        )

    /** One people segment's measured widths: its label (with the gap after it) and each name. */
    data class CreditsGroupWidths(val label: Float, val names: List<Float>)

    /** How many names each people segment shows, whether the studio shows, and whether the result
     * [fits] (false only when one name per segment already overflows).
     */
    data class CreditsFit(val directors: Int, val writers: Int, val studio: Boolean, val fits: Boolean = true)

    /**
     * docs/23 Rule 3: whole names only, the rest as a "+N" count. Each people segment keeps its first
     * name; directors then writers take more while the line fits, and the studio shows only in what
     * is left, because the line never grows a second row. [more] is the width of the suffix for N
     * hidden names; an oversized minimum still returns one name each (the row ellipsizes it).
     */
    fun creditsFit(
        directors: CreditsGroupWidths,
        writers: CreditsGroupWidths,
        studio: Float?,
        comma: Float,
        separator: Float,
        more: (Int) -> Float,
        maxWidth: Float,
    ): CreditsFit {
        fun groupWidth(group: CreditsGroupWidths, shown: Int): Float? {
            if (shown == 0) return null
            val hidden = group.names.size - shown
            return group.label + group.names.take(shown).sum() + comma * (shown - 1) + (if (hidden > 0) more(hidden) else 0f)
        }
        fun total(d: Int, w: Int, s: Boolean): Float {
            val parts = listOfNotNull(groupWidth(directors, d), groupWidth(writers, w), studio?.takeIf { s })
            return parts.sum() + separator * (parts.size - 1).coerceAtLeast(0)
        }
        var d = minOf(1, directors.names.size)
        var w = minOf(1, writers.names.size)
        while (d < directors.names.size && total(d + 1, w, false) <= maxWidth) d++
        while (w < writers.names.size && total(d, w + 1, false) <= maxWidth) w++
        val showStudio = studio != null && (d + w == 0 || total(d, w, true) <= maxWidth)
        return CreditsFit(d, w, showStudio, fits = total(d, w, showStudio) <= maxWidth)
    }

    /** A people segment's text: the first [shown] names verbatim, comma-joined, then [more] for the rest. */
    fun creditsNames(names: List<String>, shown: Int, more: (Int) -> String): String {
        val hidden = names.size - shown
        val joined = names.take(shown).joinToString(", ")
        return if (hidden > 0) joined + more(hidden) else joined
    }

    /**
     * The spec capsule's cells: [specStripFields], [extraFields] (the Movie page's file size), then
     * [playabilityField]. Empty before the detail record resolves, so one check serves "no capsule".
     */
    fun specCapsuleFields(strings: UiStrings, detail: ItemDetail?, extraFields: List<SpecField> = emptyList()): List<SpecField> =
        if (detail == null) {
            emptyList()
        } else {
            specStripFields(strings, detail) + extraFields + listOfNotNull(playabilityField(strings, detail.playability, detail.mediaStreams))
        }

    // docs/19 §1.5 panel-open reflow: pure arithmetic backing [ItemBoundaryLine] and DetailScreen's
    // per-frame LazyRow card-window sizing.

    /**
     * The longest prefix (by count) of an items list, joined by a separator of known width, that
     * fits within [maxWidth], never splitting an item's text. Always at least 1 once [itemWidths]
     * is non-empty (the caller ellipsizes that lone item rather than this returning 0); 0 for an
     * empty list. Boundary is inclusive.
     */
    fun fittingItemCount(itemWidths: List<Float>, separatorWidth: Float, maxWidth: Float): Int {
        if (itemWidths.isEmpty()) return 0
        var total = itemWidths[0]
        var count = 1
        for (index in 1 until itemWidths.size) {
            val next = total + separatorWidth + itemWidths[index]
            if (next > maxWidth) break
            total = next
            count++
        }
        return count
    }

    /** How many [cardWidthDp]-wide cards (separated by [gapDp]) fit a [contentWidthDp]-wide row
     * starting [startMarginDp] in. Always at least 1.
     */
    fun wholeCardCount(contentWidthDp: Float, startMarginDp: Float, cardWidthDp: Float, gapDp: Float): Int {
        val available = contentWidthDp - startMarginDp + gapDp
        val perCard = cardWidthDp + gapDp
        return max(1, floor(available / perCard).toInt())
    }
}
