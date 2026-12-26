#![allow(clippy::redundant_closure_call)]
#![allow(clippy::needless_lifetimes)]
#![allow(clippy::match_single_binding)]
#![allow(clippy::clone_on_copy)]

#[doc = r" Error types."]
pub mod error {
    #[doc = r" Error from a `TryFrom` or `FromStr` implementation."]
    pub struct ConversionError(::std::borrow::Cow<'static, str>);
    impl ::std::error::Error for ConversionError {}
    impl ::std::fmt::Display for ConversionError {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> Result<(), ::std::fmt::Error> {
            ::std::fmt::Display::fmt(&self.0, f)
        }
    }
    impl ::std::fmt::Debug for ConversionError {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> Result<(), ::std::fmt::Error> {
            ::std::fmt::Debug::fmt(&self.0, f)
        }
    }
    impl From<&'static str> for ConversionError {
        fn from(value: &'static str) -> Self {
            Self(value.into())
        }
    }
    impl From<String> for ConversionError {
        fn from(value: String) -> Self {
            Self(value.into())
        }
    }
}
#[doc = "An entity representing a user's access schedule."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct AccessSchedule {
    #[serde(
        rename = "DayOfWeek",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub day_of_week: ::std::option::Option<DynamicDayOfWeek>,
    #[doc = "Gets or sets the end hour."]
    #[serde(
        rename = "EndHour",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub end_hour: ::std::option::Option<f64>,
    #[doc = "Gets the id of this instance."]
    #[serde(
        rename = "Id",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub id: ::std::option::Option<i32>,
    #[doc = "Gets or sets the start hour."]
    #[serde(
        rename = "StartHour",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub start_hour: ::std::option::Option<f64>,
    #[doc = "Gets the id of the associated user."]
    #[serde(
        rename = "UserId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub user_id: ::std::option::Option<::uuid::Uuid>,
}
#[doc = "An enum representing formats of spatial audio."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum AudioSpatialFormat {
    None,
    DolbyAtmos,
    #[serde(rename = "DTSX")]
    Dtsx,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for AudioSpatialFormat {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::None => f.write_str("None"),
            Self::DolbyAtmos => f.write_str("DolbyAtmos"),
            Self::Dtsx => f.write_str("DTSX"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "The authenticate user by name request body."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct AuthenticateUserByName {
    #[doc = "Gets or sets the plain text password."]
    #[serde(
        rename = "Pw",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub pw: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the username."]
    #[serde(
        rename = "Username",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub username: ::std::option::Option<::std::string::String>,
}
#[doc = "A class representing an authentication result."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct AuthenticationResult {
    #[doc = "Gets or sets the access token."]
    #[serde(
        rename = "AccessToken",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub access_token: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the server id."]
    #[serde(
        rename = "ServerId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub server_id: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the session info."]
    #[serde(
        rename = "SessionInfo",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub session_info: ::std::option::Option<SessionInfoDto>,
    #[doc = "Gets or sets the user."]
    #[serde(
        rename = "User",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub user: ::std::option::Option<UserDto>,
}
#[doc = "This is strictly used as a data transfer object from the api layer.\nThis holds information about a BaseItem in a format that is convenient for the client."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct BaseItemDto {
    #[doc = "Gets or sets the air days."]
    #[serde(
        rename = "AirDays",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub air_days: ::std::vec::Vec<DayOfWeek>,
    #[doc = "Gets or sets the air time."]
    #[serde(
        rename = "AirTime",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub air_time: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "AirsAfterSeasonNumber",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub airs_after_season_number: ::std::option::Option<i32>,
    #[serde(
        rename = "AirsBeforeEpisodeNumber",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub airs_before_episode_number: ::std::option::Option<i32>,
    #[serde(
        rename = "AirsBeforeSeasonNumber",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub airs_before_season_number: ::std::option::Option<i32>,
    #[doc = "Gets or sets the album."]
    #[serde(
        rename = "Album",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub album: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the album artist."]
    #[serde(
        rename = "AlbumArtist",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub album_artist: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the album artists."]
    #[serde(
        rename = "AlbumArtists",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub album_artists: ::std::vec::Vec<NameGuidPair>,
    #[doc = "Gets or sets the album count."]
    #[serde(
        rename = "AlbumCount",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub album_count: ::std::option::Option<i32>,
    #[doc = "Gets or sets the album id."]
    #[serde(
        rename = "AlbumId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub album_id: ::std::option::Option<::uuid::Uuid>,
    #[doc = "Gets or sets the gain required for audio normalization. This field is inherited from music album normalization gain."]
    #[serde(
        rename = "AlbumNormalizationGain",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub album_normalization_gain: ::std::option::Option<f32>,
    #[doc = "Gets or sets the album image tag."]
    #[serde(
        rename = "AlbumPrimaryImageTag",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub album_primary_image_tag: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Altitude",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub altitude: ::std::option::Option<f64>,
    #[serde(
        rename = "Aperture",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub aperture: ::std::option::Option<f64>,
    #[serde(
        rename = "ArtistCount",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub artist_count: ::std::option::Option<i32>,
    #[doc = "Gets or sets the artist items."]
    #[serde(
        rename = "ArtistItems",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub artist_items: ::std::vec::Vec<NameGuidPair>,
    #[doc = "Gets or sets the artists."]
    #[serde(
        rename = "Artists",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub artists: ::std::vec::Vec<::std::string::String>,
    #[doc = "Gets or sets the aspect ratio."]
    #[serde(
        rename = "AspectRatio",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub aspect_ratio: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Audio",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub audio: ::std::option::Option<ProgramAudio>,
    #[doc = "Gets or sets the backdrop image tags."]
    #[serde(
        rename = "BackdropImageTags",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub backdrop_image_tags: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "CameraMake",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub camera_make: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "CameraModel",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub camera_model: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "CanDelete",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub can_delete: ::std::option::Option<bool>,
    #[serde(
        rename = "CanDownload",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub can_download: ::std::option::Option<bool>,
    #[doc = "Gets or sets the channel identifier."]
    #[serde(
        rename = "ChannelId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub channel_id: ::std::option::Option<::uuid::Uuid>,
    #[serde(
        rename = "ChannelName",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub channel_name: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "ChannelNumber",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub channel_number: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the channel primary image tag."]
    #[serde(
        rename = "ChannelPrimaryImageTag",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub channel_primary_image_tag: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "ChannelType",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub channel_type: ::std::option::Option<ChannelType>,
    #[doc = "Gets or sets the chapters."]
    #[serde(
        rename = "Chapters",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub chapters: ::std::vec::Vec<ChapterInfo>,
    #[doc = "Gets or sets the child count."]
    #[serde(
        rename = "ChildCount",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub child_count: ::std::option::Option<i32>,
    #[serde(
        rename = "CollectionType",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub collection_type: ::std::option::Option<CollectionType>,
    #[doc = "Gets or sets the community rating."]
    #[serde(
        rename = "CommunityRating",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub community_rating: ::std::option::Option<f32>,
    #[doc = "Gets or sets the completion percentage."]
    #[serde(
        rename = "CompletionPercentage",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub completion_percentage: ::std::option::Option<f64>,
    #[serde(
        rename = "Container",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub container: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the critic rating."]
    #[serde(
        rename = "CriticRating",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub critic_rating: ::std::option::Option<f32>,
    #[doc = "Gets or sets the cumulative run time ticks."]
    #[serde(
        rename = "CumulativeRunTimeTicks",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cumulative_run_time_ticks: ::std::option::Option<i64>,
    #[doc = "Gets or sets the current program."]
    #[serde(rename = "CurrentProgram", default)]
    pub current_program: ::std::boxed::Box<::std::option::Option<BaseItemDto>>,
    #[doc = "Gets or sets the custom rating."]
    #[serde(
        rename = "CustomRating",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub custom_rating: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the date created."]
    #[serde(
        rename = "DateCreated",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub date_created: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    #[serde(
        rename = "DateLastMediaAdded",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub date_last_media_added: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    #[doc = "Gets or sets the display order."]
    #[serde(
        rename = "DisplayOrder",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub display_order: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the display preferences id."]
    #[serde(
        rename = "DisplayPreferencesId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub display_preferences_id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "EnableMediaSourceDisplay",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub enable_media_source_display: ::std::option::Option<bool>,
    #[doc = "Gets or sets the end date."]
    #[serde(
        rename = "EndDate",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub end_date: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    #[doc = "Gets or sets the episode count."]
    #[serde(
        rename = "EpisodeCount",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub episode_count: ::std::option::Option<i32>,
    #[doc = "Gets or sets the episode title."]
    #[serde(
        rename = "EpisodeTitle",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub episode_title: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the etag."]
    #[serde(
        rename = "Etag",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub etag: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "ExposureTime",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub exposure_time: ::std::option::Option<f64>,
    #[doc = "Gets or sets the external urls."]
    #[serde(
        rename = "ExternalUrls",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub external_urls: ::std::vec::Vec<ExternalUrl>,
    #[serde(
        rename = "ExtraType",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub extra_type: ::std::option::Option<ExtraType>,
    #[serde(
        rename = "FocalLength",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub focal_length: ::std::option::Option<f64>,
    #[serde(
        rename = "ForcedSortName",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub forced_sort_name: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "GenreItems",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub genre_items: ::std::vec::Vec<NameGuidPair>,
    #[doc = "Gets or sets the genres."]
    #[serde(
        rename = "Genres",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub genres: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "HasLyrics",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub has_lyrics: ::std::option::Option<bool>,
    #[serde(
        rename = "HasSubtitles",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub has_subtitles: ::std::option::Option<bool>,
    #[serde(
        rename = "Height",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub height: ::std::option::Option<i32>,
    #[doc = "Gets or sets the id."]
    #[serde(
        rename = "Id",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub id: ::std::option::Option<::uuid::Uuid>,
    #[serde(
        rename = "ImageBlurHashes",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub image_blur_hashes: ::std::option::Option<ImageBlurHashes>,
    #[serde(
        rename = "ImageOrientation",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub image_orientation: ::std::option::Option<ImageOrientation>,
    #[doc = "Gets or sets the image tags."]
    #[serde(
        rename = "ImageTags",
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    pub image_tags: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Gets or sets the index number."]
    #[serde(
        rename = "IndexNumber",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub index_number: ::std::option::Option<i32>,
    #[doc = "Gets or sets the index number end."]
    #[serde(
        rename = "IndexNumberEnd",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub index_number_end: ::std::option::Option<i32>,
    #[doc = "Gets or sets a value indicating whether this instance is folder."]
    #[serde(
        rename = "IsFolder",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_folder: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether this instance is HD."]
    #[serde(
        rename = "IsHD",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_hd: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether this instance is kids."]
    #[serde(
        rename = "IsKids",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_kids: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether this instance is live."]
    #[serde(
        rename = "IsLive",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_live: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether this instance is movie."]
    #[serde(
        rename = "IsMovie",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_movie: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether this instance is news."]
    #[serde(
        rename = "IsNews",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_news: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether this instance is place holder."]
    #[serde(
        rename = "IsPlaceHolder",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_place_holder: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether this instance is premiere."]
    #[serde(
        rename = "IsPremiere",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_premiere: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether this instance is repeat."]
    #[serde(
        rename = "IsRepeat",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_repeat: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether this instance is series."]
    #[serde(
        rename = "IsSeries",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_series: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether this instance is sports."]
    #[serde(
        rename = "IsSports",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_sports: ::std::option::Option<bool>,
    #[serde(
        rename = "IsoSpeedRating",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub iso_speed_rating: ::std::option::Option<i32>,
    #[serde(
        rename = "IsoType",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub iso_type: ::std::option::Option<IsoType>,
    #[serde(
        rename = "Latitude",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub latitude: ::std::option::Option<f64>,
    #[doc = "Gets or sets the local trailer count."]
    #[serde(
        rename = "LocalTrailerCount",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub local_trailer_count: ::std::option::Option<i32>,
    #[serde(
        rename = "LocationType",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub location_type: ::std::option::Option<LocationType>,
    #[doc = "Gets or sets a value indicating whether [enable internet providers]."]
    #[serde(
        rename = "LockData",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub lock_data: ::std::option::Option<bool>,
    #[doc = "Gets or sets the locked fields."]
    #[serde(
        rename = "LockedFields",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub locked_fields: ::std::vec::Vec<MetadataField>,
    #[serde(
        rename = "Longitude",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub longitude: ::std::option::Option<f64>,
    #[serde(
        rename = "MediaSourceCount",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub media_source_count: ::std::option::Option<i32>,
    #[doc = "Gets or sets the media versions."]
    #[serde(
        rename = "MediaSources",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub media_sources: ::std::vec::Vec<MediaSourceInfo>,
    #[doc = "Gets or sets the media streams."]
    #[serde(
        rename = "MediaStreams",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub media_streams: ::std::vec::Vec<MediaStream>,
    #[serde(
        rename = "MediaType",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub media_type: ::std::option::Option<MediaType>,
    #[doc = "Gets or sets the movie count."]
    #[serde(
        rename = "MovieCount",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub movie_count: ::std::option::Option<i32>,
    #[doc = "Gets or sets the music video count."]
    #[serde(
        rename = "MusicVideoCount",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub music_video_count: ::std::option::Option<i32>,
    #[doc = "Gets or sets the name."]
    #[serde(
        rename = "Name",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the gain required for audio normalization."]
    #[serde(
        rename = "NormalizationGain",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub normalization_gain: ::std::option::Option<f32>,
    #[doc = "Gets or sets the number."]
    #[serde(
        rename = "Number",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub number: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the official rating."]
    #[serde(
        rename = "OfficialRating",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub official_rating: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "OriginalLanguage",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub original_language: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "OriginalTitle",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub original_title: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the overview."]
    #[serde(
        rename = "Overview",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub overview: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the parent art image tag."]
    #[serde(
        rename = "ParentArtImageTag",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub parent_art_image_tag: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets whether the item has fan art, this will hold the Id of the Parent that has one."]
    #[serde(
        rename = "ParentArtItemId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub parent_art_item_id: ::std::option::Option<::uuid::Uuid>,
    #[doc = "Gets or sets the parent backdrop image tags."]
    #[serde(
        rename = "ParentBackdropImageTags",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub parent_backdrop_image_tags: ::std::vec::Vec<::std::string::String>,
    #[doc = "Gets or sets whether the item has any backdrops, this will hold the Id of the Parent that has one."]
    #[serde(
        rename = "ParentBackdropItemId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub parent_backdrop_item_id: ::std::option::Option<::uuid::Uuid>,
    #[doc = "Gets or sets the parent id."]
    #[serde(
        rename = "ParentId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub parent_id: ::std::option::Option<::uuid::Uuid>,
    #[doc = "Gets or sets the parent index number."]
    #[serde(
        rename = "ParentIndexNumber",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub parent_index_number: ::std::option::Option<i32>,
    #[doc = "Gets or sets the parent logo image tag."]
    #[serde(
        rename = "ParentLogoImageTag",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub parent_logo_image_tag: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets whether the item has a logo, this will hold the Id of the Parent that has one."]
    #[serde(
        rename = "ParentLogoItemId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub parent_logo_item_id: ::std::option::Option<::uuid::Uuid>,
    #[doc = "Gets or sets the parent primary image item identifier."]
    #[serde(
        rename = "ParentPrimaryImageItemId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub parent_primary_image_item_id: ::std::option::Option<::uuid::Uuid>,
    #[doc = "Gets or sets the parent primary image tag."]
    #[serde(
        rename = "ParentPrimaryImageTag",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub parent_primary_image_tag: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the parent thumb image tag."]
    #[serde(
        rename = "ParentThumbImageTag",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub parent_thumb_image_tag: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the parent thumb item id."]
    #[serde(
        rename = "ParentThumbItemId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub parent_thumb_item_id: ::std::option::Option<::uuid::Uuid>,
    #[doc = "Gets or sets the part count."]
    #[serde(
        rename = "PartCount",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub part_count: ::std::option::Option<i32>,
    #[doc = "Gets or sets the path."]
    #[serde(
        rename = "Path",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub path: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the people."]
    #[serde(
        rename = "People",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub people: ::std::vec::Vec<BaseItemPerson>,
    #[serde(
        rename = "PlayAccess",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub play_access: ::std::option::Option<PlayAccess>,
    #[doc = "Gets or sets the playlist item identifier."]
    #[serde(
        rename = "PlaylistItemId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub playlist_item_id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "PreferredMetadataCountryCode",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub preferred_metadata_country_code: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "PreferredMetadataLanguage",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub preferred_metadata_language: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the premiere date."]
    #[serde(
        rename = "PremiereDate",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub premiere_date: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    #[doc = "Gets or sets the primary image aspect ratio, after image enhancements."]
    #[serde(
        rename = "PrimaryImageAspectRatio",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub primary_image_aspect_ratio: ::std::option::Option<f64>,
    #[serde(
        rename = "ProductionLocations",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub production_locations: ::std::vec::Vec<::std::string::String>,
    #[doc = "Gets or sets the production year."]
    #[serde(
        rename = "ProductionYear",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub production_year: ::std::option::Option<i32>,
    #[serde(
        rename = "ProgramCount",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub program_count: ::std::option::Option<i32>,
    #[doc = "Gets or sets the program identifier."]
    #[serde(
        rename = "ProgramId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub program_id: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the provider ids."]
    #[serde(
        rename = "ProviderIds",
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    pub provider_ids: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Gets or sets the recursive item count."]
    #[serde(
        rename = "RecursiveItemCount",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub recursive_item_count: ::std::option::Option<i32>,
    #[doc = "Gets or sets the trailer urls."]
    #[serde(
        rename = "RemoteTrailers",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub remote_trailers: ::std::vec::Vec<MediaUrl>,
    #[doc = "Gets or sets the run time ticks."]
    #[serde(
        rename = "RunTimeTicks",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub run_time_ticks: ::std::option::Option<i64>,
    #[doc = "Gets or sets the screenshot image tags."]
    #[serde(
        rename = "ScreenshotImageTags",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub screenshot_image_tags: ::std::vec::Vec<::std::string::String>,
    #[doc = "Gets or sets the season identifier."]
    #[serde(
        rename = "SeasonId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub season_id: ::std::option::Option<::uuid::Uuid>,
    #[doc = "Gets or sets the name of the season."]
    #[serde(
        rename = "SeasonName",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub season_name: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the series count."]
    #[serde(
        rename = "SeriesCount",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub series_count: ::std::option::Option<i32>,
    #[doc = "Gets or sets the series id."]
    #[serde(
        rename = "SeriesId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub series_id: ::std::option::Option<::uuid::Uuid>,
    #[doc = "Gets or sets the name of the series."]
    #[serde(
        rename = "SeriesName",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub series_name: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the series primary image tag."]
    #[serde(
        rename = "SeriesPrimaryImageTag",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub series_primary_image_tag: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the series studio."]
    #[serde(
        rename = "SeriesStudio",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub series_studio: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the series thumb image tag."]
    #[serde(
        rename = "SeriesThumbImageTag",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub series_thumb_image_tag: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the series timer identifier."]
    #[serde(
        rename = "SeriesTimerId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub series_timer_id: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the server identifier."]
    #[serde(
        rename = "ServerId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub server_id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "ShutterSpeed",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub shutter_speed: ::std::option::Option<f64>,
    #[serde(
        rename = "Software",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub software: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the song count."]
    #[serde(
        rename = "SongCount",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub song_count: ::std::option::Option<i32>,
    #[doc = "Gets or sets the name of the sort."]
    #[serde(
        rename = "SortName",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub sort_name: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the type of the source."]
    #[serde(
        rename = "SourceType",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub source_type: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the special feature count."]
    #[serde(
        rename = "SpecialFeatureCount",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub special_feature_count: ::std::option::Option<i32>,
    #[doc = "Gets or sets the start date of the recording, in UTC."]
    #[serde(
        rename = "StartDate",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub start_date: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    #[doc = "Gets or sets the status."]
    #[serde(
        rename = "Status",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub status: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the studios."]
    #[serde(
        rename = "Studios",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub studios: ::std::vec::Vec<NameGuidPair>,
    #[doc = "Gets or sets the taglines."]
    #[serde(
        rename = "Taglines",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub taglines: ::std::vec::Vec<::std::string::String>,
    #[doc = "Gets or sets the tags."]
    #[serde(
        rename = "Tags",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub tags: ::std::vec::Vec<::std::string::String>,
    #[doc = "Gets or sets the timer identifier."]
    #[serde(
        rename = "TimerId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub timer_id: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the trailer count."]
    #[serde(
        rename = "TrailerCount",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub trailer_count: ::std::option::Option<i32>,
    #[doc = "Gets or sets the trickplay manifest."]
    #[serde(
        rename = "Trickplay",
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    pub trickplay: ::std::collections::HashMap<
        ::std::string::String,
        ::std::collections::HashMap<::std::string::String, TrickplayInfoDto>,
    >,
    #[serde(
        rename = "Type",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub type_: ::std::option::Option<BaseItemKind>,
    #[doc = "Gets or sets the user data for this item based on the user it's being requested for."]
    #[serde(
        rename = "UserData",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub user_data: ::std::option::Option<UserItemDataDto>,
    #[serde(
        rename = "Video3DFormat",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub video3_d_format: ::std::option::Option<Video3DFormat>,
    #[serde(
        rename = "VideoType",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub video_type: ::std::option::Option<VideoType>,
    #[serde(
        rename = "Width",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub width: ::std::option::Option<i32>,
}
#[doc = "Query result container."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct BaseItemDtoQueryResult {
    #[doc = "Gets or sets the items."]
    #[serde(
        rename = "Items",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub items: ::std::vec::Vec<BaseItemDto>,
    #[doc = "Gets or sets the index of the first record in Items."]
    #[serde(
        rename = "StartIndex",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub start_index: ::std::option::Option<i32>,
    #[doc = "Gets or sets the total number of records available."]
    #[serde(
        rename = "TotalRecordCount",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub total_record_count: ::std::option::Option<i32>,
}
#[doc = "The base item kind."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum BaseItemKind {
    AggregateFolder,
    Audio,
    AudioBook,
    BasePluginFolder,
    Book,
    BoxSet,
    Channel,
    ChannelFolderItem,
    CollectionFolder,
    Episode,
    Folder,
    Genre,
    ManualPlaylistsFolder,
    Movie,
    LiveTvChannel,
    LiveTvProgram,
    MusicAlbum,
    MusicArtist,
    MusicGenre,
    MusicVideo,
    Person,
    Photo,
    PhotoAlbum,
    Playlist,
    PlaylistsFolder,
    Program,
    Recording,
    Season,
    Series,
    Studio,
    Trailer,
    TvChannel,
    TvProgram,
    UserRootFolder,
    UserView,
    Video,
    Year,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for BaseItemKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::AggregateFolder => f.write_str("AggregateFolder"),
            Self::Audio => f.write_str("Audio"),
            Self::AudioBook => f.write_str("AudioBook"),
            Self::BasePluginFolder => f.write_str("BasePluginFolder"),
            Self::Book => f.write_str("Book"),
            Self::BoxSet => f.write_str("BoxSet"),
            Self::Channel => f.write_str("Channel"),
            Self::ChannelFolderItem => f.write_str("ChannelFolderItem"),
            Self::CollectionFolder => f.write_str("CollectionFolder"),
            Self::Episode => f.write_str("Episode"),
            Self::Folder => f.write_str("Folder"),
            Self::Genre => f.write_str("Genre"),
            Self::ManualPlaylistsFolder => f.write_str("ManualPlaylistsFolder"),
            Self::Movie => f.write_str("Movie"),
            Self::LiveTvChannel => f.write_str("LiveTvChannel"),
            Self::LiveTvProgram => f.write_str("LiveTvProgram"),
            Self::MusicAlbum => f.write_str("MusicAlbum"),
            Self::MusicArtist => f.write_str("MusicArtist"),
            Self::MusicGenre => f.write_str("MusicGenre"),
            Self::MusicVideo => f.write_str("MusicVideo"),
            Self::Person => f.write_str("Person"),
            Self::Photo => f.write_str("Photo"),
            Self::PhotoAlbum => f.write_str("PhotoAlbum"),
            Self::Playlist => f.write_str("Playlist"),
            Self::PlaylistsFolder => f.write_str("PlaylistsFolder"),
            Self::Program => f.write_str("Program"),
            Self::Recording => f.write_str("Recording"),
            Self::Season => f.write_str("Season"),
            Self::Series => f.write_str("Series"),
            Self::Studio => f.write_str("Studio"),
            Self::Trailer => f.write_str("Trailer"),
            Self::TvChannel => f.write_str("TvChannel"),
            Self::TvProgram => f.write_str("TvProgram"),
            Self::UserRootFolder => f.write_str("UserRootFolder"),
            Self::UserView => f.write_str("UserView"),
            Self::Video => f.write_str("Video"),
            Self::Year => f.write_str("Year"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "This is used by the api to get information about a Person within a BaseItem."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct BaseItemPerson {
    #[doc = "Gets or sets the identifier."]
    #[serde(
        rename = "Id",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub id: ::std::option::Option<::uuid::Uuid>,
    #[serde(
        rename = "ImageBlurHashes",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub image_blur_hashes: ::std::option::Option<ImageBlurHashes>,
    #[doc = "Gets or sets the name."]
    #[serde(
        rename = "Name",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the primary image tag."]
    #[serde(
        rename = "PrimaryImageTag",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub primary_image_tag: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the role."]
    #[serde(
        rename = "Role",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub role: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Type",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub type_: ::std::option::Option<PersonKind>,
}
#[doc = "Class BufferRequestDto."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct BufferRequestDto {
    #[doc = "Gets or sets a value indicating whether the client playback is unpaused."]
    #[serde(
        rename = "IsPlaying",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_playing: ::std::option::Option<bool>,
    #[doc = "Gets or sets the playlist item identifier of the playing item."]
    #[serde(
        rename = "PlaylistItemId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub playlist_item_id: ::std::option::Option<::uuid::Uuid>,
    #[doc = "Gets or sets the position ticks."]
    #[serde(
        rename = "PositionTicks",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub position_ticks: ::std::option::Option<i64>,
    #[doc = "Gets or sets when the request has been made by the client."]
    #[serde(
        rename = "When",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub when: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
}
#[doc = "Enum ChannelType."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum ChannelType {
    #[serde(rename = "TV")]
    Tv,
    Radio,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for ChannelType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Tv => f.write_str("TV"),
            Self::Radio => f.write_str("Radio"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "Class ChapterInfo."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ChapterInfo {
    #[serde(
        rename = "ImageDateModified",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub image_date_modified: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    #[doc = "Gets or sets the image path."]
    #[serde(
        rename = "ImagePath",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub image_path: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "ImageTag",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub image_tag: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the name."]
    #[serde(
        rename = "Name",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the start position ticks."]
    #[serde(
        rename = "StartPositionTicks",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub start_position_ticks: ::std::option::Option<i64>,
}
#[doc = "Client capabilities dto."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ClientCapabilitiesDto {
    #[doc = "Gets or sets the app store url."]
    #[serde(
        rename = "AppStoreUrl",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub app_store_url: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the device profile."]
    #[serde(
        rename = "DeviceProfile",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub device_profile: ::std::option::Option<DeviceProfile>,
    #[doc = "Gets or sets the icon url."]
    #[serde(
        rename = "IconUrl",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub icon_url: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the list of playable media types."]
    #[serde(
        rename = "PlayableMediaTypes",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub playable_media_types: ::std::vec::Vec<MediaType>,
    #[doc = "Gets or sets the list of supported commands."]
    #[serde(
        rename = "SupportedCommands",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub supported_commands: ::std::vec::Vec<GeneralCommandType>,
    #[doc = "Gets or sets a value indicating whether session supports media control."]
    #[serde(
        rename = "SupportsMediaControl",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub supports_media_control: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether session supports a persistent identifier."]
    #[serde(
        rename = "SupportsPersistentIdentifier",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub supports_persistent_identifier: ::std::option::Option<bool>,
}
#[doc = "Defines the MediaBrowser.Model.Dlna.CodecProfile."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct CodecProfile {
    #[doc = "Gets or sets the list of MediaBrowser.Model.Dlna.ProfileCondition to apply if this profile is met."]
    #[serde(
        rename = "ApplyConditions",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub apply_conditions: ::std::vec::Vec<ProfileCondition>,
    #[doc = "Gets or sets the codec(s) that this profile applies to."]
    #[serde(
        rename = "Codec",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub codec: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the list of MediaBrowser.Model.Dlna.ProfileCondition which this profile must meet."]
    #[serde(
        rename = "Conditions",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub conditions: ::std::vec::Vec<ProfileCondition>,
    #[doc = "Gets or sets the container(s) which this profile will be applied to."]
    #[serde(
        rename = "Container",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub container: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the sub-container(s) which this profile will be applied to."]
    #[serde(
        rename = "SubContainer",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub sub_container: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Type",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub type_: ::std::option::Option<CodecType>,
}
#[doc = "The codec type of a codec profile."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum CodecType {
    Video,
    VideoAudio,
    Audio,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for CodecType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Video => f.write_str("Video"),
            Self::VideoAudio => f.write_str("VideoAudio"),
            Self::Audio => f.write_str("Audio"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "Collection type."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum CollectionType {
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "movies")]
    Movies,
    #[serde(rename = "tvshows")]
    Tvshows,
    #[serde(rename = "music")]
    Music,
    #[serde(rename = "musicvideos")]
    Musicvideos,
    #[serde(rename = "trailers")]
    Trailers,
    #[serde(rename = "homevideos")]
    Homevideos,
    #[serde(rename = "boxsets")]
    Boxsets,
    #[serde(rename = "books")]
    Books,
    #[serde(rename = "photos")]
    Photos,
    #[serde(rename = "livetv")]
    Livetv,
    #[serde(rename = "playlists")]
    Playlists,
    #[serde(rename = "folders")]
    Folders,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for CollectionType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Unknown => f.write_str("unknown"),
            Self::Movies => f.write_str("movies"),
            Self::Tvshows => f.write_str("tvshows"),
            Self::Music => f.write_str("music"),
            Self::Musicvideos => f.write_str("musicvideos"),
            Self::Trailers => f.write_str("trailers"),
            Self::Homevideos => f.write_str("homevideos"),
            Self::Boxsets => f.write_str("boxsets"),
            Self::Books => f.write_str("books"),
            Self::Photos => f.write_str("photos"),
            Self::Livetv => f.write_str("livetv"),
            Self::Playlists => f.write_str("playlists"),
            Self::Folders => f.write_str("folders"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "Defines the MediaBrowser.Model.Dlna.ContainerProfile."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ContainerProfile {
    #[doc = "Gets or sets the list of MediaBrowser.Model.Dlna.ProfileCondition which this container will be applied to."]
    #[serde(
        rename = "Conditions",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub conditions: ::std::vec::Vec<ProfileCondition>,
    #[doc = "Gets or sets the container(s) which this container must meet."]
    #[serde(
        rename = "Container",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub container: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the sub container(s) which this container must meet."]
    #[serde(
        rename = "SubContainer",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub sub_container: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Type",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub type_: ::std::option::Option<DlnaProfileType>,
}
#[doc = "`DayOfWeek`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum DayOfWeek {
    Sunday,
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for DayOfWeek {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Sunday => f.write_str("Sunday"),
            Self::Monday => f.write_str("Monday"),
            Self::Tuesday => f.write_str("Tuesday"),
            Self::Wednesday => f.write_str("Wednesday"),
            Self::Thursday => f.write_str("Thursday"),
            Self::Friday => f.write_str("Friday"),
            Self::Saturday => f.write_str("Saturday"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "A MediaBrowser.Model.Dlna.DeviceProfile represents a set of metadata which determines which content a certain device is able to play.\n\n\nSpecifically, it defines the supported <see cref=\"P:MediaBrowser.Model.Dlna.DeviceProfile.ContainerProfiles\">containers</see> and\n<see cref=\"P:MediaBrowser.Model.Dlna.DeviceProfile.CodecProfiles\">codecs</see> (video and/or audio, including codec profiles and levels)\nthe device is able to direct play (without transcoding or remuxing),\nas well as which <see cref=\"P:MediaBrowser.Model.Dlna.DeviceProfile.TranscodingProfiles\">containers/codecs to transcode to</see> in case it isn't."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct DeviceProfile {
    #[doc = "Gets or sets the codec profiles."]
    #[serde(
        rename = "CodecProfiles",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub codec_profiles: ::std::vec::Vec<CodecProfile>,
    #[doc = "Gets or sets the container profiles. Failing to meet these optional conditions causes transcoding to occur."]
    #[serde(
        rename = "ContainerProfiles",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub container_profiles: ::std::vec::Vec<ContainerProfile>,
    #[doc = "Gets or sets the direct play profiles."]
    #[serde(
        rename = "DirectPlayProfiles",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub direct_play_profiles: ::std::vec::Vec<DirectPlayProfile>,
    #[doc = "Gets or sets the unique internal identifier."]
    #[serde(
        rename = "Id",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub id: ::std::option::Option<::uuid::Uuid>,
    #[doc = "Gets or sets the maximum allowed bitrate for statically streamed content (= direct played files)."]
    #[serde(
        rename = "MaxStaticBitrate",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub max_static_bitrate: ::std::option::Option<i32>,
    #[doc = "Gets or sets the maximum allowed bitrate for statically streamed (= direct played) music files."]
    #[serde(
        rename = "MaxStaticMusicBitrate",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub max_static_music_bitrate: ::std::option::Option<i32>,
    #[doc = "Gets or sets the maximum allowed bitrate for all streamed content."]
    #[serde(
        rename = "MaxStreamingBitrate",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub max_streaming_bitrate: ::std::option::Option<i32>,
    #[doc = "Gets or sets the maximum allowed bitrate for transcoded music streams."]
    #[serde(
        rename = "MusicStreamingTranscodingBitrate",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub music_streaming_transcoding_bitrate: ::std::option::Option<i32>,
    #[doc = "Gets or sets the name of this device profile. User profiles must have a unique name."]
    #[serde(
        rename = "Name",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the subtitle profiles."]
    #[serde(
        rename = "SubtitleProfiles",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub subtitle_profiles: ::std::vec::Vec<SubtitleProfile>,
    #[doc = "Gets or sets the transcoding profiles."]
    #[serde(
        rename = "TranscodingProfiles",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub transcoding_profiles: ::std::vec::Vec<TranscodingProfile>,
}
#[doc = "Defines the MediaBrowser.Model.Dlna.DirectPlayProfile."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct DirectPlayProfile {
    #[doc = "Gets or sets the audio codec."]
    #[serde(
        rename = "AudioCodec",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub audio_codec: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the container."]
    #[serde(
        rename = "Container",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub container: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Type",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub type_: ::std::option::Option<DlnaProfileType>,
    #[doc = "Gets or sets the video codec."]
    #[serde(
        rename = "VideoCodec",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub video_codec: ::std::option::Option<::std::string::String>,
}
#[doc = "`DlnaProfileType`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum DlnaProfileType {
    Audio,
    Video,
    Photo,
    Subtitle,
    Lyric,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for DlnaProfileType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Audio => f.write_str("Audio"),
            Self::Video => f.write_str("Video"),
            Self::Photo => f.write_str("Photo"),
            Self::Subtitle => f.write_str("Subtitle"),
            Self::Lyric => f.write_str("Lyric"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "An enum that represents a day of the week, weekdays, weekends, or all days."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum DynamicDayOfWeek {
    Sunday,
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Everyday,
    Weekday,
    Weekend,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for DynamicDayOfWeek {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Sunday => f.write_str("Sunday"),
            Self::Monday => f.write_str("Monday"),
            Self::Tuesday => f.write_str("Tuesday"),
            Self::Wednesday => f.write_str("Wednesday"),
            Self::Thursday => f.write_str("Thursday"),
            Self::Friday => f.write_str("Friday"),
            Self::Saturday => f.write_str("Saturday"),
            Self::Everyday => f.write_str("Everyday"),
            Self::Weekday => f.write_str("Weekday"),
            Self::Weekend => f.write_str("Weekend"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "The encoding context."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum EncodingContext {
    Streaming,
    Static,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for EncodingContext {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Streaming => f.write_str("Streaming"),
            Self::Static => f.write_str("Static"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "`ExternalUrl`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ExternalUrl {
    #[doc = "Gets or sets the name."]
    #[serde(
        rename = "Name",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the type of the item."]
    #[serde(
        rename = "Url",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub url: ::std::option::Option<::std::string::String>,
}
#[doc = "`ExtraType`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum ExtraType {
    Unknown,
    Clip,
    Trailer,
    BehindTheScenes,
    DeletedScene,
    Interview,
    Scene,
    Sample,
    ThemeSong,
    ThemeVideo,
    Featurette,
    Short,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for ExtraType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Unknown => f.write_str("Unknown"),
            Self::Clip => f.write_str("Clip"),
            Self::Trailer => f.write_str("Trailer"),
            Self::BehindTheScenes => f.write_str("BehindTheScenes"),
            Self::DeletedScene => f.write_str("DeletedScene"),
            Self::Interview => f.write_str("Interview"),
            Self::Scene => f.write_str("Scene"),
            Self::Sample => f.write_str("Sample"),
            Self::ThemeSong => f.write_str("ThemeSong"),
            Self::ThemeVideo => f.write_str("ThemeVideo"),
            Self::Featurette => f.write_str("Featurette"),
            Self::Short => f.write_str("Short"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "This exists simply to identify a set of known commands."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum GeneralCommandType {
    MoveUp,
    MoveDown,
    MoveLeft,
    MoveRight,
    PageUp,
    PageDown,
    PreviousLetter,
    NextLetter,
    ToggleOsd,
    ToggleContextMenu,
    Select,
    Back,
    TakeScreenshot,
    SendKey,
    SendString,
    GoHome,
    GoToSettings,
    VolumeUp,
    VolumeDown,
    Mute,
    Unmute,
    ToggleMute,
    SetVolume,
    SetAudioStreamIndex,
    SetSubtitleStreamIndex,
    ToggleFullscreen,
    DisplayContent,
    GoToSearch,
    DisplayMessage,
    SetRepeatMode,
    ChannelUp,
    ChannelDown,
    Guide,
    ToggleStats,
    PlayMediaSource,
    PlayTrailers,
    SetShuffleQueue,
    PlayState,
    PlayNext,
    ToggleOsdMenu,
    Play,
    SetMaxStreamingBitrate,
    SetPlaybackOrder,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for GeneralCommandType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::MoveUp => f.write_str("MoveUp"),
            Self::MoveDown => f.write_str("MoveDown"),
            Self::MoveLeft => f.write_str("MoveLeft"),
            Self::MoveRight => f.write_str("MoveRight"),
            Self::PageUp => f.write_str("PageUp"),
            Self::PageDown => f.write_str("PageDown"),
            Self::PreviousLetter => f.write_str("PreviousLetter"),
            Self::NextLetter => f.write_str("NextLetter"),
            Self::ToggleOsd => f.write_str("ToggleOsd"),
            Self::ToggleContextMenu => f.write_str("ToggleContextMenu"),
            Self::Select => f.write_str("Select"),
            Self::Back => f.write_str("Back"),
            Self::TakeScreenshot => f.write_str("TakeScreenshot"),
            Self::SendKey => f.write_str("SendKey"),
            Self::SendString => f.write_str("SendString"),
            Self::GoHome => f.write_str("GoHome"),
            Self::GoToSettings => f.write_str("GoToSettings"),
            Self::VolumeUp => f.write_str("VolumeUp"),
            Self::VolumeDown => f.write_str("VolumeDown"),
            Self::Mute => f.write_str("Mute"),
            Self::Unmute => f.write_str("Unmute"),
            Self::ToggleMute => f.write_str("ToggleMute"),
            Self::SetVolume => f.write_str("SetVolume"),
            Self::SetAudioStreamIndex => f.write_str("SetAudioStreamIndex"),
            Self::SetSubtitleStreamIndex => f.write_str("SetSubtitleStreamIndex"),
            Self::ToggleFullscreen => f.write_str("ToggleFullscreen"),
            Self::DisplayContent => f.write_str("DisplayContent"),
            Self::GoToSearch => f.write_str("GoToSearch"),
            Self::DisplayMessage => f.write_str("DisplayMessage"),
            Self::SetRepeatMode => f.write_str("SetRepeatMode"),
            Self::ChannelUp => f.write_str("ChannelUp"),
            Self::ChannelDown => f.write_str("ChannelDown"),
            Self::Guide => f.write_str("Guide"),
            Self::ToggleStats => f.write_str("ToggleStats"),
            Self::PlayMediaSource => f.write_str("PlayMediaSource"),
            Self::PlayTrailers => f.write_str("PlayTrailers"),
            Self::SetShuffleQueue => f.write_str("SetShuffleQueue"),
            Self::PlayState => f.write_str("PlayState"),
            Self::PlayNext => f.write_str("PlayNext"),
            Self::ToggleOsdMenu => f.write_str("ToggleOsdMenu"),
            Self::Play => f.write_str("Play"),
            Self::SetMaxStreamingBitrate => f.write_str("SetMaxStreamingBitrate"),
            Self::SetPlaybackOrder => f.write_str("SetPlaybackOrder"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "Class GroupInfoDto."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct GroupInfoDto {
    #[doc = "Gets the group identifier."]
    #[serde(
        rename = "GroupId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub group_id: ::std::option::Option<::uuid::Uuid>,
    #[doc = "Gets the group name."]
    #[serde(
        rename = "GroupName",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub group_name: ::std::option::Option<::std::string::String>,
    #[doc = "Gets the date when this DTO has been created."]
    #[serde(
        rename = "LastUpdatedAt",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub last_updated_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    #[doc = "Gets the participants."]
    #[serde(
        rename = "Participants",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub participants: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "State",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub state: ::std::option::Option<GroupStateType>,
}
#[doc = "Enum GroupQueueMode."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum GroupQueueMode {
    Queue,
    QueueNext,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for GroupQueueMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Queue => f.write_str("Queue"),
            Self::QueueNext => f.write_str("QueueNext"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "Enum GroupRepeatMode."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum GroupRepeatMode {
    RepeatOne,
    RepeatAll,
    RepeatNone,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for GroupRepeatMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::RepeatOne => f.write_str("RepeatOne"),
            Self::RepeatAll => f.write_str("RepeatAll"),
            Self::RepeatNone => f.write_str("RepeatNone"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "Enum GroupShuffleMode."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum GroupShuffleMode {
    Sorted,
    Shuffle,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for GroupShuffleMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Sorted => f.write_str("Sorted"),
            Self::Shuffle => f.write_str("Shuffle"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "Enum GroupState."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum GroupStateType {
    Idle,
    Waiting,
    Paused,
    Playing,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for GroupStateType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Idle => f.write_str("Idle"),
            Self::Waiting => f.write_str("Waiting"),
            Self::Paused => f.write_str("Paused"),
            Self::Playing => f.write_str("Playing"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "Class GroupStateUpdate."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct GroupStateUpdate {
    #[serde(
        rename = "Reason",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub reason: ::std::option::Option<PlaybackRequestType>,
    #[serde(
        rename = "State",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub state: ::std::option::Option<GroupStateType>,
}
#[doc = "Enum containing hardware acceleration types."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum HardwareAccelerationType {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "amf")]
    Amf,
    #[serde(rename = "qsv")]
    Qsv,
    #[serde(rename = "nvenc")]
    Nvenc,
    #[serde(rename = "v4l2m2m")]
    V4l2m2m,
    #[serde(rename = "vaapi")]
    Vaapi,
    #[serde(rename = "videotoolbox")]
    Videotoolbox,
    #[serde(rename = "rkmpp")]
    Rkmpp,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for HardwareAccelerationType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::None => f.write_str("none"),
            Self::Amf => f.write_str("amf"),
            Self::Qsv => f.write_str("qsv"),
            Self::Nvenc => f.write_str("nvenc"),
            Self::V4l2m2m => f.write_str("v4l2m2m"),
            Self::Vaapi => f.write_str("vaapi"),
            Self::Videotoolbox => f.write_str("videotoolbox"),
            Self::Rkmpp => f.write_str("rkmpp"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "`ImageBlurHashes`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ImageBlurHashes {
    #[serde(
        rename = "Art",
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    pub art: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "Backdrop",
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    pub backdrop: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "Banner",
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    pub banner: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "Box",
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    pub box_: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "BoxRear",
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    pub box_rear: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "Chapter",
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    pub chapter: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "Disc",
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    pub disc: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "Logo",
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    pub logo: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "Menu",
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    pub menu: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "Primary",
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    pub primary: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "Profile",
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    pub profile: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "Screenshot",
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    pub screenshot: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "Thumb",
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    pub thumb: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
}
#[doc = "`ImageOrientation`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum ImageOrientation {
    TopLeft,
    TopRight,
    BottomRight,
    BottomLeft,
    LeftTop,
    RightTop,
    RightBottom,
    LeftBottom,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for ImageOrientation {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::TopLeft => f.write_str("TopLeft"),
            Self::TopRight => f.write_str("TopRight"),
            Self::BottomRight => f.write_str("BottomRight"),
            Self::BottomLeft => f.write_str("BottomLeft"),
            Self::LeftTop => f.write_str("LeftTop"),
            Self::RightTop => f.write_str("RightTop"),
            Self::RightBottom => f.write_str("RightBottom"),
            Self::LeftBottom => f.write_str("LeftBottom"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "Enum IsoType."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum IsoType {
    Dvd,
    BluRay,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for IsoType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Dvd => f.write_str("Dvd"),
            Self::BluRay => f.write_str("BluRay"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "Class JoinGroupRequestDto."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct JoinGroupRequestDto {
    #[doc = "Gets or sets the group identifier."]
    #[serde(
        rename = "GroupId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub group_id: ::std::option::Option<::uuid::Uuid>,
}
#[doc = "Class LibraryUpdateInfo."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct LibraryUpdateInfo {
    #[serde(
        rename = "CollectionFolders",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub collection_folders: ::std::vec::Vec<::std::string::String>,
    #[doc = "Gets or sets the folders added to."]
    #[serde(
        rename = "FoldersAddedTo",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub folders_added_to: ::std::vec::Vec<::std::string::String>,
    #[doc = "Gets or sets the folders removed from."]
    #[serde(
        rename = "FoldersRemovedFrom",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub folders_removed_from: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "IsEmpty",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_empty: ::std::option::Option<bool>,
    #[doc = "Gets or sets the items added."]
    #[serde(
        rename = "ItemsAdded",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub items_added: ::std::vec::Vec<::std::string::String>,
    #[doc = "Gets or sets the items removed."]
    #[serde(
        rename = "ItemsRemoved",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub items_removed: ::std::vec::Vec<::std::string::String>,
    #[doc = "Gets or sets the items updated."]
    #[serde(
        rename = "ItemsUpdated",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub items_updated: ::std::vec::Vec<::std::string::String>,
}
#[doc = "Enum LocationType."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum LocationType {
    FileSystem,
    Remote,
    Virtual,
    Offline,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for LocationType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::FileSystem => f.write_str("FileSystem"),
            Self::Remote => f.write_str("Remote"),
            Self::Virtual => f.write_str("Virtual"),
            Self::Offline => f.write_str("Offline"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "Class MediaAttachment."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct MediaAttachment {
    #[doc = "Gets or sets the codec."]
    #[serde(
        rename = "Codec",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub codec: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the codec tag."]
    #[serde(
        rename = "CodecTag",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub codec_tag: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the comment."]
    #[serde(
        rename = "Comment",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub comment: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the delivery URL."]
    #[serde(
        rename = "DeliveryUrl",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub delivery_url: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the filename."]
    #[serde(
        rename = "FileName",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub file_name: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the index."]
    #[serde(
        rename = "Index",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub index: ::std::option::Option<i32>,
    #[doc = "Gets or sets the MIME type."]
    #[serde(
        rename = "MimeType",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub mime_type: ::std::option::Option<::std::string::String>,
}
#[doc = "`MediaProtocol`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum MediaProtocol {
    File,
    Http,
    Rtmp,
    Rtsp,
    Udp,
    Rtp,
    Ftp,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for MediaProtocol {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::File => f.write_str("File"),
            Self::Http => f.write_str("Http"),
            Self::Rtmp => f.write_str("Rtmp"),
            Self::Rtsp => f.write_str("Rtsp"),
            Self::Udp => f.write_str("Udp"),
            Self::Rtp => f.write_str("Rtp"),
            Self::Ftp => f.write_str("Ftp"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "Api model for MediaSegment's."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct MediaSegmentDto {
    #[doc = "Gets or sets the end of the segment."]
    #[serde(
        rename = "EndTicks",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub end_ticks: ::std::option::Option<i64>,
    #[doc = "Gets or sets the id of the media segment."]
    #[serde(
        rename = "Id",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub id: ::std::option::Option<::uuid::Uuid>,
    #[doc = "Gets or sets the id of the associated item."]
    #[serde(
        rename = "ItemId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub item_id: ::std::option::Option<::uuid::Uuid>,
    #[doc = "Gets or sets the start of the segment."]
    #[serde(
        rename = "StartTicks",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub start_ticks: ::std::option::Option<i64>,
    #[serde(
        rename = "Type",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub type_: ::std::option::Option<MediaSegmentType>,
}
#[doc = "Query result container."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct MediaSegmentDtoQueryResult {
    #[doc = "Gets or sets the items."]
    #[serde(
        rename = "Items",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub items: ::std::vec::Vec<MediaSegmentDto>,
    #[doc = "Gets or sets the index of the first record in Items."]
    #[serde(
        rename = "StartIndex",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub start_index: ::std::option::Option<i32>,
    #[doc = "Gets or sets the total number of records available."]
    #[serde(
        rename = "TotalRecordCount",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub total_record_count: ::std::option::Option<i32>,
}
#[doc = "Defines the types of content an individual Jellyfin.Database.Implementations.Entities.MediaSegment represents."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum MediaSegmentType {
    Unknown,
    Commercial,
    Preview,
    Recap,
    Outro,
    Intro,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for MediaSegmentType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Unknown => f.write_str("Unknown"),
            Self::Commercial => f.write_str("Commercial"),
            Self::Preview => f.write_str("Preview"),
            Self::Recap => f.write_str("Recap"),
            Self::Outro => f.write_str("Outro"),
            Self::Intro => f.write_str("Intro"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "`MediaSourceInfo`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct MediaSourceInfo {
    #[serde(
        rename = "AnalyzeDurationMs",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub analyze_duration_ms: ::std::option::Option<i32>,
    #[serde(
        rename = "Bitrate",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub bitrate: ::std::option::Option<i32>,
    #[serde(
        rename = "BufferMs",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub buffer_ms: ::std::option::Option<i32>,
    #[serde(
        rename = "Container",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub container: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "DefaultAudioStreamIndex",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub default_audio_stream_index: ::std::option::Option<i32>,
    #[serde(
        rename = "DefaultSubtitleStreamIndex",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub default_subtitle_stream_index: ::std::option::Option<i32>,
    #[serde(
        rename = "ETag",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub e_tag: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "EncoderPath",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub encoder_path: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "EncoderProtocol",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub encoder_protocol: ::std::option::Option<MediaProtocol>,
    #[serde(
        rename = "FallbackMaxStreamingBitrate",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub fallback_max_streaming_bitrate: ::std::option::Option<i32>,
    #[serde(
        rename = "Formats",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub formats: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "GenPtsInput",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub gen_pts_input: ::std::option::Option<bool>,
    #[serde(
        rename = "HasSegments",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub has_segments: ::std::option::Option<bool>,
    #[serde(
        rename = "Id",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "IgnoreDts",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub ignore_dts: ::std::option::Option<bool>,
    #[serde(
        rename = "IgnoreIndex",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub ignore_index: ::std::option::Option<bool>,
    #[serde(
        rename = "IsInfiniteStream",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_infinite_stream: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether the media is remote.\nDifferentiate internet url vs local network."]
    #[serde(
        rename = "IsRemote",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_remote: ::std::option::Option<bool>,
    #[serde(
        rename = "IsoType",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub iso_type: ::std::option::Option<IsoType>,
    #[serde(
        rename = "LiveStreamId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub live_stream_id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "MediaAttachments",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub media_attachments: ::std::vec::Vec<MediaAttachment>,
    #[serde(
        rename = "MediaStreams",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub media_streams: ::std::vec::Vec<MediaStream>,
    #[serde(
        rename = "Name",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "OpenToken",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub open_token: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Path",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub path: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Protocol",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub protocol: ::std::option::Option<MediaProtocol>,
    #[serde(
        rename = "ReadAtNativeFramerate",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub read_at_native_framerate: ::std::option::Option<bool>,
    #[serde(
        rename = "RequiredHttpHeaders",
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    pub required_http_headers:
        ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "RequiresClosing",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub requires_closing: ::std::option::Option<bool>,
    #[serde(
        rename = "RequiresLooping",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub requires_looping: ::std::option::Option<bool>,
    #[serde(
        rename = "RequiresOpening",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub requires_opening: ::std::option::Option<bool>,
    #[serde(
        rename = "RunTimeTicks",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub run_time_ticks: ::std::option::Option<i64>,
    #[serde(
        rename = "Size",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub size: ::std::option::Option<i64>,
    #[serde(
        rename = "SupportsDirectPlay",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub supports_direct_play: ::std::option::Option<bool>,
    #[serde(
        rename = "SupportsDirectStream",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub supports_direct_stream: ::std::option::Option<bool>,
    #[serde(
        rename = "SupportsProbing",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub supports_probing: ::std::option::Option<bool>,
    #[serde(
        rename = "SupportsTranscoding",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub supports_transcoding: ::std::option::Option<bool>,
    #[serde(
        rename = "Timestamp",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub timestamp: ::std::option::Option<TransportStreamTimestamp>,
    #[serde(
        rename = "TranscodingContainer",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub transcoding_container: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "TranscodingSubProtocol",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub transcoding_sub_protocol: ::std::option::Option<MediaStreamProtocol>,
    #[serde(
        rename = "TranscodingUrl",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub transcoding_url: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Type",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub type_: ::std::option::Option<MediaSourceType>,
    #[serde(rename = "UseMostCompatibleTranscodingProfile", default)]
    pub use_most_compatible_transcoding_profile: bool,
    #[serde(
        rename = "Video3DFormat",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub video3_d_format: ::std::option::Option<Video3DFormat>,
    #[serde(
        rename = "VideoType",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub video_type: ::std::option::Option<VideoType>,
}
#[doc = "The type of a media source."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum MediaSourceType {
    Default,
    Grouping,
    Placeholder,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for MediaSourceType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Default => f.write_str("Default"),
            Self::Grouping => f.write_str("Grouping"),
            Self::Placeholder => f.write_str("Placeholder"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "Class MediaStream."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct MediaStream {
    #[doc = "Gets or sets the aspect ratio."]
    #[serde(
        rename = "AspectRatio",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub aspect_ratio: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "AudioSpatialFormat",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub audio_spatial_format: ::std::option::Option<AudioSpatialFormat>,
    #[doc = "Gets or sets the average frame rate."]
    #[serde(
        rename = "AverageFrameRate",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub average_frame_rate: ::std::option::Option<f32>,
    #[doc = "Gets or sets the bit depth."]
    #[serde(
        rename = "BitDepth",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub bit_depth: ::std::option::Option<i32>,
    #[doc = "Gets or sets the bit rate."]
    #[serde(
        rename = "BitRate",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub bit_rate: ::std::option::Option<i32>,
    #[doc = "Gets or sets the Dolby Vision bl present flag."]
    #[serde(
        rename = "BlPresentFlag",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub bl_present_flag: ::std::option::Option<i32>,
    #[doc = "Gets or sets the channel layout."]
    #[serde(
        rename = "ChannelLayout",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub channel_layout: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the channels."]
    #[serde(
        rename = "Channels",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub channels: ::std::option::Option<i32>,
    #[doc = "Gets or sets the codec."]
    #[serde(
        rename = "Codec",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub codec: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the codec tag."]
    #[serde(
        rename = "CodecTag",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub codec_tag: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the codec time base."]
    #[serde(
        rename = "CodecTimeBase",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub codec_time_base: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the color primaries."]
    #[serde(
        rename = "ColorPrimaries",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub color_primaries: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the color range."]
    #[serde(
        rename = "ColorRange",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub color_range: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the color space."]
    #[serde(
        rename = "ColorSpace",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub color_space: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the color transfer."]
    #[serde(
        rename = "ColorTransfer",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub color_transfer: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the comment."]
    #[serde(
        rename = "Comment",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub comment: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "DeliveryMethod",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub delivery_method: ::std::option::Option<SubtitleDeliveryMethod>,
    #[doc = "Gets or sets the delivery URL."]
    #[serde(
        rename = "DeliveryUrl",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub delivery_url: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "DisplayTitle",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub display_title: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the Dolby Vision bl signal compatibility id."]
    #[serde(
        rename = "DvBlSignalCompatibilityId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub dv_bl_signal_compatibility_id: ::std::option::Option<i32>,
    #[doc = "Gets or sets the Dolby Vision level."]
    #[serde(
        rename = "DvLevel",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub dv_level: ::std::option::Option<i32>,
    #[doc = "Gets or sets the Dolby Vision profile."]
    #[serde(
        rename = "DvProfile",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub dv_profile: ::std::option::Option<i32>,
    #[doc = "Gets or sets the Dolby Vision version major."]
    #[serde(
        rename = "DvVersionMajor",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub dv_version_major: ::std::option::Option<i32>,
    #[doc = "Gets or sets the Dolby Vision version minor."]
    #[serde(
        rename = "DvVersionMinor",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub dv_version_minor: ::std::option::Option<i32>,
    #[doc = "Gets or sets the Dolby Vision el present flag."]
    #[serde(
        rename = "ElPresentFlag",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub el_present_flag: ::std::option::Option<i32>,
    #[serde(
        rename = "Hdr10PlusPresentFlag",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub hdr10_plus_present_flag: ::std::option::Option<bool>,
    #[doc = "Gets or sets the height."]
    #[serde(
        rename = "Height",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub height: ::std::option::Option<i32>,
    #[doc = "Gets or sets the index."]
    #[serde(
        rename = "Index",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub index: ::std::option::Option<i32>,
    #[doc = "Gets or sets whether this instance is anamorphic."]
    #[serde(
        rename = "IsAnamorphic",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_anamorphic: ::std::option::Option<bool>,
    #[serde(
        rename = "IsAVC",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_avc: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether this instance is default."]
    #[serde(
        rename = "IsDefault",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_default: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether this instance is external."]
    #[serde(
        rename = "IsExternal",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_external: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether this instance is external URL."]
    #[serde(
        rename = "IsExternalUrl",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_external_url: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether this instance is forced."]
    #[serde(
        rename = "IsForced",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_forced: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether this instance is for the hearing impaired."]
    #[serde(
        rename = "IsHearingImpaired",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_hearing_impaired: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether this instance is interlaced."]
    #[serde(
        rename = "IsInterlaced",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_interlaced: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether this instance is original."]
    #[serde(
        rename = "IsOriginal",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_original: ::std::option::Option<bool>,
    #[serde(
        rename = "IsTextSubtitleStream",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_text_subtitle_stream: ::std::option::Option<bool>,
    #[doc = "Gets or sets the language."]
    #[serde(
        rename = "Language",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub language: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the level."]
    #[serde(
        rename = "Level",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub level: ::std::option::Option<f64>,
    #[serde(
        rename = "LocalizedDefault",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub localized_default: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "LocalizedExternal",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub localized_external: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "LocalizedForced",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub localized_forced: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "LocalizedHearingImpaired",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub localized_hearing_impaired: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "LocalizedLanguage",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub localized_language: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "LocalizedOriginal",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub localized_original: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "LocalizedUndefined",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub localized_undefined: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "NalLengthSize",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub nal_length_size: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the length of the packet."]
    #[serde(
        rename = "PacketLength",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub packet_length: ::std::option::Option<i32>,
    #[doc = "Gets or sets the filename."]
    #[serde(
        rename = "Path",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub path: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the pixel format."]
    #[serde(
        rename = "PixelFormat",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub pixel_format: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the profile."]
    #[serde(
        rename = "Profile",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub profile: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the real frame rate."]
    #[serde(
        rename = "RealFrameRate",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub real_frame_rate: ::std::option::Option<f32>,
    #[doc = "Gets or sets the reference frames."]
    #[serde(
        rename = "RefFrames",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub ref_frames: ::std::option::Option<i32>,
    #[doc = "Gets the framerate used as reference.\nPrefer AverageFrameRate, if that is null or an unrealistic value\nthen fallback to RealFrameRate."]
    #[serde(
        rename = "ReferenceFrameRate",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub reference_frame_rate: ::std::option::Option<f32>,
    #[doc = "Gets or sets the Rotation in degrees."]
    #[serde(
        rename = "Rotation",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub rotation: ::std::option::Option<i32>,
    #[doc = "Gets or sets the Dolby Vision rpu present flag."]
    #[serde(
        rename = "RpuPresentFlag",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub rpu_present_flag: ::std::option::Option<i32>,
    #[doc = "Gets or sets the sample rate."]
    #[serde(
        rename = "SampleRate",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub sample_rate: ::std::option::Option<i32>,
    #[doc = "Gets or sets the score."]
    #[serde(
        rename = "Score",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub score: ::std::option::Option<i32>,
    #[doc = "Gets or sets a value indicating whether [supports external stream]."]
    #[serde(
        rename = "SupportsExternalStream",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub supports_external_stream: ::std::option::Option<bool>,
    #[doc = "Gets or sets the time base."]
    #[serde(
        rename = "TimeBase",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub time_base: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the title."]
    #[serde(
        rename = "Title",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub title: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Type",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub type_: ::std::option::Option<MediaStreamType>,
    #[doc = "Gets the video dovi title."]
    #[serde(
        rename = "VideoDoViTitle",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub video_do_vi_title: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "VideoRange",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub video_range: ::std::option::Option<VideoRange>,
    #[serde(
        rename = "VideoRangeType",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub video_range_type: ::std::option::Option<VideoRangeType>,
    #[doc = "Gets or sets the width."]
    #[serde(
        rename = "Width",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub width: ::std::option::Option<i32>,
}
#[doc = "Media streaming protocol.\nLowercase for backwards compatibility."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum MediaStreamProtocol {
    #[serde(rename = "http")]
    Http,
    #[serde(rename = "hls")]
    Hls,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for MediaStreamProtocol {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Http => f.write_str("http"),
            Self::Hls => f.write_str("hls"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "Enum MediaStreamType."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum MediaStreamType {
    Audio,
    Video,
    Subtitle,
    EmbeddedImage,
    Data,
    Lyric,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for MediaStreamType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Audio => f.write_str("Audio"),
            Self::Video => f.write_str("Video"),
            Self::Subtitle => f.write_str("Subtitle"),
            Self::EmbeddedImage => f.write_str("EmbeddedImage"),
            Self::Data => f.write_str("Data"),
            Self::Lyric => f.write_str("Lyric"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "Media types."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum MediaType {
    Unknown,
    Video,
    Audio,
    Photo,
    Book,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for MediaType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Unknown => f.write_str("Unknown"),
            Self::Video => f.write_str("Video"),
            Self::Audio => f.write_str("Audio"),
            Self::Photo => f.write_str("Photo"),
            Self::Book => f.write_str("Book"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "`MediaUrl`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct MediaUrl {
    #[serde(
        rename = "Name",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Url",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub url: ::std::option::Option<::std::string::String>,
}
#[doc = "Enum MetadataFields."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum MetadataField {
    Cast,
    Genres,
    ProductionLocations,
    Studios,
    Tags,
    Name,
    Overview,
    Runtime,
    OfficialRating,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for MetadataField {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Cast => f.write_str("Cast"),
            Self::Genres => f.write_str("Genres"),
            Self::ProductionLocations => f.write_str("ProductionLocations"),
            Self::Studios => f.write_str("Studios"),
            Self::Tags => f.write_str("Tags"),
            Self::Name => f.write_str("Name"),
            Self::Overview => f.write_str("Overview"),
            Self::Runtime => f.write_str("Runtime"),
            Self::OfficialRating => f.write_str("OfficialRating"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "`NameGuidPair`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct NameGuidPair {
    #[serde(
        rename = "Id",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub id: ::std::option::Option<::uuid::Uuid>,
    #[serde(
        rename = "Name",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
}
#[doc = "Class NewGroupRequestDto."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct NewGroupRequestDto {
    #[doc = "Gets or sets the group name."]
    #[serde(
        rename = "GroupName",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub group_name: ::std::option::Option<::std::string::String>,
}
#[doc = "Class NextItemRequestDto."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct NextItemRequestDto {
    #[doc = "Gets or sets the playing item identifier."]
    #[serde(
        rename = "PlaylistItemId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub playlist_item_id: ::std::option::Option<::uuid::Uuid>,
}
#[doc = "The person kind."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum PersonKind {
    Unknown,
    Actor,
    Director,
    Composer,
    Writer,
    GuestStar,
    Producer,
    Conductor,
    Lyricist,
    Arranger,
    Engineer,
    Mixer,
    Remixer,
    Creator,
    Artist,
    AlbumArtist,
    Author,
    Illustrator,
    Penciller,
    Inker,
    Colorist,
    Letterer,
    CoverArtist,
    Editor,
    Translator,
    Narrator,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for PersonKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Unknown => f.write_str("Unknown"),
            Self::Actor => f.write_str("Actor"),
            Self::Director => f.write_str("Director"),
            Self::Composer => f.write_str("Composer"),
            Self::Writer => f.write_str("Writer"),
            Self::GuestStar => f.write_str("GuestStar"),
            Self::Producer => f.write_str("Producer"),
            Self::Conductor => f.write_str("Conductor"),
            Self::Lyricist => f.write_str("Lyricist"),
            Self::Arranger => f.write_str("Arranger"),
            Self::Engineer => f.write_str("Engineer"),
            Self::Mixer => f.write_str("Mixer"),
            Self::Remixer => f.write_str("Remixer"),
            Self::Creator => f.write_str("Creator"),
            Self::Artist => f.write_str("Artist"),
            Self::AlbumArtist => f.write_str("AlbumArtist"),
            Self::Author => f.write_str("Author"),
            Self::Illustrator => f.write_str("Illustrator"),
            Self::Penciller => f.write_str("Penciller"),
            Self::Inker => f.write_str("Inker"),
            Self::Colorist => f.write_str("Colorist"),
            Self::Letterer => f.write_str("Letterer"),
            Self::CoverArtist => f.write_str("CoverArtist"),
            Self::Editor => f.write_str("Editor"),
            Self::Translator => f.write_str("Translator"),
            Self::Narrator => f.write_str("Narrator"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "Class PingRequestDto."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PingRequestDto {
    #[doc = "Gets or sets the ping time."]
    #[serde(
        rename = "Ping",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub ping: ::std::option::Option<i64>,
}
#[doc = "The play access of an item."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum PlayAccess {
    Full,
    None,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for PlayAccess {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Full => f.write_str("Full"),
            Self::None => f.write_str("None"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "The play method."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum PlayMethod {
    Transcode,
    DirectStream,
    DirectPlay,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for PlayMethod {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Transcode => f.write_str("Transcode"),
            Self::DirectStream => f.write_str("DirectStream"),
            Self::DirectPlay => f.write_str("DirectPlay"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "Class PlayQueueUpdate."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PlayQueueUpdate {
    #[doc = "Gets a value indicating whether the current item is playing."]
    #[serde(
        rename = "IsPlaying",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_playing: ::std::option::Option<bool>,
    #[doc = "Gets the UTC time of the last change to the playing queue."]
    #[serde(
        rename = "LastUpdate",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub last_update: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    #[doc = "Gets the playing item index in the playlist."]
    #[serde(
        rename = "PlayingItemIndex",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub playing_item_index: ::std::option::Option<i32>,
    #[doc = "Gets the playlist."]
    #[serde(
        rename = "Playlist",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub playlist: ::std::vec::Vec<SyncPlayQueueItem>,
    #[serde(
        rename = "Reason",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub reason: ::std::option::Option<PlayQueueUpdateReason>,
    #[serde(
        rename = "RepeatMode",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub repeat_mode: ::std::option::Option<GroupRepeatMode>,
    #[serde(
        rename = "ShuffleMode",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub shuffle_mode: ::std::option::Option<GroupShuffleMode>,
    #[doc = "Gets the start position ticks."]
    #[serde(
        rename = "StartPositionTicks",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub start_position_ticks: ::std::option::Option<i64>,
}
#[doc = "Enum PlayQueueUpdateReason."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum PlayQueueUpdateReason {
    NewPlaylist,
    SetCurrentItem,
    RemoveItems,
    MoveItem,
    Queue,
    QueueNext,
    NextItem,
    PreviousItem,
    RepeatMode,
    ShuffleMode,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for PlayQueueUpdateReason {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::NewPlaylist => f.write_str("NewPlaylist"),
            Self::SetCurrentItem => f.write_str("SetCurrentItem"),
            Self::RemoveItems => f.write_str("RemoveItems"),
            Self::MoveItem => f.write_str("MoveItem"),
            Self::Queue => f.write_str("Queue"),
            Self::QueueNext => f.write_str("QueueNext"),
            Self::NextItem => f.write_str("NextItem"),
            Self::PreviousItem => f.write_str("PreviousItem"),
            Self::RepeatMode => f.write_str("RepeatMode"),
            Self::ShuffleMode => f.write_str("ShuffleMode"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "Class PlayRequestDto."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PlayRequestDto {
    #[doc = "Gets or sets the position of the playing item in the queue."]
    #[serde(
        rename = "PlayingItemPosition",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub playing_item_position: ::std::option::Option<i32>,
    #[doc = "Gets or sets the playing queue."]
    #[serde(
        rename = "PlayingQueue",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub playing_queue: ::std::vec::Vec<::uuid::Uuid>,
    #[doc = "Gets or sets the start position ticks."]
    #[serde(
        rename = "StartPositionTicks",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub start_position_ticks: ::std::option::Option<i64>,
}
#[doc = "The playback error code."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum PlaybackErrorCode {
    NotAllowed,
    NoCompatibleStream,
    RateLimitExceeded,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for PlaybackErrorCode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::NotAllowed => f.write_str("NotAllowed"),
            Self::NoCompatibleStream => f.write_str("NoCompatibleStream"),
            Self::RateLimitExceeded => f.write_str("RateLimitExceeded"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "Playback info dto."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PlaybackInfoDto {
    #[doc = "Gets or sets a value indicating whether to allow audio stream copy."]
    #[serde(
        rename = "AllowAudioStreamCopy",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub allow_audio_stream_copy: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether to enable video stream copy."]
    #[serde(
        rename = "AllowVideoStreamCopy",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub allow_video_stream_copy: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether always burn in subtitles when transcoding."]
    #[serde(
        rename = "AlwaysBurnInSubtitleWhenTranscoding",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub always_burn_in_subtitle_when_transcoding: ::std::option::Option<bool>,
    #[doc = "Gets or sets the audio stream index."]
    #[serde(
        rename = "AudioStreamIndex",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub audio_stream_index: ::std::option::Option<i32>,
    #[doc = "Gets or sets a value indicating whether to auto open the live stream."]
    #[serde(
        rename = "AutoOpenLiveStream",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub auto_open_live_stream: ::std::option::Option<bool>,
    #[doc = "Gets or sets the device profile."]
    #[serde(
        rename = "DeviceProfile",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub device_profile: ::std::option::Option<DeviceProfile>,
    #[doc = "Gets or sets a value indicating whether to enable direct play."]
    #[serde(
        rename = "EnableDirectPlay",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub enable_direct_play: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether to enable direct stream."]
    #[serde(
        rename = "EnableDirectStream",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub enable_direct_stream: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether to enable transcoding."]
    #[serde(
        rename = "EnableTranscoding",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub enable_transcoding: ::std::option::Option<bool>,
    #[doc = "Gets or sets the live stream id."]
    #[serde(
        rename = "LiveStreamId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub live_stream_id: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the max audio channels."]
    #[serde(
        rename = "MaxAudioChannels",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub max_audio_channels: ::std::option::Option<i32>,
    #[doc = "Gets or sets the max streaming bitrate."]
    #[serde(
        rename = "MaxStreamingBitrate",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub max_streaming_bitrate: ::std::option::Option<i32>,
    #[doc = "Gets or sets the media source id."]
    #[serde(
        rename = "MediaSourceId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub media_source_id: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the start time in ticks."]
    #[serde(
        rename = "StartTimeTicks",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub start_time_ticks: ::std::option::Option<i64>,
    #[doc = "Gets or sets the subtitle stream index."]
    #[serde(
        rename = "SubtitleStreamIndex",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub subtitle_stream_index: ::std::option::Option<i32>,
    #[doc = "Gets or sets the playback userId."]
    #[serde(
        rename = "UserId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub user_id: ::std::option::Option<::uuid::Uuid>,
}
#[doc = "Class PlaybackInfoResponse."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PlaybackInfoResponse {
    #[serde(
        rename = "ErrorCode",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub error_code: ::std::option::Option<PlaybackErrorCode>,
    #[doc = "Gets or sets the media sources."]
    #[serde(
        rename = "MediaSources",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub media_sources: ::std::vec::Vec<MediaSourceInfo>,
    #[doc = "Gets or sets the play session identifier."]
    #[serde(
        rename = "PlaySessionId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub play_session_id: ::std::option::Option<::std::string::String>,
}
#[doc = "Enum PlaybackOrder."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum PlaybackOrder {
    Default,
    Shuffle,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for PlaybackOrder {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Default => f.write_str("Default"),
            Self::Shuffle => f.write_str("Shuffle"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "Enum PlaybackRequestType."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum PlaybackRequestType {
    Play,
    SetPlaylistItem,
    RemoveFromPlaylist,
    MovePlaylistItem,
    Queue,
    Unpause,
    Pause,
    Stop,
    Seek,
    Buffer,
    Ready,
    NextItem,
    PreviousItem,
    SetRepeatMode,
    SetShuffleMode,
    Ping,
    IgnoreWait,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for PlaybackRequestType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Play => f.write_str("Play"),
            Self::SetPlaylistItem => f.write_str("SetPlaylistItem"),
            Self::RemoveFromPlaylist => f.write_str("RemoveFromPlaylist"),
            Self::MovePlaylistItem => f.write_str("MovePlaylistItem"),
            Self::Queue => f.write_str("Queue"),
            Self::Unpause => f.write_str("Unpause"),
            Self::Pause => f.write_str("Pause"),
            Self::Stop => f.write_str("Stop"),
            Self::Seek => f.write_str("Seek"),
            Self::Buffer => f.write_str("Buffer"),
            Self::Ready => f.write_str("Ready"),
            Self::NextItem => f.write_str("NextItem"),
            Self::PreviousItem => f.write_str("PreviousItem"),
            Self::SetRepeatMode => f.write_str("SetRepeatMode"),
            Self::SetShuffleMode => f.write_str("SetShuffleMode"),
            Self::Ping => f.write_str("Ping"),
            Self::IgnoreWait => f.write_str("IgnoreWait"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "`PlayerStateInfo`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PlayerStateInfo {
    #[doc = "Gets or sets the index of the now playing audio stream."]
    #[serde(
        rename = "AudioStreamIndex",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub audio_stream_index: ::std::option::Option<i32>,
    #[doc = "Gets or sets a value indicating whether this instance can seek."]
    #[serde(
        rename = "CanSeek",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub can_seek: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether this instance is muted."]
    #[serde(
        rename = "IsMuted",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_muted: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether this instance is paused."]
    #[serde(
        rename = "IsPaused",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_paused: ::std::option::Option<bool>,
    #[doc = "Gets or sets the now playing live stream identifier."]
    #[serde(
        rename = "LiveStreamId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub live_stream_id: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the now playing media version identifier."]
    #[serde(
        rename = "MediaSourceId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub media_source_id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "PlayMethod",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub play_method: ::std::option::Option<PlayMethod>,
    #[serde(
        rename = "PlaybackOrder",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub playback_order: ::std::option::Option<PlaybackOrder>,
    #[doc = "Gets or sets the now playing position ticks."]
    #[serde(
        rename = "PositionTicks",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub position_ticks: ::std::option::Option<i64>,
    #[serde(
        rename = "RepeatMode",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub repeat_mode: ::std::option::Option<RepeatMode>,
    #[doc = "Gets or sets the index of the now playing subtitle stream."]
    #[serde(
        rename = "SubtitleStreamIndex",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub subtitle_stream_index: ::std::option::Option<i32>,
    #[doc = "Gets or sets the volume level."]
    #[serde(
        rename = "VolumeLevel",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub volume_level: ::std::option::Option<i32>,
}
#[doc = "Class PreviousItemRequestDto."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PreviousItemRequestDto {
    #[doc = "Gets or sets the playing item identifier."]
    #[serde(
        rename = "PlaylistItemId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub playlist_item_id: ::std::option::Option<::uuid::Uuid>,
}
#[doc = "`ProfileCondition`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ProfileCondition {
    #[serde(
        rename = "Condition",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub condition: ::std::option::Option<ProfileConditionType>,
    #[serde(
        rename = "IsRequired",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_required: ::std::option::Option<bool>,
    #[serde(
        rename = "Property",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub property: ::std::option::Option<ProfileConditionValue>,
    #[serde(
        rename = "Value",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub value: ::std::option::Option<::std::string::String>,
}
#[doc = "`ProfileConditionType`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum ProfileConditionType {
    Equals,
    NotEquals,
    LessThanEqual,
    GreaterThanEqual,
    EqualsAny,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for ProfileConditionType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Equals => f.write_str("Equals"),
            Self::NotEquals => f.write_str("NotEquals"),
            Self::LessThanEqual => f.write_str("LessThanEqual"),
            Self::GreaterThanEqual => f.write_str("GreaterThanEqual"),
            Self::EqualsAny => f.write_str("EqualsAny"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "`ProfileConditionValue`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum ProfileConditionValue {
    AudioChannels,
    AudioBitrate,
    AudioProfile,
    Width,
    Height,
    Has64BitOffsets,
    PacketLength,
    VideoBitDepth,
    VideoBitrate,
    VideoFramerate,
    VideoLevel,
    VideoProfile,
    VideoTimestamp,
    IsAnamorphic,
    RefFrames,
    NumAudioStreams,
    NumVideoStreams,
    IsSecondaryAudio,
    VideoCodecTag,
    IsAvc,
    IsInterlaced,
    AudioSampleRate,
    AudioBitDepth,
    VideoRangeType,
    NumStreams,
    VideoRotation,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for ProfileConditionValue {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::AudioChannels => f.write_str("AudioChannels"),
            Self::AudioBitrate => f.write_str("AudioBitrate"),
            Self::AudioProfile => f.write_str("AudioProfile"),
            Self::Width => f.write_str("Width"),
            Self::Height => f.write_str("Height"),
            Self::Has64BitOffsets => f.write_str("Has64BitOffsets"),
            Self::PacketLength => f.write_str("PacketLength"),
            Self::VideoBitDepth => f.write_str("VideoBitDepth"),
            Self::VideoBitrate => f.write_str("VideoBitrate"),
            Self::VideoFramerate => f.write_str("VideoFramerate"),
            Self::VideoLevel => f.write_str("VideoLevel"),
            Self::VideoProfile => f.write_str("VideoProfile"),
            Self::VideoTimestamp => f.write_str("VideoTimestamp"),
            Self::IsAnamorphic => f.write_str("IsAnamorphic"),
            Self::RefFrames => f.write_str("RefFrames"),
            Self::NumAudioStreams => f.write_str("NumAudioStreams"),
            Self::NumVideoStreams => f.write_str("NumVideoStreams"),
            Self::IsSecondaryAudio => f.write_str("IsSecondaryAudio"),
            Self::VideoCodecTag => f.write_str("VideoCodecTag"),
            Self::IsAvc => f.write_str("IsAvc"),
            Self::IsInterlaced => f.write_str("IsInterlaced"),
            Self::AudioSampleRate => f.write_str("AudioSampleRate"),
            Self::AudioBitDepth => f.write_str("AudioBitDepth"),
            Self::VideoRangeType => f.write_str("VideoRangeType"),
            Self::NumStreams => f.write_str("NumStreams"),
            Self::VideoRotation => f.write_str("VideoRotation"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "`ProgramAudio`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum ProgramAudio {
    Mono,
    Stereo,
    Dolby,
    DolbyDigital,
    Thx,
    Atmos,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for ProgramAudio {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Mono => f.write_str("Mono"),
            Self::Stereo => f.write_str("Stereo"),
            Self::Dolby => f.write_str("Dolby"),
            Self::DolbyDigital => f.write_str("DolbyDigital"),
            Self::Thx => f.write_str("Thx"),
            Self::Atmos => f.write_str("Atmos"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "An item in a play queue."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct QueueItem {
    #[doc = "Gets or sets the item id."]
    #[serde(
        rename = "Id",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub id: ::std::option::Option<::uuid::Uuid>,
    #[doc = "Gets or sets the playlist item id."]
    #[serde(
        rename = "PlaylistItemId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub playlist_item_id: ::std::option::Option<::std::string::String>,
}
#[doc = "Class QueueRequestDto."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct QueueRequestDto {
    #[doc = "Gets or sets the items to enqueue."]
    #[serde(
        rename = "ItemIds",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub item_ids: ::std::vec::Vec<::uuid::Uuid>,
    #[serde(
        rename = "Mode",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub mode: ::std::option::Option<GroupQueueMode>,
}
#[doc = "The quick connect request body."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct QuickConnectDto {
    #[doc = "Gets or sets the quick connect secret."]
    #[serde(rename = "Secret")]
    pub secret: QuickConnectDtoSecret,
}
#[doc = "Gets or sets the quick connect secret."]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct QuickConnectDtoSecret(::std::string::String);
impl ::std::ops::Deref for QuickConnectDtoSecret {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<QuickConnectDtoSecret> for ::std::string::String {
    fn from(value: QuickConnectDtoSecret) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for QuickConnectDtoSecret {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for QuickConnectDtoSecret {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for QuickConnectDtoSecret {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for QuickConnectDtoSecret {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for QuickConnectDtoSecret {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "Stores the state of an quick connect request."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct QuickConnectResult {
    #[doc = "Gets the requesting app name."]
    #[serde(
        rename = "AppName",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub app_name: ::std::option::Option<::std::string::String>,
    #[doc = "Gets the requesting app version."]
    #[serde(
        rename = "AppVersion",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub app_version: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets a value indicating whether this request is authorized."]
    #[serde(
        rename = "Authenticated",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub authenticated: ::std::option::Option<bool>,
    #[doc = "Gets the user facing code used so the user can quickly differentiate this request from others."]
    #[serde(
        rename = "Code",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub code: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the DateTime that this request was created."]
    #[serde(
        rename = "DateAdded",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub date_added: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    #[doc = "Gets the requesting device id."]
    #[serde(
        rename = "DeviceId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub device_id: ::std::option::Option<::std::string::String>,
    #[doc = "Gets the requesting device name."]
    #[serde(
        rename = "DeviceName",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub device_name: ::std::option::Option<::std::string::String>,
    #[doc = "Gets the secret value used to uniquely identify this request. Can be used to retrieve authentication information."]
    #[serde(
        rename = "Secret",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub secret: ::std::option::Option<::std::string::String>,
}
#[doc = "Class ReadyRequest."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ReadyRequestDto {
    #[doc = "Gets or sets a value indicating whether the client playback is unpaused."]
    #[serde(
        rename = "IsPlaying",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_playing: ::std::option::Option<bool>,
    #[doc = "Gets or sets the playlist item identifier of the playing item."]
    #[serde(
        rename = "PlaylistItemId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub playlist_item_id: ::std::option::Option<::uuid::Uuid>,
    #[doc = "Gets or sets the position ticks."]
    #[serde(
        rename = "PositionTicks",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub position_ticks: ::std::option::Option<i64>,
    #[doc = "Gets or sets when the request has been made by the client."]
    #[serde(
        rename = "When",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub when: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
}
#[doc = "The repeat mode of a play queue."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum RepeatMode {
    RepeatNone,
    RepeatAll,
    RepeatOne,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for RepeatMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::RepeatNone => f.write_str("RepeatNone"),
            Self::RepeatAll => f.write_str("RepeatAll"),
            Self::RepeatOne => f.write_str("RepeatOne"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "Class SeekRequestDto."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct SeekRequestDto {
    #[doc = "Gets or sets the position ticks."]
    #[serde(
        rename = "PositionTicks",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub position_ticks: ::std::option::Option<i64>,
}
#[doc = "Class SendCommand."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct SendCommand {
    #[serde(
        rename = "Command",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub command: ::std::option::Option<SendCommandType>,
    #[doc = "Gets the UTC time when this command has been emitted."]
    #[serde(
        rename = "EmittedAt",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub emitted_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    #[doc = "Gets the group identifier."]
    #[serde(
        rename = "GroupId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub group_id: ::std::option::Option<::uuid::Uuid>,
    #[doc = "Gets the playlist identifier of the playing item."]
    #[serde(
        rename = "PlaylistItemId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub playlist_item_id: ::std::option::Option<::uuid::Uuid>,
    #[doc = "Gets the position ticks."]
    #[serde(
        rename = "PositionTicks",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub position_ticks: ::std::option::Option<i64>,
    #[doc = "Gets or sets the UTC time when to execute the command."]
    #[serde(
        rename = "When",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub when: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
}
#[doc = "Enum SendCommandType."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum SendCommandType {
    Unpause,
    Pause,
    Stop,
    Seek,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for SendCommandType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Unpause => f.write_str("Unpause"),
            Self::Pause => f.write_str("Pause"),
            Self::Stop => f.write_str("Stop"),
            Self::Seek => f.write_str("Seek"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "Session info DTO."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct SessionInfoDto {
    #[doc = "Gets or sets the additional users."]
    #[serde(
        rename = "AdditionalUsers",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub additional_users: ::std::vec::Vec<SessionUserInfo>,
    #[doc = "Gets or sets the application version."]
    #[serde(
        rename = "ApplicationVersion",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub application_version: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the client capabilities."]
    #[serde(
        rename = "Capabilities",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub capabilities: ::std::option::Option<ClientCapabilitiesDto>,
    #[doc = "Gets or sets the type of the client."]
    #[serde(
        rename = "Client",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub client: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the device id."]
    #[serde(
        rename = "DeviceId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub device_id: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the name of the device."]
    #[serde(
        rename = "DeviceName",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub device_name: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the type of the device."]
    #[serde(
        rename = "DeviceType",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub device_type: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets a value indicating whether this session has a custom device name."]
    #[serde(
        rename = "HasCustomDeviceName",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub has_custom_device_name: ::std::option::Option<bool>,
    #[doc = "Gets or sets the id."]
    #[serde(
        rename = "Id",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub id: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets a value indicating whether this session is active."]
    #[serde(
        rename = "IsActive",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_active: ::std::option::Option<bool>,
    #[doc = "Gets or sets the last activity date."]
    #[serde(
        rename = "LastActivityDate",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub last_activity_date: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    #[doc = "Gets or sets the last paused date."]
    #[serde(
        rename = "LastPausedDate",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub last_paused_date: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    #[doc = "Gets or sets the last playback check in."]
    #[serde(
        rename = "LastPlaybackCheckIn",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub last_playback_check_in: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    #[doc = "Gets or sets the now playing item."]
    #[serde(
        rename = "NowPlayingItem",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub now_playing_item: ::std::option::Option<BaseItemDto>,
    #[doc = "Gets or sets the now playing queue."]
    #[serde(
        rename = "NowPlayingQueue",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub now_playing_queue: ::std::vec::Vec<QueueItem>,
    #[doc = "Gets or sets the now viewing item."]
    #[serde(
        rename = "NowViewingItem",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub now_viewing_item: ::std::option::Option<BaseItemDto>,
    #[doc = "Gets or sets the play state."]
    #[serde(
        rename = "PlayState",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub play_state: ::std::option::Option<PlayerStateInfo>,
    #[doc = "Gets or sets the playable media types."]
    #[serde(
        rename = "PlayableMediaTypes",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub playable_media_types: ::std::vec::Vec<MediaType>,
    #[doc = "Gets or sets the playlist item id."]
    #[serde(
        rename = "PlaylistItemId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub playlist_item_id: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the remote end point."]
    #[serde(
        rename = "RemoteEndPoint",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub remote_end_point: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the server id."]
    #[serde(
        rename = "ServerId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub server_id: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the supported commands."]
    #[serde(
        rename = "SupportedCommands",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub supported_commands: ::std::vec::Vec<GeneralCommandType>,
    #[doc = "Gets or sets a value indicating whether the session supports media control."]
    #[serde(
        rename = "SupportsMediaControl",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub supports_media_control: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether the session supports remote control."]
    #[serde(
        rename = "SupportsRemoteControl",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub supports_remote_control: ::std::option::Option<bool>,
    #[doc = "Gets or sets the transcoding info."]
    #[serde(
        rename = "TranscodingInfo",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub transcoding_info: ::std::option::Option<TranscodingInfo>,
    #[doc = "Gets or sets the user id."]
    #[serde(
        rename = "UserId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub user_id: ::std::option::Option<::uuid::Uuid>,
    #[doc = "Gets or sets the username."]
    #[serde(
        rename = "UserName",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub user_name: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the user primary image tag."]
    #[serde(
        rename = "UserPrimaryImageTag",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub user_primary_image_tag: ::std::option::Option<::std::string::String>,
}
#[doc = "Class SessionUserInfo."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct SessionUserInfo {
    #[doc = "Gets or sets the user identifier."]
    #[serde(
        rename = "UserId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub user_id: ::std::option::Option<::uuid::Uuid>,
    #[doc = "Gets or sets the name of the user."]
    #[serde(
        rename = "UserName",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub user_name: ::std::option::Option<::std::string::String>,
}
#[doc = "Delivery method to use during playback of a specific subtitle format."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum SubtitleDeliveryMethod {
    Encode,
    Embed,
    External,
    Hls,
    Drop,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for SubtitleDeliveryMethod {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Encode => f.write_str("Encode"),
            Self::Embed => f.write_str("Embed"),
            Self::External => f.write_str("External"),
            Self::Hls => f.write_str("Hls"),
            Self::Drop => f.write_str("Drop"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "An enum representing a subtitle playback mode."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum SubtitlePlaybackMode {
    Default,
    Always,
    OnlyForced,
    None,
    Smart,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for SubtitlePlaybackMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Default => f.write_str("Default"),
            Self::Always => f.write_str("Always"),
            Self::OnlyForced => f.write_str("OnlyForced"),
            Self::None => f.write_str("None"),
            Self::Smart => f.write_str("Smart"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "A class for subtitle profile information."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct SubtitleProfile {
    #[doc = "Gets or sets the container."]
    #[serde(
        rename = "Container",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub container: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the DIDL mode."]
    #[serde(
        rename = "DidlMode",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub didl_mode: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the format."]
    #[serde(
        rename = "Format",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub format: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the language."]
    #[serde(
        rename = "Language",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub language: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Method",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub method: ::std::option::Option<SubtitleDeliveryMethod>,
}
#[doc = "Class QueueItem."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct SyncPlayQueueItem {
    #[doc = "Gets the item identifier."]
    #[serde(
        rename = "ItemId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub item_id: ::std::option::Option<::uuid::Uuid>,
    #[doc = "Gets the playlist identifier of the item."]
    #[serde(
        rename = "PlaylistItemId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub playlist_item_id: ::std::option::Option<::uuid::Uuid>,
}
#[doc = "Enum SyncPlayUserAccessType."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum SyncPlayUserAccessType {
    CreateAndJoinGroups,
    JoinGroups,
    None,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for SyncPlayUserAccessType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::CreateAndJoinGroups => f.write_str("CreateAndJoinGroups"),
            Self::JoinGroups => f.write_str("JoinGroups"),
            Self::None => f.write_str("None"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "`TranscodeReason`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum TranscodeReason {
    ContainerNotSupported,
    VideoCodecNotSupported,
    AudioCodecNotSupported,
    SubtitleCodecNotSupported,
    AudioIsExternal,
    SecondaryAudioNotSupported,
    VideoProfileNotSupported,
    VideoLevelNotSupported,
    VideoResolutionNotSupported,
    VideoBitDepthNotSupported,
    VideoFramerateNotSupported,
    RefFramesNotSupported,
    AnamorphicVideoNotSupported,
    InterlacedVideoNotSupported,
    AudioChannelsNotSupported,
    AudioProfileNotSupported,
    AudioSampleRateNotSupported,
    AudioBitDepthNotSupported,
    ContainerBitrateExceedsLimit,
    VideoBitrateNotSupported,
    AudioBitrateNotSupported,
    UnknownVideoStreamInfo,
    UnknownAudioStreamInfo,
    DirectPlayError,
    VideoRangeTypeNotSupported,
    VideoCodecTagNotSupported,
    StreamCountExceedsLimit,
    VideoRotationNotSupported,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for TranscodeReason {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::ContainerNotSupported => f.write_str("ContainerNotSupported"),
            Self::VideoCodecNotSupported => f.write_str("VideoCodecNotSupported"),
            Self::AudioCodecNotSupported => f.write_str("AudioCodecNotSupported"),
            Self::SubtitleCodecNotSupported => f.write_str("SubtitleCodecNotSupported"),
            Self::AudioIsExternal => f.write_str("AudioIsExternal"),
            Self::SecondaryAudioNotSupported => f.write_str("SecondaryAudioNotSupported"),
            Self::VideoProfileNotSupported => f.write_str("VideoProfileNotSupported"),
            Self::VideoLevelNotSupported => f.write_str("VideoLevelNotSupported"),
            Self::VideoResolutionNotSupported => f.write_str("VideoResolutionNotSupported"),
            Self::VideoBitDepthNotSupported => f.write_str("VideoBitDepthNotSupported"),
            Self::VideoFramerateNotSupported => f.write_str("VideoFramerateNotSupported"),
            Self::RefFramesNotSupported => f.write_str("RefFramesNotSupported"),
            Self::AnamorphicVideoNotSupported => f.write_str("AnamorphicVideoNotSupported"),
            Self::InterlacedVideoNotSupported => f.write_str("InterlacedVideoNotSupported"),
            Self::AudioChannelsNotSupported => f.write_str("AudioChannelsNotSupported"),
            Self::AudioProfileNotSupported => f.write_str("AudioProfileNotSupported"),
            Self::AudioSampleRateNotSupported => f.write_str("AudioSampleRateNotSupported"),
            Self::AudioBitDepthNotSupported => f.write_str("AudioBitDepthNotSupported"),
            Self::ContainerBitrateExceedsLimit => f.write_str("ContainerBitrateExceedsLimit"),
            Self::VideoBitrateNotSupported => f.write_str("VideoBitrateNotSupported"),
            Self::AudioBitrateNotSupported => f.write_str("AudioBitrateNotSupported"),
            Self::UnknownVideoStreamInfo => f.write_str("UnknownVideoStreamInfo"),
            Self::UnknownAudioStreamInfo => f.write_str("UnknownAudioStreamInfo"),
            Self::DirectPlayError => f.write_str("DirectPlayError"),
            Self::VideoRangeTypeNotSupported => f.write_str("VideoRangeTypeNotSupported"),
            Self::VideoCodecTagNotSupported => f.write_str("VideoCodecTagNotSupported"),
            Self::StreamCountExceedsLimit => f.write_str("StreamCountExceedsLimit"),
            Self::VideoRotationNotSupported => f.write_str("VideoRotationNotSupported"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "The transcode seek info."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum TranscodeSeekInfo {
    Auto,
    Bytes,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for TranscodeSeekInfo {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Auto => f.write_str("Auto"),
            Self::Bytes => f.write_str("Bytes"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "Class holding information on a running transcode."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct TranscodingInfo {
    #[doc = "Gets or sets the audio channels."]
    #[serde(
        rename = "AudioChannels",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub audio_channels: ::std::option::Option<i32>,
    #[doc = "Gets or sets the thread count used for encoding."]
    #[serde(
        rename = "AudioCodec",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub audio_codec: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the bitrate."]
    #[serde(
        rename = "Bitrate",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub bitrate: ::std::option::Option<i32>,
    #[doc = "Gets or sets the completion percentage."]
    #[serde(
        rename = "CompletionPercentage",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub completion_percentage: ::std::option::Option<f64>,
    #[doc = "Gets or sets the thread count used for encoding."]
    #[serde(
        rename = "Container",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub container: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the framerate."]
    #[serde(
        rename = "Framerate",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub framerate: ::std::option::Option<f32>,
    #[serde(
        rename = "HardwareAccelerationType",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub hardware_acceleration_type: ::std::option::Option<HardwareAccelerationType>,
    #[doc = "Gets or sets the video height."]
    #[serde(
        rename = "Height",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub height: ::std::option::Option<i32>,
    #[doc = "Gets or sets a value indicating whether the audio is passed through."]
    #[serde(
        rename = "IsAudioDirect",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_audio_direct: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether the video is passed through."]
    #[serde(
        rename = "IsVideoDirect",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_video_direct: ::std::option::Option<bool>,
    #[doc = "Gets or sets the transcode reasons."]
    #[serde(
        rename = "TranscodeReasons",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub transcode_reasons: ::std::vec::Vec<TranscodeReason>,
    #[doc = "Gets or sets the thread count used for encoding."]
    #[serde(
        rename = "VideoCodec",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub video_codec: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the video width."]
    #[serde(
        rename = "Width",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub width: ::std::option::Option<i32>,
}
#[doc = "A class for transcoding profile information.\nNote for client developers: Conditions defined in MediaBrowser.Model.Dlna.CodecProfile has higher priority and can override values defined here."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct TranscodingProfile {
    #[doc = "Gets or sets the audio codec."]
    #[serde(
        rename = "AudioCodec",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub audio_codec: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets a value indicating whether breaking the video stream on non-keyframes is supported."]
    #[serde(rename = "BreakOnNonKeyFrames", default)]
    pub break_on_non_key_frames: bool,
    #[doc = "Gets or sets the profile conditions."]
    #[serde(
        rename = "Conditions",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub conditions: ::std::vec::Vec<ProfileCondition>,
    #[doc = "Gets or sets the container."]
    #[serde(
        rename = "Container",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub container: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Context",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub context: ::std::option::Option<EncodingContext>,
    #[doc = "Gets or sets a value indicating whether timestamps should be copied."]
    #[serde(rename = "CopyTimestamps", default)]
    pub copy_timestamps: bool,
    #[doc = "Gets or sets a value indicating whether variable bitrate encoding is supported."]
    #[serde(
        rename = "EnableAudioVbrEncoding",
        default = "defaults::default_bool::<true>"
    )]
    pub enable_audio_vbr_encoding: bool,
    #[doc = "Gets or sets a value indicating whether M2TS mode is enabled."]
    #[serde(rename = "EnableMpegtsM2TsMode", default)]
    pub enable_mpegts_m2_ts_mode: bool,
    #[doc = "Gets or sets a value indicating whether subtitles are allowed in the manifest."]
    #[serde(rename = "EnableSubtitlesInManifest", default)]
    pub enable_subtitles_in_manifest: bool,
    #[doc = "Gets or sets a value indicating whether the content length should be estimated."]
    #[serde(rename = "EstimateContentLength", default)]
    pub estimate_content_length: bool,
    #[doc = "Gets or sets the maximum audio channels."]
    #[serde(
        rename = "MaxAudioChannels",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub max_audio_channels: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the minimum amount of segments."]
    #[serde(rename = "MinSegments", default)]
    pub min_segments: i32,
    #[serde(
        rename = "Protocol",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub protocol: ::std::option::Option<MediaStreamProtocol>,
    #[doc = "Gets or sets the segment length."]
    #[serde(rename = "SegmentLength", default)]
    pub segment_length: i32,
    #[serde(
        rename = "TranscodeSeekInfo",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub transcode_seek_info: ::std::option::Option<TranscodeSeekInfo>,
    #[serde(
        rename = "Type",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub type_: ::std::option::Option<DlnaProfileType>,
    #[doc = "Gets or sets the video codec."]
    #[serde(
        rename = "VideoCodec",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub video_codec: ::std::option::Option<::std::string::String>,
}
impl ::std::default::Default for TranscodingProfile {
    fn default() -> Self {
        Self {
            audio_codec: Default::default(),
            break_on_non_key_frames: Default::default(),
            conditions: Default::default(),
            container: Default::default(),
            context: Default::default(),
            copy_timestamps: Default::default(),
            enable_audio_vbr_encoding: defaults::default_bool::<true>(),
            enable_mpegts_m2_ts_mode: Default::default(),
            enable_subtitles_in_manifest: Default::default(),
            estimate_content_length: Default::default(),
            max_audio_channels: Default::default(),
            min_segments: Default::default(),
            protocol: Default::default(),
            segment_length: Default::default(),
            transcode_seek_info: Default::default(),
            type_: Default::default(),
            video_codec: Default::default(),
        }
    }
}
#[doc = "The type of timestamps used in a transport stream."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum TransportStreamTimestamp {
    None,
    Zero,
    Valid,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for TransportStreamTimestamp {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::None => f.write_str("None"),
            Self::Zero => f.write_str("Zero"),
            Self::Valid => f.write_str("Valid"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "The trickplay api model."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct TrickplayInfoDto {
    #[doc = "Gets the peak bandwidth usage in bits per second."]
    #[serde(
        rename = "Bandwidth",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub bandwidth: ::std::option::Option<i32>,
    #[doc = "Gets the height of an individual thumbnail."]
    #[serde(
        rename = "Height",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub height: ::std::option::Option<i32>,
    #[doc = "Gets the interval in milliseconds between each trickplay thumbnail."]
    #[serde(
        rename = "Interval",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub interval: ::std::option::Option<i32>,
    #[doc = "Gets the total amount of non-black thumbnails."]
    #[serde(
        rename = "ThumbnailCount",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub thumbnail_count: ::std::option::Option<i32>,
    #[doc = "Gets the amount of thumbnails per column."]
    #[serde(
        rename = "TileHeight",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub tile_height: ::std::option::Option<i32>,
    #[doc = "Gets the amount of thumbnails per row."]
    #[serde(
        rename = "TileWidth",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub tile_width: ::std::option::Option<i32>,
    #[doc = "Gets the width of an individual thumbnail."]
    #[serde(
        rename = "Width",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub width: ::std::option::Option<i32>,
}
#[doc = "An enum representing an unrated item."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum UnratedItem {
    Movie,
    Trailer,
    Series,
    Music,
    Book,
    LiveTvChannel,
    LiveTvProgram,
    ChannelContent,
    Other,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for UnratedItem {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Movie => f.write_str("Movie"),
            Self::Trailer => f.write_str("Trailer"),
            Self::Series => f.write_str("Series"),
            Self::Music => f.write_str("Music"),
            Self::Book => f.write_str("Book"),
            Self::LiveTvChannel => f.write_str("LiveTvChannel"),
            Self::LiveTvProgram => f.write_str("LiveTvProgram"),
            Self::ChannelContent => f.write_str("ChannelContent"),
            Self::Other => f.write_str("Other"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "Class UserConfiguration."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct UserConfiguration {
    #[doc = "Gets or sets the audio language preference."]
    #[serde(
        rename = "AudioLanguagePreference",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub audio_language_preference: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the id of the selected cast receiver."]
    #[serde(
        rename = "CastReceiverId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cast_receiver_id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "DisplayCollectionsView",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub display_collections_view: ::std::option::Option<bool>,
    #[serde(
        rename = "DisplayMissingEpisodes",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub display_missing_episodes: ::std::option::Option<bool>,
    #[serde(
        rename = "EnableLocalPassword",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub enable_local_password: ::std::option::Option<bool>,
    #[serde(
        rename = "EnableNextEpisodeAutoPlay",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub enable_next_episode_auto_play: ::std::option::Option<bool>,
    #[serde(
        rename = "GroupedFolders",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub grouped_folders: ::std::vec::Vec<::uuid::Uuid>,
    #[serde(
        rename = "HidePlayedInLatest",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub hide_played_in_latest: ::std::option::Option<bool>,
    #[serde(
        rename = "LatestItemsExcludes",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub latest_items_excludes: ::std::vec::Vec<::uuid::Uuid>,
    #[serde(
        rename = "MyMediaExcludes",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub my_media_excludes: ::std::vec::Vec<::uuid::Uuid>,
    #[serde(
        rename = "OrderedViews",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub ordered_views: ::std::vec::Vec<::uuid::Uuid>,
    #[doc = "Gets or sets a value indicating whether [play default audio track]."]
    #[serde(
        rename = "PlayDefaultAudioTrack",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub play_default_audio_track: ::std::option::Option<bool>,
    #[serde(
        rename = "RememberAudioSelections",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub remember_audio_selections: ::std::option::Option<bool>,
    #[serde(
        rename = "RememberSubtitleSelections",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub remember_subtitle_selections: ::std::option::Option<bool>,
    #[doc = "Gets or sets the subtitle language preference."]
    #[serde(
        rename = "SubtitleLanguagePreference",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub subtitle_language_preference: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "SubtitleMode",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub subtitle_mode: ::std::option::Option<SubtitlePlaybackMode>,
}
#[doc = "Class UserDataChangeInfo."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct UserDataChangeInfo {
    #[doc = "Gets or sets the user data list."]
    #[serde(
        rename = "UserDataList",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub user_data_list: ::std::vec::Vec<UserItemDataDto>,
    #[doc = "Gets or sets the user id."]
    #[serde(
        rename = "UserId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub user_id: ::std::option::Option<::uuid::Uuid>,
}
#[doc = "Class UserDto."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct UserDto {
    #[doc = "Gets or sets the configuration."]
    #[serde(
        rename = "Configuration",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub configuration: ::std::option::Option<UserConfiguration>,
    #[doc = "Gets or sets whether async login is enabled or not."]
    #[serde(
        rename = "EnableAutoLogin",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub enable_auto_login: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether this instance has configured easy password."]
    #[serde(
        rename = "HasConfiguredEasyPassword",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub has_configured_easy_password: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether this instance has configured password."]
    #[serde(
        rename = "HasConfiguredPassword",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub has_configured_password: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether this instance has password."]
    #[serde(
        rename = "HasPassword",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub has_password: ::std::option::Option<bool>,
    #[doc = "Gets or sets the id."]
    #[serde(
        rename = "Id",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub id: ::std::option::Option<::uuid::Uuid>,
    #[doc = "Gets or sets the last activity date."]
    #[serde(
        rename = "LastActivityDate",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub last_activity_date: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    #[doc = "Gets or sets the last login date."]
    #[serde(
        rename = "LastLoginDate",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub last_login_date: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    #[doc = "Gets or sets the name."]
    #[serde(
        rename = "Name",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the policy."]
    #[serde(
        rename = "Policy",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub policy: ::std::option::Option<UserPolicy>,
    #[doc = "Gets or sets the primary image aspect ratio."]
    #[serde(
        rename = "PrimaryImageAspectRatio",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub primary_image_aspect_ratio: ::std::option::Option<f64>,
    #[doc = "Gets or sets the primary image tag."]
    #[serde(
        rename = "PrimaryImageTag",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub primary_image_tag: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the server identifier."]
    #[serde(
        rename = "ServerId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub server_id: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the name of the server.\nThis is not used by the server and is for client-side usage only."]
    #[serde(
        rename = "ServerName",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub server_name: ::std::option::Option<::std::string::String>,
}
#[doc = "Class UserItemDataDto."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct UserItemDataDto {
    #[doc = "Gets or sets a value indicating whether this instance is favorite."]
    #[serde(
        rename = "IsFavorite",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_favorite: ::std::option::Option<bool>,
    #[doc = "Gets or sets the item identifier."]
    #[serde(
        rename = "ItemId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub item_id: ::std::option::Option<::uuid::Uuid>,
    #[doc = "Gets or sets the key."]
    #[serde(
        rename = "Key",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub key: ::std::option::Option<::std::string::String>,
    #[doc = "Gets or sets the last played date."]
    #[serde(
        rename = "LastPlayedDate",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub last_played_date: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    #[doc = "Gets or sets a value indicating whether this MediaBrowser.Model.Dto.UserItemDataDto is likes."]
    #[serde(
        rename = "Likes",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub likes: ::std::option::Option<bool>,
    #[doc = "Gets or sets the play count."]
    #[serde(
        rename = "PlayCount",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub play_count: ::std::option::Option<i32>,
    #[doc = "Gets or sets the playback position ticks."]
    #[serde(
        rename = "PlaybackPositionTicks",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub playback_position_ticks: ::std::option::Option<i64>,
    #[doc = "Gets or sets a value indicating whether this MediaBrowser.Model.Dto.UserItemDataDto is played."]
    #[serde(
        rename = "Played",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub played: ::std::option::Option<bool>,
    #[doc = "Gets or sets the played percentage."]
    #[serde(
        rename = "PlayedPercentage",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub played_percentage: ::std::option::Option<f64>,
    #[doc = "Gets or sets the rating."]
    #[serde(
        rename = "Rating",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub rating: ::std::option::Option<f64>,
    #[doc = "Gets or sets the unplayed item count."]
    #[serde(
        rename = "UnplayedItemCount",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub unplayed_item_count: ::std::option::Option<i32>,
}
#[doc = "`UserPolicy`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct UserPolicy {
    #[serde(
        rename = "AccessSchedules",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub access_schedules: ::std::vec::Vec<AccessSchedule>,
    #[serde(
        rename = "AllowedTags",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub allowed_tags: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "AuthenticationProviderId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub authentication_provider_id: ::std::option::Option<UserPolicyAuthenticationProviderId>,
    #[serde(
        rename = "BlockUnratedItems",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub block_unrated_items: ::std::vec::Vec<UnratedItem>,
    #[serde(
        rename = "BlockedChannels",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub blocked_channels: ::std::vec::Vec<::uuid::Uuid>,
    #[serde(
        rename = "BlockedMediaFolders",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub blocked_media_folders: ::std::vec::Vec<::uuid::Uuid>,
    #[serde(
        rename = "BlockedTags",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub blocked_tags: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "EnableAllChannels",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub enable_all_channels: ::std::option::Option<bool>,
    #[serde(
        rename = "EnableAllDevices",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub enable_all_devices: ::std::option::Option<bool>,
    #[serde(
        rename = "EnableAllFolders",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub enable_all_folders: ::std::option::Option<bool>,
    #[serde(
        rename = "EnableAudioPlaybackTranscoding",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub enable_audio_playback_transcoding: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether this instance can manage collections."]
    #[serde(rename = "EnableCollectionManagement", default)]
    pub enable_collection_management: bool,
    #[serde(
        rename = "EnableContentDeletion",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub enable_content_deletion: ::std::option::Option<bool>,
    #[serde(
        rename = "EnableContentDeletionFromFolders",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub enable_content_deletion_from_folders: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "EnableContentDownloading",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub enable_content_downloading: ::std::option::Option<bool>,
    #[serde(
        rename = "EnableLiveTvAccess",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub enable_live_tv_access: ::std::option::Option<bool>,
    #[serde(
        rename = "EnableLiveTvManagement",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub enable_live_tv_management: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether this user can manage lyrics."]
    #[serde(rename = "EnableLyricManagement", default)]
    pub enable_lyric_management: bool,
    #[serde(
        rename = "EnableMediaConversion",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub enable_media_conversion: ::std::option::Option<bool>,
    #[serde(
        rename = "EnableMediaPlayback",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub enable_media_playback: ::std::option::Option<bool>,
    #[serde(
        rename = "EnablePlaybackRemuxing",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub enable_playback_remuxing: ::std::option::Option<bool>,
    #[serde(
        rename = "EnablePublicSharing",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub enable_public_sharing: ::std::option::Option<bool>,
    #[serde(
        rename = "EnableRemoteAccess",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub enable_remote_access: ::std::option::Option<bool>,
    #[serde(
        rename = "EnableRemoteControlOfOtherUsers",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub enable_remote_control_of_other_users: ::std::option::Option<bool>,
    #[serde(
        rename = "EnableSharedDeviceControl",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub enable_shared_device_control: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether this instance can manage subtitles."]
    #[serde(rename = "EnableSubtitleManagement", default)]
    pub enable_subtitle_management: bool,
    #[doc = "Gets or sets a value indicating whether [enable synchronize]."]
    #[serde(
        rename = "EnableSyncTranscoding",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub enable_sync_transcoding: ::std::option::Option<bool>,
    #[serde(
        rename = "EnableUserPreferenceAccess",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub enable_user_preference_access: ::std::option::Option<bool>,
    #[serde(
        rename = "EnableVideoPlaybackTranscoding",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub enable_video_playback_transcoding: ::std::option::Option<bool>,
    #[serde(
        rename = "EnabledChannels",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub enabled_channels: ::std::vec::Vec<::uuid::Uuid>,
    #[serde(
        rename = "EnabledDevices",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub enabled_devices: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "EnabledFolders",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub enabled_folders: ::std::vec::Vec<::uuid::Uuid>,
    #[serde(
        rename = "ForceRemoteSourceTranscoding",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub force_remote_source_transcoding: ::std::option::Option<bool>,
    #[serde(
        rename = "InvalidLoginAttemptCount",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub invalid_login_attempt_count: ::std::option::Option<i32>,
    #[doc = "Gets or sets a value indicating whether this instance is administrator."]
    #[serde(
        rename = "IsAdministrator",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_administrator: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether this instance is disabled."]
    #[serde(
        rename = "IsDisabled",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_disabled: ::std::option::Option<bool>,
    #[doc = "Gets or sets a value indicating whether this instance is hidden."]
    #[serde(
        rename = "IsHidden",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_hidden: ::std::option::Option<bool>,
    #[serde(
        rename = "LoginAttemptsBeforeLockout",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub login_attempts_before_lockout: ::std::option::Option<i32>,
    #[serde(
        rename = "MaxActiveSessions",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub max_active_sessions: ::std::option::Option<i32>,
    #[doc = "Gets or sets the max parental rating."]
    #[serde(
        rename = "MaxParentalRating",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub max_parental_rating: ::std::option::Option<i32>,
    #[serde(
        rename = "MaxParentalSubRating",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub max_parental_sub_rating: ::std::option::Option<i32>,
    #[serde(
        rename = "PasswordResetProviderId",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub password_reset_provider_id: ::std::option::Option<UserPolicyPasswordResetProviderId>,
    #[serde(
        rename = "RemoteClientBitrateLimit",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub remote_client_bitrate_limit: ::std::option::Option<i32>,
    #[serde(
        rename = "SyncPlayAccess",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub sync_play_access: ::std::option::Option<SyncPlayUserAccessType>,
}
#[doc = "`UserPolicyAuthenticationProviderId`"]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct UserPolicyAuthenticationProviderId(::std::string::String);
impl ::std::ops::Deref for UserPolicyAuthenticationProviderId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<UserPolicyAuthenticationProviderId> for ::std::string::String {
    fn from(value: UserPolicyAuthenticationProviderId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for UserPolicyAuthenticationProviderId {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for UserPolicyAuthenticationProviderId {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for UserPolicyAuthenticationProviderId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for UserPolicyAuthenticationProviderId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for UserPolicyAuthenticationProviderId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "`UserPolicyPasswordResetProviderId`"]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct UserPolicyPasswordResetProviderId(::std::string::String);
impl ::std::ops::Deref for UserPolicyPasswordResetProviderId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<UserPolicyPasswordResetProviderId> for ::std::string::String {
    fn from(value: UserPolicyPasswordResetProviderId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for UserPolicyPasswordResetProviderId {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for UserPolicyPasswordResetProviderId {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for UserPolicyPasswordResetProviderId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for UserPolicyPasswordResetProviderId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for UserPolicyPasswordResetProviderId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "Class UtcTimeResponse."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct UtcTimeResponse {
    #[doc = "Gets the UTC time when request has been received."]
    #[serde(
        rename = "RequestReceptionTime",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub request_reception_time: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    #[doc = "Gets the UTC time when response has been sent."]
    #[serde(
        rename = "ResponseTransmissionTime",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub response_transmission_time:
        ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
}
#[doc = "`Video3DFormat`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum Video3DFormat {
    HalfSideBySide,
    FullSideBySide,
    FullTopAndBottom,
    HalfTopAndBottom,
    #[serde(rename = "MVC")]
    Mvc,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for Video3DFormat {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::HalfSideBySide => f.write_str("HalfSideBySide"),
            Self::FullSideBySide => f.write_str("FullSideBySide"),
            Self::FullTopAndBottom => f.write_str("FullTopAndBottom"),
            Self::HalfTopAndBottom => f.write_str("HalfTopAndBottom"),
            Self::Mvc => f.write_str("MVC"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "An enum representing video ranges."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum VideoRange {
    Unknown,
    #[serde(rename = "SDR")]
    Sdr,
    #[serde(rename = "HDR")]
    Hdr,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for VideoRange {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Unknown => f.write_str("Unknown"),
            Self::Sdr => f.write_str("SDR"),
            Self::Hdr => f.write_str("HDR"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "An enum representing types of video ranges."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum VideoRangeType {
    Unknown,
    #[serde(rename = "SDR")]
    Sdr,
    #[serde(rename = "HDR10")]
    Hdr10,
    #[serde(rename = "HLG")]
    Hlg,
    #[serde(rename = "DOVI")]
    Dovi,
    #[serde(rename = "DOVIWithHDR10")]
    DoviWithHdr10,
    #[serde(rename = "DOVIWithHLG")]
    DoviWithHlg,
    #[serde(rename = "DOVIWithSDR")]
    DoviWithSdr,
    #[serde(rename = "DOVIWithEL")]
    DoviWithEl,
    #[serde(rename = "DOVIWithHDR10Plus")]
    DoviWithHdr10Plus,
    #[serde(rename = "DOVIWithELHDR10Plus")]
    DoviWithElhdr10Plus,
    #[serde(rename = "DOVIInvalid")]
    DoviInvalid,
    #[serde(rename = "HDR10Plus")]
    Hdr10Plus,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for VideoRangeType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Unknown => f.write_str("Unknown"),
            Self::Sdr => f.write_str("SDR"),
            Self::Hdr10 => f.write_str("HDR10"),
            Self::Hlg => f.write_str("HLG"),
            Self::Dovi => f.write_str("DOVI"),
            Self::DoviWithHdr10 => f.write_str("DOVIWithHDR10"),
            Self::DoviWithHlg => f.write_str("DOVIWithHLG"),
            Self::DoviWithSdr => f.write_str("DOVIWithSDR"),
            Self::DoviWithEl => f.write_str("DOVIWithEL"),
            Self::DoviWithHdr10Plus => f.write_str("DOVIWithHDR10Plus"),
            Self::DoviWithElhdr10Plus => f.write_str("DOVIWithELHDR10Plus"),
            Self::DoviInvalid => f.write_str("DOVIInvalid"),
            Self::Hdr10Plus => f.write_str("HDR10Plus"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = "Enum VideoType."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum VideoType {
    VideoFile,
    Iso,
    Dvd,
    BluRay,
    #[serde(other)]
    Unrecognized,
}
impl ::std::fmt::Display for VideoType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::VideoFile => f.write_str("VideoFile"),
            Self::Iso => f.write_str("Iso"),
            Self::Dvd => f.write_str("Dvd"),
            Self::BluRay => f.write_str("BluRay"),
            Self::Unrecognized => f.write_str("Unrecognized"),
        }
    }
}
#[doc = r" Generation of default values for serde."]
pub mod defaults {
    pub(super) fn default_bool<const V: bool>() -> bool {
        V
    }
}

/// Alias for the frozen jellyfin-api client interface (lib.rs uses
/// `ItemsResult`; the OpenAPI schema calls this `BaseItemDtoQueryResult`).
pub type ItemsResult = BaseItemDtoQueryResult;
