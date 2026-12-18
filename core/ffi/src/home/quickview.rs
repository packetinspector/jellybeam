//! docs/32: QuickView, the Home layout built around shows in progress. Every content decision
//! is made here; Kotlin formats and lays out what this record says (docs/25 §3).

use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Utc};
use media_cache::{
    count_u32, CardRow, EpisodeState, Mirror, NewKind, PlayedSeries, QuickList, RuntimeBand,
    SeasonEpisodeCounts, ShuffleKind, ShuffleSource, ShuffleSourceRef, ViewSummary,
};

use super::blocks;
use crate::error::CoreError;
use crate::object::JellybeamCore;
use crate::settings::Settings;
use crate::types::{Card, ViewSnapshot};

/// docs/32 §1.2: the board's row cap.
pub(crate) const BOARD_CAP: usize = 8;

/// docs/32 §1.2: how deep each of Continue Watching and Next Up is read (3 × [`BOARD_CAP`]),
/// so grouping by show still fills the cap.
const BOARD_FETCH: u32 = 24;

/// docs/32 §1.2: at most this many caught-up names.
const CAUGHT_UP_CAP: usize = 6;

/// docs/32 §1.2: the caught-up window in days, shortened by the Next Up cutoff when set.
const CAUGHT_UP_DAYS: u32 = 30;

/// docs/32 §1.6: cards shown per New group; one more is read to decide the More card.
const NEW_SHOWN: usize = 4;

/// docs/32 §1.4: up to this many episodes get a tick each; beyond it ticks are bins.
const MAX_TICKS: usize = 40;

/// docs/32 §1.7: a collections library lists this many names.
const COLLECTION_NAMES: u32 = 3;

/// docs/32 §1: what QuickView draws, already decided. Every list is capped (docs/25 §4.9).
#[derive(uniffi::Record, Debug, Clone, PartialEq, Default)]
pub struct QuickViewHome {
    /// docs/32 §3: `false` until QuickView's indexes are usable; every list is then empty and
    /// Kotlin draws the skeleton.
    pub ready: bool,
    /// docs/32 §1.2: newest `last_played_date` first, at most [`BOARD_CAP`].
    pub board: Vec<BoardRow>,
    /// docs/32 §1.2: caught-up series names, verbatim, newest first, at most 6.
    pub caught_up: Vec<String>,
    pub new_movies: NewGroup,
    pub new_shows: NewGroup,
    /// docs/32 §1.7: Under 30 min then About an hour, each counting its cards.
    pub chips: Vec<RuntimeChip>,
    /// docs/32 §1.7: a visible movies library holds a movie, so Movie night (All movies) opens.
    pub movie_night: bool,
    /// docs/32 §1.7: visible libraries in server order.
    pub libraries: Vec<LibrarySummary>,
    /// docs/32 §1.8: whether the chooser would list any source; `false` hides Shuffle.
    pub has_shuffle_sources: bool,
    /// docs/32 §1.8: this account's saved source while the chooser would list it.
    pub last_shuffle: Option<ShuffleSourceRef>,
    /// `last_shuffle`'s verbatim name: `Some` exactly when it is, empty for favourites.
    pub last_shuffle_name: Option<String>,
    /// The installed account's key (hashed, never a host name), under which Kotlin saves a pick.
    pub account_key: String,
}

/// docs/32 §1.2: one show or movie in progress.
#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct BoardRow {
    /// Series id, or the movie's id; stable across refreshes (focus memory key).
    pub key: String,
    pub kind: RowKind,
    /// The row's episode (part-played, else Next Up) or the movie; carries the art chain.
    pub item: Card,
    /// Newest `last_played_date` of the series' episodes, or the movie's (RFC 3339 as stored).
    pub last_played_date: Option<String>,
    /// docs/32 §1.3: at most five, the first is primary.
    pub buttons: Vec<RowButton>,
    /// docs/32 §1.4: the score and season window; `None` for a movie or a series with nothing synced.
    pub season_map: Option<SeasonMap>,
    /// docs/32 §1.4: this season's map; one tick for a movie (its position).
    pub map: EpisodeMap,
    /// `None` when nothing is left to play in the row's season: docs/32 §1.5 words no zero.
    pub fact: Option<Fact>,
}

#[derive(uniffi::Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowKind {
    /// A series whose row episode is part-played.
    Resume,
    /// A series whose row episode is its unstarted Next Up.
    Next,
    Movie,
    /// A series whose Next Up episode is already watched here before the server's Next Up moved:
    /// only Random and All episodes; its skipped ticks count from the next unwatched episode.
    Pending,
}

/// docs/32 §1.3: one button and the tick its caret points at.
#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct RowButton {
    pub action: RowAction,
    /// Index into `EpisodeMap::ticks` of the episode this plays; `None` for Random/All episodes.
    pub tick: Option<u32>,
}

#[derive(uniffi::Enum, Debug, Clone, PartialEq)]
pub enum RowAction {
    /// Resume the row's item at its saved position.
    Resume,
    /// Play the row's item from 0: "Restart E{n}" for an episode, "Play from the beginning" for
    /// a movie.
    FromStart,
    /// Play an unstarted episode; `skipped` marks one before the row's episode (§1.3).
    Play { item: Card, skipped: bool },
    /// docs/32 §1.8: a uniformly random non-virtual episode of the series.
    RandomEpisode { series_id: String },
    /// docs/32 §1.3: opens `card`'s Detail page, last on the row: All episodes for a series, Details for a movie.
    Details { card: Card },
}

/// docs/32 §1.4: the score, the season window and the counts of a series row.
#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct SeasonMap {
    /// Non-virtual non-Specials episodes shown watched (`watch_grace`), never `play_count`.
    pub watched_episodes: u32,
    pub total_episodes: u32,
    /// At most twelve seasons, one behind the row's then ahead; empty for a single season.
    pub columns: Vec<SeasonSegment>,
    /// The show's most episodes in one season: a full-height column, so heights hold as the window slides.
    pub longest_season: u32,
    /// Seasons before and after the row's, whatever the window shows.
    pub earlier: u32,
    pub more: u32,
}

/// docs/32 §1.4: one season's column in the season window.
#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct SeasonSegment {
    /// The season's number; 0 when the server sent none.
    pub number: i32,
    pub episodes: u32,
    pub played: u32,
    /// The row's season, ringed in the accent.
    pub current: bool,
}

/// docs/32 §1.4: this season's ticks, already binned.
#[derive(uniffi::Record, Debug, Clone, PartialEq, Default)]
pub struct EpisodeMap {
    /// The season number; `None` for a movie.
    pub season: Option<i32>,
    /// Non-virtual episodes in the season (the label's "OF {count}").
    pub episode_count: u32,
    /// Episodes per tick: 1 up to 40 episodes, else `ceil(n / 40)`.
    pub bin_size: u32,
    /// docs/32 §1.5: non-virtual episodes of the season not shown watched, skipped ones included.
    pub unwatched: u32,
    pub ticks: Vec<Tick>,
}

/// docs/32 §1.4: one tick (an episode or a bin of them).
#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct Tick {
    /// Share of the tick's episodes played, 0.0..=1.0.
    pub played: f32,
    /// A part-played episode's (or movie's) progress, 0.0..=1.0, drawn in the accent.
    pub progress: Option<f32>,
    /// Holds a skipped episode and isn't fully played: drawn outlined.
    pub hollow: bool,
}

/// docs/32 §1.5: what the fact line says, as data; Kotlin words it.
#[derive(uniffi::Enum, Debug, Clone, PartialEq)]
pub enum Fact {
    /// "8 to watch in season 7 · about 2h 50m"; `left` is [`EpisodeMap::unwatched`],
    /// `remaining_ticks` their time left, `None` when any runtime is unknown.
    LeftInSeason {
        left: u32,
        season: i32,
        remaining_ticks: Option<i64>,
    },
    /// "4 left · then the show is over".
    LastOnes { left: u32 },
    /// "19 to watch in season 5, 3 of them skipped".
    LeftWithSkipped {
        left: u32,
        season: i32,
        skipped: u32,
    },
    /// "{year} · {runtime}", from the row's item.
    Movie,
}

/// docs/32 §1.6: one group of New on your server.
#[derive(uniffi::Record, Debug, Clone, PartialEq, Default)]
pub struct NewGroup {
    /// At most four, newest first.
    pub cards: Vec<NewCard>,
    /// Whether more exist than `cards` (the More card shows).
    pub more: bool,
}

#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct NewCard {
    pub item: Card,
    /// A series' non-Specials season count; `None` for a movie.
    pub seasons: Option<u32>,
    /// A series' non-virtual episode count; `None` for a movie.
    pub episodes: Option<u32>,
    /// A series' first episode's runtime, for "E1 ENDS {time}"; a movie uses `item.runtime_ticks`.
    pub first_runtime_ticks: Option<i64>,
}

