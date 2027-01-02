//! docs/07 §1's Classic Home: a hero over rows of shelves.

use std::collections::HashSet;

use media_cache::{Mirror, ViewSummary};

use super::blocks;
use crate::settings::{HomeCollection, Settings};
use crate::types::Card;

/// docs/07 §1: what Classic draws, already decided. `shelves` is in display order with empty
/// shelves dropped; `hero` is Continue Watching's first card, present only when that shelf
/// leads.
#[derive(uniffi::Record, Debug, Clone, PartialEq, Default)]
pub struct ClassicHome {
    pub hero: Option<Card>,
    pub shelves: Vec<HomeShelf>,
}

#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct HomeShelf {
    pub source: ShelfSource,
    pub cards: Vec<Card>,
}

/// Where a shelf's cards came from; Kotlin maps it to a localised title and a card treatment.
/// Unboxed: UniFFI lowers it by value, once per read.
#[allow(clippy::large_enum_variant)]
#[derive(uniffi::Enum, Debug, Clone, PartialEq)]
pub enum ShelfSource {
    ContinueWatching,
    NextUp,
    Favorites,
    /// One "Latest in `{view_name}`" shelf; the name is the server's, verbatim.
    Latest {
        view_id: String,
        view_name: String,
    },
    /// docs/07 §1: one chosen collection; `total` counts every title, not only the shelf's cards.
    Collection {
        card: Card,
        total: u32,
    },
}

/// docs/07 §1: what the collections chooser draws. `always_first` are the rows ahead of any
/// collection; an id absent from `collections` means it is gone only when `complete`.
#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct HomeCollectionPicker {
    pub account_key: String,
    pub collections: Vec<PickableCollection>,
    pub complete: bool,
    pub always_first: Vec<ShelfSource>,
}

/// docs/07 §1: one collection to choose; `count` 0 means empty or not yet synced.
#[derive(uniffi::Record, Debug, Clone, PartialEq, Eq)]
pub struct PickableCollection {
    pub id: String,
    pub name: String,
    pub letter: String,
    pub count: u32,
}

pub(super) fn build(
    mirror: &Mirror,
    settings: &Settings,
    account_key: &str,
    local_day: i64,
) -> ClassicHome {
    let size = settings.home_shelf_size;
    let resume = blocks::resume(mirror, size);
    let next_up = blocks::next_up(mirror, &resume, size);
    let favorites = if settings.home_show_favorites {
        mirror
            .favorites(size)
            .into_iter()
            .map(Card::list_cell)
            .collect()
    } else {
        Vec::new()
    };
    let mut library = latest_shelves(mirror, settings);
    library.extend(collection_shelves(mirror, settings, account_key, local_day));
    assemble(resume, next_up, favorites, library)
}

/// One shelf per visible library in server order.
fn latest_shelves(mirror: &Mirror, settings: &Settings) -> Vec<HomeShelf> {
    blocks::visible_views(mirror, &settings.hidden_library_ids, &[])
        .into_iter()
        .map(|view| {
            let cards = mirror
                .latest(
                    &view.id,
                    settings.home_shelf_size,
                    settings.hide_watched_in_latest,
                )
                .into_iter()
                .map(Card::list_cell)
                .collect();
            HomeShelf {
                source: latest_source(view),
                cards,
            }
        })
        .collect()
}

fn latest_source(view: ViewSummary) -> ShelfSource {
    ShelfSource::Latest {
        view_id: view.id,
        view_name: view.name,
    }
}

/// docs/07 §1: this account's collections in saved order; a repeated id counts once, since a
/// repeated row key crashes Home.
fn chosen<'a>(settings: &'a Settings, account_key: &str) -> Vec<&'a HomeCollection> {
    let mut seen = HashSet::new();
    settings
        .home_collections
        .iter()
        .filter(|c| c.account_key == account_key && seen.insert(c.id.as_str()))
        .collect()
}

/// docs/07 §1: one shelf per chosen collection still in the mirror, hidden libraries' titles
/// included.
fn collection_shelves(
    mirror: &Mirror,
    settings: &Settings,
    account_key: &str,
    local_day: i64,
) -> Vec<HomeShelf> {
    chosen(settings, account_key)
        .into_iter()
        .filter_map(|collection| {
            let card = Card::list_cell(mirror.card_by_id(&collection.id)?);
            let mut ids = mirror.collection_member_ids(&collection.id);
            let total = media_cache::count_u32(ids.len());
            if settings.home_collections_shuffle {
                shuffle_for_day(&mut ids, local_day);
            }
            ids.truncate(settings.home_shelf_size as usize);
            let cards = mirror
                .cards_by_ids(&ids)
                .into_iter()
                .map(Card::list_cell)
                .collect();
            Some(HomeShelf {
                source: ShelfSource::Collection { card, total },
                cards,
            })
        })
        .collect()
}

/// docs/07 §1: one order per local day, keyed on the ids (FNV-1a) so a refresh or restart agrees.
fn shuffle_for_day(ids: &mut [String], local_day: i64) {
    ids.sort_by_cached_key(|id| {
        let hash = id.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, byte| {
            (h ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
        });
        jellyfin_core::splitmix64(hash, local_day.cast_unsigned())
    });
}

