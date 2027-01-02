//! End-to-end test against a real (dockerized) Jellyfin server: an initial sync doing a real
//! initial sync and asserting item counts.
//!
//! Expected counts come from the server itself, never from the files on disk: extras and
//! alternate versions are files that don't become items of their own.
//!
//! Run explicitly (not part of the default `cargo test`):
//!   cargo test -p media-cache --test live_sync -- --ignored --nocapture
//!
//! Requires `make server-up` (see dev/README.md).

use std::time::Duration;

use jellyfin_api::{ClientIdentity, ItemQuery, JellyfinClient};
use jellyfin_core::BusEvent;
use media_cache::{Mirror, Sort};

const BASE_URL: &str = "http://localhost:8096";
/// More rows than any parent on a dev server has.
const PAGE: u32 = 5_000;

/// The server's own total for `item_type` under `parent_id`, which the mirror must match.
async fn server_total(client: &JellyfinClient, parent_id: &str, item_type: &str) -> usize {
    let page = client
        .get_items(&ItemQuery {
            parent_id: Some(parent_id.to_string()),
            include_item_types: vec![item_type.to_string()],
            recursive: true,
            is_missing: Some(false),
            limit: 1,
            ..ItemQuery::new()
        })
        .await
        .expect("count items on the live server");
    let total = page
        .total_record_count
        .expect("server returns TotalRecordCount");
    usize::try_from(total).expect("a count is never negative")
}

fn identity() -> ClientIdentity {
    ClientIdentity {
        client: "Jellybeam Live Test".to_string(),
        device: "test-runner".to_string(),
        device_id: "jellybeam-live-sync-test".to_string(),
        version: "0.1.0".to_string(),
    }
}

