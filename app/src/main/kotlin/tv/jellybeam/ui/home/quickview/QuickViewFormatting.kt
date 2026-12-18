package tv.jellybeam.ui.home.quickview

import java.text.NumberFormat
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.time.temporal.ChronoUnit
import java.util.Locale
import kotlin.math.roundToInt
import tv.jellybeam.R
import tv.jellybeam.i18n.AppLocale
import tv.jellybeam.i18n.UiStrings
import tv.jellybeam.i18n.uppercaseUi
import tv.jellybeam.ui.cards.CardFormatting
import tv.jellybeam.ui.common.groupedCount
import tv.jellybeam.ui.detail.endsAtLabel
import tv.jellybeam.ui.library.endsByMarks
import tv.jellybeam.ui.library.localDate
import uniffi.jellybeam_core.BoardRow
import uniffi.jellybeam_core.Card
import uniffi.jellybeam_core.EpisodeMap
import uniffi.jellybeam_core.Fact
import uniffi.jellybeam_core.LibraryKind
import uniffi.jellybeam_core.LibrarySummary
import uniffi.jellybeam_core.NewCard
import uniffi.jellybeam_core.RowAction
import uniffi.jellybeam_core.RowKind
import uniffi.jellybeam_core.SeasonMap
import uniffi.jellybeam_core.ShuffleKind
import uniffi.jellybeam_core.ShuffleSource
import uniffi.jellybeam_core.ShuffleSourceRef

/**
 * What "now" and the TV's clock conventions are, so every time string is a pure function of this;
 * [timeFormat] words an epoch-millis end time in the TV's own 12 or 24 hour clock.
 */
internal data class QuickViewTime(
    val nowMillis: Long,
    val zone: ZoneId,
    val locale: Locale,
    val dayPattern: String,
    val timeFormat: (Long) -> String,
)

/** The locale's own short-date ("MMMd") pattern from [bestPattern], Android's skeleton resolver; [timeFormat] words clock times. */
internal fun quickViewTime(
    nowMillis: Long,
    zone: ZoneId,
    locale: Locale,
    timeFormat: (Long) -> String,
    bestPattern: (Locale, String) -> String = android.text.format.DateFormat::getBestDateTimePattern,
) = QuickViewTime(nowMillis, zone, locale, bestPattern(locale, "MMMd"), timeFormat)

private const val TICKS_PER_MINUTE = 600_000_000L
private const val ABOUT_STEP_MINUTES = 10L

/** docs/32 §1.4: "more" stays clear of the season label outside the window's last three columns. */
private const val COUNTS_CLEAR_COLUMNS = 3

/** docs/32 §1.4: the core's season window is twelve columns wide. */
private const val SEASON_WINDOW = 12
private const val LAST_DAY_WITH_COUNT = 6L

/** docs/32 §1: the core says what; this words it (docs/25 §3). Every function is pure, so it is JVM-tested. */
internal object QuickViewFormatting {

    /** docs/32 §1.2: "TONIGHT", "YESTERDAY", "{n} DAYS AGO" up to 6, then a short date; calendar days in the TV's zone. */
    fun whenLabel(strings: UiStrings, lastPlayedDate: String?, time: QuickViewTime): String? {
        val day = localDate(lastPlayedDate, time.zone) ?: return null
        val today = Instant.ofEpochMilli(time.nowMillis).atZone(time.zone).toLocalDate()
        val days = ChronoUnit.DAYS.between(day, today)
        val label = when {
            days <= 0L -> strings.get(R.string.quickview_when_tonight)
            days == 1L -> strings.get(R.string.library_readout_yesterday)
            days <= LAST_DAY_WITH_COUNT -> strings.plural(R.plurals.library_readout_days_ago, days.toInt(), days.toInt())
            else -> DateTimeFormatter.ofPattern(time.dayPattern, time.locale).format(day)
        }
        return label.uppercaseUi()
    }

    /** docs/32 §1.3: when the title ends if started now from [positionTicks] (the shared "+1" next-day form); `null` without a runtime. */
    private fun endsAt(time: QuickViewTime, runtimeTicks: Long?, positionTicks: Long = 0): String? =
        endsAtLabel(runtimeTicks, positionTicks, time.nowMillis, time.zone, time.timeFormat)

    /** docs/32 §1.5: "about 2h 50m", rounded to ten minutes. */
    fun about(strings: UiStrings, ticks: Long): String {
        val steps = (ticks + TICKS_PER_MINUTE * ABOUT_STEP_MINUTES / 2) / (TICKS_PER_MINUTE * ABOUT_STEP_MINUTES)
        val minutes = if (ticks > 0) steps.coerceAtLeast(1) * ABOUT_STEP_MINUTES else 0L
        return strings.get(R.string.quickview_about, CardFormatting.formatRuntime(strings, minutes * TICKS_PER_MINUTE))
    }