#[uniffi::remote(Enum)]
pub enum NewKind {
    Movies,
    Shows,
}

#[uniffi::remote(Enum)]
pub enum RuntimeBand {
    Under30,
    AboutAnHour,
}

#[uniffi::remote(Enum)]
pub enum QuickList {
    All { kind: NewKind },
    Band { band: RuntimeBand },
}

#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct RuntimeChip {
    pub band: RuntimeBand,
    pub count: u32,
}

#[derive(uniffi::Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum LibraryKind {
    Shows,
    Collections,
    Other,
}

/// docs/32 §1.7: one ledger row.
#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct LibrarySummary {
    /// The library as the side menu opens it; its name is verbatim.
    pub view: ViewSnapshot,
    pub kind: LibraryKind,
    /// Movies, series (Shows), collections, or items.
    pub total: u32,
    /// Shows: non-virtual episodes; others: equal to `total`.
    pub watchable: u32,
    /// Watched among `watchable`.
    pub watched: u32,
    pub in_progress: u32,
    /// A collections library's first names, verbatim; empty otherwise.
    pub collection_names: Vec<String>,
}

#[uniffi::remote(Enum)]
pub enum ShuffleKind {
    Favorites,
    Collection,
    Genre,
    Series,
}

#[uniffi::remote(Record)]
pub struct ShuffleSourceRef {
    pub kind: ShuffleKind,
    pub id: String,
}

#[uniffi::remote(Record)]
pub struct ShuffleSource {
    pub source: ShuffleSourceRef,
    pub name: String,
    pub series_count: u32,
    pub movie_count: u32,
}

/// docs/32 §1.8: one account's saved Shuffle source.
#[derive(uniffi::Record, serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct SavedShuffleSource {
    pub account_key: String,
    pub source: ShuffleSourceRef,
}

/// docs/25 §4.7: QuickView's own settings.
#[derive(
    uniffi::Record, serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq, Default,
)]
pub struct QuickViewSettings {
    /// docs/32 §1.8: the saved Shuffle source per account; Kotlin upserts its account's entry.
    #[serde(default)]
    pub shuffle_sources: Vec<SavedShuffleSource>,
}

impl QuickViewSettings {
    /// The source saved for `account_key`; `None` when that account never picked one.
    fn source_for(&self, account_key: &str) -> Option<&ShuffleSourceRef> {
        self.shuffle_sources
            .iter()
            .find(|saved| saved.account_key == account_key)
            .map(|saved| &saved.source)
    }
}

/// docs/32 §3: builds QuickView from the mirror alone, synchronously (docs/25 §4.9). `now` is the
/// one clock read, taken by the export; `account_key` names the installed account.
pub(super) fn build(
    mirror: &Mirror,
    settings: &Settings,
    account_key: &str,
    now: DateTime<Utc>,
) -> QuickViewHome {
    let account_key = account_key.to_string();
    if !mirror.request_quickview_indexes(now) {
        return QuickViewHome {
            account_key,
            ..QuickViewHome::default()
        };
    }
    let hidden = &settings.hidden_library_ids;
    // docs/32 §1.6/§1.7: a playlists view holds lists, not titles to watch.
    let views = blocks::visible_views(mirror, hidden, &["music", "playlists"]);
    // docs/32 §1.2, table v4: a watched Next Up episode is a Next row only while rewatching.
    let watched_next_up = if settings.next_up_rewatching {
        RowKind::Next
    } else {
        RowKind::Pending
    };
    let candidates = board_candidates(mirror, hidden);
    // docs/32 §3: caught up is minus board series, decided before the cap.
    let mut not_caught_up = mirror.next_up_series_ids();
    not_caught_up.extend(candidates.iter().map(|c| c.key.clone()));
    // docs/32 §1.8, table v3: the saved source shows only while the chooser would list it.
    let (last_shuffle, last_shuffle_name) = settings
        .quickview
        .source_for(&account_key)
        .and_then(|source| Some((source.clone(), mirror.listed_set_name(source, hidden)?)))
        .unzip();
    QuickViewHome {
        ready: true,
        board: board(mirror, candidates, watched_next_up),
        caught_up: mirror
            .caught_up_series(
                caught_up_cutoff(now, settings.next_up_cutoff_days),
                |s| caught_up_candidate(s, &not_caught_up, hidden),
                CAUGHT_UP_CAP,
            )
            .into_iter()
            .filter_map(|s| s.series_name)
            .collect(),
        new_movies: new_group(mirror, NewKind::Movies, hidden),
        new_shows: new_group(mirror, NewKind::Shows, hidden),
        chips: [RuntimeBand::Under30, RuntimeBand::AboutAnHour]
            .into_iter()
            .map(|band| RuntimeChip {
                band,
                count: mirror.quick_list_count(QuickList::Band { band }, hidden),
            })
            .collect(),
        movie_night: mirror.has_quick_list(
            QuickList::All {
                kind: NewKind::Movies,
            },
            hidden,
        ),
        libraries: views.into_iter().map(|v| library(mirror, v)).collect(),
        has_shuffle_sources: last_shuffle.is_some() || mirror.has_series_sets(hidden),
        last_shuffle,
        last_shuffle_name,
        account_key,
    }
}

/// QuickView's cards never carry the play count or the date added: docs/32 reads neither.
fn scrub(card: Card) -> Card {
    Card {
        play_count: 0,
        date_created: None,
        ..card
    }
}

fn card(row: CardRow) -> Card {
    scrub(Card::list_cell(row))
}

fn in_hidden(library: Option<&String>, hidden: &[String]) -> bool {
    library.is_some_and(|l| hidden.contains(l))
}

/// Which list supplied a board candidate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Source {
    /// Continue Watching.
    Resume,
    /// The mirrored Next Up list.
    NextUp,
    /// A series watched here since the last Next Up write (table v4).
    Watched,
}

/// A board row before its details: the row's item and the list that supplied it.
#[derive(Debug, Clone, PartialEq)]
struct Candidate {
    key: String,
    item: Card,
    source: Source,
}

/// docs/32 §1.2: one candidate per show (its Continue Watching episode, else its Next Up one,
/// else its episode watched since the last Next Up write) and per movie in Continue Watching;
/// other types, unattached episodes and hidden libraries are left out.
fn group_board(
    resume: Vec<Card>,
    next_up: Vec<Card>,
    watched: Vec<Card>,
    hidden: &[String],
) -> Vec<Candidate> {
    let mut rows: Vec<Candidate> = Vec::new();
    let tagged = resume
        .into_iter()
        .map(|c| (c, Source::Resume))
        .chain(next_up.into_iter().map(|c| (c, Source::NextUp)))
        .chain(watched.into_iter().map(|c| (c, Source::Watched)));
    for (item, source) in tagged {
        if in_hidden(item.library_id.as_ref(), hidden) {
            continue;
        }
        let key = match (item.item_type.as_str(), &item.series_id) {
            ("Movie", _) if source == Source::Resume => item.id.clone(),
            ("Episode", Some(series_id)) => series_id.clone(),
            _ => continue,
        };
        if rows.iter().all(|r| r.key != key) {
            rows.push(Candidate { key, item, source });
        }
    }
    rows
}

/// docs/32 §1.2: newest play first (an unknown date last, ties in candidate order), capped.
fn order_board<T>(mut rows: Vec<(T, Option<DateTime<Utc>>)>) -> Vec<T> {
    rows.sort_by_key(|row| std::cmp::Reverse(row.1));
    rows.into_iter()
        .take(BOARD_CAP)
        .map(|(row, _)| row)
        .collect()
}

/// docs/32 §1.2, tables v3/v4: a series row resumes a part-played episode, waits as Pending on
/// an episode watched here since the last Next Up write, and on a watched Next Up episode is
/// `watched_next_up` (Next while rewatching, else Pending); otherwise it plays its Next Up.
fn row_kind(candidate: &Candidate, watched_next_up: RowKind) -> RowKind {
    let item = &candidate.item;
    if item.item_type == "Movie" {
        RowKind::Movie
    } else if candidate.source == Source::Resume || (!item.played && item.position_ticks > 0) {
        RowKind::Resume
    } else if candidate.source == Source::Watched {
        RowKind::Pending
    } else if item.played {
        watched_next_up
    } else {
        RowKind::Next
    }
}

fn board_candidates(mirror: &Mirror, hidden: &[String]) -> Vec<Candidate> {
    let resume = blocks::resume(mirror, BOARD_FETCH);
    let next_up = blocks::next_up(mirror, &resume, BOARD_FETCH);
    let watched = mirror
        .watched_since_next_up_write(BOARD_FETCH as usize)
        .into_iter()
        .map(Card::list_cell)
        .collect();
    group_board(resume, next_up, watched, hidden)
}

