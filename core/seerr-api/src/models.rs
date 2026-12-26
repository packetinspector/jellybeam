//! Hand-written wire DTOs for the ~20 Seerr endpoints this crate calls, not generated from the
//! vendored spec (`docs/14-seerr-discover.md`); every field defaults, so drift degrades gracefully.

use serde::{Deserialize, Serialize};

/// `#/components/schemas/User` (subset); returned by the login endpoints and `/auth/me`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct User {
    pub id: i64,
    pub username: Option<String>,
    pub email: Option<String>,
}

/// `#/components/schemas/PublicSettings` (subset), `GET /settings/public`.
/// `partial_requests_enabled`/`application_title` aren't in the vendored spec but are kept.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PublicSettings {
    pub movie4k_enabled: bool,
    pub series4k_enabled: bool,
    pub cache_images: bool,
    pub partial_requests_enabled: bool,
    pub application_title: Option<String>,
}

/// `#/components/schemas/Genre` (subset).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Genre {
    pub id: i64,
    pub name: Option<String>,
}

/// `#/components/schemas/Season` (subset): as a title's season list, `status` is availability;
/// nested in [`MediaRequest::seasons`] it's the per-season request status
/// ([`MediaRequest::is4k`] covers 4k). See `docs/14-seerr-discover.md`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Season {
    pub season_number: Option<i32>,
    pub name: Option<String>,
    pub episode_count: Option<i32>,
    pub status: Option<i64>,
}

/// `#/components/schemas/User` embedded in `MediaRequest.requestedBy`;
/// `id` drives POST-vs-PUT in `core/ffi/src/seerr.rs`, `username` is display-only.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct RequestUser {
    pub id: i64,
    pub username: Option<String>,
}

/// `#/components/schemas/MediaRequest` (subset). `status`: `1 = PENDING
/// APPROVAL, 2 = APPROVED, 3 = DECLINED`, mapped 1:1 to `SeerrRequestStatus`
/// (`core/ffi/src/seerr_types.rs`; unlike [`MediaInfo::status`]'s six-value
/// scale). `media`/`kind` are populated only on `GET /request`, used by
/// `seerr_my_requests` to look up each request's title/poster.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MediaRequest {
    pub id: i64,
    pub status: i64,
    pub is4k: bool,
    pub seasons: Vec<Season>,
    pub requested_by: Option<RequestUser>,
    pub media: Option<MediaInfo>,
    /// The spec's `type` property (`"movie"`/`"tv"`); renamed since `type` is a Rust keyword.
    #[serde(rename = "type")]
    pub kind: Option<String>,
}

/// `#/components/schemas/MediaInfo` (subset). `status`: `1 = UNKNOWN, 2 =
/// PENDING, 3 = PROCESSING, 4 = PARTIALLY_AVAILABLE, 5 = AVAILABLE, 6 =
/// DELETED`; absent, `None`, and `Some(1)` are equivalent -- see `availability_from_status`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MediaInfo {
    pub tmdb_id: Option<i64>,
    pub status: Option<i64>,
    pub seasons: Vec<Season>,
    pub requests: Vec<MediaRequest>,
    pub jellyfin_media_id: Option<String>,
    pub jellyfin_media_id4k: Option<String>,
}

/// One page of results; the shape `/search`, `/discover/*`, and the
/// similar|recommendations endpoints all share.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResultPage<T> {
    #[serde(default)]
    pub page: i64,
    #[serde(default)]
    pub total_pages: i64,
    #[serde(default)]
    pub total_results: i64,
    #[serde(default)]
    pub results: Vec<T>,
}

/// Flattened shape covering `MovieResult`, `TvResult`, and `PersonResult`
/// (`/search`/`/discover/trending` return a mixed `anyOf`); `media_type`
/// distinguishes them, `title` is a movie's name, `name` a TV show's or
/// person's. `PersonResult`'s spec omits `name` (likely a gap) but it's kept here.
///
/// Also the field set [`CreditCast`] and [`CreditCrew`] share verbatim -- both flatten this in
/// and `Deref` to it, so a caller field-accesses `credit.id`/`credit.title`/etc. the same way
/// regardless of which of the three it holds.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MediaResult {
    pub id: i64,
    pub media_type: Option<String>,
    pub title: Option<String>,
    pub name: Option<String>,
    pub overview: Option<String>,
    pub poster_path: Option<String>,
    pub profile_path: Option<String>,
    pub backdrop_path: Option<String>,
    pub release_date: Option<String>,
    pub first_air_date: Option<String>,
    pub media_info: Option<MediaInfo>,
}