/// Polls a mirror-derived count until it reaches `expected` or times out. Initial sync runs
/// on a background task (`Mirror::open` doesn't await it), so the test can't assume it's
/// done the moment `open()` returns.
async fn wait_for<F: Fn() -> usize>(
    what: &str,
    expected: usize,
    timeout: Duration,
    poll: F,
) -> usize {
    let deadline = tokio::time::Instant::now() + timeout;
    loop {
        let n = poll();
        if n >= expected || tokio::time::Instant::now() >= deadline {
            return n;
        }
        tracing::debug!(what, n, expected, "waiting for sync to catch up");
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
}

#[tokio::test]
#[ignore = "requires a live Jellyfin server at localhost:8096 (see dev/README.md: make server-up)"]
async fn initial_sync_against_live_server_matches_its_counts() {
    let (client, _auth) = JellyfinClient::authenticate_by_name(
        &jellyfin_api::build_http_client(),
        BASE_URL,
        identity(),
        "jellybeam-admin",
        "jellybeam-test",
    )
    .await
    .expect("authenticate against dockerized Jellyfin server (is `make server-up` running?)");

    let (_bus_tx, bus_rx) = tokio::sync::broadcast::channel::<BusEvent>(16);

    let dir = tempfile::tempdir().expect("tempdir");
    let mirror = Mirror::open(
        dir.path().to_path_buf(),
        client.clone(),
        bus_rx,
        std::sync::Arc::default(),
        tokio::sync::watch::channel(media_cache::AppPresence::Foreground).1,
        std::sync::Arc::new(std::collections::HashSet::new),
        false,
        std::sync::Arc::default(),
    )
    .await
    .expect("open mirror");

    // Views (Movies + Shows libraries) land first.
    let views = wait_for("views", 2, Duration::from_secs(15), || mirror.views().len()).await;
    assert!(
        views >= 2,
        "expected at least Movies + Shows views, got {views}"
    );

    let (movies_id, shows_id) = {
        let views = mirror.views();
        let movies = views
            .iter()
            .find(|v| v.name == "Movies")
            .map(|v| v.id.clone());
        let shows = views
            .iter()
            .find(|v| v.name == "Shows")
            .map(|v| v.id.clone());
        (
            movies.unwrap_or_else(|| panic!("no 'Movies' view among {views:?}")),
            shows.unwrap_or_else(|| panic!("no 'Shows' view among {views:?}")),
        )
    };

    // Movies are direct children of the Movies library folder.
    let expected_movies = server_total(&client, &movies_id, "Movie").await;
    assert!(
        expected_movies > 0,
        "the live server's Movies library is empty"
    );
    let movie_count = wait_for("movies", expected_movies, Duration::from_secs(30), || {
        mirror
            .children_checked(&movies_id, Sort::NameAsc, 0, PAGE)
            .unwrap_or_default()
            .len()
    })
    .await;
    assert_eq!(
        movie_count, expected_movies,
        "the mirror should hold every movie the server counts"
    );

    // Episodes nest under Series -> Season, so `latest()` is the mirror's own path to
    // "recently added" for Shows: one row per series (`query::latest_grouped_series`).
    let expected_series = server_total(&client, &shows_id, "Series").await;
    assert!(
        expected_series > 0,
        "the live server's Shows library is empty"
    );
    let series_latest_count = wait_for(
        "shows latest (series-grouped)",
        expected_series,
        Duration::from_secs(30),
        || mirror.latest(&shows_id, PAGE, false).len(),
    )
    .await;
    assert_eq!(
        series_latest_count, expected_series,
        "Shows Latest must show one row per series, not one per episode"
    );
    assert!(
        mirror
            .latest(&shows_id, PAGE, false)
            .iter()
            .all(|r| r.item_type == "Series"),
        "every row of a tvshows view's Latest shelf must be the series' own row"
    );

    // The server only returns `ParentId` when explicitly requested (see
    // `rows::browse_parent_id`); assert the browse path works end to end against the real
    // server response, series -> seasons -> episodes.
    let children = |id: &str| {
        mirror
            .children_checked(id, Sort::NameAsc, 0, PAGE)
            .unwrap_or_default()
    };
    assert_eq!(
        children(&shows_id).len(),
        expected_series,
        "every series should sit directly under Shows"
    );
    let expected_episodes = server_total(&client, &shows_id, "Episode").await;
    let episodes = wait_for(
        "episodes via children",
        expected_episodes,
        Duration::from_secs(30),
        || {
            children(&shows_id)
                .iter()
                .flat_map(|series| children(&series.id))
                .map(|season| children(&season.id).len())
                .sum()
        },
    )
    .await;
    assert_eq!(
        episodes, expected_episodes,
        "children(series_id) -> children(season_id) should reach every episode the server counts"
    );

    // Search should find at least one of the distinctly-titled corpus files.
    let hits = mirror.search("Quantum", 10);
    assert!(
        !hits.is_empty(),
        "expected to find 'Quantum Static' via search, got no hits"
    );

    // Detail view: blob round-trips through the mirror.
    let some_movie_id = mirror
        .children_checked(&movies_id, Sort::NameAsc, 0, 1)
        .expect("children")
        .first()
        .map(|c| c.id.clone());
    if let Some(id) = some_movie_id {
        let dto = mirror.item(&id);
        assert!(
            dto.is_some(),
            "item() should resolve the full DTO for a synced item"
        );
    }

    // `library_id` isn't part of the `Mirror`/`CardRow` public surface, so verifying it end
    // to end means reading the mirror's SQLite file directly.
    {
        let db_path = dir.path().join("mirror.db");
        let conn = rusqlite::Connection::open_with_flags(
            &db_path,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .expect("open mirror db directly for library_id assertions");

        let unstamped: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM items WHERE library_id IS NULL",
                [],
                |r| r.get(0),
            )
            .expect("count unstamped items");
        assert_eq!(
            unstamped, 0,
            "every synced item must carry a library_id after a full initial sync \
             (breadth sync stamps every item in a view's recursive page)"
        );

        // Scoped to item_type = 'Movie': the breadth-sync page can legitimately include
        // non-Movie rows (e.g. an intermediate folder) stamped with the same library id.
        let movies_scoped: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM items WHERE library_id = ?1 AND item_type = 'Movie'",
                [&movies_id],
                |r| r.get(0),
            )
            .expect("count movies-scoped items");
        assert_eq!(
            movies_scoped as usize, expected_movies,
            "every movie must be stamped with the Movies view's id"
        );

        let shows_scoped: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM items WHERE library_id = ?1 AND item_type = 'Episode'",
                [&shows_id],
                |r| r.get(0),
            )
            .expect("count shows-scoped episodes");
        assert_eq!(
            shows_scoped as usize, expected_episodes,
            "every episode must be stamped with the Shows view's id"
        );
    }

    // Two views' `latest()` must return disjoint id sets, scoped by library not just
    // item_type. Same-collection_type disjointness is covered directly against a mocked
    // mirror in query.rs's latest_scopes_by_library_not_just_item_type.
    let movies_latest = mirror.latest(&movies_id, 200, false);
    let shows_latest = mirror.latest(&shows_id, 200, false);
    assert!(
        !movies_latest.is_empty(),
        "Movies library should have a Latest shelf"
    );
    assert!(
        !shows_latest.is_empty(),
        "Shows library should have a Latest shelf"
    );
    let movies_latest_ids: std::collections::HashSet<&str> =
        movies_latest.iter().map(|r| r.id.as_str()).collect();
    let shows_latest_ids: std::collections::HashSet<&str> =
        shows_latest.iter().map(|r| r.id.as_str()).collect();
    assert!(
        movies_latest_ids.is_disjoint(&shows_latest_ids),
        "Movies and Shows Latest shelves must never share an id: \
         movies={movies_latest_ids:?} shows={shows_latest_ids:?}"
    );
}