fn board(mirror: &Mirror, candidates: Vec<Candidate>, watched_next_up: RowKind) -> Vec<BoardRow> {
    let series_ids: Vec<String> = candidates
        .iter()
        .filter(|c| c.item.item_type == "Episode")
        .map(|c| c.key.clone())
        .collect();
    let facts = mirror.series_facts(&series_ids);
    let last_played = |c: &Candidate| match facts.get(&c.key) {
        Some(f) if c.item.item_type == "Episode" => f.last_played_date.clone(),
        _ => c.item.last_played_date.clone(),
    };
    let ordered = order_board(
        candidates
            .into_iter()
            .map(|c| {
                let at = last_played(&c)
                    .as_deref()
                    .and_then(media_cache::parse_rfc3339);
                (c, at)
            })
            .collect(),
    );
    let shown: Vec<String> = ordered
        .iter()
        .filter(|c| c.item.item_type == "Episode")
        .map(|c| c.key.clone())
        .collect();
    let mut series_cards: HashMap<String, Card> = mirror
        .cards_by_ids(&shown)
        .into_iter()
        .map(|row| (row.id.clone(), card(row)))
        .collect();
    ordered
        .into_iter()
        .map(|c| {
            let kind = row_kind(&c, watched_next_up);
            let date = last_played(&c);
            if kind == RowKind::Movie {
                return movie_row(scrub(c.item), date);
            }
            let item = scrub(c.item);
            let episodes = item
                .parent_index_number
                .map_or_else(Vec::new, |season| mirror.season_states(&c.key, season));
            let context = SeriesContext {
                series: series_cards.remove(&c.key),
                ended: facts
                    .get(&c.key)
                    .is_some_and(|f| f.status.as_deref() == Some("Ended")),
                episodes,
                seasons: mirror.season_episode_counts(&c.key).unwrap_or_default(),
            };
            series_row(c.key, item, kind, date, context, |ids| {
                mirror.cards_by_ids(ids).into_iter().map(card).collect()
            })
        })
        .collect()
}

/// What a series row reads beyond its episode.
struct SeriesContext {
    /// The series' own card; `None` when the mirror lacks it (no Random or All episodes).
    series: Option<Card>,
    /// `series_status` is "Ended".
    ended: bool,
    /// The row's season in episode order, virtual episodes included.
    episodes: Vec<EpisodeState>,
    seasons: Vec<SeasonEpisodeCounts>,
}

/// docs/32 §1.4: a card as its season map reads it.
fn episode_state(card: &Card) -> EpisodeState {
    EpisodeState {
        id: card.id.clone(),
        is_virtual: card.is_virtual,
        played: card.played,
        position_ticks: card.position_ticks,
        runtime_ticks: card.runtime_ticks,
    }
}

/// The progress share of a part-played item whose runtime is known.
#[allow(clippy::cast_precision_loss)]
fn progress(position_ticks: i64, runtime_ticks: Option<i64>) -> Option<f32> {
    let runtime = runtime_ticks.filter(|&rt| rt > 0)?;
    (position_ticks > 0).then(|| (position_ticks as f64 / runtime as f64) as f32)
}

/// Runtime left; `None` when the runtime is unknown.
fn remaining(episode: &EpisodeState) -> Option<i64> {
    let runtime = episode.runtime_ticks.filter(|&rt| rt > 0)?;
    Some((runtime - episode.position_ticks).max(0))
}

fn not_started(episode: &EpisodeState) -> bool {
    !episode.played && episode.position_ticks == 0
}

/// docs/32 §1.4: one tick per episode up to 40, else bins of `ceil(n / 40)`.
fn bin_size(episodes: usize) -> usize {
    if episodes <= MAX_TICKS {
        1
    } else {
        episodes.div_ceil(MAX_TICKS)
    }
}

/// docs/32 §1.4: `playable`'s ticks; `skipped[i]` marks a skipped episode.
#[allow(clippy::cast_precision_loss)]
fn episode_map(playable: &[&EpisodeState], skipped: &[bool], season: Option<i32>) -> EpisodeMap {
    let bin = bin_size(playable.len());
    let ticks = playable
        .chunks(bin)
        .zip(skipped.chunks(bin))
        .map(|(episodes, skipped)| {
            let played =
                episodes.iter().filter(|e| e.played).count() as f32 / episodes.len() as f32;
            Tick {
                played,
                progress: episodes
                    .iter()
                    .find_map(|e| progress(e.position_ticks, e.runtime_ticks)),
                hollow: skipped.contains(&true),
            }
        })
        .collect();
    EpisodeMap {
        season,
        episode_count: count_u32(playable.len()),
        bin_size: count_u32(bin),
        unwatched: count_u32(playable.iter().filter(|e| !e.played).count()),
        ticks,
    }
}

/// Non-Specials seasons in season order, one per number.
fn real_seasons(seasons: &[SeasonEpisodeCounts]) -> Vec<&SeasonEpisodeCounts> {
    let mut real: Vec<&SeasonEpisodeCounts> = seasons
        .iter()
        .filter(|s| s.index_number != Some(0))
        .collect();
    real.sort_by_key(|s| (s.index_number.is_none(), s.index_number));
    real.dedup_by_key(|s| s.index_number);
    real
}

/// [`real_seasons`] holding at least one non-virtual episode.
fn watchable_seasons(seasons: &[SeasonEpisodeCounts]) -> Vec<&SeasonEpisodeCounts> {
    real_seasons(seasons)
        .into_iter()
        .filter(|s| s.non_virtual > 0)
        .collect()
}

/// docs/32 §1.4: the season window holds twelve seasons.
const SEASON_WINDOW: usize = 12;

/// docs/32 §1.4: the window over `len` seasons for the one at `current`: one behind, then ahead,
/// sliding back near the end so every slot is a real season.
fn season_window(len: usize, current: usize) -> std::ops::Range<usize> {
    let end = (current.saturating_sub(1) + SEASON_WINDOW).min(len);
    end.saturating_sub(SEASON_WINDOW)..end
}

/// docs/32 §1.4: the score over every watchable non-Specials season, and the window and counts
/// when the row's season is one of more than one; `None` when no episode is synced.
fn season_map(seasons: &[SeasonEpisodeCounts], current: Option<i32>) -> Option<SeasonMap> {
    let real = watchable_seasons(seasons);
    let total: i64 = real.iter().map(|s| s.non_virtual).sum();
    if total == 0 {
        return None;
    }
    let at = real
        .iter()
        .position(|s| current.is_some() && s.index_number == current)
        .filter(|_| real.len() > 1);
    let columns = at.map_or_else(Vec::new, |c| {
        real[season_window(real.len(), c)]
            .iter()
            .map(|s| SeasonSegment {
                number: s.index_number.unwrap_or_default(),
                episodes: count_u32(s.non_virtual),
                played: count_u32(s.watched),
                current: s.index_number == current,
            })
            .collect()
    });
    Some(SeasonMap {
        watched_episodes: count_u32(real.iter().map(|s| s.watched).sum::<i64>()),
        total_episodes: count_u32(total),
        columns,
        longest_season: count_u32(real.iter().map(|s| s.non_virtual).max().unwrap_or(0)),
        earlier: at.map_or(0, count_u32),
        more: at.map_or(0, |c| count_u32(real.len() - 1 - c)),
    })
}

/// docs/32 §1.5: the show ends with this season only when the series is Ended, this is its last
/// non-Specials season in the mirror, and the season holds no virtual episode.
fn provably_complete(context: &SeriesContext, season: Option<i32>) -> bool {
    let last = real_seasons(&context.seasons)
        .iter()
        .filter_map(|s| s.index_number)
        .max();
    context.ended
        && season.is_some()
        && last == season
        && context.episodes.iter().all(|e| !e.is_virtual)
}

/// docs/32 §1.3: Resume and Restart (Play from the beginning), both pointing at `tick`.
fn resume_buttons(tick: Option<u32>) -> impl Iterator<Item = RowButton> {
    [RowAction::Resume, RowAction::FromStart]
        .into_iter()
        .map(move |action| RowButton { action, tick })
}