/// docs/07 §1: the chooser's read; `None` when a collection query fails, so nothing is written
/// from a partial list. Hiding the Collections library from Latest doesn't hide its collections.
pub(crate) fn picker(
    mirror: &Mirror,
    settings: &Settings,
    account_key: String,
) -> Option<HomeCollectionPicker> {
    let collections = mirror
        .collection_choices()?
        .into_iter()
        .map(|(id, name, letter, count)| PickableCollection {
            id,
            name,
            letter,
            count,
        })
        .collect();
    let has_view = mirror
        .views()
        .iter()
        .any(|v| v.collection_type == "boxsets");
    let mut always_first = vec![ShelfSource::ContinueWatching, ShelfSource::NextUp];
    if settings.home_show_favorites {
        always_first.push(ShelfSource::Favorites);
    }
    let latest = blocks::visible_views(mirror, &settings.hidden_library_ids, &[]);
    always_first.extend(latest.into_iter().map(latest_source));
    Some(HomeCollectionPicker {
        account_key,
        collections,
        complete: has_view && mirror.meta_value("last_full_sync").is_some(),
        always_first,
    })
}

/// docs/07 §1's order: Continue Watching, Next Up, Favorites, then the `library` shelves (Latest,
/// then collections); an empty shelf is dropped, and the hero is shelf 0's first card when shelf 0
/// is Continue Watching.
fn assemble(
    resume: Vec<Card>,
    next_up: Vec<Card>,
    favorites: Vec<Card>,
    library: Vec<HomeShelf>,
) -> ClassicHome {
    let hero = resume.first().cloned();
    let shelves = [
        HomeShelf {
            source: ShelfSource::ContinueWatching,
            cards: resume,
        },
        HomeShelf {
            source: ShelfSource::NextUp,
            cards: next_up,
        },
        HomeShelf {
            source: ShelfSource::Favorites,
            cards: favorites,
        },
    ]
    .into_iter()
    .chain(library)
    .filter(|shelf| !shelf.cards.is_empty())
    .collect();
    ClassicHome { hero, shelves }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(id: &str) -> Card {
        Card::sample(id, "Movie")
    }

    fn latest(view_id: &str, view_name: &str, ids: &[&str]) -> HomeShelf {
        HomeShelf {
            source: ShelfSource::Latest {
                view_id: view_id.to_string(),
                view_name: view_name.to_string(),
            },
            cards: ids.iter().map(|id| card(id)).collect(),
        }
    }

    fn sources(home: &ClassicHome) -> Vec<ShelfSource> {
        home.shelves.iter().map(|s| s.source.clone()).collect()
    }

    /// docs/07 §1: only what `chosen` returns is ever queried.
    #[test]
    fn only_this_accounts_entries_are_chosen_once_each_in_saved_order() {
        let entry = |account_key: &str, id: &str| HomeCollection {
            account_key: account_key.to_string(),
            id: id.to_string(),
            name: "Synthetic".to_string(),
        };
        let mut settings = Settings::default();
        assert!(chosen(&settings, "me").is_empty());
        settings.home_collections = vec![entry("other", "c1")];
        assert!(chosen(&settings, "me").is_empty());
        settings.home_collections = vec![
            entry("me", "c2"),
            entry("other", "c1"),
            entry("me", "c1"),
            entry("me", "c2"),
        ];
        let ids: Vec<&str> = chosen(&settings, "me")
            .iter()
            .map(|c| c.id.as_str())
            .collect();
        assert_eq!(ids, ["c2", "c1"]);
    }

    #[test]
    fn all_shelves_are_hidden_when_everything_is_empty() {
        let home = assemble(Vec::new(), Vec::new(), Vec::new(), Vec::new());
        assert_eq!(home, ClassicHome::default());
    }

    #[test]
    fn shelf_order_is_continue_watching_next_up_favorites_then_latest_per_view() {
        let home = assemble(
            vec![card("r1")],
            vec![card("n1")],
            vec![card("f1")],
            vec![
                latest("v1", "Movies", &["m1"]),
                latest("v2", "TV Shows", &["t1"]),
            ],
        );
        assert_eq!(
            sources(&home),
            [
                ShelfSource::ContinueWatching,
                ShelfSource::NextUp,
                ShelfSource::Favorites,
                latest("v1", "Movies", &[]).source,
                latest("v2", "TV Shows", &[]).source,
            ]
        );
    }

    #[test]
    fn a_latest_shelf_with_no_cards_is_hidden_and_others_still_show() {
        let home = assemble(
            Vec::new(),
            Vec::new(),
            Vec::new(),
            vec![
                latest("v1", "Movies", &[]),
                latest("v2", "TV Shows", &["t1"]),
            ],
        );
        assert_eq!(sources(&home), [latest("v2", "TV Shows", &[]).source]);
    }

    #[test]
    fn continue_watching_and_next_up_are_hidden_individually_when_empty() {
        let home = assemble(Vec::new(), vec![card("n1")], Vec::new(), Vec::new());
        assert_eq!(sources(&home), [ShelfSource::NextUp]);
    }

    #[test]
    fn the_hero_is_continue_watchings_first_card() {
        let home = assemble(
            vec![card("r1"), card("r2")],
            Vec::new(),
            Vec::new(),
            Vec::new(),
        );
        assert_eq!(home.hero.map(|c| c.id).as_deref(), Some("r1"));
        assert_eq!(
            home.shelves[0].cards.len(),
            2,
            "the hero card stays on its shelf"
        );
    }

    #[test]
    fn there_is_no_hero_without_continue_watching() {
        let home = assemble(
            Vec::new(),
            vec![card("n1")],
            Vec::new(),
            vec![latest("v1", "Movies", &["m1"])],
        );
        assert_eq!(home.hero, None);
    }
}
