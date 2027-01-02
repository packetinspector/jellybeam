//! UniFFI-exported value types: the snapshot/command shapes the app-facing
//! surface trades in (docs/01-architecture.md risk #2 -- coarse records,
//! never row-level DB access) plus small enums mirroring a variant set
//! `jellyfin-api`/`media-cache` already own 1:1.

use chrono::Datelike;

/// Channel-views decision: a view is either a normal mirrored `Library` or a
/// plugin-provided `Channel`, listed in the drawer but never synced --
/// browsed live via [`crate::object::JellybeamCore::live_children`] instead of
/// `Mirror::children_checked`. `ChannelFolder` is a folder inside a channel view,
/// never produced by `From<ViewSummary>`; Kotlin constructs it itself when
/// a `ChannelFolderItem` card opens. Both are browsed live.
#[derive(uniffi::Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewKind {
    Library,
    Channel,
    ChannelFolder,
}

/// One server-configured library/view. `name` is shown **verbatim** --
/// never prettified/renamed (CLAUDE.md hard rule).
#[derive(uniffi::Record, Debug, Clone, PartialEq, Eq)]
pub struct ViewSnapshot {
    pub id: String,
    pub name: String,
    pub kind: ViewKind,
    /// docs/16-library-sort-filter.md §1.3: the view's `CollectionType`,
    /// `None` when the server sent an empty string. `#[uniffi(default =
    /// None)]` so existing call sites keep compiling.
    #[uniffi(default = None)]
    pub collection_type: Option<String>,
}

impl From<media_cache::ViewSummary> for ViewSnapshot {
    fn from(summary: media_cache::ViewSummary) -> Self {
        let kind = if summary.item_type == media_cache::CHANNEL_VIEW_TYPE {
            ViewKind::Channel
        } else {
            ViewKind::Library
        };
        let collection_type = if summary.collection_type.is_empty() {
            None
        } else {
            Some(summary.collection_type)
        };
        ViewSnapshot {
            id: summary.id,
            name: summary.name,
            kind,
            collection_type,
        }
    }
}

/// One browse/shelf tile. Maps `media_cache::CardRow`'s public fields 1:1
/// -- see that struct's own field docs in `media-cache` for what each means.
#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct Card {
    pub id: String,
    pub item_type: String,
    pub name: String,
    pub primary_tag: Option<String>,
    pub backdrop_tag: Option<String>,
    pub thumb_tag: Option<String>,
    pub blurhash: Option<String>,
    pub played: bool,
    pub position_ticks: i64,
    pub runtime_ticks: Option<i64>,
    pub unplayed_count: Option<i64>,
    pub production_year: Option<i32>,
    pub index_number: Option<i32>,
    pub premiere_date: Option<String>,
    pub parent_index_number: Option<i32>,
    pub series_id: Option<String>,
    pub series_primary_tag: Option<String>,
    pub parent_backdrop_item_id: Option<String>,
    pub parent_backdrop_tag: Option<String>,
    pub series_name: Option<String>,
    pub last_played_date: Option<String>,
    pub overview: Option<String>,
    pub is_virtual: bool,
    pub library_id: Option<String>,
    /// docs/19-detail-action-menu.md §2.3: `UserData.IsFavorite`. Last field
    /// so existing positional call sites keep compiling; `#[uniffi(default =
    /// false)]` gives them an implicit `false`.
    #[uniffi(default = false)]
    pub is_favorite: bool,
    /// `ParentThumbItemId`/`ParentThumbImageTag`: the owning series' 16:9 `Thumb`, for the
    /// "series thumb" Continue Watching / Next Up art (docs/07 §1). Last fields with
    /// `None` defaults so existing positional call sites keep compiling.
    #[uniffi(default = None)]
    pub parent_thumb_item_id: Option<String>,
    #[uniffi(default = None)]
    pub parent_thumb_tag: Option<String>,
    /// `DateCreated` (RFC3339 as stored); when the server added the item, `None` if unknown.
    #[uniffi(default = None)]
    pub date_created: Option<String>,
    /// docs/feature-dev/music-design-brief.md §1.2: an Audio row's `Album`, `AlbumId` and
    /// `AlbumArtist` (verbatim), its `ArtistItems` names in server order, `HasLyrics` and the
    /// album cover tag it falls back to; empty outside music.
    #[uniffi(default = None)]
    pub album: Option<String>,
    #[uniffi(default = None)]
    pub album_id: Option<String>,
    #[uniffi(default = None)]
    pub album_artist: Option<String>,
    #[uniffi(default = [])]
    pub artists: Vec<String>,
    #[uniffi(default = false)]
    pub has_lyrics: bool,
    #[uniffi(default = None)]
    pub album_primary_tag: Option<String>,
    /// Handoff §9: the song's and its album's served `NormalizationGain` in dB, `None` when
    /// the server sends none; the player applies them, the server never does.
    #[uniffi(default = None)]
    pub normalization_gain: Option<f64>,
    #[uniffi(default = None)]
    pub album_normalization_gain: Option<f64>,
    /// `UserData.PlayCount`; 0 when never played.
    #[uniffi(default = 0)]
    pub play_count: u32,
    /// The first `AlbumArtists` entry's id of an Audio or MusicAlbum card; `None` elsewhere.
    #[uniffi(default = None)]
    pub album_artist_id: Option<String>,
    /// `MediaType` verbatim ("Audio" on a music playlist); `None` when the server sent none.
    #[uniffi(default = None)]
    pub media_type: Option<String>,
    /// docs/07 Several versions: `None` with only one, and the active version's name once learned.
    #[uniffi(default = None)]
    pub version_count: Option<i32>,
    #[uniffi(default = None)]
    pub version_name: Option<String>,
}

#[cfg(test)]
impl Card {
    /// A synthetic card for tests: `id` and `item_type` set, everything else empty.
    pub(crate) fn sample(id: &str, item_type: &str) -> Self {
        Self {
            id: id.to_string(),
            item_type: item_type.to_string(),
            name: format!("{id} name"),
            primary_tag: None,
            backdrop_tag: None,
            thumb_tag: None,
            blurhash: None,
            played: false,
            position_ticks: 0,
            runtime_ticks: None,
            unplayed_count: None,
            production_year: None,
            index_number: None,
            premiere_date: None,
            parent_index_number: None,
            series_id: None,
            series_primary_tag: None,
            parent_backdrop_item_id: None,
            parent_backdrop_tag: None,
            series_name: None,
            last_played_date: None,
            overview: None,
            is_virtual: false,
            library_id: None,
            is_favorite: false,
            parent_thumb_item_id: None,
            parent_thumb_tag: None,
            date_created: None,
            album: None,
            album_id: None,
            album_artist: None,
            artists: Vec::new(),
            has_lyrics: false,
            album_primary_tag: None,
            normalization_gain: None,
            album_normalization_gain: None,
            play_count: 0,
            album_artist_id: None,
            media_type: None,
            version_count: None,
            version_name: None,
        }
    }
}

/// The two episodic transport targets surrounding the currently-playing
/// episode, kept in one record so the mirror/server walk is atomic --
/// Kotlin cannot observe Previous from one snapshot and Next from another.
#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct EpisodeNeighbors {
    pub previous: Option<Card>,
    pub next: Option<Card>,
}

impl From<media_cache::CardRow> for Card {
    fn from(row: media_cache::CardRow) -> Self {
        Card {
            id: row.id,
            item_type: row.item_type,
            name: row.name,
            primary_tag: row.primary_tag,
            backdrop_tag: row.backdrop_tag,
            thumb_tag: row.thumb_tag,
            blurhash: row.blurhash,
            played: row.played,
            position_ticks: row.position_ticks,
            runtime_ticks: row.runtime_ticks,
            unplayed_count: row.unplayed_count,
            production_year: row.production_year,
            index_number: row.index_number,
            premiere_date: row.premiere_date,
            parent_index_number: row.parent_index_number,
            series_id: row.series_id,
            series_primary_tag: row.series_primary_tag,
            parent_backdrop_item_id: row.parent_backdrop_item_id,
            parent_backdrop_tag: row.parent_backdrop_tag,
            series_name: row.series_name,
            last_played_date: row.last_played_date,
            overview: row.overview,
            is_virtual: row.is_virtual,
            library_id: row.library_id,
            is_favorite: row.is_favorite,
            parent_thumb_item_id: row.parent_thumb_item_id,
            parent_thumb_tag: row.parent_thumb_tag,
            date_created: row.date_created,
            album: row.album,
            album_id: row.album_id,
            album_artist: row.album_artist,
            artists: row.artists,
            has_lyrics: row.has_lyrics,
            album_primary_tag: row.album_primary_tag,
            normalization_gain: row.normalization_gain,
            album_normalization_gain: row.album_normalization_gain,
            play_count: row.play_count,
            album_artist_id: row.album_artist_id,
            media_type: row.media_type,
            version_count: row.version_count,
            version_name: row.version_name,
        }
    }
}

impl Card {
    /// docs/07 §5: grid, shelf and search cells never draw the overview, so their reads leave it
    /// off the FFI; Detail opens on [`crate::JellybeamCore::card_by_id`]'s full card.
    pub(crate) fn list_cell(row: media_cache::CardRow) -> Self {
        Self::from(media_cache::CardRow {
            overview: None,
            ..row
        })
    }
}

/// `GET /Items/{itemId}/Similar` returns raw `BaseItemDto`s off the wire,
/// never through `Mirror`; `library_id` is always `None`. Fallible (unlike
/// [`Card::from`]): a missing wire id means "skip this row".
impl TryFrom<&jellyfin_api::models::BaseItemDto> for Card {
    type Error = ();

    fn try_from(dto: &jellyfin_api::models::BaseItemDto) -> Result<Self, Self::Error> {
        let id = dto.id.ok_or(())?.to_string();

        let primary_tag = dto.image_tags.get("Primary").cloned();
        let thumb_tag = dto.image_tags.get("Thumb").cloned();
        let backdrop_tag = dto.backdrop_image_tags.first().cloned();
        let blurhash = primary_tag.as_ref().and_then(|tag| {
            dto.image_blur_hashes
                .as_ref()
                .and_then(|hashes| hashes.primary.get(tag).cloned())
        });
        let user_data = dto.user_data.as_ref();
        let item_type = dto
            .type_
            .map_or_else(|| "Unknown".to_string(), |t| t.to_string());
        // docs/07 §1: the same grace windows mirror-backed cards get.
        let (position_ticks, played) = media_cache::watch_grace::displayed_watch_state(
            &item_type,
            user_data
                .and_then(|u| u.playback_position_ticks)
                .unwrap_or(0),
            dto.run_time_ticks,
            user_data.and_then(|u| u.played).unwrap_or(false),
        );

        Ok(Card {
            id,
            item_type,
            name: dto.name.clone().unwrap_or_default(),
            primary_tag,
            backdrop_tag,
            thumb_tag,
            blurhash,
            played,
            position_ticks,
            runtime_ticks: dto.run_time_ticks,
            unplayed_count: user_data.and_then(|u| u.unplayed_item_count).map(i64::from),
            production_year: dto.production_year,
            index_number: dto.index_number,
            premiere_date: dto.premiere_date.map(|d| d.to_rfc3339()),
            parent_index_number: dto.parent_index_number,
            series_id: dto.series_id.map(|id| id.to_string()),
            series_primary_tag: dto.series_primary_image_tag.clone(),
            parent_backdrop_item_id: dto.parent_backdrop_item_id.map(|id| id.to_string()),
            parent_backdrop_tag: dto.parent_backdrop_image_tags.first().cloned(),
            series_name: dto.series_name.clone(),
            last_played_date: user_data
                .and_then(|u| u.last_played_date)
                .map(|d| d.to_rfc3339()),
            overview: dto.overview.clone(),
            is_virtual: dto.location_type == Some(jellyfin_api::models::LocationType::Virtual),
            library_id: None,
            is_favorite: user_data.and_then(|u| u.is_favorite).unwrap_or(false),
            parent_thumb_item_id: dto.parent_thumb_item_id.map(|id| id.to_string()),
            parent_thumb_tag: dto.parent_thumb_image_tag.clone(),
            date_created: dto.date_created.map(|d| d.to_rfc3339()),
            album: dto.album.clone(),
            album_id: dto.album_id.map(|id| id.to_string()),
            album_artist: dto.album_artist.clone(),
            artists: dto
                .artist_items
                .iter()
                .filter_map(|artist| artist.name.clone())
                .collect(),
            has_lyrics: dto.has_lyrics.unwrap_or(false),
            album_primary_tag: dto.album_primary_image_tag.clone(),
            normalization_gain: dto.normalization_gain.map(f64::from),
            album_normalization_gain: dto.album_normalization_gain.map(f64::from),
            play_count: user_data
                .and_then(|u| u.play_count)
                .map_or(0, media_cache::count_u32),
            album_artist_id: dto
                .album_artists
                .first()
                .and_then(|artist| artist.id)
                .map(|id| id.to_string()),
            media_type: dto.media_type.map(|m| m.to_string()),
            // docs/07 Several versions: only the mirror knows which servers group them.
            version_count: None,
            version_name: None,
        })
    }
}

/// docs/19-detail-action-menu.md §2.1/§2.3: one entry in the session's
/// cached BoxSet list, for "Add to collection". `name` is shown verbatim
/// (CLAUDE.md hard rule) -- never re-cased or prettified.
#[derive(uniffi::Record, Debug, Clone, PartialEq, Eq)]
pub struct CollectionInfo {
    pub id: String,
    pub name: String,
}

/// docs/18 §2: which track type a local playback failure is attributed to, so the fallback
/// forbids copying exactly that stream.
#[derive(uniffi::Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailedTrackFfi {
    Video,
    Audio,
    Unknown,
}

/// docs/18 §3.1: the streams a transcode fallback asks for: the policy's, while the viewer's
/// choice is undecided, or the ones that choice names (`None` leaves the server's pick).
#[derive(uniffi::Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum TranscodeStreamsFfi {
    Policy,
    Named {
        subtitle: Option<i32>,
        audio: Option<i32>,
    },
}

/// docs/18 §2.1: why a transcode is renegotiated. `Fallback`: the playing stream failed, so its
/// session stops being current at once and ends if the negotiation fails. `Renegotiate`: the
/// viewer's choice needs other streams, so its session plays and reports on until the commit.
#[derive(uniffi::Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum TranscodeCauseFfi {
    Fallback,
    Renegotiate,
}

/// docs/18 §2.1: one Kotlin playback request. `seq` is minted on the main thread before dispatch,
/// so native admission follows viewer order; `account_epoch` is the epoch the request was minted
/// under ([`crate::JellybeamCore::account_epoch`]).
#[derive(uniffi::Record, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaybackRequest {
    pub seq: u64,
    pub account_epoch: u64,
}

/// Account identity returned by [`crate::JellybeamCore::sign_in`] and
/// [`crate::JellybeamCore::restore_session`]. Deliberately carries no token --
/// that stays inside the Rust core (see `session.rs`).
#[derive(uniffi::Record, Debug, Clone, PartialEq, Eq)]
pub struct AccountInfo {
    pub server_url: String,
    pub user_id: String,
    pub user_name: String,
    /// docs/13 Navigation: the server's own configured name as last saved, for the Servers rows;
    /// `None` until this account has been active once.
    #[uniffi(default = None)]
    pub server_name: Option<String>,
    /// docs/33 §2: whether the account carries a pattern; never the salt or hash.
    #[uniffi(default = false)]
    pub locked: bool,
}

/// docs/33 §1: one D-pad press of an account's pattern.
#[derive(uniffi::Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockStep {
    Up,
    Down,
    Left,
    Right,
}

/// docs/33 §3: the result of one pattern attempt.
#[derive(uniffi::Enum, Debug, Clone, PartialEq, Eq)]
pub enum LockAttempt {
    Accepted,
    /// Wrong pattern; `wait_ms` 0 means it may be retried now.
    Rejected {
        wait_ms: u64,
    },
    /// Still inside a wait; nothing was checked.
    Waiting {
        wait_ms: u64,
    },
}

impl AccountInfo {
    /// The tokenless identity `saved` holds.
    pub(crate) fn of(saved: &crate::session::SessionFile) -> Self {
        Self {
            server_url: saved.server_url.clone(),
            user_id: saved.user_id.clone(),
            user_name: saved.user_name.clone(),
            server_name: saved.server_name.clone(),
            locked: saved.lock.is_some(),
        }
    }
}

/// docs/18 §2.1: the saved account a rejected token was issued to, carried by
/// [`crate::CoreError::Unauthorized`] so a 401 re-authorizes the account that sent it.
#[derive(uniffi::Record, Debug, Clone, PartialEq, Eq)]
pub struct AccountIdentity {
    pub server_url: String,
    pub user_id: String,
}

impl AccountIdentity {
    /// The account `saved` holds.
    pub(crate) fn of(saved: &crate::session::SessionFile) -> Self {
        Self {
            server_url: saved.server_url.clone(),
            user_id: saved.user_id.clone(),
        }
    }

    /// Whether `saved` is this account, however its address is slashed (docs/18 §2.1).
    pub(crate) fn names(&self, saved: &crate::session::SessionFile) -> bool {
        saved.is_account(&self.server_url, &self.user_id)
    }
}

impl From<jellyfin_api::TokenOwner> for AccountIdentity {
    fn from(owner: jellyfin_api::TokenOwner) -> Self {
        Self {
            server_url: owner.server_url,
            user_id: owner.user_id,
        }
    }
}

/// docs/07 §5: the three outcomes of a mirror browse read, kept apart so a screen never settles on a
/// failure (or a read before the mirror opens) as an empty list.
#[derive(uniffi::Enum, Debug, Clone, PartialEq)]
pub enum BrowseRead {
    /// The mirror is not open yet; retry once it is.
    NotReady,
    /// The query failed.
    Failed,
    /// The rows, genuinely empty or not.
    Items { cards: Vec<Card> },
}

/// docs/11 item 11: why [`SeriesPlayTarget::episode`] was picked.
#[derive(uniffi::Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeriesPlayKind {
    /// The first episode with a saved position.
    Resume,
    /// Nothing in progress: the first unplayed episode.
    NextUp,
    /// Asked for, or nothing left unplayed: the first episode, from the beginning.
    Replay,
}

/// docs/11 item 11: a series' Play target, so a screen never marshals every episode to pick one.
#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct SeriesPlayTarget {
    pub episode: Card,
    /// The season row the episode was listed under (docs/15 §5 resume season).
    pub season_id: String,
    pub kind: SeriesPlayKind,
}

/// docs/11 §12 / docs/19: one season's counts for the chip marker and the series-scope menu.
#[derive(uniffi::Record, Debug, Clone, PartialEq, Eq)]
pub struct SeasonStats {
    pub season_id: String,
    /// Real (non-virtual) episodes.
    pub have: u32,
    /// Real episodes marked played.
    pub watched: u32,
    /// Virtual episodes not airing later (docs/24).
    pub missing: u32,
    /// Any episode, virtual included, played or part-watched (docs/19 §1.2).
    pub any_progress: bool,
}

/// docs/11 item 11 / §12: what the series page needs from its episodes, without the episodes.
#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct SeriesSummary {
    pub target: Option<SeriesPlayTarget>,
    /// In season order, one per season row.
    pub seasons: Vec<SeasonStats>,
}

/// docs/07 §5 outcomes of [`crate::JellybeamCore::series_summary_read`]. Unboxed: it is built
/// once per read and moved straight across FFI.
#[allow(clippy::large_enum_variant)]
#[derive(uniffi::Enum, Debug, Clone, PartialEq)]
pub enum SeriesSummaryRead {
    NotReady,
    Failed,
    Resolved { summary: SeriesSummary },
}

/// One in-progress Jellyfin Quick Connect handshake. `code` is shown on the
/// TV; `secret` is an opaque capability kept in memory, never persisted.
#[derive(uniffi::Record, Debug, Clone, PartialEq, Eq)]
pub struct QuickConnectSession {
    pub code: String,
    pub secret: String,
}

/// docs/13 About > server info: [`crate::JellybeamCore::server_info_snapshot`]'s offline
/// snapshot -- no network call, so every field reads whatever is already in memory/on disk.
/// All `None`/`false`/empty when nobody is signed in.
#[derive(uniffi::Record, Debug, Clone, PartialEq, Eq)]
pub struct ServerInfoSnapshot {
    pub server_url: Option<String>,
    /// The server's own `ServerName`, shown verbatim (CLAUDE.md) -- never renamed/prettified.
    pub server_name: Option<String>,
    pub server_version: Option<String>,
    pub user_name: Option<String>,
    pub device_id: Option<String>,
    pub live_events_connected: bool,
    pub mirror: Option<MirrorStats>,
    pub libraries: Vec<MirrorLibrary>,
}

/// [`ServerInfoSnapshot::mirror`]: the local mirror's own stats, distinct from anything the
/// server reports.
#[derive(uniffi::Record, Debug, Clone, PartialEq, Eq)]
pub struct MirrorStats {
    pub item_count: i64,
    pub db_bytes: u64,
    /// Debugging-only Unix-millis timestamp of the last full/initial sync; `None` if one
    /// hasn't completed yet (see `media_cache::sync`'s `last_full_sync` meta key).
    pub last_full_sync_ms: Option<i64>,
    /// Raw RFC 3339 cursor of the last delta sync; `None` before the first one.
    pub last_delta_sync: Option<String>,
    pub counts: MirrorItemCounts,
}

/// [`ServerInfoSnapshot::libraries`]: one mirrored library. `name` is shown verbatim
/// (CLAUDE.md) -- never renamed/prettified.
#[derive(uniffi::Record, Debug, Clone, PartialEq, Eq)]
pub struct MirrorLibrary {
    pub name: String,
    pub collection_type: String,
}

/// docs/13 About > server info: [`crate::JellybeamCore::fetch_server_details`]'s on-demand
/// fetch result.
#[derive(uniffi::Record, Debug, Clone, PartialEq, Eq)]
pub struct ServerDetails {
    /// The server's own `ServerName`, shown verbatim (CLAUDE.md) -- never renamed/prettified.
    pub server_name: Option<String>,
    pub version: Option<String>,
    pub product_name: Option<String>,
    pub operating_system: Option<String>,
    pub architecture: Option<String>,
    pub has_pending_restart: Option<bool>,
    pub has_update_available: Option<bool>,
    /// `false` when the authenticated `GET /System/Info` was refused (401/403) and this
    /// fell back to the pre-auth `/System/Info/Public` -- `product_name`/`operating_system`/
    /// `architecture`/`has_pending_restart`/`has_update_available` are all `None` in that case.
    pub system_info_available: bool,
}

/// [`MirrorStats::counts`]: mirrored, non-virtual items per type, `0` for a type the mirror
/// holds none of. Counted locally because a multi-server proxy answers `/Items/Counts` for one
/// backend, not the merged library this client shows.
#[derive(uniffi::Record, Debug, Clone, Default, PartialEq, Eq)]
pub struct MirrorItemCounts {
    pub movies: i64,
    pub series: i64,
    pub episodes: i64,
    pub box_sets: i64,
    pub albums: i64,
    pub songs: i64,
    pub artists: i64,
    pub music_videos: i64,
    pub books: i64,
    pub trailers: i64,
    pub programs: i64,
}

