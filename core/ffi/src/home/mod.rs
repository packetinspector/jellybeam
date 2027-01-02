//! docs/25: selectable Home layouts. The only module that names every layout: each layout's
//! record and builder live in its own submodule, and rules two layouts share live in
//! [`blocks`].

mod blocks;
mod classic;
pub(crate) mod quickview;

pub(crate) use classic::picker as collection_picker;
pub use classic::{ClassicHome, HomeCollectionPicker, HomeShelf, ShelfSource};
pub use quickview::{QuickViewHome, QuickViewSettings};

use media_cache::Mirror;
use serde::Deserialize as _;

use crate::settings::Settings;

/// docs/25 §4.2: which Home layout the viewer picked. Persisted in `Settings::home_layout`;
/// each variant's on-disk name is fixed once shipped.
#[derive(
    uniffi::Enum, serde::Serialize, serde::Deserialize, Default, Debug, Clone, Copy, PartialEq, Eq,
)]
pub enum HomeLayout {
    #[default]
    #[serde(rename = "classic")]
    Classic,
    /// docs/32: reached from the side menu during its preview, not the Settings picker.
    #[serde(rename = "quickview")]
    QuickView,
}

/// docs/25 §4.3: one variant per layout, holding only that layout's record. Unboxed: UniFFI
/// lowers it by value, once per read.
#[allow(clippy::large_enum_variant)]
#[derive(uniffi::Enum, Debug, Clone, PartialEq)]
pub enum HomeSnapshot {
    Classic { home: ClassicHome },
    QuickView { home: QuickViewHome },
}

/// docs/25 §4.4: builds the layout the caller asked for, never the persisted one, so a
/// request can't race a settings write. Without a mirror, the requested variant comes back
/// empty. `account_key` names the installed account, `now` is the export's one clock read and
/// `local_day` the device's calendar day (days since 1970), which only Classic reads.
pub(crate) fn snapshot(
    layout: HomeLayout,
    mirror: Option<&Mirror>,
    settings: &Settings,
    account_key: &str,
    now: chrono::DateTime<chrono::Utc>,
    local_day: i64,
) -> HomeSnapshot {
    match layout {
        HomeLayout::Classic => HomeSnapshot::Classic {
            home: mirror.map_or_else(ClassicHome::default, |m| {
                classic::build(m, settings, account_key, local_day)
            }),
        },
        HomeLayout::QuickView => HomeSnapshot::QuickView {
            home: mirror.map_or_else(QuickViewHome::default, |m| {
                quickview::build(m, settings, account_key, now)
            }),
        },
    }
}

/// docs/25 §4.2: an unknown or malformed stored layout (a downgrade, a retired layout) loads as
/// the default instead of failing the whole settings file.
pub(crate) fn deserialize_layout<'de, D>(deserializer: D) -> Result<HomeLayout, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(serde::Deserialize)]
    #[serde(untagged)]
    enum Stored {
        Known(HomeLayout),
        Other(serde::de::IgnoredAny),
    }
    Ok(match Stored::deserialize(deserializer)? {
        Stored::Known(layout) => layout,
        Stored::Other(_) => HomeLayout::default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(serde::Deserialize)]
    struct Holder {
        #[serde(deserialize_with = "deserialize_layout", default)]
        layout: HomeLayout,
    }

    fn load(json: &str) -> HomeLayout {
        serde_json::from_str::<Holder>(json).expect("parse").layout
    }

    #[test]
    fn stored_layout_names_round_trip_and_unknown_values_fall_back() {
        assert_eq!(load(r#"{"layout":"classic"}"#), HomeLayout::Classic);
        assert_eq!(load(r#"{"layout":"quickview"}"#), HomeLayout::QuickView);
        assert_eq!(load(r#"{"layout":"retired-layout"}"#), HomeLayout::Classic);
        assert_eq!(load(r#"{"layout":42}"#), HomeLayout::Classic);
        assert_eq!(load("{}"), HomeLayout::Classic);
        assert_eq!(
            serde_json::to_string(&HomeLayout::Classic).expect("serialize"),
            r#""classic""#
        );
        assert_eq!(
            serde_json::to_string(&HomeLayout::QuickView).expect("serialize"),
            r#""quickview""#
        );
    }

    #[test]
    fn no_mirror_yields_the_requested_variant_empty() {
        let settings = Settings::default();
        let now = chrono::Utc::now();
        assert_eq!(
            snapshot(HomeLayout::Classic, None, &settings, "", now, 0),
            HomeSnapshot::Classic {
                home: ClassicHome::default()
            }
        );
        assert_eq!(
            snapshot(HomeLayout::QuickView, None, &settings, "", now, 0),
            HomeSnapshot::QuickView {
                home: QuickViewHome::default()
            }
        );
    }
}