/// `#/components/schemas/RelatedVideo` (subset); only `kind == "Trailer"` entries are consumed.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct RelatedVideo {
    pub url: Option<String>,
    pub name: Option<String>,
    /// The spec's `type` property (`"Trailer"`, `"Teaser"`, ...); renamed since `type` is a Rust
    /// keyword.
    #[serde(rename = "type")]
    pub kind: Option<String>,
}

/// `#/components/schemas/CreditCast` (subset): [`MediaResult`]'s fields (flattened) plus `character`.
///
/// `Deref`s to the shared fields so `credit.id`/`credit.title`/etc. keep working as plain field
/// access at every call site.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CreditCast {
    #[serde(flatten)]
    pub common: MediaResult,
    pub character: Option<String>,
}

impl std::ops::Deref for CreditCast {
    type Target = MediaResult;

    fn deref(&self) -> &MediaResult {
        &self.common
    }
}

/// `#/components/schemas/CreditCrew` (subset): [`MediaResult`]'s fields (flattened) plus
/// `job`/`department`. `Deref`s to the shared fields, same as [`CreditCast`].
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CreditCrew {
    #[serde(flatten)]
    pub common: MediaResult,
    pub job: Option<String>,
    pub department: Option<String>,
}

impl std::ops::Deref for CreditCrew {
    type Target = MediaResult;

    fn deref(&self) -> &MediaResult {
        &self.common
    }
}

/// `MovieDetails.credits` / `TvDetails.credits` (subset).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Credits {
    pub cast: Vec<CreditCast>,
    pub crew: Vec<CreditCrew>,
}

/// `#/components/schemas/MovieDetails` (subset), `GET /movie/{id}`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MovieDetails {
    pub id: i64,
    pub title: Option<String>,
    pub overview: Option<String>,
    pub poster_path: Option<String>,
    pub backdrop_path: Option<String>,
    pub release_date: Option<String>,
    pub runtime: Option<f64>,
    pub genres: Vec<Genre>,
    pub related_videos: Vec<RelatedVideo>,
    pub credits: Option<Credits>,
    pub media_info: Option<MediaInfo>,
    /// Per-user: under `API_KEY` this is the key owner's flag (docs/14 Watchlist).
    pub on_user_watchlist: bool,
}

/// `#/components/schemas/TvDetails` (subset), `GET /tv/{id}`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TvDetails {
    pub id: i64,
    pub name: Option<String>,
    pub overview: Option<String>,
    pub poster_path: Option<String>,
    pub backdrop_path: Option<String>,
    pub first_air_date: Option<String>,
    pub genres: Vec<Genre>,
    pub seasons: Vec<Season>,
    pub related_videos: Vec<RelatedVideo>,
    pub credits: Option<Credits>,
    pub media_info: Option<MediaInfo>,
    /// Same per-user meaning as [`MovieDetails::on_user_watchlist`].
    pub on_user_watchlist: bool,
}

/// `#/components/schemas/PersonDetails` (subset), `GET /person/{id}`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PersonDetails {
    pub id: i64,
    pub name: Option<String>,
    pub profile_path: Option<String>,
    pub biography: Option<String>,
}

/// `GET /person/{id}/combined_credits` response shape.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct CombinedCredits {
    pub cast: Vec<CreditCast>,
    pub crew: Vec<CreditCrew>,
}

/// `GET /movie|tv/{id}/ratings` response (TV never populates `audience_score`);
/// a 404 means "no score," returned as `Ok(None)`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Ratings {
    pub critics_score: Option<i64>,
    pub audience_score: Option<i64>,
}