    /** docs/32 §1.5: one phrase per row, from the core's numbers; a movie's is its [item]'s year and runtime; none without a [fact]. */
    fun factLine(strings: UiStrings, fact: Fact?, item: Card): String? = when (fact) {
        null -> null
        is Fact.LeftInSeason -> {
            val left = fact.left.toInt()
            val remaining = fact.remainingTicks
            if (remaining == null) {
                strings.get(R.string.quickview_fact_left_in_season, left, fact.season)
            } else {
                strings.get(R.string.quickview_fact_left_in_season_about, left, fact.season, about(strings, remaining))
            }
        }
        is Fact.LastOnes -> strings.get(R.string.quickview_fact_last_ones, fact.left.toInt())
        is Fact.LeftWithSkipped ->
            strings.get(R.string.quickview_fact_left_skipped, fact.left.toInt(), fact.season, fact.skipped.toInt())
        Fact.Movie ->
            CardFormatting.detailMetaLine(strings, item.productionYear, item.runtimeTicks?.takeIf { it > 0 })
                ?: strings.get(R.string.quickview_movie)
    }

    /** docs/32 §1.3's button table for [row]'s button [index]; 0 is the primary, and Resume and Restart play [BoardRow.item]. */
    fun buttonLabel(strings: UiStrings, row: BoardRow, index: Int, time: QuickViewTime): String =
        when (val action = row.buttons[index].action) {
            RowAction.Resume -> resumeLabel(strings, row.item, row.kind, time)
            RowAction.FromStart -> {
                val token = CardFormatting.seasonEpisodeLabel(strings, null, row.item.indexNumber)
                when {
                    row.kind == RowKind.MOVIE -> strings.get(R.string.detail_menu_play_from_beginning)
                    token != null -> strings.get(R.string.quickview_btn_restart, token)
                    else -> strings.get(R.string.quickview_btn_restart_bare)
                }
            }
            is RowAction.Play -> playLabel(strings, action.item, action.skipped, index)
            is RowAction.RandomEpisode -> strings.get(R.string.quickview_btn_random)
            is RowAction.Details -> strings.get(if (row.kind == RowKind.MOVIE) R.string.quickview_btn_details else R.string.quickview_btn_all)
        }

    /** docs/32 §1.3: Random episode draws its glyph alone; [buttonLabel] stays its accessible name. */
    fun iconOnly(action: RowAction): Boolean = action is RowAction.RandomEpisode

    /** docs/32 §1.7: Movie night's deadline in epoch ms, the first half-hour mark two hours out, so a feature fits. */
    fun movieNightEndsBy(time: QuickViewTime): Long =
        endsByMarks(Instant.ofEpochMilli(time.nowMillis).atZone(time.zone), leadHours = 2, count = 1).single().toEpochMilli()

    /** docs/32 §1.2: a closed row's second line. */
    fun closedLine(strings: UiStrings, kind: RowKind, item: Card, time: QuickViewTime): String {
        val left = CardFormatting.remainingLabel(strings, item.runtimeTicks, item.positionTicks)
        return when (kind) {
            RowKind.RESUME -> listOfNotNull(
                seLabel(strings, item)?.let { strings.get(R.string.detail_resume_episode, it) }
                    ?: strings.get(R.string.hero_resume),
                left,
            )
            RowKind.NEXT, RowKind.PENDING -> listOf(
                seLabel(strings, item)?.let { strings.get(R.string.quickview_line_next_se, it) }
                    ?: strings.get(R.string.quickview_line_next),
            )
            RowKind.MOVIE -> listOfNotNull(
                strings.get(R.string.hero_resume),
                left,
                endsAt(time, item.runtimeTicks, item.positionTicks)?.let { strings.get(R.string.quickview_ends, it) },
            )
        }.joinToString(SEPARATOR)
    }

    /** docs/32 §1.4: "S7 · E17 OF 24", plus "1 TICK = 7 EPS" when binned and, on the open row, "15 TO WATCH". */
    fun mapLabel(strings: UiStrings, map: EpisodeMap, episodeNumber: Int?, toWatch: Boolean = false): String {
        val token = CardFormatting.seasonEpisodeLabel(strings, null, episodeNumber) ?: EN_DASH
        val base = strings.get(R.string.quickview_map_season, map.season ?: 0, token, map.episodeCount.toInt())
        val tick = map.binSize.toInt().takeIf { it > 1 }?.let { strings.get(R.string.quickview_map_each_tick, it) }
        val left = map.unwatched.toInt().takeIf { toWatch && it > 0 }?.let { strings.get(R.string.quickview_map_to_watch, it) }
        return listOfNotNull(base, tick, left).joinToString(SEPARATOR).uppercaseUi()
    }