impl MirrorItemCounts {
    /// From [`media_cache::Mirror::item_type_counts`]; unlisted types (seasons, folders) drop.
    pub(crate) fn from_type_counts(type_counts: &[(String, i64)]) -> Self {
        let mut counts = Self::default();
        for (item_type, count) in type_counts {
            let slot = match item_type.as_str() {
                "Movie" => &mut counts.movies,
                "Series" => &mut counts.series,
                "Episode" => &mut counts.episodes,
                "BoxSet" => &mut counts.box_sets,
                "MusicAlbum" => &mut counts.albums,
                "Audio" => &mut counts.songs,
                "MusicArtist" => &mut counts.artists,
                "MusicVideo" => &mut counts.music_videos,
                "Book" | "AudioBook" => &mut counts.books,
                "Trailer" => &mut counts.trailers,
                "Program" | "LiveTvProgram" => &mut counts.programs,
                _ => continue,
            };
            *slot += count;
        }
        counts
    }
}

/// One cast/crew credit (docs/11-detail-ux-spec.md tier 1 items 8-9).
/// `person_type` is the generated `PersonKind` enum's `Display` text
/// rather than a dedicated FFI enum -- same bare-string convention as
/// [`crate::PlaybackPlan::item_type`], since nothing here exhaustively
/// matches the 25+-variant upstream enum.
#[derive(uniffi::Record, Debug, Clone, PartialEq, Eq)]
pub struct PersonInfo {
    pub id: Option<String>,
    pub name: Option<String>,
    pub role: Option<String>,
    pub person_type: Option<String>,
    pub primary_image_tag: Option<String>,
}

impl From<&jellyfin_api::models::BaseItemPerson> for PersonInfo {
    fn from(person: &jellyfin_api::models::BaseItemPerson) -> Self {
        PersonInfo {
            id: person.id.map(|id| id.to_string()),
            name: person.name.clone(),
            role: person.role.clone(),
            person_type: person.type_.map(|t| t.to_string()),
            primary_image_tag: person.primary_image_tag.clone(),
        }
    }
}

/// The three `MediaStreams` kinds the spec strip / OSD track pickers branch
/// on (docs/11 tier 1 item 1, docs/12); every other variant folds into `Other`.
#[derive(uniffi::Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaStreamKind {
    Video,
    Audio,
    Subtitle,
    Other,
}

impl From<jellyfin_api::models::MediaStreamType> for MediaStreamKind {
    fn from(kind: jellyfin_api::models::MediaStreamType) -> Self {
        use jellyfin_api::models::MediaStreamType;
        match kind {
            MediaStreamType::Video => MediaStreamKind::Video,
            MediaStreamType::Audio => MediaStreamKind::Audio,
            MediaStreamType::Subtitle => MediaStreamKind::Subtitle,
            MediaStreamType::EmbeddedImage
            | MediaStreamType::Data
            | MediaStreamType::Lyric
            | MediaStreamType::Unrecognized => MediaStreamKind::Other,
        }
    }
}

/// An audio stream's object-based format -- the spec strip's ATMOS / DTS:X suffix (docs/11
/// tier 1 item 1).
#[derive(uniffi::Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioSpatialKind {
    DolbyAtmos,
    DtsX,
}

impl AudioSpatialKind {
    /// The server's `AudioSpatialFormat` when it names one; else recovered from `Profile`
    /// (`TrueHD Atmos 7.1`, `DTS-HD MA + DTS:X`), the only place older servers carry it.
    fn of(stream: &jellyfin_api::models::MediaStream) -> Option<Self> {
        use jellyfin_api::models::AudioSpatialFormat;
        match stream.audio_spatial_format {
            Some(AudioSpatialFormat::DolbyAtmos) => return Some(Self::DolbyAtmos),
            Some(AudioSpatialFormat::Dtsx) => return Some(Self::DtsX),
            _ => {}
        }
        let profile = stream.profile.as_deref()?.to_uppercase();
        if profile.contains("ATMOS") {
            Some(Self::DolbyAtmos)
        } else if profile.contains("DTS:X") || profile.contains("DTS-X") {
            Some(Self::DtsX)
        } else {
            None
        }
    }
}

/// One `MediaStreams` entry -- the spec strip (docs/11 tier 1 item 1) and
/// OSD track pickers (docs/12). `video_range`/`video_range_type` are the
/// generated enums' `Display` text, both `None` when unclassified.
// `Eq` dropped: `f32` doesn't implement `Eq`, only `PartialEq`.
#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct MediaStreamInfo {
    pub index: Option<i32>,
    pub stream_type: MediaStreamKind,
    pub codec: Option<String>,
    pub language: Option<String>,
    pub display_title: Option<String>,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub channels: Option<i32>,
    pub bit_rate: Option<i32>,
    pub bit_depth: Option<i32>,
    pub is_default: bool,
    pub video_range: Option<String>,
    pub video_range_type: Option<String>,
    /// Codec profile (e.g. "High", "Main 10") -- the stats sheet's VIDEO
    /// row (docs/jellybeam-osd-handoff §8b), straight through.
    pub profile: Option<String>,
    /// Audio sample rate in Hz -- the stats sheet's AUDIO row (§8b),
    /// straight through.
    pub sample_rate: Option<i32>,
    /// Video frame rate for the stats sheet's VIDEO row (§8b). Prefers
    /// `average_frame_rate`, falling back to `real_frame_rate` since the
    /// server doesn't consistently send both.
    pub avg_frame_rate: Option<f32>,
    /// See [`AudioSpatialKind::of`]; `None` on non-audio streams.
    #[uniffi(default = None)]
    pub audio_spatial: Option<AudioSpatialKind>,
    /// The track's own name in the file, verbatim.
    #[uniffi(default = None)]
    pub title: Option<String>,
    /// Whether a subtitle track is text; an image one (PGS, VobSub) is not.
    #[uniffi(default = false)]
    pub is_text_subtitle: bool,
}

impl From<&jellyfin_api::models::MediaStream> for MediaStreamInfo {
    fn from(stream: &jellyfin_api::models::MediaStream) -> Self {
        MediaStreamInfo {
            index: stream.index,
            stream_type: stream
                .type_
                .map(MediaStreamKind::from)
                .unwrap_or(MediaStreamKind::Other),
            codec: stream.codec.clone(),
            language: stream.language.clone(),
            display_title: stream.display_title.clone(),
            width: stream.width,
            height: stream.height,
            channels: stream.channels,
            bit_rate: stream.bit_rate,
            bit_depth: stream.bit_depth,
            is_default: stream.is_default.unwrap_or(false),
            video_range: stream.video_range.map(|r| r.to_string()),
            video_range_type: stream.video_range_type.map(|r| r.to_string()),
            profile: stream.profile.clone(),
            sample_rate: stream.sample_rate,
            avg_frame_rate: stream.average_frame_rate.or(stream.real_frame_rate),
            audio_spatial: AudioSpatialKind::of(stream),
            title: stream.title.clone(),
            is_text_subtitle: stream.is_text_subtitle_stream.unwrap_or(false),
        }
    }
}

/// One `Chapters` entry. Named with the `Ffi` suffix to avoid colliding
/// with the generated `jellyfin_api::models::ChapterInfo` this mirrors.
#[derive(uniffi::Record, Debug, Clone, PartialEq, Eq)]
pub struct ChapterInfoFfi {
    pub name: Option<String>,
    pub start_position_ticks: i64,
    pub image_tag: Option<String>,
}

impl From<&jellyfin_api::models::ChapterInfo> for ChapterInfoFfi {
    fn from(chapter: &jellyfin_api::models::ChapterInfo) -> Self {
        ChapterInfoFfi {
            name: chapter.name.clone(),
            start_position_ticks: chapter.start_position_ticks.unwrap_or(0),
            image_tag: chapter.image_tag.clone(),
        }
    }
}

/// The narrow playback-start enrichment surface. Unlike [`ItemDetail`],
/// cannot accidentally retain plot/people/ratings/history fetched for a
/// library-info panel -- startup asks only for OSD chapter/stream data.
#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct PlaybackOsdDetail {
    pub container: Option<String>,
    pub media_streams: Vec<MediaStreamInfo>,
    pub chapters: Vec<ChapterInfoFfi>,
    /// The playing `MediaSource`'s file size in bytes -- the stats sheet's
    /// CONTAINER row (§8b). Requires the `MediaSources` field.
    pub size_bytes: Option<i64>,
    /// The playing `MediaSource`'s file path, verbatim -- the stats
    /// sheet's FILE row (§8b), the one place a release tag surfaces.
    /// `None` if the server sent no media sources.
    pub path: Option<String>,
    /// The scrub-preview manifest for the playing media source, so one fetch serves the OSD and
    /// the seek bar; `None` when the server has none usable.
    pub trickplay: Option<TrickplayMetaFfi>,
}

impl PlaybackOsdDetail {
    /// `media_source_id` is the playing source, which picks that source's size, path and trickplay
    /// manifest; an id the server did not list falls back to the first source.
    pub fn of(dto: &jellyfin_api::models::BaseItemDto, media_source_id: &str) -> Self {
        let primary_source = dto
            .media_sources
            .iter()
            .find(|source| source.id.as_deref() == Some(media_source_id))
            .or_else(|| dto.media_sources.first());
        PlaybackOsdDetail {
            container: dto.container.clone(),
            media_streams: dto
                .media_streams
                .iter()
                .map(MediaStreamInfo::from)
                .collect(),
            chapters: dto.chapters.iter().map(ChapterInfoFfi::from).collect(),
            size_bytes: primary_source.and_then(|source| source.size),
            path: primary_source.and_then(|source| source.path.clone()),
            // docs/07 Several versions: the tile URL names the version playing, so another's
            // manifest would point at tiles the server doesn't have.
            trickplay: playback_policy::trickplay::resolve_trickplay_meta(
                &dto.trickplay,
                media_source_id,
            )
            .filter(|_| dto.media_sources.len() < 2 || dto.trickplay.contains_key(media_source_id))
            .map(TrickplayMetaFfi::from),
        }
    }
}

/// docs/07 Several versions: one row of the picker, and what its details say.
#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct VersionRow {
    pub id: String,
    pub name: String,
    /// Empty for a version the server never probed.
    pub streams: Vec<MediaStreamInfo>,
    pub container: Option<String>,
    pub bitrate: Option<i32>,
    pub runtime_ticks: Option<i64>,
    pub size_bytes: Option<i64>,
    /// docs/18 §6, for this version alone.
    pub playability: Playability,
    /// The version the title's spot belongs to.
    pub active: bool,
    /// Where a resume of this version starts, `0` for one that starts over; `None` with no spot.
    pub resume_ticks: Option<i64>,
}

/// One item's full detail record for the Detail/OSD tier-2 UI (docs/11,
/// docs/12) -- fetched live once per visit, never persisted to the mirror.
#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct ItemDetail {
    pub id: String,
    /// Display metadata for the playback library-info panel, kept off
    /// [`PlaybackPlan`] so opening this panel never adds work to the
    /// latency-critical stream preparation path.
    pub name: String,
    pub item_type: String,
    pub series_name: Option<String>,
    pub parent_index_number: Option<i32>,
    pub index_number: Option<i32>,
    pub premiere_date: Option<String>,
    pub play_count: i32,
    pub last_played_date: Option<String>,
    pub genres: Vec<String>,
    pub official_rating: Option<String>,
    pub community_rating: Option<f32>,
    pub critic_rating: Option<f32>,
    pub production_year: Option<i32>,
    /// The year `EndDate` falls in, for a finished Series -- `None` for a
    /// still-`Continuing` series or non-episodic item. docs/11 tier 1 item
    /// 10's year-range rule picks the display form from this and `status`.
    pub end_year: Option<i32>,
    /// `Status` ("Continuing"/"Ended") -- carried raw, not collapsed into
    /// [`Self::end_year`], so the UI can distinguish "still airing" from
    /// "ended, but no `EndDate`" for the year-range rule above.
    pub status: Option<String>,
    /// Studio names only -- nothing here needs a studio's id.
    pub studios: Vec<String>,
    pub overview: Option<String>,
    pub run_time_ticks: Option<i64>,
    pub container: Option<String>,
    /// Top ~12 cast/crew credits, server order (docs/11 tier 1 item 9);
    /// skip-no-portrait/absent-if-none is UI-side, this just carries what
    /// the server sent, capped.
    pub people: Vec<PersonInfo>,
    pub media_streams: Vec<MediaStreamInfo>,
    pub chapters: Vec<ChapterInfoFfi>,
    /// RFC3339 timestamp the server added this item to the library, same
    /// convention as [`Card::last_played_date`]. Requires `DateCreated`;
    /// `None` if omitted.
    pub date_created: Option<String>,
    /// The primary `MediaSource`'s file size in bytes, `None` if the
    /// server sent no media sources (requires the `MediaSources` field).
    pub size_bytes: Option<i64>,
    /// Total descendant item count (e.g. a Series' episode count across
    /// seasons), requires the `RecursiveItemCount` field.
    pub recursive_item_count: Option<i32>,
    /// Direct child count (e.g. a Series' season count), requires the
    /// `ChildCount` field.
    pub child_count: Option<i32>,
    /// Director name(s), extracted from the *full* people list before
    /// [`MAX_PEOPLE`] truncates it -- a large cast can push directors past
    /// the top-12 cap.
    pub directors: Vec<String>,
    /// Writer name(s) -- see [`Self::directors`], same before-the-cap reasoning.
    pub writers: Vec<String>,
    /// docs/19 §2: trailers stored beside the item; `0` when the server omits the count (it does
    /// unless `LocalTrailerCount` is requested).
    #[uniffi(default = 0)]
    pub local_trailer_count: i32,
    /// docs/19 §2: extras count, `0` when omitted; see [`Self::local_trailer_count`].
    #[uniffi(default = 0)]
    pub special_feature_count: i32,
    /// docs/19 §2: external trailer links (e.g. YouTube), server order, entries without a URL
    /// dropped.
    #[uniffi(default = [])]
    pub remote_trailers: Vec<RemoteTrailer>,
    /// docs/18 §6: whether this TV can play the item; `Unknown` until `get_item_detail`
    /// judges it (the mirror's first paint carries none).
    pub playability: Playability,
    /// docs/07 Several versions: the title's versions, server order; empty with only one.
    #[uniffi(default = [])]
    pub versions: Vec<VersionRow>,
}

/// docs/18 §6: the part of an item the Detail page names when it can't direct play.
#[derive(uniffi::Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayabilityReason {
    VideoCodec,
    VideoProfile,
    VideoLevel,
    Resolution,
    VideoRange,
    VideoBitrate,
    AudioCodec,
    NoServerTranscoding,
}

impl From<jellyfin_core::MissKind> for PlayabilityReason {
    fn from(kind: jellyfin_core::MissKind) -> Self {
        use jellyfin_core::MissKind;
        match kind {
            MissKind::VideoCodec => Self::VideoCodec,
            MissKind::VideoProfile => Self::VideoProfile,
            MissKind::VideoLevel => Self::VideoLevel,
            MissKind::Resolution => Self::Resolution,
            MissKind::VideoRange => Self::VideoRange,
            MissKind::VideoBitrate => Self::VideoBitrate,
            MissKind::AudioCodec => Self::AudioCodec,
        }
    }
}

/// docs/18 §6: what this TV does with an item under the playback mode in force. `value` is the
/// judged version's own value for `reason` (codec, profile, HDR label, bps, level, width or
/// height), `None` for a cap or a forbidden transcode.
#[derive(uniffi::Enum, Debug, Clone, PartialEq, Eq)]
pub enum Playability {
    DirectPlay,
    WillTranscode {
        reason: Option<PlayabilityReason>,
        value: Option<String>,
    },
    WontPlay {
        reason: PlayabilityReason,
        value: Option<String>,
    },
    Unknown,
}

/// docs/18 §1: what Play does with a file before its first frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UpFront {
    DirectPlay,
    Transcode,
    Refuse,
}

/// docs/18 §1.1: the one rule behind Play (`resolve_plan`) and the Detail cell ([`playability`]):
/// only what this TV can't play (`miss`) keeps a file from Direct Play. With Tolerate on, Auto
/// still tries any miss but a missing decoder.
pub(crate) fn up_front(
    quality: &crate::settings::PlaybackQuality,
    miss: Option<&jellyfin_core::ProfileMiss>,
    tolerate_mislabeled_levels: bool,
) -> UpFront {
    use crate::settings::PlaybackQuality;
    match (quality, miss) {
        (PlaybackQuality::Cap { .. }, _) => UpFront::Transcode,
        (_, None) => UpFront::DirectPlay,
        (PlaybackQuality::DirectPlay, Some(_)) => UpFront::Refuse,
        (PlaybackQuality::Auto, Some(miss))
            if tolerate_mislabeled_levels && miss.kind != jellyfin_core::MissKind::VideoCodec =>
        {
            UpFront::DirectPlay
        }
        (PlaybackQuality::Auto, Some(_)) => UpFront::Transcode,
    }
}

/// docs/18 §6: playability of an item whose versions are `sources`, judged against the very
/// `profile` the server is sent; `video_transcoding` is the account policy's flag, `None` when not
/// yet read. Playback takes the first direct-playable version, so one such version is enough.
pub(crate) fn playability(
    profile: &jellyfin_api::models::DeviceProfile,
    sources: &[jellyfin_api::models::MediaSourceInfo],
    quality: &crate::settings::PlaybackQuality,
    video_transcoding: Option<bool>,
    tolerate_mislabeled_levels: bool,
) -> Playability {
    use jellyfin_core::Verdict;
    let verdicts: Vec<_> = sources
        .iter()
        .map(|source| jellyfin_core::profile_miss(profile, source))
        .collect();
    if verdicts.iter().all(Verdict::is_blind) {
        return Playability::Unknown;
    }
    // A cap transcodes every file, so no miss matters to it.
    let judged = !matches!(quality, crate::settings::PlaybackQuality::Cap { .. });
    let pass = verdicts.contains(&Verdict::Pass);
    // Playback may pick a version with no codec to judge, so no miss is certain.
    if judged && !pass && verdicts.iter().any(Verdict::is_blind) {
        return Playability::Unknown;
    }
    let miss = verdicts.iter().find_map(|verdict| match verdict {
        Verdict::Miss(miss) if judged && !pass => Some(miss),
        _ => None,
    });
    let reason = miss.map(|miss| miss.kind.into());
    let value = miss.map(|miss| miss.value.clone());
    match up_front(quality, miss, tolerate_mislabeled_levels) {
        UpFront::DirectPlay => Playability::DirectPlay,
        UpFront::Transcode if video_transcoding != Some(false) => {
            Playability::WillTranscode { reason, value }
        }
        UpFront::Transcode | UpFront::Refuse => Playability::WontPlay {
            reason: reason.unwrap_or(PlayabilityReason::NoServerTranscoding),
            value,
        },
    }
}

/// One external trailer link from `RemoteTrailers`.
#[derive(uniffi::Record, Debug, Clone, PartialEq, Eq)]
pub struct RemoteTrailer {
    pub name: Option<String>,
    pub url: String,
}

impl TryFrom<&jellyfin_api::models::MediaUrl> for RemoteTrailer {
    type Error = ();

    fn try_from(media_url: &jellyfin_api::models::MediaUrl) -> Result<Self, Self::Error> {
        let url = media_url.url.clone().filter(|url| !url.trim().is_empty());
        Ok(RemoteTrailer {
            name: media_url.name.clone(),
            url: url.ok_or(())?,
        })
    }
}

/// One local trailer or special feature (docs/19 §2), as `/Items/{id}/LocalTrailers` and
/// `/SpecialFeatures` list them.
#[derive(uniffi::Record, Debug, Clone, PartialEq, Eq)]
pub struct ExtraItem {
    pub id: String,
    /// Verbatim from the server; empty when it sent none.
    pub name: String,
    /// The server's `ExtraType` string ("Trailer", "BehindTheScenes", ...), `None` when absent.
    pub extra_type: Option<String>,
    pub run_time_ticks: Option<i64>,
}

impl TryFrom<&jellyfin_api::models::BaseItemDto> for ExtraItem {
    type Error = ();

    fn try_from(dto: &jellyfin_api::models::BaseItemDto) -> Result<Self, Self::Error> {
        Ok(ExtraItem {
            id: dto.id.ok_or(())?.to_string(),
            name: dto.name.clone().unwrap_or_default(),
            extra_type: dto.extra_type.map(|kind| kind.to_string()),
            run_time_ticks: dto.run_time_ticks,
        })
    }
}

/// Cap on [`ItemDetail::people`].
const MAX_PEOPLE: usize = 12;

/// Names of every person in `people` whose `type_` is `kind`, server order
/// -- pulls [`ItemDetail::directors`]/[`ItemDetail::writers`] before
/// [`MAX_PEOPLE`] caps the list.
fn people_named_by_kind(
    people: &[jellyfin_api::models::BaseItemPerson],
    kind: jellyfin_api::models::PersonKind,
) -> Vec<String> {
    people
        .iter()
        .filter(|p| p.type_ == Some(kind))
        .filter_map(|p| p.name.clone())
        .collect()
}

impl From<&jellyfin_api::models::BaseItemDto> for ItemDetail {
    fn from(dto: &jellyfin_api::models::BaseItemDto) -> Self {
        use jellyfin_api::models::PersonKind;
        ItemDetail {
            id: dto.id.map(|id| id.to_string()).unwrap_or_default(),
            name: dto.name.clone().unwrap_or_default(),
            item_type: dto
                .type_
                .map(|kind| kind.to_string())
                .unwrap_or_else(|| "Unknown".to_string()),
            series_name: dto.series_name.clone(),
            parent_index_number: dto.parent_index_number,
            index_number: dto.index_number,
            premiere_date: dto.premiere_date.map(|date| date.to_rfc3339()),
            play_count: dto
                .user_data
                .as_ref()
                .and_then(|data| data.play_count)
                .unwrap_or(0),
            last_played_date: dto
                .user_data
                .as_ref()
                .and_then(|data| data.last_played_date)
                .map(|date| date.to_rfc3339()),
            genres: dto.genres.clone(),
            official_rating: dto.official_rating.clone(),
            community_rating: dto.community_rating,
            critic_rating: dto.critic_rating,
            production_year: dto.production_year,
            end_year: dto.end_date.map(|d| d.year()),
            status: dto.status.clone(),
            studios: dto.studios.iter().filter_map(|s| s.name.clone()).collect(),
            overview: dto.overview.clone(),
            run_time_ticks: dto.run_time_ticks,
            container: dto.container.clone(),
            people: dto
                .people
                .iter()
                .take(MAX_PEOPLE)
                .map(PersonInfo::from)
                .collect(),
            media_streams: dto
                .media_streams
                .iter()
                .map(MediaStreamInfo::from)
                .collect(),
            chapters: dto.chapters.iter().map(ChapterInfoFfi::from).collect(),
            date_created: dto.date_created.map(|d| d.to_rfc3339()),
            size_bytes: dto.media_sources.first().and_then(|source| source.size),
            recursive_item_count: dto.recursive_item_count,
            child_count: dto.child_count,
            directors: people_named_by_kind(&dto.people, PersonKind::Director),
            writers: people_named_by_kind(&dto.people, PersonKind::Writer),
            local_trailer_count: dto.local_trailer_count.unwrap_or(0),
            special_feature_count: dto.special_feature_count.unwrap_or(0),
            remote_trailers: dto
                .remote_trailers
                .iter()
                .filter_map(|media_url| RemoteTrailer::try_from(media_url).ok())
                .collect(),
            playability: Playability::Unknown,
            versions: Vec::new(),
        }
    }
}

/// Mirrors `jellyfin_api::models::MediaSegmentType` 1:1 except folding
/// `#[serde(other)]`'s `Unrecognized` into `Unknown`.
#[derive(uniffi::Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaSegmentKind {
    Unknown,
    Intro,
    Outro,
    Recap,
    Preview,
    Commercial,
}