/// docs/32 §1.3-§1.5: a series row from its episode, kind and season; `cards` reads the cards
/// of the at most two other episodes its buttons play, in the order asked.
fn series_row(
    key: String,
    item: Card,
    kind: RowKind,
    last_played_date: Option<String>,
    context: SeriesContext,
    cards: impl FnOnce(&[String]) -> Vec<Card>,
) -> BoardRow {
    let season = item.parent_index_number;
    let own = episode_state(&item);
    let mut playable: Vec<&EpisodeState> =
        context.episodes.iter().filter(|e| !e.is_virtual).collect();
    let row = match playable.iter().position(|e| e.id == item.id) {
        Some(row) => row,
        None => {
            playable = vec![&own];
            0
        }
    };
    // Pending counts from the next unwatched episode, since its own is already watched.
    let anchor = if kind == RowKind::Pending {
        (row + 1..playable.len())
            .find(|&i| !playable[i].played)
            .unwrap_or(playable.len())
    } else {
        row
    };
    let skipped: Vec<bool> = playable
        .iter()
        .enumerate()
        .map(|(i, e)| i < anchor && not_started(e))
        .collect();
    let skipped_count = skipped.iter().filter(|s| **s).count();
    let complete = provably_complete(&context, season);
    let map = episode_map(&playable, &skipped, season);
    let bin = bin_size(playable.len());
    let tick_of = |id: &str| {
        playable
            .iter()
            .position(|e| e.id == id)
            .map(|i| count_u32(i / bin))
    };
    let play = |item: &Card, skipped: bool| RowButton {
        tick: tick_of(&item.id),
        action: RowAction::Play {
            item: item.clone(),
            skipped,
        },
    };
    // E{n+1}: the season's very next episode, when it is real and unstarted.
    let next_episode = context
        .episodes
        .iter()
        .position(|e| e.id == item.id)
        .and_then(|i| context.episodes.get(i + 1))
        .filter(|e| !e.is_virtual && not_started(e))
        .map(|e| e.id.clone());
    // A Next row's first two skipped episodes replace E{n+1}.
    let (follow, follow_skipped): (Vec<String>, bool) = match kind {
        RowKind::Next if skipped_count > 0 => {
            let first = playable.iter().zip(&skipped).filter(|(_, s)| **s).take(2);
            (first.map(|(e, _)| e.id.clone()).collect(), true)
        }
        RowKind::Resume | RowKind::Next => (next_episode.into_iter().collect(), false),
        RowKind::Pending | RowKind::Movie => (Vec::new(), false),
    };
    let follow = cards(&follow).into_iter().map(|e| play(&e, follow_skipped));
    let mut buttons: Vec<RowButton> = match kind {
        RowKind::Resume => resume_buttons(tick_of(&item.id)).chain(follow).collect(),
        RowKind::Next => std::iter::once(play(&item, false)).chain(follow).collect(),
        RowKind::Pending | RowKind::Movie => Vec::new(),
    };
    if let Some(series) = context.series {
        // docs/32 §1.3: Random for a favourite or a show of several watchable seasons.
        if series.is_favorite || watchable_seasons(&context.seasons).len() > 1 {
            buttons.push(RowButton {
                action: RowAction::RandomEpisode {
                    series_id: key.clone(),
                },
                tick: None,
            });
        }
        buttons.push(RowButton {
            action: RowAction::Details { card: series },
            tick: None,
        });
    }
    let left = map.unwatched;
    let season_number = season.unwrap_or_default();
    let fact = (left > 0).then(|| {
        if skipped_count > 0 {
            Fact::LeftWithSkipped {
                left,
                season: season_number,
                skipped: count_u32(skipped_count),
            }
        } else if complete {
            Fact::LastOnes { left }
        } else {
            Fact::LeftInSeason {
                left,
                season: season_number,
                remaining_ticks: playable
                    .iter()
                    .filter(|e| !e.played)
                    .map(|e| remaining(e))
                    .sum::<Option<i64>>(),
            }
        }
    });
    BoardRow {
        key,
        kind,
        season_map: season_map(&context.seasons, season),
        item,
        last_played_date,
        buttons,
        map,
        fact,
    }
}

/// docs/32 §1.3/§1.4: a movie row: Resume and Play from the beginning, one tick for its position.
fn movie_row(item: Card, last_played_date: Option<String>) -> BoardRow {
    let details = RowButton {
        action: RowAction::Details { card: item.clone() },
        tick: None,
    };
    let buttons = resume_buttons(Some(0)).chain([details]).collect();
    BoardRow {
        key: item.id.clone(),
        kind: RowKind::Movie,
        last_played_date,
        buttons,
        season_map: None,
        map: EpisodeMap {
            season: None,
            episode_count: 1,
            bin_size: 1,
            unwatched: 0,
            ticks: vec![Tick {
                played: 0.0,
                progress: progress(item.position_ticks, item.runtime_ticks),
                hollow: false,
            }],
        },
        fact: Some(Fact::Movie),
        item,
    }
}

/// docs/32 §1.2, table v2: the caught-up window opens 30 days back, or the Next Up cutoff's
/// days when shorter.
fn caught_up_cutoff(now: DateTime<Utc>, next_up_cutoff_days: Option<u32>) -> DateTime<Utc> {
    let days = next_up_cutoff_days.map_or(CAUGHT_UP_DAYS, |d| d.min(CAUGHT_UP_DAYS));
    now - chrono::Duration::days(i64::from(days))
}

/// docs/32 §1.2, table v2: a series watched in the window may be named caught up when it has a
/// name, sits outside hidden libraries and is not in `not_caught_up` (Next Up's and the board's
/// series); the mirror checks that nothing is in progress.
fn caught_up_candidate(
    series: &PlayedSeries,
    not_caught_up: &HashSet<String>,
    hidden: &[String],
) -> bool {
    series.series_name.is_some()
        && !in_hidden(series.library_id.as_ref(), hidden)
        && !not_caught_up.contains(&series.series_id)
}

/// docs/32 §1.6: four cards newest first; a fifth decides the More card.
fn new_group(mirror: &Mirror, kind: NewKind, hidden: &[String]) -> NewGroup {
    let rows = mirror.new_items(kind, hidden, count_u32(NEW_SHOWN + 1));
    NewGroup {
        more: rows.len() > NEW_SHOWN,
        cards: rows
            .into_iter()
            .take(NEW_SHOWN)
            .map(|row| new_card(mirror, kind, row))
            .collect(),
    }
}

fn new_card(mirror: &Mirror, kind: NewKind, row: CardRow) -> NewCard {
    if kind == NewKind::Movies {
        return NewCard {
            item: card(row),
            seasons: None,
            episodes: None,
            first_runtime_ticks: None,
        };
    }
    let outline = series_outline(&mirror.season_episode_counts(&row.id).unwrap_or_default());
    let first_runtime_ticks = outline.first_season.and_then(|season| {
        mirror
            .season_states(&row.id, season)
            .into_iter()
            .find(|e| !e.is_virtual)
            .and_then(|e| e.runtime_ticks)
    });
    NewCard {
        item: card(row),
        seasons: Some(outline.seasons),
        episodes: Some(outline.episodes),
        first_runtime_ticks,
    }
}

/// docs/32 §1.6: a show's size as its card states it.
#[derive(Debug, PartialEq, Eq)]
struct SeriesOutline {
    /// Non-Specials seasons holding a real episode.
    seasons: u32,
    /// Their non-virtual episodes.
    episodes: u32,
    /// The first of them, whose first episode "E1 ENDS" times.
    first_season: Option<i32>,
}

fn series_outline(seasons: &[SeasonEpisodeCounts]) -> SeriesOutline {
    let real = watchable_seasons(seasons);
    SeriesOutline {
        seasons: count_u32(real.len()),
        episodes: count_u32(real.iter().map(|s| s.non_virtual).sum::<i64>()),
        first_season: real.iter().find_map(|s| s.index_number),
    }
}

fn library_kind(collection_type: &str) -> LibraryKind {
    match collection_type {
        "tvshows" => LibraryKind::Shows,
        "boxsets" => LibraryKind::Collections,
        _ => LibraryKind::Other,
    }
}

/// docs/32 §1.7: one ledger row.
fn library(mirror: &Mirror, view: ViewSummary) -> LibrarySummary {
    let kind = library_kind(&view.collection_type);
    let counts = mirror.library_counts(&view.id, &view.collection_type);
    let collection_names = if kind == LibraryKind::Collections {
        mirror.collection_names(&view.id, COLLECTION_NAMES)
    } else {
        Vec::new()
    };
    LibrarySummary {
        view: ViewSnapshot::from(view),
        kind,
        total: counts.total,
        watchable: counts.watchable,
        watched: counts.watched,
        in_progress: counts.in_progress,
        collection_names,
    }
}

/// A uniform index below `len` from one 64-bit draw (multiply-shift); `None` for nothing.
fn draw_index(draw: u64, len: usize) -> Option<usize> {
    let len = u128::try_from(len).ok().filter(|&l| l > 0)?;
    usize::try_from((u128::from(draw) * len) >> 64).ok()
}