    /** docs/32 §1.4: a movie's bar, "43 MIN IN OF 1H 45M". */
    fun movieMapLabel(strings: UiStrings, positionTicks: Long, runtimeTicks: Long?): String {
        val position = CardFormatting.formatRuntime(strings, positionTicks)
        val label = if (runtimeTicks == null) {
            strings.get(R.string.quickview_map_movie_in, position)
        } else {
            strings.get(R.string.quickview_map_movie, position, CardFormatting.formatRuntime(strings, runtimeTicks))
        }
        return label.uppercaseUi()
    }

    /** docs/32 §1.4: the score, "50%"; rounding never claims none or all unless exactly so. */
    fun scorePercent(map: SeasonMap): String =
        percent(sharePercent(map.watchedEpisodes.toInt(), map.totalEpisodes.toInt()), AppLocale.format)

    /** docs/32 §1.4: the score's two small lines, "519 OF 1,034" over "EPISODES". */
    fun scoreEpisodes(strings: UiStrings, map: SeasonMap): String = strings.get(
        R.string.quickview_score_episodes,
        groupedCount(map.watchedEpisodes.toLong()),
        groupedCount(map.totalEpisodes.toLong()),
    ).uppercaseUi()

    /** docs/32 §1.4: "◀ N earlier" on every multi-season show, after season one. */
    fun seasonsEarlier(strings: UiStrings, map: SeasonMap): String? =
        map.earlier.toInt().takeIf { it > 0 && map.columns.isNotEmpty() }?.let { strings.get(R.string.quickview_seasons_earlier, it) }

    /** docs/32 §1.4: "N more ▶", hidden on the last season and in a full window's last three columns, where it would hit the season label. */
    fun seasonsMore(strings: UiStrings, map: SeasonMap): String? {
        val current = map.columns.indexOfFirst { it.current }
        val clear = current >= 0 && (map.columns.size < SEASON_WINDOW || current < map.columns.size - COUNTS_CLEAR_COLUMNS)
        return map.more.toInt().takeIf { it > 0 && clear }?.let { strings.get(R.string.quickview_seasons_more, it) }
    }

    /** docs/32 §1.6: the line under a poster, "2H 29M" or "2 SEASONS". */
    fun newCardMeta(strings: UiStrings, card: NewCard): String {
        val seasons = card.seasons
        return if (seasons != null) {
            strings.plural(R.plurals.detail_season_count, seasons.toInt(), seasons.toInt())
        } else {
            card.item.runtimeTicks?.let { CardFormatting.formatRuntime(strings, it) }.orEmpty()
        }.uppercaseUi()
    }

    /** docs/32 §1.6: the info line under the cards, with when it would end if started now. */
    fun newInfoLine(strings: UiStrings, card: NewCard, time: QuickViewTime): String {
        val seasons = card.seasons
        val parts = if (seasons == null) {
            val runtime = card.item.runtimeTicks
            listOfNotNull(
                strings.get(R.string.quickview_movie),
                runtime?.let { CardFormatting.formatRuntime(strings, it) },
                endsAt(time, runtime)?.let { strings.get(R.string.quickview_ends, it) },
            )
        } else {
            listOfNotNull(
                strings.get(R.string.quickview_info_show),
                strings.plural(R.plurals.detail_season_count, seasons.toInt(), seasons.toInt()),
                card.episodes?.let { strings.plural(R.plurals.detail_episode_count, it.toInt(), it.toInt()) },
                endsAt(time, card.firstRuntimeTicks)?.let { strings.get(R.string.quickview_first_ends, it) },
            )
        }
        return parts.joinToString(SEPARATOR).uppercaseUi()
    }

    /** docs/32 §1.7: the watched bar's caption; `null` for a collections library, which lists names instead. */
    fun libraryWatched(strings: UiStrings, lib: LibrarySummary): String? {
        val locale = AppLocale.format
        return when (lib.kind) {
            LibraryKind.COLLECTIONS -> null
            LibraryKind.SHOWS -> {
                val watchable = lib.watchable.toInt()
                strings.plural(R.plurals.quickview_lib_watched_of, watchable, percent(sharePercent(lib.watched.toInt(), watchable), locale), groupedCount(lib.watchable.toLong(), locale))
            }
            LibraryKind.OTHER -> strings.get(
                R.string.quickview_lib_watched_not,
                groupedCount(lib.watched.toLong(), locale),
                groupedCount((lib.watchable.toLong() - lib.watched.toLong()).coerceAtLeast(0), locale),
            )
        }?.uppercaseUi()
    }