impl From<jellyfin_api::models::MediaSegmentType> for MediaSegmentKind {
    fn from(kind: jellyfin_api::models::MediaSegmentType) -> Self {
        use jellyfin_api::models::MediaSegmentType;
        match kind {
            MediaSegmentType::Unknown | MediaSegmentType::Unrecognized => MediaSegmentKind::Unknown,
            MediaSegmentType::Intro => MediaSegmentKind::Intro,
            MediaSegmentType::Outro => MediaSegmentKind::Outro,
            MediaSegmentType::Recap => MediaSegmentKind::Recap,
            MediaSegmentType::Preview => MediaSegmentKind::Preview,
            MediaSegmentType::Commercial => MediaSegmentKind::Commercial,
        }
    }
}

/// One skip-intro/credits marker (docs/12-osd-ux-spec.md). `start_ticks`/
/// `end_ticks` default to `0` when the server omits either -- a missing
/// bound is more useful as "0" than forcing `Option` everywhere.
#[derive(uniffi::Record, Debug, Clone, Copy, PartialEq, Eq)]
pub struct MediaSegment {
    pub segment_type: MediaSegmentKind,
    pub start_ticks: i64,
    pub end_ticks: i64,
}

impl From<jellyfin_api::models::MediaSegmentDto> for MediaSegment {
    fn from(dto: jellyfin_api::models::MediaSegmentDto) -> Self {
        MediaSegment {
            segment_type: dto
                .type_
                .map(MediaSegmentKind::from)
                .unwrap_or(MediaSegmentKind::Unknown),
            start_ticks: dto.start_ticks.unwrap_or(0),
            end_ticks: dto.end_ticks.unwrap_or(0),
        }
    }
}

/// Mirrors `media_cache::Sort` 1:1.
#[derive(uniffi::Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortOrder {
    NameAsc,
    DateCreatedDesc,
    PremiereDateDesc,
    IndexNumber,
}

impl From<SortOrder> for media_cache::Sort {
    fn from(sort: SortOrder) -> Self {
        match sort {
            SortOrder::NameAsc => media_cache::Sort::NameAsc,
            SortOrder::DateCreatedDesc => media_cache::Sort::DateCreatedDesc,
            SortOrder::PremiereDateDesc => media_cache::Sort::PremiereDateDesc,
            SortOrder::IndexNumber => media_cache::Sort::IndexNumber,
        }
    }
}

// ---- Library sort/filter (docs/16-library-sort-filter.md §1.3/§2.1/§3) --
//
// One-to-one uniffi mirrors of `media_cache`'s own (non-FFI) grid types,
// same convention as `settings.rs`'s `SubtitleModeSetting`/`LanguageSettings`.
// `serde`/`Default` derives are needed here because [`LibraryGridPrefs`] is
// persisted to `library_grid_prefs.json`.

/// The library grid's sortable fields -- mirrors `media_cache::GridSortField`
/// 1:1. `#[default]` on `Name` matches docs/16's default sort (Name A->Z).
#[derive(
    uniffi::Enum, Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub enum GridSortField {
    #[default]
    Name,
    DateAdded,
    Year,
    Runtime,
}

impl From<GridSortField> for media_cache::GridSortField {
    fn from(field: GridSortField) -> Self {
        match field {
            GridSortField::Name => media_cache::GridSortField::Name,
            GridSortField::DateAdded => media_cache::GridSortField::DateAdded,
            GridSortField::Year => media_cache::GridSortField::Year,
            GridSortField::Runtime => media_cache::GridSortField::Runtime,
        }
    }
}

impl From<media_cache::GridSortField> for GridSortField {
    fn from(field: media_cache::GridSortField) -> Self {
        match field {
            media_cache::GridSortField::Name => GridSortField::Name,
            media_cache::GridSortField::DateAdded => GridSortField::DateAdded,
            media_cache::GridSortField::Year => GridSortField::Year,
            media_cache::GridSortField::Runtime => GridSortField::Runtime,
        }
    }
}

/// One field plus direction -- mirrors `media_cache::GridSort` 1:1.
/// Default (`Name`, `descending: false`) is docs/16's stated default.
#[derive(
    uniffi::Record, Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct GridSort {
    #[serde(default)]
    pub field: GridSortField,
    #[serde(default)]
    pub descending: bool,
}

impl From<GridSort> for media_cache::GridSort {
    fn from(sort: GridSort) -> Self {
        media_cache::GridSort {
            field: sort.field.into(),
            descending: sort.descending,
        }
    }
}

impl From<media_cache::GridSort> for GridSort {
    fn from(sort: media_cache::GridSort) -> Self {
        GridSort {
            field: sort.field.into(),
            descending: sort.descending,
        }
    }
}

/// §2.2's Watched filter -- mirrors `media_cache::WatchedFilter` 1:1.
/// "Never started" (`Unwatched`) is distinct from `HasUnwatched` ("not finished").
#[derive(
    uniffi::Enum, Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub enum WatchedFilter {
    #[default]
    Any,
    Unwatched,
    HasUnwatched,
    Watched,
}

impl From<WatchedFilter> for media_cache::WatchedFilter {
    fn from(filter: WatchedFilter) -> Self {
        match filter {
            WatchedFilter::Any => media_cache::WatchedFilter::Any,
            WatchedFilter::Unwatched => media_cache::WatchedFilter::Unwatched,
            WatchedFilter::HasUnwatched => media_cache::WatchedFilter::HasUnwatched,
            WatchedFilter::Watched => media_cache::WatchedFilter::Watched,
        }
    }
}

impl From<media_cache::WatchedFilter> for WatchedFilter {
    fn from(filter: media_cache::WatchedFilter) -> Self {
        match filter {
            media_cache::WatchedFilter::Any => WatchedFilter::Any,
            media_cache::WatchedFilter::Unwatched => WatchedFilter::Unwatched,
            media_cache::WatchedFilter::HasUnwatched => WatchedFilter::HasUnwatched,
            media_cache::WatchedFilter::Watched => WatchedFilter::Watched,
        }
    }
}

/// TV Shows' Continuing/Ended chip (§2.2) -- mirrors
/// `media_cache::StatusFilter` 1:1.
#[derive(
    uniffi::Enum, Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub enum StatusFilter {
    #[default]
    Any,
    Continuing,
    Ended,
}

impl From<StatusFilter> for media_cache::StatusFilter {
    fn from(filter: StatusFilter) -> Self {
        match filter {
            StatusFilter::Any => media_cache::StatusFilter::Any,
            StatusFilter::Continuing => media_cache::StatusFilter::Continuing,
            StatusFilter::Ended => media_cache::StatusFilter::Ended,
        }
    }
}

impl From<media_cache::StatusFilter> for StatusFilter {
    fn from(filter: media_cache::StatusFilter) -> Self {
        match filter {
            media_cache::StatusFilter::Any => StatusFilter::Any,
            media_cache::StatusFilter::Continuing => StatusFilter::Continuing,
            media_cache::StatusFilter::Ended => StatusFilter::Ended,
        }
    }
}

/// The Years panel's decade buckets (§2.2/§4.3) -- mirrors
/// `media_cache::Decade` 1:1. `#[default]` on `D2020s` is arbitrary, reached
/// only through [`GridFilters::decade`]'s `Option` (default `None`).
#[derive(
    uniffi::Enum, Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub enum Decade {
    #[default]
    D2020s,
    D2010s,
    D2000s,
    D1990s,
    D1980s,
    Older,
}

impl From<Decade> for media_cache::Decade {
    fn from(decade: Decade) -> Self {
        match decade {
            Decade::D2020s => media_cache::Decade::D2020s,
            Decade::D2010s => media_cache::Decade::D2010s,
            Decade::D2000s => media_cache::Decade::D2000s,
            Decade::D1990s => media_cache::Decade::D1990s,
            Decade::D1980s => media_cache::Decade::D1980s,
            Decade::Older => media_cache::Decade::Older,
        }
    }
}

impl From<media_cache::Decade> for Decade {
    fn from(decade: media_cache::Decade) -> Self {
        match decade {
            media_cache::Decade::D2020s => Decade::D2020s,
            media_cache::Decade::D2010s => Decade::D2010s,
            media_cache::Decade::D2000s => Decade::D2000s,
            media_cache::Decade::D1990s => Decade::D1990s,
            media_cache::Decade::D1980s => Decade::D1980s,
            media_cache::Decade::Older => Decade::Older,
        }
    }
}

/// The strip's full filter state (§2.2), ANDed together -- mirrors
/// `media_cache::GridFilters` 1:1. A stale "has_unwatched" key from an older
/// `library_grid_prefs.json` is dropped by serde's unknown-field default.
#[derive(
    uniffi::Record, Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
#[serde(default)]
pub struct GridFilters {
    pub watched: WatchedFilter,
    pub genre: Option<String>,
    pub decade: Option<Decade>,
    pub status: StatusFilter,
    /// Exact item type (`"Movie"`, `"Series"`, ...): the Favorites grid's type chips
    /// (docs/16 §2.7). `None` = every type.
    #[uniffi(default = None)]
    pub item_type: Option<String>,
    /// docs/16 §2.2: an absolute epoch-ms deadline; only rows whose runtime left ends by then.
    #[uniffi(default = None)]
    pub ends_by_ms: Option<i64>,
}

impl GridFilters {
    /// The mirror's filters with `ends_by_ms` read against `now_ms`, the export's one clock read
    /// (ms to 100 ns ticks); a deadline not after now filters nothing, so a restored grid is
    /// never empty.
    pub(crate) fn at(&self, now_ms: i64) -> media_cache::GridFilters {
        media_cache::GridFilters {
            watched: self.watched.into(),
            genre: self.genre.clone(),
            decade: self.decade.map(Into::into),
            status: self.status.into(),
            item_type: self.item_type.clone(),
            max_remaining_ticks: self
                .ends_by_ms
                .filter(|&ends| ends > now_ms)
                .map(|ends| ends.saturating_sub(now_ms).saturating_mul(10_000)),
        }
    }
}

/// [`crate::JellybeamCore::library_grid_counts`]'s result (§2.3) -- mirrors
/// `media_cache::GridCounts` 1:1.
#[derive(
    uniffi::Record, Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct GridCounts {
    pub filtered: u64,
    pub total: u64,
}

impl From<media_cache::GridCounts> for GridCounts {
    fn from(counts: media_cache::GridCounts) -> Self {
        GridCounts {
            filtered: counts.filtered,
            total: counts.total,
        }
    }
}

/// One bucket of [`crate::JellybeamCore::library_grid_groups`]'s result
/// (§2.4) -- mirrors `media_cache::GridGroup` 1:1.
#[derive(
    uniffi::Record, Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct GridGroup {
    pub key: String,
    pub count: u64,
}

impl From<media_cache::GridGroup> for GridGroup {
    fn from(group: media_cache::GridGroup) -> Self {
        GridGroup {
            key: group.key,
            count: group.count,
        }
    }
}

/// docs/feature-dev/music-design-brief.md §1, handoff §4 D: which songs a song list shows --
/// mirrors `media_cache::SongSource` 1:1; each source fixes its own order.
#[derive(uniffi::Enum, Debug, Clone, PartialEq, Eq)]
pub enum SongSource {
    All { view_id: String },
    Favorites { view_id: String },
    RecentlyPlayed { view_id: String },
    Genre { view_id: String, genre: String },
    Artist { artist_id: String, sort: GridSort },
}

impl From<SongSource> for media_cache::SongSource {
    fn from(source: SongSource) -> Self {
        match source {
            SongSource::All { view_id } => Self::All { view_id },
            SongSource::Favorites { view_id } => Self::Favorites { view_id },
            SongSource::RecentlyPlayed { view_id } => Self::RecentlyPlayed { view_id },
            SongSource::Genre { view_id, genre } => Self::Genre { view_id, genre },
            SongSource::Artist { artist_id, sort } => Self::Artist {
                artist_id,
                sort: sort.into(),
            },
        }
    }
}

/// Handoff §4 A: the Artists tab toggle -- mirrors `media_cache::ArtistScope` 1:1.
#[derive(uniffi::Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtistScope {
    AlbumArtists,
    All,
}

impl From<ArtistScope> for media_cache::ArtistScope {
    fn from(scope: ArtistScope) -> Self {
        match scope {
            ArtistScope::AlbumArtists => Self::AlbumArtists,
            ArtistScope::All => Self::All,
        }
    }
}

/// One artist -- mirrors `media_cache::MusicArtistRow` 1:1; `name` verbatim, `sort_name`
/// and `primary_tag` `None` for a per-track performer with no mirrored artist row.
#[derive(uniffi::Record, Debug, Clone, PartialEq, Eq)]
pub struct MusicArtistRow {
    pub id: String,
    pub name: String,
    pub sort_name: Option<String>,
    pub primary_tag: Option<String>,
    pub album_count: u64,
    pub appears_on_count: u64,
    pub song_count: u64,
    pub runtime_ticks: i64,
}

impl From<media_cache::MusicArtistRow> for MusicArtistRow {
    fn from(row: media_cache::MusicArtistRow) -> Self {
        MusicArtistRow {
            id: row.id,
            name: row.name,
            sort_name: row.sort_name,
            primary_tag: row.primary_tag,
            album_count: row.album_count,
            appears_on_count: row.appears_on_count,
            song_count: row.song_count,
            runtime_ticks: row.runtime_ticks,
        }
    }
}

/// One genre of a music view, name verbatim -- mirrors `media_cache::MusicGenreRow` 1:1.
#[derive(uniffi::Record, Debug, Clone, PartialEq, Eq)]
pub struct MusicGenreRow {
    pub name: String,
    pub album_count: u64,
    pub song_count: u64,
}

impl From<media_cache::MusicGenreRow> for MusicGenreRow {
    fn from(row: media_cache::MusicGenreRow) -> Self {
        MusicGenreRow {
            name: row.name,
            album_count: row.album_count,
            song_count: row.song_count,
        }
    }
}

/// An album header's counts -- mirrors `media_cache::AlbumSummary` 1:1.
#[derive(uniffi::Record, Debug, Clone, Copy, PartialEq, Eq)]
pub struct AlbumSummary {
    pub track_count: u64,
    pub disc_count: u64,
    pub runtime_ticks: i64,
}

impl From<media_cache::AlbumSummary> for AlbumSummary {
    fn from(summary: media_cache::AlbumSummary) -> Self {
        AlbumSummary {
            track_count: summary.track_count,
            disc_count: summary.disc_count,
            runtime_ticks: summary.runtime_ticks,
        }
    }
}

/// §5: the whole per-library persisted grid state, keyed by view id in
/// `crate::library_prefs`'s on-disk map. This crate's own record, not a
/// mirror -- `media_cache` has no persistence concept of its own.
#[derive(
    uniffi::Record, Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
#[serde(default)]
pub struct LibraryGridPrefs {
    pub sort: GridSort,
    pub filters: GridFilters,
}

/// Sort for [`crate::object::JellybeamCore::live_children`] -- no mirror-side
/// counterpart. `ServerOrder` sends no `sortBy`/`sortOrder` at all.
#[derive(uniffi::Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveSort {
    /// No `sortBy`/`sortOrder` sent -- whatever order the server/plugin
    /// returns.
    ServerOrder,
    /// `SortBy=SortName&SortOrder=Ascending`.
    NameAsc,
    /// `SortBy=PremiereDate&SortOrder=Descending`.
    NewestFirst,
}

/// The per-account half of every image URL (`jellyfin_api::JellyfinClient::image_url`), so Kotlin
/// formats card art URLs itself instead of crossing FFI per card. `epoch` is the account epoch the
/// pair belongs to (docs/18 §2.1); drop it when that epoch moves. `token` is a credential: never
/// log or persist it.
#[derive(uniffi::Record, Clone, PartialEq, Eq)]
pub struct ImageUrlPrefix {
    pub epoch: u64,
    pub base_url: String,
    pub token: String,
}

impl std::fmt::Debug for ImageUrlPrefix {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ImageUrlPrefix")
            .field("epoch", &self.epoch)
            .field("base_url", &self.base_url)
            .field("token", &"<redacted>")
            .finish()
    }
}

/// Mirrors `jellyfin_api::ImageKind` 1:1 -- the three kinds
/// `JellyfinClient::image_url` accepts.
#[derive(uniffi::Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageKind {
    Primary,
    Backdrop,
    Thumb,
}

impl From<ImageKind> for jellyfin_api::ImageKind {
    fn from(kind: ImageKind) -> Self {
        match kind {
            ImageKind::Primary => jellyfin_api::ImageKind::Primary,
            ImageKind::Backdrop => jellyfin_api::ImageKind::Backdrop,
            ImageKind::Thumb => jellyfin_api::ImageKind::Thumb,
        }
    }
}

/// Mirrors `jellyfin_core::VideoCodec` 1:1 -- codecs a probed `MediaCodec`
/// decoder can be advertised for (see [`VideoCaps`]).
#[derive(uniffi::Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoCodecId {
    H264,
    Hevc,
    Av1,
    Vp8,
    Vp9,
    Mpeg2Video,
    Vc1,
}

impl From<VideoCodecId> for jellyfin_core::VideoCodec {
    fn from(codec: VideoCodecId) -> Self {
        match codec {
            VideoCodecId::H264 => jellyfin_core::VideoCodec::H264,
            VideoCodecId::Hevc => jellyfin_core::VideoCodec::Hevc,
            VideoCodecId::Av1 => jellyfin_core::VideoCodec::Av1,
            VideoCodecId::Vp8 => jellyfin_core::VideoCodec::Vp8,
            VideoCodecId::Vp9 => jellyfin_core::VideoCodec::Vp9,
            VideoCodecId::Mpeg2Video => jellyfin_core::VideoCodec::Mpeg2Video,
            VideoCodecId::Vc1 => jellyfin_core::VideoCodec::Vc1,
        }
    }
}

/// Mirrors `jellyfin_core::VideoCodecCaps` 1:1 -- see that struct's own
/// field docs in `jellyfin-core`.
#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct ProfileLevelCaps {
    pub profile: String,
    pub max_level: i32,
}

#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct VideoCaps {
    pub codec: VideoCodecId,
    pub profiles: Vec<String>,
    pub max_level: Option<i32>,
    pub profile_levels: Vec<ProfileLevelCaps>,
    pub max_width: Option<u32>,
    pub max_height: Option<u32>,
    pub unsupported_video_ranges: Vec<String>,
}

impl From<VideoCaps> for jellyfin_core::VideoCodecCaps {
    fn from(caps: VideoCaps) -> Self {
        jellyfin_core::VideoCodecCaps {
            codec: caps.codec.into(),
            profiles: caps.profiles,
            max_level: caps.max_level,
            profile_levels: caps
                .profile_levels
                .into_iter()
                .map(|level| jellyfin_core::VideoProfileLevel {
                    profile: level.profile,
                    max_level: level.max_level,
                })
                .collect(),
            max_width: caps.max_width,
            max_height: caps.max_height,
            unsupported_video_ranges: caps.unsupported_video_ranges,
        }
    }
}

/// Mirrors `jellyfin_core::AndroidTvCaps` 1:1 plus the volume fact remote control advertises,
/// passed to [`crate::JellybeamCore::set_device_caps`]; never calling it gets
/// `jellyfin_core`'s conservative baseline floor.
#[derive(uniffi::Record, Debug, Clone, PartialEq, Default)]
pub struct DeviceCaps {
    pub max_streaming_bitrate: Option<u32>,
    pub video: Vec<VideoCaps>,
    /// docs/31 §4.4: `!AudioManager.isVolumeFixed`; false until the probe says otherwise.
    #[uniffi(default = false)]
    pub volume_adjustable: bool,
}

impl From<DeviceCaps> for jellyfin_core::AndroidTvCaps {
    fn from(caps: DeviceCaps) -> Self {
        jellyfin_core::AndroidTvCaps {
            max_streaming_bitrate: caps.max_streaming_bitrate,
            video: caps.video.into_iter().map(Into::into).collect(),
        }
    }
}

/// Mirrors `playback_policy::trickplay::TrickplayMeta` 1:1 -- the manifest
/// entry `prepare_playback` resolved. `None` on [`PlaybackPlan::trickplay`]
/// means no usable manifest yet, never fatal to playback.
#[derive(uniffi::Record, Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrickplayMetaFfi {
    pub width: u32,
    pub height: u32,
    pub tile_width: u32,
    pub tile_height: u32,
    pub interval_ms: u32,
    pub thumbnail_count: u32,
}

impl From<playback_policy::trickplay::TrickplayMeta> for TrickplayMetaFfi {
    fn from(meta: playback_policy::trickplay::TrickplayMeta) -> Self {
        TrickplayMetaFfi {
            width: meta.width,
            height: meta.height,
            tile_width: meta.tile_width,
            tile_height: meta.tile_height,
            interval_ms: meta.interval_ms,
            thumbnail_count: meta.thumbnail_count,
        }
    }
}

impl From<TrickplayMetaFfi> for playback_policy::trickplay::TrickplayMeta {
    fn from(meta: TrickplayMetaFfi) -> Self {
        playback_policy::trickplay::TrickplayMeta {
            width: meta.width,
            height: meta.height,
            tile_width: meta.tile_width,
            tile_height: meta.tile_height,
            interval_ms: meta.interval_ms,
            thumbnail_count: meta.thumbnail_count,
        }
    }
}

/// Mirrors `playback_policy::trickplay::TrickplayTile` 1:1, returned by
/// [`crate::trickplay_locate`]. `x`/`y` are this thumbnail's top-left pixel
/// offset within sheet `image_index`.
#[derive(uniffi::Record, Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrickplayTileFfi {
    pub image_index: u32,
    pub x: u32,
    pub y: u32,
}

impl From<playback_policy::trickplay::TrickplayTile> for TrickplayTileFfi {
    fn from(tile: playback_policy::trickplay::TrickplayTile) -> Self {
        TrickplayTileFfi {
            image_index: tile.image_index,
            x: tile.x,
            y: tile.y,
        }
    }
}

/// docs/18-playback-quality.md §2: which endpoint [`PlaybackPlan::url`]
/// actually is. `DirectPlay` covers both a genuine agreement and an
/// attempt-anyway plan ([`PlaybackPlan::server_verdict`] tells them apart).
/// `Transcode` comes from Cap mode, Auto's codec corroboration, or
/// `prepare_transcode_fallback` -- never from `DirectPlay` mode, which
/// refuses outright instead.
#[derive(uniffi::Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayMethodFfi {
    DirectPlay,
    Transcode,
}

/// One sidecar subtitle the picker can offer (docs/18-playback-quality.md §3.2). Descriptor only:
/// nothing is fetched at prepare time; Kotlin asks for the text via
/// [`crate::JellybeamCore::fetch_external_subtitle`] when the track is chosen.
#[derive(uniffi::Record, Debug, Clone, PartialEq, Eq)]
pub struct ExternalSubtitleFfi {
    /// Server `MediaStream.Index`; the fetch key.
    pub index: i32,
    /// Lowercased server codec name (`srt`, `subrip`, `vtt`, `webvtt`, `ass`, `ssa`, `ttml`).
    pub codec: String,
    pub language: Option<String>,
    pub display_title: Option<String>,
    pub is_default: bool,
    pub is_forced: bool,
    /// docs/12 §16: the server's SDH flag; Media3 has no such flag for a file's tracks.
    #[uniffi(default = false)]
    pub hearing_impaired: bool,
}