/// docs/32 §1.8: one pick of Shuffle or a row's Random episode: the item to play, and whether
/// it starts at 0 (a movie) rather than at its saved position (an episode).
#[derive(uniffi::Record, Debug, Clone, PartialEq, Eq)]
pub struct ShufflePick {
    pub item_id: String,
    pub start_from_beginning: bool,
}

/// docs/32 §1.8: one slot uniformly from `titles` (`(id, is_movie)`), both draws from `seed`: a
/// movie is the pick itself, a series yields one of its episodes uniformly; `None` when there
/// is no slot or the drawn series has no episode.
fn pick(
    seed: u64,
    titles: &[(String, bool)],
    episodes_of: impl FnOnce(&str) -> Vec<String>,
) -> Option<ShufflePick> {
    let (chosen, is_movie) = titles.get(draw_index(
        jellyfin_core::splitmix64(seed, 1),
        titles.len(),
    )?)?;
    if *is_movie {
        return Some(ShufflePick {
            item_id: chosen.clone(),
            start_from_beginning: true,
        });
    }
    let episodes = episodes_of(chosen);
    let index = draw_index(jellyfin_core::splitmix64(seed, 2), episodes.len())?;
    episodes.into_iter().nth(index).map(|item_id| ShufflePick {
        item_id,
        start_from_beginning: false,
    })
}

#[uniffi::export]
impl JellybeamCore {
    /// docs/32 §1.8: the chooser's sources, read once when it opens: favourites, collections, then
    /// genres, each by name with its series and movie counts. Empty before the mirror opens.
    pub fn quickview_shuffle_sources(&self) -> Vec<ShuffleSource> {
        let (mirror, settings, _) = self.home_inputs();
        mirror.map_or_else(Vec::new, |m| m.series_sets(&settings.hidden_library_ids))
    }