    /**
     * docs/32 §1.7: a collections library's first names, verbatim and whole: as many as [fits] allows, then "…"
     * when any name is left out (device finding D3).
     */
    fun libraryNames(lib: LibrarySummary, fits: (String) -> Boolean): String {
        val names = lib.collectionNames
        val more = lib.total.toInt() > names.size
        for (shown in names.size downTo 1) {
            val head = names.take(shown).joinToString(SEPARATOR)
            val text = if (shown < names.size || more) "$head$SEPARATOR…" else head
            if (fits(text)) return text
        }
        return if (names.isEmpty()) "" else "…"
    }

    /** docs/32 §1.7: "{n} in progress", or with none "{n} unwatched" (designer review S9). */
    fun libraryFact(strings: UiStrings, lib: LibrarySummary): String = if (lib.inProgress > 0u) {
        strings.get(R.string.quickview_lib_in_progress, lib.inProgress.toInt())
    } else {
        val unwatched = (lib.watchable.toLong() - lib.watched.toLong()).coerceAtLeast(0)
        strings.get(R.string.quickview_lib_unwatched, groupedCount(unwatched))
    }

    /** A watched share in whole percent that never claims none or all unless exactly so. */
    private fun sharePercent(watched: Int, total: Int): Int = when {
        watched <= 0 || total <= 0 -> 0
        watched >= total -> 100
        else -> (100.0 * watched / total).roundToInt().coerceIn(1, 99)
    }

    /** A whole percent in the device's locale ("38%"). */
    private fun percent(whole: Int, locale: Locale): String = NumberFormat.getPercentInstance(locale).format(whole / 100.0)

    /** docs/32 §1.8: favourites have no server name, so Kotlin words it; every other name is verbatim. */
    fun sourceName(strings: UiStrings, source: ShuffleSourceRef, name: String): String =
        if (source.kind == ShuffleKind.FAVORITES) strings.get(R.string.drawer_favorites) else name

    fun sourceKind(strings: UiStrings, source: ShuffleSource): String = strings.get(
        when (source.source.kind) {
            ShuffleKind.FAVORITES -> R.string.drawer_favorites
            ShuffleKind.COLLECTION -> R.string.quickview_shuffle_kind_collection
            ShuffleKind.GENRE -> R.string.library_genre
            // A row's Random episode; the chooser never lists one.
            ShuffleKind.SERIES -> R.string.search_group_series
        },
    ).uppercaseUi()

    /** docs/32 §1.8: "4 SHOWS · 3 MOVIES", a zero part dropped. */
    fun sourceCount(strings: UiStrings, source: ShuffleSource): String = listOfNotNull(
        source.seriesCount.toInt().takeIf { it > 0 }?.let { strings.plural(R.plurals.library_summary_shows, it, it) },
        source.movieCount.toInt().takeIf { it > 0 }?.let { strings.plural(R.plurals.library_summary_movies, it, it) },
    ).joinToString(SEPARATOR)

    /** docs/32 §1.1: the saved source after "Shuffle ·", worded as the chooser lists it, from the snapshot only; `null` reads plain "Shuffle". */
    fun shuffleSourceName(strings: UiStrings, last: ShuffleSourceRef?, name: String?): String? =
        last?.let { sourceName(strings, it, name.orEmpty()) }?.ifEmpty { null }

    private fun resumeLabel(strings: UiStrings, item: Card, kind: RowKind, time: QuickViewTime): String {
        val resume = strings.get(R.string.hero_resume)
        if (kind == RowKind.MOVIE) {
            return endsAt(time, item.runtimeTicks, item.positionTicks)?.let { strings.get(R.string.quickview_btn_movie_resume, it) } ?: resume
        }
        val token = CardFormatting.seasonEpisodeLabel(strings, null, item.indexNumber) ?: return resume
        val left = CardFormatting.remainingLabel(strings, item.runtimeTicks, item.positionTicks)
        return if (left == null) {
            strings.get(R.string.detail_resume_episode, token)
        } else {
            strings.get(R.string.quickview_btn_resume_time, token, left)
        }
    }

    private fun playLabel(strings: UiStrings, item: Card, skipped: Boolean, index: Int): String {
        val token = CardFormatting.seasonEpisodeLabel(strings, null, item.indexNumber) ?: return strings.get(R.string.hero_play)
        val runtime = item.runtimeTicks?.let { CardFormatting.formatRuntime(strings, it) }
        return when {
            skipped -> strings.get(R.string.quickview_btn_skipped, token)
            index == 0 && runtime != null -> strings.get(R.string.quickview_btn_play_runtime, token, runtime)
            index == 0 -> strings.get(R.string.quickview_btn_play, token)
            runtime != null -> strings.get(R.string.quickview_btn_episode_runtime, token, runtime)
            else -> token
        }
    }

    private fun seLabel(strings: UiStrings, item: Card): String? =
        CardFormatting.seasonEpisodeLabel(strings, item.parentIndexNumber, item.indexNumber)

    private const val SEPARATOR = " · "
    private const val EN_DASH = "–"
}