/// `RadarrSettings`/`SonarrSettings` (subset); one shape covers both `GET /service/radarr` and `GET
/// /service/sonarr`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ServarrInstance {
    pub id: i64,
    pub name: Option<String>,
    pub is4k: bool,
    pub is_default: bool,
    pub active_profile_id: Option<i64>,
    pub active_directory: Option<String>,
}

/// `#/components/schemas/ServiceProfile` (subset).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ServiceProfile {
    pub id: i64,
    pub name: Option<String>,
}

/// `#/components/schemas/RootFolder` (subset).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RootFolder {
    pub id: i64,
    pub path: Option<String>,
}

/// `GET /service/radarr|sonarr/{id}` response; `server.active_profile_id`/`active_directory` mark
/// the current default profile/root folder.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ServiceDetail {
    pub server: Option<ServarrInstance>,
    pub profiles: Vec<ServiceProfile>,
    pub root_folders: Vec<RootFolder>,
}

/// `GET /request` response shape (`seerr_my_requests`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RequestsPage {
    pub results: Vec<MediaRequest>,
}

/// `GET /discover/watchlist` (subset): only the fields the core resolves a card from; the
/// server's titles are client-supplied and carry no art (docs/14 Watchlist).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WatchlistPage {
    pub total_pages: i64,
    pub results: Vec<WatchlistItem>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WatchlistItem {
    pub tmdb_id: Option<i64>,
    pub media_type: Option<String>,
}

/// `POST /request` and `PUT /request/{id}` request body (subset of the spec's writable fields).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RequestBody {
    pub media_type: &'static str,
    /// `POST` only: a `PUT` already names its request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seasons: Option<Vec<i32>>,
    pub is4k: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub server_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root_folder: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pins: `CreditCast`'s flattened [`MediaResult`] fields still deserialize under their real
    /// wire names, and `Deref` exposes them as plain field access (`credit.id`, `credit.title`).
    #[test]
    fn credit_cast_flattens_media_result_fields_and_derefs_to_them() {
        let credit: CreditCast = serde_json::from_str(
            r#"{"id":42,"name":"Jane Doe","character":"Detective","mediaType":"movie","title":"A Film"}"#,
        )
        .expect("deserializes");
        assert_eq!(credit.id, 42);
        assert_eq!(credit.name.as_deref(), Some("Jane Doe"));
        assert_eq!(credit.title.as_deref(), Some("A Film"));
        assert_eq!(credit.character.as_deref(), Some("Detective"));
    }

    /// Every field is optional on the wire: an empty object is each type's default.
    #[test]
    fn a_missing_key_never_fails_a_decode() {
        macro_rules! empty_is_default {
            ($($t:ty),*) => {$(
                let empty: $t = serde_json::from_str("{}").expect(stringify!($t));
                assert_eq!(format!("{empty:?}"), format!("{:?}", <$t>::default()));
            )*};
        }
        empty_is_default! {
            User, PublicSettings, Genre, Season, RequestUser, MediaRequest, MediaInfo,
            MediaResult, RelatedVideo, CreditCast, CreditCrew, Credits, MovieDetails, TvDetails,
            PersonDetails, CombinedCredits, Ratings, ServarrInstance, ServiceProfile, RootFolder,
            ServiceDetail, RequestsPage, WatchlistPage, WatchlistItem
        }
        let page: ResultPage<MediaResult> = serde_json::from_str("{}").expect("page");
        assert_eq!((page.page, page.total_pages, page.results.len()), (0, 0, 0));
    }

    /// Same shape, `CreditCrew`'s own extra fields (`job`/`department`).
    #[test]
    fn credit_crew_flattens_media_result_fields_and_derefs_to_them() {
        let credit: CreditCrew = serde_json::from_str(
            r#"{"id":7,"name":"Jane Doe","job":"Director","department":"Directing"}"#,
        )
        .expect("deserializes");
        assert_eq!(credit.id, 7);
        assert_eq!(credit.name.as_deref(), Some("Jane Doe"));
        assert_eq!(credit.job.as_deref(), Some("Director"));
        assert_eq!(credit.department.as_deref(), Some("Directing"));
    }
}