/// A sidecar's authed URL plus its descriptor. Deliberately not `Debug`: `url` embeds the token.
pub(crate) struct ExternalSubtitleSource {
    pub url: String,
    pub track: ExternalSubtitleFfi,
}

/// docs/18 §3.2: the current playback session's sidecars, so a fetch can never reach another
/// session's file.
pub(crate) struct SessionSidecars {
    pub play_session_id: String,
    pub sources: Vec<ExternalSubtitleSource>,
}

impl SessionSidecars {
    /// The authed URL for `index` in session `play_session_id`, or `None` when stale or unknown.
    pub(crate) fn url_for(&self, play_session_id: &str, index: i32) -> Option<&str> {
        if self.play_session_id != play_session_id {
            return None;
        }
        self.sources
            .iter()
            .find(|s| s.track.index == index)
            .map(|s| s.url.as_str())
    }
}

/// docs/18 §3.2: one sidecar fetch's deadline.
pub(crate) const SUBTITLE_FETCH_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);
/// docs/18 §3.2: larger sidecars are refused (real subtitle files are tens of KiB).
pub(crate) const SUBTITLE_MAX_BYTES: usize = 2 * 1024 * 1024;

/// Short failure class for the drop log; the error text itself could echo a URL.
pub(crate) const fn subtitle_failure_kind(err: &jellyfin_api::ApiError) -> &'static str {
    match err {
        jellyfin_api::ApiError::Status { .. } => "status",
        jellyfin_api::ApiError::Transport(_) => "transport",
        jellyfin_api::ApiError::Decode(_) => "body",
        jellyfin_api::ApiError::Unauthorized { .. } => "unauthorized",
    }
}

/// docs/18 §3.2: the profile's `External` formats. Bitmaps can't be parsed; ASS/SSA is offered
/// only where Direct Play may answer, and read a line at a time, or whole by the styled overlay.
const SIDELOADABLE_SUBTITLE_CODECS: &[&str] =
    &["srt", "subrip", "vtt", "webvtt", "ttml", "ass", "ssa"];

/// docs/18 §3.2: the chosen source's sidecar text subtitles, unfetched. `resolve_url` turns
/// a `DeliveryUrl` into an authed absolute URL (`None` drops the track).
pub(crate) fn external_subtitles_of(
    source: &jellyfin_api::models::MediaSourceInfo,
    resolve_url: impl Fn(&str) -> Option<String>,
) -> Vec<ExternalSubtitleSource> {
    use jellyfin_api::models::{MediaStreamType, SubtitleDeliveryMethod};
    source
        .media_streams
        .iter()
        .filter(|s| s.type_ == Some(MediaStreamType::Subtitle))
        // Only real sidecar files: an embedded track the server offers as External would be
        // extracted from the whole file on demand, stalling startup and making seeks restart.
        .filter(|s| s.is_external == Some(true))
        // Embed/Hls/Encode/Drop means the server is not serving a sidecar for this track.
        .filter(|s| {
            matches!(
                s.delivery_method,
                None | Some(SubtitleDeliveryMethod::External)
            )
        })
        .filter_map(|s| {
            let codec = s.codec.as_deref()?.to_ascii_lowercase();
            if !SIDELOADABLE_SUBTITLE_CODECS.contains(&codec.as_str()) {
                return None;
            }
            let url = resolve_url(s.delivery_url.as_deref().filter(|u| !u.is_empty())?)?;
            Some(ExternalSubtitleSource {
                url,
                track: ExternalSubtitleFfi {
                    index: s.index?,
                    codec,
                    language: s.language.clone().filter(|l| !l.is_empty()),
                    display_title: s.display_title.clone().filter(|t| !t.is_empty()),
                    is_default: s.is_default.unwrap_or(false),
                    is_forced: s.is_forced.unwrap_or(false),
                    hearing_impaired: s.is_hearing_impaired == Some(true),
                },
            })
        })
        .collect()
}

/// docs/18 §3.1: one subtitle stream a transcode can name, by its server index.
#[derive(uniffi::Record, Debug, Clone, PartialEq, Eq)]
pub struct EmbeddedSubtitleFfi {
    pub index: i32,
    pub language: Option<String>,
    pub title: Option<String>,
    pub forced: bool,
    /// The file's default flag: what the transcode burns in when no stream is named.
    pub default: bool,
    pub codec: Option<String>,
    /// The server's label, which names the stream's rendition in an HLS manifest (docs/18 §3.1).
    #[uniffi(default = None)]
    pub display_title: Option<String>,
    /// How the server delivers the stream under this plan; `None` when it said nothing known.
    #[uniffi(default = None)]
    pub delivery: Option<SubtitleDeliveryFfi>,
    /// docs/12 §16: the server's SDH flag; Media3 has no such flag for a file's tracks.
    #[uniffi(default = false)]
    pub hearing_impaired: bool,
}

/// docs/18 §3.1: the server's `DeliveryMethod` for one subtitle stream.
#[derive(uniffi::Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubtitleDeliveryFfi {
    /// Inside the container the player reads.
    Embed,
    /// A WebVTT rendition in the transcode's HLS manifest.
    Hls,
    /// Burned into the transcoded video.
    Encode,
    /// A file fetched on its own (`DeliveryUrl`).
    External,
    /// Not delivered at all.
    Drop,
}

/// The source's embedded streams, plus sidecars the transcode puts in its manifest: both are
/// shown by naming their index in a negotiation (docs/18 §3.1).
pub(crate) fn embedded_subtitles_of(
    source: &jellyfin_api::models::MediaSourceInfo,
) -> Vec<EmbeddedSubtitleFfi> {
    use jellyfin_api::models::{MediaStreamType, SubtitleDeliveryMethod};
    source
        .media_streams
        .iter()
        .filter(|s| s.type_ == Some(MediaStreamType::Subtitle))
        .filter(|s| {
            s.is_external != Some(true) || s.delivery_method == Some(SubtitleDeliveryMethod::Hls)
        })
        .filter_map(|s| {
            Some(EmbeddedSubtitleFfi {
                index: s.index?,
                language: s.language.clone(),
                title: s.title.clone(),
                forced: s.is_forced == Some(true),
                hearing_impaired: s.is_hearing_impaired == Some(true),
                default: s.is_default == Some(true),
                codec: s.codec.clone(),
                display_title: s.display_title.clone().filter(|t| !t.is_empty()),
                delivery: s.delivery_method.and_then(|method| match method {
                    SubtitleDeliveryMethod::Embed => Some(SubtitleDeliveryFfi::Embed),
                    SubtitleDeliveryMethod::Hls => Some(SubtitleDeliveryFfi::Hls),
                    SubtitleDeliveryMethod::Encode => Some(SubtitleDeliveryFfi::Encode),
                    SubtitleDeliveryMethod::External => Some(SubtitleDeliveryFfi::External),
                    SubtitleDeliveryMethod::Drop => Some(SubtitleDeliveryFfi::Drop),
                    SubtitleDeliveryMethod::Unrecognized => None,
                }),
            })
        })
        .collect()
}

/// docs/18 §3.1: one audio stream of the source, named by its server index when a transcode is
/// renegotiated with it.
#[derive(uniffi::Record, Debug, Clone, PartialEq, Eq)]
pub struct AudioStreamFfi {
    pub index: i32,
    /// The server's label, shown verbatim (docs/05: server names are never prettified).
    pub display_title: Option<String>,
    /// The stream's own title, which the player reports too, so a choice matches across Direct Play and transcode.
    #[uniffi(default = None)]
    pub title: Option<String>,
    pub language: Option<String>,
    pub codec: Option<String>,
    pub channels: Option<i32>,
    pub is_default: bool,
}

/// docs/18 §3.1: the source's audio streams that carry a server index, in server order.
pub(crate) fn audio_streams_of(
    source: &jellyfin_api::models::MediaSourceInfo,
) -> Vec<AudioStreamFfi> {
    source
        .media_streams
        .iter()
        .filter(|s| s.type_ == Some(jellyfin_api::models::MediaStreamType::Audio))
        .filter_map(|s| {
            Some(AudioStreamFfi {
                index: s.index?,
                display_title: s.display_title.clone().filter(|t| !t.is_empty()),
                title: s.title.clone().filter(|t| !t.is_empty()),
                language: s.language.clone().filter(|l| !l.is_empty()),
                codec: s.codec.clone(),
                channels: s.channels,
                is_default: s.is_default == Some(true),
            })
        })
        .collect()
}

/// docs/18 §3.1: the audio stream a transcode carries -- the URL's own `AudioStreamIndex`, else the
/// one the negotiation named, else the source's default; `None` for Direct Play, whose file holds
/// every stream for the player to pick.
pub(crate) fn delivered_audio_index(
    play_method: PlayMethodFfi,
    url: &str,
    requested: Option<i32>,
    source: &jellyfin_api::models::MediaSourceInfo,
) -> Option<i32> {
    match play_method {
        PlayMethodFfi::Transcode => url_param(url, "AudioStreamIndex")
            .and_then(|v| v.parse().ok())
            .filter(|index: &i32| *index >= 0)
            .or(requested)
            .or(source.default_audio_stream_index),
        PlayMethodFfi::DirectPlay => None,
    }
}

/// One query parameter of `url`, matched case-insensitively.
fn url_param<'a>(url: &'a str, name: &str) -> Option<&'a str> {
    url.split_once('?')?.1.split('&').find_map(|pair| {
        let (key, value) = pair.split_once('=')?;
        key.eq_ignore_ascii_case(name).then_some(value)
    })
}

/// docs/18 §3.1: the subtitle index a transcode URL burns in. Both parameters are needed: a
/// `SubtitleStreamIndex=-1` negotiation still says `SubtitleMethod=Encode` with no index.
pub(crate) fn burned_subtitle_index(url: &str) -> Option<i32> {
    url_subtitle_index(url).filter(|_| {
        url_param(url, "SubtitleMethod").is_some_and(|m| m.eq_ignore_ascii_case("Encode"))
    })
}

/// The subtitle index `url` names (`SubtitleStreamIndex` ≥ 0), whatever the method.
fn url_subtitle_index(url: &str) -> Option<i32> {
    url_param(url, "SubtitleStreamIndex")?
        .parse()
        .ok()
        .filter(|index: &i32| *index >= 0)
}

/// docs/18 §3.1: how a transcode delivers one row of its canonical track list.
#[derive(uniffi::Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackDeliveryFfi {
    /// A WebVTT rendition in the transcode's HLS manifest.
    Rendition,
    /// Burned into the video; only a renegotiation removes it.
    Burned,
    /// A stream the transcode shows only once a renegotiation names it.
    NeedsNegotiation,
    /// A sidecar file the player fetches on its own.
    Sidecar,
    /// The one audio stream the transcode carries.
    DeliveredAudio,
    /// An audio stream the transcode delivers only once a renegotiation names it.
    SourceAudio,
}

/// docs/18 §3.1: one row of a transcode's canonical track list, keyed by its server stream
/// index; the policy reads these rows and the picker shows them, so both see one list.
#[derive(uniffi::Record, Debug, Clone, PartialEq, Eq)]
pub struct TrackRowFfi {
    pub kind: TrackKindFfi,
    pub stream_index: i32,
    /// The stream's own title (a sidecar's label), which Media3 reports too.
    pub title: Option<String>,
    /// The server's label, shown verbatim (docs/05).
    pub display_title: Option<String>,
    pub lang: Option<String>,
    pub codec: Option<String>,
    pub is_default: bool,
    pub is_forced: bool,
    pub is_hearing_impaired: bool,
    pub delivery: TrackDeliveryFfi,
    /// The delivered audio stream or the burned subtitle: what plays without a renegotiation.
    pub is_selected: bool,
}

impl From<&TrackRowFfi> for playback_policy::tracks::Track {
    fn from(row: &TrackRowFfi) -> Self {
        playback_policy::tracks::Track {
            id: i64::from(row.stream_index),
            kind: row.kind.into(),
            title: row.title.clone(),
            lang: row.lang.clone(),
            codec: row.codec.clone(),
            default: row.is_default,
            selected: row.is_selected,
            forced: row.is_forced,
            hearing_impaired: row.is_hearing_impaired,
        }
    }
}

/// docs/18 §3.1: a transcode's canonical track list -- audio, then the subtitle streams a
/// negotiation can name, then sidecars, each in server order as Direct Play lists them. The
/// delivered audio (`requested` when `url` names none) and the burned stream are selected; Hls
/// streams are renditions only while `url` names one, since the manifest then carries them all.
pub(crate) fn transcode_track_rows(
    source: &jellyfin_api::models::MediaSourceInfo,
    url: &str,
    requested: Option<i32>,
    sidecars: &[ExternalSubtitleFfi],
) -> Vec<TrackRowFfi> {
    let delivered = delivered_audio_index(PlayMethodFfi::Transcode, url, requested, source);
    let burned = burned_subtitle_index(url);
    let streams: Vec<EmbeddedSubtitleFfi> = embedded_subtitles_of(source)
        .into_iter()
        // A stream offered as External here is embedded; the transcode profile shows it too.
        .filter(|s| {
            matches!(
                s.delivery,
                Some(
                    SubtitleDeliveryFfi::Hls
                        | SubtitleDeliveryFfi::Encode
                        | SubtitleDeliveryFfi::External
                )
            )
        })
        .collect();
    let manifest_text = burned.is_none()
        && url_subtitle_index(url).is_some_and(|named| {
            streams
                .iter()
                .any(|s| s.index == named && s.delivery == Some(SubtitleDeliveryFfi::Hls))
        });
    let audio = audio_streams_of(source).into_iter().map(|a| {
        let selected = Some(a.index) == delivered;
        TrackRowFfi {
            kind: TrackKindFfi::Audio,
            stream_index: a.index,
            title: a.title,
            display_title: a.display_title,
            lang: a.language,
            codec: a.codec,
            is_default: a.is_default,
            is_forced: false,
            is_hearing_impaired: false,
            delivery: if selected {
                TrackDeliveryFfi::DeliveredAudio
            } else {
                TrackDeliveryFfi::SourceAudio
            },
            is_selected: selected,
        }
    });
    let subtitles = streams.into_iter().map(|s| {
        let selected = Some(s.index) == burned;
        let delivery = if selected {
            TrackDeliveryFfi::Burned
        } else if manifest_text && s.delivery == Some(SubtitleDeliveryFfi::Hls) {
            TrackDeliveryFfi::Rendition
        } else {
            TrackDeliveryFfi::NeedsNegotiation
        };
        TrackRowFfi {
            kind: TrackKindFfi::Subtitle,
            stream_index: s.index,
            title: s.title,
            display_title: s.display_title,
            lang: s.language,
            codec: s.codec,
            is_default: s.default,
            is_forced: s.forced,
            is_hearing_impaired: s.hearing_impaired,
            delivery,
            is_selected: selected,
        }
    });
    audio
        .chain(subtitles)
        .chain(sidecar_track_rows(sidecars))
        .collect()
}

/// docs/18 §3.2: a plan's fetchable `sidecars` as rows, labelled as the picker labels each one
/// (title and label both the server's); every plan ends its rows with these.
pub(crate) fn sidecar_track_rows(
    sidecars: &[ExternalSubtitleFfi],
) -> impl Iterator<Item = TrackRowFfi> + '_ {
    sidecars.iter().map(|t| TrackRowFfi {
        kind: TrackKindFfi::Subtitle,
        stream_index: t.index,
        title: t.display_title.clone(),
        display_title: t.display_title.clone(),
        lang: t.language.clone(),
        codec: Some(t.codec.clone()),
        is_default: t.is_default,
        is_forced: t.is_forced,
        is_hearing_impaired: t.hearing_impaired,
        delivery: TrackDeliveryFfi::Sidecar,
        is_selected: false,
    })
}

/// docs/18 §3.1: the streams a transcode negotiation names; `None` leaves the server's pick, a
/// subtitle of `-1` shows none. JF12 honours either index only beside `media_source_id`.
pub(crate) struct NamedStreams {
    pub(crate) media_source_id: Option<String>,
    pub(crate) audio: Option<i32>,
    pub(crate) subtitle: Option<i32>,
}

/// docs/31 §4.1: a remote Play's audio and subtitle stream indices (`-1` subtitle is off), each
/// standing in for the policy's pick of its kind when the source lists it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct StreamHints {
    pub(crate) audio: Option<i32>,
    pub(crate) subtitle: Option<i32>,
}

impl StreamHints {
    /// `decision` with each listed hint in place of its kind's pick; an unlisted index is ignored.
    fn overlay(
        self,
        decision: playback_policy::tracks::TrackDecision,
        rows: &[TrackRowFfi],
    ) -> playback_policy::tracks::TrackDecision {
        use playback_policy::tracks::SubtitleDecision;
        let listed = |index: i32, kind: TrackKindFfi| {
            rows.iter()
                .any(|r| r.stream_index == index && r.kind == kind)
        };
        let audio = self.audio.filter(|&i| listed(i, TrackKindFfi::Audio));
        let subtitle = match self.subtitle {
            Some(-1) => SubtitleDecision::Off,
            Some(i) if listed(i, TrackKindFfi::Subtitle) => SubtitleDecision::Track(i64::from(i)),
            _ => decision.subtitle,
        };
        playback_policy::tracks::TrackDecision {
            audio: audio.map(i64::from).or(decision.audio),
            subtitle,
        }
    }
}

/// docs/18 §3.1: whether a second negotiation follows the first anyway (Auto's) or costs one
/// more `PlaybackInfo` (Cap's, a fallback's), which only a burn worth removing earns.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SecondNegotiation {
    Always,
    IfNamed,
}

/// docs/18 §3.1: one policy run over a transcode's canonical rows, and the streams its start
/// rule names: audio when it differs from the delivered stream; once a second negotiation runs
/// anyway, every subtitle pick, so its own default can't replace it; else a stream pick `url`
/// neither names nor carries as a rendition, and `-1` for Off or a sidecar over a burn.
/// Nothing for Leave; `None` when no second negotiation runs, as one always names its version.
pub(crate) fn policy_streams_for_transcode(
    rows: &[TrackRowFfi],
    url: &str,
    media_source_id: Option<String>,
    series_pref: Option<&playback_policy::prefs::SeriesTrackPref>,
    global: &playback_policy::prefs::LanguagePrefs,
    second: SecondNegotiation,
    hints: StreamHints,
) -> (TrackDecisionFfi, Option<NamedStreams>) {
    use playback_policy::tracks::{resolve_track_selection, SubtitleDecision, Track};
    let tracks: Vec<Track> = rows.iter().map(Track::from).collect();
    let decision = hints.overlay(resolve_track_selection(&tracks, series_pref, global), rows);
    let row = |id: i64| rows.iter().find(|r| i64::from(r.stream_index) == id);
    let audio = decision
        .audio
        .and_then(row)
        .filter(|r| r.delivery == TrackDeliveryFfi::SourceAudio)
        .map(|r| r.stream_index);
    let renegotiates = second == SecondNegotiation::Always || audio.is_some();
    let shows_none = || (renegotiates || burned_subtitle_index(url).is_some()).then_some(-1);
    let subtitle = match decision.subtitle {
        SubtitleDecision::Leave => None,
        SubtitleDecision::Off => shows_none(),
        SubtitleDecision::Track(id) => match row(id) {
            Some(r) if r.delivery == TrackDeliveryFfi::Sidecar => shows_none(),
            Some(r)
                if renegotiates
                    || (r.delivery != TrackDeliveryFfi::Rendition
                        && url_subtitle_index(url) != Some(r.stream_index)) =>
            {
                Some(r.stream_index)
            }
            _ => None,
        },
    };
    let named = (renegotiates || subtitle.is_some()).then_some(NamedStreams {
        media_source_id,
        audio,
        subtitle,
    });
    (decision.into(), named)
}

/// The plan Kotlin's Media3 player executes, returned by
/// `prepare_playback`/`prepare_transcode_fallback`. docs/18-playback-quality.md
/// §2: the `play_method`/`transcode_reason`/`server_verdict` fields let
/// Kotlin tell a genuine Direct Play plan apart from an attempt-anyway one.
#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct PlaybackPlan {
    pub item_id: String,
    pub item_name: String,
    pub url: String,
    pub media_source_id: String,
    pub play_session_id: String,
    /// `DirectPlay` or `Transcode` -- see [`PlayMethodFfi`].
    pub play_method: PlayMethodFfi,
    /// Set only on a `Transcode` plan: a codec-decoder reason (Auto), the
    /// local failure text (fallback path), or "quality cap <N> Mbps" (Cap).
    pub transcode_reason: Option<String>,
    /// Set only on an attempt-anyway `DirectPlay` plan: the server's own
    /// reasons, joined with "; " -- OSD text only, never a reason to transcode.
    pub server_verdict: Option<String>,
    /// `Settings::playback_quality != DirectPlay` when built -- lets Kotlin
    /// know whether `prepare_transcode_fallback` is worth calling.
    pub transcode_fallback_allowed: bool,
    /// Resume position, in Jellyfin's 100ns "ticks" -- `0` if none saved.
    pub start_position_ticks: i64,
    pub runtime_ticks: Option<i64>,
    pub container: Option<String>,
    /// The item's own `BaseItemKind`, 1:1 with `Card::item_type`'s
    /// convention -- Kotlin's next-up driver needs this to know if the
    /// loaded item is an Episode before calling `next_episode_after`.
    pub item_type: String,
    /// Episode breadcrumb metadata (docs/12-osd-ux-spec.md top region) --
    /// all `None` for non-episodes; the formatter degrades per-segment.
    pub series_name: Option<String>,
    pub parent_index_number: Option<i32>,
    pub index_number: Option<i32>,
    /// The item's own `SeriesId`, if any (`None` for a Movie): docs/09 step
    /// 3 keys per-series track memory on this, not the individual episode.
    pub series_id: Option<String>,
    /// docs/12: the id the viewer's track memory is kept under for this item
    /// ([`playback_policy::prefs::track_memory_subject`]): the series for an episode, the item
    /// itself for a movie. Kotlin remembers and resolves under this and never derives it.
    pub track_memory_subject: String,
    /// docs/18-playback-quality.md §3.2: the source's sidecar subtitle files, unfetched; Kotlin
    /// fetches one only when it is chosen.
    pub external_subtitles: Vec<ExternalSubtitleFfi>,
    /// docs/18 §3.1: the source's embedded subtitle streams, so Kotlin can name the one the viewer
    /// chose when it renegotiates a transcode.
    pub embedded_subtitles: Vec<EmbeddedSubtitleFfi>,
    /// docs/18 §3.1: the stream a Transcode plan burns into the video, if any; no Media3 track
    /// selection can remove it, only a renegotiation.
    pub burned_subtitle_index: Option<i32>,
    /// docs/18 §3.1: the source's audio streams, so Kotlin can name the viewer's choice when it
    /// renegotiates a transcode, whose HLS holds only the one delivered.
    #[uniffi(default = [])]
    pub audio_streams: Vec<AudioStreamFfi>,
    /// docs/18 §3.1: the audio stream a Transcode plan delivers; `None` on Direct Play.
    #[uniffi(default = None)]
    pub delivered_audio_index: Option<i32>,
    /// docs/18 §3.1: the policy decision this negotiation ran and its URL carries, ids being
    /// stream indexes; `None` when it ran none (Direct Play, a fallback naming its streams).
    #[uniffi(default = None)]
    pub policy_decision: Option<TrackDecisionFfi>,
    /// docs/18 §3.1: a Transcode plan's canonical track list ([`transcode_track_rows`]), the
    /// policy's input and the picker's rows; on Direct Play only its sidecars (§3.2).
    #[uniffi(default = [])]
    pub track_rows: Vec<TrackRowFfi>,
    // `outro_start_secs`/`trickplay` don't live here: neither is needed to
    // start a frame, and Kotlin fetches both separately (fire-and-forget).
}