    /// docs/32 §1.8: a random pick of `source` (a chooser source, or one series for a row's
    /// Random episode), uniform over its series and movies first; `None` when nothing is
    /// pickable or the source is gone. Saves nothing: Kotlin stores the source through
    /// `SettingsStore`, the settings' single writer.
    pub fn quickview_pick(
        &self,
        source: ShuffleSourceRef,
    ) -> Result<Option<ShufflePick>, CoreError> {
        let (mirror, settings, _) = self.home_inputs();
        let mirror = mirror.ok_or(CoreError::MirrorNotOpen)?;
        let titles = mirror.titles_in_set(&source, &settings.hidden_library_ids);
        Ok(pick(jellyfin_core::random_u64(), &titles, |id| {
            mirror.playable_episode_ids(id)
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: i64 = media_cache::watch_grace::TICKS_PER_MINUTE;

    fn episode(series: &str, season: i32, index: i32) -> Card {
        Card {
            item_type: "Episode".to_string(),
            series_id: Some(series.to_string()),
            parent_index_number: Some(season),
            index_number: Some(index),
            runtime_ticks: Some(40 * MIN),
            ..Card::sample(&format!("{series}-s{season}e{index}"), "Episode")
        }
    }

    fn played(card: Card) -> Card {
        Card {
            played: true,
            ..card
        }
    }

    fn at_minute(card: Card, minute: i64) -> Card {
        Card {
            position_ticks: minute * MIN,
            ..card
        }
    }

    fn virtual_(card: Card) -> Card {
        Card {
            is_virtual: true,
            ..card
        }
    }

    fn series_card(id: &str, favourite: bool) -> Card {
        Card {
            is_favorite: favourite,
            ..Card::sample(id, "Series")
        }
    }

    fn movie(id: &str) -> Card {
        Card {
            runtime_ticks: Some(100 * MIN),
            position_ticks: 40 * MIN,
            ..Card::sample(id, "Movie")
        }
    }

    fn season(index: i32, non_virtual: i64, watched: i64) -> SeasonEpisodeCounts {
        SeasonEpisodeCounts {
            season_id: format!("season-{index}"),
            index_number: Some(index),
            total: non_virtual,
            non_virtual,
            watched,
        }
    }

    /// A season of `n` episodes of "show", season 1; `f` shapes each one by its number.
    fn season_of(n: i32, f: impl Fn(i32, Card) -> Card) -> Vec<Card> {
        (1..=n).map(|i| f(i, episode("show", 1, i))).collect()
    }

    /// A [`SeriesContext`] whose season is still cards, so a row's buttons can read theirs.
    struct Fixture {
        series: Option<Card>,
        ended: bool,
        episodes: Vec<Card>,
        seasons: Vec<SeasonEpisodeCounts>,
    }

    fn context(episodes: Vec<Card>) -> Fixture {
        Fixture {
            series: Some(series_card("show", false)),
            ended: false,
            episodes,
            seasons: vec![season(1, 10, 0)],
        }
    }

    fn row(kind: RowKind, item_index: i32, fixture: Fixture) -> BoardRow {
        row_reading(kind, item_index, fixture, &mut Vec::new())
    }

    /// [`row`], recording the ids whose cards it read.
    fn row_reading(
        kind: RowKind,
        item_index: i32,
        fixture: Fixture,
        asked: &mut Vec<String>,
    ) -> BoardRow {
        let item = fixture
            .episodes
            .iter()
            .find(|e| e.index_number == Some(item_index))
            .cloned()
            .expect("the row episode is in the season");
        let context = SeriesContext {
            series: fixture.series,
            ended: fixture.ended,
            episodes: fixture.episodes.iter().map(episode_state).collect(),
            seasons: fixture.seasons,
        };
        series_row("show".to_string(), item, kind, None, context, |ids| {
            asked.extend_from_slice(ids);
            ids.iter()
                .filter_map(|id| fixture.episodes.iter().find(|e| &e.id == id).cloned())
                .collect()
        })
    }

    /// Each button as `(label, tick)`: the action's kind and episode number.
    fn buttons(row: &BoardRow) -> Vec<(String, Option<u32>)> {
        row.buttons
            .iter()
            .map(|b| {
                let label = match &b.action {
                    RowAction::Resume => "Resume".to_string(),
                    RowAction::FromStart => "FromStart".to_string(),
                    RowAction::Play { item, skipped } => {
                        format!("Play E{:?} skipped={skipped}", item.index_number)
                    }
                    RowAction::RandomEpisode { series_id } => format!("Random {series_id}"),
                    RowAction::Details { card } => format!("Details {}", card.id),
                };
                (label, b.tick)
            })
            .collect()
    }

    fn labels(row: &BoardRow) -> Vec<String> {
        buttons(row).into_iter().map(|(l, _)| l).collect()
    }

    fn candidate_keys(candidates: &[Candidate]) -> Vec<(&str, &str, Source)> {
        candidates
            .iter()
            .map(|c| (c.key.as_str(), c.item.id.as_str(), c.source))
            .collect()
    }

    // ---- board grouping and order (§1.2) --------------------------------

    #[test]
    fn a_show_with_a_resume_and_a_next_up_episode_is_one_row_showing_the_resume_episode() {
        let resume = vec![at_minute(episode("a", 1, 5), 10), movie("film")];
        let next_up = vec![episode("b", 2, 1), episode("a", 1, 6)];
        let rows = group_board(resume, next_up, Vec::new(), &[]);
        assert_eq!(
            candidate_keys(&rows),
            [
                ("a", "a-s1e5", Source::Resume),
                ("film", "film", Source::Resume),
                ("b", "b-s2e1", Source::NextUp),
            ]
        );
    }

    #[test]
    fn the_board_leaves_out_other_types_unattached_episodes_and_hidden_libraries() {
        let orphan = Card {
            series_id: None,
            ..episode("x", 1, 1)
        };
        let hidden_ep = Card {
            library_id: Some("kids".to_string()),
            ..episode("k", 1, 1)
        };
        let video = Card::sample("home-video", "Video");
        let rows = group_board(
            vec![orphan, video, hidden_ep],
            vec![episode("c", 1, 1)],
            Vec::new(),
            &["kids".to_string()],
        );
        assert_eq!(candidate_keys(&rows), [("c", "c-s1e1", Source::NextUp)]);
    }

    #[test]
    fn the_board_orders_by_newest_play_puts_unknown_dates_last_and_caps_at_eight() {
        let day = |d: u32| media_cache::parse_rfc3339(&format!("2026-11-{d:02}T12:00:00Z"));
        let rows: Vec<(u32, Option<DateTime<Utc>>)> = (1..=10)
            .map(|i| (i, if i == 4 { None } else { day(i) }))
            .collect();
        assert_eq!(order_board(rows), [10, 9, 8, 7, 6, 5, 3, 2]);
        let undated: Vec<(u32, Option<DateTime<Utc>>)> = vec![(1, None), (2, day(1)), (3, None)];
        assert_eq!(order_board(undated), [2, 1, 3]);
    }

    #[test]
    fn row_kind_follows_the_rows_episode() {
        let candidate = |item: Card, source| Candidate {
            key: "k".to_string(),
            item,
            source,
        };
        let kind = |item, source| row_kind(&candidate(item, source), RowKind::Pending);
        assert_eq!(kind(movie("m"), Source::Resume), RowKind::Movie);
        assert_eq!(
            kind(at_minute(episode("a", 1, 1), 9), Source::Resume),
            RowKind::Resume
        );
        assert_eq!(kind(episode("a", 1, 1), Source::NextUp), RowKind::Next);
        assert_eq!(
            kind(at_minute(episode("a", 1, 1), 9), Source::NextUp),
            RowKind::Resume,
            "a part-played Next Up episode past Continue Watching's fetch still resumes"
        );
        assert_eq!(
            kind(played(episode("a", 1, 1)), Source::NextUp),
            RowKind::Pending,
            "a Next Up episode watched here before Next Up moved"
        );
    }

    /// docs/32 §1.2, table v4: with rewatching on, a watched Next Up episode is the server's
    /// rewatch pick, so its row plays it.
    #[test]
    fn a_watched_next_up_episode_is_a_next_row_while_rewatching() {
        let watched = Candidate {
            key: "a".to_string(),
            item: played(episode("a", 1, 1)),
            source: Source::NextUp,
        };
        assert_eq!(row_kind(&watched, RowKind::Next), RowKind::Next);
    }

    /// docs/32 §1.2, table v4: a series watched here since the last Next Up write, in neither
    /// list, keeps a Pending row (rewatching or not) instead of leaving the board.
    #[test]
    fn a_series_watched_since_the_last_next_up_write_is_a_pending_row() {
        let rows = group_board(
            vec![at_minute(episode("b", 1, 2), 9)],
            vec![episode("c", 1, 1)],
            vec![played(episode("s", 1, 5)), played(episode("b", 1, 1))],
            &[],
        );
        assert_eq!(
            candidate_keys(&rows),
            [
                ("b", "b-s1e2", Source::Resume),
                ("c", "c-s1e1", Source::NextUp),
                ("s", "s-s1e5", Source::Watched),
            ]
        );
        for watched_next_up in [RowKind::Pending, RowKind::Next] {
            assert_eq!(row_kind(&rows[2], watched_next_up), RowKind::Pending);
        }
    }

    // ---- buttons (§1.3) -------------------------------------------------

    #[test]
    fn a_part_played_row_offers_resume_restart_and_the_next_episode() {
        let ctx = context(season_of(10, |i, e| match i {
            ..=4 => played(e),
            5 => at_minute(e, 12),
            _ => e,
        }));
        let r = row(RowKind::Resume, 5, ctx);
        assert_eq!(
            buttons(&r),
            [
                ("Resume".to_string(), Some(4)),
                ("FromStart".to_string(), Some(4)),
                ("Play ESome(6) skipped=false".to_string(), Some(5)),
                ("Details show".to_string(), None),
            ]
        );
    }

    #[test]
    fn the_next_episode_button_needs_a_real_unstarted_episode_in_this_season() {
        let last = context(season_of(5, |i, e| {
            if i == 5 {
                at_minute(e, 12)
            } else {
                played(e)
            }
        }));
        assert_eq!(
            labels(&row(RowKind::Resume, 5, last)),
            ["Resume", "FromStart", "Details show"]
        );
        let unaired_next = context(season_of(6, |i, e| match i {
            5 => at_minute(e, 12),
            6 => virtual_(e),
            _ => played(e),
        }));
        assert_eq!(labels(&row(RowKind::Resume, 5, unaired_next)).len(), 3);
        let started_next = context(season_of(6, |i, e| match i {
            5 => at_minute(e, 12),
            6 => at_minute(e, 5),
            _ => played(e),
        }));
        assert_eq!(labels(&row(RowKind::Resume, 5, started_next)).len(), 3);
    }

    #[test]
    fn an_unstarted_next_row_without_skips_offers_play_and_the_episode_after() {
        let ctx = context(season_of(10, |i, e| if i < 4 { played(e) } else { e }));
        assert_eq!(
            labels(&row(RowKind::Next, 4, ctx)),
            [
                "Play ESome(4) skipped=false",
                "Play ESome(5) skipped=false",
                "Details show"
            ]
        );
    }

    #[test]
    fn a_next_row_with_skips_offers_the_first_two_skipped_instead_of_the_next_episode() {
        // 1-3 played, 4-6 skipped, 7-8 played, Next Up is 9.
        let ctx = context(season_of(12, |i, e| match i {
            4..=6 | 9.. => e,
            _ => played(e),
        }));
        let r = row(RowKind::Next, 9, ctx);
        assert_eq!(
            buttons(&r),
            [
                ("Play ESome(9) skipped=false".to_string(), Some(8)),
                ("Play ESome(4) skipped=true".to_string(), Some(3)),
                ("Play ESome(5) skipped=true".to_string(), Some(4)),
                ("Details show".to_string(), None),
            ]
        );
        assert_eq!(
            r.fact,
            Some(Fact::LeftWithSkipped {
                left: 7,
                season: 1,
                skipped: 3
            })
        );
        let hollow: Vec<bool> = r.map.ticks.iter().map(|t| t.hollow).collect();
        assert_eq!(
            hollow,
            [false, false, false, true, true, true, false, false, false, false, false, false]
        );
    }

    #[test]
    fn a_favourite_show_adds_random_before_all_episodes_and_never_exceeds_five() {
        let mut ctx = context(season_of(12, |i, e| match i {
            4..=6 | 9.. => e,
            _ => played(e),
        }));
        ctx.series = Some(series_card("show", true));
        let r = row(RowKind::Next, 9, ctx);
        assert_eq!(
            labels(&r),
            [
                "Play ESome(9) skipped=false",
                "Play ESome(4) skipped=true",
                "Play ESome(5) skipped=true",
                "Random show",
                "Details show",
            ]
        );
        let mut resume = context(season_of(10, |i, e| match i {
            ..=4 => played(e),
            5 => at_minute(e, 12),
            _ => e,
        }));
        resume.series = Some(series_card("show", true));
        assert_eq!(row(RowKind::Resume, 5, resume).buttons.len(), 5);
    }

    /// docs/32 §1.3: Random episode shows for a favourite, or for a show with two or more
    /// watchable non-Specials seasons, within the five-button cap.
    #[test]
    fn random_shows_for_a_favourite_or_a_show_of_several_watchable_seasons() {
        let next = |favourite: bool, seasons: Vec<SeasonEpisodeCounts>| {
            let mut ctx = context(season_of(12, |i, e| match i {
                4..=6 | 9.. => e,
                _ => played(e),
            }));
            ctx.series = Some(series_card("show", favourite));
            ctx.seasons = seasons;
            labels(&row(RowKind::Next, 9, ctx))
        };
        let two = vec![season(0, 3, 0), season(1, 12, 6), season(2, 8, 0)];
        assert_eq!(
            next(false, two),
            [
                "Play ESome(9) skipped=false",
                "Play ESome(4) skipped=true",
                "Play ESome(5) skipped=true",
                "Random show",
                "Details show",
            ]
        );
        let one = vec![season(0, 3, 0), season(1, 12, 6), season(2, 0, 0)];
        let random = "Random show".to_string();
        assert!(
            !next(false, one.clone()).contains(&random),
            "Specials and an all-virtual season"
        );
        assert!(next(true, one).contains(&random));
    }

    #[test]
    fn a_pending_row_offers_only_random_and_all_episodes_and_counts_from_the_next_unwatched() {
        let mut ctx = context(season_of(10, |i, e| if i <= 6 { played(e) } else { e }));
        ctx.series = Some(series_card("show", true));
        let r = row(RowKind::Pending, 6, ctx);
        assert_eq!(labels(&r), ["Random show", "Details show"]);
        assert_eq!(
            r.fact,
            Some(Fact::LeftInSeason {
                left: 4,
                season: 1,
                remaining_ticks: Some(4 * 40 * MIN)
            })
        );
    }

    /// docs/32 §1.5 has no wording for zero to watch, so a Pending row with every episode of its
    /// season watched states no fact; a skipped one is still to watch.
    #[test]
    fn a_pending_row_with_nothing_left_in_its_season_states_no_fact() {
        let finished = context(season_of(6, |_, e| played(e)));
        assert_eq!(row(RowKind::Pending, 6, finished).fact, None);
        let with_skip = context(season_of(6, |i, e| if i == 2 { e } else { played(e) }));
        assert_eq!(
            row(RowKind::Pending, 6, with_skip).fact,
            Some(Fact::LeftWithSkipped {
                left: 1,
                season: 1,
                skipped: 1
            })
        );
        let mut over = context(season_of(6, |_, e| played(e)));
        over.ended = true;
        assert_eq!(
            row(RowKind::Pending, 6, over).fact,
            None,
            "the show is over"
        );
    }

    #[test]
    fn a_show_missing_from_the_mirror_gets_no_random_or_all_episodes() {
        let mut ctx = context(season_of(3, |_, e| e));
        ctx.series = None;
        assert_eq!(
            labels(&row(RowKind::Next, 1, ctx)),
            ["Play ESome(1) skipped=false", "Play ESome(2) skipped=false"]
        );
    }

    #[test]
    fn a_movie_row_resumes_or_plays_from_the_beginning_on_one_tick() {
        let r = movie_row(movie("film"), Some("2026-11-01T00:00:00Z".to_string()));
        assert_eq!(r.key, "film");
        assert_eq!(r.kind, RowKind::Movie);
        assert_eq!(
            r.buttons
                .iter()
                .map(|b| (b.action == RowAction::Resume, b.tick))
                .collect::<Vec<_>>(),
            [(true, Some(0)), (false, Some(0)), (false, None)]
        );
        assert_eq!(labels(&r)[2], "Details film", "Details is the last button");
        assert_eq!(r.map.ticks.len(), 1);
        assert_eq!(r.map.ticks[0].progress, Some(0.4));
        assert_eq!(r.fact, Some(Fact::Movie));
        let unknown = movie_row(
            Card {
                runtime_ticks: None,
                ..movie("film")
            },
            None,
        );
        assert_eq!(unknown.map.ticks[0].progress, None);
    }

    // ---- episode map (§1.4) ---------------------------------------------

    fn ticks_for(n: i32) -> EpisodeMap {
        row(RowKind::Next, 1, context(season_of(n, |_, e| e))).map
    }

    #[test]
    fn up_to_forty_episodes_get_a_tick_each_and_more_are_binned() {
        for (n, bin, ticks) in [(10, 1, 10), (40, 1, 40), (41, 2, 21), (260, 7, 38)] {
            let map = ticks_for(n);
            assert_eq!(
                (map.episode_count, map.bin_size, map.ticks.len()),
                (u32::try_from(n).expect("n"), bin, ticks),
                "{n} episodes"
            );
        }
    }

    #[test]
    fn a_bin_shades_its_played_share_shows_progress_and_is_hollow_while_it_holds_a_skip() {
        // 260 episodes in bins of 7: bin 0 = 1-7, bin 1 = 8-14, bin 2 = 15-21.
        let ctx = context(season_of(260, |i, e| match i {
            1..=7 => played(e),
            8 | 9 => e,
            10..=14 => played(e),
            15 => at_minute(e, 10),
            _ => e,
        }));
        let r = row(RowKind::Resume, 15, ctx);
        let t = &r.map.ticks;
        assert_eq!(
            (t[0].played, t[0].hollow, t[0].progress),
            (1.0, false, None)
        );
        assert!((t[1].played - 5.0 / 7.0).abs() < 1e-6);
        assert!(t[1].hollow, "bin 1 holds skipped episodes 8 and 9");
        assert_eq!(t[2].progress, Some(0.25));
        assert!(!t[2].hollow);
        assert_eq!(r.buttons[0].tick, Some(2), "episode 15 sits in bin 2");
    }

    #[test]
    fn the_map_counts_only_real_episodes() {
        let ctx = context(season_of(12, |i, e| if i > 10 { virtual_(e) } else { e }));
        let r = row(RowKind::Next, 1, ctx);
        assert_eq!(r.map.episode_count, 10);
        assert_eq!(r.map.ticks.len(), 10);
    }

    /// docs/32 §1.4/§1.5: a 300-episode season bins its ticks and counts what is left from the
    /// row's episode, and reads cards only for the episodes its buttons play.
    #[test]
    fn a_long_season_bins_its_map_and_reads_only_its_button_episodes() {
        // 1-99 played, 100 part-played at minute 10, 101-300 unstarted; bins of 8.
        let long = || {
            context(season_of(300, |i, e| match i {
                ..=99 => played(e),
                100 => at_minute(e, 10),
                _ => e,
            }))
        };
        let mut asked = Vec::new();
        let r = row_reading(RowKind::Resume, 100, long(), &mut asked);
        assert_eq!(
            (r.map.episode_count, r.map.bin_size, r.map.ticks.len()),
            (300, 8, 38)
        );
        let bin = |t: &Tick| (t.played, t.progress, t.hollow);
        assert_eq!(bin(&r.map.ticks[11]), (1.0, None, false));
        assert_eq!(bin(&r.map.ticks[12]), (3.0 / 8.0, Some(0.25), false));
        assert_eq!(bin(&r.map.ticks[13]), (0.0, None, false));
        assert_eq!(
            buttons(&r),
            [
                ("Resume".to_string(), Some(12)),
                ("FromStart".to_string(), Some(12)),
                ("Play ESome(101) skipped=false".to_string(), Some(12)),
                ("Details show".to_string(), None),
            ]
        );
        assert_eq!(
            r.fact,
            Some(Fact::LeftInSeason {
                left: 201,
                season: 1,
                remaining_ticks: Some(30 * MIN + 200 * 40 * MIN)
            })
        );
        assert_eq!(asked, ["show-s1e101"]);

        asked.clear();
        let r = row_reading(RowKind::Next, 150, long(), &mut asked);
        assert_eq!(
            r.fact,
            Some(Fact::LeftWithSkipped {
                left: 201,
                season: 1,
                skipped: 49
            })
        );
        assert_eq!(asked, ["show-s1e101", "show-s1e102"]);
    }

    #[test]
    fn the_season_map_scores_the_show_and_leaves_out_specials_and_single_seasons() {
        let map = season_map(
            &[season(0, 4, 4), season(2, 8, 3), season(1, 10, 10)],
            Some(2),
        )
        .expect("map");
        assert_eq!((map.watched_episodes, map.total_episodes), (13, 18));
        assert_eq!(map.longest_season, 10, "over the show, not the window");
        assert_eq!(
            map.columns,
            [
                SeasonSegment {
                    number: 1,
                    episodes: 10,
                    played: 10,
                    current: false
                },
                SeasonSegment {
                    number: 2,
                    episodes: 8,
                    played: 3,
                    current: true
                },
            ]
        );
        assert_eq!((map.earlier, map.more), (1, 0));
        let single = season_map(&[season(0, 4, 4), season(1, 10, 2)], Some(1)).expect("map");
        assert!(single.columns.is_empty(), "one season draws no columns");
        assert_eq!((single.watched_episodes, single.total_episodes), (2, 10));
        assert!(
            season_map(&[], Some(1)).is_none(),
            "nothing synced, no score"
        );
    }

    /// docs/32 §1.4: a season of only virtual episodes is no column and adds nothing to the score.
    #[test]
    fn the_season_map_leaves_out_all_virtual_seasons() {
        let unaired = SeasonEpisodeCounts {
            total: 8,
            non_virtual: 0,
            ..season(2, 0, 0)
        };
        let two = season_map(
            &[season(1, 10, 2), unaired.clone(), season(3, 6, 0)],
            Some(1),
        );
        let two = two.expect("map");
        assert_eq!(two.columns.len(), 2);
        assert_eq!(two.total_episodes, 16);
        assert!(season_map(&[season(1, 10, 2), unaired], Some(1))
            .expect("map")
            .columns
            .is_empty());
    }

    /// docs/32 §1.4: one behind the row's season, then ahead, sliding back at the end; the
    /// counts are about the row's season, never the window.
    #[test]
    fn the_season_window_slides_with_the_rows_season() {
        for n in [1, 4, 12, 13, 45, 70] {
            for c in [1, 2, n - 2, n - 1, n]
                .into_iter()
                .filter(|&c| (1..=n).contains(&c))
            {
                let seasons: Vec<_> = (1..=n).map(|i| season(i, 10, 0)).collect();
                let map = season_map(&seasons, Some(c)).expect("map");
                let numbers: Vec<i32> = map.columns.iter().map(|s| s.number).collect();
                if n == 1 {
                    assert!(numbers.is_empty());
                    assert_eq!((map.earlier, map.more), (0, 0));
                    continue;
                }
                let end = (c.max(2) - 1 + 11).min(n);
                let start = (end - 11).max(1);
                assert_eq!(numbers, (start..=end).collect::<Vec<_>>(), "n={n} c={c}");
                let current: Vec<i32> = map
                    .columns
                    .iter()
                    .filter(|s| s.current)
                    .map(|s| s.number)
                    .collect();
                assert_eq!(current, [c], "n={n} c={c}");
                assert_eq!(
                    (map.earlier, map.more),
                    (u32::try_from(c - 1).unwrap(), u32::try_from(n - c).unwrap()),
                    "n={n} c={c}"
                );
            }
        }
    }

    // ---- fact line and finishable (§1.5) ---------------------------------

    /// docs/32 §1.5: an episode watched out of order after the row's is not "to watch".
    #[test]
    fn the_fact_counts_only_unwatched_episodes_of_the_season() {
        let ctx = context(season_of(10, |i, e| match i {
            ..=2 | 6 | 7 => played(e),
            3 => at_minute(e, 10),
            _ => e,
        }));
        let r = row(RowKind::Resume, 3, ctx);
        assert_eq!(r.map.unwatched, 6);
        assert_eq!(
            r.fact,
            Some(Fact::LeftInSeason {
                left: 6,
                season: 1,
                remaining_ticks: Some(30 * MIN + 5 * 40 * MIN)
            })
        );
    }

    #[test]
    fn the_fact_counts_real_episodes_from_the_rows_on_and_their_remaining_runtime() {
        let ctx = context(season_of(10, |i, e| match i {
            ..=2 => played(e),
            3 => at_minute(e, 10),
            8 => virtual_(e),
            _ => e,
        }));
        assert_eq!(
            row(RowKind::Resume, 3, ctx).fact,
            Some(Fact::LeftInSeason {
                left: 7,
                season: 1,
                remaining_ticks: Some(30 * MIN + 6 * 40 * MIN)
            })
        );
        let unknown = context(season_of(4, |i, e| {
            if i == 4 {
                Card {
                    runtime_ticks: None,
                    ..e
                }
            } else {
                e
            }
        }));
        assert_eq!(
            row(RowKind::Next, 1, unknown).fact,
            Some(Fact::LeftInSeason {
                left: 4,
                season: 1,
                remaining_ticks: None
            })
        );
    }

    #[test]
    fn the_show_is_over_only_when_ended_last_season_and_no_virtual_episode() {
        let complete = |ended: bool, seasons: Vec<SeasonEpisodeCounts>, virtual_tail: bool| {
            let episodes = season_of(6, |i, e| match i {
                ..=2 => played(e),
                6 if virtual_tail => virtual_(e),
                _ => e,
            });
            let ctx = Fixture {
                series: Some(series_card("show", false)),
                ended,
                episodes,
                seasons,
            };
            row(RowKind::Next, 3, ctx)
        };
        let all = complete(true, vec![season(0, 1, 0), season(1, 6, 2)], false);
        assert_eq!(all.fact, Some(Fact::LastOnes { left: 4 }));
        for (what, r) in [
            ("continuing", complete(false, vec![season(1, 6, 2)], false)),
            (
                "a later season",
                complete(true, vec![season(1, 6, 2), season(2, 6, 0)], false),
            ),
            (
                "a virtual episode",
                complete(true, vec![season(1, 6, 2)], true),
            ),
        ] {
            assert!(matches!(r.fact, Some(Fact::LeftInSeason { .. })), "{what}");
        }
    }

    // ---- caught up (§1.2) ------------------------------------------------

    fn played_series(id: &str, library: Option<&str>) -> PlayedSeries {
        PlayedSeries {
            series_id: id.to_string(),
            series_name: Some(format!("{id} name")),
            library_id: library.map(str::to_string),
        }
    }

    #[test]
    fn caught_up_candidates_skip_next_up_hidden_and_unnamed_shows() {
        let next_up: HashSet<String> = ["next".to_string()].into();
        let hidden = ["kids".to_string()];
        let candidate = |s: PlayedSeries| caught_up_candidate(&s, &next_up, &hidden);
        assert!(candidate(played_series("a", Some("shows"))));
        assert!(candidate(played_series("a", None)));
        assert!(!candidate(played_series("next", Some("shows"))));
        assert!(!candidate(played_series("kid", Some("kids"))));
        assert!(!candidate(PlayedSeries {
            series_name: None,
            ..played_series("a", None)
        }));
    }

    #[test]
    fn the_caught_up_window_is_thirty_days_or_the_shorter_next_up_cutoff() {
        let now = media_cache::parse_rfc3339("2026-11-24T12:00:00Z").expect("now");
        let back = |days| now - chrono::Duration::days(days);
        assert_eq!(caught_up_cutoff(now, None), back(30));
        assert_eq!(caught_up_cutoff(now, Some(7)), back(7));
        assert_eq!(caught_up_cutoff(now, Some(90)), back(30));
    }

    // ---- New and the ledger (§1.6, §1.7) -------------------------------

    #[test]
    fn a_new_show_counts_its_real_non_specials_seasons_and_episodes() {
        let outline = series_outline(&[
            season(0, 3, 0),
            season(2, 8, 0),
            season(1, 10, 0),
            SeasonEpisodeCounts {
                non_virtual: 0,
                ..season(3, 0, 0)
            },
        ]);
        assert_eq!(
            outline,
            SeriesOutline {
                seasons: 2,
                episodes: 18,
                first_season: Some(1)
            }
        );
    }

    #[test]
    fn library_kinds_follow_the_collection_type() {
        assert_eq!(library_kind("movies"), LibraryKind::Other);
        assert_eq!(library_kind("tvshows"), LibraryKind::Shows);
        assert_eq!(library_kind("boxsets"), LibraryKind::Collections);
        assert_eq!(library_kind("homevideos"), LibraryKind::Other);
    }

    // ---- Shuffle (§1.8) --------------------------------------------------

    #[test]
    fn the_saved_source_is_per_account() {
        let source = |id: &str| ShuffleSourceRef {
            kind: ShuffleKind::Genre,
            id: id.to_string(),
        };
        let settings = QuickViewSettings {
            shuffle_sources: vec![
                SavedShuffleSource {
                    account_key: "mirror-a".to_string(),
                    source: source("Drama"),
                },
                SavedShuffleSource {
                    account_key: "mirror-b".to_string(),
                    source: source("Comedy"),
                },
            ],
        };
        assert_eq!(settings.source_for("mirror-b"), Some(&source("Comedy")));
        assert_eq!(settings.source_for("mirror-c"), None);
    }

    fn series_slots(ids: &[&str]) -> Vec<(String, bool)> {
        ids.iter().map(|id| (id.to_string(), false)).collect()
    }

    #[test]
    fn the_pick_is_uniform_over_series_then_over_episodes() {
        let series = series_slots(&["one", "hundred"]);
        let episodes = |id: &str| -> Vec<String> {
            let n = if id == "one" { 1 } else { 100 };
            (0..n).map(|i| format!("{id}-{i}")).collect()
        };
        let mut from_one = 0;
        let mut hundred_seen = HashSet::new();
        for seed in 0..2000 {
            let pick = pick(seed, &series, episodes).expect("a pick");
            assert!(!pick.start_from_beginning, "an episode resumes");
            if pick.item_id == "one-0" {
                from_one += 1;
            } else {
                hundred_seen.insert(pick.item_id);
            }
        }
        assert!(
            (850..=1150).contains(&from_one),
            "the 1-episode show drew {from_one} of 2000"
        );
        assert!(
            hundred_seen.len() > 90,
            "episodes spread: {}",
            hundred_seen.len()
        );
        assert_eq!(pick(7, &series, episodes), pick(7, &series, episodes));
    }

    /// docs/32 §1.8: a movie is one slot like a series, and a drawn one is the pick itself, from
    /// the start, without reading any episodes.
    #[test]
    fn a_drawn_movie_is_the_pick_from_the_start_and_weighs_as_one_series() {
        let only_movie = [("film".to_string(), true)];
        let unreachable = |id: &str| -> Vec<String> { panic!("episodes read for {id}") };
        assert_eq!(
            pick(3, &only_movie, unreachable),
            Some(ShufflePick {
                item_id: "film".to_string(),
                start_from_beginning: true
            })
        );
        let mixed = [("film".to_string(), true), ("hundred".to_string(), false)];
        let episodes = |_: &str| -> Vec<String> { (0..100).map(|i| format!("e{i}")).collect() };
        let movies = (0..2000)
            .filter(|&seed| pick(seed, &mixed, episodes).is_some_and(|p| p.start_from_beginning))
            .count();
        assert!(
            (850..=1150).contains(&movies),
            "the movie drew {movies} of 2000 against a 100-episode show"
        );
    }

    #[test]
    fn nothing_is_picked_without_a_series_or_an_episode() {
        assert_eq!(pick(1, &[], |_| vec!["e".to_string()]), None);
        assert_eq!(pick(1, &series_slots(&["s"]), |_| Vec::new()), None);
    }
}