/// Mirrors `media_cache::MirrorChange` 1:1, forwarded to
/// [`crate::ChangeListener::on_change`].
#[derive(uniffi::Enum, Debug, Clone, PartialEq, Eq)]
pub enum ChangeEvent {
    Upserted {
        ids: Vec<String>,
        library_id: Option<String>,
    },
    Removed {
        ids: Vec<String>,
        library_id: Option<String>,
    },
    ViewsChanged,
    Refresh,
}

impl From<media_cache::MirrorChange> for ChangeEvent {
    fn from(change: media_cache::MirrorChange) -> Self {
        match change {
            media_cache::MirrorChange::Upserted { ids, library_id } => {
                ChangeEvent::Upserted { ids, library_id }
            }
            media_cache::MirrorChange::Removed { ids, library_id } => {
                ChangeEvent::Removed { ids, library_id }
            }
            media_cache::MirrorChange::ViewsChanged => ChangeEvent::ViewsChanged,
            media_cache::MirrorChange::Refresh => ChangeEvent::Refresh,
        }
    }
}

/// `media_cache::SyncActivity` for the UI, with the view id swapped for the
/// server's own library name -- a sync-status affordance, read via [`crate::JellybeamCore::sync_status`] as a plain snapshot poll.
/// No field named `message` (uniffi/Kotlin `Exception.message` collision).
#[derive(uniffi::Enum, Debug, Clone, PartialEq, Eq)]
pub enum SyncStatus {
    /// No bulk library pass currently running.
    Idle,
    /// A bulk library pass (initial sync or reconcile sweep --
    /// deliberately indistinguishable here) is in progress.
    Syncing {
        /// The library's server-configured name, verbatim; `None` when the
        /// mirror holds no view for the id yet. Never the raw id.
        library_name: Option<String>,
        /// Pages already fetched for this library in the current pass.
        pages_done: u32,
        /// Items already accounted for in the current pass.
        items_done: u32,
        /// The denominator for `items_done`; `None` while waiting on the
        /// first page's response.
        total_items: Option<u32>,
    },
}

impl SyncStatus {
    /// `resolve_name` maps the activity's view id to a library name.
    pub(crate) fn from_activity(
        activity: media_cache::SyncActivity,
        resolve_name: impl FnOnce(&str) -> Option<String>,
    ) -> Self {
        match activity {
            media_cache::SyncActivity::Idle => SyncStatus::Idle,
            media_cache::SyncActivity::Syncing {
                library_name_or_id,
                pages_done,
                items_done,
                total_items,
            } => SyncStatus::Syncing {
                library_name: resolve_name(&library_name_or_id),
                pages_done,
                items_done,
                total_items,
            },
        }
    }
}

/// Mirrors `playback_policy::tracks::TrackKind` 1:1. `Ffi` suffix keeps
/// this module's convention of never exporting a `playback_policy`/
/// `media_cache` type directly across the FFI boundary.
#[derive(uniffi::Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackKindFfi {
    Video,
    Audio,
    Subtitle,
}

/// What distinguishes one remembered track from its siblings (docs/12 "Choices are remembered per
/// series"). Mirrors `playback_policy::prefs::TrackIdentity`; `sdh` stays short on the wire like the
/// on-disk shape.
#[derive(uniffi::Record, Debug, Clone, PartialEq, Eq)]
pub struct TrackIdentityFfi {
    pub lang: Option<String>,
    pub title: Option<String>,
    pub forced: bool,
    pub sdh: bool,
    pub codec: Option<String>,
}

impl From<TrackIdentityFfi> for playback_policy::prefs::TrackIdentity {
    fn from(identity: TrackIdentityFfi) -> Self {
        Self {
            lang: identity.lang,
            title: identity.title,
            forced: identity.forced,
            sdh: identity.sdh,
            codec: identity.codec,
        }
    }
}

impl From<playback_policy::prefs::TrackIdentity> for TrackIdentityFfi {
    fn from(identity: playback_policy::prefs::TrackIdentity) -> Self {
        Self {
            lang: identity.lang,
            title: identity.title,
            forced: identity.forced,
            sdh: identity.sdh,
            codec: identity.codec,
        }
    }
}

/// One half of a series' remembered track choice (docs/18 §3.1): `Off` is a choice, `Unset`
/// forgets it. Mirrors `playback_policy::prefs::TrackMemory`; Kotlin writes `Track` (from
/// [`crate::track_memory_of`]), `Key` is the legacy language-only shape.
#[derive(uniffi::Enum, Debug, Clone, PartialEq, Eq)]
pub enum TrackMemoryFfi {
    Unset,
    Off,
    Key { key: String },
    Track { identity: TrackIdentityFfi },
}

impl From<TrackMemoryFfi> for playback_policy::prefs::TrackMemory {
    fn from(memory: TrackMemoryFfi) -> Self {
        match memory {
            TrackMemoryFfi::Unset => Self::Unset,
            TrackMemoryFfi::Off => Self::Off,
            TrackMemoryFfi::Key { key } => Self::Key(key),
            TrackMemoryFfi::Track { identity } => Self::Track(identity.into()),
        }
    }
}

impl From<TrackKindFfi> for playback_policy::tracks::TrackKind {
    fn from(kind: TrackKindFfi) -> Self {
        match kind {
            TrackKindFfi::Video => playback_policy::tracks::TrackKind::Video,
            TrackKindFfi::Audio => playback_policy::tracks::TrackKind::Audio,
            TrackKindFfi::Subtitle => playback_policy::tracks::TrackKind::Subtitle,
        }
    }
}

/// One audio/video/subtitle track, from Kotlin's Media3 track mapping.
/// Mirrors `playback_policy::tracks::Track` 1:1, `is_`-prefixed since bare
/// `default`/`selected` collide with Kotlin keywords in generated bindings.
#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct TrackInfo {
    /// `id` is only meaningful within one
    /// [`crate::JellybeamCore::resolve_tracks`] call -- see
    /// `TrackMapping.kt`'s `groupIndex * 1000 + trackIndex` scheme.
    pub id: i64,
    pub kind: TrackKindFfi,
    pub title: Option<String>,
    pub lang: Option<String>,
    pub codec: Option<String>,
    pub is_default: bool,
    pub is_selected: bool,
    pub is_forced: bool,
    /// The server's hearing-impaired (SDH) flag for this track.
    pub is_hearing_impaired: bool,
}

impl From<TrackInfo> for playback_policy::tracks::Track {
    fn from(info: TrackInfo) -> Self {
        playback_policy::tracks::Track {
            id: info.id,
            kind: info.kind.into(),
            title: info.title,
            lang: info.lang,
            codec: info.codec,
            default: info.is_default,
            selected: info.is_selected,
            forced: info.is_forced,
            hearing_impaired: info.is_hearing_impaired,
        }
    }
}

/// Mirrors the two no-track-id halves of `SubtitleDecision`; `Track(id)` is
/// flattened onto [`TrackDecisionFfi::subtitle_track_id`] instead of a
/// third variant (uniffi enum payloads bind poorly in Kotlin).
#[derive(uniffi::Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubtitleActionFfi {
    /// Don't touch subtitle selection. Only meaningful when
    /// [`TrackDecisionFfi::subtitle_track_id`] is `None`.
    Leave,
    /// Explicitly disable subtitles. Only meaningful when
    /// [`TrackDecisionFfi::subtitle_track_id`] is `None`.
    Off,
}

/// The uniffi-flattened form of `playback_policy::tracks::TrackDecision`,
/// returned by [`crate::JellybeamCore::resolve_tracks`]. Check
/// [`Self::subtitle_track_id`] first: `Some(id)` selects that track
/// ([`Self::subtitle_action`] is then meaningless); `None` defers to
/// [`Self::subtitle_action`] -- avoids a third enum variant.
#[derive(uniffi::Record, Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrackDecisionFfi {
    /// `Some(id)` to switch audio track; `None` to leave the
    /// stream/server default alone -- 1:1 with `TrackDecision::audio`.
    pub audio_track_id: Option<i64>,
    pub subtitle_action: SubtitleActionFfi,
    pub subtitle_track_id: Option<i64>,
}

impl From<playback_policy::tracks::TrackDecision> for TrackDecisionFfi {
    fn from(decision: playback_policy::tracks::TrackDecision) -> Self {
        use playback_policy::tracks::SubtitleDecision;
        let (subtitle_action, subtitle_track_id) = match decision.subtitle {
            SubtitleDecision::Leave => (SubtitleActionFfi::Leave, None),
            SubtitleDecision::Off => (SubtitleActionFfi::Off, None),
            // `subtitle_action` is unused whenever `subtitle_track_id` is
            // `Some`; `Leave` here is an arbitrary placeholder.
            SubtitleDecision::Track(id) => (SubtitleActionFfi::Leave, Some(id)),
        };
        TrackDecisionFfi {
            audio_track_id: decision.audio,
            subtitle_action,
            subtitle_track_id,
        }
    }
}

#[cfg(test)]
mod tests {

    /// docs/18 §3.1: every indexed audio stream is offered with the server's own label.
    #[test]
    fn audio_streams_are_the_sources_indexed_audio_streams_in_server_order() {
        use jellyfin_api::models::{MediaSourceInfo, MediaStream, MediaStreamType};
        let stream = |index: Option<i32>, kind, title: &str, default| MediaStream {
            index,
            type_: Some(kind),
            display_title: Some(title.to_string()),
            title: Some(format!("{title} raw")).filter(|_| !title.is_empty()),
            language: Some("eng".to_string()),
            codec: Some("ac3".to_string()),
            channels: Some(6),
            is_default: default,
            ..Default::default()
        };
        let source = MediaSourceInfo {
            media_streams: vec![
                stream(Some(0), MediaStreamType::Video, "Video 0", None),
                stream(Some(1), MediaStreamType::Audio, "audio ONE - x", Some(true)),
                stream(Some(2), MediaStreamType::Subtitle, "Sub 2", None),
                stream(Some(3), MediaStreamType::Audio, "", Some(false)),
                stream(None, MediaStreamType::Audio, "No index", None),
            ],
            ..Default::default()
        };
        let audio = |index, title: Option<&str>, is_default| AudioStreamFfi {
            index,
            display_title: title.map(str::to_string),
            title: title.map(|t| format!("{t} raw")),
            language: Some("eng".to_string()),
            codec: Some("ac3".to_string()),
            channels: Some(6),
            is_default,
        };
        assert_eq!(
            audio_streams_of(&source),
            vec![audio(1, Some("audio ONE - x"), true), audio(3, None, false)]
        );
    }

    /// docs/18 §3.1: a transcode carries the named stream, else the default; Direct Play names none.
    #[test]
    fn delivered_audio_is_the_urls_stream_else_requested_else_default_and_none_on_direct_play() {
        let source = |default| jellyfin_api::models::MediaSourceInfo {
            default_audio_stream_index: default,
            ..Default::default()
        };
        let with = "http://server.test/videos/x/master.m3u8?audioStreamIndex=4&x=1";
        let without = "http://server.test/videos/x/master.m3u8?x=1";
        let cases = [
            (PlayMethodFfi::Transcode, with, Some(3), Some(1), Some(4)),
            (PlayMethodFfi::Transcode, without, Some(3), Some(1), Some(3)),
            (PlayMethodFfi::Transcode, without, None, Some(1), Some(1)),
            (PlayMethodFfi::Transcode, without, None, None, None),
            (PlayMethodFfi::DirectPlay, with, Some(3), Some(1), None),
            (PlayMethodFfi::DirectPlay, without, None, Some(1), None),
        ];
        for (method, url, requested, default, expected) in cases {
            assert_eq!(
                delivered_audio_index(method, url, requested, &source(default)),
                expected,
                "{method:?} {url} requested {requested:?} default {default:?}"
            );
        }
    }

    #[test]
    fn a_burned_subtitle_needs_both_encode_and_an_index() {
        let url = |query: &str| format!("http://server.test/videos/x/master.m3u8?{query}");
        let cases = [
            ("SubtitleStreamIndex=2&SubtitleMethod=Encode", Some(2)),
            ("subtitleMethod=encode&subtitleStreamIndex=0", Some(0)),
            ("SubtitleMethod=Encode", None),
            ("SubtitleMethod=Encode&SubtitleStreamIndex=-1", None),
            ("SubtitleStreamIndex=2&SubtitleMethod=Hls", None),
            ("SubtitleStreamIndex=2", None),
            ("VideoCodec=h264", None),
        ];
        for (query, expected) in cases {
            assert_eq!(burned_subtitle_index(&url(query)), expected, "{query}");
        }
        assert_eq!(
            burned_subtitle_index("http://server.test/videos/x/stream"),
            None
        );
    }

    /// docs/12 §16: both subtitle records carry the server's SDH flag; an absent one reads false.
    #[test]
    fn subtitle_records_carry_the_servers_hearing_impaired_flag() {
        use jellyfin_api::models::{MediaSourceInfo, MediaStream, MediaStreamType};
        let stream = |index, external, flag| MediaStream {
            index: Some(index),
            type_: Some(MediaStreamType::Subtitle),
            is_external: Some(external),
            is_hearing_impaired: flag,
            codec: Some("srt".to_string()),
            delivery_url: Some("/Videos/x/Subtitles/1/Stream.srt".to_string()),
            ..Default::default()
        };
        let source = MediaSourceInfo {
            media_streams: vec![
                stream(1, false, Some(true)),
                stream(2, false, None),
                stream(3, true, Some(true)),
            ],
            ..Default::default()
        };
        let embedded = embedded_subtitles_of(&source);
        assert!(embedded[0].hearing_impaired);
        assert!(!embedded[1].hearing_impaired);
        let external = external_subtitles_of(&source, |url| Some(url.to_string()));
        assert!(external[0].track.hearing_impaired);
    }

    fn policy_source() -> jellyfin_api::models::MediaSourceInfo {
        use jellyfin_api::models::{
            MediaSourceInfo, MediaStream, MediaStreamType, SubtitleDeliveryMethod,
        };
        let sub = |index: i32, lang: &str, codec: &str, external: bool, method| MediaStream {
            index: Some(index),
            type_: Some(MediaStreamType::Subtitle),
            is_external: Some(external),
            language: Some(lang.to_string()),
            codec: Some(codec.to_string()),
            delivery_method: Some(method),
            delivery_url: external.then(|| format!("/Videos/x/Subtitles/{index}/Stream.srt")),
            ..Default::default()
        };
        MediaSourceInfo {
            media_streams: vec![
                sub(2, "fre", "subrip", false, SubtitleDeliveryMethod::Hls),
                sub(3, "eng", "subrip", false, SubtitleDeliveryMethod::Hls),
                sub(4, "eng", "pgssub", false, SubtitleDeliveryMethod::Encode),
            ],
            ..Default::default()
        }
    }

    fn always(lang: &str) -> playback_policy::prefs::LanguagePrefs {
        playback_policy::prefs::LanguagePrefs {
            audio: None,
            subtitle: Some(lang.to_string()),
            subtitle_mode: playback_policy::prefs::SubtitleMode::Always,
        }
    }

    /// `source`'s sidecar descriptors, every delivery URL resolving.
    fn sidecars_of(source: &jellyfin_api::models::MediaSourceInfo) -> Vec<ExternalSubtitleFfi> {
        let sources = external_subtitles_of(source, |u| Some(u.to_string()));
        sources.into_iter().map(|s| s.track).collect()
    }

    const PLAIN_URL: &str = "/videos/x/master.m3u8?VideoCodec=h264&AudioStreamIndex=1";

    /// [`policy_streams_for_transcode`] over `source`'s canonical rows at a Cap start.
    fn named_streams(
        source: &jellyfin_api::models::MediaSourceInfo,
        url: &str,
        series_pref: Option<&playback_policy::prefs::SeriesTrackPref>,
        global: &playback_policy::prefs::LanguagePrefs,
    ) -> Option<NamedStreams> {
        let rows = transcode_track_rows(source, url, None, &sidecars_of(source));
        policy_streams_for_transcode(
            &rows,
            url,
            Some("ms-1".into()),
            series_pref,
            global,
            SecondNegotiation::IfNamed,
            StreamHints::default(),
        )
        .1
    }

    /// The subtitle half of [`named_streams`].
    fn subtitle_named(
        source: &jellyfin_api::models::MediaSourceInfo,
        url: &str,
        series_pref: Option<&playback_policy::prefs::SeriesTrackPref>,
        global: &playback_policy::prefs::LanguagePrefs,
    ) -> Option<i32> {
        named_streams(source, url, series_pref, global).and_then(|n| n.subtitle)
    }

    fn only_forced() -> playback_policy::prefs::LanguagePrefs {
        playback_policy::prefs::LanguagePrefs {
            audio: None,
            subtitle: None,
            subtitle_mode: playback_policy::prefs::SubtitleMode::OnlyForced,
        }
    }

    /// docs/18 §3.1: OnlyForced reads the audio the transcode delivers, not the default flag, so
    /// a start on the second audio stream names that language's forced stream.
    #[test]
    fn only_forced_follows_the_delivered_audio_not_the_default_flag() {
        use jellyfin_api::models::{MediaStream, MediaStreamType, SubtitleDeliveryMethod};
        let mut source = policy_source();
        let audio = |index, lang: &str, default| MediaStream {
            index: Some(index),
            type_: Some(MediaStreamType::Audio),
            language: Some(lang.into()),
            is_default: Some(default),
            ..Default::default()
        };
        let forced = |index, lang: &str| MediaStream {
            index: Some(index),
            type_: Some(MediaStreamType::Subtitle),
            is_external: Some(false),
            is_forced: Some(true),
            language: Some(lang.into()),
            codec: Some("subrip".into()),
            delivery_method: Some(SubtitleDeliveryMethod::Hls),
            ..Default::default()
        };
        source.media_streams.extend([
            audio(1, "fre", true),
            audio(6, "eng", false),
            forced(5, "fre"),
            forced(7, "eng"),
        ]);
        let url = "/videos/x/master.m3u8?VideoCodec=h264&AudioStreamIndex=6";
        let named = named_streams(&source, url, None, &only_forced()).expect("a forced stream");
        assert_eq!((named.audio, named.subtitle), (None, Some(7)));
    }

    /// docs/18 §3.1 (B1): a stream the server burned on its own is replaced by the policy's pick,
    /// or by none for Off; a burn of the policy's own pick stays.
    #[test]
    fn a_server_default_burn_is_replaced_by_the_policy_stream() {
        use playback_policy::prefs::{LanguagePrefs, SubtitleMode};
        let mut source = policy_source();
        source.media_streams[2].is_default = Some(true);
        let burned = format!("{PLAIN_URL}&SubtitleStreamIndex=4&SubtitleMethod=Encode");
        let off = LanguagePrefs {
            audio: None,
            subtitle: None,
            subtitle_mode: SubtitleMode::None,
        };
        let pgs_only = |mut source: jellyfin_api::models::MediaSourceInfo| {
            source.media_streams.retain(|s| s.index == Some(4));
            source
        };
        let cases = [
            ("French", source.clone(), always("fre"), Some(2)),
            ("Off", source.clone(), off, Some(-1)),
            (
                "the burned stream itself",
                pgs_only(source),
                always("eng"),
                None,
            ),
        ];
        for (label, source, prefs, expected) in cases {
            assert_eq!(
                subtitle_named(&source, &burned, None, &prefs),
                expected,
                "{label}"
            );
        }
    }

    /// docs/18 §3.1: OnlyForced names the forced stream in the source audio's language, which the
    /// one policy run now sees beside the subtitles.
    #[test]
    fn only_forced_names_the_forced_stream_in_the_delivered_audio_language() {
        use jellyfin_api::models::{MediaStream, MediaStreamType, SubtitleDeliveryMethod};
        let mut source = policy_source();
        source.media_streams.extend([
            MediaStream {
                index: Some(1),
                type_: Some(MediaStreamType::Audio),
                language: Some("fre".into()),
                is_default: Some(true),
                ..Default::default()
            },
            MediaStream {
                index: Some(5),
                type_: Some(MediaStreamType::Subtitle),
                is_external: Some(false),
                is_forced: Some(true),
                language: Some("fre".into()),
                codec: Some("subrip".into()),
                delivery_method: Some(SubtitleDeliveryMethod::Hls),
                ..Default::default()
            },
        ]);
        let named =
            named_streams(&source, PLAIN_URL, None, &only_forced()).expect("the forced stream");
        assert_eq!((named.audio, named.subtitle), (None, Some(5)));
    }

    /// docs/18 §3.1: once an audio pick renegotiates anyway, the subtitle pick rides along, so
    /// that negotiation's own default can't replace a rendition or Off.
    #[test]
    fn an_audio_renegotiation_names_the_subtitle_pick_too() {
        use jellyfin_api::models::{MediaStream, MediaStreamType};
        use playback_policy::prefs::{LanguagePrefs, SubtitleMode};
        let mut source = policy_source();
        for (index, lang, default) in [(1, "eng", true), (6, "jpn", false)] {
            source.media_streams.push(MediaStream {
                index: Some(index),
                type_: Some(MediaStreamType::Audio),
                language: Some(lang.into()),
                is_default: Some(default),
                ..Default::default()
            });
        }
        let url = format!("{PLAIN_URL}&SubtitleStreamIndex=2&SubtitleMethod=Hls");
        let prefs = |subtitle_mode| LanguagePrefs {
            audio: Some("jpn".into()),
            subtitle: Some("eng".into()),
            subtitle_mode,
        };
        for (mode, expected) in [(SubtitleMode::Always, 3), (SubtitleMode::None, -1)] {
            let named = named_streams(&source, &url, None, &prefs(mode)).expect("the audio pick");
            assert_eq!(
                (named.audio, named.subtitle),
                (Some(6), Some(expected)),
                "{mode:?}"
            );
        }
    }

    #[test]
    fn a_transcode_names_the_stream_the_policy_would_pick() {
        let source = policy_source();
        assert_eq!(
            subtitle_named(&source, PLAIN_URL, None, &always("eng")),
            Some(3)
        );
        assert_eq!(
            subtitle_named(&source, PLAIN_URL, None, &always("fre")),
            Some(2)
        );
    }

    #[test]
    fn a_transcode_names_nothing_the_player_decides_alone() {
        use playback_policy::prefs::{LanguagePrefs, SeriesTrackPref, SubtitleMode, TrackMemory};
        let source = policy_source();
        let mode = |subtitle_mode| LanguagePrefs {
            audio: None,
            subtitle: Some("eng".into()),
            subtitle_mode,
        };
        for m in [
            SubtitleMode::Default,
            SubtitleMode::None,
            SubtitleMode::OnlyForced,
        ] {
            assert_eq!(
                subtitle_named(&source, PLAIN_URL, None, &mode(m)),
                None,
                "{m:?}"
            );
        }
        let off = SeriesTrackPref {
            audio: TrackMemory::Unset,
            subtitle: TrackMemory::Off,
        };
        assert_eq!(
            subtitle_named(&source, PLAIN_URL, Some(&off), &always("eng")),
            None
        );
        // B1: a URL naming another stream than the policy's pick is renegotiated to the pick.
        let named = format!("{PLAIN_URL}&SubtitleStreamIndex=4&SubtitleMethod=Encode");
        assert_eq!(
            subtitle_named(&source, &named, None, &always("eng")),
            Some(3)
        );
    }

    /// docs/18 §3.1 (C4): a sidecar pick shows no stream, which costs a negotiation only when the
    /// server burned or named one.
    #[test]
    fn series_memory_names_its_stream_and_a_sidecar_pick_names_none_over_a_burn() {
        use jellyfin_api::models::{MediaStream, MediaStreamType, SubtitleDeliveryMethod};
        use playback_policy::prefs::{SeriesTrackPref, TrackMemory};
        let mut source = policy_source();
        let french = SeriesTrackPref {
            audio: TrackMemory::Unset,
            subtitle: TrackMemory::Key("fre".into()),
        };
        assert_eq!(
            subtitle_named(&source, PLAIN_URL, Some(&french), &always("eng")),
            Some(2)
        );
        source.media_streams.push(MediaStream {
            index: Some(9),
            type_: Some(MediaStreamType::Subtitle),
            is_external: Some(true),
            language: Some("ger".into()),
            codec: Some("srt".into()),
            delivery_method: Some(SubtitleDeliveryMethod::External),
            delivery_url: Some("/Videos/x/Subtitles/9/Stream.srt".into()),
            ..Default::default()
        });
        let burned = format!("{PLAIN_URL}&SubtitleStreamIndex=4&SubtitleMethod=Encode");
        for (url, expected) in [(PLAIN_URL, None), (burned.as_str(), Some(-1))] {
            assert_eq!(
                subtitle_named(&source, url, None, &always("ger")),
                expected,
                "{url}"
            );
        }
    }

    /// docs/18 §3.1 (Q3): the policy picks one identity over a transcode's server rows and over
    /// the Media3 rows Direct Play reports for the same file (two-letter languages, mime codecs).
    #[test]
    fn server_stream_and_media3_rows_pick_one_identity() {
        use jellyfin_api::models::{
            MediaSourceInfo, MediaStream, MediaStreamType, SubtitleDeliveryMethod as Method,
        };
        use playback_policy::prefs::{
            LanguagePrefs, SeriesTrackPref, SubtitleMode, TrackIdentity, TrackMemory,
        };
        use playback_policy::tracks::{
            resolve_track_selection, SubtitleDecision, Track, TrackKind,
        };
        // (index, kind, title, server lang, Media3 lang, server codec, Media3 codec, forced, method)
        let streams = [
            (
                1,
                TrackKind::Audio,
                "English 5.1",
                "eng",
                "en",
                "ac3",
                "audio/ac3",
                false,
                None,
            ),
            (
                2,
                TrackKind::Audio,
                "Japanese",
                "jpn",
                "ja",
                "aac",
                "audio/mp4a-latm",
                false,
                None,
            ),
            (
                3,
                TrackKind::Subtitle,
                "English",
                "eng",
                "en",
                "subrip",
                "application/x-subrip",
                false,
                Some(Method::Hls),
            ),
            (
                4,
                TrackKind::Subtitle,
                "English Forced",
                "eng",
                "en",
                "subrip",
                "application/x-subrip",
                true,
                Some(Method::Hls),
            ),
            (
                5,
                TrackKind::Subtitle,
                "French",
                "fre",
                "fr",
                "ass",
                "text/x-ssa",
                false,
                Some(Method::Encode),
            ),
            (
                9,
                TrackKind::Subtitle,
                "German",
                "ger",
                "de",
                "srt",
                "application/x-subrip",
                false,
                Some(Method::External),
            ),
            (
                10,
                TrackKind::Subtitle,
                "English file",
                "eng",
                "en",
                "srt",
                "application/x-subrip",
                false,
                Some(Method::External),
            ),
        ];
        let source = MediaSourceInfo {
            default_audio_stream_index: Some(1),
            media_streams: streams
                .iter()
                .map(
                    |(index, kind, title, lang, _, codec, _, forced, method)| MediaStream {
                        index: Some(*index),
                        type_: Some(if *kind == TrackKind::Audio {
                            MediaStreamType::Audio
                        } else {
                            MediaStreamType::Subtitle
                        }),
                        title: Some(title.to_string()),
                        display_title: Some(title.to_string()),
                        language: Some(lang.to_string()),
                        codec: Some(codec.to_string()),
                        is_forced: Some(*forced),
                        is_default: Some(*index == 1),
                        is_external: Some(*index >= 9),
                        delivery_method: *method,
                        delivery_url: (*index >= 9)
                            .then(|| format!("/Videos/x/Subtitles/{index}/Stream.srt")),
                        ..Default::default()
                    },
                )
                .collect(),
            ..Default::default()
        };
        let url = "/videos/x/master.m3u8?AudioStreamIndex=1";
        let server: Vec<Track> = transcode_track_rows(&source, url, None, &sidecars_of(&source))
            .iter()
            .map(Track::from)
            .collect();
        let media3: Vec<Track> = streams
            .iter()
            .map(|(index, kind, title, _, lang, _, codec, forced, _)| Track {
                id: 1000 + i64::from(*index),
                kind: *kind,
                title: Some(title.to_string()),
                lang: Some(lang.to_string()),
                codec: Some(codec.to_string()),
                default: *index == 1,
                selected: *index == 1,
                forced: *forced,
                hearing_impaired: false,
            })
            .collect();
        let title_of = |tracks: &[Track], id: Option<i64>| {
            id.and_then(|id| tracks.iter().find(|t| t.id == id))
                .and_then(|t| t.title.clone())
        };
        let pick = |tracks: &[Track], pref: Option<&SeriesTrackPref>, global: &LanguagePrefs| {
            let decision = resolve_track_selection(tracks, pref, global);
            let subtitle = match decision.subtitle {
                SubtitleDecision::Track(id) => title_of(tracks, Some(id)),
                SubtitleDecision::Leave | SubtitleDecision::Off => None,
            };
            (title_of(tracks, decision.audio), subtitle)
        };
        let prefs = |audio: Option<&str>, subtitle: Option<&str>, subtitle_mode| LanguagePrefs {
            audio: audio.map(str::to_string),
            subtitle: subtitle.map(str::to_string),
            subtitle_mode,
        };
        let memory = |lang: &str, forced, codec: &str| SeriesTrackPref {
            audio: TrackMemory::Unset,
            subtitle: TrackMemory::Track(TrackIdentity {
                lang: Some(lang.to_string()),
                title: None,
                forced,
                sdh: false,
                codec: Some(codec.to_string()),
            }),
        };
        let cases = [
            (
                "English, a stream before a sidecar",
                None,
                prefs(None, Some("eng"), SubtitleMode::Always),
                None,
                Some("English"),
            ),
            (
                "French",
                None,
                prefs(None, Some("fre"), SubtitleMode::Always),
                None,
                Some("French"),
            ),
            (
                "German sidecar",
                None,
                prefs(None, Some("de"), SubtitleMode::Always),
                None,
                Some("German"),
            ),
            (
                "Japanese audio",
                None,
                prefs(Some("ja"), None, SubtitleMode::Default),
                Some("Japanese"),
                None,
            ),
            (
                "only forced",
                None,
                prefs(None, None, SubtitleMode::OnlyForced),
                None,
                Some("English Forced"),
            ),
            (
                "Media3 memory",
                Some(memory("fr", false, "text/x-ssa")),
                prefs(None, None, SubtitleMode::Default),
                None,
                Some("French"),
            ),
            (
                "server memory",
                Some(memory("eng", true, "subrip")),
                prefs(None, None, SubtitleMode::Default),
                None,
                Some("English Forced"),
            ),
        ];
        for (label, pref, global, audio, subtitle) in cases {
            let want = (audio.map(str::to_string), subtitle.map(str::to_string));
            assert_eq!(
                pick(&server, pref.as_ref(), &global),
                want,
                "{label}: server rows"
            );
            assert_eq!(
                pick(&media3, pref.as_ref(), &global),
                want,
                "{label}: Media3 rows"
            );
        }
    }

    #[test]
    fn embedded_subtitles_keep_manifest_sidecars_but_not_fetched_ones() {
        use jellyfin_api::models::{
            MediaSourceInfo, MediaStream, MediaStreamType, SubtitleDeliveryMethod,
        };
        let stream = |index: i32, kind: MediaStreamType, external: bool, method| MediaStream {
            index: Some(index),
            type_: Some(kind),
            is_external: Some(external),
            language: Some("eng".to_string()),
            is_forced: Some(index == 3),
            is_default: Some(index == 2),
            codec: Some("ass".to_string()),
            display_title: Some(format!("Stream {index}")),
            delivery_method: method,
            ..Default::default()
        };
        let source = MediaSourceInfo {
            media_streams: vec![
                stream(0, MediaStreamType::Video, false, None),
                stream(
                    2,
                    MediaStreamType::Subtitle,
                    false,
                    Some(SubtitleDeliveryMethod::Encode),
                ),
                stream(
                    3,
                    MediaStreamType::Subtitle,
                    false,
                    Some(SubtitleDeliveryMethod::Hls),
                ),
                stream(
                    4,
                    MediaStreamType::Subtitle,
                    true,
                    Some(SubtitleDeliveryMethod::External),
                ),
                stream(
                    5,
                    MediaStreamType::Subtitle,
                    true,
                    Some(SubtitleDeliveryMethod::Hls),
                ),
                stream(
                    6,
                    MediaStreamType::Subtitle,
                    true,
                    Some(SubtitleDeliveryMethod::Encode),
                ),
                stream(
                    7,
                    MediaStreamType::Subtitle,
                    false,
                    Some(SubtitleDeliveryMethod::Unrecognized),
                ),
            ],
            ..Default::default()
        };
        let got = embedded_subtitles_of(&source);
        assert_eq!(
            got.iter()
                .map(|s| (s.index, s.forced, s.default, s.delivery))
                .collect::<Vec<_>>(),
            vec![
                (2, false, true, Some(SubtitleDeliveryFfi::Encode)),
                (3, true, false, Some(SubtitleDeliveryFfi::Hls)),
                (5, false, false, Some(SubtitleDeliveryFfi::Hls)),
                (7, false, false, None),
            ]
        );
        assert_eq!(got[2].display_title.as_deref(), Some("Stream 5"));
    }

    use super::*;

    #[test]
    fn external_subtitles_keep_only_sidecar_text_tracks() {
        use jellyfin_api::models::{
            MediaSourceInfo, MediaStream, MediaStreamType, SubtitleDeliveryMethod,
        };
        let sub = |index, codec: &str, method, url: Option<&str>| MediaStream {
            index: Some(index),
            type_: Some(MediaStreamType::Subtitle),
            codec: Some(codec.to_string()),
            delivery_method: method,
            delivery_url: url.map(str::to_string),
            is_external: Some(index != 4 && index != 8),
            language: Some("eng".to_string()),
            ..Default::default()
        };
        let ext = Some(SubtitleDeliveryMethod::External);
        let source = MediaSourceInfo {
            media_streams: vec![
                sub(2, "SubRip", ext, Some("/s/2.srt")),
                sub(3, "pgssub", ext, Some("/s/3.sup")),
                sub(4, "srt", Some(SubtitleDeliveryMethod::Embed), None),
                sub(5, "vtt", ext, None),
                sub(6, "ass", ext, Some("/s/6.ass")),
                sub(9, "ttml", None, Some("/s/9.ttml")),
                sub(7, "srt", ext, Some("https://other.example.org/7.srt")),
                // Embedded in the container but offered as External: stays embedded.
                sub(8, "subrip", ext, Some("/s/8.srt")),
            ],
            ..Default::default()
        };
        let got = external_subtitles_of(&source, |u| {
            u.starts_with('/')
                .then(|| format!("http://example.test{u}"))
        });
        let got: Vec<_> = got
            .iter()
            .map(|t| (t.track.index, t.track.codec.as_str(), t.url.as_str()))
            .collect();
        assert_eq!(
            got,
            vec![
                (2, "subrip", "http://example.test/s/2.srt"),
                (6, "ass", "http://example.test/s/6.ass"),
                (9, "ttml", "http://example.test/s/9.ttml"),
            ]
        );
    }

    #[test]
    fn session_sidecars_answer_only_their_own_session() {
        let track = |index| ExternalSubtitleFfi {
            index,
            codec: "srt".to_string(),
            language: None,
            display_title: None,
            is_default: false,
            is_forced: false,
            hearing_impaired: false,
        };
        let sidecars = SessionSidecars {
            play_session_id: "a".to_string(),
            sources: vec![ExternalSubtitleSource {
                url: "http://example.test/s/2.srt".to_string(),
                track: track(2),
            }],
        };
        assert_eq!(
            sidecars.url_for("a", 2),
            Some("http://example.test/s/2.srt")
        );
        assert_eq!(sidecars.url_for("a", 3), None);
        assert_eq!(sidecars.url_for("b", 2), None);
    }

    #[test]
    fn mirror_item_counts_bucket_known_types_and_drop_the_rest() {
        let counts = MirrorItemCounts::from_type_counts(&[
            ("Movie".to_string(), 12_345),
            ("Episode".to_string(), 7),
            ("Season".to_string(), 3),
            ("Book".to_string(), 2),
            ("AudioBook".to_string(), 1),
        ]);
        assert_eq!(
            counts,
            MirrorItemCounts {
                movies: 12_345,
                episodes: 7,
                books: 3,
                ..Default::default()
            }
        );
    }

    #[test]
    fn audio_spatial_prefers_the_server_field_then_recovers_from_profile() {
        use jellyfin_api::models::{AudioSpatialFormat, MediaStream};
        let of = |format: Option<AudioSpatialFormat>, profile: Option<&str>| {
            MediaStreamInfo::from(&MediaStream {
                audio_spatial_format: format,
                profile: profile.map(str::to_string),
                ..Default::default()
            })
            .audio_spatial
        };

        assert_eq!(
            of(Some(AudioSpatialFormat::DolbyAtmos), None),
            Some(AudioSpatialKind::DolbyAtmos)
        );
        assert_eq!(
            of(Some(AudioSpatialFormat::Dtsx), None),
            Some(AudioSpatialKind::DtsX)
        );
        assert_eq!(
            of(Some(AudioSpatialFormat::None), Some("TrueHD Atmos 7.1")),
            Some(AudioSpatialKind::DolbyAtmos)
        );
        assert_eq!(
            of(None, Some("DTS-HD MA + DTS:X")),
            Some(AudioSpatialKind::DtsX)
        );
        assert_eq!(of(None, Some("DTS-HD MA")), None);
        assert_eq!(of(None, None), None);
    }

    #[test]
    fn sync_status_maps_idle() {
        let status = SyncStatus::from_activity(media_cache::SyncActivity::Idle, |_| None);
        assert_eq!(status, SyncStatus::Idle);
    }

    #[test]
    fn sync_status_swaps_the_view_id_for_its_name() {
        let activity = media_cache::SyncActivity::Syncing {
            library_name_or_id: "lib-1".to_string(),
            pages_done: 2,
            items_done: 40,
            total_items: Some(200),
        };
        let named = SyncStatus::from_activity(activity.clone(), |id| {
            (id == "lib-1").then(|| "Movies (4K)".to_string())
        });
        assert_eq!(
            named,
            SyncStatus::Syncing {
                library_name: Some("Movies (4K)".to_string()),
                pages_done: 2,
                items_done: 40,
                total_items: Some(200),
            }
        );

        let unresolved = SyncStatus::from_activity(activity, |_| None);
        assert!(matches!(
            unresolved,
            SyncStatus::Syncing {
                library_name: None,
                ..
            }
        ));
    }

    #[test]
    fn trickplay_meta_ffi_round_trips_the_policy_struct() {
        let policy = playback_policy::trickplay::TrickplayMeta {
            width: 320,
            height: 180,
            tile_width: 10,
            tile_height: 10,
            interval_ms: 10_000,
            thumbnail_count: 1_000,
        };
        let ffi = TrickplayMetaFfi::from(policy);
        assert_eq!(ffi.width, 320);
        assert_eq!(ffi.height, 180);
        assert_eq!(ffi.tile_width, 10);
        assert_eq!(ffi.tile_height, 10);
        assert_eq!(ffi.interval_ms, 10_000);
        assert_eq!(ffi.thumbnail_count, 1_000);

        let back: playback_policy::trickplay::TrickplayMeta = ffi.into();
        assert_eq!(back, policy);
    }

    #[test]
    fn trickplay_tile_ffi_maps_1_to_1() {
        let tile = playback_policy::trickplay::TrickplayTile {
            image_index: 2,
            x: 640,
            y: 180,
        };
        let ffi = TrickplayTileFfi::from(tile);
        assert_eq!(ffi.image_index, 2);
        assert_eq!(ffi.x, 640);
        assert_eq!(ffi.y, 180);
    }

    #[test]
    fn sort_order_maps_1_to_1() {
        assert_eq!(
            media_cache::Sort::from(SortOrder::NameAsc),
            media_cache::Sort::NameAsc
        );
        assert_eq!(
            media_cache::Sort::from(SortOrder::DateCreatedDesc),
            media_cache::Sort::DateCreatedDesc
        );
        assert_eq!(
            media_cache::Sort::from(SortOrder::PremiereDateDesc),
            media_cache::Sort::PremiereDateDesc
        );
        assert_eq!(
            media_cache::Sort::from(SortOrder::IndexNumber),
            media_cache::Sort::IndexNumber
        );
    }

    #[test]
    fn grid_sort_field_maps_1_to_1_both_directions() {
        for (ffi, cache) in [
            (GridSortField::Name, media_cache::GridSortField::Name),
            (
                GridSortField::DateAdded,
                media_cache::GridSortField::DateAdded,
            ),
            (GridSortField::Year, media_cache::GridSortField::Year),
            (GridSortField::Runtime, media_cache::GridSortField::Runtime),
        ] {
            assert_eq!(media_cache::GridSortField::from(ffi), cache);
            assert_eq!(GridSortField::from(cache), ffi);
        }
        assert_eq!(GridSortField::default(), GridSortField::Name);
    }

    #[test]
    fn grid_sort_maps_1_to_1_both_directions() {
        let sort = GridSort {
            field: GridSortField::Year,
            descending: true,
        };
        let cache: media_cache::GridSort = sort.into();
        assert_eq!(cache.field, media_cache::GridSortField::Year);
        assert!(cache.descending);
        assert_eq!(GridSort::from(cache), sort);
        assert_eq!(GridSort::default(), GridSort::default());
    }

    #[test]
    fn watched_filter_maps_1_to_1_both_directions() {
        for (ffi, cache) in [
            (WatchedFilter::Any, media_cache::WatchedFilter::Any),
            (
                WatchedFilter::Unwatched,
                media_cache::WatchedFilter::Unwatched,
            ),
            (
                WatchedFilter::HasUnwatched,
                media_cache::WatchedFilter::HasUnwatched,
            ),
            (WatchedFilter::Watched, media_cache::WatchedFilter::Watched),
        ] {
            assert_eq!(media_cache::WatchedFilter::from(ffi), cache);
            assert_eq!(WatchedFilter::from(cache), ffi);
        }
    }

    #[test]
    fn status_filter_maps_1_to_1_both_directions() {
        for (ffi, cache) in [
            (StatusFilter::Any, media_cache::StatusFilter::Any),
            (
                StatusFilter::Continuing,
                media_cache::StatusFilter::Continuing,
            ),
            (StatusFilter::Ended, media_cache::StatusFilter::Ended),
        ] {
            assert_eq!(media_cache::StatusFilter::from(ffi), cache);
            assert_eq!(StatusFilter::from(cache), ffi);
        }
    }

    #[test]
    fn decade_maps_1_to_1_both_directions() {
        for (ffi, cache) in [
            (Decade::D2020s, media_cache::Decade::D2020s),
            (Decade::D2010s, media_cache::Decade::D2010s),
            (Decade::D2000s, media_cache::Decade::D2000s),
            (Decade::D1990s, media_cache::Decade::D1990s),
            (Decade::D1980s, media_cache::Decade::D1980s),
            (Decade::Older, media_cache::Decade::Older),
        ] {
            assert_eq!(media_cache::Decade::from(ffi), cache);
            assert_eq!(Decade::from(cache), ffi);
        }
    }

    #[test]
    fn grid_filters_map_to_the_mirror_with_the_deadline_read_against_now() {
        let filters = GridFilters {
            watched: WatchedFilter::Unwatched,
            genre: Some("Comedy".to_string()),
            decade: Some(Decade::D1990s),
            status: StatusFilter::Continuing,
            item_type: Some("Movie".to_string()),
            ends_by_ms: Some(1_000_000 + 90 * 60_000),
        };
        assert_eq!(
            filters.at(1_000_000),
            media_cache::GridFilters {
                watched: media_cache::WatchedFilter::Unwatched,
                genre: Some("Comedy".to_string()),
                decade: Some(media_cache::Decade::D1990s),
                status: media_cache::StatusFilter::Continuing,
                item_type: Some("Movie".to_string()),
                max_remaining_ticks: Some(90 * 60 * 10_000_000),
            }
        );
        for now in [1_000_000 + 90 * 60_000, 1_000_000 + 91 * 60_000] {
            assert_eq!(
                filters.at(now).max_remaining_ticks,
                None,
                "a deadline at or before now filters nothing"
            );
        }
        assert_eq!(GridFilters::default().at(0).max_remaining_ticks, None);
    }

    /// docs/16 §5: a prefs file saved before the deadline filter existed still loads.
    #[test]
    fn grid_prefs_saved_without_a_deadline_load_with_none() {
        let old = r#"{"sort":{"field":"DateAdded","descending":true},
            "filters":{"watched":"Unwatched","genre":"Drama","decade":null,"status":"Any"}}"#;
        let prefs: LibraryGridPrefs = serde_json::from_str(old).expect("an older file loads");
        assert_eq!(prefs.filters.ends_by_ms, None);
        assert_eq!(prefs.filters.genre.as_deref(), Some("Drama"));
    }

    #[test]
    fn grid_filters_default_matches_docs_16_defaults() {
        let defaults = GridFilters::default();
        assert_eq!(defaults.watched, WatchedFilter::Any);
        assert!(defaults.genre.is_none());
        assert!(defaults.decade.is_none());
        assert_eq!(defaults.status, StatusFilter::Any);
    }

    #[test]
    fn grid_counts_maps_1_to_1() {
        let counts = GridCounts::from(media_cache::GridCounts {
            filtered: 23,
            total: 342,
        });
        assert_eq!(
            counts,
            GridCounts {
                filtered: 23,
                total: 342,
            }
        );
    }

    #[test]
    fn grid_group_maps_1_to_1() {
        let group = GridGroup::from(media_cache::GridGroup {
            key: "A".to_string(),
            count: 12,
        });
        assert_eq!(
            group,
            GridGroup {
                key: "A".to_string(),
                count: 12,
            }
        );
    }

    #[test]
    fn library_grid_prefs_default_matches_docs_16_defaults() {
        let prefs = LibraryGridPrefs::default();
        assert_eq!(prefs.sort, GridSort::default());
        assert_eq!(prefs.sort.field, GridSortField::Name);
        assert!(!prefs.sort.descending);
        assert_eq!(prefs.filters, GridFilters::default());
    }

    #[test]
    fn library_grid_prefs_round_trips_through_json() {
        let original = LibraryGridPrefs {
            sort: GridSort {
                field: GridSortField::Runtime,
                descending: true,
            },
            filters: GridFilters {
                watched: WatchedFilter::Watched,
                genre: Some("Drama".to_string()),
                decade: Some(Decade::Older),
                status: StatusFilter::Ended,
                item_type: None,
                ends_by_ms: Some(1_700_000_000_000),
            },
        };
        let json = serde_json::to_vec(&original).expect("serialize");
        let loaded: LibraryGridPrefs = serde_json::from_slice(&json).expect("deserialize");
        assert_eq!(loaded, original);
    }

    #[test]
    fn view_snapshot_with_empty_collection_type_maps_to_none() {
        let snapshot: ViewSnapshot = media_cache::ViewSummary {
            id: "id-3".to_string(),
            name: "Recordings".to_string(),
            item_type: "CollectionFolder".to_string(),
            collection_type: String::new(),
        }
        .into();
        assert!(snapshot.collection_type.is_none());
    }

    #[test]
    fn image_kind_maps_1_to_1() {
        assert!(matches!(
            jellyfin_api::ImageKind::from(ImageKind::Primary),
            jellyfin_api::ImageKind::Primary
        ));
        assert!(matches!(
            jellyfin_api::ImageKind::from(ImageKind::Backdrop),
            jellyfin_api::ImageKind::Backdrop
        ));
        assert!(matches!(
            jellyfin_api::ImageKind::from(ImageKind::Thumb),
            jellyfin_api::ImageKind::Thumb
        ));
    }

    #[test]
    fn change_event_maps_1_to_1() {
        assert_eq!(
            ChangeEvent::from(media_cache::MirrorChange::Upserted {
                ids: vec!["a".to_string()],
                library_id: Some("view-a".to_string())
            }),
            ChangeEvent::Upserted {
                ids: vec!["a".to_string()],
                library_id: Some("view-a".to_string())
            }
        );
        assert_eq!(
            ChangeEvent::from(media_cache::MirrorChange::Removed {
                ids: vec!["b".to_string()],
                library_id: None
            }),
            ChangeEvent::Removed {
                ids: vec!["b".to_string()],
                library_id: None
            }
        );
        assert_eq!(
            ChangeEvent::from(media_cache::MirrorChange::ViewsChanged),
            ChangeEvent::ViewsChanged
        );
        assert_eq!(
            ChangeEvent::from(media_cache::MirrorChange::Refresh),
            ChangeEvent::Refresh
        );
    }

    #[test]
    fn video_codec_id_maps_1_to_1() {
        assert_eq!(
            jellyfin_core::VideoCodec::from(VideoCodecId::H264),
            jellyfin_core::VideoCodec::H264
        );
        assert_eq!(
            jellyfin_core::VideoCodec::from(VideoCodecId::Hevc),
            jellyfin_core::VideoCodec::Hevc
        );
        assert_eq!(
            jellyfin_core::VideoCodec::from(VideoCodecId::Av1),
            jellyfin_core::VideoCodec::Av1
        );
        assert_eq!(
            jellyfin_core::VideoCodec::from(VideoCodecId::Vp8),
            jellyfin_core::VideoCodec::Vp8
        );
        assert_eq!(
            jellyfin_core::VideoCodec::from(VideoCodecId::Vp9),
            jellyfin_core::VideoCodec::Vp9
        );
        assert_eq!(
            jellyfin_core::VideoCodec::from(VideoCodecId::Mpeg2Video),
            jellyfin_core::VideoCodec::Mpeg2Video
        );
        assert_eq!(
            jellyfin_core::VideoCodec::from(VideoCodecId::Vc1),
            jellyfin_core::VideoCodec::Vc1
        );
    }

    #[test]
    fn device_caps_maps_to_android_tv_caps_1_to_1() {
        let caps = DeviceCaps {
            max_streaming_bitrate: Some(6_000_000),
            video: vec![VideoCaps {
                codec: VideoCodecId::Hevc,
                profiles: vec!["main".to_string(), "main 10".to_string()],
                max_level: Some(153),
                profile_levels: vec![ProfileLevelCaps {
                    profile: "main 10".to_string(),
                    max_level: 120,
                }],
                max_width: Some(3840),
                max_height: Some(2160),
                unsupported_video_ranges: vec!["DOVI".to_string()],
            }],
            volume_adjustable: true,
        };
        let android: jellyfin_core::AndroidTvCaps = caps.into();
        assert_eq!(android.max_streaming_bitrate, Some(6_000_000));
        assert_eq!(android.video.len(), 1);
        let video = &android.video[0];
        assert_eq!(video.codec, jellyfin_core::VideoCodec::Hevc);
        assert_eq!(
            video.profiles,
            vec!["main".to_string(), "main 10".to_string()]
        );
        assert_eq!(video.max_level, Some(153));
        assert_eq!(video.profile_levels[0].profile, "main 10");
        assert_eq!(video.profile_levels[0].max_level, 120);
        assert_eq!(video.max_width, Some(3840));
        assert_eq!(video.max_height, Some(2160));
        assert_eq!(video.unsupported_video_ranges, vec!["DOVI".to_string()]);
    }

    #[test]
    fn device_caps_default_maps_to_android_tv_caps_default() {
        let android: jellyfin_core::AndroidTvCaps = DeviceCaps::default().into();
        assert_eq!(android, jellyfin_core::AndroidTvCaps::default());
    }

    #[test]
    fn view_snapshot_from_library_summary() {
        let snapshot: ViewSnapshot = media_cache::ViewSummary {
            id: "id-1".to_string(),
            name: "Movies".to_string(),
            item_type: "CollectionFolder".to_string(),
            collection_type: "movies".to_string(),
        }
        .into();
        assert_eq!(
            snapshot,
            ViewSnapshot {
                id: "id-1".to_string(),
                name: "Movies".to_string(),
                kind: ViewKind::Library,
                collection_type: Some("movies".to_string()),
            }
        );
    }

    #[test]
    fn view_snapshot_from_channel_summary_maps_to_channel_kind() {
        let snapshot: ViewSnapshot = media_cache::ViewSummary {
            id: "id-2".to_string(),
            name: "Recordings".to_string(),
            item_type: "Channel".to_string(),
            collection_type: String::new(),
        }
        .into();
        assert_eq!(
            snapshot,
            ViewSnapshot {
                id: "id-2".to_string(),
                name: "Recordings".to_string(),
                kind: ViewKind::Channel,
                collection_type: None,
            }
        );
    }

    fn sample_track_info(id: i64, kind: TrackKindFfi) -> TrackInfo {
        TrackInfo {
            id,
            kind,
            title: Some("Track title".to_string()),
            lang: Some("eng".to_string()),
            codec: Some("aac".to_string()),
            is_default: true,
            is_selected: false,
            is_forced: true,
            is_hearing_impaired: false,
        }
    }

    #[test]
    fn track_kind_ffi_maps_1_to_1() {
        assert_eq!(
            playback_policy::tracks::TrackKind::from(TrackKindFfi::Video),
            playback_policy::tracks::TrackKind::Video
        );
        assert_eq!(
            playback_policy::tracks::TrackKind::from(TrackKindFfi::Audio),
            playback_policy::tracks::TrackKind::Audio
        );
        assert_eq!(
            playback_policy::tracks::TrackKind::from(TrackKindFfi::Subtitle),
            playback_policy::tracks::TrackKind::Subtitle
        );
    }

    #[test]
    fn track_info_maps_every_field_onto_the_playback_policy_track() {
        let info = sample_track_info(42, TrackKindFfi::Audio);
        let track: playback_policy::tracks::Track = info.clone().into();
        assert_eq!(track.id, info.id);
        assert_eq!(track.kind, playback_policy::tracks::TrackKind::Audio);
        assert_eq!(track.title, info.title);
        assert_eq!(track.lang, info.lang);
        assert_eq!(track.codec, info.codec);
        assert_eq!(track.default, info.is_default);
        assert_eq!(track.selected, info.is_selected);
        assert_eq!(track.forced, info.is_forced);
    }

    #[test]
    fn track_decision_ffi_flattens_leave() {
        let decision = playback_policy::tracks::TrackDecision {
            audio: None,
            subtitle: playback_policy::tracks::SubtitleDecision::Leave,
        };
        let ffi: TrackDecisionFfi = decision.into();
        assert_eq!(ffi.audio_track_id, None);
        assert_eq!(ffi.subtitle_action, SubtitleActionFfi::Leave);
        assert_eq!(ffi.subtitle_track_id, None);
    }

    #[test]
    fn track_decision_ffi_flattens_off() {
        let decision = playback_policy::tracks::TrackDecision {
            audio: Some(7),
            subtitle: playback_policy::tracks::SubtitleDecision::Off,
        };
        let ffi: TrackDecisionFfi = decision.into();
        assert_eq!(ffi.audio_track_id, Some(7));
        assert_eq!(ffi.subtitle_action, SubtitleActionFfi::Off);
        assert_eq!(ffi.subtitle_track_id, None);
    }

    #[test]
    fn track_decision_ffi_flattens_a_specific_track_choice() {
        let decision = playback_policy::tracks::TrackDecision {
            audio: None,
            subtitle: playback_policy::tracks::SubtitleDecision::Track(3),
        };
        let ffi: TrackDecisionFfi = decision.into();
        assert_eq!(ffi.subtitle_track_id, Some(3));
        // subtitle_action is a documented don't-care placeholder here, but
        // pin its concrete value anyway so an accidental change is visible.
        assert_eq!(ffi.subtitle_action, SubtitleActionFfi::Leave);
    }

    // -- ItemDetail / Similar / MediaSegments (Detail+OSD tier-2) --

    #[test]
    fn person_info_from_base_item_person_maps_every_field() {
        let id = uuid::Uuid::parse_str("e2f5a5f1-1a0b-4b3a-9c2e-000000000001").expect("uuid");
        let person = jellyfin_api::models::BaseItemPerson {
            id: Some(id),
            name: Some("Some Actor".to_string()),
            role: Some("Some Role".to_string()),
            type_: Some(jellyfin_api::models::PersonKind::Actor),
            primary_image_tag: Some("tag".to_string()),
            ..Default::default()
        };
        let info = PersonInfo::from(&person);
        assert_eq!(info.id.as_deref(), Some(id.to_string()).as_deref());
        assert_eq!(info.name.as_deref(), Some("Some Actor"));
        assert_eq!(info.role.as_deref(), Some("Some Role"));
        assert_eq!(info.person_type.as_deref(), Some("Actor"));
        assert_eq!(info.primary_image_tag.as_deref(), Some("tag"));
    }

    #[test]
    fn media_stream_kind_maps_video_audio_subtitle_and_folds_the_rest_into_other() {
        use jellyfin_api::models::MediaStreamType;
        assert_eq!(
            MediaStreamKind::from(MediaStreamType::Video),
            MediaStreamKind::Video
        );
        assert_eq!(
            MediaStreamKind::from(MediaStreamType::Audio),
            MediaStreamKind::Audio
        );
        assert_eq!(
            MediaStreamKind::from(MediaStreamType::Subtitle),
            MediaStreamKind::Subtitle
        );
        for other in [
            MediaStreamType::EmbeddedImage,
            MediaStreamType::Data,
            MediaStreamType::Lyric,
            MediaStreamType::Unrecognized,
        ] {
            assert_eq!(MediaStreamKind::from(other), MediaStreamKind::Other);
        }
    }

    #[test]
    fn media_stream_info_from_media_stream_maps_every_field() {
        let stream = jellyfin_api::models::MediaStream {
            index: Some(1),
            type_: Some(jellyfin_api::models::MediaStreamType::Video),
            codec: Some("hevc".to_string()),
            language: Some("eng".to_string()),
            display_title: Some("2160p HEVC".to_string()),
            width: Some(3840),
            height: Some(2160),
            channels: Some(6),
            bit_rate: Some(15_000_000),
            bit_depth: Some(10),
            is_default: Some(true),
            video_range: Some(jellyfin_api::models::VideoRange::Hdr),
            video_range_type: Some(jellyfin_api::models::VideoRangeType::Dovi),
            profile: Some("Main 10".to_string()),
            sample_rate: Some(48_000),
            average_frame_rate: Some(23.976),
            real_frame_rate: Some(24.0),
            ..Default::default()
        };
        let info = MediaStreamInfo::from(&stream);
        assert_eq!(info.index, Some(1));
        assert_eq!(info.stream_type, MediaStreamKind::Video);
        assert_eq!(info.codec.as_deref(), Some("hevc"));
        assert_eq!(info.language.as_deref(), Some("eng"));
        assert_eq!(info.display_title.as_deref(), Some("2160p HEVC"));
        assert_eq!(info.width, Some(3840));
        assert_eq!(info.height, Some(2160));
        assert_eq!(info.channels, Some(6));
        assert_eq!(info.bit_rate, Some(15_000_000));
        assert_eq!(info.bit_depth, Some(10));
        assert!(info.is_default);
        assert_eq!(info.video_range.as_deref(), Some("HDR"));
        assert_eq!(info.video_range_type.as_deref(), Some("DOVI"));
        assert_eq!(info.profile.as_deref(), Some("Main 10"));
        assert_eq!(info.sample_rate, Some(48_000));
        // average_frame_rate is present, so it wins over real_frame_rate.
        assert_eq!(info.avg_frame_rate, Some(23.976));
    }

    #[test]
    fn media_stream_info_defaults_missing_is_default_and_stream_type_to_safe_values() {
        let stream = jellyfin_api::models::MediaStream::default();
        let info = MediaStreamInfo::from(&stream);
        assert!(!info.is_default);
        assert_eq!(info.stream_type, MediaStreamKind::Other);
        assert_eq!(info.video_range, None);
        assert_eq!(info.profile, None);
        assert_eq!(info.sample_rate, None);
        assert_eq!(info.avg_frame_rate, None);
    }

    /// When only `RealFrameRate` is populated, `avg_frame_rate` falls
    /// back to it rather than staying `None`.
    #[test]
    fn media_stream_info_avg_frame_rate_falls_back_to_real_frame_rate() {
        let stream = jellyfin_api::models::MediaStream {
            average_frame_rate: None,
            real_frame_rate: Some(29.97),
            ..Default::default()
        };
        let info = MediaStreamInfo::from(&stream);
        assert_eq!(info.avg_frame_rate, Some(29.97));
    }

    #[test]
    fn chapter_info_ffi_from_chapter_info_maps_every_field() {
        let chapter = jellyfin_api::models::ChapterInfo {
            name: Some("Chapter 1".to_string()),
            start_position_ticks: Some(12_345),
            image_tag: Some("chap-tag".to_string()),
            ..Default::default()
        };
        let ffi = ChapterInfoFfi::from(&chapter);
        assert_eq!(ffi.name.as_deref(), Some("Chapter 1"));
        assert_eq!(ffi.start_position_ticks, 12_345);
        assert_eq!(ffi.image_tag.as_deref(), Some("chap-tag"));
    }

    #[test]
    fn chapter_info_ffi_defaults_missing_start_position_to_zero() {
        let chapter = jellyfin_api::models::ChapterInfo::default();
        let ffi = ChapterInfoFfi::from(&chapter);
        assert_eq!(ffi.start_position_ticks, 0);
    }

    #[test]
    fn media_segment_kind_folds_unknown_and_unrecognized_together() {
        use jellyfin_api::models::MediaSegmentType;
        assert_eq!(
            MediaSegmentKind::from(MediaSegmentType::Unknown),
            MediaSegmentKind::Unknown
        );
        assert_eq!(
            MediaSegmentKind::from(MediaSegmentType::Unrecognized),
            MediaSegmentKind::Unknown
        );
        assert_eq!(
            MediaSegmentKind::from(MediaSegmentType::Intro),
            MediaSegmentKind::Intro
        );
        assert_eq!(
            MediaSegmentKind::from(MediaSegmentType::Outro),
            MediaSegmentKind::Outro
        );
        assert_eq!(
            MediaSegmentKind::from(MediaSegmentType::Recap),
            MediaSegmentKind::Recap
        );
        assert_eq!(
            MediaSegmentKind::from(MediaSegmentType::Preview),
            MediaSegmentKind::Preview
        );
        assert_eq!(
            MediaSegmentKind::from(MediaSegmentType::Commercial),
            MediaSegmentKind::Commercial
        );
    }

    #[test]
    fn media_segment_from_dto_maps_ticks_and_defaults_missing_ones_to_zero() {
        let dto = jellyfin_api::models::MediaSegmentDto {
            type_: Some(jellyfin_api::models::MediaSegmentType::Outro),
            start_ticks: Some(100),
            end_ticks: None,
            ..Default::default()
        };
        let segment = MediaSegment::from(dto);
        assert_eq!(segment.segment_type, MediaSegmentKind::Outro);
        assert_eq!(segment.start_ticks, 100);
        assert_eq!(segment.end_ticks, 0);
    }

    fn sample_series_dto() -> jellyfin_api::models::BaseItemDto {
        jellyfin_api::models::BaseItemDto {
            id: Some(uuid::Uuid::parse_str("e2f5a5f1-1a0b-4b3a-9c2e-000000000002").expect("uuid")),
            name: Some("Sample Series".to_string()),
            type_: Some(jellyfin_api::models::BaseItemKind::Series),
            series_name: Some("Parent Series".to_string()),
            parent_index_number: Some(2),
            index_number: Some(7),
            premiere_date: Some(
                chrono::DateTime::parse_from_rfc3339("2007-06-03T00:00:00Z")
                    .expect("valid rfc3339")
                    .with_timezone(&chrono::Utc),
            ),
            user_data: Some(jellyfin_api::models::UserItemDataDto {
                is_favorite: None,
                item_id: None,
                key: Some("sample-key".to_string()),
                play_count: Some(3),
                last_played_date: Some(
                    chrono::DateTime::parse_from_rfc3339("2025-04-07T00:00:00Z")
                        .expect("valid rfc3339")
                        .with_timezone(&chrono::Utc),
                ),
                likes: None,
                playback_position_ticks: None,
                played: None,
                played_percentage: None,
                rating: None,
                unplayed_item_count: None,
            }),
            genres: vec!["Drama".to_string(), "Crime".to_string()],
            official_rating: Some("TV-MA".to_string()),
            community_rating: Some(8.5),
            critic_rating: Some(92.0),
            production_year: Some(2007),
            status: Some("Continuing".to_string()),
            studios: vec![jellyfin_api::models::NameGuidPair {
                id: None,
                name: Some("Example Network".to_string()),
            }],
            overview: Some("A synopsis.".to_string()),
            run_time_ticks: Some(30_000_000_000),
            container: Some("mkv".to_string()),
            people: vec![
                jellyfin_api::models::BaseItemPerson {
                    name: Some("Some Actor".to_string()),
                    type_: Some(jellyfin_api::models::PersonKind::Actor),
                    ..Default::default()
                },
                jellyfin_api::models::BaseItemPerson {
                    name: Some("Some Director".to_string()),
                    type_: Some(jellyfin_api::models::PersonKind::Director),
                    ..Default::default()
                },
                jellyfin_api::models::BaseItemPerson {
                    name: Some("Some Writer".to_string()),
                    type_: Some(jellyfin_api::models::PersonKind::Writer),
                    ..Default::default()
                },
            ],
            media_streams: vec![jellyfin_api::models::MediaStream {
                type_: Some(jellyfin_api::models::MediaStreamType::Video),
                codec: Some("h264".to_string()),
                ..Default::default()
            }],
            chapters: vec![jellyfin_api::models::ChapterInfo {
                name: Some("Chapter 1".to_string()),
                start_position_ticks: Some(0),
                ..Default::default()
            }],
            date_created: Some(
                chrono::DateTime::parse_from_rfc3339("2020-01-02T03:04:05Z")
                    .expect("valid rfc3339")
                    .with_timezone(&chrono::Utc),
            ),
            media_sources: vec![jellyfin_api::models::MediaSourceInfo {
                size: Some(123_456_789),
                path: Some("/data/Shows/Sample Series/S04/S04E18.mkv".to_string()),
                ..Default::default()
            }],
            recursive_item_count: Some(42),
            child_count: Some(3),
            ..Default::default()
        }
    }

    #[test]
    fn item_detail_from_base_item_dto_maps_every_field() {
        let dto = sample_series_dto();
        let detail = ItemDetail::from(&dto);
        assert_eq!(detail.id, dto.id.expect("id").to_string());
        assert_eq!(detail.name, "Sample Series");
        assert_eq!(detail.item_type, "Series");
        assert_eq!(detail.series_name.as_deref(), Some("Parent Series"));
        assert_eq!(detail.parent_index_number, Some(2));
        assert_eq!(detail.index_number, Some(7));
        assert_eq!(
            detail.premiere_date.as_deref(),
            Some("2007-06-03T00:00:00+00:00")
        );
        assert_eq!(detail.play_count, 3);
        assert_eq!(
            detail.last_played_date.as_deref(),
            Some("2025-04-07T00:00:00+00:00")
        );
        assert_eq!(
            detail.genres,
            vec!["Drama".to_string(), "Crime".to_string()]
        );
        assert_eq!(detail.official_rating.as_deref(), Some("TV-MA"));
        assert_eq!(detail.community_rating, Some(8.5));
        assert_eq!(detail.critic_rating, Some(92.0));
        assert_eq!(detail.production_year, Some(2007));
        // No `EndDate` on this fixture -- a still-Continuing series has none.
        assert_eq!(detail.end_year, None);
        assert_eq!(detail.status.as_deref(), Some("Continuing"));
        assert_eq!(detail.studios, vec!["Example Network".to_string()]);
        assert_eq!(detail.overview.as_deref(), Some("A synopsis."));
        assert_eq!(detail.run_time_ticks, Some(30_000_000_000));
        assert_eq!(detail.container.as_deref(), Some("mkv"));
        assert_eq!(detail.people.len(), 3);
        assert_eq!(detail.people[0].name.as_deref(), Some("Some Actor"));
        assert_eq!(detail.media_streams.len(), 1);
        assert_eq!(detail.media_streams[0].codec.as_deref(), Some("h264"));
        assert_eq!(detail.chapters.len(), 1);
        assert_eq!(detail.chapters[0].name.as_deref(), Some("Chapter 1"));
        assert_eq!(
            detail.date_created.as_deref(),
            Some("2020-01-02T03:04:05+00:00")
        );
        assert_eq!(detail.size_bytes, Some(123_456_789));
        assert_eq!(detail.recursive_item_count, Some(42));
        assert_eq!(detail.child_count, Some(3));
        assert_eq!(detail.directors, vec!["Some Director".to_string()]);
        assert_eq!(detail.writers, vec!["Some Writer".to_string()]);
    }

    #[test]
    fn playback_osd_detail_maps_only_container_streams_and_chapters() {
        let dto = sample_series_dto();
        let detail = PlaybackOsdDetail::of(&dto, "ms-1");
        assert_eq!(detail.container.as_deref(), Some("mkv"));
        assert_eq!(detail.media_streams.len(), 1);
        assert_eq!(detail.media_streams[0].codec.as_deref(), Some("h264"));
        assert_eq!(detail.chapters.len(), 1);
        assert_eq!(detail.chapters[0].name.as_deref(), Some("Chapter 1"));
        assert_eq!(detail.size_bytes, Some(123_456_789));
        assert_eq!(
            detail.path.as_deref(),
            Some("/data/Shows/Sample Series/S04/S04E18.mkv")
        );
    }

    /// The stats sheet describes the playing file: a multi-version item's size and path come from
    /// the source being played, not the first one listed.
    #[test]
    fn playback_osd_detail_size_and_path_come_from_the_playing_media_source() {
        let source = |id: &str, size: i64| jellyfin_api::models::MediaSourceInfo {
            id: Some(id.to_string()),
            size: Some(size),
            path: Some(format!("/data/{id}.mkv")),
            ..Default::default()
        };
        let dto = jellyfin_api::models::BaseItemDto {
            media_sources: vec![source("ms-1", 1), source("ms-2", 2)],
            ..Default::default()
        };
        let playing = PlaybackOsdDetail::of(&dto, "ms-2");
        assert_eq!(playing.size_bytes, Some(2));
        assert_eq!(playing.path.as_deref(), Some("/data/ms-2.mkv"));
        let unknown = PlaybackOsdDetail::of(&dto, "ms-9");
        assert_eq!(
            unknown.size_bytes,
            Some(1),
            "falls back to the first source"
        );
    }

    /// docs/07 Several versions: until the server has built the playing version's tiles there is no
    /// scrub preview, since their URL names that version; a lone source keeps any manifest.
    #[test]
    fn a_version_without_its_own_tiles_has_no_trickplay() {
        let dto = |sources: &[&str]| -> jellyfin_api::models::BaseItemDto {
            let sources: Vec<_> = sources
                .iter()
                .map(|id| serde_json::json!({ "Id": id }))
                .collect();
            let sheet = serde_json::json!({ "Width": 320, "Height": 180, "TileWidth": 10,
                "TileHeight": 10, "ThumbnailCount": 5, "Interval": 1000, "Bandwidth": 1 });
            serde_json::from_value(serde_json::json!({
                "MediaSources": sources, "Trickplay": { "ms-1": { "320": sheet } }
            }))
            .expect("a dto")
        };
        let tiles = |sources: &[&str], id: &str| {
            PlaybackOsdDetail::of(&dto(sources), id).trickplay.is_some()
        };
        assert!(tiles(&["ms-1", "ms-2"], "ms-1"));
        assert!(!tiles(&["ms-1", "ms-2"], "ms-2"));
        assert!(tiles(&["ms-1"], "ms-9"));
    }

    #[test]
    fn playback_osd_detail_size_bytes_and_path_are_none_when_the_server_sent_no_media_sources() {
        let dto = jellyfin_api::models::BaseItemDto::default();
        let detail = PlaybackOsdDetail::of(&dto, "ms-1");
        assert_eq!(detail.size_bytes, None);
        assert_eq!(detail.path, None);
    }

    #[test]
    fn item_detail_date_created_size_bytes_and_counts_are_none_when_the_server_omits_them() {
        let dto = jellyfin_api::models::BaseItemDto::default();
        let detail = ItemDetail::from(&dto);
        assert_eq!(detail.date_created, None);
        assert_eq!(detail.size_bytes, None);
        assert_eq!(detail.recursive_item_count, None);
        assert_eq!(detail.child_count, None);
        assert!(detail.directors.is_empty());
        assert!(detail.writers.is_empty());
    }

    /// `JellybeamCore::item_detail_local` maps the mirror's stored DTO through this same impl: the
    /// sync-requested fields survive, everything the sync never asks for stays empty.
    #[test]
    fn item_detail_from_a_sync_shaped_dto_carries_overview_genres_and_added_date_only() {
        let mut dto = jellyfin_api::models::BaseItemDto::default();
        dto.overview = Some("A synopsis.".to_string());
        dto.genres = vec!["Drama".to_string()];
        dto.date_created = Some("2024-01-02T03:04:05Z".parse().expect("date"));
        let detail = ItemDetail::from(&dto);
        assert_eq!(detail.overview.as_deref(), Some("A synopsis."));
        assert_eq!(detail.genres, vec!["Drama".to_string()]);
        assert!(detail.date_created.is_some());
        assert!(
            detail.people.is_empty()
                && detail.media_streams.is_empty()
                && detail.studios.is_empty()
        );
        assert_eq!(
            (
                detail.size_bytes,
                detail.child_count,
                detail.recursive_item_count
            ),
            (None, None, None)
        );
    }

    #[test]
    fn item_detail_carries_extras_counts_and_remote_trailers_dropping_urlless_entries() {
        let media_url = |name: Option<&str>, url: Option<&str>| jellyfin_api::models::MediaUrl {
            name: name.map(str::to_string),
            url: url.map(str::to_string),
        };
        let mut dto = jellyfin_api::models::BaseItemDto::default();
        dto.local_trailer_count = Some(2);
        dto.special_feature_count = Some(5);
        dto.remote_trailers = vec![
            media_url(Some("Teaser"), Some("https://trailers.test/watch?v=one")),
            media_url(Some("No link"), None),
            media_url(None, Some("   ")),
            media_url(None, Some("https://trailers.test/watch?v=two")),
        ];
        let detail = ItemDetail::from(&dto);
        assert_eq!(
            (detail.local_trailer_count, detail.special_feature_count),
            (2, 5)
        );
        assert_eq!(
            detail.remote_trailers,
            vec![
                RemoteTrailer {
                    name: Some("Teaser".to_string()),
                    url: "https://trailers.test/watch?v=one".to_string(),
                },
                RemoteTrailer {
                    name: None,
                    url: "https://trailers.test/watch?v=two".to_string(),
                },
            ]
        );

        let bare = ItemDetail::from(&jellyfin_api::models::BaseItemDto::default());
        assert_eq!(
            (bare.local_trailer_count, bare.special_feature_count),
            (0, 0)
        );
        assert!(bare.remote_trailers.is_empty());
    }

    #[test]
    fn extra_item_keeps_the_servers_extra_type_string_and_drops_idless_dtos() {
        use jellyfin_api::models::{BaseItemDto, ExtraType};
        let id = uuid::Uuid::parse_str("00000000-0000-4000-8000-000000000a01").expect("uuid");
        let dto = BaseItemDto {
            id: Some(id),
            name: Some("Making Of".to_string()),
            extra_type: Some(ExtraType::BehindTheScenes),
            run_time_ticks: Some(300_230_000),
            ..Default::default()
        };
        assert_eq!(
            ExtraItem::try_from(&dto),
            Ok(ExtraItem {
                id: id.to_string(),
                name: "Making Of".to_string(),
                extra_type: Some("BehindTheScenes".to_string()),
                run_time_ticks: Some(300_230_000),
            })
        );

        let bare = BaseItemDto {
            id: Some(id),
            ..Default::default()
        };
        assert_eq!(
            ExtraItem::try_from(&bare),
            Ok(ExtraItem {
                id: id.to_string(),
                name: String::new(),
                extra_type: None,
                run_time_ticks: None,
            }),
            "a missing name is empty, a missing ExtraType is None"
        );
        assert_eq!(ExtraItem::try_from(&BaseItemDto::default()), Err(()));
    }

    #[test]
    fn item_detail_size_bytes_comes_from_the_first_media_source_only() {
        let mut dto = sample_series_dto();
        dto.media_sources = vec![
            jellyfin_api::models::MediaSourceInfo {
                size: Some(111),
                ..Default::default()
            },
            jellyfin_api::models::MediaSourceInfo {
                size: Some(222),
                ..Default::default()
            },
        ];
        let detail = ItemDetail::from(&dto);
        assert_eq!(detail.size_bytes, Some(111));
    }

    #[test]
    fn item_detail_end_year_comes_from_end_date_when_present() {
        let mut dto = sample_series_dto();
        dto.status = Some("Ended".to_string());
        dto.end_date = Some(
            chrono::DateTime::parse_from_rfc3339("2013-06-01T00:00:00Z")
                .expect("valid rfc3339")
                .with_timezone(&chrono::Utc),
        );
        let detail = ItemDetail::from(&dto);
        assert_eq!(detail.end_year, Some(2013));
        assert_eq!(detail.status.as_deref(), Some("Ended"));
    }

    #[test]
    fn item_detail_people_is_capped_at_twelve() {
        let mut dto = sample_series_dto();
        dto.people = (0..20)
            .map(|i| jellyfin_api::models::BaseItemPerson {
                name: Some(format!("Person {i}")),
                ..Default::default()
            })
            .collect();
        let detail = ItemDetail::from(&dto);
        assert_eq!(detail.people.len(), 12);
        assert_eq!(detail.people[0].name.as_deref(), Some("Person 0"));
    }

    /// A director/writer past position 12 in a large cast must still show
    /// up on `directors`/`writers`, extracted from the full list.
    #[test]
    fn item_detail_directors_and_writers_survive_the_people_cap() {
        let mut dto = sample_series_dto();
        let mut people: Vec<jellyfin_api::models::BaseItemPerson> = (0..20)
            .map(|i| jellyfin_api::models::BaseItemPerson {
                name: Some(format!("Actor {i}")),
                type_: Some(jellyfin_api::models::PersonKind::Actor),
                ..Default::default()
            })
            .collect();
        people.push(jellyfin_api::models::BaseItemPerson {
            name: Some("Late Director".to_string()),
            type_: Some(jellyfin_api::models::PersonKind::Director),
            ..Default::default()
        });
        people.push(jellyfin_api::models::BaseItemPerson {
            name: Some("Late Writer".to_string()),
            type_: Some(jellyfin_api::models::PersonKind::Writer),
            ..Default::default()
        });
        dto.people = people;

        let detail = ItemDetail::from(&dto);
        assert_eq!(detail.people.len(), 12);
        assert!(detail
            .people
            .iter()
            .all(|p| p.name.as_deref() != Some("Late Director")));
        assert_eq!(detail.directors, vec!["Late Director".to_string()]);
        assert_eq!(detail.writers, vec!["Late Writer".to_string()]);
    }

    #[test]
    fn card_try_from_base_item_dto_maps_every_field() {
        let id = uuid::Uuid::parse_str("e2f5a5f1-1a0b-4b3a-9c2e-000000000003").expect("uuid");
        let mut image_tags = std::collections::HashMap::new();
        image_tags.insert("Primary".to_string(), "primary-tag".to_string());
        let dto = jellyfin_api::models::BaseItemDto {
            id: Some(id),
            name: Some("Sample Movie".to_string()),
            type_: Some(jellyfin_api::models::BaseItemKind::Movie),
            image_tags,
            backdrop_image_tags: vec!["backdrop-tag".to_string()],
            run_time_ticks: Some(72_000_000_000),
            production_year: Some(2020),
            user_data: Some(jellyfin_api::models::UserItemDataDto {
                played: Some(true),
                playback_position_ticks: Some(36_000_000_000),
                key: Some("k".to_string()),
                item_id: None,
                last_played_date: None,
                likes: None,
                play_count: None,
                played_percentage: None,
                rating: None,
                is_favorite: None,
                unplayed_item_count: None,
            }),
            ..Default::default()
        };
        let card = Card::try_from(&dto).expect("has id");
        assert_eq!(card.id, id.to_string());
        assert_eq!(card.item_type, "Movie");
        assert_eq!(card.name, "Sample Movie");
        assert_eq!(card.primary_tag.as_deref(), Some("primary-tag"));
        assert_eq!(card.backdrop_tag.as_deref(), Some("backdrop-tag"));
        assert_eq!(card.runtime_ticks, Some(72_000_000_000));
        assert_eq!(card.production_year, Some(2020));
        assert!(card.played);
        assert_eq!(card.position_ticks, 36_000_000_000);
        assert_eq!(card.library_id, None);
    }

    /// docs/07 §1: the series Thumb ids carry over from the wire DTO.
    #[test]
    fn card_try_from_base_item_dto_carries_parent_thumb() {
        let id = uuid::Uuid::parse_str("e2f5a5f1-1a0b-4b3a-9c2e-000000000004").expect("uuid");
        let series = uuid::Uuid::parse_str("e2f5a5f1-1a0b-4b3a-9c2e-000000000005").expect("uuid");
        let dto = jellyfin_api::models::BaseItemDto {
            id: Some(id),
            type_: Some(jellyfin_api::models::BaseItemKind::Episode),
            parent_thumb_item_id: Some(series),
            parent_thumb_image_tag: Some("series-thumb".to_string()),
            ..Default::default()
        };
        let card = Card::try_from(&dto).expect("has id");
        assert_eq!(card.parent_thumb_item_id, Some(series.to_string()));
        assert_eq!(card.parent_thumb_tag.as_deref(), Some("series-thumb"));
    }

    /// Handoff §9: a live song carries its served gains in dB, and none when unserved.
    #[test]
    fn card_try_from_base_item_dto_carries_normalization_gains() {
        let id = uuid::Uuid::parse_str("e2f5a5f1-1a0b-4b3a-9c2e-000000000006").expect("uuid");
        let dto = jellyfin_api::models::BaseItemDto {
            id: Some(id),
            type_: Some(jellyfin_api::models::BaseItemKind::Audio),
            normalization_gain: Some(-6.5),
            album_normalization_gain: Some(-7.25),
            ..Default::default()
        };
        let card = Card::try_from(&dto).expect("has id");
        assert_eq!(card.normalization_gain, Some(-6.5));
        assert_eq!(card.album_normalization_gain, Some(-7.25));
        let bare = Card::try_from(&jellyfin_api::models::BaseItemDto {
            id: Some(id),
            ..Default::default()
        })
        .expect("has id");
        assert_eq!(
            (bare.normalization_gain, bare.album_normalization_gain),
            (None, None)
        );
    }

    /// A list cell drops only the overview; every other field matches the full card.
    #[test]
    fn a_list_cell_is_the_full_card_without_its_overview() {
        let row = media_cache::CardRow {
            overview: Some("Synthetic synopsis".to_string()),
            ..crate::object::tests::grace_row("Movie", Some(42))
        };
        let full = Card::from(row.clone());
        assert_eq!(full.overview.as_deref(), Some("Synthetic synopsis"));
        assert_eq!(
            Card::list_cell(row),
            Card {
                overview: None,
                ..full
            }
        );
    }

    /// A mirrored row's play count and album artist id reach its card unchanged.
    #[test]
    fn card_from_a_mirror_row_carries_play_count_and_album_artist_id() {
        let row = media_cache::CardRow {
            play_count: 9,
            album_artist_id: Some("synthetic-artist".to_string()),
            ..crate::object::tests::grace_row("Audio", None)
        };
        let card = Card::from(row);
        assert_eq!(
            (card.play_count, card.album_artist_id.as_deref()),
            (9, Some("synthetic-artist"))
        );
    }

    /// A live song carries its play count and its first album artist's id; no count reads 0.
    #[test]
    fn card_try_from_base_item_dto_carries_play_count_and_album_artist_id() {
        let id = uuid::Uuid::parse_str("e2f5a5f1-1a0b-4b3a-9c2e-000000000007").expect("uuid");
        let artist = uuid::Uuid::parse_str("e2f5a5f1-1a0b-4b3a-9c2e-000000000008").expect("uuid");
        let other = uuid::Uuid::parse_str("e2f5a5f1-1a0b-4b3a-9c2e-000000000009").expect("uuid");
        let pair = |id| jellyfin_api::models::NameGuidPair {
            id: Some(id),
            name: Some("Synthetic".to_string()),
        };
        let dto = jellyfin_api::models::BaseItemDto {
            id: Some(id),
            type_: Some(jellyfin_api::models::BaseItemKind::Audio),
            album_artists: vec![pair(artist), pair(other)],
            user_data: Some(jellyfin_api::models::UserItemDataDto {
                play_count: Some(7),
                ..Default::default()
            }),
            ..Default::default()
        };
        let card = Card::try_from(&dto).expect("has id");
        assert_eq!(card.play_count, 7);
        assert_eq!(card.album_artist_id, Some(artist.to_string()));
        let bare = Card::try_from(&jellyfin_api::models::BaseItemDto {
            id: Some(id),
            ..Default::default()
        })
        .expect("has id");
        assert_eq!((bare.play_count, bare.album_artist_id), (0, None));
    }

    /// A playlist's `MediaType` reaches its card verbatim, live or mirrored; none when unsent.
    #[test]
    fn card_carries_media_type_from_a_live_dto_and_a_mirror_row() {
        let id = uuid::Uuid::parse_str("e2f5a5f1-1a0b-4b3a-9c2e-000000000010").expect("uuid");
        let dto = jellyfin_api::models::BaseItemDto {
            id: Some(id),
            type_: Some(jellyfin_api::models::BaseItemKind::Playlist),
            media_type: Some(jellyfin_api::models::MediaType::Audio),
            ..Default::default()
        };
        assert_eq!(
            Card::try_from(&dto).expect("has id").media_type.as_deref(),
            Some("Audio")
        );
        let bare = Card::try_from(&jellyfin_api::models::BaseItemDto {
            id: Some(id),
            ..Default::default()
        })
        .expect("has id");
        assert_eq!(bare.media_type, None);
        let row = media_cache::CardRow {
            media_type: Some("Audio".to_string()),
            ..crate::object::tests::grace_row("Playlist", None)
        };
        assert_eq!(Card::from(row).media_type.as_deref(), Some("Audio"));
    }

    #[test]
    fn card_try_from_base_item_dto_without_id_fails() {
        let dto = jellyfin_api::models::BaseItemDto::default();
        assert!(Card::try_from(&dto).is_err());
    }

    // -- playability (docs/18 §6) --

    /// An unconstrained H.264 decoder plus an HEVC one that lists Main only.
    fn playability_profile(tolerate: bool) -> jellyfin_api::models::DeviceProfile {
        let decoder = |codec, profiles: &[&str]| jellyfin_core::VideoCodecCaps {
            codec,
            profiles: profiles.iter().map(|p| p.to_string()).collect(),
            max_level: None,
            profile_levels: vec![],
            max_width: None,
            max_height: None,
            unsupported_video_ranges: vec![],
        };
        let caps = jellyfin_core::AndroidTvCaps {
            max_streaming_bitrate: None,
            video: vec![
                decoder(jellyfin_core::VideoCodec::H264, &[]),
                decoder(jellyfin_core::VideoCodec::Hevc, &["main"]),
            ],
        };
        jellyfin_core::android_tv_profile(&caps, tolerate)
    }

    /// An HEVC Main 10 version: the decoder exists, its profile is not listed.
    fn main10_version() -> jellyfin_api::models::MediaSourceInfo {
        let mut source = version("hevc");
        source.media_streams[0].profile = Some("Main 10".to_string());
        source
    }

    fn version(codec: &str) -> jellyfin_api::models::MediaSourceInfo {
        use jellyfin_api::models::{MediaSourceInfo, MediaStream, MediaStreamType};
        MediaSourceInfo {
            media_streams: vec![MediaStream {
                type_: Some(MediaStreamType::Video),
                codec: Some(codec.to_string()),
                ..Default::default()
            }],
            ..Default::default()
        }
    }

    #[test]
    fn playability_follows_the_mode_the_miss_and_the_transcoding_policy() {
        use crate::settings::PlaybackQuality::{Auto, Cap, DirectPlay as Direct};
        use Playability::{DirectPlay, Unknown, WillTranscode, WontPlay};
        let wont = |codec: &str| WontPlay {
            reason: PlayabilityReason::VideoCodec,
            value: Some(codec.to_string()),
        };
        let will = |codec: &str| WillTranscode {
            reason: Some(PlayabilityReason::VideoCodec),
            value: Some(codec.to_string()),
        };
        let transcodes = || WillTranscode {
            reason: None,
            value: None,
        };
        let cap = Cap { max_bps: 8_000_000 };
        let no_stream = jellyfin_api::models::MediaSourceInfo::default();
        // (label, sources, quality, video_transcoding, expected)
        let rows = [
            (
                "direct play, plays",
                vec![version("h264")],
                Direct,
                Some(true),
                DirectPlay,
            ),
            (
                "direct play, miss",
                vec![version("av1")],
                Direct,
                Some(true),
                wont("av1"),
            ),
            (
                "auto, plays",
                vec![version("h264")],
                Auto,
                Some(false),
                DirectPlay,
            ),
            (
                "auto, miss, allowed",
                vec![version("av1")],
                Auto,
                Some(true),
                will("av1"),
            ),
            (
                "auto, miss, unknown policy",
                vec![version("av1")],
                Auto,
                None,
                will("av1"),
            ),
            (
                "auto, miss, forbidden",
                vec![version("av1")],
                Auto,
                Some(false),
                wont("av1"),
            ),
            (
                "cap, allowed",
                vec![version("h264")],
                cap,
                Some(true),
                transcodes(),
            ),
            (
                "cap, unknown policy",
                vec![version("h264")],
                cap,
                None,
                transcodes(),
            ),
            (
                "cap, forbidden",
                vec![version("h264")],
                cap,
                Some(false),
                WontPlay {
                    reason: PlayabilityReason::NoServerTranscoding,
                    value: None,
                },
            ),
            (
                "one playable version",
                vec![version("av1"), version("h264")],
                Direct,
                Some(true),
                DirectPlay,
            ),
            (
                "first version names the miss",
                vec![version("av1"), version("mpeg4")],
                Direct,
                Some(true),
                wont("av1"),
            ),
            (
                "no streams",
                vec![no_stream.clone()],
                Auto,
                Some(true),
                Unknown,
            ),
            (
                "a miss beside a blind version stays unknown, direct play",
                vec![version("av1"), no_stream.clone()],
                Direct,
                Some(true),
                Unknown,
            ),
            (
                "a miss beside a blind version stays unknown, auto",
                vec![no_stream.clone(), version("av1")],
                Auto,
                Some(false),
                Unknown,
            ),
            (
                "a blind version beside a pass plays",
                vec![no_stream.clone(), version("h264")],
                Direct,
                Some(true),
                DirectPlay,
            ),
            (
                "cap ignores misses beside a blind version",
                vec![version("av1"), no_stream],
                cap,
                Some(true),
                transcodes(),
            ),
            (
                "no sources",
                vec![],
                Cap { max_bps: 1 },
                Some(false),
                Unknown,
            ),
        ];
        for (label, sources, quality, transcoding, expected) in rows {
            assert_eq!(
                playability(
                    &playability_profile(true),
                    &sources,
                    &quality,
                    transcoding,
                    true
                ),
                expected,
                "{label}"
            );
        }
    }

    /// docs/18 §6: with the server refusing Direct Play, the cell and the Play button give one
    /// answer for every mode, Tolerate setting and kind of miss.
    #[test]
    fn the_detail_cell_and_play_never_disagree() {
        use crate::object::{resolve_plan, ResolvedPlan};
        use crate::settings::PlaybackQuality;
        for quality in [PlaybackQuality::DirectPlay, PlaybackQuality::Auto] {
            for tolerate in [true, false] {
                for source in [version("h264"), version("av1"), main10_version()] {
                    let profile = playability_profile(tolerate);
                    let cell = playability(
                        &profile,
                        std::slice::from_ref(&source),
                        &quality,
                        Some(true),
                        tolerate,
                    );
                    let miss = jellyfin_core::profile_miss(&profile, &source).miss();
                    let refused = jellyfin_core::PlaybackDecision::Transcode {
                        source,
                        hls_url: "http://example.test/master.m3u8".to_string(),
                        direct_url: "http://example.test/stream".to_string(),
                        reasons: vec!["ContainerBitrateExceedsLimit".to_string()],
                    };
                    let play = resolve_plan(&quality, refused, miss.as_ref(), tolerate);
                    let agree = match &cell {
                        Playability::DirectPlay => {
                            matches!(&play, Ok(ResolvedPlan::DirectPlay { server_verdict: Some(v), .. }) if v == "ContainerBitrateExceedsLimit")
                        }
                        Playability::WillTranscode { .. } => {
                            matches!(&play, Ok(ResolvedPlan::Transcode { .. }))
                        }
                        Playability::WontPlay { .. } => play.is_err(),
                        Playability::Unknown => false,
                    };
                    assert!(
                        agree,
                        "{quality:?}, tolerate {tolerate}, {miss:?}: cell {cell:?}, play {play:?}"
                    );
                }
            }
        }
    }
}
