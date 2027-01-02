//! Sync engine: paged initial sync (Resume/NextUp/Latest first, then breadth),
//! WebSocket deltas, and reconciliation. Every mutation flows through `WriterHandle` (the
//! single writer), so ordering is exactly the order these `async fn`s issue writes in.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Weak};
use std::time::Instant;

use futures_util::stream::{self, StreamExt};
use jellyfin_api::models::{BaseItemDto, BaseItemKind};
use jellyfin_api::{ItemQuery, ServerEvent};
use jellyfin_core::BusEvent;
use tokio::sync::broadcast;

use crate::schema::IndexGroup;
use crate::user_state::{self, UserStateInput};
use crate::writer::ListKind;
use crate::{MirrorChange, MirrorState, SyncActivity, UserStateReason};

const PAGE_SIZE: u32 = 500;
const WS_BATCH_SIZE: usize = 100;
/// Page size for [`reconcile_sweep`]'s id enumeration, much larger than [`PAGE_SIZE`]: a
/// sweep page has no fields/images/user data (see [`id_sweep_query`]), so fewer, fatter
/// pages mean fewer round trips over a high-latency link.
const ID_SWEEP_PAGE_SIZE: u32 = 1000;
const MAX_SYNC_PAGES: u32 = 2000;

/// Upgrades `$weak`, binding the live `Arc<MirrorState>` to `$s` for `$body` and returning
/// from the caller if the `Mirror` is already gone; drops the upgraded `Arc` before yielding
/// `$body`'s value -- the bail-out idiom `spawn`'s startup pass and `initial_sync` repeat
/// between every step.
macro_rules! with_upgraded {
    ($weak:expr, |$s:ident| $body:expr) => {
        with_upgraded!($weak, |$s| $body, else ())
    };
    ($weak:expr, |$s:ident| $body:expr, else $gone:expr) => {{
        let Some($s) = $weak.upgrade() else {
            return $gone;
        };
        let result = $body;
        drop($s);
        result
    }};
}

/// Shared completeness check before pruning a snapshot or advancing a delta cursor.
struct PageProgress {
    max_pages: u32,
    pages: u32,
    total: Option<u32>,
    ids: std::collections::HashSet<uuid::Uuid>,
}

impl PageProgress {
    fn new(max_pages: u32) -> Self {
        Self {
            max_pages,
            pages: 0,
            total: None,
            ids: Default::default(),
        }
    }

    fn observe(&mut self, items: &[BaseItemDto], total: Option<i32>) -> Result<bool, &'static str> {
        self.pages += 1;
        if let Some(total) = total {
            let total = u32::try_from(total).map_err(|_| "negative page total")?;
            if self.total.is_some_and(|previous| previous != total) {
                return Err("page total changed during enumeration");
            }
            self.total = Some(total);
        }
        for item in items {
            let id = item.id.ok_or("page item has no id")?;
            if !self.ids.insert(id) {
                return Err("page repeats an already enumerated id");
            }
        }
        let count = self.ids.len() as u64;
        let complete = match self.total {
            Some(total) if count > u64::from(total) => return Err("page exceeds reported total"),
            Some(total) if count == u64::from(total) => true,
            Some(_) if items.is_empty() => return Err("empty page before reported total"),
            Some(_) => false,
            None => items.is_empty(),
        };
        if !complete && self.pages >= self.max_pages {
            return Err("page limit reached before enumeration completed");
        }
        Ok(complete)
    }
}
/// Lowered from 30 minutes to 5: each tick is a cheap `TotalRecordCount`-only probe per
/// library, not a full resync, so tightening this doesn't multiply sync cost. Near-instant
/// updates for a live session remain the WS `LibraryChanged`/`NeedsReconcile` paths' job;
/// this is the backstop for whatever those miss.
const RECONCILE_INTERVAL: std::time::Duration = std::time::Duration::from_secs(5 * 60);
/// How often a paused breadth walk re-checks `playback_active`; cheap, so it can be short.
const PLAYBACK_YIELD_POLL: std::time::Duration = std::time::Duration::from_millis(250);
/// Cap on WS deltas `bus_listener` buffers during initial sync; past this, a full reconcile
/// serves better than replaying a huge, possibly-stale backlog.
const WS_DELTA_BUFFER_CAP: usize = 10_000;
/// Mirror `meta` key holding the incremental delta cursor; see [`delta_sync`]. RFC 3339,
/// the shape `minDateLastSaved` wants, unlike the debugging-only Unix-millis `last_full_sync`.
const LAST_DELTA_SYNC_KEY: &str = "last_delta_sync";
/// How far back of the stored cursor each delta query reaches, absorbing client-ahead-of-
/// server clock skew up to 5 minutes (the cursor is a client clock reading compared against
/// server clock readings). Re-fetching the overlap is free: every write here is an
/// idempotent upsert keyed on item id.
const DELTA_OVERLAP_SLACK: chrono::TimeDelta = chrono::TimeDelta::minutes(5);

/// Fields not returned by default that the mirror's columns/search index need.
fn item_fields() -> Vec<String> {
    [
        "Overview",
        "OriginalTitle",
        "SeriesName",
        "DateCreated",
        "PremiereDate",
        "ImageBlurHashes",
        // The server only returns `ParentId` when explicitly requested; see
        // `rows::browse_parent_id` for how it's mapped onto the browse-time `parent_id`.
        "ParentId",
        // Fields-gated, unlike `ParentBackdropImageTags`/`ParentBackdropItemId`.
        "SeriesPrimaryImageTag",
        // Fields-gated; §1.2 (docs/16-library-sort-filter.md).
        "Genres",
        // Fields-gated: without this, `sort_name` always falls back to the display name.
        "SortName",
        // Fields-gated; docs/07 Several versions.
        "MediaSourceCount",
    ]
    .into_iter()
    .map(String::from)
    .collect()
}

/// The item type that should appear as a *direct child* of a view when browsing into it.
/// Jellyfin's own `/Items?ParentId=<view>` flattens through intermediate physical-folder
/// nodes server-side, but the mirror's `children()` is plain `parent_id` equality with no
/// server-side flattening available, so the sync engine reproduces it at write time: this
/// one item type per view gets `parent_id` forced to the view's id. Genuinely nested content
/// (Season under Series, Episode under Season) is untouched.
fn browse_root_item_type(collection_type: &str) -> Option<BaseItemKind> {
    match collection_type {
        "movies" => Some(BaseItemKind::Movie),
        "tvshows" => Some(BaseItemKind::Series),
        "boxsets" => Some(BaseItemKind::BoxSet),
        "music" => Some(BaseItemKind::MusicAlbum),
        "musicvideos" => Some(BaseItemKind::MusicVideo),
        "homevideos" => Some(BaseItemKind::Video),
        _ => None,
    }
}

/// Forces `parent_id` to `view_uuid` on every item in `items` whose type is `root_type` --
/// the browse-flattening [`browse_root_item_type`]'s doc comment describes, applied in place
/// to one already-fetched batch. A `None` `root_type`/`view_uuid` (collection type has no
/// root browse type, or `view_id` isn't a valid uuid) is a no-op. Shared by the breadth walk
/// (`sync_library_breadth`), cross-library delta upserts (`upsert_cross_library_items`), and
/// the reconcile sweep's missing-id fetch (`reconcile_sweep_inner`) so the three can't drift
/// apart.
fn flatten_root_parents_in_place(
    items: &mut [BaseItemDto],
    root_type: Option<BaseItemKind>,
    view_uuid: Option<uuid::Uuid>,
) {
    let (Some(root_type), Some(view_uuid)) = (root_type, view_uuid) else {
        return;
    };
    for item in items {
        if item.type_ == Some(root_type) {
            item.parent_id = Some(view_uuid);
        }
    }
}

/// The "same universe" `ItemQuery` shape shared by `sync_library_breadth`'s breadth walk,
/// `reconcile_view`'s server-count/newest-ids probes, and `id_sweep_query`'s enumeration:
/// `parent_id` + `recursive`, no `isMissing`, no `minDateLastSaved`. This unrestricted,
/// un-type-filtered recursive query defines "the sync universe" for a library -- every call
/// site built from it sees whatever the server's actual filtering rule is identically,
/// regardless of which default is in play. Each caller layers its own paging/sort/fields
/// extras on top; only what defines the universe lives here.
fn library_universe_query(view_id: &str) -> ItemQuery {
    ItemQuery {
        parent_id: Some(view_id.to_string()),
        recursive: true,
        ..ItemQuery::new()
    }
}

/// True for the whole duration of `spawn`'s startup pass (cold or warm); its `Drop` clears
/// `MirrorState::startup_pass_active` when that task's async block returns by any path,
/// including cancellation -- same shape as `InitialSyncGuard` below.
struct StartupPassGuard(Weak<MirrorState>);

impl Drop for StartupPassGuard {
    fn drop(&mut self) {
        if let Some(state) = self.0.upgrade() {
            state.startup_pass_active.store(false, Ordering::Release);
        }
    }
}

/// Spawns the sync engine: the startup pass (initial sync if the mirror was empty,
/// otherwise a light refresh + reconcile), the WebSocket delta listener, and the idle
/// reconciliation timer. Background tasks hold only a `Weak`, so a dropped `Mirror` lets
/// them exit rather than forcing a full initial sync to completion first.
pub(crate) fn spawn(
    state: Arc<MirrorState>,
    bus: broadcast::Receiver<BusEvent>,
    needs_initial_sync: bool,
    presence: tokio::sync::watch::Receiver<crate::AppPresence>,
) {
    if needs_initial_sync {
        // Set before `bus_listener` is spawned, so a WS delta can't reach it and be applied
        // directly before the startup task below flips this flag itself.
        state
            .initial_sync_in_progress
            .store(true, Ordering::Release);
    }
    // Covers both branches below; see `MirrorState::startup_pass_active`.
    state.startup_pass_active.store(true, Ordering::Release);

    let startup_weak = Arc::downgrade(&state);
    tokio::spawn(async move {
        let _startup_pass = StartupPassGuard(startup_weak.clone());
        if needs_initial_sync {
            initial_sync(&startup_weak).await;
        } else {
            with_upgraded!(startup_weak, |s| sync_views(&s).await);

            // Warm-launch resume refresh: nothing else in this pass can observe a
            // UserData-only change since the last launch (see `sync_resume_guarded`). Run early,
            // mirroring `initial_sync`'s ordering, so a stale top-row is corrected first.
            sync_resume_guarded(&startup_weak).await;

            with_upgraded!(startup_weak, |s| {
                s.request_next_up_refresh();
                // One-time-per-launch heal for rows an older delta sync left under their
                // physical folder id (see `WriteCmd::FlattenRootParents`); idempotent,
                // index-served.
                for (view_id, collection_type) in current_views(&s).await {
                    if let Some(root_type) = browse_root_item_type(&collection_type) {
                        s.writer
                            .flatten_root_parents(view_id, root_type.to_string())
                            .await;
                    }
                }
            });

            // After everything Home's first frames need, before the long delta/reconcile work.
            with_upgraded!(startup_weak, |s| {
                ensure_app_wide_index_groups(&s).await;
                // docs/07 Watch state: after Home's needs, never awaited.
                s.request_user_state_refresh(UserStateReason::Startup);
            });

            // Delta before reconcile, at every trigger: delta is the fast path (new/updated
            // items visible in seconds); reconcile is the backstop for what delta can't see
            // (deletions), and usually finds the library already in agreement after delta runs.
            with_upgraded!(startup_weak, |s| delta_sync(&s).await);

            with_upgraded!(startup_weak, |s| reconcile_all(&s).await);

            // Last, so launch never waits on it: favorites are one shelf below the fold.
            with_upgraded!(startup_weak, |s| sync_favorites(&s).await);
        }
    });

    tokio::spawn(next_up_refresher(
        Arc::downgrade(&state),
        state.next_up_requested.0.clone(),
    ));
    tokio::spawn(resume_refresher(
        Arc::downgrade(&state),
        state.resume_requested.0.clone(),
    ));
    tokio::spawn(user_state_refresher(
        Arc::downgrade(&state),
        state.user_state_requested.clone(),
    ));
    tokio::spawn(index_group_builder(
        Arc::downgrade(&state),
        state.index_group_requested.0.clone(),
    ));
    tokio::spawn(bus_listener(Arc::downgrade(&state), bus));
    tokio::spawn(reconcile_timer(Arc::downgrade(&state), presence));
}

/// docs/07 §1: after a Next Up fetch, further requests wait this long and collapse into one,
/// so a stop's own echo, launch's overlapping passes or a bulk mark cost one extra fetch at most.
const NEXT_UP_COOLDOWN: std::time::Duration = std::time::Duration::from_millis(1500);

/// The only caller of [`refresh_next_up`] outside tests: the first request fetches at once
/// (returning Home shows the change), later ones within [`NEXT_UP_COOLDOWN`] fetch once at its
/// end. No timer: its `WakeOnDrop` sends the wake that ends it.
async fn next_up_refresher(state: Weak<MirrorState>, requested: Arc<tokio::sync::Notify>) {
    loop {
        requested.notified().await;
        let Some(s) = state.upgrade() else { break };
        refresh_next_up(&s).await;
        drop(s);
        tokio::time::sleep(NEXT_UP_COOLDOWN).await;
    }
}

/// docs/07 Several versions: [`next_up_refresher`] for Continue Watching, held back while a video
/// plays. Only a title with several versions wakes it.
async fn resume_refresher(state: Weak<MirrorState>, requested: Arc<tokio::sync::Notify>) {
    loop {
        requested.notified().await;
        // First, since the guard skips a row stamped in the millisecond the pass starts.
        tokio::time::sleep(NEXT_UP_COOLDOWN).await;
        if !wait_playback_idle(&state).await {
            break;
        }
        sync_resume_guarded(&state).await;
    }
}

/// docs/25 §4.8: builds the index groups no open builds (a layout's own) when a screen asks;
/// the request coalesces in its `Notify`. No timer, so a viewer who never asks pays nothing:
/// its `WakeOnDrop` sends the wake that ends it.
async fn index_group_builder(state: Weak<MirrorState>, requested: Arc<tokio::sync::Notify>) {
    loop {
        requested.notified().await;
        let Some(s) = state.upgrade() else { break };
        for group in IndexGroup::ALL.into_iter().filter(|g| !g.app_wide()) {
            ensure_index_group(&s, group).await;
        }
    }
}

/// Parks until no initial sync runs (docs/07 Sync snapshot safety); `false` if the Mirror dropped.
async fn wait_initial_sync_done(state: &Weak<MirrorState>) -> bool {
    loop {
        let Some(s) = state.upgrade() else {
            return false;
        };
        if !s.initial_sync_in_progress.load(Ordering::Acquire) {
            return true;
        }
        let done = s.initial_sync_done.clone();
        let notified = done.notified();
        tokio::pin!(notified);
        // Registered before the re-check, so a completion in the gap still wakes this wait.
        notified.as_mut().enable();
        if !s.initial_sync_in_progress.load(Ordering::Acquire) {
            return true;
        }
        drop(s);
        let _ = tokio::time::timeout(std::time::Duration::from_secs(60), notified).await;
    }
}

/// Parks until `playback_active` clears (docs/18 §2.1); `false` if the Mirror dropped.
async fn wait_playback_idle(state: &Weak<MirrorState>) -> bool {
    loop {
        let Some(s) = state.upgrade() else {
            return false;
        };
        if !s.playback_active.load(Ordering::Acquire) {
            return true;
        }
        drop(s);
        tokio::time::sleep(PLAYBACK_YIELD_POLL).await;
    }
}

/// The only caller of [`refresh_user_state`]: one run at a time, so a trigger during a run costs
/// exactly one rerun.
async fn user_state_refresher(state: Weak<MirrorState>, requested: Arc<tokio::sync::Notify>) {
    user_state_refresher_with_wake(state, requested, std::time::Duration::from_secs(60)).await;
}

async fn user_state_refresher_with_wake(
    state: Weak<MirrorState>,
    requested: Arc<tokio::sync::Notify>,
    idle_wake: std::time::Duration,
) {
    let mut last_finished: Option<Instant> = None;
    let mut last_failed: Option<Instant> = None;
    loop {
        if tokio::time::timeout(idle_wake, requested.notified())
            .await
            .is_err()
        {
            if state.strong_count() == 0 {
                break;
            }
            continue;
        }
        let Some(s) = state.upgrade() else { break };
        let reason = s.take_user_state_reasons();
        drop(s);
        let Some(reason) = reason else { continue };
        if !wait_initial_sync_done(&state).await || !wait_playback_idle(&state).await {
            break;
        }
        let Some(s) = state.upgrade() else { break };
        // A request that arrived while waiting is covered by the run starting now.
        let reason = s
            .take_user_state_reasons()
            .map_or(reason, |late| reason.min(late));
        if !user_state::due(last_finished, last_failed, Instant::now(), reason) {
            continue;
        }
        drop(s);
        let ok = refresh_user_state(&state, reason).await;
        if state.strong_count() == 0 {
            break;
        }
        // A failed pass only backs off [`user_state::FAILED_RETRY_FLOOR`].
        if ok {
            last_finished = Some(Instant::now());
        } else {
            last_failed = Some(Instant::now());
        }
    }
}

/// Server ids of every played leaf, or `None` on any error or incomplete walk (a partial set
/// would read as "unplayed elsewhere"). Id-only pages under [`PageProgress`], yielding to playback.
async fn fetch_played_ids(state: &Weak<MirrorState>) -> Option<HashSet<String>> {
    let mut start_index = 0u32;
    let mut progress = PageProgress::new(MAX_SYNC_PAGES);
    loop {
        if !wait_playback_idle(state).await {
            return None;
        }
        let s = state.upgrade()?;
        let query = ItemQuery {
            recursive: true,
            include_item_types: user_state::LEAF_TYPES.map(String::from).to_vec(),
            is_played: Some(true),
            // Stable page ordering: an unspecified default order can skip rows when paged.
            sort_by: Some("SortName".to_string()),
            start_index,
            limit: ID_SWEEP_PAGE_SIZE,
            enable_images: Some(false),
            enable_user_data: Some(false),
            ..ItemQuery::new()
        };
        let result = match s.client.get_items(&query).await {
            Ok(r) => r,
            Err(e) => {
                tracing::error!(error = %e, start_index, "user state: played-id page failed");
                return None;
            }
        };
        drop(s);
        let page_len = result.items.len() as u32;
        match progress.observe(&result.items, result.total_record_count) {
            Ok(true) => break,
            Ok(false) => start_index += page_len,
            Err(reason) => {
                tracing::warn!(reason, "user state: played-id walk incomplete; no writes");
                return None;
            }
        }
    }
    Some(progress.ids.iter().map(ToString::to_string).collect())
}

/// `/UserItems/Resume` as the sweep uses it.
struct ResumeFetch {
    dtos: Vec<BaseItemDto>,
    /// See [`resolve_titles`].
    titles: HashMap<String, String>,
    ids: Vec<String>,
    /// The list is truncated, failed or names an unknown version, so "not in it" proves nothing.
    unknown: bool,
}

/// The server's Continue Watching list, or `None` on a failed request.
async fn fetch_resume(state: &Weak<MirrorState>) -> Option<ResumeFetch> {
    let s = state.upgrade()?;
    match s.client.get_resume_items(&item_fields()).await {
        Ok(r) => {
            let (titles, ids) = resolve_titles(&s, &r.items).await;
            let listed = r
                .total_record_count
                .map_or(0, |t| usize::try_from(t).unwrap_or(0));
            Some(ResumeFetch {
                unknown: listed > r.items.len() || ids.len() < r.items.len(),
                titles,
                ids,
                dtos: r.items,
            })
        }
        Err(e) => {
            tracing::error!(error = %e, "failed to fetch resume items");
            None
        }
    }
}

/// docs/07 Several versions: the title each listed version belongs to, and the list's own title ids
/// in order. A version the mirror can't place is left out of both and learned off to the side.
async fn resolve_titles(
    state: &MirrorState,
    items: &[BaseItemDto],
) -> (HashMap<String, String>, Vec<String>) {
    let id_of = |item: &BaseItemDto| item.id.map(|id| id.to_string());
    let versioned = |item: &&BaseItemDto| state.grouped && crate::has_versions(item);
    let mut unplaced: Vec<String> = items.iter().filter(versioned).filter_map(id_of).collect();
    let mut titles = HashMap::new();
    if !unplaced.is_empty() {
        let asked = unplaced.clone();
        let read = move |c: &rusqlite::Connection| {
            let title = |id: String| crate::query::title_of(c, &id).map(|title| (id, title));
            Ok(asked.into_iter().filter_map(title).collect())
        };
        titles = read_blocking(&state.read_pool, "titles", read)
            .await
            .unwrap_or_default();
        unplaced.retain(|id| !titles.contains_key(id));
    }
    let title_ids = items.iter().filter_map(|item| match versioned(&item) {
        true => titles.get(&id_of(item)?).cloned(),
        false => id_of(item),
    });
    let title_ids = title_ids.collect();
    if !unplaced.is_empty() {
        tokio::spawn(learn_versions(state.self_weak.clone(), unplaced));
    }
    (titles, title_ids)
}

/// docs/07 Several versions: finds the title each of `ids` belongs to and stores it with all its
/// versions, then has both lists read again; a lookup that places nothing new asks for nothing.
async fn learn_versions(state: Weak<MirrorState>, ids: Vec<String>) {
    let mut placed = false;
    for id in ids {
        if !wait_playback_idle(&state).await {
            return;
        }
        let Some(s) = state.upgrade() else { return };
        let sources = match s.client.get_item_by_id(&id, &["MediaSources".into()]).await {
            Ok(item) => item.media_sources,
            Err(e) => {
                tracing::warn!(error = %e, "version lookup failed");
                continue;
            }
        };
        let sources: Vec<(String, String)> = sources
            .into_iter()
            .filter_map(|source| Some((source.id?, source.name.unwrap_or_default())))
            .collect();
        let ids: Vec<String> = sources.iter().map(|(id, _)| id.clone()).collect();
        // Asked for by any version, the server's list answers with the title alone.
        let title = refetch_dtos(&state, &ids).await.unwrap_or_default();
        if let Some(title) = title.into_iter().find(crate::has_versions) {
            let title_id = title.id.map(|id| id.to_string()).unwrap_or_default();
            s.writer.upsert_items(vec![title]).await;
            placed |= s.writer.set_versions(title_id, sources).await;
        }
    }
    if let Some(s) = state.upgrade().filter(|_| placed) {
        s.request_lists_refresh();
    }
}

/// Full DTOs for `ids`, in batches yielding to playback; `None` if any batch fails.
async fn refetch_dtos(state: &Weak<MirrorState>, ids: &[String]) -> Option<Vec<BaseItemDto>> {
    let mut dtos = Vec::with_capacity(ids.len());
    for chunk in ids.chunks(WS_BATCH_SIZE) {
        if !wait_playback_idle(state).await {
            return None;
        }
        let query = ItemQuery {
            recursive: true,
            fields: item_fields(),
            limit: chunk.len() as u32,
            ids: chunk.to_vec(),
            ..ItemQuery::new()
        };
        match state.upgrade()?.client.get_items(&query).await {
            Ok(r) => dtos.extend(r.items),
            Err(e) => {
                tracing::error!(error = %e, chunk = chunk.len(), "user state: re-fetch failed; no writes");
                return None;
            }
        }
    }
    Some(dtos)
}

/// A mirror read on the blocking pool (`ReadPool::acquire` blocks); a SQLite or join error is
/// logged and yields `None`.
async fn read_blocking<T: Send + 'static>(
    pool: &Arc<crate::pool::ReadPool>,
    what: &'static str,
    read: impl FnOnce(&rusqlite::Connection) -> rusqlite::Result<T> + Send + 'static,
) -> Option<T> {
    let pool = pool.clone();
    match tokio::task::spawn_blocking(move || read(&pool.acquire())).await {
        Ok(Ok(value)) => Some(value),
        Ok(Err(e)) => {
            tracing::error!(error = %e, "{what} read failed");
            None
        }
        Err(e) => {
            tracing::error!(error = %e, "{what} read task failed");
            None
        }
    }
}

/// What a sweep found to re-fetch.
#[derive(Default)]
struct Drift {
    dtos: Vec<BaseItemDto>,
    played: usize,
    refetch: usize,
}

/// Fills `input`'s played and local sides and re-fetches the drifted rows; `None` if any step
/// fails, since a partial view reads as drift.
async fn fetch_drift(state: &Weak<MirrorState>, input: &mut UserStateInput) -> Option<Drift> {
    input.server_played = fetch_played_ids(state).await?;
    let pool = state.upgrade()?.read_pool.clone();
    input.local = read_blocking(&pool, "user state leaves", user_state::read_local_leaves).await?;
    let leaves = user_state::changed_leaves(input);
    let refetch = read_blocking(&pool, "user state parents", move |c| {
        user_state::with_parents_of(c, leaves)
    })
    .await?;
    Some(Drift {
        dtos: refetch_dtos(state, &refetch).await?,
        played: input.server_played.len(),
        refetch: refetch.len(),
    })
}

/// What a guarded watch-state write must not overwrite (docs/07 Watch state, Guards): taken before
/// any fetch, so a local write after it is never overwritten.
struct WriteGuard {
    since_ms: i64,
    /// Dashed lowercase ids of local writes the server hasn't seen yet.
    pending: HashSet<String>,
}

/// Background sync tasks only (pending provider contract).
fn write_guard(state: &Weak<MirrorState>) -> Option<WriteGuard> {
    let s = state.upgrade()?;
    Some(WriteGuard {
        since_ms: crate::writer::now_millis(),
        pending: normalized_pending(&s),
    })
}

fn normalized_pending(state: &MirrorState) -> HashSet<String> {
    state
        .local_pending_ids()
        .iter()
        .filter_map(|id| user_state::normalize_id(id))
        .collect()
}

/// The one guarded watch-state write, shared by the sweep and the warm launch's Continue Watching
/// refresh (docs/07 Watch state, Guards): `drift` rows update existing ones, `resume` rows may
/// also enter. Returns the changed ids, or `None` if the write failed or the mirror is gone.
async fn apply_guarded(
    state: &Weak<MirrorState>,
    guard: WriteGuard,
    drift: Vec<BaseItemDto>,
    resume: ResumeFetch,
) -> Option<Vec<String>> {
    let s = state.upgrade()?;
    // A hold taken mid-pass must still skip its item (`since_ms` covers only the remaining
    // writer-queue window: a new session's local write stamps updated_at). The set is keyed by item id only,
    // so a hold from another account on this server just delays that item's correction
    // by one pass.
    let mut skip = guard.pending;
    skip.extend(normalized_pending(&s));
    // Only the versioned writes clear by it, so without them an empty list stays free.
    let complete = !resume.unknown && s.grouped && s.versions.load(Ordering::Acquire);
    s.writer
        .apply_user_state(
            drift,
            resume.dtos,
            ListKind::Resume { complete },
            resume.titles,
            guard.since_ms,
            skip,
        )
        .await
}

/// Refreshes Continue Watching at launch, and after a change to a title with several versions: the
/// same guarded write as the sweep, with no drift. At launch nothing else sees a watch from
/// another device since the last one (`delta_sync` filters on metadata save time).
async fn sync_resume_guarded(state: &Weak<MirrorState>) {
    let Some(guard) = write_guard(state) else {
        return;
    };
    if let Some(resume) = fetch_resume(state).await {
        apply_guarded(state, guard, Vec::new(), resume).await;
    }
}

/// One watch-state sweep (docs/07 Watch state); returns whether every fetch succeeded, and
/// writes the resume rows even if the drift fetch fails (they need no walk to be correct).
/// Refresher task only.
async fn refresh_user_state(state: &Weak<MirrorState>, reason: UserStateReason) -> bool {
    let started = Instant::now();
    let Some(guard) = write_guard(state) else {
        return false;
    };
    let resume = fetch_resume(state).await;
    let resume_ok = resume.is_some();
    let resume = resume.unwrap_or(ResumeFetch {
        dtos: Vec::new(),
        titles: HashMap::new(),
        ids: Vec::new(),
        unknown: true,
    });
    let mut input = UserStateInput {
        server_resume: resume.ids.iter().cloned().collect(),
        pending: guard.pending.clone(),
        resume_unknown: resume.unknown,
        ..Default::default()
    };
    let drift = fetch_drift(state, &mut input).await;
    let ok = resume_ok && drift.is_some();
    let drift = drift.unwrap_or_default();

    let applied = apply_guarded(state, guard, drift.dtos, resume).await;
    let ok = ok && applied.is_some();
    let ids = applied.unwrap_or_default();
    let changed = ids.len();
    if let Some(s) = state.upgrade() {
        if any_episode(&s, ids).await {
            s.request_next_up_refresh();
        }
    }
    tracing::info!(
        "perf userState ms={} played={} refetch={} changed={changed} reason={reason:?}",
        started.elapsed().as_millis(),
        drift.played,
        drift.refetch,
    );
    ok
}

/// Whether any of `ids` is an Episode row, the only kind whose watch state moves Next Up.
async fn any_episode(state: &MirrorState, ids: Vec<String>) -> bool {
    read_blocking(&state.read_pool, "episode check", move |c| {
        Ok(crate::query::any_episode(c, &ids))
    })
    .await
    .unwrap_or(false)
}

/// "Resume + NextUp + Latest first, then breadth" -- Home is renderable as soon
/// as the first pages land. Takes a `Weak` so a dropped `Mirror` lets this abandon cleanly
/// between checkpoints instead of forcing the full sync to finish first.
///
/// RAII accounting for [`MirrorState::breadth_syncs_in_flight`]: `enter` increments, `Drop`
/// decrements on every exit path. Terminal-`Idle` sites drop it explicitly first so the
/// decrement orders before the emission.
struct BreadthSyncGuard(Weak<MirrorState>);

impl BreadthSyncGuard {
    fn enter(state: &Weak<MirrorState>) -> Option<Self> {
        let s = state.upgrade()?;
        s.breadth_syncs_in_flight.fetch_add(1, Ordering::AcqRel);
        Some(Self(Weak::clone(state)))
    }
}

impl Drop for BreadthSyncGuard {
    fn drop(&mut self) {
        if let Some(s) = self.0.upgrade() {
            s.breadth_syncs_in_flight.fetch_sub(1, Ordering::AcqRel);
        }
    }
}

/// Releases initial-sync ownership on success, fetch failure, and task cancellation.
struct InitialSyncGuard(Weak<MirrorState>);

impl Drop for InitialSyncGuard {
    fn drop(&mut self) {
        if let Some(state) = self.0.upgrade() {
            state
                .initial_sync_in_progress
                .store(false, Ordering::Release);
            state.initial_sync_done.notify_waiters();
            state.sync_activity.send_replace(SyncActivity::Idle);
        }
    }
}

pub(crate) async fn initial_sync(state: &Weak<MirrorState>) {
    // Captured before the first fetch, stamped as the delta cursor at the end (see
    // `delta_sync`): the start instant means the first delta pass re-covers whatever the
    // server saved during this walk's minutes-long run, instead of leaving a hole.
    let started_at = now_rfc3339();

    let _completion = with_upgraded!(state, |s| {
        s.initial_sync_in_progress.store(true, Ordering::Release);
        let completion = InitialSyncGuard(state.clone());
        sync_views(&s).await;
        completion
    });

    sync_resume_guarded(state).await;

    with_upgraded!(state, |s| s.request_next_up_refresh());

    // `sync_views`'s replace was fire-and-forget; wait for it to commit before reading views
    // back, or the read pool can observe zero views and skip the breadth phase.
    let views = with_upgraded!(state, |s| {
        s.writer.barrier().await;
        current_views(&s).await
    });

    for (view_id, collection_type) in views {
        if !sync_library_breadth(state, &view_id, &collection_type).await {
            // Commit earlier pages before releasing buffered events; keep cursors unchanged.
            if let Some(s) = state.upgrade() {
                s.writer.barrier().await;
            }
            return;
        }
        if collection_type == "boxsets" {
            with_upgraded!(state, |s| sync_boxsets_membership(&s, &view_id).await);
        }
    }

    with_upgraded!(state, |s| {
        if s.writer.barrier().await {
            s.writer.set_meta("last_full_sync", now_iso()).await;
            s.writer.set_meta(LAST_DELTA_SYNC_KEY, started_at).await;
        } else {
            // Never bank a cursor over a failed transaction: the next launch must reconcile
            // again.
            tracing::error!(
                "initial sync had a failed mirror write; leaving sync cursors unchanged"
            );
        }
    });
}

async fn sync_views(state: &MirrorState) {
    match state.client.get_user_views().await {
        Ok(items) => store_views(state, &items).await,
        Err(e) => tracing::error!(error = %e, "failed to fetch user views"),
    }
}

/// `/UserViews` is a complete snapshot; replacing the stored one also removes cache rows
/// belonging to revoked/deleted views in the same transaction.
async fn store_views(state: &MirrorState, items: &[BaseItemDto]) {
    let rows: Vec<crate::ViewRow> = items
        .iter()
        .filter_map(|v| {
            Some(crate::ViewRow {
                id: v.id?.to_string(),
                name: v.name.clone().unwrap_or_default(),
                collection_type: v.collection_type.map(|c| c.to_string()).unwrap_or_default(),
                item_type: v.type_.map(|t| t.to_string()).unwrap_or_default(),
            })
        })
        .collect();
    state.writer.replace_views(rows).await;
}

/// Builds a deferred [`IndexGroup`] once (docs/25 §4.8), then emits a `Refresh` so screens
/// re-query what it gates. A failed layout group (not app-wide) is marked and not retried this
/// session, so its queries run unindexed instead of a screen waiting forever (docs/32 §3); a
/// failed app-wide group stays unmarked. A no-op once built or marked.
pub(crate) async fn ensure_index_group(state: &MirrorState, group: IndexGroup) {
    if state.index_group_usable(group) {
        return;
    }
    let bits = if state.writer.build_index_group(group).await {
        &state.ready_index_groups
    } else if !group.app_wide() {
        tracing::warn!(?group, "index group unbuilt; its queries run unindexed");
        &state.failed_index_groups
    } else {
        return;
    };
    bits.fetch_or(group.bit(), Ordering::AcqRel);
    let _ = state.changes_tx.send(MirrorChange::Refresh);
}

/// Every group an empty mirror gets at open, for one that was already populated.
async fn ensure_app_wide_index_groups(state: &MirrorState) {
    for group in IndexGroup::ALL.into_iter().filter(|g| g.app_wide()) {
        ensure_index_group(state, group).await;
    }
}

/// Makes the mirror's favorite flags match the server's per-user favorites list, since
/// `delta_sync` can't see a UserData-only change: a favorite toggled on another client while
/// this one was closed would otherwise never land. Always runs after reconcile, never ahead of
/// anything Home's first frame needs; initial sync skips it (breadth DTOs carry `IsFavorite`).
/// Id-only pages; any page error or incomplete enumeration leaves the flags untouched, since
/// a partial list would clear real favorites.
pub(crate) async fn sync_favorites(state: &MirrorState) {
    const MAX_PAGES: u32 = 100;
    let mut start_index: u32 = 0;
    let mut ids: Vec<String> = Vec::new();
    let mut progress = PageProgress::new(MAX_PAGES);
    let since = crate::writer::now_millis();
    loop {
        let query = ItemQuery {
            recursive: true,
            is_favorite: Some(true),
            start_index,
            limit: ID_SWEEP_PAGE_SIZE,
            enable_images: Some(false),
            enable_user_data: Some(false),
            ..ItemQuery::new()
        };
        let result = match state.client.get_items(&query).await {
            Ok(r) => r,
            Err(e) => {
                tracing::error!(error = %e, start_index, "failed to fetch favorites page");
                return;
            }
        };
        let complete = match progress.observe(&result.items, result.total_record_count) {
            Ok(complete) => complete,
            Err(reason) => {
                tracing::warn!(
                    reason,
                    "favorites enumeration incomplete; keeping prior flags"
                );
                return;
            }
        };
        start_index += crate::count_u32(result.items.len());
        ids.extend(
            result
                .items
                .iter()
                .filter_map(|i| i.id.map(|id| id.to_string())),
        );
        if complete {
            break;
        }
    }
    state.writer.set_favorite_ids(ids, since).await;
}

/// Converts [`crate::NextUpOptions::cutoff_days`] into the RFC3339 UTC
/// instant `nextUpDateCutoff` expects: "now minus `days` days". Pure (no
/// clock dependency beyond `Utc::now()`) so the day-arithmetic itself is
/// unit-testable without a live clock.
fn next_up_date_cutoff(days: u32) -> String {
    (chrono::Utc::now() - chrono::Duration::days(i64::from(days)))
        .to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

pub(crate) async fn refresh_next_up(state: &MirrorState) {
    let options = *state
        .next_up_options
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let api_options = jellyfin_api::NextUpOptions {
        date_cutoff: options.cutoff_days.map(next_up_date_cutoff),
        enable_rewatching: options.rewatching,
    };
    // Full `item_fields()`, same as every other fetch this module persists:
    // these DTOs are upserted whole over the mirror's rows below, and a
    // field-less NextUp response omits `Overview` etc. -- which is how the
    // currently-watched episode kept losing its synopsis (round-3 item 2).
    let since = crate::writer::now_millis();
    let mut skip = normalized_pending(state);
    match state.client.get_next_up(&item_fields(), &api_options).await {
        Ok(result) => {
            let (titles, ids) = resolve_titles(state, &result.items).await;
            // docs/07 Watch state, Guards: an outcome the server hasn't seen yet stays.
            skip.extend(normalized_pending(state));
            state
                .writer
                .apply_user_state(
                    Vec::new(),
                    result.items,
                    ListKind::NextUp,
                    titles,
                    since,
                    skip,
                )
                .await;
            // Diffed against the stored list and only broadcast on an actual move (see
            // `WriteCmd::SetNextUpIds`): membership/order can change with no item DTO
            // changing, which the per-item upsert change event above can't catch.
            state.writer.set_next_up_ids(ids).await;
            // docs/32 §1.2: a moved list signals itself; an unchanged one can only end a Pending
            // row whose series was watched since the previous write.
            if let Some(previous) = state.record_next_up_write(chrono::Utc::now()) {
                if state.index_group_usable(IndexGroup::QuickView)
                    && read_blocking(&state.read_pool, "watched since", move |c| {
                        Ok(!crate::query::watched_since(c, previous, 1).is_empty())
                    })
                    .await
                    .unwrap_or(false)
                {
                    let _ = state.changes_tx.send(MirrorChange::Refresh);
                }
            }
        }
        Err(e) => tracing::error!(error = %e, "failed to fetch next up"),
    }
}

/// Full recursive paged sync of one library (view), page size 500, one writer command per
/// page (bounded transactions, incremental change-feed emission). See `browse_root_item_type`
/// for why `collection_type` is needed.
///
/// Takes a `Weak`, re-upgraded once per page, so a dropped `Mirror` is noticed between pages.
/// Returns `false` if it had to abandon this way (or on a fetch error), `true` on normal
/// completion.
///
/// Convergence (see `writer::apply_prune_library`): the complete `seen_ids` set is handed to
/// the writer as the library's new membership only on normal completion; an early `false`
/// return skips pruning since `seen_ids` would be an incomplete snapshot.
async fn sync_library_breadth(
    state: &Weak<MirrorState>,
    view_id: &str,
    collection_type: &str,
) -> bool {
    let Some(guard) = BreadthSyncGuard::enter(state) else {
        tracing::debug!(
            view_id,
            "mirror dropped before breadth sync began; abandoning"
        );
        return false;
    };
    // Marks the prune's `since_rowid` guard (docs/12; see `apply_prune_library`): snapshotted
    // before enumeration starts, so a `LibraryChanged` insert landing mid-walk always gets a
    // higher `rowid` and survives even if it missed `seen_ids`.
    let Some(s) = state.upgrade() else {
        tracing::debug!(
            view_id,
            "mirror dropped before breadth sync began; abandoning"
        );
        return false;
    };
    let breadth_started_at = max_item_rowid(&s).await;
    drop(s);
    let root_type = browse_root_item_type(collection_type);
    let view_uuid = uuid::Uuid::parse_str(view_id).ok();

    let mut start_index = 0u32;
    let mut pages_done = 0u32;
    // `TotalRecordCount` from the first page; the progress bar's denominator (None before that).
    let mut total_items: Option<u32> = None;
    let mut progress = PageProgress::new(MAX_SYNC_PAGES);
    loop {
        let Some(s) = state.upgrade() else {
            tracing::debug!(view_id, "mirror dropped mid-breadth-sync; abandoning");
            return false;
        };
        // Yield to playback: hold this walk between pages rather than competing for the
        // link. `continue` re-upgrades the Weak each poll, so a torn-down mirror still ends
        // the wait promptly.
        if s.playback_active.load(Ordering::Acquire) {
            drop(s);
            tokio::time::sleep(PLAYBACK_YIELD_POLL).await;
            continue;
        }

        // Both initial_sync's per-view loop and reconcile_view's triggered resync go
        // through here, covering all three activity sources in one place. Sent before the
        // page fetch so a poller sees Syncing for the page in flight, not the last-completed one.
        s.sync_activity.send_replace(SyncActivity::Syncing {
            library_name_or_id: view_id.to_string(),
            pages_done,
            items_done: start_index,
            total_items,
        });

        // Same "sync universe" shape as `reconcile_view`'s probes and `id_sweep_query`'s
        // enumeration -- see `library_universe_query`.
        let query = ItemQuery {
            sort_by: Some("SortName".to_string()),
            fields: item_fields(),
            start_index,
            limit: PAGE_SIZE,
            // Images and user data are what this walk exists to fetch; only
            // `id_sweep_query` turns them off.
            ..library_universe_query(view_id)
        };
        let result = match s.client.get_items(&query).await {
            Ok(r) => r,
            Err(e) => {
                tracing::error!(error = %e, view_id, start_index, "library page fetch failed");
                // Decrement before Idle: an observer reacting to Idle must already see
                // is_syncing() == false.
                drop(guard);
                s.sync_activity.send_replace(SyncActivity::Idle);
                return false;
            }
        };
        let page_len = result.items.len() as u32;
        let complete = match progress.observe(&result.items, result.total_record_count) {
            Ok(complete) => complete,
            Err(reason) => {
                tracing::warn!(
                    reason,
                    "library enumeration incomplete; keeping prior membership"
                );
                drop(guard);
                s.sync_activity.send_replace(SyncActivity::Idle);
                return false;
            }
        };
        total_items = progress.total;

        let mut items = result.items;
        flatten_root_parents_in_place(&mut items, root_type, view_uuid);
        // This recursive fetch returns every item under this library, so the whole page can
        // be stamped `library_id` in one authoritative batch (see schema.rs).
        s.writer
            .upsert_items_scoped(items, Some(view_id.to_string()))
            .await;

        pages_done += 1;
        start_index += page_len;
        if complete {
            let seen_ids = progress.ids.into_iter().map(|id| id.to_string()).collect();
            // Same-writer FIFO order (`WriteCmd::PruneLibrary`) means every id in seen_ids
            // is already committed by the time this runs.
            s.writer
                .prune_library(view_id.to_string(), seen_ids, breadth_started_at)
                .await;
            drop(guard);
            s.sync_activity.send_replace(SyncActivity::Idle);
            return true;
        }
        // `s` drops here, before the next iteration re-upgrades: the per-page liveness check.
    }
}

/// BoxSet membership isn't part of the breadth sync above (its own row is synced there, but
/// `/Items?ParentId=<view>` doesn't expand collection membership). Called once a `boxsets`
/// view's breadth sync has landed the BoxSet rows themselves.
async fn sync_boxsets_membership(state: &MirrorState, view_id: &str) {
    // The caller's breadth sync upsert was fire-and-forget; wait for it to commit before
    // querying BoxSet ids, or this races the write and finds nothing.
    state.writer.barrier().await;
    for boxset_id in current_boxset_ids(state, view_id).await {
        sync_one_boxset_membership(state, &boxset_id).await;
    }
}

/// Non-recursive `/Items?ParentId=<boxset_id>`, paged until membership is complete before
/// replacing `collection_members` once at the end. A partial replace would make
/// [`crate::query::collection_ids_containing`] report a real member as absent
/// (docs/19-detail-action-menu.md §1.1/§2.2), so any page error returns without touching
/// `collection_members`, leaving a stale-but-complete table. Also upserts every page's items,
/// since a BoxSet can reference an item not otherwise in any synced view.
pub(crate) async fn sync_one_boxset_membership(state: &MirrorState, boxset_id: &str) {
    const MAX_PAGES: u32 = 100;

    let mut start_index: u32 = 0;
    // Position counts across pages (server curation order), so members above 500 don't
    // collapse onto positions 0..PAGE_SIZE.
    let mut members: Vec<(String, i64)> = Vec::new();
    let mut progress = PageProgress::new(MAX_PAGES);

    loop {
        let query = ItemQuery {
            parent_id: Some(boxset_id.to_string()),
            fields: item_fields(),
            start_index,
            limit: PAGE_SIZE,
            ..ItemQuery::new()
        };
        let result = match state.client.get_items(&query).await {
            Ok(r) => r,
            Err(e) => {
                tracing::error!(
                    error = %e,
                    boxset_id,
                    start_index,
                    "failed to fetch boxset membership page"
                );
                return;
            }
        };

        let page_len = result.items.len();
        let complete = match progress.observe(&result.items, result.total_record_count) {
            Ok(complete) => complete,
            Err(reason) => {
                tracing::warn!(
                    reason,
                    "collection enumeration incomplete; keeping prior membership"
                );
                return;
            }
        };
        for item in &result.items {
            if let Some(id) = item.id {
                members.push((id.to_string(), members.len() as i64));
            }
        }
        state.writer.upsert_items(result.items).await;
        start_index += page_len as u32;

        if complete {
            break;
        }
    }

    drop(progress);
    state
        .writer
        .set_collection_members(boxset_id.to_string(), members)
        .await;
}

/// Ids of the `BoxSet` items synced as direct children of `view_id`.
async fn current_boxset_ids(state: &MirrorState, view_id: &str) -> Vec<String> {
    let view_id = view_id.to_string();
    read_blocking(&state.read_pool, "boxset ids", move |c| {
        c.prepare("SELECT id FROM items WHERE parent_id = ?1 AND item_type = 'BoxSet'")?
            .query_map([&view_id], |row| row.get(0))?
            .collect()
    })
    .await
    .unwrap_or_default()
}

/// Excludes `item_type = 'Channel'` rows: every caller is a per-library sync walk, and a
/// channel's content is browsed live, never mirrored.
async fn current_views(state: &MirrorState) -> Vec<(String, String)> {
    read_blocking(&state.read_pool, "views", |c| {
        c.prepare("SELECT id, collection_type FROM views WHERE item_type IS NOT 'Channel'")?
            .query_map([], |row| {
                Ok((
                    row.get(0)?,
                    row.get::<_, Option<String>>(1)?.unwrap_or_default(),
                ))
            })?
            .collect()
    })
    .await
    .unwrap_or_default()
}

fn now_iso() -> String {
    // Debugging-only metadata; Unix millis is enough, no chrono needed.
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis().to_string())
        .unwrap_or_else(|_| "0".to_string())
}

// --- WebSocket deltas ------------------------------------------------------

/// While `initial_sync_in_progress` is set, incoming `BusEvent`s are buffered here instead of
/// applied immediately, so a WS delta for an item a later breadth-sync page hasn't reached
/// yet can't be silently clobbered by that page's now-stale snapshot.
///
/// Once sync completes, the buffer replays in order, except when it overflowed
/// `WS_DELTA_BUFFER_CAP` mid-sync: then it's dropped and `reconcile_after_sync` is set
/// instead, so one `reconcile_all` cleans up rather than replaying a gap-y backlog.
async fn bus_listener(state: Weak<MirrorState>, mut bus: broadcast::Receiver<BusEvent>) {
    let mut buffer: Vec<BusEvent> = Vec::new();

    loop {
        let Some(s) = state.upgrade() else { return };

        if !s.initial_sync_in_progress.load(Ordering::Acquire) {
            if s.reconcile_after_sync.swap(false, Ordering::AcqRel) {
                tracing::info!(
                    "running a post-initial-sync reconciliation after the WS delta buffer overflowed"
                );
                reconcile_all(&s).await;
            } else if !buffer.is_empty() {
                tracing::debug!(
                    count = buffer.len(),
                    "replaying WS deltas buffered during initial sync"
                );
                for event in buffer.drain(..) {
                    apply_bus_event(&s, event).await;
                }
            }
        }

        // Clone the small `Arc<Notify>` handle (not the whole `MirrorState`)
        // and drop `s` before awaiting it below -- otherwise the `Notified`
        // future would keep the entire `MirrorState` alive for as long as
        // this task is waiting on the next bus event, which is exactly the
        // strong-reference-for-the-whole-wait problem `Weak` is here to
        // avoid. Registered *before* `drop(s)` (rather than checked only via
        // the atomic above) so a sync that completes in the gap between
        // this point and the `select!` below still wakes this task promptly
        // instead of waiting for the next bus event.
        let done = s.initial_sync_done.clone();
        let synced = done.notified();
        tokio::pin!(synced);
        drop(s);

        tokio::select! {
            biased;
            recv = bus.recv() => {
                let Some(s) = state.upgrade() else { return };
                match recv {
                    Ok(event) => {
                        if s.initial_sync_in_progress.load(Ordering::Acquire) {
                            if buffer.len() >= WS_DELTA_BUFFER_CAP {
                                tracing::warn!(
                                    buffered = buffer.len(),
                                    "WS delta buffer overflowed during initial sync; dropping it and scheduling a reconcile once sync completes"
                                );
                                buffer.clear();
                                s.reconcile_after_sync.store(true, Ordering::Release);
                            } else {
                                buffer.push(event);
                            }
                        } else {
                            apply_bus_event(&s, event).await;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(skipped)) => {
                        tracing::warn!(
                            skipped,
                            "mirror lagged behind the event bus; forcing reconciliation"
                        );
                        if s.initial_sync_in_progress.load(Ordering::Acquire) {
                            // The buffer itself may now have gaps too (we
                            // don't know what was skipped); dropping it and
                            // reconciling after sync is the same safe
                            // fallback as an outright overflow.
                            buffer.clear();
                            s.reconcile_after_sync.store(true, Ordering::Release);
                        } else {
                            reconcile_all(&s).await;
                        }
                    }
                    Err(broadcast::error::RecvError::Closed) => return,
                }
            }
            _ = &mut synced => {
                // Initial sync just completed; loop back around to drain
                // the buffer (or run the scheduled reconcile) at the top.
            }
        }
    }
}

async fn apply_bus_event(state: &MirrorState, event: BusEvent) {
    match event {
        BusEvent::Server(server_event) => apply_server_event(state, server_event).await,
        // This is the reconnect signal: delta covers the disconnected window and the
        // user-state refresher covers what delta can't (a UserData-only change this
        // session's own WS never saw).
        BusEvent::NeedsReconcile => {
            state.request_user_state_refresh(UserStateReason::Reconnect);
            // A `UserDataChanged` sent while disconnected is lost, and delta/reconcile only
            // see library items, so Next Up is asked for on every (re)connect.
            state.request_next_up_refresh();
            // The first post-launch connect's delta+reconcile would duplicate the startup
            // pass already covering the same ground while it's still running; every later
            // (re)connect always runs in full. See `MirrorState::startup_pass_active`.
            let is_first_connect = !state.first_reconcile_handled.swap(true, Ordering::AcqRel);
            if is_first_connect && state.startup_pass_active.load(Ordering::Acquire) {
                tracing::debug!(
                    "first connect's reconcile is covered by the in-progress startup pass; skipping delta+reconcile"
                );
                return;
            }
            delta_sync(state).await;
            reconcile_all(state).await;
            sync_favorites(state).await;
        }
    }
}

pub(crate) async fn apply_server_event(state: &MirrorState, event: ServerEvent) {
    match event {
        ServerEvent::LibraryChanged {
            added,
            updated,
            removed,
        } => {
            let mut changed: Vec<String> = added.into_iter().chain(updated).collect();
            changed.sort();
            changed.dedup();

            // A LibraryChanged touching a BoxSet needs its membership re-fetched; the item
            // upsert above only refreshes the BoxSet's own row.
            let mut changed_boxset_ids: Vec<String> = Vec::new();
            for chunk in changed.chunks(WS_BATCH_SIZE) {
                let items = fetch_and_upsert_ids(state, chunk.to_vec()).await;
                changed_boxset_ids.extend(items.iter().filter_map(|item| {
                    (item.type_ == Some(BaseItemKind::BoxSet))
                        .then(|| item.id.map(|id| id.to_string()))
                        .flatten()
                }));
            }

            if !removed.is_empty() {
                state.writer.remove_items(removed).await;
            }

            if !changed_boxset_ids.is_empty() {
                // Wait for the BoxSet rows to commit first, so the row always lands before
                // its membership does.
                state.writer.barrier().await;
                for boxset_id in changed_boxset_ids {
                    sync_one_boxset_membership(state, &boxset_id).await;
                }
            }

            if !changed.is_empty() {
                // Next Up shifts whenever library contents change; cheap to refresh
                // opportunistically. Wait for the upserts above to commit first.
                state.writer.barrier().await;
                state.request_lists_refresh();
            }
        }
        ServerEvent::UserDataChanged { item_userdata } => {
            let ids: Vec<String> = item_userdata.iter().map(|(id, _)| id.clone()).collect();
            state.writer.apply_user_data(item_userdata).await;
            // A watch on another device moves Next Up; a movie's never does.
            if any_episode(state, ids).await {
                state.request_next_up_refresh();
            }
        }
        ServerEvent::ForceKeepAlive
        | ServerEvent::SyncPlay(_)
        | ServerEvent::Remote(_)
        | ServerEvent::Ignored(_) => {}
    }
}

/// Fetches and upserts a batch of items by id, returning what was fetched (the caller
/// notices any BoxSets). Unlike a breadth-sync page, a `LibraryChanged` batch can span
/// several libraries, so each item's `library_id` is resolved individually (see
/// `resolve_library_ids_for_changed_items`).
pub(crate) async fn fetch_and_upsert_ids(
    state: &MirrorState,
    ids: Vec<String>,
) -> Vec<BaseItemDto> {
    if ids.is_empty() {
        return Vec::new();
    }
    let query = ItemQuery {
        recursive: true,
        fields: item_fields(),
        limit: ids.len() as u32,
        ids,
        ..ItemQuery::new()
    };
    match state.client.get_items(&query).await {
        Ok(result) => {
            upsert_cross_library_items(state, &result.items).await;
            result.items
        }
        Err(e) => {
            tracing::error!(error = %e, "failed to fetch changed items by id");
            Vec::new()
        }
    }
}

/// Upserts a batch of items that may span several libraries: resolves each item's owning
/// view id individually, groups by it (including a "still unresolved" `None` group), and
/// sends each same-library subgroup as one `upsert_items_scoped` call. Extracted so
/// [`delta_sync`] can reuse it: a `minDateLastSaved` page is keyed on a timestamp, not a
/// parent, so `sync_library_breadth`'s "stamp the whole page with one view id" shortcut is
/// wrong for it.
///
/// Returns whether any subgroup actually changed a row -- see `delta_pass`'s use of this to
/// decide whether re-fetching Next Up is worth it, instead of the server's raw
/// `minDateLastSaved` match count, which a metadata-only re-save can satisfy with nothing the
/// no-op comparison lets through.
async fn upsert_cross_library_items(state: &MirrorState, items: &[BaseItemDto]) -> bool {
    if items.is_empty() {
        return false;
    }
    let library_ids = resolve_library_ids_for_changed_items(state, items).await;
    let mut groups: std::collections::HashMap<Option<String>, Vec<BaseItemDto>> =
        std::collections::HashMap::new();
    for (item, library_id) in items.iter().cloned().zip(library_ids) {
        groups.entry(library_id).or_default().push(item);
    }
    // Same root-type parent flattening as `sync_library_breadth` (see `browse_root_item_type`):
    // without forcing a root-level item's `parent_id` onto the view id, `children(view_id)`
    // never lists it (root-level series vanish from their library grid).
    let views = current_views(state).await;
    for (library_id, group_items) in groups.iter_mut() {
        let Some(library_id) = library_id else {
            continue;
        };
        let Some((_, collection_type)) = views.iter().find(|(id, _)| id == library_id) else {
            continue;
        };
        let root_type = browse_root_item_type(collection_type);
        let view_uuid = uuid::Uuid::parse_str(library_id).ok();
        flatten_root_parents_in_place(group_items, root_type, view_uuid);
    }
    let mut any_changed = false;
    for (library_id, group_items) in groups {
        let changed = state
            .writer
            .upsert_items_scoped_reporting(group_items, library_id)
            .await;
        any_changed |= !changed.is_empty();
    }
    any_changed
}

/// Resolves each item's owning library id purely from already-synced rows, no network calls.
/// Tries `series_id`, then `season_id`, then `parent_id`, then the item's own row, in that order.
/// `None` for a brand new root-level item with nothing local to walk to.
async fn resolve_library_ids_via_ancestors(
    state: &MirrorState,
    items: &[BaseItemDto],
) -> Vec<Option<String>> {
    let pool = state.read_pool.clone();
    let candidates: Vec<Vec<String>> = items
        .iter()
        .map(|item| {
            [
                item.series_id.map(|u| u.to_string()),
                item.season_id.map(|u| u.to_string()),
                item.parent_id.map(|u| u.to_string()),
                item.id.map(|u| u.to_string()),
            ]
            .into_iter()
            .flatten()
            .collect()
        })
        .collect();

    tokio::task::spawn_blocking(move || {
        let conn = pool.acquire();
        candidates
            .into_iter()
            .map(|ancestor_ids| {
                ancestor_ids.into_iter().find_map(|ancestor_id| {
                    conn.query_row(
                        "SELECT library_id FROM items WHERE id = ?1",
                        [&ancestor_id],
                        |row| row.get::<_, Option<String>>(0),
                    )
                    .ok()
                    .flatten()
                })
            })
            .collect()
    })
    .await
    .unwrap_or_else(|e| {
        tracing::error!(error = %e, "resolve_library_ids_via_ancestors task panicked");
        items.iter().map(|_| None).collect()
    })
}

/// After the local lookup above, anything still unresolved is probed against each known
/// library's recursive membership, in [`WS_BATCH_SIZE`] batches that keep the request line
/// under a server's limit, and stops once everything's resolved.
async fn resolve_library_ids_for_changed_items(
    state: &MirrorState,
    items: &[BaseItemDto],
) -> Vec<Option<String>> {
    let mut resolved = resolve_library_ids_via_ancestors(state, items).await;
    if !resolved.iter().any(Option::is_none) {
        return resolved;
    }

    let ids: Vec<Option<String>> = items.iter().map(|i| i.id.map(|u| u.to_string())).collect();

    for (view_id, _) in current_views(state).await {
        let unresolved_ids: Vec<String> = ids
            .iter()
            .zip(&resolved)
            .filter_map(|(id, lib)| lib.is_none().then(|| id.clone()).flatten())
            .collect();
        if unresolved_ids.is_empty() {
            break;
        }

        for chunk in unresolved_ids.chunks(WS_BATCH_SIZE) {
            let query = ItemQuery {
                parent_id: Some(view_id.clone()),
                recursive: true,
                ids: chunk.to_vec(),
                limit: chunk.len() as u32,
                ..ItemQuery::new()
            };
            match state.client.get_items(&query).await {
                Ok(result) => {
                    for found in &result.items {
                        let Some(found_id) = found.id.map(|u| u.to_string()) else {
                            continue;
                        };
                        if let Some(pos) = ids
                            .iter()
                            .position(|id| id.as_deref() == Some(found_id.as_str()))
                        {
                            if resolved[pos].is_none() {
                                resolved[pos] = Some(view_id.clone());
                            }
                        }
                    }
                }
                Err(e) => tracing::error!(
                    error = %e,
                    view_id,
                    "failed to probe view membership for unresolved changed items"
                ),
            }
        }
    }
    resolved
}

// --- Incremental delta sync -------------------------------------------------

/// Current UTC instant in the RFC 3339 shape `minDateLastSaved` accepts. Second granularity
/// is deliberate: the cursor is only ever compared with a 5-minute overlap slack applied.
fn now_rfc3339() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

/// Pure cursor arithmetic, unit-testable without the network/DB glue: the stored cursor
/// minus [`DELTA_OVERLAP_SLACK`] is what the next query asks the server for. `None` if the
/// stored cursor isn't a timestamp we wrote.
pub(crate) fn delta_query_since(cursor: &str) -> Option<String> {
    let parsed = chrono::DateTime::parse_from_rfc3339(cursor).ok()?;
    Some(
        (parsed.with_timezone(&chrono::Utc) - DELTA_OVERLAP_SLACK)
            .to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
    )
}

/// Incremental delta sync: one small recursive `/Items` query for everything the server has
/// added or updated since the stored cursor, upserted straight into the mirror. Covers what
/// WS `LibraryChanged` misses while disconnected, and what `reconcile_view`'s count/newest-id
/// probes miss entirely (an in-place update, e.g. a resolution upgrade, changes neither).
/// `minDateLastSaved` answers both in one request (see `ItemQuery::min_date_last_saved`).
///
/// Cursor rule: never move the cursor past a change not yet stored. The server never
/// returns `DateLastSaved` on an item, so the cursor can't be derived from the response --
/// instead, capture the client's clock once before the first request, and only on full
/// success store that captured instant (never "now at the end", which would skip changes
/// made during the pass). Any page error leaves the cursor unwritten, so a partial pass is
/// redone in full. The captured instant is a client reading, so [`DELTA_OVERLAP_SLACK`]
/// absorbs client-ahead-of-server clock skew; every write here is an idempotent upsert, so
/// re-fetching the overlap is free. An empty response still advances the cursor like any
/// other success.
///
/// Does not cover deletions (no `DateLastSaved` moves when an item is removed) -- that stays
/// [`reconcile_view`]'s job, run after delta at every trigger.
///
/// Single-flight, same pattern as [`reconcile_all`]: a trigger arriving mid-pass sets
/// `delta_pending` and the running pass reruns once, deferred rather than lost.
pub(crate) async fn delta_sync(state: &MirrorState) {
    // Initial sync owns first population and the first cursor stamp; running a delta
    // alongside it would duplicate work and race that stamp.
    if state.initial_sync_in_progress.load(Ordering::Acquire) {
        tracing::debug!("initial sync in progress; skipping delta sync");
        return;
    }
    if state.delta_in_progress.swap(true, Ordering::AcqRel) {
        tracing::debug!("delta sync already in progress; deferring this trigger");
        state.delta_pending.store(true, Ordering::Release);
        return;
    }
    loop {
        delta_pass(state).await;
        if !state.delta_pending.swap(false, Ordering::AcqRel) {
            break;
        }
        tracing::debug!("rerunning delta sync for a trigger deferred mid-pass");
    }
    state.delta_in_progress.store(false, Ordering::Release);
}

/// One delta pass. See [`delta_sync`] for the cursor rule; the single-flight guard lives in
/// the caller.
async fn delta_pass(state: &MirrorState) {
    let cursor = read_mirror_meta(state, LAST_DELTA_SYNC_KEY).await;
    let Some(cursor) = cursor else {
        // No cursor (a pre-delta-sync mirror, or a meta row lost to a schema reset):
        // adopt "now" rather than the epoch, which would return the entire library.
        // Older changes are covered by whatever populated the mirror plus reconcile's
        // backstop; everything from here on is covered by delta.
        let now = now_rfc3339();
        tracing::info!(cursor = %now, "no delta cursor yet; adopting the current instant");
        state.writer.set_meta(LAST_DELTA_SYNC_KEY, now).await;
        return;
    };
    let Some(since) = delta_query_since(&cursor) else {
        // Corrupted/foreign value; re-stamp "now" (same recovery as the missing-cursor
        // arm) rather than wedging delta forever on an unparseable value.
        tracing::warn!(cursor = %cursor, "delta cursor is not a timestamp; resetting it to now");
        state
            .writer
            .set_meta(LAST_DELTA_SYNC_KEY, now_rfc3339())
            .await;
        return;
    };

    // Captured before the first request goes out -- see the cursor rule.
    let pass_started_at = now_rfc3339();

    let mut start_index = 0u32;
    let mut total_seen = 0usize;
    let mut any_changed = false;
    let mut progress = PageProgress::new(MAX_SYNC_PAGES);
    loop {
        // Yield to playback like `sync_library_breadth`: a delta is normally tiny, but one
        // after a bulk server-side metadata refresh can be many pages.
        while state.playback_active.load(Ordering::Acquire) {
            tokio::time::sleep(PLAYBACK_YIELD_POLL).await;
        }

        let query = ItemQuery {
            // No parent_id: one query covers every library; upsert_cross_library_items
            // resolves each item back to its own library.
            recursive: true,
            // Stable page ordering: an unspecified default order can skip rows when paged.
            sort_by: Some("SortName".to_string()),
            fields: item_fields(),
            start_index,
            limit: PAGE_SIZE,
            min_date_last_saved: Some(since.clone()),
            ..ItemQuery::new()
        };
        let result = match state.client.get_items(&query).await {
            Ok(r) => r,
            Err(e) => {
                // Returns without writing the cursor: partial progress is never banked.
                tracing::error!(error = %e, since = %since, start_index, "delta sync page failed");
                return;
            }
        };
        let page_len = result.items.len() as u32;
        let complete = match progress.observe(&result.items, result.total_record_count) {
            Ok(complete) => complete,
            Err(reason) => {
                tracing::warn!(reason, "delta enumeration incomplete; cursor unchanged");
                return;
            }
        };

        total_seen += result.items.len();
        any_changed |= upsert_cross_library_items(state, &result.items).await;

        start_index += page_len;
        if complete {
            break;
        }
    }

    drop(progress);
    if total_seen > 0 {
        tracing::info!(
            changed = total_seen,
            since = %since,
            "delta sync applied server-side changes"
        );
    }
    if any_changed {
        // Same rationale as the WS LibraryChanged path: Next Up shifts whenever library
        // contents actually move. Gated on `any_changed`, not `total_seen`: a
        // `minDateLastSaved` match the no-op comparison then discarded (a metadata-only
        // re-save, nothing a user would see move) must not re-fetch and re-broadcast Next Up
        // for no visible reason. Barrier first so its upsert can't race a still-in-flight page.
        state.writer.barrier().await;
        state.request_lists_refresh();
    }

    if !state.writer.barrier().await {
        tracing::error!(since = %since, "delta sync had a failed mirror write; cursor not advanced");
        return;
    }
    state
        .writer
        .set_meta(LAST_DELTA_SYNC_KEY, pass_started_at)
        .await;
}

/// Reads one `meta` value off the read pool. Barriers first so a caller's own recent `set_meta`
/// is visible.
async fn read_mirror_meta(state: &MirrorState, key: &'static str) -> Option<String> {
    state.writer.barrier().await;
    read_blocking(&state.read_pool, key, |c| {
        Ok(crate::schema::read_meta(c, key))
    })
    .await
    .flatten()
}

// --- Reconciliation ---------------------------------------------------------

/// Pure decision: does this library need a resync? Split out so it's directly unit-testable.
pub(crate) fn needs_resync(
    local_count: i64,
    server_count: i32,
    local_newest_date_created: Option<&str>,
    server_date_last_media_added: Option<&str>,
) -> bool {
    if i64::from(server_count) != local_count {
        return true;
    }
    match (local_newest_date_created, server_date_last_media_added) {
        (Some(local), Some(server)) => local < server,
        (None, Some(_)) => true,
        _ => false,
    }
}

/// Cap on concurrent `reconcile_view` calls within one pass. Strictly sequential used to
/// turn a many-library server's startup reconcile into seconds of Home cold-start dead time;
/// unbounded concurrency would be rude to a small server, so this bounds the fan-out instead.
const RECONCILE_CONCURRENCY: usize = 4;

/// Two concurrent reconcile passes (startup racing `reconcile_timer`'s first tick) could
/// each independently decide "resync" for the same library, streaming its metadata twice.
/// Single-flight guard: a pass that finds another running sets a pending flag and returns;
/// the running pass reruns once on completion, so a mid-pass trigger is deferred, not lost.
async fn reconcile_all(state: &MirrorState) {
    if state.reconcile_in_progress.swap(true, Ordering::AcqRel) {
        tracing::debug!("reconcile already in progress; deferring this trigger");
        state.reconcile_pending.store(true, Ordering::Release);
        return;
    }
    loop {
        let views = match state.client.get_user_views().await {
            Ok(v) => v,
            Err(e) => {
                tracing::error!(error = %e, "reconciliation: failed to fetch views");
                break;
            }
        };
        // docs/13: the menu's library list follows server changes live.
        store_views(state, &views).await;
        // `reconcile_view` swallows/logs its own errors, so a slow or failing view can't
        // abort the others; each runs independently up to RECONCILE_CONCURRENCY at a time.
        // A `Channel` view is browsed live, never mirrored, so skip it explicitly here
        // rather than relying on `item_types_for_collection`'s `collection_type`-keyed
        // backstop, which every Channel view leaves empty same as other unsupported kinds.
        stream::iter(views)
            .filter(|view| {
                let is_channel = view.type_ == Some(BaseItemKind::Channel);
                async move { !is_channel }
            })
            .for_each_concurrent(RECONCILE_CONCURRENCY, |view| async move {
                reconcile_view(state, &view).await;
            })
            .await;
        if !state.reconcile_pending.swap(false, Ordering::AcqRel) {
            break;
        }
        tracing::debug!("rerunning reconcile for a trigger deferred mid-pass");
    }
    state.reconcile_in_progress.store(false, Ordering::Release);
}

async fn reconcile_view(state: &MirrorState, view: &BaseItemDto) {
    let Some(view_id) = view.id.map(|u| u.to_string()) else {
        return;
    };
    let collection_type = view
        .collection_type
        .map(|c| c.to_string())
        .unwrap_or_default();
    let item_types = crate::item_types_for_collection(&collection_type);
    if item_types.is_empty() {
        return;
    }

    // A recursive query restricted to `includeItemTypes=Episode` excludes virtual
    // (unaired/missing) placeholder episodes on a live server, while `sync_library_breadth`'s
    // unrestricted fetch includes them -- an unconfirmed server-side default. Rather than pin
    // this to that behavior, the probe below uses the same "sync universe" shape as
    // `sync_library_breadth`'s own query -- see `library_universe_query`. `local_summary`
    // mirrors this by counting every item type under the library, matching what
    // `sync_library_breadth` actually persists.
    let query = ItemQuery {
        limit: 1,
        ..library_universe_query(&view_id)
    };
    let server_count = match state.client.get_items(&query).await {
        Ok(r) => r.total_record_count.unwrap_or(0),
        Err(e) => {
            tracing::error!(error = %e, view_id, "reconciliation: failed to fetch item count");
            return;
        }
    };
    // Some servers return `DateLastMediaAdded` as the DateTime.MinValue sentinel
    // ("0001-01-01T00:00:00") when the field isn't populated; map it to `None` rather than
    // let the date branch compare against year 1 forever.
    let server_newest = view
        .date_last_media_added
        .map(|d| d.to_rfc3339())
        .filter(|d| !d.starts_with("0001-"));

    let (local_count, local_newest) = local_summary(state, &view_id, item_types).await;

    let mut resync = needs_resync(
        local_count,
        server_count,
        local_newest.as_deref(),
        server_newest.as_deref(),
    );

    // Third probe -- newest-ids presence. The two probes above are blind to a real item
    // silently replacing a virtual placeholder (count-neutral, and the date branch may be
    // unavailable too). When the cheap probes say "in sync", fetch the server's 20 newest
    // items and check each id exists locally; any absent id is drift by definition. 20 deep
    // means a missed swap stays detectable until 20 newer items arrive, which are themselves
    // count/WS-detectable and trigger the resync that repairs everything.
    let mut newest_ids_missing = false;
    if !resync {
        // Same "sync universe" shape as the count probe above -- see `library_universe_query`.
        let newest_query = ItemQuery {
            sort_by: Some("DateCreated".to_string()),
            sort_order: Some("Descending".to_string()),
            limit: 20,
            ..library_universe_query(&view_id)
        };
        match state.client.get_items(&newest_query).await {
            Ok(r) => {
                let ids: Vec<String> = r
                    .items
                    .iter()
                    .filter_map(|i| i.id.map(|u| u.to_string()))
                    .collect();
                newest_ids_missing = !local_ids_all_present(state, &ids).await;
                if newest_ids_missing {
                    resync = true;
                }
            }
            Err(e) => {
                tracing::warn!(error = %e, view_id, "reconciliation: newest-ids probe failed");
            }
        }
    }
    // Logged every pass, not only on mismatch, so "reconcile never ran" and "reconcile ran
    // and found nothing" stay distinguishable.
    tracing::info!(
        view_id,
        server_count,
        local_count,
        local_newest = local_newest.as_deref().unwrap_or("-"),
        server_newest = server_newest.as_deref().unwrap_or("-"),
        newest_ids_missing,
        resync,
        "reconcile decision"
    );
    if resync {
        match reconcile_sweep(state, &view_id, &collection_type).await {
            Some(outcome) => {
                tracing::info!(
                    view_id,
                    server_count,
                    local_count,
                    server_ids = outcome.server_ids,
                    orphans_removed = outcome.orphans_removed,
                    missing_fetched = outcome.missing_fetched,
                    "reconciliation mismatch; id sweep converged the library"
                );
                // Same post-resync side effect the full breadth walk had: a boxsets
                // library's membership needs its own re-fetch per BoxSet regardless of how
                // the row set itself converged.
                if collection_type == "boxsets" {
                    sync_boxsets_membership(state, &view_id).await;
                }
            }
            None => {
                // No fallback to the full breadth walk (see reconcile_sweep): the mirror
                // keeps its last-good state and the mismatch stands until the next tick.
                tracing::warn!(
                    view_id,
                    server_count,
                    local_count,
                    "reconciliation mismatch; id sweep failed, keeping mirror state for the \
                     next reconcile pass"
                );
            }
        }
    }
}

/// Outcome of one successful [`reconcile_sweep`], for the log line that
/// replaced the old "resyncing library" one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SweepOutcome {
    /// Ids the server's enumeration returned for this library.
    server_ids: usize,
    /// Local rows the sweep pruned (present locally, gone server-side).
    orphans_removed: usize,
    /// Full DTOs fetched and upserted (present server-side, absent locally).
    missing_fetched: usize,
}

/// ID-level reconciliation sweep: what a `reconcile_view` mismatch runs instead of a full
/// breadth resync, to shed a handful of stale rows without re-downloading the whole library.
///
///   1. Enumerate the library's ids with a byte-stripped version of the breadth walk's
///      query ([`id_sweep_query`]).
///   2. Diff against the mirror's own id set for that library ([`local_library_ids`]).
///   3. Fetch full DTOs for only the missing ids, in [`WS_BATCH_SIZE`] chunks.
///   4. Prune the orphans through the same
///      [`WriterHandle::prune_library`](crate::writer::WriterHandle::prune_library) call the
///      breadth walk uses, with the enumerated server id set as `keep_ids`.
///
/// Step 4 is `prune_library`, not `remove_items`, so it only touches rows stamped
/// `library_id = <this view>` -- an item merely referenced by this library's collections but
/// owned elsewhere is out of reach, and a genuine orphan's `collection_members` rows drop
/// with it in the same transaction, inheriting the breadth walk's deletion semantics
/// exactly. `keep_ids` is diffed against committed state inside the writer's own
/// transaction, not the possibly-stale read this function uses for its counters.
///
/// Every network step is fail-closed with all reads before any deletion: a failed page or
/// chunk returns `None` having pruned nothing, leaving the mismatch standing for the next
/// tick. No fallback to the full breadth walk -- that would reintroduce the exact resync
/// this exists to avoid, on the flaky-link path where it's least affordable. Upserts from an
/// earlier, successful chunk are left in place (idempotent, id-keyed, additive), same
/// posture as [`delta_pass`].
///
/// Held to the same concurrency contracts as the breadth walk it replaces: a
/// [`BreadthSyncGuard`] covers the whole sweep, `playback_active` is honored between every
/// page/chunk, and `SyncActivity::Syncing` is emitted per page/chunk. The single-flight
/// `reconcile_in_progress`/`reconcile_pending` pair lives one level up in [`reconcile_all`].
async fn reconcile_sweep(
    state: &MirrorState,
    view_id: &str,
    collection_type: &str,
) -> Option<SweepOutcome> {
    let Some(guard) = BreadthSyncGuard::enter(&state.self_weak) else {
        tracing::debug!(view_id, "mirror dropped before the reconcile sweep began");
        return None;
    };
    let outcome = reconcile_sweep_inner(state, view_id, collection_type).await;
    // Decrement before Idle on every exit path, same pair as sync_library_breadth's.
    drop(guard);
    state.sync_activity.send_replace(SyncActivity::Idle);
    outcome
}

/// The sweep proper, split out so the guard-drop/terminal-`Idle` pair wraps every `return`
/// in one place rather than being repeated at each early exit.
async fn reconcile_sweep_inner(
    state: &MirrorState,
    view_id: &str,
    collection_type: &str,
) -> Option<SweepOutcome> {
    // Marks the prune's `since_rowid` guard (docs/12; see `apply_prune_library`): snapshotted
    // before enumeration starts, so a `LibraryChanged` insert landing mid-sweep always gets a
    // higher `rowid` and survives even if it missed `server_ids`.
    let sweep_started_at = max_item_rowid(state).await;

    // --- 1. Enumerate the server's ids for this library ------------------
    let mut start_index = 0u32;
    let mut pages_done = 0u32;
    let mut total_items: Option<u32> = None;
    let mut progress = PageProgress::new(MAX_SYNC_PAGES);
    loop {
        // Yield to playback like `sync_library_breadth`; an ids page is small, but "small"
        // is relative to a stream buffering on the same constrained link.
        while state.playback_active.load(Ordering::Acquire) {
            tokio::time::sleep(PLAYBACK_YIELD_POLL).await;
        }
        // Sent before the fetch, so a poller sees the page currently in flight.
        state.sync_activity.send_replace(SyncActivity::Syncing {
            library_name_or_id: view_id.to_string(),
            pages_done,
            items_done: start_index,
            total_items,
        });

        let result = match state
            .client
            .get_items(&id_sweep_query(view_id, start_index))
            .await
        {
            Ok(r) => r,
            Err(e) => {
                tracing::error!(
                    error = %e, view_id, start_index,
                    "reconcile sweep: id enumeration page failed"
                );
                return None;
            }
        };
        let page_len = result.items.len() as u32;
        let complete = match progress.observe(&result.items, result.total_record_count) {
            Ok(complete) => complete,
            Err(reason) => {
                tracing::warn!(
                    reason,
                    "reconcile enumeration incomplete; keeping prior membership"
                );
                return None;
            }
        };
        total_items = progress.total;

        pages_done += 1;
        start_index += page_len;
        if complete {
            break;
        }
    }
    let server_ids: Vec<String> = progress.ids.into_iter().map(|id| id.to_string()).collect();

    // --- 2. Diff against the mirror's id set for this library -------------
    // `None` = the read failed; treat as a failed sweep, not "the mirror is empty"
    // (which would prune the entire library).
    let local_ids = local_library_ids(state, view_id).await?;
    let server_set: std::collections::HashSet<&str> =
        server_ids.iter().map(String::as_str).collect();
    let orphans = local_ids
        .iter()
        .filter(|id| !server_set.contains(id.as_str()))
        .count();
    let missing: Vec<String> = server_ids
        .iter()
        .filter(|id| !local_ids.contains(*id))
        .cloned()
        .collect();
    drop(server_set);

    // --- 3. Fetch full DTOs for JUST the missing ids ----------------------
    let root_type = browse_root_item_type(collection_type);
    let view_uuid = uuid::Uuid::parse_str(view_id).ok();
    let mut missing_fetched = 0usize;
    for (chunk_index, chunk) in missing.chunks(WS_BATCH_SIZE).enumerate() {
        while state.playback_active.load(Ordering::Acquire) {
            tokio::time::sleep(PLAYBACK_YIELD_POLL).await;
        }
        // The denominator switches to the missing set here, so the progress bar stays
        // meaningful through the phase that actually moves bytes.
        state.sync_activity.send_replace(SyncActivity::Syncing {
            library_name_or_id: view_id.to_string(),
            pages_done: pages_done + chunk_index as u32,
            items_done: missing_fetched as u32,
            total_items: Some(missing.len() as u32),
        });

        let query = ItemQuery {
            recursive: true,
            fields: item_fields(),
            limit: chunk.len() as u32,
            ids: chunk.to_vec(),
            ..ItemQuery::new()
        };
        let result = match state.client.get_items(&query).await {
            Ok(r) => r,
            Err(e) => {
                tracing::error!(
                    error = %e, view_id, chunk = chunk.len(),
                    "reconcile sweep: by-ids fetch of missing items failed"
                );
                return None;
            }
        };
        let mut items = result.items;
        // Same browse-flattening as the breadth walk (see `flatten_root_parents_in_place`).
        flatten_root_parents_in_place(&mut items, root_type, view_uuid);
        missing_fetched += items.len();
        // Scoped to this view: these ids came from this library's own recursive
        // enumeration, attributable the same way a breadth-sync page is.
        state
            .writer
            .upsert_items_scoped(items, Some(view_id.to_string()))
            .await;
    }

    // --- 4. Prune the orphans (last: nothing is deleted until every fetch
    // above has succeeded) -------------------------------------------------
    let server_id_count = server_ids.len();
    if orphans > 0 {
        // Same-writer FIFO order means every id in server_ids is already committed. Skipped
        // outright when nothing drifted: apply_prune_library reads every row's blob otherwise.
        state
            .writer
            .prune_library(view_id.to_string(), server_ids, sweep_started_at)
            .await;
    }

    Some(SweepOutcome {
        server_ids: server_id_count,
        orphans_removed: orphans,
        missing_fetched,
    })
}

/// One enumeration page of [`reconcile_sweep`]: same "sync universe" shape as
/// `sync_library_breadth`'s query -- see `library_universe_query` -- stripped of every byte
/// that isn't needed to learn an id.
///
/// Used only as a set of ids, never written to the mirror: `enableUserData=false` would make
/// every item look unplayed to `rows::extract_columns`. The sweep re-fetches full DTOs for
/// the ids it actually stores.
fn id_sweep_query(view_id: &str, start_index: u32) -> ItemQuery {
    ItemQuery {
        sort_by: Some("SortName".to_string()),
        start_index,
        limit: ID_SWEEP_PAGE_SIZE,
        enable_images: Some(false),
        enable_user_data: Some(false),
        ..library_universe_query(view_id)
    }
}

/// Highest `rowid` currently in `items`, or 0 if empty -- snapshotted before a breadth walk
/// or sweep starts enumerating, so `apply_prune_library`'s `since_rowid` guard can tell a
/// concurrent `LibraryChanged` insert (a strictly higher `rowid`, SQLite's own monotonic
/// counter) from a pre-existing orphan (docs/12). Barriered like `local_library_ids`, and
/// unscoped by `library_id`: a mark that's too high (from another library's concurrent
/// insert) only ever makes the guard more conservative, never less.
async fn max_item_rowid(state: &MirrorState) -> i64 {
    state.writer.barrier().await;
    read_blocking(&state.read_pool, "max item rowid", |c| {
        c.query_row("SELECT COALESCE(MAX(rowid), 0) FROM items", [], |row| {
            row.get(0)
        })
    })
    .await
    // No mark: the guard is off for this pass.
    .unwrap_or(i64::MAX)
}

/// Every id the mirror currently holds for one library, the same `library_id` scoping
/// `local_summary`/`prune_library` use. `None` on a read failure, treated as "sweep failed,
/// keep state" rather than an empty mirror (which would prune everything).
///
/// Barriers first so a write this reconcile pass already enqueued is visible, not read
/// stale. `idx_items_latest_virtual`'s leading `library_id` makes this an
/// index range scan.
async fn local_library_ids(
    state: &MirrorState,
    view_id: &str,
) -> Option<std::collections::HashSet<String>> {
    state.writer.barrier().await;
    let view_id = view_id.to_string();
    read_blocking(&state.read_pool, "local library ids", move |c| {
        c.prepare("SELECT id FROM items WHERE library_id = ?1")?
            .query_map([&view_id], |row| row.get(0))?
            .collect()
    })
    .await
}

/// Newest-ids presence probe helper: true iff EVERY id is already a row in
/// `items`. Indexed primary-key lookups (one `IN` list of at most 20 ids). An empty
/// id list is trivially "all present" (a server returning zero items for
/// the newest-20 query has nothing to be missing).
async fn local_ids_all_present(state: &MirrorState, ids: &[String]) -> bool {
    if ids.is_empty() {
        return true;
    }
    let ids = ids.to_vec();
    read_blocking(&state.read_pool, "newest-ids presence", move |c| {
        let sql = format!(
            "SELECT COUNT(*) FROM items WHERE id IN ({})",
            crate::query::marks(ids.len())
        );
        let params = rusqlite::params_from_iter(&ids);
        let found: i64 = c.query_row(&sql, params, |row| row.get(0))?;
        Ok(found as usize == ids.len())
    })
    .await
    // Fail open: a broken read must not force resync loops.
    .unwrap_or(true)
}

/// Scoped by `library_id = view_id`, not just `item_type`, or two libraries sharing a
/// `collection_type` would compare the server's per-library count against a local count
/// summed across both, permanently mismatching one and masking drift in the other.
///
/// Two aggregates, scoped differently within the same `WHERE library_id = ?`
/// (`idx_items_latest_virtual` covers every column referenced, keeping this index-only):
/// - `COUNT(*)` covers every item type under this library, matching `reconcile_view`'s
///   unrestricted server-count probe -- neither side filters by type, so the two counts are
///   provably the same universe.
/// - `MAX(date_created)` stays scoped to `item_types` and excludes `is_virtual` rows: a
///   virtual placeholder's `DateCreated` (its local metadata-refresh time, unrelated to real
///   media) can exceed the server's `DateLastMediaAdded` (real media only), permanently
///   poisoning the date check into a false "up to date".
async fn local_summary(
    state: &MirrorState,
    view_id: &str,
    item_types: &[&str],
) -> (i64, Option<String>) {
    let view_id = view_id.to_string();
    let item_types: Vec<String> = item_types.iter().map(|s| s.to_string()).collect();
    read_blocking(&state.read_pool, "local summary", move |c| {
        let sql = format!(
            "SELECT COUNT(*), \
                    MAX(CASE WHEN item_type IN ({}) AND is_virtual = 0 \
                             THEN date_created END) \
             FROM items WHERE library_id = ?",
            crate::query::marks(item_types.len())
        );
        let params = rusqlite::params_from_iter(item_types.iter().chain([&view_id]));
        c.query_row(&sql, params, |row| Ok((row.get(0)?, row.get(1)?)))
    })
    .await
    .unwrap_or_default()
}

/// After a freeze the timer owes one late tick, not a burst of back-to-back passes.
fn reconcile_interval() -> tokio::time::Interval {
    let mut interval = tokio::time::interval(RECONCILE_INTERVAL);
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    interval
}

/// `spawn`'s `needs_initial_sync = false` branch already calls `reconcile_all` once before
/// this timer's first tick fires; this timer is purely the backstop for whatever the
/// startup call, WS `LibraryChanged`, and the reconnect `NeedsReconcile` signal all miss.
/// Dormant while `presence` reads `Background` (docs/07 Watch state).
async fn reconcile_timer(
    state: Weak<MirrorState>,
    mut presence: tokio::sync::watch::Receiver<crate::AppPresence>,
) {
    let mut interval = reconcile_interval();
    interval.tick().await; // first tick is immediate; startup already reconciles/syncs
    while crate::foreground_tick(&mut interval, &mut presence).await {
        let Some(state) = state.upgrade() else { break };
        // The backstop for a long-lived session that never restarts or drops its WS connection.
        state.request_user_state_refresh(UserStateReason::Timer);
        delta_sync(&state).await;
        reconcile_all(&state).await;
        // Retries a startup build that failed.
        ensure_app_wide_index_groups(&state).await;
        sync_favorites(&state).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock_server::MockServer;
    use crate::pool::ReadPool;
    use crate::writer::WriterHandle;
    use jellyfin_api::{ClientIdentity, JellyfinClient};
    use serde_json::json;
    use std::sync::atomic::AtomicBool;

    fn identity() -> ClientIdentity {
        ClientIdentity {
            client: "Jellybeam Test".to_string(),
            device: "test".to_string(),
            device_id: "test-device".to_string(),
            version: "0.1.0".to_string(),
        }
    }

    /// Pins the two server-gated fields library sort/filter depends on: `Genres` (§1.2) and
    /// `SortName`.
    #[test]
    fn item_fields_requests_genres_and_sort_name() {
        let fields = item_fields();
        assert!(fields.iter().any(|f| f == "Genres"), "{fields:?}");
        assert!(fields.iter().any(|f| f == "SortName"), "{fields:?}");
    }

    /// Wires a real writer thread + read pool against a fresh temp mirror.
    struct TestMirror {
        _dir: tempfile::TempDir,
        state: Arc<MirrorState>,
    }

    impl TestMirror {
        fn new(client: JellyfinClient) -> Self {
            Self::with_pending(client, crate::no_pending())
        }

        fn with_pending(
            client: JellyfinClient,
            local_pending: crate::LocalPendingProvider,
        ) -> Self {
            Self::with_server(client, local_pending, false)
        }

        /// `grouped`: a server that lists a title once however many versions it has.
        fn with_server(
            client: JellyfinClient,
            local_pending: crate::LocalPendingProvider,
            grouped: bool,
        ) -> Self {
            let dir = tempfile::tempdir().expect("tempdir");
            let path = dir.path().join("mirror.db");
            let (conn, _empty) = crate::schema::open_and_prepare(&path, grouped).expect("open");
            let (changes_tx, _) = tokio::sync::broadcast::channel(64);
            let versions = Arc::<AtomicBool>::default();
            let resume_requested = crate::WakeOnDrop::default();
            let writer = WriterHandle::spawn(
                conn,
                changes_tx.clone(),
                grouped,
                versions.clone(),
                resume_requested.0.clone(),
            )
            .expect("writer thread");
            let read_pool = Arc::new(ReadPool::open(&path, 2).expect("read pool"));
            let state = Arc::new_cyclic(|weak| MirrorState {
                grouped,
                versions,
                resume_requested,
                ..MirrorState::new(
                    client,
                    writer,
                    read_pool,
                    path.clone(),
                    changes_tx,
                    weak.clone(),
                    local_pending,
                )
            });
            Self { _dir: dir, state }
        }

        /// Convenience for call sites (like `initial_sync`) that take a `Weak<MirrorState>`.
        fn weak(&self) -> Weak<MirrorState> {
            Arc::downgrade(&self.state)
        }

        async fn item_count(&self) -> i64 {
            self.state.writer.barrier().await;
            let conn = self.state.read_pool.acquire();
            conn.query_row("SELECT COUNT(*) FROM items", [], |r| r.get(0))
                .expect("count")
        }

        /// Delta sync tests assert on `name`: the cheapest stand-in for "the row carries
        /// current server metadata".
        async fn item_name(&self, id: &str) -> Option<String> {
            use rusqlite::OptionalExtension;
            self.state.writer.barrier().await;
            let conn = self.state.read_pool.acquire();
            conn.query_row("SELECT name FROM items WHERE id = ?1", [id], |r| r.get(0))
                .optional()
                .expect("name query")
        }

        async fn meta(&self, key: &str) -> Option<String> {
            self.state.writer.barrier().await;
            let conn = self.state.read_pool.acquire();
            crate::schema::read_meta(&conn, key)
        }
    }

    fn movie_json(id: &str, name: &str) -> serde_json::Value {
        json!({ "Id": id, "Name": name, "Type": "Movie" })
    }

    fn page_items(count: u32) -> Vec<BaseItemDto> {
        (1..=count)
            .map(|id| BaseItemDto {
                id: Some(uuid::Uuid::from_u128(u128::from(id))),
                name: Some("Synthetic item".to_string()),
                ..Default::default()
            })
            .collect()
    }

    #[test]
    fn page_progress_preserves_uncertainty_and_bounds_enumeration() {
        let items = page_items(3);
        let mut unknown = PageProgress::new(3);
        assert_eq!(unknown.observe(&items[..2], None), Ok(false));
        assert_eq!(unknown.observe(&items[2..], None), Ok(false));
        assert_eq!(unknown.observe(&[], None), Ok(true));

        let mut exact = PageProgress::new(3);
        assert_eq!(exact.observe(&items[..2], Some(2)), Ok(true));
        let mut early_empty = PageProgress::new(3);
        assert_eq!(early_empty.observe(&items[..1], Some(3)), Ok(false));
        assert!(early_empty.observe(&[], Some(3)).is_err());
        let mut repeated = PageProgress::new(3);
        assert_eq!(repeated.observe(&items[..2], None), Ok(false));
        assert!(repeated.observe(&items[..2], None).is_err());
        assert!(PageProgress::new(1).observe(&items[..2], None).is_err());
        assert!(PageProgress::new(1).observe(&[], Some(-1)).is_err());
        assert!(PageProgress::new(1).observe(&items[..2], Some(1)).is_err());
        assert!(PageProgress::new(1)
            .observe(&[BaseItemDto::default()], None)
            .is_err());
        let mut changing = PageProgress::new(3);
        assert_eq!(changing.observe(&items[..1], Some(3)), Ok(false));
        assert!(changing.observe(&items[1..2], Some(2)).is_err());
    }

    #[tokio::test]
    async fn breadth_without_total_fetches_the_next_page_before_pruning() {
        let server = MockServer::start().await;
        let mirror = TestMirror::new(JellyfinClient::from_token(
            &server.base_url,
            identity(),
            "tok",
        ));
        let view = "11111111-1111-1111-1111-111111111111";
        let items = page_items(PAGE_SIZE + 2);
        mirror
            .state
            .writer
            .upsert_items_scoped(items.clone(), Some(view.to_string()))
            .await;
        server.route(
            "/Items",
            &[("parentId", view), ("startIndex", "0")],
            json!({"Items": &items[..PAGE_SIZE as usize]}),
        );
        server.route(
            "/Items",
            &[("parentId", view), ("startIndex", &PAGE_SIZE.to_string())],
            json!({"Items": &items[PAGE_SIZE as usize..PAGE_SIZE as usize + 1]}),
        );
        server.route(
            "/Items",
            &[
                ("parentId", view),
                ("startIndex", &(PAGE_SIZE + 1).to_string()),
            ],
            json!({"Items": &items[PAGE_SIZE as usize + 1..]}),
        );
        server.route(
            "/Items",
            &[
                ("parentId", view),
                ("startIndex", &(PAGE_SIZE + 2).to_string()),
            ],
            json!({"Items": []}),
        );
        assert!(sync_library_breadth(&mirror.weak(), view, "movies").await);
        assert_eq!(mirror.item_count().await, i64::from(PAGE_SIZE + 2));
        assert_eq!(server.request_count("/Items?"), 4);
    }

    #[tokio::test]
    async fn reconcile_without_total_retains_members_beyond_the_first_page() {
        let server = MockServer::start().await;
        let mirror = TestMirror::new(JellyfinClient::from_token(
            &server.base_url,
            identity(),
            "tok",
        ));
        let view = "11111111-1111-1111-1111-111111111111";
        let items = page_items(ID_SWEEP_PAGE_SIZE + 1);
        mirror
            .state
            .writer
            .upsert_items_scoped(items.clone(), Some(view.to_string()))
            .await;
        assert!(mirror.state.writer.barrier().await);
        server.route(
            "/Items",
            &[("parentId", view), ("startIndex", "0")],
            json!({"Items": &items[..ID_SWEEP_PAGE_SIZE as usize]}),
        );
        server.route(
            "/Items",
            &[
                ("parentId", view),
                ("startIndex", &ID_SWEEP_PAGE_SIZE.to_string()),
            ],
            json!({"Items": &items[ID_SWEEP_PAGE_SIZE as usize..]}),
        );
        server.route(
            "/Items",
            &[
                ("parentId", view),
                ("startIndex", &(ID_SWEEP_PAGE_SIZE + 1).to_string()),
            ],
            json!({"Items": []}),
        );
        assert!(reconcile_sweep(&mirror.state, view, "movies")
            .await
            .is_some());
        assert_eq!(mirror.item_count().await, i64::from(ID_SWEEP_PAGE_SIZE + 1));
        assert_eq!(server.request_count("/Items?"), 3);
    }

    #[tokio::test]
    async fn repeated_reconcile_page_never_prunes_the_prior_snapshot() {
        let server = MockServer::start().await;
        let mirror = TestMirror::new(JellyfinClient::from_token(
            &server.base_url,
            identity(),
            "tok",
        ));
        let view = "11111111-1111-1111-1111-111111111111";
        let items = page_items(2);
        mirror
            .state
            .writer
            .upsert_items_scoped(items.clone(), Some(view.to_string()))
            .await;
        assert!(mirror.state.writer.barrier().await);
        server.route(
            "/Items",
            &[("parentId", view)],
            json!({"Items": &items[..1], "TotalRecordCount": 2}),
        );
        assert!(reconcile_sweep(&mirror.state, view, "movies")
            .await
            .is_none());
        assert_eq!(mirror.item_count().await, 2);
        assert_eq!(server.request_count("/Items?"), 2);
    }

    #[tokio::test]
    async fn incomplete_delta_page_keeps_the_prior_cursor() {
        let server = MockServer::start().await;
        let mirror = TestMirror::new(JellyfinClient::from_token(
            &server.base_url,
            identity(),
            "tok",
        ));
        let cursor = "2020-01-01T00:00:00Z";
        mirror
            .state
            .writer
            .set_meta(LAST_DELTA_SYNC_KEY, cursor.to_string())
            .await;
        server.route(
            "/Items",
            &[("startIndex", "0")],
            json!({"Items": page_items(1), "TotalRecordCount": 2}),
        );
        server.route(
            "/Items",
            &[("startIndex", "1")],
            json!({"Items": [], "TotalRecordCount": 2}),
        );
        delta_sync(&mirror.state).await;
        assert_eq!(
            mirror.meta(LAST_DELTA_SYNC_KEY).await.as_deref(),
            Some(cursor)
        );
        assert_eq!(server.request_count("/Items?"), 2);
    }

    #[tokio::test]
    async fn invalid_first_page_preserves_all_authoritative_snapshots() {
        for total in [-1, 2] {
            let server = MockServer::start().await;
            let mirror = TestMirror::new(JellyfinClient::from_token(
                &server.base_url,
                identity(),
                "tok",
            ));
            let view = "11111111-1111-1111-1111-111111111111";
            let collection = "22222222-2222-2222-2222-222222222222";
            let items = page_items(2);
            let old_ids: Vec<String> = items
                .iter()
                .map(|item| item.id.expect("id").to_string())
                .collect();
            mirror
                .state
                .writer
                .upsert_items_scoped(items, Some(view.to_string()))
                .await;
            mirror
                .state
                .writer
                .set_collection_members(
                    collection.to_string(),
                    old_ids
                        .iter()
                        .enumerate()
                        .map(|(index, id)| (id.clone(), index as i64))
                        .collect(),
                )
                .await;
            let cursor = "2020-01-01T00:00:00Z";
            mirror
                .state
                .writer
                .set_meta(LAST_DELTA_SYNC_KEY, cursor.to_string())
                .await;
            assert!(mirror.state.writer.barrier().await);
            server.route(
                "/Items",
                &[],
                json!({"Items": [], "TotalRecordCount": total}),
            );

            assert!(!sync_library_breadth(&mirror.weak(), view, "movies").await);
            assert!(reconcile_sweep(&mirror.state, view, "movies")
                .await
                .is_none());
            sync_one_boxset_membership(&mirror.state, collection).await;
            delta_sync(&mirror.state).await;

            assert_eq!(mirror.item_count().await, 2);
            assert_eq!(collection_member_ids(&mirror, collection), old_ids);
            assert_eq!(
                mirror.meta(LAST_DELTA_SYNC_KEY).await.as_deref(),
                Some(cursor)
            );
            assert_eq!(server.request_count("/Items?"), 4);
        }
    }

    #[tokio::test]
    async fn repeated_collection_page_keeps_the_prior_membership() {
        let server = MockServer::start().await;
        let mirror = TestMirror::new(JellyfinClient::from_token(
            &server.base_url,
            identity(),
            "tok",
        ));
        let collection = "11111111-1111-1111-1111-111111111111";
        let items = page_items(2);
        let old_ids: Vec<String> = items
            .iter()
            .map(|i| i.id.expect("id").to_string())
            .collect();
        mirror.state.writer.upsert_items(items.clone()).await;
        mirror
            .state
            .writer
            .set_collection_members(
                collection.to_string(),
                old_ids
                    .iter()
                    .enumerate()
                    .map(|(i, id)| (id.clone(), i as i64))
                    .collect(),
            )
            .await;
        assert!(mirror.state.writer.barrier().await);
        server.route(
            "/Items",
            &[("parentId", collection)],
            json!({"Items": &items[..1], "TotalRecordCount": 2}),
        );
        sync_one_boxset_membership(&mirror.state, collection).await;
        assert!(mirror.state.writer.barrier().await);
        assert_eq!(collection_member_ids(&mirror, collection), old_ids);
        assert_eq!(server.request_count("/Items?"), 2);
    }

    #[tokio::test]
    async fn failed_initial_library_fetch_releases_sync_waiters_without_advancing_cursor() {
        use std::time::Duration;
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        server.route(
            "/UserViews",
            &[],
            json!({ "Items": [{
            "Id": "11111111-1111-1111-1111-111111111111",
            "Name": "Synthetic Movies", "CollectionType": "movies"
        }] }),
        );
        server.route("/UserItems/Resume", &[], json!({ "Items": [] }));
        server.route("/Shows/NextUp", &[], json!({ "Items": [] }));
        // The absent /Items route returns HTTP 404 during the first library page.
        let mirror = TestMirror::new(client);
        let notified = mirror.state.initial_sync_done.notified();
        tokio::pin!(notified);
        notified.as_mut().enable();

        initial_sync(&mirror.weak()).await;

        assert!(!mirror
            .state
            .initial_sync_in_progress
            .load(Ordering::Acquire));
        assert_eq!(*mirror.state.sync_activity.borrow(), SyncActivity::Idle);
        tokio::time::timeout(Duration::from_millis(100), notified)
            .await
            .expect("failed initial sync must release buffered-event waiters");
        assert!(mirror.meta("last_full_sync").await.is_none());
        assert!(mirror.meta(LAST_DELTA_SYNC_KEY).await.is_none());
    }

    #[tokio::test]
    async fn cancelled_initial_sync_releases_its_in_progress_flag() {
        use std::time::Duration;
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        server.route_delayed(
            "/UserViews",
            &[],
            json!({ "Items": [] }),
            Duration::from_secs(2),
        );
        let mirror = TestMirror::new(client);
        let weak = mirror.weak();
        let task = tokio::spawn(async move { initial_sync(&weak).await });
        tokio::time::timeout(Duration::from_secs(1), async {
            while server.request_count("/UserViews") == 0 {
                tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            }
        })
        .await
        .expect("initial request starts");
        task.abort();
        assert!(task.await.expect_err("aborted sync task").is_cancelled());
        assert!(!mirror
            .state
            .initial_sync_in_progress
            .load(Ordering::Acquire));
        assert_eq!(*mirror.state.sync_activity.borrow(), SyncActivity::Idle);
    }

    /// Stages one library's reconcile-sweep enumeration page (`id_sweep_query`). Returns bare
    /// `{"Id": ...}` objects, the way a real `enableImages=false&enableUserData=false`
    /// response with no `fields` looks.
    fn route_sweep_enumeration(server: &MockServer, view_id: &str, ids: &[&str]) {
        let limit = ID_SWEEP_PAGE_SIZE.to_string();
        server.route(
            "/Items",
            &[("parentId", view_id), ("limit", &limit)],
            json!({
                "Items": ids.iter().map(|id| json!({ "Id": id })).collect::<Vec<_>>(),
                "TotalRecordCount": ids.len(),
            }),
        );
    }

    /// Stages the sweep's by-ids repair fetch for exactly `items` (keyed on the joined `ids`
    /// param, so any other id set 404s instead of silently matching).
    fn route_by_ids(server: &MockServer, items: &[serde_json::Value]) {
        let ids = items
            .iter()
            .filter_map(|i| i.get("Id").and_then(|v| v.as_str()))
            .collect::<Vec<_>>()
            .join(",");
        server.route(
            "/Items",
            &[("ids", &ids)],
            json!({ "Items": items, "TotalRecordCount": items.len() }),
        );
    }

    /// Request-shape assertions the sweep tests share. A sweep enumeration
    /// page is the only request carrying `enableImages=false`; any full-DTO
    /// request (breadth page or by-ids repair fetch) carries
    /// `fields=Overview`; a by-ids repair fetch carries `ids=`.
    const SWEEP_PAGE_MARKER: &str = "enableImages=false";
    const FULL_DTO_MARKER: &str = "fields=Overview";
    const BY_IDS_MARKER: &str = "ids=";

    #[tokio::test]
    async fn initial_sync_populates_views_resume_next_up_and_breadth() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");

        server.route(
            "/UserViews",
            &[],
            json!({ "Items": [{ "Id": "11111111-1111-1111-1111-111111111111", "Name": "Movies", "CollectionType": "movies" }] }),
        );
        server.route("/UserItems/Resume", &[], json!({ "Items": [] }));
        server.route("/Shows/NextUp", &[], json!({ "Items": [] }));
        server.route(
            "/Items",
            &[
                ("parentId", "11111111-1111-1111-1111-111111111111"),
                ("startIndex", "0"),
            ],
            json!({
                "Items": [
                    movie_json("22222222-2222-2222-2222-222222222222", "Movie A"),
                    movie_json("33333333-3333-3333-3333-333333333333", "Movie B"),
                ],
                "TotalRecordCount": 2
            }),
        );

        let mirror = TestMirror::new(client);
        initial_sync(&mirror.weak()).await;

        assert_eq!(mirror.item_count().await, 2);
        let conn = mirror.state.read_pool.acquire();
        let view_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM views", [], |r| r.get(0))
            .expect("views");
        assert_eq!(view_count, 1);
    }

    fn view_item_type(mirror: &TestMirror, view_id: &str) -> Option<String> {
        use rusqlite::OptionalExtension;
        let conn = mirror.state.read_pool.acquire();
        conn.query_row(
            "SELECT item_type FROM views WHERE id = ?1",
            [view_id],
            |r| r.get(0),
        )
        .optional()
        .expect("view item_type query")
    }

    /// `sync_views` must persist the `/UserViews` entry's own `Type` (e.g. `"Channel"`,
    /// `"CollectionFolder"`) into `views.item_type`, distinct from `collection_type`
    /// (`CollectionType`), which a `Channel` view never sets.
    #[tokio::test]
    async fn sync_views_stores_item_type() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let movies_view = "11111111-1111-1111-1111-111111111111";
        let channel_view = "22222222-2222-2222-2222-222222222222";
        server.route(
            "/UserViews",
            &[],
            json!({ "Items": [
                { "Id": movies_view, "Name": "Movies", "CollectionType": "movies", "Type": "CollectionFolder" },
                { "Id": channel_view, "Name": "Recordings", "Type": "Channel" },
            ] }),
        );

        let mirror = TestMirror::new(client);
        sync_views(&mirror.state).await;
        mirror.state.writer.barrier().await;

        assert_eq!(
            view_item_type(&mirror, movies_view),
            Some("CollectionFolder".to_string())
        );
        assert_eq!(
            view_item_type(&mirror, channel_view),
            Some("Channel".to_string())
        );
    }

    /// `current_views` (every per-library sync walk's source of truth) must not return a
    /// `Channel` row, while other view kinds still come through.
    #[tokio::test]
    async fn current_views_excludes_channel_rows() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let movies_view = "11111111-1111-1111-1111-111111111111".to_string();
        let channel_view = "22222222-2222-2222-2222-222222222222".to_string();

        let mirror = TestMirror::new(client);
        mirror
            .state
            .writer
            .upsert_views(vec![
                crate::ViewRow {
                    id: movies_view.clone(),
                    name: "Movies".to_string(),
                    collection_type: "movies".to_string(),
                    item_type: "CollectionFolder".to_string(),
                },
                crate::ViewRow {
                    id: channel_view.clone(),
                    name: "Recordings".to_string(),
                    collection_type: String::new(),
                    item_type: "Channel".to_string(),
                },
            ])
            .await;
        mirror.state.writer.barrier().await;

        let views = current_views(&mirror.state).await;
        let ids: Vec<&String> = views.iter().map(|(id, _)| id).collect();
        assert!(
            ids.contains(&&movies_view),
            "non-channel views must still come through: {views:?}"
        );
        assert!(
            !ids.contains(&&channel_view),
            "a Channel view must never enter a per-library sync walk: {views:?}"
        );
    }

    /// `reconcile_all` must skip a `Channel` view entirely (no probe at all), while a normal
    /// library still gets its usual count probe.
    #[tokio::test]
    async fn reconcile_all_never_probes_a_channel_view() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let movies_view = "11111111-1111-1111-1111-111111111111";
        let channel_view = "22222222-2222-2222-2222-222222222222";
        server.route(
            "/UserViews",
            &[],
            json!({ "Items": [
                { "Id": movies_view, "Name": "Movies", "CollectionType": "movies", "Type": "CollectionFolder" },
                { "Id": channel_view, "Name": "Recordings", "Type": "Channel" },
            ] }),
        );
        // Matches local (empty mirror -> 0) so reconcile_view stops after this one probe.
        server.route(
            "/Items",
            &[
                ("parentId", movies_view),
                ("recursive", "true"),
                ("limit", "1"),
            ],
            json!({ "Items": [], "TotalRecordCount": 0 }),
        );

        let mirror = TestMirror::new(client);
        reconcile_all(&mirror.state).await;

        assert!(
            server.request_count_matching(&format!("parentId={movies_view}")) > 0,
            "a normal library must still be probed"
        );
        assert_eq!(
            server.request_count_matching(&format!("parentId={channel_view}")),
            0,
            "a Channel view must never be issued an /Items request by reconciliation"
        );
    }

    #[tokio::test]
    async fn initial_sync_pages_when_total_exceeds_page_size() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let view_id = "11111111-1111-1111-1111-111111111111";

        server.route(
            "/UserViews",
            &[],
            json!({ "Items": [{ "Id": view_id, "Name": "Movies", "CollectionType": "movies" }] }),
        );
        server.route("/UserItems/Resume", &[], json!({ "Items": [] }));
        server.route("/Shows/NextUp", &[], json!({ "Items": [] }));
        server.route(
            "/Items",
            &[("parentId", view_id), ("startIndex", "0")],
            json!({
                "Items": (0..PAGE_SIZE).map(|i| movie_json(&format!("00000000-0000-0000-0000-{i:012}"), &format!("Movie {i}"))).collect::<Vec<_>>(),
                "TotalRecordCount": PAGE_SIZE + 1
            }),
        );
        server.route(
            "/Items",
            &[
                ("parentId", view_id),
                ("startIndex", &PAGE_SIZE.to_string()),
            ],
            json!({
                "Items": [movie_json("99999999-9999-9999-9999-999999999999", "Last Movie")],
                "TotalRecordCount": PAGE_SIZE + 1
            }),
        );

        let mirror = TestMirror::new(client);
        initial_sync(&mirror.weak()).await;

        assert_eq!(mirror.item_count().await, (PAGE_SIZE + 1) as i64);
        assert_eq!(
            server.request_count("/Items?"),
            2,
            "must issue exactly two pages"
        );
    }

    #[tokio::test]
    async fn library_changed_added_fetches_and_upserts_ids() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let id = "22222222-2222-2222-2222-222222222222";
        server.route(
            "/Items",
            &[("ids", id)],
            json!({ "Items": [movie_json(id, "New Arrival")] }),
        );
        server.route("/Shows/NextUp", &[], json!({ "Items": [] }));

        let mirror = TestMirror::new(client);
        apply_server_event(
            &mirror.state,
            ServerEvent::LibraryChanged {
                added: vec![id.to_string()],
                updated: vec![],
                removed: vec![],
            },
        )
        .await;

        assert_eq!(mirror.item_count().await, 1);
    }

    fn collection_member_ids(mirror: &TestMirror, collection_id: &str) -> Vec<String> {
        let conn = mirror.state.read_pool.acquire();
        let mut stmt = conn
            .prepare(
                "SELECT item_id FROM collection_members WHERE collection_id = ?1 ORDER BY sort_index",
            )
            .expect("prepare");
        stmt.query_map([collection_id], |r| r.get(0))
            .expect("query")
            .collect::<rusqlite::Result<Vec<_>>>()
            .expect("rows")
    }

    /// Syncing a `boxsets` view's breadth must also trigger a per-BoxSet membership fetch.
    #[tokio::test]
    async fn initial_sync_of_a_boxsets_view_populates_membership() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let view_id = "11111111-1111-1111-1111-111111111111";
        let boxset_id = "22222222-2222-2222-2222-222222222222";
        let member_1 = "33333333-3333-3333-3333-333333333333";
        let member_2 = "44444444-4444-4444-4444-444444444444";

        server.route(
            "/UserViews",
            &[],
            json!({ "Items": [{ "Id": view_id, "Name": "Collections", "CollectionType": "boxsets" }] }),
        );
        server.route("/UserItems/Resume", &[], json!({ "Items": [] }));
        server.route("/Shows/NextUp", &[], json!({ "Items": [] }));
        // Breadth sync of the boxsets view: lands the BoxSet's own row.
        server.route(
            "/Items",
            &[("parentId", view_id), ("startIndex", "0")],
            json!({
                "Items": [{ "Id": boxset_id, "Name": "Set A", "Type": "BoxSet" }],
                "TotalRecordCount": 1
            }),
        );
        // Per-BoxSet membership fetch: non-recursive, distinguishable from the breadth-sync
        // route above by recursive=false.
        server.route(
            "/Items",
            &[("parentId", boxset_id), ("recursive", "false")],
            json!({
                "Items": [
                    { "Id": member_1, "Name": "Member One", "Type": "Movie" },
                    { "Id": member_2, "Name": "Member Two", "Type": "Movie" },
                ],
                "TotalRecordCount": 2
            }),
        );

        let mirror = TestMirror::new(client);
        initial_sync(&mirror.weak()).await;
        mirror.state.writer.barrier().await;

        assert_eq!(
            collection_member_ids(&mirror, boxset_id),
            vec![member_1.to_string(), member_2.to_string()],
            "membership must be populated in server order"
        );
        // The membership fetch must also upsert the member items themselves.
        assert_eq!(
            mirror.item_count().await,
            3,
            "boxset row + 2 members must all be present"
        );
    }

    /// A `LibraryChanged` touching a BoxSet must re-fetch its membership, not just its own
    /// row.
    #[tokio::test]
    async fn library_changed_touching_a_boxset_refreshes_its_membership() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let boxset_id = "22222222-2222-2222-2222-222222222222";
        let member_id = "55555555-5555-5555-5555-555555555555";

        server.route(
            "/Items",
            &[("ids", boxset_id)],
            json!({ "Items": [{ "Id": boxset_id, "Name": "Set A", "Type": "BoxSet" }] }),
        );
        server.route(
            "/Items",
            &[("parentId", boxset_id), ("recursive", "false")],
            json!({ "Items": [{ "Id": member_id, "Name": "New Member", "Type": "Movie" }], "TotalRecordCount": 1 }),
        );
        server.route("/Shows/NextUp", &[], json!({ "Items": [] }));

        let mirror = TestMirror::new(client);
        apply_server_event(
            &mirror.state,
            ServerEvent::LibraryChanged {
                added: vec![],
                updated: vec![boxset_id.to_string()],
                removed: vec![],
            },
        )
        .await;
        mirror.state.writer.barrier().await;

        assert_eq!(
            collection_member_ids(&mirror, boxset_id),
            vec![member_id.to_string()]
        );
    }

    #[tokio::test]
    async fn library_changed_removed_deletes_rows() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");

        let mirror = TestMirror::new(client);
        // Seed directly via the writer so we don't need a route for it.
        let dto: BaseItemDto =
            serde_json::from_value(movie_json("22222222-2222-2222-2222-222222222222", "Doomed"))
                .expect("dto");
        mirror.state.writer.upsert_items(vec![dto]).await;
        assert_eq!(mirror.item_count().await, 1);

        apply_server_event(
            &mirror.state,
            ServerEvent::LibraryChanged {
                added: vec![],
                updated: vec![],
                removed: vec!["22222222-2222-2222-2222-222222222222".to_string()],
            },
        )
        .await;

        assert_eq!(mirror.item_count().await, 0);
    }

    /// docs/07 §1: a watch-state change on an episode, from any device, asks for Next Up;
    /// one on a movie never does.
    #[tokio::test]
    async fn user_data_changed_on_an_episode_requests_next_up_and_a_movie_does_not() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let mirror = TestMirror::new(client);
        let movie = "22222222-2222-2222-2222-222222222222";
        let episode = "33333333-3333-3333-3333-333333333333";
        let dtos: Vec<BaseItemDto> = [
            movie_json(movie, "Movie"),
            json!({ "Id": episode, "Name": "Episode", "Type": "Episode" }),
        ]
        .into_iter()
        .map(|v| serde_json::from_value(v).expect("dto"))
        .collect();
        mirror.state.writer.upsert_items(dtos).await;
        mirror.state.writer.barrier().await;

        for (id, expected) in [(movie, false), (episode, true)] {
            let user_data: jellyfin_api::models::UserItemDataDto =
                serde_json::from_value(json!({ "Key": "k", "Played": true })).expect("user data");
            apply_server_event(
                &mirror.state,
                ServerEvent::UserDataChanged {
                    item_userdata: vec![(id.to_string(), user_data)],
                },
            )
            .await;
            assert_eq!(next_up_was_requested(&mirror.state).await, expected, "{id}");
        }
    }

    /// docs/07 §1: the first Next Up request fetches at once; a burst right after waits
    /// out the cooldown and costs exactly one more fetch.
    #[tokio::test]
    async fn next_up_refresher_fetches_at_once_then_coalesces_a_burst_into_one() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        server.route("/Shows/NextUp", &[], json!({ "Items": [] }));
        let mirror = TestMirror::new(client);
        tokio::spawn(next_up_refresher(
            Arc::downgrade(&mirror.state),
            mirror.state.next_up_requested.0.clone(),
        ));
        let fetches = || server.request_count("/Shows/NextUp");
        let wait_for = |n: usize| async move {
            for _ in 0..100 {
                if fetches() >= n {
                    return;
                }
                tokio::time::sleep(std::time::Duration::from_millis(20)).await;
            }
        };

        mirror.state.request_next_up_refresh();
        wait_for(1).await;
        assert_eq!(fetches(), 1, "the first request fetches without waiting");

        for _ in 0..5 {
            mirror.state.request_next_up_refresh();
        }
        tokio::time::sleep(NEXT_UP_COOLDOWN / 2).await;
        assert_eq!(fetches(), 1, "a burst inside the cooldown waits");
        tokio::time::sleep(NEXT_UP_COOLDOWN).await;
        wait_for(2).await;
        tokio::time::sleep(NEXT_UP_COOLDOWN + std::time::Duration::from_millis(300)).await;
        assert_eq!(fetches(), 2, "the whole burst cost one fetch");
    }

    #[tokio::test]
    async fn user_data_changed_updates_columns() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let mirror = TestMirror::new(client);

        let dto: BaseItemDto =
            serde_json::from_value(movie_json("22222222-2222-2222-2222-222222222222", "Movie"))
                .expect("dto");
        mirror.state.writer.upsert_items(vec![dto]).await;

        let user_data: jellyfin_api::models::UserItemDataDto = serde_json::from_value(json!({
            "Key": "k", "Played": true, "PlaybackPositionTicks": 12345
        }))
        .expect("user data");
        apply_server_event(
            &mirror.state,
            ServerEvent::UserDataChanged {
                item_userdata: vec![(
                    "22222222-2222-2222-2222-222222222222".to_string(),
                    user_data,
                )],
            },
        )
        .await;

        mirror.state.writer.barrier().await;
        let conn = mirror.state.read_pool.acquire();
        let (played, pos): (bool, i64) = conn
            .query_row(
                "SELECT played, playback_position_ticks FROM items WHERE id = '22222222-2222-2222-2222-222222222222'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .expect("row");
        assert!(played);
        assert_eq!(pos, 12345);
    }

    /// A WS delta for an item not yet reached by the breadth-sync page must not be clobbered
    /// once that page's now-stale snapshot lands. Simulated with a delayed page fetch:
    /// deliver a `UserDataChanged` while it's in flight and assert the WS value wins.
    #[tokio::test]
    async fn ws_delta_buffered_during_initial_sync_replays_and_wins_over_stale_snapshot() {
        use rusqlite::OptionalExtension;
        use std::time::Duration;

        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let view_id = "11111111-1111-1111-1111-111111111111";
        let item_id = "22222222-2222-2222-2222-222222222222";

        server.route(
            "/UserViews",
            &[],
            json!({ "Items": [{ "Id": view_id, "Name": "Movies", "CollectionType": "movies" }] }),
        );
        server.route("/UserItems/Resume", &[], json!({ "Items": [] }));
        server.route("/Shows/NextUp", &[], json!({ "Items": [] }));
        // The breadth-sync page is slow; its snapshot is already stale by the time it lands.
        server.route_delayed(
            "/Items",
            &[("parentId", view_id), ("startIndex", "0")],
            json!({
                "Items": [{
                    "Id": item_id, "Name": "Old Snapshot", "Type": "Movie",
                    "UserData": { "Key": "k", "Played": false, "PlaybackPositionTicks": 0 }
                }],
                "TotalRecordCount": 1
            }),
            Duration::from_millis(250),
        );

        let mirror = TestMirror::new(client);
        let (bus_tx, bus_rx) = broadcast::channel::<BusEvent>(16);
        tokio::spawn(bus_listener(mirror.weak(), bus_rx));
        tokio::spawn({
            let weak = mirror.weak();
            async move { initial_sync(&weak).await }
        });

        // Give initial_sync a moment to start the delayed fetch, then confirm it's still in
        // flight, or this test would pass vacuously.
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert!(
            mirror
                .state
                .initial_sync_in_progress
                .load(Ordering::Acquire),
            "sanity: initial sync should still be running (page fetch delayed 250ms)"
        );

        let user_data: jellyfin_api::models::UserItemDataDto = serde_json::from_value(json!({
            "Key": "k", "Played": true, "PlaybackPositionTicks": 99999
        }))
        .expect("user data");
        bus_tx
            .send(BusEvent::Server(ServerEvent::UserDataChanged {
                item_userdata: vec![(item_id.to_string(), user_data)],
            }))
            .expect("send bus event");

        // The delayed page snapshot commits first (played=false); the buffered delta must
        // replay on top of it once initial sync completes (played=true).
        let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
        loop {
            mirror.state.writer.barrier().await;
            let conn = mirror.state.read_pool.acquire();
            let row: Option<(bool, i64)> = conn
                .query_row(
                    "SELECT played, playback_position_ticks FROM items WHERE id = ?1",
                    [item_id],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()
                .expect("query");
            drop(conn);
            if row == Some((true, 99999)) {
                break;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "timed out waiting for the buffered WS delta to replay; last row: {row:?}"
            );
            tokio::time::sleep(Duration::from_millis(20)).await;
        }

        assert!(
            !mirror
                .state
                .initial_sync_in_progress
                .load(Ordering::Acquire),
            "initial sync should have completed by the time the replay landed"
        );
    }

    #[test]
    fn needs_resync_on_count_mismatch() {
        assert!(needs_resync(1, 2, None, None));
        assert!(!needs_resync(2, 2, None, None));
    }

    #[test]
    fn needs_resync_on_stale_newest_date() {
        assert!(needs_resync(
            2,
            2,
            Some("2024-01-01T00:00:00Z"),
            Some("2024-06-01T00:00:00Z")
        ));
        assert!(!needs_resync(
            2,
            2,
            Some("2024-06-01T00:00:00Z"),
            Some("2024-06-01T00:00:00Z")
        ));
    }

    #[test]
    fn needs_resync_when_local_has_no_items_but_server_reports_a_date() {
        assert!(needs_resync(0, 0, None, Some("2024-06-01T00:00:00Z")));
    }

    /// Missing-only mismatch: the sweep must enumerate ids, notice exactly one is absent
    /// locally, and fetch a full DTO for only that id, never re-downloading what it already has.
    #[tokio::test]
    async fn reconciliation_mismatch_sweep_fetches_only_the_missing_ids() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let view_id = "11111111-1111-1111-1111-111111111111";
        let have = "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa";
        let missing = "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb";

        server.route(
            "/UserViews",
            &[],
            json!({ "Items": [{ "Id": view_id, "Name": "Movies", "CollectionType": "movies" }] }),
        );
        // Reconciliation's count probe (limit=1).
        server.route(
            "/Items",
            &[("parentId", view_id), ("limit", "1")],
            json!({ "Items": [movie_json(have, "A")], "TotalRecordCount": 2 }),
        );
        // ID sweep: ids-only enumeration of both items, then a by-ids fetch of just the
        // missing one. Keyed on ID_SWEEP_PAGE_SIZE so it can't be confused with the count probe.
        route_sweep_enumeration(&server, view_id, &[have, missing]);
        route_by_ids(&server, &[movie_json(missing, "B")]);

        let mirror = TestMirror::new(client);
        // Seed local state to start from a realistic "only one of two items synced" mismatch.
        mirror
            .state
            .writer
            .upsert_views(vec![crate::ViewRow {
                id: view_id.to_string(),
                name: "Movies".to_string(),
                collection_type: "movies".to_string(),
                item_type: "CollectionFolder".to_string(),
            }])
            .await;
        let seed: BaseItemDto = serde_json::from_value(movie_json(have, "A")).expect("dto");
        mirror
            .state
            .writer
            .upsert_items_scoped(vec![seed], Some(view_id.to_string()))
            .await;
        assert_eq!(mirror.item_count().await, 1);

        reconcile_all(&mirror.state).await;

        assert_eq!(
            mirror.item_count().await,
            2,
            "the sweep must fill in the missing item"
        );
        assert_eq!(
            mirror.item_name(missing).await.as_deref(),
            Some("B"),
            "the missing id must land as a real, fully-fetched row"
        );
        assert_eq!(
            server.request_count_matching(BY_IDS_MARKER),
            1,
            "exactly one by-ids repair fetch, covering only the missing id"
        );
        assert_eq!(
            server.request_count_matching(&format!("{BY_IDS_MARKER}{missing}")),
            1,
            "the repair fetch must ask for the missing id and nothing else"
        );
        assert_eq!(
            server.request_count_matching(&format!("limit={PAGE_SIZE}")),
            0,
            "no full breadth page may be requested any more"
        );
    }

    /// A virtual placeholder episode deleted server-side and replaced with a new id: the
    /// mismatch must trigger a resync that both lands the new item and prunes the old one.
    #[tokio::test]
    async fn reconcile_converges_a_virtual_to_real_episode_id_swap() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let view_id = "11111111-1111-1111-1111-111111111111";
        let old_virtual_id = "22222222-2222-2222-2222-222222222222";
        let new_real_id = "33333333-3333-3333-3333-333333333333";

        server.route(
            "/UserViews",
            &[],
            // The locally-seeded virtual placeholder has no date_created, so
            // needs_resync's (None, Some(_)) => true branch triggers the resync -- the
            // swap itself is count-neutral and wouldn't trip the count check alone.
            json!({ "Items": [{
                "Id": view_id, "Name": "Shows", "CollectionType": "tvshows",
                "DateLastMediaAdded": "2024-06-01T00:00:00Z"
            }] }),
        );
        // The server now reports exactly 1 item under this library (the real episode); the
        // virtual placeholder is gone, replaced by a new id.
        server.route(
            "/Items",
            &[("parentId", view_id), ("limit", "1")],
            json!({ "Items": [], "TotalRecordCount": 1 }),
        );
        // ID sweep: enumeration returns only the new real id, then a by-ids repair fetch.
        route_sweep_enumeration(&server, view_id, &[new_real_id]);
        route_by_ids(
            &server,
            &[json!({
                "Id": new_real_id, "Name": "S01E01", "Type": "Episode",
                "LocationType": "FileSystem"
            })],
        );

        let mirror = TestMirror::new(client);
        mirror
            .state
            .writer
            .upsert_views(vec![crate::ViewRow {
                id: view_id.to_string(),
                name: "Shows".to_string(),
                collection_type: "tvshows".to_string(),
                item_type: "CollectionFolder".to_string(),
            }])
            .await;
        // Seed the mirror with the now-dead virtual placeholder, stamped like a real breadth
        // sync would.
        let virtual_dto: BaseItemDto = serde_json::from_value(json!({
            "Id": old_virtual_id, "Name": "S01E01", "Type": "Episode",
            "LocationType": "Virtual"
        }))
        .expect("dto");
        mirror
            .state
            .writer
            .upsert_items_scoped(vec![virtual_dto], Some(view_id.to_string()))
            .await;
        assert_eq!(mirror.item_count().await, 1);

        reconcile_all(&mirror.state).await;
        mirror.state.writer.barrier().await;

        let conn = mirror.state.read_pool.acquire();
        let rows: Vec<(String, i64)> = {
            let mut stmt = conn
                .prepare("SELECT id, is_virtual FROM items ORDER BY id")
                .expect("prepare");
            stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
                .expect("query")
                .collect::<rusqlite::Result<_>>()
                .expect("rows")
        };
        assert_eq!(
            rows,
            vec![(new_real_id.to_string(), 0)],
            "old virtual row must be pruned; only the new real row (is_virtual=0) must remain"
        );
    }

    /// The exact live-server shape (observed on a live server) that the count
    /// and date probes are BOTH structurally blind to: a real episode
    /// silently replaced a virtual placeholder (count-neutral -- one row
    /// out, one row in), the server returns `DateLastMediaAdded` as the
    /// DateTime.MinValue sentinel ("0001-01-01...", i.e. never populated),
    /// and the local placeholder has a real `date_created` so the
    /// `(None, Some(_))` date branch can't fire either. Only the
    /// newest-ids presence probe can see this: the server's newest items
    /// include an id the mirror doesn't have.
    #[tokio::test]
    async fn reconcile_newest_ids_probe_catches_count_neutral_swap_with_sentinel_date() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let view_id = "11111111-1111-1111-1111-111111111111";
        let old_virtual_id = "22222222-2222-2222-2222-222222222222";
        let new_real_id = "33333333-3333-3333-3333-333333333333";

        server.route(
            "/UserViews",
            &[],
            json!({ "Items": [{
                "Id": view_id, "Name": "Shows", "CollectionType": "tvshows",
                "DateLastMediaAdded": "0001-01-01T00:00:00Z"
            }] }),
        );
        // Count probe: server total == local total (count-neutral swap).
        server.route(
            "/Items",
            &[("parentId", view_id), ("limit", "1")],
            json!({ "Items": [], "TotalRecordCount": 1 }),
        );
        // Newest-ids probe: the server's newest item is the new real id, absent locally.
        server.route(
            "/Items",
            &[("parentId", view_id), ("limit", "20")],
            json!({
                "Items": [{
                    "Id": new_real_id, "Name": "S01E01", "Type": "Episode",
                    "LocationType": "FileSystem"
                }],
                "TotalRecordCount": 1
            }),
        );
        // The triggered ID sweep: enumeration (new real id only) + by-ids repair fetch.
        route_sweep_enumeration(&server, view_id, &[new_real_id]);
        route_by_ids(
            &server,
            &[json!({
                "Id": new_real_id, "Name": "S01E01", "Type": "Episode",
                "LocationType": "FileSystem"
            })],
        );

        let mirror = TestMirror::new(client);
        mirror
            .state
            .writer
            .upsert_views(vec![crate::ViewRow {
                id: view_id.to_string(),
                name: "Shows".to_string(),
                collection_type: "tvshows".to_string(),
                item_type: "CollectionFolder".to_string(),
            }])
            .await;
        // Seed the dead placeholder with a date_created, making the date probe's
        // (Some, None) combination inert.
        let virtual_dto: BaseItemDto = serde_json::from_value(json!({
            "Id": old_virtual_id, "Name": "S01E01", "Type": "Episode",
            "LocationType": "Virtual", "DateCreated": "2026-08-12T07:37:25Z"
        }))
        .expect("dto");
        mirror
            .state
            .writer
            .upsert_items_scoped(vec![virtual_dto], Some(view_id.to_string()))
            .await;
        assert_eq!(mirror.item_count().await, 1);

        reconcile_all(&mirror.state).await;
        mirror.state.writer.barrier().await;

        let conn = mirror.state.read_pool.acquire();
        let rows: Vec<(String, i64)> = {
            let mut stmt = conn
                .prepare("SELECT id, is_virtual FROM items ORDER BY id")
                .expect("prepare");
            stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
                .expect("query")
                .collect::<rusqlite::Result<_>>()
                .expect("rows")
        };
        assert_eq!(
            rows,
            vec![(new_real_id.to_string(), 0)],
            "newest-ids probe must trigger the resync that lands the real \
             row and prunes the placeholder, with both cheap probes blind"
        );
    }

    /// A resync-triggered prune must be scoped strictly to the library being resynced; a
    /// second, unrelated library's rows must survive untouched.
    #[tokio::test]
    async fn reconcile_resync_prunes_only_the_mismatched_library() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let movies_view = "11111111-1111-1111-1111-111111111111";
        let shows_view = "44444444-4444-4444-4444-444444444444";
        let orphan_movie = "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa";
        let other_library_movie = "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb";

        server.route(
            "/UserViews",
            &[],
            json!({ "Items": [
                { "Id": movies_view, "Name": "Movies", "CollectionType": "movies" },
                { "Id": shows_view, "Name": "Shows", "CollectionType": "tvshows" },
            ] }),
        );
        // Movies: server now reports 0 items (the locally-seeded movie is an orphan).
        server.route(
            "/Items",
            &[("parentId", movies_view), ("limit", "1")],
            json!({ "Items": [], "TotalRecordCount": 0 }),
        );
        route_sweep_enumeration(&server, movies_view, &[]);
        // Shows: in sync, so it must never sweep -- no enumeration route registered for it.
        server.route(
            "/Items",
            &[("parentId", shows_view), ("limit", "1")],
            json!({ "Items": [], "TotalRecordCount": 1 }),
        );
        server.route(
            "/Items",
            &[("parentId", shows_view), ("limit", "20")],
            json!({ "Items": [{ "Id": other_library_movie }], "TotalRecordCount": 1 }),
        );

        let mirror = TestMirror::new(client);
        mirror
            .state
            .writer
            .upsert_views(vec![
                crate::ViewRow {
                    id: movies_view.to_string(),
                    name: "Movies".to_string(),
                    collection_type: "movies".to_string(),
                    item_type: "CollectionFolder".to_string(),
                },
                crate::ViewRow {
                    id: shows_view.to_string(),
                    name: "Shows".to_string(),
                    collection_type: "tvshows".to_string(),
                    item_type: "CollectionFolder".to_string(),
                },
            ])
            .await;
        let orphan: BaseItemDto =
            serde_json::from_value(movie_json(orphan_movie, "Orphan")).expect("dto");
        mirror
            .state
            .writer
            .upsert_items_scoped(vec![orphan], Some(movies_view.to_string()))
            .await;
        // A different library's row; if pruning ever escaped its own library scope this
        // would get deleted too.
        let other: BaseItemDto =
            serde_json::from_value(movie_json(other_library_movie, "Untouched")).expect("dto");
        mirror
            .state
            .writer
            .upsert_items_scoped(vec![other], Some(shows_view.to_string()))
            .await;
        assert_eq!(mirror.item_count().await, 2);

        reconcile_all(&mirror.state).await;
        mirror.state.writer.barrier().await;

        let conn = mirror.state.read_pool.acquire();
        let ids: Vec<String> = {
            let mut stmt = conn.prepare("SELECT id FROM items").expect("prepare");
            stmt.query_map([], |r| r.get(0))
                .expect("query")
                .collect::<rusqlite::Result<_>>()
                .expect("rows")
        };
        assert_eq!(
            ids,
            vec![other_library_movie.to_string()],
            "the Movies orphan must be pruned but Shows' row must survive untouched"
        );
        // A deletion-only mismatch must cost ids-pages and nothing else.
        assert_eq!(
            server.request_count_matching(FULL_DTO_MARKER),
            0,
            "a deletion-only mismatch must not download a single full DTO"
        );
        assert_eq!(
            server.request_count_matching(BY_IDS_MARKER),
            0,
            "nothing is missing locally, so there is nothing to repair-fetch"
        );
        assert_eq!(
            server.request_count_matching(SWEEP_PAGE_MARKER),
            1,
            "exactly one ids-only enumeration page, for the drifted library only"
        );
    }

    /// Deletion-only mismatch: the server dropped K of N items. The sweep must remove
    /// exactly those K rows and issue no full-DTO request at all.
    #[tokio::test]
    async fn reconcile_sweep_removes_only_the_deleted_ids_without_fetching_any_dtos() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let view_id = "11111111-1111-1111-1111-111111111111";

        let all: Vec<String> = (0..12)
            .map(|i| format!("00000000-0000-0000-0000-{i:012}"))
            .collect();
        // The server dropped the last 3 (here just the delete half of a file upgrade; the
        // add half already landed via delta sync).
        let survivors: Vec<&str> = all[..9].iter().map(String::as_str).collect();

        server.route(
            "/UserViews",
            &[],
            json!({ "Items": [{ "Id": view_id, "Name": "Shows", "CollectionType": "tvshows" }] }),
        );
        server.route(
            "/Items",
            &[("parentId", view_id), ("limit", "1")],
            json!({ "Items": [], "TotalRecordCount": survivors.len() }),
        );
        route_sweep_enumeration(&server, view_id, &survivors);

        let mirror = TestMirror::new(client);
        mirror
            .state
            .writer
            .upsert_views(vec![crate::ViewRow {
                id: view_id.to_string(),
                name: "Shows".to_string(),
                collection_type: "tvshows".to_string(),
                item_type: "CollectionFolder".to_string(),
            }])
            .await;
        let seeded: Vec<BaseItemDto> = all
            .iter()
            .map(|id| {
                serde_json::from_value(json!({
                    "Id": id, "Name": "Episode", "Type": "Episode",
                    "LocationType": "FileSystem"
                }))
                .expect("dto")
            })
            .collect();
        mirror
            .state
            .writer
            .upsert_items_scoped(seeded, Some(view_id.to_string()))
            .await;
        assert_eq!(mirror.item_count().await, 12);

        reconcile_all(&mirror.state).await;
        mirror.state.writer.barrier().await;

        let conn = mirror.state.read_pool.acquire();
        let remaining: Vec<String> = {
            let mut stmt = conn
                .prepare("SELECT id FROM items ORDER BY id")
                .expect("prepare");
            stmt.query_map([], |r| r.get(0))
                .expect("query")
                .collect::<rusqlite::Result<_>>()
                .expect("rows")
        };
        drop(conn);
        assert_eq!(
            remaining,
            survivors.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
            "exactly the 3 server-side deletions must be shed, nothing else"
        );
        assert_eq!(
            server.request_count_matching(FULL_DTO_MARKER),
            0,
            "a deletion-only mismatch must cost zero full DTOs"
        );
        assert_eq!(
            server.request_count_matching(BY_IDS_MARKER),
            0,
            "and zero by-ids repair fetches"
        );
        assert_eq!(
            server.request_count_matching(SWEEP_PAGE_MARKER),
            1,
            "one ids-only page covers a library this size"
        );

        // Convergence: a second pass must find the library in agreement and sweep nothing.
        let sweep_pages_after_first = server.request_count_matching(SWEEP_PAGE_MARKER);
        server.route(
            "/Items",
            &[("parentId", view_id), ("limit", "20")],
            json!({
                "Items": survivors.iter().rev().map(|id| json!({ "Id": id })).collect::<Vec<_>>(),
                "TotalRecordCount": survivors.len(),
            }),
        );
        reconcile_all(&mirror.state).await;
        assert_eq!(
            server.request_count_matching(SWEEP_PAGE_MARKER),
            sweep_pages_after_first,
            "the counts converged, so the next pass must not sweep again"
        );
    }

    /// Both directions in one pass: the sweep must prune a dropped id and fetch a gained one.
    #[tokio::test]
    async fn reconcile_sweep_handles_orphans_and_missing_ids_in_one_pass() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let view_id = "11111111-1111-1111-1111-111111111111";
        let kept = "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa";
        let orphan = "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb";
        let arrival = "cccccccc-cccc-cccc-cccc-cccccccccccc";

        server.route(
            "/UserViews",
            &[],
            json!({ "Items": [{ "Id": view_id, "Name": "Movies", "CollectionType": "movies" }] }),
        );
        // Count-neutral drift (one out, one in), caught by the newest-ids probe.
        server.route(
            "/Items",
            &[("parentId", view_id), ("limit", "1")],
            json!({ "Items": [], "TotalRecordCount": 2 }),
        );
        server.route(
            "/Items",
            &[("parentId", view_id), ("limit", "20")],
            json!({ "Items": [{ "Id": arrival }, { "Id": kept }], "TotalRecordCount": 2 }),
        );
        route_sweep_enumeration(&server, view_id, &[kept, arrival]);
        route_by_ids(&server, &[movie_json(arrival, "Brand New")]);

        let mirror = TestMirror::new(client);
        mirror
            .state
            .writer
            .upsert_views(vec![crate::ViewRow {
                id: view_id.to_string(),
                name: "Movies".to_string(),
                collection_type: "movies".to_string(),
                item_type: "CollectionFolder".to_string(),
            }])
            .await;
        let seeded: Vec<BaseItemDto> = [kept, orphan]
            .iter()
            .map(|id| serde_json::from_value(movie_json(id, "Seeded")).expect("dto"))
            .collect();
        mirror
            .state
            .writer
            .upsert_items_scoped(seeded, Some(view_id.to_string()))
            .await;
        assert_eq!(mirror.item_count().await, 2);

        reconcile_all(&mirror.state).await;
        mirror.state.writer.barrier().await;

        let conn = mirror.state.read_pool.acquire();
        let remaining: Vec<String> = {
            let mut stmt = conn
                .prepare("SELECT id FROM items ORDER BY id")
                .expect("prepare");
            stmt.query_map([], |r| r.get(0))
                .expect("query")
                .collect::<rusqlite::Result<_>>()
                .expect("rows")
        };
        drop(conn);
        assert_eq!(
            remaining,
            vec![kept.to_string(), arrival.to_string()],
            "the orphan must go, the arrival must land, the untouched row must stay"
        );
        assert_eq!(
            server.request_count_matching(BY_IDS_MARKER),
            1,
            "one repair fetch, covering only the arrival"
        );
        assert_eq!(
            mirror.item_name(kept).await.as_deref(),
            Some("Seeded"),
            "an id present on both sides must not be re-fetched or rewritten"
        );
    }

    /// A sweep that fails partway (by-ids repair 404s after enumeration succeeds) must leave
    /// the mirror exactly as it was and not fall back to a full breadth walk; the mismatch
    /// stands so the next pass retries and converges.
    #[tokio::test]
    async fn reconcile_sweep_failure_keeps_prior_state_and_stays_retryable() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let view_id = "11111111-1111-1111-1111-111111111111";
        let orphan = "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa";
        let arrival = "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb";

        server.route(
            "/UserViews",
            &[],
            json!({ "Items": [{ "Id": view_id, "Name": "Movies", "CollectionType": "movies" }] }),
        );
        server.route(
            "/Items",
            &[("parentId", view_id), ("limit", "1")],
            json!({ "Items": [], "TotalRecordCount": 1 }),
        );
        server.route(
            "/Items",
            &[("parentId", view_id), ("limit", "20")],
            json!({ "Items": [{ "Id": arrival }], "TotalRecordCount": 1 }),
        );
        route_sweep_enumeration(&server, view_id, &[arrival]);
        // No by-ids route yet: the repair fetch 404s.

        let mirror = TestMirror::new(client);
        mirror
            .state
            .writer
            .upsert_views(vec![crate::ViewRow {
                id: view_id.to_string(),
                name: "Movies".to_string(),
                collection_type: "movies".to_string(),
                item_type: "CollectionFolder".to_string(),
            }])
            .await;
        let seed: BaseItemDto = serde_json::from_value(movie_json(orphan, "Doomed")).expect("dto");
        mirror
            .state
            .writer
            .upsert_items_scoped(vec![seed], Some(view_id.to_string()))
            .await;

        reconcile_all(&mirror.state).await;
        mirror.state.writer.barrier().await;

        let conn = mirror.state.read_pool.acquire();
        let remaining: Vec<String> = {
            let mut stmt = conn
                .prepare("SELECT id FROM items ORDER BY id")
                .expect("prepare");
            stmt.query_map([], |r| r.get(0))
                .expect("query")
                .collect::<rusqlite::Result<_>>()
                .expect("rows")
        };
        drop(conn);
        assert_eq!(
            remaining,
            vec![orphan.to_string()],
            "a failed sweep must delete nothing -- the last-good mirror state stands"
        );
        assert_eq!(
            server.request_count_matching(&format!("limit={PAGE_SIZE}")),
            0,
            "a failed sweep must NOT fall back to the full breadth walk"
        );

        // The mismatch still stands, so the next tick retries and, with the repair fetch
        // now answerable, converges.
        route_by_ids(&server, &[movie_json(arrival, "Arrived")]);
        reconcile_all(&mirror.state).await;
        mirror.state.writer.barrier().await;

        let conn = mirror.state.read_pool.acquire();
        let remaining: Vec<String> = {
            let mut stmt = conn
                .prepare("SELECT id FROM items ORDER BY id")
                .expect("prepare");
            stmt.query_map([], |r| r.get(0))
                .expect("query")
                .collect::<rusqlite::Result<_>>()
                .expect("rows")
        };
        drop(conn);
        assert_eq!(
            remaining,
            vec![arrival.to_string()],
            "the retry must converge: orphan pruned, arrival fetched"
        );
    }

    /// `prune_library` is scoped by `library_id`, so a BoxSet member living in another
    /// library must survive a sweep of the collections library, along with its
    /// `collection_members` row.
    #[tokio::test]
    async fn reconcile_sweep_does_not_delete_items_that_live_in_another_library() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let boxsets_view = "11111111-1111-1111-1111-111111111111";
        let movies_view = "22222222-2222-2222-2222-222222222222";
        let live_boxset = "33333333-3333-3333-3333-333333333333";
        let dead_boxset = "44444444-4444-4444-4444-444444444444";
        let shared_member = "55555555-5555-5555-5555-555555555555";

        server.route(
            "/UserViews",
            &[],
            json!({ "Items": [
                { "Id": boxsets_view, "Name": "Collections", "CollectionType": "boxsets" },
                { "Id": movies_view, "Name": "Movies", "CollectionType": "movies" },
            ] }),
        );
        // One of the two locally-known BoxSets is gone server-side.
        server.route(
            "/Items",
            &[("parentId", boxsets_view), ("limit", "1")],
            json!({ "Items": [], "TotalRecordCount": 1 }),
        );
        route_sweep_enumeration(&server, boxsets_view, &[live_boxset]);
        // Post-sweep membership refresh for the surviving BoxSet.
        server.route(
            "/Items",
            &[("parentId", live_boxset), ("recursive", "false")],
            json!({ "Items": [{ "Id": shared_member, "Name": "Shared", "Type": "Movie" }] }),
        );

        let mirror = TestMirror::new(client);
        mirror
            .state
            .writer
            .upsert_views(vec![crate::ViewRow {
                id: boxsets_view.to_string(),
                name: "Collections".to_string(),
                collection_type: "boxsets".to_string(),
                item_type: "CollectionFolder".to_string(),
            }])
            .await;
        let boxsets: Vec<BaseItemDto> = [live_boxset, dead_boxset]
            .iter()
            .map(|id| {
                serde_json::from_value(json!({ "Id": id, "Name": "Set", "Type": "BoxSet" }))
                    .expect("dto")
            })
            .collect();
        mirror
            .state
            .writer
            .upsert_items_scoped(boxsets, Some(boxsets_view.to_string()))
            .await;
        // The member lives in the Movies library, not stamped with the boxsets library.
        let member: BaseItemDto =
            serde_json::from_value(movie_json(shared_member, "Shared")).expect("dto");
        mirror
            .state
            .writer
            .upsert_items_scoped(vec![member], Some(movies_view.to_string()))
            .await;
        mirror
            .state
            .writer
            .set_collection_members(
                live_boxset.to_string(),
                vec![(shared_member.to_string(), 0)],
            )
            .await;
        mirror
            .state
            .writer
            .set_collection_members(
                dead_boxset.to_string(),
                vec![(shared_member.to_string(), 0)],
            )
            .await;
        assert_eq!(mirror.item_count().await, 3);

        reconcile_all(&mirror.state).await;
        mirror.state.writer.barrier().await;

        let conn = mirror.state.read_pool.acquire();
        let remaining: Vec<String> = {
            let mut stmt = conn
                .prepare("SELECT id FROM items ORDER BY id")
                .expect("prepare");
            stmt.query_map([], |r| r.get(0))
                .expect("query")
                .collect::<rusqlite::Result<_>>()
                .expect("rows")
        };
        drop(conn);
        assert_eq!(
            remaining,
            vec![live_boxset.to_string(), shared_member.to_string()],
            "only the dead BoxSet may be pruned -- its member lives in another library and \
             must survive"
        );
        assert_eq!(
            collection_member_ids(&mirror, live_boxset),
            vec![shared_member.to_string()],
            "the surviving collection keeps its membership (and the sweep still runs the \
             post-resync membership refresh a boxsets library needs)"
        );
        assert!(
            collection_member_ids(&mirror, dead_boxset).is_empty(),
            "the pruned BoxSet's own membership rows must go with it"
        );
    }

    /// The sweep must keep the breadth walk's observability contracts: `is_syncing()` stays
    /// true throughout, `Syncing` is emitted with the drifted library's id, and terminal
    /// `Idle` lands with the in-flight counter already back to zero.
    #[tokio::test]
    async fn reconcile_sweep_reports_syncing_then_idle_and_counts_as_syncing() {
        use std::time::Duration;

        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let view_id = "11111111-1111-1111-1111-111111111111";
        let orphan = "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa";

        server.route(
            "/UserViews",
            &[],
            json!({ "Items": [{ "Id": view_id, "Name": "Movies", "CollectionType": "movies" }] }),
        );
        server.route(
            "/Items",
            &[("parentId", view_id), ("limit", "1")],
            json!({ "Items": [], "TotalRecordCount": 0 }),
        );
        // Slow enumeration page, so the Syncing state is observable rather than raced.
        server.route_delayed(
            "/Items",
            &[
                ("parentId", view_id),
                ("limit", &ID_SWEEP_PAGE_SIZE.to_string()),
            ],
            json!({ "Items": [], "TotalRecordCount": 0 }),
            Duration::from_millis(150),
        );

        let mirror = TestMirror::new(client);
        mirror
            .state
            .writer
            .upsert_views(vec![crate::ViewRow {
                id: view_id.to_string(),
                name: "Movies".to_string(),
                collection_type: "movies".to_string(),
                item_type: "CollectionFolder".to_string(),
            }])
            .await;
        let seed: BaseItemDto = serde_json::from_value(movie_json(orphan, "Doomed")).expect("dto");
        mirror
            .state
            .writer
            .upsert_items_scoped(vec![seed], Some(view_id.to_string()))
            .await;
        mirror.state.writer.barrier().await;

        let mut activity_rx = mirror.state.sync_activity.subscribe();
        assert_eq!(*activity_rx.borrow(), SyncActivity::Idle);

        let state = mirror.state.clone();
        let handle = tokio::spawn(async move { reconcile_all(&state).await });

        activity_rx
            .changed()
            .await
            .expect("activity changed to Syncing");
        assert_eq!(
            *activity_rx.borrow(),
            SyncActivity::Syncing {
                library_name_or_id: view_id.to_string(),
                pages_done: 0,
                items_done: 0,
                total_items: None,
            },
            "the sweep must report progress under the drifted library's id"
        );
        assert!(
            mirror.state.breadth_syncs_in_flight.load(Ordering::Acquire) > 0,
            "is_syncing() must cover the sweep while it runs"
        );

        handle.await.expect("reconcile task");
        activity_rx
            .changed()
            .await
            .expect("activity changed back to Idle");
        assert_eq!(*activity_rx.borrow(), SyncActivity::Idle);
        assert_eq!(
            mirror.state.breadth_syncs_in_flight.load(Ordering::Acquire),
            0,
            "the in-flight counter must be back to zero before the terminal Idle is observable"
        );
    }

    /// Same contract as `breadth_sync_yields_while_playback_is_active`, for
    /// the sweep: no enumeration page may go out while a stream is running,
    /// and the sweep must resume and converge once playback stops. Real time
    /// (not `start_paused`), matching the breadth-yield test's rationale --
    /// the sweep does live loopback HTTP and auto-advance races reqwest's own
    /// timers.
    #[tokio::test]
    async fn reconcile_sweep_yields_while_playback_is_active() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let view_id = "11111111-1111-1111-1111-111111111111";
        let orphan = "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa";

        route_sweep_enumeration(&server, view_id, &[]);

        let mirror = TestMirror::new(client);
        let seed: BaseItemDto = serde_json::from_value(movie_json(orphan, "Doomed")).expect("dto");
        mirror
            .state
            .writer
            .upsert_items_scoped(vec![seed], Some(view_id.to_string()))
            .await;
        mirror.state.writer.barrier().await;
        mirror.state.playback_active.store(true, Ordering::Release);

        let state = mirror.state.clone();
        let view_id_owned = view_id.to_string();
        let handle =
            tokio::spawn(async move { reconcile_sweep(&state, &view_id_owned, "movies").await });

        // Several yield-poll cycles: with playback active the sweep must issue no page.
        tokio::time::sleep(PLAYBACK_YIELD_POLL * 4).await;
        assert_eq!(
            server.request_count("/Items"),
            0,
            "no sweep page may be fetched while playback is active"
        );

        mirror.state.playback_active.store(false, Ordering::Release);
        let outcome = handle.await.expect("join").expect("sweep must succeed");
        assert_eq!(outcome.orphans_removed, 1);
        assert_eq!(mirror.item_count().await, 0, "the resumed sweep must prune");
    }

    /// `local_summary`'s count must cover every item type under the library, virtual
    /// placeholders included, matching `reconcile_view`'s unrestricted server-count probe --
    /// otherwise a healthy mirror with an unaired episode would resync forever.
    #[tokio::test]
    async fn local_summary_counts_virtual_items_same_as_the_server_side_probe() {
        let client = JellyfinClient::from_token("http://127.0.0.1:0", identity(), "tok");
        let mirror = TestMirror::new(client);
        let view_id = "11111111-1111-1111-1111-111111111111";

        let virtual_dto: BaseItemDto = serde_json::from_value(json!({
            "Id": "22222222-2222-2222-2222-222222222222", "Name": "Unaired",
            "Type": "Episode", "LocationType": "Virtual"
        }))
        .expect("dto");
        mirror
            .state
            .writer
            .upsert_items_scoped(vec![virtual_dto], Some(view_id.to_string()))
            .await;
        mirror.state.writer.barrier().await;

        let (local_count, _) = local_summary(&mirror.state, view_id, &["Episode"]).await;
        assert_eq!(
            local_count, 1,
            "a virtual episode must count toward local_summary's total, matching the server's \
             own unfiltered recursive count"
        );
    }

    /// A virtual placeholder's `date_created` can exceed the server's real
    /// `DateLastMediaAdded`; `local_summary`'s date probe must exclude `is_virtual` rows or
    /// it would permanently mask a real virtual-to-real episode swap.
    #[tokio::test]
    async fn local_summary_date_probe_excludes_virtual_rows() {
        let client = JellyfinClient::from_token("http://127.0.0.1:0", identity(), "tok");
        let mirror = TestMirror::new(client);
        let view_id = "11111111-1111-1111-1111-111111111111";

        let real_dto: BaseItemDto = serde_json::from_value(json!({
            "Id": "22222222-2222-2222-2222-222222222222", "Name": "S01E01",
            "Type": "Episode", "LocationType": "FileSystem",
            "DateCreated": "2024-01-01T00:00:00Z"
        }))
        .expect("dto");
        // A virtual placeholder whose DateCreated is far in the future relative to the real
        // episode above.
        let virtual_dto: BaseItemDto = serde_json::from_value(json!({
            "Id": "33333333-3333-3333-3333-333333333333", "Name": "S01E02",
            "Type": "Episode", "LocationType": "Virtual",
            "DateCreated": "2099-01-01T00:00:00Z"
        }))
        .expect("dto");
        mirror
            .state
            .writer
            .upsert_items_scoped(vec![real_dto, virtual_dto], Some(view_id.to_string()))
            .await;
        mirror.state.writer.barrier().await;

        let (local_count, local_newest) = local_summary(&mirror.state, view_id, &["Episode"]).await;
        assert_eq!(local_count, 2, "both rows count toward the total");
        assert_eq!(
            // `to_rfc3339()` normalizes a Z-suffixed input to an explicit +00:00 offset.
            local_newest.as_deref(),
            Some("2024-01-01T00:00:00+00:00"),
            "the virtual row's future date must not win the MAX() -- only the real episode's \
             date_created should surface"
        );
    }

    /// (c): `local_summary`'s reconcile probe must be answerable from `idx_items_latest_virtual`
    /// alone -- no per-row lookup into `items`.
    #[test]
    fn local_summary_query_is_covering_index_only() {
        let (_dir, conn) = crate::schema::open_test_db();
        // Mirrors `local_summary`'s generated SQL exactly for a one-type `item_types` list.
        let plan_sql = "EXPLAIN QUERY PLAN SELECT COUNT(*), \
             MAX(CASE WHEN item_type IN (?) AND is_virtual = 0 THEN date_created END) \
             FROM items WHERE library_id = ?";
        let mut stmt = conn.prepare(plan_sql).expect("prepare explain");
        let plan: Vec<String> = stmt
            .query_map(rusqlite::params!["Episode", "lib1"], |row| {
                row.get::<_, String>(3)
            })
            .expect("query")
            .collect::<rusqlite::Result<_>>()
            .expect("rows");
        assert!(
            plan.iter()
                .any(|l| l.contains("COVERING INDEX idx_items_latest_virtual")),
            "local_summary's reconcile count must be index-only, plan: {plan:?}"
        );
    }

    /// A virtual placeholder's inflated `date_created` (realistic, unlike
    /// `reconcile_converges_a_virtual_to_real_episode_id_swap`'s no-date seed) must not
    /// prevent the count-neutral virtual-to-real swap from being caught.
    #[tokio::test]
    async fn reconcile_catches_virtual_to_real_swap_even_with_a_future_virtual_date() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let view_id = "11111111-1111-1111-1111-111111111111";
        let old_virtual_id = "22222222-2222-2222-2222-222222222222";
        let new_real_id = "33333333-3333-3333-3333-333333333333";

        server.route(
            "/UserViews",
            &[],
            json!({ "Items": [{
                "Id": view_id, "Name": "Shows", "CollectionType": "tvshows",
                "DateLastMediaAdded": "2026-08-13T00:00:00Z"
            }] }),
        );
        // Count-neutral swap: the date probe must ignore the future-dated virtual row.
        server.route(
            "/Items",
            &[("parentId", view_id), ("limit", "1")],
            json!({ "Items": [], "TotalRecordCount": 1 }),
        );
        route_sweep_enumeration(&server, view_id, &[new_real_id]);
        route_by_ids(
            &server,
            &[json!({
                "Id": new_real_id, "Name": "S01E01", "Type": "Episode",
                "LocationType": "FileSystem", "DateCreated": "2026-08-13T00:00:00Z"
            })],
        );

        let mirror = TestMirror::new(client);
        mirror
            .state
            .writer
            .upsert_views(vec![crate::ViewRow {
                id: view_id.to_string(),
                name: "Shows".to_string(),
                collection_type: "tvshows".to_string(),
                item_type: "CollectionFolder".to_string(),
            }])
            .await;
        // The dead virtual placeholder, dated after the server's real DateLastMediaAdded.
        let virtual_dto: BaseItemDto = serde_json::from_value(json!({
            "Id": old_virtual_id, "Name": "S01E01", "Type": "Episode",
            "LocationType": "Virtual", "DateCreated": "2026-08-14T00:00:00Z"
        }))
        .expect("dto");
        mirror
            .state
            .writer
            .upsert_items_scoped(vec![virtual_dto], Some(view_id.to_string()))
            .await;
        assert_eq!(mirror.item_count().await, 1);

        reconcile_all(&mirror.state).await;
        mirror.state.writer.barrier().await;

        let conn = mirror.state.read_pool.acquire();
        let rows: Vec<(String, i64)> = {
            let mut stmt = conn
                .prepare("SELECT id, is_virtual FROM items ORDER BY id")
                .expect("prepare");
            stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
                .expect("query")
                .collect::<rusqlite::Result<_>>()
                .expect("rows")
        };
        assert_eq!(
            rows,
            vec![(new_real_id.to_string(), 0)],
            "the virtual-to-real swap must still be caught (and converged) even though the \
             virtual row's own date_created is in the future relative to the server's real \
             DateLastMediaAdded"
        );
    }

    // --- Coordinator scope additions: startup/reconnect reconcile, WS
    // nested-item library_id stamping, sync_activity observable -----------

    /// A populated-mirror launch (`needs_initial_sync = false`) must run `reconcile_all`
    /// promptly at startup, not only wait for `reconcile_timer`'s first tick.
    #[tokio::test]
    async fn populated_mirror_startup_runs_reconcile_at_t0_not_only_on_the_timer() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let view_id = "11111111-1111-1111-1111-111111111111";

        server.route(
            "/UserViews",
            &[],
            json!({ "Items": [{ "Id": view_id, "Name": "Movies", "CollectionType": "movies" }] }),
        );
        server.route("/Shows/NextUp", &[], json!({ "Items": [] }));
        // The server reports 1 item under this library; the mirror is seeded with 0.
        server.route(
            "/Items",
            &[("parentId", view_id), ("limit", "1")],
            json!({ "Items": [], "TotalRecordCount": 1 }),
        );
        route_sweep_enumeration(&server, view_id, &["aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa"]);
        route_by_ids(
            &server,
            &[movie_json("aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa", "A")],
        );

        let mirror = TestMirror::new(client);
        // A "populated, but this one library drifted" mirror: the view is known locally,
        // just missing the item the server now reports.
        mirror
            .state
            .writer
            .upsert_views(vec![crate::ViewRow {
                id: view_id.to_string(),
                name: "Movies".to_string(),
                collection_type: "movies".to_string(),
                item_type: "CollectionFolder".to_string(),
            }])
            .await;
        assert_eq!(mirror.item_count().await, 0);

        let (_bus_tx, bus_rx) = broadcast::channel(16);
        // needs_initial_sync = false: the branch Mirror::open takes for an already-populated
        // database.
        spawn(mirror.state.clone(), bus_rx, false, foreground());

        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(5);
        loop {
            if mirror.item_count().await == 1 {
                break;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "populated-mirror startup must run reconcile_all promptly -- the mismatched \
                 item never arrived within the timeout, so it isn't running at t=0"
            );
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
    }

    /// The warm-launch startup pass must call `sync_resume_guarded` itself, not only `initial_sync`,
    /// or a UserData-only change is invisible to `delta_sync` on every warm launch.
    #[tokio::test]
    async fn warm_launch_startup_refreshes_resume() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let resume_id = "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb";

        // No views, so the flatten/breadth-walk parts of the warm-launch pass are no-ops.
        server.route("/UserViews", &[], json!({ "Items": [] }));
        server.route("/Shows/NextUp", &[], json!({ "Items": [] }));
        server.route(
            "/UserItems/Resume",
            &[],
            json!({ "Items": [movie_json(resume_id, "Resumable Movie")] }),
        );

        let mirror = TestMirror::new(client);
        assert_eq!(mirror.item_count().await, 0);

        let (_bus_tx, bus_rx) = broadcast::channel(16);
        spawn(mirror.state.clone(), bus_rx, false, foreground());

        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(5);
        loop {
            if mirror.item_name(resume_id).await.as_deref() == Some("Resumable Movie") {
                break;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "warm-launch startup must call sync_resume -- the Resume item never \
                 landed in the mirror within the timeout"
            );
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
    }

    /// A failed `sync_resume_guarded` fetch (404, unstaged route) must not abort the rest of the
    /// warm-launch pass; `refresh_next_up`'s item must still land.
    #[tokio::test]
    async fn warm_launch_resume_failure_does_not_abort_the_pass() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let next_up_id = "cccccccc-cccc-cccc-cccc-cccccccccccc";

        server.route("/UserViews", &[], json!({ "Items": [] }));
        server.route(
            "/Shows/NextUp",
            &[],
            json!({ "Items": [movie_json(next_up_id, "Next Up Episode")] }),
        );
        // `/UserItems/Resume` is deliberately left unrouted -- the mock
        // server 404s it, which `sync_resume_guarded` must log and swallow.

        let mirror = TestMirror::new(client);
        let (_bus_tx, bus_rx) = broadcast::channel(16);
        spawn(mirror.state.clone(), bus_rx, false, foreground());

        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(5);
        loop {
            if mirror.item_name(next_up_id).await.as_deref() == Some("Next Up Episode") {
                break;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "a failed sync_resume must not abort the rest of the warm-launch pass -- \
                 refresh_next_up's item never landed within the timeout"
            );
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
    }

    /// The deferred favorites indexes build once, flip the gate, and signal one `Refresh` so
    /// Home and the drawer re-query; a second call is a silent no-op.
    #[tokio::test]
    async fn ensure_index_group_builds_once_and_signals_a_refresh() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let mirror = TestMirror::new(client);
        let mut changes = mirror.state.changes_tx.subscribe();
        assert!(!mirror.state.index_group_ready(IndexGroup::Favorites));

        ensure_index_group(&mirror.state, IndexGroup::Favorites).await;
        assert!(mirror.state.index_group_ready(IndexGroup::Favorites));
        assert!(matches!(changes.try_recv(), Ok(MirrorChange::Refresh)));

        ensure_index_group(&mirror.state, IndexGroup::Favorites).await;
        assert!(
            changes.try_recv().is_err(),
            "an already-built mirror signals nothing"
        );
    }

    /// docs/32 §3: QuickView's request builds its group off the caller's thread and signals a
    /// `Refresh`; until then the request answers false.
    #[tokio::test]
    async fn a_quickview_request_builds_its_group_and_signals_a_refresh() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let mirror = TestMirror::new(client);
        for group in [IndexGroup::Favorites, IndexGroup::LatestWatched] {
            ensure_index_group(&mirror.state, group).await;
        }
        tokio::spawn(index_group_builder(
            Arc::downgrade(&mirror.state),
            mirror.state.index_group_requested.0.clone(),
        ));
        let mut changes = mirror.state.changes_tx.subscribe();
        let handle = crate::Mirror {
            inner: mirror.state.clone(),
        };
        let now = chrono::Utc::now();
        assert!(!handle.request_quickview_indexes(now));
        let change = tokio::time::timeout(std::time::Duration::from_secs(5), changes.recv())
            .await
            .expect("a change within 5 s");
        assert!(matches!(change, Ok(MirrorChange::Refresh)));
        assert!(mirror.state.index_group_ready(IndexGroup::QuickView));
        assert!(handle.request_quickview_indexes(now));
    }

    /// Zero idle cost: the builder waits with no timer, and dropping its mirror ends it.
    #[tokio::test]
    async fn the_index_group_builder_ends_when_its_mirror_drops() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let mirror = TestMirror::new(client);
        let task = tokio::spawn(index_group_builder(
            Arc::downgrade(&mirror.state),
            mirror.state.index_group_requested.0.clone(),
        ));
        drop(mirror);
        tokio::time::timeout(std::time::Duration::from_secs(5), task)
            .await
            .expect("the builder ends within 5 s")
            .expect("no panic");
    }

    /// A group whose build fails is marked usable for the session, so QuickView never waits on
    /// it forever, and the failure signals a `Refresh` like a success.
    #[tokio::test]
    async fn a_failed_index_build_leaves_its_group_usable_unindexed() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let mirror = TestMirror::new(client);
        {
            let conn = rusqlite::Connection::open(&mirror.state.db_path).expect("open");
            conn.execute_batch("ALTER TABLE items RENAME TO items_gone;")
                .expect("break");
        }
        let mut changes = mirror.state.changes_tx.subscribe();
        ensure_index_group(&mirror.state, IndexGroup::QuickView).await;
        assert!(!mirror.state.index_group_ready(IndexGroup::QuickView));
        assert!(mirror.state.index_group_usable(IndexGroup::QuickView));
        assert!(matches!(changes.try_recv(), Ok(MirrorChange::Refresh)));
    }

    /// The `meta` keys, sorted.
    fn meta_keys(state: &MirrorState) -> Vec<String> {
        let conn = rusqlite::Connection::open(&state.db_path).expect("open");
        let mut stmt = conn
            .prepare("SELECT key FROM meta ORDER BY key")
            .expect("prepare");
        let keys = stmt
            .query_map([], |r| r.get(0))
            .expect("query")
            .collect::<rusqlite::Result<Vec<String>>>()
            .expect("rows");
        keys
    }

    /// docs/32 §1.2, zero idle cost: with QuickView never opened, a Next Up refresh writes only
    /// `next_up_ids` and records no write time.
    #[tokio::test]
    async fn a_next_up_refresh_before_quickview_opens_writes_only_next_up_ids() {
        let server = MockServer::start().await;
        server.route(
            "/Shows/NextUp",
            &[],
            json!({ "Items": [movie_json("33333333-3333-3333-3333-333333333333", "E")] }),
        );
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let mirror = TestMirror::new(client);
        let before = meta_keys(&mirror.state);
        refresh_next_up(&mirror.state).await;
        mirror.state.writer.barrier().await;
        let added: Vec<String> = meta_keys(&mirror.state)
            .into_iter()
            .filter(|k| !before.contains(k))
            .collect();
        assert_eq!(added, ["next_up_ids"]);
        assert_eq!(mirror.state.next_up_written_ms.load(Ordering::Acquire), 0);
    }

    /// Zero idle cost, table v4: once QuickView opened, an unchanged Next Up write signals a
    /// `Refresh` only when a series was watched since the previous write (a Pending row can
    /// end); before QuickView opens, nothing.
    #[tokio::test]
    async fn an_unchanged_next_up_write_signals_a_refresh_only_after_a_watch_since_the_last() {
        let server = MockServer::start().await;
        server.route("/Shows/NextUp", &[], json!({ "Items": [] }));
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let mirror = TestMirror::new(client);
        for group in IndexGroup::ALL {
            ensure_index_group(&mirror.state, group).await;
        }
        let mut changes = mirror.state.changes_tx.subscribe();
        let write = || async {
            refresh_next_up(&mirror.state).await;
            mirror.state.writer.barrier().await;
        };
        write().await;
        while changes.try_recv().is_ok() {}
        write().await;
        assert!(changes.try_recv().is_err(), "never opened");
        let handle = crate::Mirror {
            inner: mirror.state.clone(),
        };
        assert!(handle.request_quickview_indexes(chrono::Utc::now()));
        write().await;
        assert!(changes.try_recv().is_err(), "unchanged, nothing watched");
        {
            let conn = rusqlite::Connection::open(&mirror.state.db_path).expect("open");
            conn.execute_batch(
                "INSERT INTO items (id, item_type, series_id, played, last_played_date, dto, \
                 updated_at) VALUES ('e1', 'Episode', 'show', 1, '2099-01-01T00:00:00Z', '{}', 0);",
            )
            .expect("seed");
        }
        write().await;
        assert!(matches!(changes.try_recv(), Ok(MirrorChange::Refresh)));
        assert!(changes.try_recv().is_err(), "one Refresh");
    }

    /// docs/32 §1.2, table v4: once QuickView opened, a series watched after its open time is
    /// listed for a Pending row until the next Next Up write.
    #[tokio::test]
    async fn a_series_watched_after_quickview_opens_is_listed_until_the_next_up_write() {
        let server = MockServer::start().await;
        server.route("/Shows/NextUp", &[], json!({ "Items": [] }));
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let mirror = TestMirror::new(client);
        for group in [
            IndexGroup::Favorites,
            IndexGroup::LatestWatched,
            IndexGroup::QuickView,
        ] {
            ensure_index_group(&mirror.state, group).await;
        }
        let handle = crate::Mirror {
            inner: mirror.state.clone(),
        };
        assert!(
            handle.watched_since_next_up_write(24).is_empty(),
            "never opened"
        );
        let opened = crate::parse_rfc3339("2026-01-01T00:00:00Z").expect("date");
        assert!(handle.request_quickview_indexes(opened));
        {
            let conn = rusqlite::Connection::open(&mirror.state.db_path).expect("open");
            conn.execute_batch(
                "INSERT INTO items (id, item_type, series_id, played, last_played_date, dto, \
                 updated_at) VALUES \
                 ('e5', 'Episode', 'show-s', 1, '2026-06-01T00:00:00Z', '{}', 0), \
                 ('old', 'Episode', 'show-o', 1, '2025-12-01T00:00:00Z', '{}', 0);",
            )
            .expect("seed");
        }
        let listed = |handle: &crate::Mirror| -> Vec<String> {
            handle
                .watched_since_next_up_write(24)
                .into_iter()
                .map(|r| r.id)
                .collect()
        };
        assert_eq!(listed(&handle), ["e5"]);
        refresh_next_up(&mirror.state).await;
        mirror.state.writer.barrier().await;
        assert!(listed(&handle).is_empty());
    }

    /// docs/25 §4.8: an app-wide group whose build fails stays unbuilt and unmarked, as before
    /// QuickView, so Classic's readers keep their indexed-only path.
    #[tokio::test]
    async fn a_failed_app_wide_index_build_marks_nothing() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let mirror = TestMirror::new(client);
        {
            let conn = rusqlite::Connection::open(&mirror.state.db_path).expect("open");
            conn.execute_batch("ALTER TABLE items RENAME TO items_gone;")
                .expect("break");
        }
        let mut changes = mirror.state.changes_tx.subscribe();
        ensure_index_group(&mirror.state, IndexGroup::Favorites).await;
        assert_eq!(mirror.state.failed_index_groups.load(Ordering::Acquire), 0);
        assert!(!mirror.state.index_group_usable(IndexGroup::Favorites));
        assert!(
            changes.try_recv().is_err(),
            "no Refresh for an unbuilt app-wide group"
        );
    }

    /// A favorite toggled on another client lands only through `sync_favorites`: the server's
    /// list wins in both directions, and a failed fetch leaves the flags alone.
    #[tokio::test]
    async fn sync_favorites_mirrors_the_server_list_and_keeps_flags_on_failure() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let was_favorite = "22222222-2222-2222-2222-222222222222";
        let now_favorite = "33333333-3333-3333-3333-333333333333";
        let mut old = movie_json(was_favorite, "Old Favorite");
        old["UserData"] = json!({ "IsFavorite": true });
        server.route(
            "/UserItems/Resume",
            &[],
            json!({ "Items": [old, movie_json(now_favorite, "New Favorite")] }),
        );
        let mirror = TestMirror::new(client);
        sync_resume_guarded(&mirror.weak()).await;
        mirror.state.writer.barrier().await;
        let favorites = |state: &MirrorState| -> Vec<String> {
            state
                .read_pool
                .acquire()
                .prepare("SELECT id FROM items WHERE is_favorite = 1")
                .expect("prepare")
                .query_map([], |r| r.get(0))
                .expect("query")
                .collect::<rusqlite::Result<_>>()
                .expect("rows")
        };

        // A snapshot only rewrites rows written strictly before its start, and the write clock
        // is whole milliseconds: let it tick past the resume rows so a fast host (release
        // build) cannot land both in one millisecond and shield them.
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;

        // No `/Items` route yet: the fetch fails and the old flag must survive.
        sync_favorites(&mirror.state).await;
        mirror.state.writer.barrier().await;
        assert_eq!(favorites(&mirror.state), vec![was_favorite.to_string()]);

        server.route(
            "/Items",
            &[("isFavorite", "true")],
            json!({ "Items": [{ "Id": now_favorite }], "TotalRecordCount": 1 }),
        );
        sync_favorites(&mirror.state).await;
        mirror.state.writer.barrier().await;
        assert_eq!(favorites(&mirror.state), vec![now_favorite.to_string()]);
    }

    /// A warm-launch startup pass run twice against byte-identical server fixtures must emit
    /// zero change events the second time: `sync_views`'s `ViewsChanged` gate
    /// (`writer::apply_replace_views`), the DTO no-op skip (`writer::apply_upsert_items_scoped`),
    /// and `refresh_next_up`'s `next_up_ids` gate (`writer::apply_set_next_up_ids`) must all hold
    /// together, not just individually.
    #[tokio::test]
    async fn identical_warm_launch_pass_emits_no_changes_the_second_time() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let view_id = "11111111-1111-1111-1111-111111111111";
        let movie_id = "22222222-2222-2222-2222-222222222222";
        let episode_id = "33333333-3333-3333-3333-333333333333";

        server.route(
            "/UserViews",
            &[],
            json!({ "Items": [{
                "Id": view_id, "Name": "Movies", "CollectionType": "movies",
                "Type": "CollectionFolder"
            }] }),
        );
        server.route(
            "/UserItems/Resume",
            &[],
            json!({ "Items": [movie_json(movie_id, "A Movie")] }),
        );
        server.route(
            "/Shows/NextUp",
            &[],
            json!({ "Items": [movie_json(episode_id, "An Episode")] }),
        );

        let mirror = TestMirror::new(client);
        let mut changes = mirror.state.changes_tx.subscribe();

        sync_views(&mirror.state).await;
        sync_resume_guarded(&mirror.weak()).await;
        refresh_next_up(&mirror.state).await;
        mirror.state.writer.barrier().await;
        assert!(
            changes.try_recv().is_ok(),
            "the first pass against a fresh mirror must report real changes"
        );
        while changes.try_recv().is_ok() {}

        // Second pass: same routes, same bytes, nothing changed server-side.
        sync_views(&mirror.state).await;
        sync_resume_guarded(&mirror.weak()).await;
        refresh_next_up(&mirror.state).await;
        mirror.state.writer.barrier().await;

        assert!(
            changes.try_recv().is_err(),
            "an identical warm-launch pass must emit no change events the second time"
        );
    }

    /// `delta_pass`'s Next-Up refresh used to be gated on `total_seen`, the server's raw
    /// `minDateLastSaved` match count -- not on whether anything the no-op comparison lets
    /// through actually changed. A metadata-only re-save (or a delta tick's cursor boundary
    /// re-matching an already-stored, byte-identical item) satisfies that match count with
    /// nothing a user would see move, yet used to re-fetch (and risk re-broadcasting) Next Up
    /// for no visible reason -- the residual source of a startup pass's spurious empty
    /// `Refresh`. `delta_pass` now gates on `upsert_cross_library_items`'s own report of real
    /// change (see `WriterHandle::upsert_items_scoped_reporting`).
    #[tokio::test]
    async fn delta_sync_no_op_match_does_not_re_fetch_next_up() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let movie_id = "88888888-8888-8888-8888-888888888888";

        // No views: reconcile/breadth are no-ops, so delta_pass is the only `/Items` caller.
        server.route("/UserViews", &[], json!({ "Items": [] }));
        server.route("/Shows/NextUp", &[], json!({ "Items": [] }));
        server.route(
            "/UserItems/Resume",
            &[],
            json!({ "Items": [movie_json(movie_id, "A Movie")] }),
        );

        let mirror = TestMirror::new(client);
        sync_views(&mirror.state).await;
        sync_resume_guarded(&mirror.weak()).await;
        refresh_next_up(&mirror.state).await;
        mirror.state.writer.barrier().await;
        // No cursor yet: adopts "now" and returns without an `/Items` call.
        delta_sync(&mirror.state).await;
        mirror.state.writer.barrier().await;
        assert_eq!(
            server.request_count("/Shows/NextUp"),
            1,
            "sanity: only the startup pass's own refresh_next_up call so far"
        );

        // A later delta tick's `minDateLastSaved` query re-matches the same, byte-identical
        // item -- the no-op comparison discards it, so nothing actually changed.
        server.route(
            "/Items",
            &[],
            json!({ "Items": [movie_json(movie_id, "A Movie")], "TotalRecordCount": 1 }),
        );
        let mut changes = mirror.state.changes_tx.subscribe();
        delta_sync(&mirror.state).await;
        mirror.state.writer.barrier().await;

        assert_eq!(
            server.request_count("/Shows/NextUp"),
            1,
            "a delta match the no-op comparison discarded must not re-fetch Next Up"
        );
        assert!(
            changes.try_recv().is_err(),
            "a delta pass that changed nothing must emit no change events"
        );
    }

    /// A changed `played`/position in an otherwise-identical Resume fixture must still be
    /// reported -- the no-op skip must never mask a genuine watch-state change. The "before"
    /// row is seeded directly through the writer (the mock server only answers one query
    /// shape per path -- see `mock_server::MockServer::route`), so `sync_resume_guarded`'s one real
    /// HTTP fetch is exactly the moved-position response.
    #[tokio::test]
    async fn resume_position_change_still_emits_a_change() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let movie_id = "77777777-7777-7777-7777-777777777777";

        let mirror = TestMirror::new(client);
        let old_item: BaseItemDto = serde_json::from_value(json!({
            "Id": movie_id, "Name": "A Movie", "Type": "Movie",
            "UserData": { "PlaybackPositionTicks": 1000, "Played": false }
        }))
        .expect("deserialize seed item");
        mirror.state.writer.upsert_items(vec![old_item]).await;
        mirror.state.writer.barrier().await;

        let mut changes = mirror.state.changes_tx.subscribe();

        server.route(
            "/UserItems/Resume",
            &[],
            json!({ "Items": [{
                "Id": movie_id, "Name": "A Movie", "Type": "Movie",
                "UserData": { "PlaybackPositionTicks": 5000, "Played": false }
            }] }),
        );
        // The guarded write skips rows stamped in its own start millisecond.
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        sync_resume_guarded(&mirror.weak()).await;
        mirror.state.writer.barrier().await;

        match changes.try_recv() {
            Ok(MirrorChange::Upserted { ids, .. }) => assert_eq!(ids, vec![movie_id.to_string()]),
            other => panic!("expected an Upserted change for the moved position, got {other:?}"),
        }
    }

    /// An item aging out of Next Up (no longer returned, with no other item's DTO changing)
    /// must still surface as a change: `query::next_up` is driven entirely by `meta.next_up_ids`,
    /// which no per-item upsert event would otherwise reflect. `resume()` has no equivalent gap
    /// -- unlike Next Up it's derived straight from indexed `played`/position columns, so an
    /// item leaving Resume is inherently a DTO change the no-op comparison already catches.
    /// The "before" list is seeded directly through the writer (the mock server only answers
    /// one query shape per path), so `refresh_next_up`'s one real HTTP fetch is exactly the
    /// shrunk response.
    #[tokio::test]
    async fn next_up_item_aging_out_still_emits_a_change() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let staying_id = "55555555-5555-5555-5555-555555555555";
        let aging_out_id = "66666666-6666-6666-6666-666666666666";

        let mirror = TestMirror::new(client);
        mirror
            .state
            .writer
            .set_next_up_ids(vec![staying_id.to_string(), aging_out_id.to_string()])
            .await;
        mirror.state.writer.barrier().await;

        let mut changes = mirror.state.changes_tx.subscribe();

        // `aging_out_id` simply no longer qualifies server-side (e.g. past
        // `nextUpDateCutoff`) -- neither item's own data changed.
        server.route(
            "/Shows/NextUp",
            &[],
            json!({ "Items": [movie_json(staying_id, "Staying Episode")] }),
        );
        refresh_next_up(&mirror.state).await;
        mirror.state.writer.barrier().await;

        let mut saw_refresh = false;
        while let Ok(change) = changes.try_recv() {
            if matches!(change, MirrorChange::Refresh) {
                saw_refresh = true;
            }
        }
        assert!(
            saw_refresh,
            "an item aging out of Next Up must still surface as a change even though no \
             item's own DTO differed"
        );
    }

    /// Root cause of a phantom warm-launch "change": a movie the breadth walk already
    /// flattened onto its view, then re-fetched by `sync_resume_guarded` with the server's raw,
    /// un-flattened folder `ParentId` (same fixture shape as
    /// `writer::tests::resume_refresh_does_not_evict_a_movie_from_its_library_grid`), must not
    /// be reported as changed: the stored DTO blob has to resolve the same authoritative-parent
    /// rule `UPSERT_ITEM_SQL`'s CASE applies to the column (see `writer::resolve_parent_id`),
    /// not just compare raw bytes.
    #[tokio::test]
    async fn resume_raw_parent_id_after_breadth_flatten_is_not_a_change() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let view_id = "11111111-1111-1111-1111-111111111111";
        let folder_id = "44444444-4444-4444-4444-444444444444";
        let movie_id = "22222222-2222-2222-2222-222222222222";

        let mirror = TestMirror::new(client);
        mirror
            .state
            .writer
            .replace_views(vec![crate::ViewRow {
                id: view_id.to_string(),
                name: "Movies".to_string(),
                collection_type: "movies".to_string(),
                item_type: "CollectionFolder".to_string(),
            }])
            .await;

        server.route(
            "/Items",
            &[("parentId", view_id), ("startIndex", "0")],
            json!({ "Items": [movie_json(movie_id, "A Movie")], "TotalRecordCount": 1 }),
        );
        assert!(sync_library_breadth(&mirror.weak(), view_id, "movies").await);
        mirror.state.writer.barrier().await;

        let mut changes = mirror.state.changes_tx.subscribe();

        server.route(
            "/UserItems/Resume",
            &[],
            json!({ "Items": [{
                "Id": movie_id, "Name": "A Movie", "Type": "Movie", "ParentId": folder_id
            }] }),
        );
        sync_resume_guarded(&mirror.weak()).await;
        mirror.state.writer.barrier().await;

        assert!(
            changes.try_recv().is_err(),
            "the breadth walk's flattened parent id must survive an un-flattened Resume \
             upsert with no reported change"
        );
    }

    /// Long-lived-session convergence: the `NeedsReconcile` bus event (WS
    /// reconnect) must also refresh Resume, not just delta/reconcile --
    /// otherwise a session that never restarts (so `initial_sync`/the
    /// warm-launch pass never run again) could carry a stale Resume shelf
    /// for its entire lifetime.
    #[tokio::test]
    async fn needs_reconcile_requests_a_user_state_refresh() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let resume_id = "dddddddd-dddd-dddd-dddd-dddddddddddd";

        server.route("/UserViews", &[], json!({ "Items": [] }));
        server.route(
            "/UserItems/Resume",
            &[],
            json!({ "Items": [movie_json(resume_id, "Reconciled Resume Item")] }),
        );

        let mirror = TestMirror::new(client);
        assert_eq!(mirror.item_count().await, 0);

        apply_bus_event(&mirror.state, BusEvent::NeedsReconcile).await;

        assert_eq!(
            mirror.state.take_user_state_reasons(),
            Some(UserStateReason::Reconnect),
            "NeedsReconcile must ask the refresher for a run so a long-lived session's Resume \
             shelf converges without waiting for a full restart"
        );
        assert_eq!(
            server.request_count("/UserItems/Resume"),
            0,
            "the handler never refreshes inline"
        );
    }

    /// (a): the first post-launch `NeedsReconcile` must not duplicate an in-progress startup
    /// pass's own delta+reconcile -- only the user-state request is made.
    #[tokio::test]
    async fn first_connect_during_startup_runs_one_reconcile_total() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        server.route("/UserItems/Resume", &[], json!({ "Items": [] }));
        // No /UserViews route staged: reconcile_all's fetch would 404 (and be logged, not
        // panic), but a hit still proves the skip failed via the assertion below.

        let mirror = TestMirror::new(client);
        mirror
            .state
            .startup_pass_active
            .store(true, Ordering::Release);

        apply_bus_event(&mirror.state, BusEvent::NeedsReconcile).await;

        assert_eq!(
            mirror.state.take_user_state_reasons(),
            Some(UserStateReason::Reconnect),
            "the user-state refresh is still requested on the first connect"
        );
        assert_eq!(
            server.request_count("/UserViews"),
            0,
            "delta+reconcile must be skipped: the startup pass already covers the first connect"
        );
        assert!(mirror.state.first_reconcile_handled.load(Ordering::Acquire));
        assert!(
            next_up_was_requested(&mirror.state).await,
            "Next Up is still asked for: an offline window's UserDataChanged is lost"
        );
    }

    /// Whether a Next Up request is pending, consuming it.
    async fn next_up_was_requested(state: &MirrorState) -> bool {
        tokio::time::timeout(
            std::time::Duration::from_millis(50),
            state.next_up_requested.0.notified(),
        )
        .await
        .is_ok()
    }

    /// (a): a second connect arriving while the startup pass is still active is not exempt --
    /// only the very first one is.
    #[tokio::test]
    async fn second_connect_during_startup_runs_the_handler_fully() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        server.route("/UserItems/Resume", &[], json!({ "Items": [] }));
        server.route("/UserViews", &[], json!({ "Items": [] }));

        let mirror = TestMirror::new(client);
        mirror
            .state
            .startup_pass_active
            .store(true, Ordering::Release);

        apply_bus_event(&mirror.state, BusEvent::NeedsReconcile).await; // first: skipped
        assert!(next_up_was_requested(&mirror.state).await);
        apply_bus_event(&mirror.state, BusEvent::NeedsReconcile).await; // second: full
        assert!(
            next_up_was_requested(&mirror.state).await,
            "a full reconnect asks for Next Up too"
        );

        assert_eq!(
            server.request_count("/UserViews"),
            1,
            "the second connect's reconcile must run in full even while the startup pass is \
             still active"
        );
    }

    /// (a): once the startup pass has completed, even the first `NeedsReconcile` a mirror
    /// sees must run the handler fully -- the exemption only covers an active pass.
    #[tokio::test]
    async fn needs_reconcile_runs_fully_once_startup_pass_has_completed() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        server.route("/UserItems/Resume", &[], json!({ "Items": [] }));
        server.route("/UserViews", &[], json!({ "Items": [] }));

        let mirror = TestMirror::new(client);
        // Simulates a startup pass that ran and finished before this connect landed.
        mirror
            .state
            .startup_pass_active
            .store(true, Ordering::Release);
        mirror
            .state
            .startup_pass_active
            .store(false, Ordering::Release);

        apply_bus_event(&mirror.state, BusEvent::NeedsReconcile).await;

        assert_eq!(
            server.request_count("/UserViews"),
            1,
            "delta+reconcile must run in full once the startup pass is no longer active"
        );
    }

    /// Drives `event_bus::supervise`'s reconnect signal (`NeedsReconcile` on every connect)
    /// through `bus_listener` end-to-end, asserting `reconcile_all` heals a mismatch
    /// immediately without waiting on `reconcile_timer`.
    #[tokio::test]
    async fn bus_listener_reconciles_immediately_on_reconnect_signal() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let view_id = "11111111-1111-1111-1111-111111111111";

        server.route(
            "/UserViews",
            &[],
            json!({ "Items": [{ "Id": view_id, "Name": "Movies", "CollectionType": "movies" }] }),
        );
        server.route(
            "/Items",
            &[("parentId", view_id), ("limit", "1")],
            json!({ "Items": [], "TotalRecordCount": 1 }),
        );
        route_sweep_enumeration(&server, view_id, &["aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa"]);
        route_by_ids(
            &server,
            &[movie_json("aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa", "A")],
        );

        let mirror = TestMirror::new(client);
        mirror
            .state
            .writer
            .upsert_views(vec![crate::ViewRow {
                id: view_id.to_string(),
                name: "Movies".to_string(),
                collection_type: "movies".to_string(),
                item_type: "CollectionFolder".to_string(),
            }])
            .await;
        assert_eq!(mirror.item_count().await, 0);

        let (bus_tx, bus_rx) = broadcast::channel::<BusEvent>(16);
        tokio::spawn(bus_listener(mirror.weak(), bus_rx));

        bus_tx
            .send(BusEvent::NeedsReconcile)
            .expect("send NeedsReconcile");

        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(5);
        loop {
            if mirror.item_count().await == 1 {
                break;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "the reconnect's NeedsReconcile signal must trigger reconcile_all immediately"
            );
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
    }

    /// `resolve_library_ids_via_ancestors` must correctly stamp a brand-new nested item (an
    /// Episode under an already-synced Series) with its series ancestor's own `library_id`,
    /// end-to-end through the WS `LibraryChanged` path.
    #[tokio::test]
    async fn library_changed_stamps_correct_library_id_for_a_nested_new_episode() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let view_id = "11111111-1111-1111-1111-111111111111";
        let series_id = "22222222-2222-2222-2222-222222222222";
        let new_episode_id = "33333333-3333-3333-3333-333333333333";

        server.route(
            "/Items",
            &[("ids", new_episode_id)],
            json!({ "Items": [{
                "Id": new_episode_id, "Name": "S01E01", "Type": "Episode",
                "SeriesId": series_id
            }] }),
        );
        server.route("/Shows/NextUp", &[], json!({ "Items": [] }));

        let mirror = TestMirror::new(client);
        // Seed the series row already scoped to view_id, as a real breadth sync would.
        let series_dto: BaseItemDto =
            serde_json::from_value(json!({ "Id": series_id, "Name": "Show", "Type": "Series" }))
                .expect("dto");
        mirror
            .state
            .writer
            .upsert_items_scoped(vec![series_dto], Some(view_id.to_string()))
            .await;
        // The ancestor-chain lookup reads straight from the read pool, so the series row
        // must be committed first or this races.
        mirror.state.writer.barrier().await;

        apply_server_event(
            &mirror.state,
            ServerEvent::LibraryChanged {
                added: vec![new_episode_id.to_string()],
                updated: vec![],
                removed: vec![],
            },
        )
        .await;
        mirror.state.writer.barrier().await;

        let conn = mirror.state.read_pool.acquire();
        let library_id: Option<String> = conn
            .query_row(
                "SELECT library_id FROM items WHERE id = ?1",
                [new_episode_id],
                |r| r.get(0),
            )
            .expect("row");
        assert_eq!(
            library_id.as_deref(),
            Some(view_id),
            "a new nested episode resolved via its series ancestor must be stamped with the \
             series' own library_id, not left NULL/unresolved"
        );
    }

    /// A breadth walk must hold between pages while playback is active, and resume once it
    /// stops. Real time, not `start_paused`: live loopback HTTP races reqwest's own timers.
    #[tokio::test]
    async fn breadth_sync_yields_while_playback_is_active() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let view_id = "22222222-2222-2222-2222-222222222222";

        server.route(
            "/Items",
            &[("parentId", view_id), ("startIndex", "0")],
            json!({
                "Items": [movie_json("bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb", "B")],
                "TotalRecordCount": 1
            }),
        );

        let mirror = TestMirror::new(client);
        mirror.state.playback_active.store(true, Ordering::Release);

        let weak = mirror.weak();
        let view_id_owned = view_id.to_string();
        let handle =
            tokio::spawn(
                async move { sync_library_breadth(&weak, &view_id_owned, "movies").await },
            );

        // Several yield-poll cycles: with playback active it must issue no page request.
        tokio::time::sleep(PLAYBACK_YIELD_POLL * 4).await;
        assert_eq!(
            server.request_count("/Items"),
            0,
            "no pages may be fetched while playback is active"
        );

        // Playback stops; the held walk must resume and complete.
        mirror.state.playback_active.store(false, Ordering::Release);
        assert!(handle.await.expect("join"), "breadth sync must complete");
        assert!(
            server.request_count("/Items") >= 1,
            "the walk must resume where it left off"
        );
        mirror.state.writer.barrier().await;
        let conn = mirror.state.read_pool.acquire();
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM items", [], |r| r.get(0))
            .expect("count");
        assert_eq!(count, 1, "the resumed walk must commit its page");
    }

    /// `sync_activity()` must transition Idle -> Syncing -> Idle around a breadth sync.
    #[tokio::test]
    async fn breadth_sync_reports_syncing_then_idle_activity() {
        use std::time::Duration;

        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let view_id = "11111111-1111-1111-1111-111111111111";

        server.route_delayed(
            "/Items",
            &[("parentId", view_id), ("startIndex", "0")],
            json!({
                "Items": [movie_json("aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa", "A")],
                "TotalRecordCount": 1
            }),
            Duration::from_millis(150),
        );

        let mirror = TestMirror::new(client);
        let mut activity_rx = mirror.state.sync_activity.subscribe();
        assert_eq!(*activity_rx.borrow(), SyncActivity::Idle);

        let weak = mirror.weak();
        let view_id_owned = view_id.to_string();
        let handle =
            tokio::spawn(
                async move { sync_library_breadth(&weak, &view_id_owned, "movies").await },
            );

        // The page fetch is slow; wait for the transition rather than racing a fixed sleep.
        activity_rx
            .changed()
            .await
            .expect("activity changed to Syncing");
        assert_eq!(
            *activity_rx.borrow(),
            SyncActivity::Syncing {
                library_name_or_id: view_id.to_string(),
                pages_done: 0,
                items_done: 0,
                // First page still in flight: the denominator arrives with the first response.
                total_items: None,
            }
        );

        assert!(
            handle.await.expect("breadth sync task"),
            "breadth sync must complete normally"
        );

        activity_rx
            .changed()
            .await
            .expect("activity changed back to Idle");
        assert_eq!(*activity_rx.borrow(), SyncActivity::Idle);
    }

    /// Reproduces the whole chain end-to-end: a breadth sync flattens a movie onto its view,
    /// then `refresh_resume` upserts it with the server's raw folder `ParentId`;
    /// `children(view_id)` must still find it (`UPSERT_ITEM_SQL`'s `CASE` guard).
    #[tokio::test]
    async fn resume_refresh_does_not_evict_a_movie_from_its_library_grid() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let view_id = "11111111-1111-1111-1111-111111111111";
        let folder_id = "44444444-4444-4444-4444-444444444444";
        let movie_id = "22222222-2222-2222-2222-222222222222";

        let mirror = TestMirror::new(client);
        mirror
            .state
            .writer
            .replace_views(vec![crate::ViewRow {
                id: view_id.to_string(),
                name: "Movies".to_string(),
                collection_type: "movies".to_string(),
                item_type: "CollectionFolder".to_string(),
            }])
            .await;

        server.route(
            "/Items",
            &[("parentId", view_id), ("startIndex", "0")],
            json!({
                "Items": [movie_json(movie_id, "A Movie")],
                "TotalRecordCount": 1
            }),
        );
        assert!(sync_library_breadth(&mirror.weak(), view_id, "movies").await);
        mirror.state.writer.barrier().await;

        let conn = mirror.state.read_pool.acquire();
        assert_eq!(
            crate::query::children(&conn, view_id, crate::Sort::NameAsc, 0, 50).len(),
            1,
            "breadth sync must flatten the movie onto its view"
        );
        drop(conn);

        // The server's raw Resume response: ParentId is the physical folder, not the view.
        server.route(
            "/UserItems/Resume",
            &[],
            json!({ "Items": [{ "Id": movie_id, "Name": "A Movie", "Type": "Movie", "ParentId": folder_id }] }),
        );
        // The guarded write skips rows stamped in its own start millisecond.
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        sync_resume_guarded(&mirror.weak()).await;
        mirror.state.writer.barrier().await;

        let conn = mirror.state.read_pool.acquire();
        assert_eq!(
            crate::query::children(&conn, view_id, crate::Sort::NameAsc, 0, 50).len(),
            1,
            "refresh_resume's raw folder ParentId must not evict the movie from its library grid"
        );
    }

    // --- Incremental delta sync -------------------------------------------

    const DELTA_ITEM_A: &str = "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa";
    const DELTA_ITEM_B: &str = "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb";

    /// The query window always reaches `DELTA_OVERLAP_SLACK` further back than the stored
    /// cursor; a value this module didn't write is rejected rather than guessed at.
    #[test]
    fn delta_query_since_applies_the_overlap_slack() {
        assert_eq!(
            delta_query_since("2026-08-01T00:00:00Z").as_deref(),
            Some("2026-07-31T23:55:00Z")
        );
        // Normalized to UTC, not left in the offset it arrived in.
        assert_eq!(
            delta_query_since("2026-08-01T02:00:00+02:00").as_deref(),
            Some("2026-07-31T23:55:00Z")
        );
        assert_eq!(delta_query_since("not a timestamp"), None);
        assert_eq!(delta_query_since(""), None);
    }

    // --- Next Up cutoff formatting (Settings > Next Up) --------------------

    /// `next_up_date_cutoff(days)` must land within a few seconds of exactly
    /// "now minus `days` days" (not asserting an exact string -- the fn
    /// reads the real clock -- but the arithmetic and RFC3339/UTC shape are
    /// pinned) and must produce a strictly older instant for a larger `days`.
    #[test]
    fn next_up_date_cutoff_subtracts_days_from_now() {
        let zero = next_up_date_cutoff(0);
        let now = chrono::Utc::now();
        let parsed = chrono::DateTime::parse_from_rfc3339(&zero)
            .expect("valid RFC3339")
            .with_timezone(&chrono::Utc);
        assert!(
            (now - parsed).num_seconds().abs() < 5,
            "0-day cutoff should be ~now, got {zero}"
        );
        assert!(zero.ends_with('Z'), "must be UTC ('Z' suffix): {zero}");

        let fourteen = next_up_date_cutoff(14);
        let parsed_14 = chrono::DateTime::parse_from_rfc3339(&fourteen)
            .expect("valid RFC3339")
            .with_timezone(&chrono::Utc);
        let delta_days = (parsed - parsed_14).num_seconds() as f64 / 86_400.0;
        assert!(
            (delta_days - 14.0).abs() < 0.01,
            "expected ~14 days between the 0-day and 14-day cutoffs, got {delta_days}"
        );
    }

    /// One small query picks up both a brand-new item and an in-place update neither
    /// reconcile probe can see, and the cursor moves forward.
    #[tokio::test]
    async fn delta_sync_upserts_new_and_updated_items_and_advances_the_cursor() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let mirror = TestMirror::new(client);

        // An already-mirrored item, carrying the stale name.
        let existing: BaseItemDto =
            serde_json::from_value(movie_json(DELTA_ITEM_A, "Existing Movie (720p)")).expect("dto");
        mirror.state.writer.upsert_items(vec![existing]).await;
        mirror
            .state
            .writer
            .set_meta(LAST_DELTA_SYNC_KEY, "2026-08-01T00:00:00Z".to_string())
            .await;

        server.route("/Shows/NextUp", &[], json!({ "Items": [] }));
        // Keyed on the expected window: cursor minus the 5-minute overlap slack.
        server.route(
            "/Items",
            &[("minDateLastSaved", "2026-07-31T23:55:00Z")],
            json!({
                "Items": [
                    movie_json(DELTA_ITEM_A, "Existing Movie (1080p)"),
                    movie_json(DELTA_ITEM_B, "Brand New Movie"),
                ],
                "TotalRecordCount": 2
            }),
        );

        delta_sync(&mirror.state).await;

        assert_eq!(mirror.item_count().await, 2);
        assert_eq!(
            mirror.item_name(DELTA_ITEM_A).await.as_deref(),
            Some("Existing Movie (1080p)"),
            "an in-place update must overwrite the mirrored metadata"
        );
        assert_eq!(
            mirror.item_name(DELTA_ITEM_B).await.as_deref(),
            Some("Brand New Movie")
        );

        let cursor = mirror
            .meta(LAST_DELTA_SYNC_KEY)
            .await
            .expect("cursor is set after a successful pass");
        assert!(
            cursor.as_str() > "2026-08-01T00:00:00Z",
            "cursor should have advanced past the seeded value, got {cursor}"
        );
    }

    const PROBED_VIEW: &str = "11111111-1111-1111-1111-111111111111";

    /// A mirror with one library and a delta waiting that returns `items`.
    async fn mirror_with_delta(server: &MockServer, items: &[BaseItemDto]) -> TestMirror {
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let mirror = TestMirror::new(client);
        mirror
            .state
            .writer
            .upsert_views(vec![crate::ViewRow {
                id: PROBED_VIEW.to_string(),
                name: "Movies".to_string(),
                collection_type: "movies".to_string(),
                item_type: "CollectionFolder".to_string(),
            }])
            .await;
        mirror
            .state
            .writer
            .set_meta(LAST_DELTA_SYNC_KEY, "2026-08-01T00:00:00Z".to_string())
            .await;
        server.route("/Shows/NextUp", &[], json!({ "Items": [] }));
        server.route(
            "/Items",
            &[("minDateLastSaved", "2026-07-31T23:55:00Z")],
            json!({ "Items": items, "TotalRecordCount": items.len() }),
        );
        mirror
    }

    /// Library probes name at most [`WS_BATCH_SIZE`] ids, so the request line stays under a
    /// server's limit (HTTP 414), and a failed batch leaves only its own items unstamped.
    #[tokio::test]
    async fn library_probes_are_batched_and_fail_one_batch_at_a_time() {
        let server = MockServer::start().await;
        let items = page_items(250);
        let mirror = mirror_with_delta(&server, &items).await;
        let batches: Vec<&[BaseItemDto]> = items.chunks(WS_BATCH_SIZE).collect();
        // The middle batch has no route and answers 404.
        for batch in [batches[0], batches[2]] {
            let ids: Vec<String> = batch
                .iter()
                .filter_map(|i| i.id.map(|id| id.to_string()))
                .collect();
            server.route(
                "/Items",
                &[("parentId", PROBED_VIEW), ("ids", &ids.join(","))],
                json!({ "Items": batch }),
            );
        }

        delta_sync(&mirror.state).await;

        assert_eq!(server.request_count_matching("parentId="), 3);
        let stamped = local_library_ids(&mirror.state, PROBED_VIEW).await;
        assert_eq!(stamped.expect("ids").len(), 150);
    }

    /// A changed item whose row already names its library costs no library probe.
    #[tokio::test]
    async fn delta_sync_never_probes_for_an_item_already_in_a_library() {
        let server = MockServer::start().await;
        let updated: BaseItemDto =
            serde_json::from_value(movie_json(DELTA_ITEM_A, "Existing Movie (1080p)"))
                .expect("dto");
        let mirror = mirror_with_delta(&server, &[updated]).await;
        let existing: BaseItemDto =
            serde_json::from_value(movie_json(DELTA_ITEM_A, "Existing Movie (720p)")).expect("dto");
        mirror
            .state
            .writer
            .upsert_items_scoped(vec![existing], Some(PROBED_VIEW.to_string()))
            .await;
        mirror.state.writer.barrier().await;

        delta_sync(&mirror.state).await;

        assert_eq!(server.request_count_matching("parentId="), 0);
        assert_eq!(
            mirror.item_name(DELTA_ITEM_A).await.as_deref(),
            Some("Existing Movie (1080p)")
        );
    }

    /// A delta page spanning several libraries must go through per-item library resolution,
    /// not `sync_library_breadth`'s "stamp the whole page" shortcut.
    #[tokio::test]
    async fn delta_sync_stamps_each_item_with_its_own_resolved_library() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let mirror = TestMirror::new(client);

        let tv_view = "11111111-1111-1111-1111-111111111111";
        let series_id = "22222222-2222-2222-2222-222222222222";
        let episode_id = "33333333-3333-3333-3333-333333333333";

        // The Series is already mirrored and stamped with the TV library.
        let series: BaseItemDto =
            serde_json::from_value(json!({ "Id": series_id, "Name": "Show", "Type": "Series" }))
                .expect("dto");
        mirror
            .state
            .writer
            .upsert_items_scoped(vec![series], Some(tv_view.to_string()))
            .await;
        mirror
            .state
            .writer
            .set_meta(LAST_DELTA_SYNC_KEY, "2026-08-01T00:00:00Z".to_string())
            .await;

        server.route("/Shows/NextUp", &[], json!({ "Items": [] }));
        server.route(
            "/Items",
            &[("minDateLastSaved", "2026-07-31T23:55:00Z")],
            json!({
                "Items": [{
                    "Id": episode_id, "Name": "New Episode", "Type": "Episode",
                    "SeriesId": series_id
                }],
                "TotalRecordCount": 1
            }),
        );

        delta_sync(&mirror.state).await;

        mirror.state.writer.barrier().await;
        let conn = mirror.state.read_pool.acquire();
        let library_id: Option<String> = conn
            .query_row(
                "SELECT library_id FROM items WHERE id = ?1",
                [episode_id],
                |r| r.get(0),
            )
            .expect("episode row");
        assert_eq!(
            library_id.as_deref(),
            Some(tv_view),
            "the new episode must inherit its series' library, so Latest/Home \
             for that library picks it up"
        );
    }

    /// No cursor yet: the pass must not query (would pull the whole library) but must adopt
    /// the current instant, or delta sync would be a permanent no-op for an upgrading user.
    #[tokio::test]
    async fn delta_sync_with_no_cursor_does_not_query_but_bootstraps_one() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let mirror = TestMirror::new(client);

        assert_eq!(mirror.meta(LAST_DELTA_SYNC_KEY).await, None);

        delta_sync(&mirror.state).await;

        assert_eq!(
            server.request_count("/Items"),
            0,
            "a cursorless delta must not issue any /Items query"
        );
        assert!(
            mirror.meta(LAST_DELTA_SYNC_KEY).await.is_some(),
            "the pass must adopt a cursor so the next one can run"
        );
    }

    /// A pass whose second page fails has banked nothing, so the cursor must stay put and
    /// the next pass redoes the whole window.
    #[tokio::test]
    async fn delta_sync_leaves_the_cursor_alone_when_a_page_fails() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let mirror = TestMirror::new(client);

        mirror
            .state
            .writer
            .set_meta(LAST_DELTA_SYNC_KEY, "2026-08-01T00:00:00Z".to_string())
            .await;
        server.route("/Shows/NextUp", &[], json!({ "Items": [] }));
        // Page 1 lands and claims there are more; page 2 has no route, so the pass aborts.
        server.route(
            "/Items",
            &[
                ("minDateLastSaved", "2026-07-31T23:55:00Z"),
                ("startIndex", "0"),
            ],
            json!({
                "Items": [movie_json(DELTA_ITEM_A, "Page One")],
                "TotalRecordCount": 2
            }),
        );

        delta_sync(&mirror.state).await;

        // What did land stays landed, but the cursor itself must not have moved.
        assert_eq!(
            mirror.item_name(DELTA_ITEM_A).await.as_deref(),
            Some("Page One")
        );
        assert_eq!(
            mirror.meta(LAST_DELTA_SYNC_KEY).await.as_deref(),
            Some("2026-08-01T00:00:00Z"),
            "a partially-failed pass must not bank progress"
        );
    }

    /// The cursor is the instant the pass started, never "now once it finished", or a
    /// change saved mid-pass could land in an already-walked page and be lost forever.
    #[tokio::test]
    async fn delta_sync_cursor_is_the_pass_start_not_its_completion() {
        use std::time::Duration;

        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let mirror = TestMirror::new(client);

        mirror
            .state
            .writer
            .set_meta(LAST_DELTA_SYNC_KEY, "2026-08-01T00:00:00Z".to_string())
            .await;
        server.route("/Shows/NextUp", &[], json!({ "Items": [] }));
        server.route_delayed(
            "/Items",
            &[("minDateLastSaved", "2026-07-31T23:55:00Z")],
            json!({
                "Items": [movie_json(DELTA_ITEM_A, "Slow Page")],
                "TotalRecordCount": 1
            }),
            Duration::from_millis(2100),
        );

        delta_sync(&mirror.state).await;
        let finished_at = now_rfc3339();

        let cursor = mirror
            .meta(LAST_DELTA_SYNC_KEY)
            .await
            .expect("cursor after a successful pass");
        assert!(
            cursor.as_str() < finished_at.as_str(),
            "cursor {cursor} must predate the pass's completion at {finished_at}"
        );
    }

    /// The overlap slack means consecutive passes deliberately re-fetch the same items;
    /// every write here is an idempotent upsert, so that must be a no-op.
    #[tokio::test]
    async fn delta_sync_is_idempotent_across_overlapping_windows() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let mirror = TestMirror::new(client);

        mirror
            .state
            .writer
            .set_meta(LAST_DELTA_SYNC_KEY, "2026-08-01T00:00:00Z".to_string())
            .await;
        server.route("/Shows/NextUp", &[], json!({ "Items": [] }));
        // Matches any window, so the second pass re-fetches the same payload like a real
        // overlap would.
        server.route(
            "/Items",
            &[("recursive", "true")],
            json!({
                "Items": [
                    movie_json(DELTA_ITEM_A, "Movie A"),
                    movie_json(DELTA_ITEM_B, "Movie B"),
                ],
                "TotalRecordCount": 2
            }),
        );

        delta_sync(&mirror.state).await;
        assert_eq!(mirror.item_count().await, 2);
        let after_first = mirror.meta(LAST_DELTA_SYNC_KEY).await;

        delta_sync(&mirror.state).await;

        assert!(
            server.request_count("/Items") >= 2,
            "sanity: the second pass must actually have re-queried"
        );
        assert_eq!(
            mirror.item_count().await,
            2,
            "re-applying an overlapping window must not duplicate rows"
        );
        assert_eq!(
            mirror.item_name(DELTA_ITEM_A).await.as_deref(),
            Some("Movie A")
        );
        assert!(mirror.meta(LAST_DELTA_SYNC_KEY).await >= after_first);
    }

    /// Initial sync owns first population and stamps the cursor itself, at the sync's start
    /// instant, not its completion.
    #[tokio::test]
    async fn initial_sync_stamps_the_delta_cursor_from_its_start_instant() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let view_id = "11111111-1111-1111-1111-111111111111";

        server.route(
            "/UserViews",
            &[],
            json!({ "Items": [{ "Id": view_id, "Name": "Movies", "CollectionType": "movies" }] }),
        );
        server.route("/UserItems/Resume", &[], json!({ "Items": [] }));
        server.route("/Shows/NextUp", &[], json!({ "Items": [] }));
        server.route(
            "/Items",
            &[("parentId", view_id)],
            json!({
                "Items": [movie_json(DELTA_ITEM_A, "Movie A")],
                "TotalRecordCount": 1
            }),
        );

        let mirror = TestMirror::new(client);
        let started_at = now_rfc3339();
        initial_sync(&mirror.weak()).await;
        let finished_at = now_rfc3339();

        let cursor = mirror
            .meta(LAST_DELTA_SYNC_KEY)
            .await
            .expect("initial sync must stamp the delta cursor");
        assert!(
            cursor.as_str() >= started_at.as_str() && cursor.as_str() <= finished_at.as_str(),
            "cursor {cursor} should sit in [{started_at}, {finished_at}]"
        );
    }

    /// A second call entered while a slow pass is running must defer (one rerun) rather
    /// than issue a second concurrent walk.
    #[tokio::test]
    async fn delta_sync_is_single_flight() {
        use std::time::Duration;

        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let mirror = TestMirror::new(client);

        mirror
            .state
            .writer
            .set_meta(LAST_DELTA_SYNC_KEY, "2026-08-01T00:00:00Z".to_string())
            .await;
        server.route("/Shows/NextUp", &[], json!({ "Items": [] }));
        server.route_delayed(
            "/Items",
            &[("recursive", "true")],
            json!({
                "Items": [movie_json(DELTA_ITEM_A, "Movie A")],
                "TotalRecordCount": 1
            }),
            Duration::from_millis(300),
        );

        let state = mirror.state.clone();
        let first = tokio::spawn(async move { delta_sync(&state).await });
        tokio::time::sleep(Duration::from_millis(80)).await;
        assert!(
            mirror.state.delta_in_progress.load(Ordering::Acquire),
            "sanity: the first pass should still be in flight"
        );

        // Enters, finds the guard taken, defers.
        delta_sync(&mirror.state).await;
        assert!(
            mirror.state.delta_pending.load(Ordering::Acquire),
            "the deferred trigger must be recorded, not dropped"
        );

        first.await.expect("first delta pass");
        assert!(
            !mirror.state.delta_pending.load(Ordering::Acquire),
            "the running pass must consume the deferred trigger and rerun"
        );
        assert!(!mirror.state.delta_in_progress.load(Ordering::Acquire));
    }

    /// A timer tick landing mid-initial-sync must not fire a delta that competes with it,
    /// or bootstrap a cursor initial sync is about to stamp.
    #[tokio::test]
    async fn delta_sync_defers_to_an_in_progress_initial_sync() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let mirror = TestMirror::new(client);

        mirror
            .state
            .initial_sync_in_progress
            .store(true, Ordering::Release);

        delta_sync(&mirror.state).await;

        assert_eq!(server.request_count("/Items"), 0);
        assert_eq!(
            mirror.meta(LAST_DELTA_SYNC_KEY).await,
            None,
            "initial sync stamps the first cursor; delta must not race it"
        );
    }

    // ---- docs/07 Watch state: the user-state sweep ----------------------------------------

    const MOVIE: &str = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa";
    const BYSTANDER: &str = "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb";
    const SERIES: &str = "cccccccc-cccc-4ccc-8ccc-cccccccccccc";
    const SEASON: &str = "dddddddd-dddd-4ddd-8ddd-dddddddddddd";
    const EPISODE: &str = "eeeeeeee-eeee-4eee-8eee-eeeeeeeeeeee";
    /// A movie of 60 minutes: 10 minutes in is inside the Continue Watching windows.
    const PARTWAY: i64 = 6_000_000_000;

    fn leaf(id: &str, kind: &str, user_data: serde_json::Value) -> serde_json::Value {
        json!({ "Id": id, "Name": "Synthetic", "Type": kind, "RunTimeTicks": 36_000_000_000i64,
                "UserData": user_data })
    }

    fn dto(v: serde_json::Value) -> BaseItemDto {
        serde_json::from_value(v).expect("dto")
    }

    async fn seed(mirror: &TestMirror, items: Vec<serde_json::Value>) {
        mirror
            .state
            .writer
            .upsert_items(items.into_iter().map(dto).collect())
            .await;
        mirror.state.writer.barrier().await;
        // Rows are only rewritten when strictly older than the run's `since`.
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    }

    /// `(played, position, favorite)` of a mirror row.
    async fn row(mirror: &TestMirror, id: &str) -> (bool, i64, bool) {
        mirror.state.writer.barrier().await;
        mirror
            .state
            .read_pool
            .acquire()
            .query_row(
                "SELECT played, playback_position_ticks, is_favorite FROM items WHERE id = ?1",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .expect("row")
    }

    fn bare(id: &str) -> String {
        id.replace('-', "").to_uppercase()
    }

    fn route_played(server: &MockServer, ids: &[&str]) {
        server.route(
            "/Items",
            &[("isPlayed", "true")],
            json!({ "Items": ids.iter().map(|i| json!({ "Id": bare(i) })).collect::<Vec<_>>(),
                    "TotalRecordCount": ids.len() }),
        );
    }

    fn refetch_calls(server: &MockServer) -> usize {
        server.request_count_matching("ids=")
    }

    async fn wait_for(what: &str, mut cond: impl FnMut() -> bool) {
        for _ in 0..250 {
            if cond() {
                return;
            }
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
        panic!("timed out waiting for {what}");
    }

    fn spawn_refresher(mirror: &TestMirror) -> tokio::task::JoinHandle<()> {
        tokio::spawn(user_state_refresher(
            mirror.weak(),
            mirror.state.user_state_requested.clone(),
        ))
    }

    /// State x event cells for the watch-state sweep: every cell asserts the mirror rows and the
    /// request log. The bystander (played on both sides, favorite only locally) is never
    /// re-fetched and keeps its flags.
    #[tokio::test]
    async fn user_state_matrix_converges_each_cell_with_the_expected_requests() {
        struct Cell {
            name: &'static str,
            local: serde_json::Value,
            server_played: bool,
            resume: Option<serde_json::Value>,
            refetched: Option<serde_json::Value>,
            want: (bool, i64, bool),
        }
        let partway = json!({ "PlaybackPositionTicks": PARTWAY });
        let cells = [
            Cell {
                name: "played elsewhere (favorite rides along)",
                local: json!({ "Played": false }),
                server_played: true,
                resume: None,
                refetched: Some(json!({ "Played": true, "IsFavorite": true })),
                want: (true, 0, true),
            },
            Cell {
                name: "unplayed elsewhere",
                local: json!({ "Played": true }),
                server_played: false,
                resume: None,
                refetched: Some(json!({ "Played": false })),
                want: (false, 0, false),
            },
            Cell {
                name: "finished elsewhere (stale resume)",
                local: partway.clone(),
                server_played: true,
                resume: None,
                refetched: Some(json!({ "Played": true, "PlaybackPositionTicks": 0 })),
                want: (true, 0, false),
            },
            Cell {
                name: "cleared elsewhere (stale resume)",
                local: partway.clone(),
                server_played: false,
                resume: None,
                refetched: Some(json!({ "Played": false, "PlaybackPositionTicks": 0 })),
                want: (false, 0, false),
            },
            Cell {
                name: "stopped partway elsewhere (resume list alone carries it)",
                local: json!({ "Played": false }),
                server_played: false,
                resume: Some(partway.clone()),
                refetched: None,
                want: (false, PARTWAY, false),
            },
            Cell {
                name: "no drift",
                local: json!({ "Played": true }),
                server_played: true,
                resume: None,
                refetched: None,
                want: (true, 0, false),
            },
        ];
        for cell in cells {
            let server = MockServer::start().await;
            let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
            let mirror = TestMirror::new(client);
            seed(
                &mirror,
                vec![
                    leaf(MOVIE, "Movie", cell.local.clone()),
                    leaf(
                        BYSTANDER,
                        "Movie",
                        json!({ "Played": true, "IsFavorite": true }),
                    ),
                ],
            )
            .await;
            let resume: Vec<_> = cell
                .resume
                .iter()
                .map(|ud| leaf(MOVIE, "Movie", ud.clone()))
                .collect();
            server.route("/UserItems/Resume", &[], json!({ "Items": resume }));
            let mut played = vec![BYSTANDER];
            if cell.server_played {
                played.push(MOVIE);
            }
            route_played(&server, &played);
            if let Some(ud) = &cell.refetched {
                route_by_ids(&server, &[leaf(MOVIE, "Movie", ud.clone())]);
            }

            refresh_user_state(&mirror.weak(), UserStateReason::Reconnect).await;

            let name = cell.name;
            assert_eq!(row(&mirror, MOVIE).await, cell.want, "{name}: row");
            assert_eq!(
                row(&mirror, BYSTANDER).await,
                (true, 0, true),
                "{name}: bystander untouched"
            );
            assert_eq!(
                server.request_count("/UserItems/Resume"),
                1,
                "{name}: resume"
            );
            assert_eq!(
                server.request_count_matching("isPlayed=true"),
                1,
                "{name}: walk"
            );
            assert_eq!(
                refetch_calls(&server),
                usize::from(cell.refetched.is_some()),
                "{name}: re-fetches"
            );
        }
    }

    #[tokio::test]
    async fn episode_played_elsewhere_refetches_its_parents_and_asks_for_next_up() {
        let (server, mirror) = idle().await;
        let ep = |ud: serde_json::Value| {
            let mut v = leaf(EPISODE, "Episode", ud);
            v["SeriesId"] = json!(SERIES);
            v["SeasonId"] = json!(SEASON);
            v
        };
        let parent = |id: &str, kind: &str, unplayed: i64| {
            json!({ "Id": id, "Name": "Synthetic", "Type": kind,
                    "UserData": { "UnplayedItemCount": unplayed } })
        };
        seed(
            &mirror,
            vec![
                ep(json!({ "Played": false })),
                parent(SERIES, "Series", 1),
                parent(SEASON, "Season", 1),
            ],
        )
        .await;
        server.route("/UserItems/Resume", &[], json!({ "Items": [] }));
        route_played(&server, &[EPISODE]);
        let mut ids = [EPISODE, SERIES, SEASON].map(String::from);
        ids.sort();
        server.route(
            "/Items",
            &[("ids", &ids.join(","))],
            json!({ "Items": [ep(json!({ "Played": true })), parent(SERIES, "Series", 0),
                              parent(SEASON, "Season", 0)], "TotalRecordCount": 3 }),
        );

        refresh_user_state(&mirror.weak(), UserStateReason::Reconnect).await;

        assert!(row(&mirror, EPISODE).await.0);
        let unplayed = |id: &str| -> Option<i64> {
            mirror
                .state
                .read_pool
                .acquire()
                .query_row(
                    "SELECT unplayed_item_count FROM items WHERE id = ?1",
                    [id],
                    |r| r.get(0),
                )
                .expect("row")
        };
        assert_eq!((unplayed(SERIES), unplayed(SEASON)), (Some(0), Some(0)));
        assert_eq!(
            refetch_calls(&server),
            1,
            "leaf and parents ride one request"
        );
        assert!(next_up_was_requested(&mirror.state).await);
    }

    #[tokio::test]
    async fn pending_local_item_is_neither_refetched_nor_reverted_by_resume() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let mirror = TestMirror::with_pending(client, Arc::new(|| [MOVIE.to_uppercase()].into()));
        seed(
            &mirror,
            vec![leaf(MOVIE, "Movie", json!({ "Played": true }))],
        )
        .await;
        // The server still shows the pre-stop state: unplayed with an old position.
        server.route(
            "/UserItems/Resume",
            &[],
            json!({ "Items": [leaf(MOVIE, "Movie", json!({ "PlaybackPositionTicks": PARTWAY }))] }),
        );
        route_played(&server, &[]);

        refresh_user_state(&mirror.weak(), UserStateReason::Reconnect).await;

        assert_eq!(row(&mirror, MOVIE).await, (true, 0, false));
        assert_eq!(refetch_calls(&server), 0);
    }

    #[tokio::test]
    async fn a_hold_taken_mid_pass_protects_its_item_from_the_apply() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        // Empty at the start of the pass, held by the time the apply is built.
        let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let provider_calls = Arc::clone(&calls);
        let mirror = TestMirror::with_pending(
            client,
            Arc::new(move || {
                if provider_calls.fetch_add(1, Ordering::AcqRel) == 0 {
                    HashSet::new()
                } else {
                    [MOVIE.to_string()].into()
                }
            }),
        );
        seed(
            &mirror,
            vec![leaf(MOVIE, "Movie", json!({ "Played": false }))],
        )
        .await;
        server.route("/UserItems/Resume", &[], json!({ "Items": [] }));
        route_played(&server, &[MOVIE]);
        let ids = MOVIE.to_string();
        server.route(
            "/Items",
            &[("ids", &ids)],
            json!({ "Items": [leaf(MOVIE, "Movie", json!({ "Played": true }))], "TotalRecordCount": 1 }),
        );

        refresh_user_state(&mirror.weak(), UserStateReason::Reconnect).await;

        assert_eq!(refetch_calls(&server), 1, "it was fetched before the hold");
        assert_eq!(row(&mirror, MOVIE).await, (false, 0, false));
    }

    /// Makes every `items` update fail inside the writer's transaction.
    fn break_item_updates(mirror: &TestMirror) {
        let conn = rusqlite::Connection::open(&mirror.state.db_path).expect("open");
        conn.execute_batch(
            "CREATE TRIGGER no_updates BEFORE UPDATE ON items
             BEGIN SELECT RAISE(ABORT, 'synthetic failure'); END;",
        )
        .expect("trigger");
    }

    async fn failing_sweep_setup() -> (MockServer, TestMirror) {
        let (server, mirror) = idle().await;
        seed(
            &mirror,
            vec![leaf(MOVIE, "Movie", json!({ "Played": false }))],
        )
        .await;
        break_item_updates(&mirror);
        server.route("/UserItems/Resume", &[], json!({ "Items": [] }));
        route_played(&server, &[MOVIE]);
        let ids = MOVIE.to_string();
        server.route(
            "/Items",
            &[("ids", &ids)],
            json!({ "Items": [leaf(MOVIE, "Movie", json!({ "Played": true }))], "TotalRecordCount": 1 }),
        );
        (server, mirror)
    }

    #[tokio::test]
    async fn a_failed_apply_transaction_fails_the_pass() {
        let (_server, mirror) = failing_sweep_setup().await;

        let ok = refresh_user_state(&mirror.weak(), UserStateReason::Reconnect).await;

        assert!(!ok, "a failed write is not a successful pass");
        assert_eq!(row(&mirror, MOVIE).await, (false, 0, false));
    }

    #[tokio::test]
    async fn a_local_write_after_the_run_started_survives_the_refetch() {
        let (server, mirror) = idle().await;
        seed(
            &mirror,
            vec![leaf(MOVIE, "Movie", json!({ "Played": false }))],
        )
        .await;
        server.route("/UserItems/Resume", &[], json!({ "Items": [] }));
        route_played(&server, &[MOVIE]);
        let ids = MOVIE.to_string();
        server.route_delayed(
            "/Items",
            &[("ids", &ids)],
            json!({ "Items": [leaf(MOVIE, "Movie", json!({ "Played": true }))], "TotalRecordCount": 1 }),
            std::time::Duration::from_millis(200),
        );
        let weak = mirror.weak();
        let run =
            tokio::spawn(
                async move { refresh_user_state(&weak, UserStateReason::Reconnect).await },
            );
        wait_for("the re-fetch to start", || refetch_calls(&server) == 1).await;
        // A local stop lands while the re-fetch is in flight.
        mirror
            .state
            .writer
            .upsert_items(vec![dto(leaf(
                MOVIE,
                "Movie",
                json!({ "PlaybackPositionTicks": PARTWAY }),
            ))])
            .await;
        run.await.expect("run");

        assert_eq!(row(&mirror, MOVIE).await, (false, PARTWAY, false));
    }

    #[tokio::test]
    async fn a_failed_or_incomplete_played_walk_writes_nothing() {
        for incomplete in [false, true] {
            let server = MockServer::start().await;
            let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
            let mirror = TestMirror::new(client);
            seed(
                &mirror,
                vec![leaf(MOVIE, "Movie", json!({ "Played": true }))],
            )
            .await;
            server.route("/UserItems/Resume", &[], json!({ "Items": [] }));
            if incomplete {
                // Claims 3 but the walk runs dry: reads as a walk that never finished.
                server.route(
                    "/Items",
                    &[("isPlayed", "true"), ("startIndex", "0")],
                    json!({ "Items": [{ "Id": bare(BYSTANDER) }], "TotalRecordCount": 3 }),
                );
                server.route(
                    "/Items",
                    &[("isPlayed", "true"), ("startIndex", "1")],
                    json!({ "Items": [], "TotalRecordCount": 3 }),
                );
            } // else: no route, HTTP 404
            refresh_user_state(&mirror.weak(), UserStateReason::Reconnect).await;

            // Absent from the (partial) played set would read as unplayed elsewhere.
            assert_eq!(
                row(&mirror, MOVIE).await,
                (true, 0, false),
                "incomplete={incomplete}"
            );
            assert_eq!(refetch_calls(&server), 0, "incomplete={incomplete}");
        }
    }

    #[tokio::test]
    async fn a_truncated_or_failed_resume_list_does_not_prove_a_resume_stale() {
        // (resume route, expected re-fetches)
        let cases = [
            (
                Some(json!({ "Items": [], "TotalRecordCount": 3 })),
                0,
                "truncated",
            ),
            (None, 0, "failed"),
            (
                Some(json!({ "Items": [], "TotalRecordCount": 0 })),
                1,
                "complete",
            ),
        ];
        for (resume, want, name) in cases {
            let server = MockServer::start().await;
            let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
            let mirror = TestMirror::new(client);
            seed(
                &mirror,
                vec![leaf(
                    MOVIE,
                    "Movie",
                    json!({ "PlaybackPositionTicks": PARTWAY }),
                )],
            )
            .await;
            if let Some(body) = resume {
                server.route("/UserItems/Resume", &[], body);
            }
            route_played(&server, &[]);
            route_by_ids(&server, &[leaf(MOVIE, "Movie", json!({ "Played": false }))]);

            refresh_user_state(&mirror.weak(), UserStateReason::Reconnect).await;

            assert_eq!(refetch_calls(&server), want, "{name}");
            let expected = if want == 1 { 0 } else { PARTWAY };
            assert_eq!(row(&mirror, MOVIE).await.1, expected, "{name}");
        }
    }

    #[tokio::test]
    async fn refresher_waits_out_initial_sync_then_runs() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        server.route("/UserItems/Resume", &[], json!({ "Items": [] }));
        route_played(&server, &[]);
        let mirror = TestMirror::new(client);
        mirror
            .state
            .initial_sync_in_progress
            .store(true, Ordering::Release);
        let _task = spawn_refresher(&mirror);

        mirror
            .state
            .request_user_state_refresh(UserStateReason::Reconnect);
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        assert_eq!(
            server.request_count("/UserItems/Resume"),
            0,
            "waits for initial sync"
        );

        mirror
            .state
            .initial_sync_in_progress
            .store(false, Ordering::Release);
        mirror.state.initial_sync_done.notify_waiters();
        wait_for("the deferred run", || {
            server.request_count("/UserItems/Resume") == 1
        })
        .await;
    }

    #[tokio::test]
    async fn refresher_defers_during_playback_without_dropping_the_request() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        server.route("/UserItems/Resume", &[], json!({ "Items": [] }));
        route_played(&server, &[]);
        let mirror = TestMirror::new(client);
        mirror.state.playback_active.store(true, Ordering::Release);
        let _task = spawn_refresher(&mirror);

        mirror
            .state
            .request_user_state_refresh(UserStateReason::Reconnect);
        tokio::time::sleep(PLAYBACK_YIELD_POLL * 3).await;
        assert_eq!(
            server.request_count("/UserItems/Resume"),
            0,
            "no request competes with a stream"
        );

        mirror.state.playback_active.store(false, Ordering::Release);
        wait_for("the deferred run", || {
            server.request_count("/UserItems/Resume") == 1
        })
        .await;
    }

    #[tokio::test]
    async fn dropping_the_mirror_mid_run_ends_the_task_without_a_write() {
        let (server, mirror) = idle().await;
        seed(
            &mirror,
            vec![leaf(MOVIE, "Movie", json!({ "Played": false }))],
        )
        .await;
        server.route("/UserItems/Resume", &[], json!({ "Items": [] }));
        route_played(&server, &[MOVIE]);
        server.route_delayed(
            "/Items",
            &[("ids", MOVIE)],
            json!({ "Items": [leaf(MOVIE, "Movie", json!({ "Played": true }))], "TotalRecordCount": 1 }),
            std::time::Duration::from_millis(200),
        );
        let task = spawn_refresher(&mirror);
        let mut changes = mirror.state.changes_tx.subscribe();
        mirror
            .state
            .request_user_state_refresh(UserStateReason::Reconnect);
        wait_for("the re-fetch to start", || refetch_calls(&server) == 1).await;

        drop(mirror);

        tokio::time::timeout(std::time::Duration::from_secs(5), task)
            .await
            .expect("task exits at its next upgrade")
            .expect("no panic");
        while let Ok(change) = changes.try_recv() {
            assert!(
                !matches!(change, MirrorChange::Upserted { .. }),
                "no write after the drop"
            );
        }
    }

    #[tokio::test]
    async fn an_idle_refresher_exits_at_its_wake_once_the_mirror_is_gone() {
        let (_server, mirror) = idle().await;
        let task = tokio::spawn(user_state_refresher_with_wake(
            mirror.weak(),
            mirror.state.user_state_requested.clone(),
            std::time::Duration::from_millis(50),
        ));
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        drop(mirror);
        tokio::time::timeout(std::time::Duration::from_secs(2), task)
            .await
            .expect("exits")
            .expect("no panic");
    }

    #[tokio::test]
    async fn triggers_during_a_run_cost_exactly_one_rerun() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        server.route_delayed(
            "/UserItems/Resume",
            &[],
            json!({ "Items": [] }),
            std::time::Duration::from_millis(200),
        );
        route_played(&server, &[]);
        let mirror = TestMirror::new(client);
        let _task = spawn_refresher(&mirror);

        mirror
            .state
            .request_user_state_refresh(UserStateReason::Reconnect);
        wait_for("the first run to start", || {
            server.request_count("/UserItems/Resume") == 1
        })
        .await;
        for _ in 0..5 {
            mirror
                .state
                .request_user_state_refresh(UserStateReason::Reconnect);
        }
        wait_for("the rerun", || {
            server.request_count("/UserItems/Resume") == 2
        })
        .await;
        tokio::time::sleep(std::time::Duration::from_millis(600)).await;
        assert_eq!(
            server.request_count("/UserItems/Resume"),
            2,
            "five triggers, one rerun"
        );
    }

    /// docs/07 Watch state: a Startup request that arrives during another run is covered by it,
    /// so launch walks the played set once.
    #[tokio::test]
    async fn a_startup_request_during_a_run_adds_no_second_walk() {
        let (server, mirror) = idle().await;
        server.route_delayed(
            "/UserItems/Resume",
            &[],
            json!({ "Items": [] }),
            std::time::Duration::from_millis(300),
        );
        route_played(&server, &[]);
        let _task = spawn_refresher(&mirror);

        mirror
            .state
            .request_user_state_refresh(UserStateReason::Foreground);
        wait_for("the run to be in flight", || {
            server.request_count("/UserItems/Resume") == 1
        })
        .await;
        mirror
            .state
            .request_user_state_refresh(UserStateReason::Startup);

        wait_for("the walk", || {
            server.request_count_matching("isPlayed=true") == 1
        })
        .await;
        tokio::time::sleep(std::time::Duration::from_millis(600)).await;
        assert_eq!(server.request_count_matching("isPlayed=true"), 1);
        assert_eq!(server.request_count("/UserItems/Resume"), 1);
    }

    /// docs/07 Watch state: Startup and Reconnect requested together after a finished run decide by
    /// Reconnect, so exactly one more run happens.
    #[tokio::test]
    async fn startup_and_reconnect_requested_together_run_once_more() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        server.route("/UserItems/Resume", &[], json!({ "Items": [] }));
        route_played(&server, &[]);
        let mirror = TestMirror::new(client);
        let _task = spawn_refresher(&mirror);
        let resumes = || server.request_count("/UserItems/Resume");

        mirror
            .state
            .request_user_state_refresh(UserStateReason::Startup);
        wait_for("the first run", || resumes() == 1).await;
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;

        mirror
            .state
            .request_user_state_refresh(UserStateReason::Startup);
        mirror
            .state
            .request_user_state_refresh(UserStateReason::Reconnect);
        wait_for("the second run", || resumes() == 2).await;
        tokio::time::sleep(std::time::Duration::from_millis(600)).await;
        assert_eq!(resumes(), 2, "exactly one more run");
    }

    #[tokio::test]
    async fn foreground_within_the_interval_is_skipped_but_reconnect_runs() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        server.route("/UserItems/Resume", &[], json!({ "Items": [] }));
        route_played(&server, &[]);
        let mirror = TestMirror::new(client);
        let _task = spawn_refresher(&mirror);
        let resumes = || server.request_count("/UserItems/Resume");

        mirror
            .state
            .request_user_state_refresh(UserStateReason::Foreground);
        wait_for("the first run", || resumes() == 1).await;

        mirror
            .state
            .request_user_state_refresh(UserStateReason::Foreground);
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        assert_eq!(resumes(), 1, "within 30 s of a finished run");

        mirror
            .state
            .request_user_state_refresh(UserStateReason::Reconnect);
        wait_for("the reconnect run", || resumes() == 2).await;
    }

    /// The sweep compares mirror ids with server ids as strings, so storage must be canonical.
    #[tokio::test]
    async fn mirror_row_and_parent_ids_are_dashed_lowercase() {
        let (_server, mirror) = idle().await;
        let mut ep = leaf(EPISODE, "Episode", json!({}));
        ep["SeriesId"] = json!(SERIES.to_uppercase());
        ep["SeasonId"] = json!(SEASON.replace('-', ""));
        seed(&mirror, vec![ep]).await;
        let pool = mirror.state.read_pool.clone();

        let local = read_blocking(&pool, "test", user_state::read_local_leaves)
            .await
            .expect("read");
        assert_eq!(local.known, HashSet::from([EPISODE.to_string()]));
        let leaves = [EPISODE.to_string()];
        let parents = read_blocking(&pool, "test", move |c| user_state::read_parents(c, &leaves))
            .await
            .expect("read");
        assert_eq!(
            parents[EPISODE],
            vec![SERIES.to_string(), SEASON.to_string()]
        );
    }

    const NEW_RESUME: &str = "ffffffff-ffff-4fff-8fff-ffffffffffff";

    /// A mock server and a mirror with no routes and nothing seeded.
    async fn idle() -> (MockServer, TestMirror) {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        (server, TestMirror::new(client))
    }

    fn played_dto() -> jellyfin_api::models::UserItemDataDto {
        serde_json::from_value(json!({ "Played": true })).expect("dto")
    }

    /// Ids carried by `Upserted` changes queued on `rx`.
    fn upserted_ids(rx: &mut broadcast::Receiver<MirrorChange>) -> Vec<String> {
        let mut out = Vec::new();
        while let Ok(change) = rx.try_recv() {
            if let MirrorChange::Upserted { ids, .. } = change {
                out.extend(ids);
            }
        }
        out
    }

    /// docs/07 Watch state: a mark patches the columns, not the stored DTO, so the sweep's row can
    /// equal that DTO and still differ from what the mirror shows.
    #[tokio::test]
    async fn a_sweep_undoes_a_watch_the_server_no_longer_has() {
        let unwatched = leaf(
            MOVIE,
            "Movie",
            json!({ "Played": false, "PlaybackPositionTicks": 0, "IsFavorite": false }),
        );
        for (position, played) in [(0, Some(true)), (PARTWAY, None)] {
            let (server, mirror) = idle().await;
            seed(&mirror, vec![unwatched.clone()]).await;
            mirror
                .state
                .writer
                .apply_local_user_data(MOVIE.into(), position, played, None)
                .await;
            mirror.state.writer.barrier().await;
            // Rows are only rewritten when strictly older than the run's `since`.
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            server.route("/UserItems/Resume", &[], json!({ "Items": [] }));
            route_played(&server, &[]);
            route_by_ids(&server, std::slice::from_ref(&unwatched));
            refresh_user_state(&mirror.weak(), UserStateReason::Reconnect).await;
            assert_eq!(
                row(&mirror, MOVIE).await,
                (false, 0, false),
                "position {position}, played {played:?}"
            );
        }
    }

    /// docs/07 Watch state: a library change may arrive before our own Stopped has landed, so an
    /// upsert equal to the stored DTO leaves the newer local watch alone.
    #[tokio::test]
    async fn a_library_upsert_equal_to_the_stored_row_keeps_a_pending_watch() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let mirror = TestMirror::with_pending(client, Arc::new(|| [MOVIE.to_uppercase()].into()));
        let unwatched = leaf(MOVIE, "Movie", json!({ "Played": false }));
        seed(&mirror, vec![unwatched.clone()]).await;
        mirror
            .state
            .writer
            .apply_local_user_data(MOVIE.into(), 0, Some(true), None)
            .await;
        seed(&mirror, vec![unwatched]).await;
        assert_eq!(row(&mirror, MOVIE).await, (true, 0, false));
    }

    /// docs/07 Watch state: the Continue Watching rows are written under the same guard as the
    /// re-fetched rows, and are the only way a new in-progress item enters the mirror.
    #[tokio::test]
    async fn a_local_write_during_the_resume_fetch_survives_and_a_new_resume_item_enters() {
        let (server, mirror) = idle().await;
        seed(
            &mirror,
            vec![leaf(MOVIE, "Movie", json!({ "Played": false }))],
        )
        .await;
        let partway = json!({ "PlaybackPositionTicks": PARTWAY });
        server.route_delayed(
            "/UserItems/Resume",
            &[],
            json!({ "Items": [leaf(MOVIE, "Movie", partway.clone()), leaf(NEW_RESUME, "Movie", partway)] }),
            std::time::Duration::from_millis(200),
        );
        route_played(&server, &[]);
        route_by_ids(&server, &[leaf(MOVIE, "Movie", json!({ "Played": false }))]);
        let mut changes = mirror.state.changes_tx.subscribe();
        let weak = mirror.weak();
        let run =
            tokio::spawn(
                async move { refresh_user_state(&weak, UserStateReason::Reconnect).await },
            );
        wait_for("the resume fetch to start", || {
            server.request_count("/UserItems/Resume") == 1
        })
        .await;

        // A local mark-played lands while the resume GET is in flight.
        mirror
            .state
            .writer
            .apply_user_data(vec![(MOVIE.to_string(), played_dto())])
            .await;
        mirror.state.writer.barrier().await;
        upserted_ids(&mut changes);
        run.await.expect("run");

        assert_eq!(
            row(&mirror, MOVIE).await,
            (true, 0, false),
            "the local write is kept"
        );
        assert_eq!(
            row(&mirror, NEW_RESUME).await,
            (false, PARTWAY, false),
            "a new resume item enters"
        );
        let after = upserted_ids(&mut changes);
        assert!(after.contains(&NEW_RESUME.to_string()), "{after:?}");
        assert!(
            !after.contains(&MOVIE.to_string()),
            "no change event for the kept row: {after:?}"
        );
    }

    /// A failed pass backs off Foreground/Timer by FAILED_RETRY_FLOOR but never Startup/Reconnect.
    #[tokio::test]
    async fn a_failed_pass_backs_off_a_foreground_but_not_a_reconnect() {
        let (server, mirror) = idle().await;
        server.route("/UserItems/Resume", &[], json!({ "Items": [] }));
        // No played route: the walk 404s and the pass fails.
        let _task = spawn_refresher(&mirror);
        let resumes = || server.request_count("/UserItems/Resume");

        mirror
            .state
            .request_user_state_refresh(UserStateReason::Foreground);
        wait_for("the failed run", || resumes() == 1).await;

        mirror
            .state
            .request_user_state_refresh(UserStateReason::Foreground);
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        assert_eq!(resumes(), 1, "within the failure backoff");

        mirror
            .state
            .request_user_state_refresh(UserStateReason::Reconnect);
        wait_for("the reconnect retry", || resumes() == 2).await;
    }

    /// docs/07 Watch state: the warm startup pass requests the sweep and moves on; a slow walk
    /// never holds up delta, reconcile or favorites.
    #[tokio::test]
    async fn warm_startup_requests_the_sweep_without_awaiting_it() {
        let (server, mirror) = idle().await;
        server.route("/UserViews", &[], json!({ "Items": [] }));
        server.route("/Shows/NextUp", &[], json!({ "Items": [] }));
        server.route("/UserItems/Resume", &[], json!({ "Items": [] }));
        server.route_delayed(
            "/Items",
            &[("isPlayed", "true")],
            json!({ "Items": [], "TotalRecordCount": 0 }),
            std::time::Duration::from_millis(1500),
        );
        let (_bus_tx, bus_rx) = broadcast::channel(16);
        let started = Instant::now();
        spawn(mirror.state.clone(), bus_rx, false, foreground());

        wait_for("the startup pass to finish", || {
            !mirror.state.startup_pass_active.load(Ordering::Acquire)
        })
        .await;
        assert!(started.elapsed() < std::time::Duration::from_millis(1000));
        assert!(
            mirror.meta(LAST_DELTA_SYNC_KEY).await.is_some(),
            "delta ran"
        );
        wait_for("the sweep's walk", || {
            server.request_count_matching("isPlayed=true") == 1
        })
        .await;
    }

    /// Requests that arrive while a taken request waits for playback to stop are covered by the
    /// run that follows, not queued behind it.
    #[tokio::test]
    async fn requests_arriving_while_the_run_waits_are_covered_by_it() {
        let (server, mirror) = idle().await;
        server.route("/UserItems/Resume", &[], json!({ "Items": [] }));
        route_played(&server, &[]);
        mirror.state.playback_active.store(true, Ordering::Release);
        let _task = spawn_refresher(&mirror);

        mirror
            .state
            .request_user_state_refresh(UserStateReason::Foreground);
        tokio::time::sleep(PLAYBACK_YIELD_POLL / 2).await;
        mirror
            .state
            .request_user_state_refresh(UserStateReason::Startup);
        mirror.state.playback_active.store(false, Ordering::Release);

        wait_for("the run", || server.request_count("/UserItems/Resume") >= 1).await;
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        assert_eq!(
            server.request_count("/UserItems/Resume"),
            1,
            "one run for both requests"
        );
    }

    /// Routes for a warm launch whose only work is the Continue Watching write: `resume` is the
    /// server's list, held back `delay` so a test can act while it is in flight.
    fn route_warm_resume(
        server: &MockServer,
        resume: Vec<serde_json::Value>,
        delay: std::time::Duration,
    ) {
        server.route("/UserViews", &[], json!({ "Items": [] }));
        server.route("/Shows/NextUp", &[], json!({ "Items": [] }));
        server.route_delayed("/UserItems/Resume", &[], json!({ "Items": resume }), delay);
    }

    async fn run_warm_startup(mirror: &TestMirror) {
        let (_bus_tx, bus_rx) = broadcast::channel(16);
        spawn(mirror.state.clone(), bus_rx, false, foreground());
        wait_for("the startup pass to finish", || {
            !mirror.state.startup_pass_active.load(Ordering::Acquire)
        })
        .await;
    }

    /// docs/07 Watch state, Guards: the warm launch writes Continue Watching through the same
    /// guarded write as the sweep, so a pending item keeps its local state.
    #[tokio::test]
    async fn warm_launch_resume_skips_a_pending_item() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let mirror = TestMirror::with_pending(client, Arc::new(|| [MOVIE.to_uppercase()].into()));
        seed(
            &mirror,
            vec![leaf(MOVIE, "Movie", json!({ "Played": true }))],
        )
        .await;
        // The server still shows the pre-stop state: unplayed with an old position.
        let stale = json!({ "PlaybackPositionTicks": PARTWAY });
        route_warm_resume(
            &server,
            vec![
                leaf(MOVIE, "Movie", stale.clone()),
                leaf(NEW_RESUME, "Movie", stale),
            ],
            std::time::Duration::ZERO,
        );

        run_warm_startup(&mirror).await;

        assert_eq!(row(&mirror, MOVIE).await, (true, 0, false), "pending kept");
        assert_eq!(
            row(&mirror, NEW_RESUME).await,
            (false, PARTWAY, false),
            "a new resume item still enters"
        );
    }

    /// docs/07 Watch state, Guards: a local write that lands while the warm launch's Continue
    /// Watching fetch is in flight survives it.
    #[tokio::test]
    async fn warm_launch_resume_keeps_a_local_write_made_during_the_fetch() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let mirror = TestMirror::new(client);
        seed(
            &mirror,
            vec![leaf(MOVIE, "Movie", json!({ "Played": false }))],
        )
        .await;
        route_warm_resume(
            &server,
            vec![leaf(
                MOVIE,
                "Movie",
                json!({ "PlaybackPositionTicks": PARTWAY }),
            )],
            std::time::Duration::from_millis(200),
        );
        let (_bus_tx, bus_rx) = broadcast::channel(16);
        spawn(mirror.state.clone(), bus_rx, false, foreground());
        wait_for("the resume fetch to start", || {
            server.request_count("/UserItems/Resume") == 1
        })
        .await;

        mirror
            .state
            .writer
            .apply_user_data(vec![(MOVIE.to_string(), played_dto())])
            .await;
        wait_for("the startup pass to finish", || {
            !mirror.state.startup_pass_active.load(Ordering::Acquire)
        })
        .await;

        assert_eq!(row(&mirror, MOVIE).await, (true, 0, false));
    }

    #[tokio::test(start_paused = true)]
    async fn reconcile_timer_delays_missed_ticks_instead_of_bursting() {
        assert_eq!(
            reconcile_interval().missed_tick_behavior(),
            tokio::time::MissedTickBehavior::Delay
        );
    }

    /// A presence that stays `Foreground`, for tests not about backgrounding.
    fn foreground() -> tokio::sync::watch::Receiver<crate::AppPresence> {
        tokio::sync::watch::channel(crate::AppPresence::Foreground).1
    }

    #[tokio::test(start_paused = true)]
    async fn reconcile_timer_sleeps_while_backgrounded_and_resumes_a_full_interval_after_foreground(
    ) {
        use std::time::Duration;
        let mirror = TestMirror::new(JellyfinClient::from_token(
            "http://127.0.0.1:9",
            identity(),
            "tok",
        ));
        let (presence, rx) = tokio::sync::watch::channel(crate::AppPresence::Background);
        let timer = tokio::spawn(reconcile_timer(mirror.weak(), rx));

        tokio::time::sleep(RECONCILE_INTERVAL * 3 + Duration::from_secs(1)).await;
        assert_eq!(
            mirror.state.take_user_state_reasons(),
            None,
            "three intervals in the background request nothing"
        );

        presence.send_replace(crate::AppPresence::Foreground);
        tokio::time::sleep(RECONCILE_INTERVAL - Duration::from_secs(1)).await;
        assert_eq!(
            mirror.state.take_user_state_reasons(),
            None,
            "returning to the foreground owes no catch-up pass"
        );

        tokio::time::sleep(Duration::from_secs(2)).await;
        assert_eq!(
            mirror.state.take_user_state_reasons(),
            Some(UserStateReason::Timer),
            "one full interval after the return, the timer runs again"
        );
        timer.abort();
    }

    /// docs/07 Watch state, Guards: Next Up never reverts an outcome the server hasn't seen.
    #[tokio::test]
    async fn a_next_up_fetch_keeps_a_pending_watch() {
        let server = MockServer::start().await;
        let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
        let mirror = TestMirror::with_pending(client, Arc::new(|| [MOVIE.to_uppercase()].into()));
        let stored = json!({ "Played": false, "PlaybackPositionTicks": 0 });
        let started = json!({ "Played": false, "PlaybackPositionTicks": PARTWAY, "PlayCount": 1 });
        seed(&mirror, vec![leaf(MOVIE, "Episode", stored)]).await;
        mirror
            .state
            .writer
            .apply_local_user_data(MOVIE.to_string(), 0, Some(true), None)
            .await;
        server.route(
            "/Shows/NextUp",
            &[],
            json!({ "Items": [leaf(MOVIE, "Episode", started)] }),
        );
        refresh_next_up(&mirror.state).await;
        assert_eq!(row(&mirror, MOVIE).await, (true, 0, false));
    }

    /// A Next Up fetch that stores a new title before the delta reads it is what tells the screens.
    #[tokio::test]
    async fn a_next_up_fetch_announces_a_renamed_episode() {
        let (server, mirror) = idle().await;
        let state = json!({ "Played": false, "PlaybackPositionTicks": 0 });
        seed(&mirror, vec![leaf(MOVIE, "Episode", state.clone())]).await;
        let mut renamed = leaf(MOVIE, "Episode", state);
        renamed["Name"] = "Renamed".into();
        server.route("/Shows/NextUp", &[], json!({ "Items": [renamed] }));
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        let mut changes = mirror.state.changes_tx.subscribe();
        refresh_next_up(&mirror.state).await;
        mirror.state.writer.barrier().await;
        assert!(std::iter::from_fn(|| changes.try_recv().ok())
            .any(|c| matches!(c, MirrorChange::Upserted { ids, .. } if ids == [MOVIE])));
    }

    /// docs/13: a library added or removed on the server reaches the list without a relaunch.
    #[tokio::test]
    async fn a_reconcile_stores_the_library_list_it_read() {
        let (server, mirror) = idle().await;
        let (kept, gone, added) = (
            "11111111-1111-1111-1111-111111111111",
            "22222222-2222-2222-2222-222222222222",
            "33333333-3333-3333-3333-333333333333",
        );
        let row = |id: &str| crate::ViewRow {
            id: id.to_string(),
            name: "Synthetic".to_string(),
            collection_type: "movies".to_string(),
            item_type: String::new(),
        };
        let stored = vec![row(kept), row(gone)];
        mirror.state.writer.upsert_views(stored).await;
        let view = |id: &str| json!({ "Id": id, "Name": "Synthetic", "CollectionType": "movies" });
        server.route(
            "/UserViews",
            &[],
            json!({ "Items": [view(kept), view(added)] }),
        );
        server.route("/Items", &[], json!({ "Items": [], "TotalRecordCount": 0 }));
        reconcile_all(&mirror.state).await;
        mirror.state.writer.barrier().await;
        let ids: Vec<String> = crate::query::views(&mirror.state.read_pool.acquire())
            .into_iter()
            .map(|v| v.id)
            .collect();
        assert_eq!(ids, [kept, added]);
    }

    /// docs/16 §4.1a: unwatched reads LAST PLAYED `Never`, by a local mark, a push or a fetch.
    #[tokio::test]
    async fn marking_unwatched_clears_the_last_played_date() {
        let watched = json!({ "Played": true, "PlaybackPositionTicks": 0,
                              "LastPlayedDate": "2020-01-01T00:00:00Z" });
        let unwatched = json!({ "Played": false, "PlaybackPositionTicks": 0 });
        for source in ["local", "push", "fetch"] {
            let (_server, mirror) = idle().await;
            seed(&mirror, vec![leaf(MOVIE, "Movie", watched.clone())]).await;
            let writer = &mirror.state.writer;
            let date = || {
                let conn = mirror.state.read_pool.acquire();
                conn.query_row(
                    "SELECT last_played_date FROM items WHERE id = ?1",
                    [MOVIE],
                    |r| r.get::<_, Option<String>>(0),
                )
                .expect("row")
            };
            assert!(date().is_some());
            match source {
                "local" => {
                    writer
                        .apply_local_user_data(MOVIE.to_string(), 0, Some(false), None)
                        .await
                }
                "push" => {
                    let data = serde_json::from_value(unwatched.clone()).expect("dto");
                    writer
                        .apply_user_data(vec![(MOVIE.to_string(), data)])
                        .await
                }
                _ => seed(&mirror, vec![leaf(MOVIE, "Movie", unwatched.clone())]).await,
            }
            writer.barrier().await;
            assert_eq!(date(), None, "{source}");
            let stored = crate::query::item(&mirror.state.read_pool.acquire(), MOVIE);
            let data = stored.and_then(|dto| dto.user_data).expect("user data");
            assert_eq!(data.last_played_date, None, "{source}, the whole item");
        }
    }

    /// docs/07 Several versions: one title, its versions, and the lists that name any of them.
    mod several_versions {
        use super::*;
        use std::time::Duration;

        /// The title's own id, dashed as the mirror keeps it, and two other versions of it.
        const TITLE: &str = "aaaaaaaa-0000-0000-0000-000000000001";
        const OTHER: &str = "bbbbbbbb-0000-0000-0000-000000000002";
        const THIRD: &str = "cccccccc-0000-0000-0000-000000000003";
        const SINGLE: &str = "dddddddd-0000-0000-0000-000000000004";
        const TITLE_LENGTH: i64 = 36_000_000_000;
        const OTHER_LENGTH: i64 = 42_000_000_000;
        const SPOT: i64 = 6_000_000_000;
        const TITLE_SPOT: i64 = 3_000_000_000;

        fn plain(id: &str) -> String {
            crate::version_id(id)
        }

        /// `id` as a list or page names it: `count` versions, in progress at `spot`.
        fn named(id: &str, count: Option<i32>, spot: i64) -> serde_json::Value {
            let length = if id == TITLE {
                TITLE_LENGTH
            } else {
                OTHER_LENGTH
            };
            json!({ "Id": plain(id), "Name": "Synthetic", "Type": "Episode",
                    "RunTimeTicks": length, "MediaSourceCount": count,
                    "UserData": { "Played": false, "PlaybackPositionTicks": spot } })
        }

        fn list(items: &[serde_json::Value]) -> serde_json::Value {
            json!({ "Items": items, "TotalRecordCount": items.len() })
        }

        async fn grouped() -> (MockServer, TestMirror) {
            on_server(true).await
        }

        async fn on_server(grouped: bool) -> (MockServer, TestMirror) {
            let server = MockServer::start().await;
            let client = JellyfinClient::from_token(&server.base_url, identity(), "tok");
            let mirror = TestMirror::with_server(client, crate::no_pending(), grouped);
            (server, mirror)
        }

        /// The two answers that place a version: its sources, then the title they belong to.
        fn route_lookup(server: &MockServer, id: &str) {
            let source = |id: &str| json!({ "Id": plain(id), "Name": format!("Cut {}", &id[..1]) });
            server.route(
                &format!("/Items/{id}"),
                &[],
                json!({ "Id": id, "MediaSources": [source(OTHER), source(TITLE), source(THIRD)] }),
            );
            server.reroute("/Items", list(&[named(TITLE, Some(3), TITLE_SPOT)]));
        }

        fn run_loops(mirror: &TestMirror) {
            let state = &mirror.state;
            tokio::spawn(resume_refresher(
                mirror.weak(),
                state.resume_requested.0.clone(),
            ));
            tokio::spawn(next_up_refresher(
                mirror.weak(),
                state.next_up_requested.0.clone(),
            ));
        }

        #[derive(Debug, PartialEq)]
        struct Row {
            count: Option<i64>,
            /// The active version and its length.
            active: Option<(String, i64)>,
            spot: i64,
        }

        fn at(count: i64, active: Option<(&str, i64)>, spot: i64) -> Row {
            Row {
                count: Some(count),
                active: active.map(|(id, length)| (plain(id), length)),
                spot,
            }
        }

        async fn title(mirror: &TestMirror) -> Option<Row> {
            use rusqlite::OptionalExtension;
            mirror.state.writer.barrier().await;
            let conn = mirror.state.read_pool.acquire();
            conn.query_row(
                "SELECT version_count, active_version_id, runtime_ticks, \
                 playback_position_ticks FROM items WHERE id = ?1",
                [TITLE],
                |r| {
                    let (active, length): (Option<String>, i64) = (r.get(1)?, r.get(2)?);
                    if active.is_none() {
                        assert_eq!(length, TITLE_LENGTH, "the title's own length is back");
                    }
                    Ok(Row {
                        count: r.get(0)?,
                        active: active.map(|id| (id, length)),
                        spot: r.get(3)?,
                    })
                },
            )
            .optional()
            .expect("row")
        }

        async fn ids(mirror: &TestMirror) -> Vec<String> {
            mirror.state.writer.barrier().await;
            let conn = mirror.state.read_pool.acquire();
            let mut stmt = conn
                .prepare("SELECT id FROM items ORDER BY id")
                .expect("ids");
            let rows = stmt.query_map([], |r| r.get(0)).expect("ids");
            rows.collect::<rusqlite::Result<_>>().expect("ids")
        }

        async fn next_up_ids(mirror: &TestMirror) -> Vec<String> {
            let stored = mirror.meta("next_up_ids").await.unwrap_or("[]".into());
            serde_json::from_str(&stored).expect("ids")
        }

        /// Waits for the title to read `wanted`, and answers what it reads in the end.
        async fn settled(mirror: &TestMirror, wanted: Row) -> bool {
            for _ in 0..200 {
                if title(mirror).await.as_ref() == Some(&wanted) {
                    return true;
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            assert_eq!(title(mirror).await, Some(wanted));
            false
        }

        async fn resume(server: &MockServer, mirror: &TestMirror, items: &[serde_json::Value]) {
            server.reroute("/UserItems/Resume", list(items));
            sync_resume_guarded(&mirror.weak()).await;
        }

        async fn next_up(server: &MockServer, mirror: &TestMirror, items: &[serde_json::Value]) {
            server.reroute("/Shows/NextUp", list(items));
            refresh_next_up(&mirror.state).await;
        }

        async fn event(mirror: &TestMirror, updates: &[(&str, serde_json::Value)]) {
            let item_userdata = updates
                .iter()
                .map(|(id, data)| {
                    let data = serde_json::from_value(data.clone()).expect("user data");
                    (id.to_string(), data)
                })
                .collect();
            apply_server_event(
                &mirror.state,
                ServerEvent::UserDataChanged { item_userdata },
            )
            .await;
            mirror.state.writer.barrier().await;
        }

        /// The title in the mirror with every version known, at `SPOT` of `OTHER`.
        async fn watching_other() -> (MockServer, TestMirror) {
            let (server, mirror) = grouped().await;
            route_lookup(&server, OTHER);
            seed(&mirror, vec![named(TITLE, Some(3), TITLE_SPOT)]).await;
            resume(&server, &mirror, &[named(OTHER, Some(3), SPOT)]).await;
            for _ in 0..200 {
                if server.request_count("/Items?") > 0 && known(&mirror).await {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
            sync_resume_guarded(&mirror.weak()).await;
            let wanted = at(3, Some((OTHER, OTHER_LENGTH)), SPOT);
            assert_eq!(title(&mirror).await, Some(wanted));
            tokio::time::sleep(Duration::from_millis(5)).await;
            (server, mirror)
        }

        async fn known(mirror: &TestMirror) -> bool {
            mirror.state.writer.barrier().await;
            let conn = mirror.state.read_pool.acquire();
            conn.query_row("SELECT COUNT(*) FROM versions", [], |r| r.get::<_, i64>(0))
                .expect("count")
                > 0
        }

        #[tokio::test]
        async fn a_version_no_page_named_lands_on_its_title_in_either_order() {
            for breadth_first in [true, false] {
                let (server, mirror) = grouped().await;
                route_lookup(&server, OTHER);
                run_loops(&mirror);
                let page = vec![named(TITLE, Some(3), TITLE_SPOT)];
                if breadth_first {
                    seed(&mirror, page.clone()).await;
                }
                let watching = [named(OTHER, Some(3), SPOT), named(SINGLE, None, TITLE_SPOT)];
                resume(&server, &mirror, &watching).await;
                assert!(ids(&mirror).await.contains(&SINGLE.to_string()));
                if !breadth_first {
                    seed(&mirror, page).await;
                }
                settled(&mirror, at(3, Some((OTHER, OTHER_LENGTH)), SPOT)).await;
                assert_eq!(ids(&mirror).await, [TITLE, SINGLE], "one row per title");
            }
        }

        /// A page that lands while the list is fetched writes no spot and shields none.
        #[tokio::test]
        async fn a_page_landing_during_a_resume_pass_does_not_shield_its_spot() {
            let (server, mirror) = watching_other().await;
            let guard = write_guard(&mirror.weak()).expect("guard");
            server.reroute(
                "/UserItems/Resume",
                list(&[named(OTHER, Some(3), 2 * SPOT)]),
            );
            let fetched = fetch_resume(&mirror.weak()).await.expect("resume");
            let mut page = named(TITLE, Some(3), TITLE_SPOT + 1);
            page["Overview"] = "Rewritten".into();
            seed(&mirror, vec![page]).await;
            apply_guarded(&mirror.weak(), guard, Vec::new(), fetched).await;
            let wanted = at(3, Some((OTHER, OTHER_LENGTH)), 2 * SPOT);
            assert_eq!(title(&mirror).await, Some(wanted));
        }

        #[tokio::test]
        async fn resume_naming_the_title_itself_makes_its_own_version_active() {
            let (server, mirror) = watching_other().await;
            resume(&server, &mirror, &[named(TITLE, Some(3), 2 * SPOT)]).await;
            let wanted = at(3, Some((TITLE, TITLE_LENGTH)), 2 * SPOT);
            assert_eq!(title(&mirror).await, Some(wanted));
        }

        /// Next Up picks a version only for a title with no spot, and stores title ids only.
        #[tokio::test]
        async fn resume_wins_over_next_up_in_both_orders() {
            for next_up_first in [true, false] {
                let (server, mirror) = grouped().await;
                route_lookup(&server, OTHER);
                route_lookup(&server, THIRD);
                run_loops(&mirror);
                let picked = [named(THIRD, Some(3), 0), named(SINGLE, None, 0)];
                let watching = [named(OTHER, Some(3), SPOT)];
                if next_up_first {
                    next_up(&server, &mirror, &picked).await;
                    let known = next_up_ids(&mirror).await;
                    assert!(!known.contains(&THIRD.to_string()), "{known:?}");
                    server.reroute("/UserItems/Resume", list(&watching));
                    settled(&mirror, at(3, Some((OTHER, OTHER_LENGTH)), SPOT)).await;
                } else {
                    resume(&server, &mirror, &watching).await;
                    server.reroute("/Shows/NextUp", list(&picked));
                    settled(&mirror, at(3, Some((OTHER, OTHER_LENGTH)), SPOT)).await;
                }
                next_up(&server, &mirror, &picked).await;
                let wanted = at(3, Some((OTHER, OTHER_LENGTH)), SPOT);
                assert_eq!(title(&mirror).await, Some(wanted));
                assert_eq!(next_up_ids(&mirror).await, [TITLE, SINGLE]);
                assert_eq!(ids(&mirror).await, [TITLE, SINGLE]);
            }
        }

        /// A pick from Next Up leaves the guard alone, so a pass that started before it still lands.
        #[tokio::test]
        async fn next_up_picks_the_version_of_a_title_with_no_spot() {
            let (server, mirror) = watching_other().await;
            resume(&server, &mirror, &[]).await;
            assert_eq!(title(&mirror).await, Some(at(3, None, 0)));
            tokio::time::sleep(Duration::from_millis(5)).await;
            let guard = write_guard(&mirror.weak()).expect("guard");
            next_up(&server, &mirror, &[named(THIRD, Some(3), 0)]).await;
            let picked = at(3, Some((THIRD, OTHER_LENGTH)), 0);
            assert_eq!(title(&mirror).await, Some(picked));
            server.reroute("/UserItems/Resume", list(&[named(OTHER, Some(3), SPOT)]));
            let fetched = fetch_resume(&mirror.weak()).await.expect("resume");
            apply_guarded(&mirror.weak(), guard, Vec::new(), fetched).await;
            let wanted = at(3, Some((OTHER, OTHER_LENGTH)), SPOT);
            assert_eq!(title(&mirror).await, Some(wanted));
        }

        #[tokio::test]
        async fn a_failed_lookup_keeps_the_known_titles_and_is_not_repeated() {
            let (server, mirror) = grouped().await;
            run_loops(&mirror);
            let watching = [named(OTHER, Some(3), SPOT), named(SINGLE, None, TITLE_SPOT)];
            resume(&server, &mirror, &watching).await;
            tokio::time::sleep(2 * NEXT_UP_COOLDOWN).await;
            assert_eq!(ids(&mirror).await, [SINGLE]);
            let asked = server.request_count(&format!("/Items/{OTHER}"));
            assert!((1..=2).contains(&asked), "asked {asked} times");
        }

        /// A list with an unplaced version proves nothing about the titles it leaves out.
        #[tokio::test]
        async fn only_a_complete_resume_list_clears_a_spot() {
            let (server, mirror) = watching_other().await;
            let stranger = "eeeeeeee-0000-0000-0000-000000000005";
            resume(&server, &mirror, &[named(stranger, Some(2), SPOT)]).await;
            let kept = at(3, Some((OTHER, OTHER_LENGTH)), SPOT);
            assert_eq!(title(&mirror).await, Some(kept));
            resume(&server, &mirror, &[]).await;
            assert_eq!(title(&mirror).await, Some(at(3, None, 0)));
        }

        /// The event carries the title's own spot whichever version was watched.
        #[tokio::test]
        async fn an_event_never_moves_a_spot_and_a_played_flip_clears_it() {
            let own = json!({ "Played": false, "PlaybackPositionTicks": TITLE_SPOT });
            for named_by in [vec![TITLE], vec![OTHER], vec![TITLE, OTHER]] {
                for event_first in [true, false] {
                    let (server, mirror) = watching_other().await;
                    let updates: Vec<_> = named_by.iter().map(|id| (*id, own.clone())).collect();
                    if event_first {
                        event(&mirror, &updates).await;
                        let kept = at(3, Some((OTHER, OTHER_LENGTH)), SPOT);
                        assert_eq!(title(&mirror).await, Some(kept));
                        tokio::time::sleep(Duration::from_millis(5)).await;
                    }
                    resume(&server, &mirror, &[named(OTHER, Some(3), 2 * SPOT)]).await;
                    if !event_first {
                        event(&mirror, &updates).await;
                    }
                    let wanted = at(3, Some((OTHER, OTHER_LENGTH)), 2 * SPOT);
                    assert_eq!(title(&mirror).await, Some(wanted));
                }
            }
            let (_server, mirror) = watching_other().await;
            let finished = json!({ "Played": true, "PlaybackPositionTicks": 0 });
            event(&mirror, &[(TITLE, finished)]).await;
            assert_eq!(title(&mirror).await, Some(at(3, None, 0)));
        }

        /// The event stamps the title itself, so the pass it wakes must start after that stamp.
        #[tokio::test]
        async fn a_lone_event_brings_the_new_spot_in() {
            for played in [false, true] {
                let (server, mirror) = watching_other().await;
                let before = json!({ "Played": played, "PlaybackPositionTicks": 0 });
                event(&mirror, &[(TITLE, before)]).await;
                resume(&server, &mirror, &[]).await;
                run_loops(&mirror);
                tokio::time::sleep(2 * NEXT_UP_COOLDOWN).await;
                server.reroute(
                    "/UserItems/Resume",
                    list(&[named(OTHER, Some(3), 2 * SPOT)]),
                );
                let own = json!({ "Played": false, "PlaybackPositionTicks": TITLE_SPOT });
                event(&mirror, &[(TITLE, own)]).await;
                settled(&mirror, at(3, Some((OTHER, OTHER_LENGTH)), 2 * SPOT)).await;
            }
        }

        /// The date orders Continue Watching, so it belongs to the spot's version, not the title's.
        #[tokio::test]
        async fn a_page_keeps_the_date_of_the_spot() {
            let (server, mirror) = watching_other().await;
            let dated = |id: &str, spot: i64, date: &str| {
                let mut item = named(id, Some(3), spot);
                item["UserData"]["LastPlayedDate"] = date.into();
                item
            };
            let watched = dated(OTHER, SPOT, "2026-05-02T00:00:00Z");
            resume(&server, &mirror, &[watched]).await;
            let page = dated(TITLE, TITLE_SPOT, "2026-01-01T00:00:00Z");
            seed(&mirror, vec![page]).await;
            mirror.state.writer.barrier().await;
            let conn = mirror.state.read_pool.acquire();
            let sql = "SELECT last_played_date FROM items WHERE id = ?1";
            let date: String = conn.query_row(sql, [TITLE], |r| r.get(0)).expect("date");
            assert!(date.starts_with("2026-05-02"), "{date}");
        }

        #[tokio::test]
        async fn a_count_change_moves_the_spot_with_its_owner() {
            for (spot, active) in [(0, None), (SPOT, Some((TITLE, TITLE_LENGTH)))] {
                let (_server, mirror) = grouped().await;
                seed(&mirror, vec![named(TITLE, Some(1), spot)]).await;
                seed(&mirror, vec![named(TITLE, Some(2), spot)]).await;
                assert_eq!(title(&mirror).await, Some(at(2, active, spot)));
                seed(&mirror, vec![named(TITLE, Some(3), spot)]).await;
                assert_eq!(title(&mirror).await, Some(at(3, active, spot)));
                seed(&mirror, vec![named(TITLE, Some(1), TITLE_SPOT)]).await;
                let single = Row {
                    count: None,
                    active: None,
                    spot: TITLE_SPOT,
                };
                assert_eq!(title(&mirror).await, Some(single));
            }
        }

        /// The first title with several versions takes the versioned writes at once, wherever it
        /// turns up, and asks for one Continue Watching pass.
        #[tokio::test]
        async fn the_first_such_title_turns_the_versioned_writes_on() {
            for way_in in ["resume", "next up", "page"] {
                let (server, mirror) = grouped().await;
                assert!(!mirror.state.versions.load(Ordering::Acquire));
                let own = named(TITLE, Some(3), TITLE_SPOT);
                match way_in {
                    "resume" => resume(&server, &mirror, &[own]).await,
                    "next up" => next_up(&server, &mirror, &[own]).await,
                    _ => {
                        let page = vec![named(SINGLE, None, TITLE_SPOT), own];
                        seed(&mirror, page).await;
                        assert_eq!(title(&mirror).await, Some(at(3, None, 0)));
                        assert_eq!(row(&mirror, SINGLE).await, (false, TITLE_SPOT, false));
                    }
                }
                assert!(!ids(&mirror).await.contains(&OTHER.to_string()));
                assert_eq!(mirror.meta("versions").await.as_deref(), Some("1"));
                assert!(mirror.state.versions.load(Ordering::Acquire), "{way_in}");
                let asked = mirror.state.resume_requested.0.notified();
                let asked = tokio::time::timeout(Duration::from_millis(50), asked).await;
                assert!(asked.is_ok(), "{way_in}");
            }
        }

        /// A server that lists every version on its own keeps 0.1.33's rows.
        #[tokio::test]
        async fn an_ungrouped_server_only_remembers_that_versions_exist() {
            let (server, mirror) = on_server(false).await;
            let both = [
                named(TITLE, Some(2), TITLE_SPOT),
                named(OTHER, Some(2), SPOT),
            ];
            resume(&server, &mirror, &both).await;
            next_up(&server, &mirror, &both).await;
            let single = Row {
                count: None,
                active: None,
                spot: TITLE_SPOT,
            };
            assert_eq!(title(&mirror).await, Some(single));
            assert_eq!(ids(&mirror).await, [TITLE, OTHER]);
            assert_eq!(next_up_ids(&mirror).await, [TITLE, OTHER]);
            assert_eq!(row(&mirror, OTHER).await, (false, SPOT, false));
            assert!(mirror.state.versions.load(Ordering::Acquire));
            assert_eq!(server.request_count("/Items"), 0, "nothing is looked up");
        }

        /// docs/18 §2.1: neither an event nor a lookup asks the server while a video plays.
        #[tokio::test]
        async fn nothing_is_asked_while_a_video_plays() {
            let (server, mirror) = watching_other().await;
            run_loops(&mirror);
            mirror.state.playback_active.store(true, Ordering::Release);
            let resumes = server.request_count("/UserItems/Resume");
            let own = json!({ "Played": false, "PlaybackPositionTicks": TITLE_SPOT });
            event(&mirror, &[(TITLE, own)]).await;
            let stranger = "eeeeeeee-0000-0000-0000-000000000005";
            next_up(&server, &mirror, &[named(stranger, Some(2), 0)]).await;
            tokio::time::sleep(NEXT_UP_COOLDOWN + Duration::from_millis(400)).await;
            let lookups = || server.request_count(&format!("/Items/{stranger}"));
            assert_eq!(server.request_count("/UserItems/Resume"), resumes);
            assert_eq!(lookups(), 0);
            mirror.state.playback_active.store(false, Ordering::Release);
            tokio::time::sleep(Duration::from_millis(800)).await;
            assert_eq!(server.request_count("/UserItems/Resume"), resumes + 1);
            assert!(lookups() >= 1);
        }

        /// A start reads the active version in the form a source id has, with that version's length.
        #[tokio::test]
        async fn a_start_reads_the_active_version_and_its_length() {
            let (_server, mirror) = watching_other().await;
            seed(&mirror, vec![named(SINGLE, Some(1), 0)]).await;
            let conn = mirror.state.read_pool.acquire();
            let item = crate::query::play_item(&conn, TITLE).expect("title");
            assert_eq!(item.active_version_id, Some(plain(OTHER)));
            assert_eq!(item.dto.run_time_ticks, Some(OTHER_LENGTH));
            let whole = crate::query::item(&conn, TITLE).expect("title");
            assert_eq!(whole.run_time_ticks, Some(OTHER_LENGTH));
            let batch = crate::query::items(&conn, &[TITLE.into(), SINGLE.into()]);
            assert_eq!(batch[TITLE].run_time_ticks, Some(OTHER_LENGTH));
            assert_eq!(batch[SINGLE].run_time_ticks, Some(OTHER_LENGTH), "its own");
        }

        /// A card names the version count and the active version; with one version, neither.
        #[tokio::test]
        async fn a_card_names_the_count_and_the_active_version() {
            let (_server, mirror) = watching_other().await;
            seed(
                &mirror,
                vec![named(SINGLE, Some(1), 0), named(THIRD, Some(2), 0)],
            )
            .await;
            let conn = mirror.state.read_pool.acquire();
            let label = |id: &str| {
                let card = crate::query::card_by_id(&conn, id).expect("card");
                (card.version_count, card.version_name)
            };
            assert_eq!(label(TITLE), (Some(3), Some("Cut b".to_string())));
            assert_eq!(label(SINGLE), (None, None));
            assert_eq!(label(THIRD), (Some(2), None), "none active");
        }

        fn cut(id: &str, name: &str, length: i64) -> jellyfin_core::PlayedVersion {
            jellyfin_core::PlayedVersion {
                id: plain(id),
                name: name.into(),
                runtime_ticks: Some(length),
            }
        }

        /// What this device reports for the title while it plays `version`.
        async fn watch(
            mirror: &TestMirror,
            position: i64,
            played: Option<bool>,
            version: Option<jellyfin_core::PlayedVersion>,
        ) -> Option<Row> {
            let writer = &mirror.state.writer;
            let title_id = TITLE.to_string();
            writer
                .apply_local_user_data(title_id, position, played, version)
                .await;
            title(mirror).await
        }

        /// A stop or checkpoint gives the spot to the version that played, and Resume has the last
        /// word on a stop too short for the server to keep.
        #[tokio::test]
        async fn a_watched_version_takes_the_spot() {
            const FOURTH: &str = "aaaaaaaa-0000-0000-0000-000000000009";
            const LENGTH: i64 = 48_000_000_000;
            let kept = at(3, Some((OTHER, OTHER_LENGTH)), SPOT);
            for (stop, server_keeps) in [(0, false), (50_000_000, false), (600_000_000, true)] {
                let (server, mirror) = watching_other().await;
                let version = Some(cut(FOURTH, "Fourth", LENGTH));
                let row = watch(&mirror, stop, None, version).await;
                let wanted = || at(3, Some((FOURTH, LENGTH)), stop);
                assert_eq!(row, Some(wanted()));
                let (of, name): (String, String) = {
                    let conn = mirror.state.read_pool.acquire();
                    let sql = "SELECT title_id, name FROM versions WHERE version_id = ?1";
                    conn.query_row(sql, [plain(FOURTH)], |r| Ok((r.get(0)?, r.get(1)?)))
                        .expect("the version is known at once")
                };
                assert_eq!((of.as_str(), name.as_str()), (TITLE, "Fourth"));
                tokio::time::sleep(Duration::from_millis(5)).await;
                let mut listed = match server_keeps {
                    true => named(FOURTH, Some(3), stop),
                    false => named(OTHER, Some(3), SPOT),
                };
                if server_keeps {
                    listed["RunTimeTicks"] = LENGTH.into();
                }
                resume(&server, &mirror, &[listed]).await;
                let after = if server_keeps { &wanted() } else { &kept };
                assert_eq!(title(&mirror).await.as_ref(), Some(after), "{stop}");
            }
        }

        /// Continue Watching and the card (Detail's too): the title's spot and length, if listed.
        async fn on_home(mirror: &TestMirror) -> Option<(i64, Option<i64>)> {
            mirror.state.writer.barrier().await;
            let conn = mirror.state.read_pool.acquire();
            let shown = |card: crate::CardRow| (card.position_ticks, card.runtime_ticks);
            let listed = crate::query::resume(&conn, 9).into_iter();
            let listed = listed.filter(|card| card.id == TITLE).map(shown).next();
            let card = shown(crate::query::card_by_id(&conn, TITLE).expect("card"));
            assert_eq!(listed, (card.0 > 0).then_some(card));
            listed
        }

        /// Progress is judged and shown by the length of the version being watched, whatever a page
        /// or an event says about the title.
        #[tokio::test]
        async fn a_longer_cut_stays_and_a_shorter_one_leaves_at_its_own_end() {
            let late = TITLE_LENGTH - 1;
            for by_server in [true, false] {
                let (server, mirror) = watching_other().await;
                let longer = Some(cut(OTHER, "Longer", OTHER_LENGTH));
                if by_server {
                    resume(&server, &mirror, &[named(OTHER, Some(3), late)]).await;
                } else {
                    watch(&mirror, late, None, longer).await;
                }
                let wanted = Some((late, Some(OTHER_LENGTH)));
                assert_eq!(on_home(&mirror).await, wanted, "{by_server}");

                let mut page = named(TITLE, Some(3), TITLE_SPOT);
                page["Overview"] = "Rewritten".into();
                seed(&mirror, vec![page]).await;
                let own = json!({ "Played": false, "PlaybackPositionTicks": TITLE_SPOT });
                event(&mirror, &[(TITLE, own)]).await;
                assert_eq!(on_home(&mirror).await, wanted, "after a page and an event");
                tokio::time::sleep(Duration::from_millis(5)).await;

                let mut shorter = named(THIRD, Some(3), TITLE_LENGTH / 2 - 1);
                shorter["RunTimeTicks"] = (TITLE_LENGTH / 2).into();
                resume(&server, &mirror, &[shorter]).await;
                let shorter = at(3, Some((THIRD, TITLE_LENGTH / 2)), TITLE_LENGTH / 2 - 1);
                assert_eq!(title(&mirror).await, Some(shorter));
                assert_eq!(on_home(&mirror).await, None, "a shorter cut is at its end");
            }
        }

        /// A version moved to another title takes its spot along, whichever title's page lands first.
        #[tokio::test]
        async fn a_moved_version_takes_its_spot_to_its_new_title() {
            const NEW_HOME: &str = "eeeeeeee-0000-0000-0000-000000000005";
            for old_first in [true, false] {
                for (spot, pass_between) in [(SPOT, false), (SPOT, true), (0, false), (0, true)] {
                    let (server, mirror) = watching_other().await;
                    if spot == 0 {
                        resume(&server, &mirror, &[]).await;
                        next_up(&server, &mirror, &[named(OTHER, Some(3), 0)]).await;
                    }
                    let moved = [named(OTHER, Some(2), SPOT)];
                    server.reroute("/UserItems/Resume", list(&moved));
                    server.reroute("/Shows/NextUp", list(&[]));
                    let home = named(NEW_HOME, Some(2), 0);
                    let mut pages = [vec![named(TITLE, Some(2), 0)], vec![home.clone()]];
                    if !old_first {
                        pages.reverse();
                    }
                    let source = |id: &str| json!({ "Id": plain(id), "Name": "Cut" });
                    let sources = [source(NEW_HOME), source(OTHER)];
                    server.reroute(
                        &format!("/Items/{OTHER}"),
                        json!({ "Id": OTHER, "MediaSources": sources }),
                    );
                    server.reroute("/Items", list(&[home]));
                    let [first, last] = pages;
                    seed(&mirror, first).await;
                    if pass_between {
                        sync_resume_guarded(&mirror.weak()).await;
                        mirror.state.writer.barrier().await;
                        tokio::time::sleep(Duration::from_millis(5)).await;
                    }
                    seed(&mirror, last).await;

                    // The wake kept from the first such title, which no loop has taken yet.
                    let stored = mirror.state.resume_requested.0.notified();
                    let _ = tokio::time::timeout(Duration::from_millis(50), stored).await;
                    run_loops(&mirror);
                    let (added, removed) = (vec![], vec![]);
                    let updated = vec![NEW_HOME.to_string()];
                    let change = ServerEvent::LibraryChanged {
                        added,
                        updated,
                        removed,
                    };
                    apply_server_event(&mirror.state, change).await;
                    settled(&mirror, at(2, None, 0)).await;
                    for _ in 0..200 {
                        if row(&mirror, NEW_HOME).await.1 == SPOT {
                            break;
                        }
                        tokio::time::sleep(Duration::from_millis(20)).await;
                    }
                    let state = (false, SPOT, false);
                    assert_eq!(row(&mirror, NEW_HOME).await, state, "{old_first} {spot}");
                    assert_eq!(title(&mirror).await, Some(at(2, None, 0)));
                }
            }
        }

        /// A longer or shorter main file counts at once, also while its own version is active.
        #[tokio::test]
        async fn a_replaced_main_file_brings_its_length() {
            const NEW_LENGTH: i64 = TITLE_LENGTH / 2;
            let (server, mirror) = watching_other().await;
            resume(&server, &mirror, &[named(TITLE, Some(3), SPOT)]).await;
            let mut page = named(TITLE, Some(3), TITLE_SPOT);
            page["RunTimeTicks"] = NEW_LENGTH.into();
            seed(&mirror, vec![page]).await;
            let wanted = at(3, Some((TITLE, NEW_LENGTH)), SPOT);
            assert_eq!(title(&mirror).await, Some(wanted));
        }

        /// The version that played says when the watch ends, not the title's own length.
        #[tokio::test]
        async fn a_finish_is_judged_by_the_length_of_the_version_that_played() {
            const SHORT: i64 = TITLE_LENGTH / 2;
            let (_server, mirror) = watching_other().await;
            let longer = || Some(cut(OTHER, "Longer", OTHER_LENGTH));
            let past_title = TITLE_LENGTH - 1;
            let row = watch(&mirror, past_title, None, longer()).await;
            let wanted = at(3, Some((OTHER, OTHER_LENGTH)), past_title);
            assert_eq!(row, Some(wanted), "a longer cut goes on");
            let done = || Some(at(3, None, 0));
            let row = watch(&mirror, OTHER_LENGTH - 1, None, longer()).await;
            assert_eq!(row, done(), "and ends at its own end");

            let shorter = Some(cut(THIRD, "Shorter", SHORT));
            let row = watch(&mirror, SHORT - 1, None, shorter).await;
            assert_eq!(row, done(), "a shorter cut ends halfway through the title");
        }

        #[tokio::test]
        async fn an_own_mark_forgets_the_version() {
            for played in [true, false] {
                let (_server, mirror) = watching_other().await;
                let row = watch(&mirror, 0, Some(played), None).await;
                assert_eq!(row, Some(at(3, None, 0)), "{played}");
            }
        }

        /// A server that lists every version on its own stores none, but still ends by the length.
        #[tokio::test]
        async fn an_ungrouped_server_stores_no_watched_version() {
            let (_server, mirror) = on_server(false).await;
            seed(&mirror, vec![named(TITLE, Some(2), 0)]).await;
            let longer = Some(cut(TITLE, "Longer", OTHER_LENGTH));
            let row = watch(&mirror, TITLE_LENGTH - 1, None, longer).await;
            let single = Row {
                count: None,
                active: None,
                spot: TITLE_LENGTH - 1,
            };
            assert_eq!(row, Some(single));
            assert!(!known(&mirror).await);
        }

        /// A version's own id finds its title, once a title with several versions was seen.
        #[tokio::test]
        async fn a_versions_own_id_finds_its_title() {
            let (_server, mirror) = watching_other().await;
            let title_id = uuid::Uuid::parse_str(TITLE).ok();
            let ids = [OTHER.to_string(), SINGLE.to_string()];
            let mirror = crate::Mirror {
                inner: mirror.state.clone(),
            };
            let card = mirror.card_by_id(OTHER).expect("card");
            assert_eq!(card.id, TITLE);
            assert_eq!(mirror.item(OTHER).expect("detail").id, title_id);
            let item = mirror.play_item(OTHER).expect("item");
            assert_eq!(item.dto.id, title_id);
            assert_eq!(item.active_version_id, Some(plain(OTHER)));
            let items = mirror.items(&ids);
            assert_eq!(items.len(), 1);
            assert_eq!(items[OTHER].id, title_id);

            mirror.inner.versions.store(false, Ordering::Release);
            assert!(mirror.card_by_id(OTHER).is_none());
            assert!(mirror.item(OTHER).is_none());
            assert!(mirror.play_item(OTHER).is_none());
            assert!(mirror.items(&ids).is_empty());
        }

        /// Without such a title an empty Continue Watching costs no write: the pass ends while the
        /// writer is still busy.
        #[tokio::test(flavor = "multi_thread")]
        async fn an_empty_list_writes_nothing_in_a_one_version_library() {
            let (server, mirror) = grouped().await;
            seed(&mirror, vec![named(SINGLE, None, TITLE_SPOT)]).await;
            mirror.state.writer.barrier().await;
            server.reroute("/UserItems/Resume", list(&[]));
            let other = rusqlite::Connection::open(&mirror.state.db_path).expect("open");
            other.execute_batch("BEGIN IMMEDIATE").expect("lock");
            let queued = mirror.state.writer.set_meta("queued".into(), "1".into());
            queued.await;
            let weak = mirror.weak();
            let pass = sync_resume_guarded(&weak);
            let ended = tokio::time::timeout(Duration::from_secs(1), pass).await;
            other.execute_batch("COMMIT").expect("unlock");
            assert!(ended.is_ok(), "the pass waited for the writer");
            assert_eq!(server.request_count("/UserItems/Resume"), 1);
        }

        /// The sweep compares titles, so a spot held by another version is not re-fetched as stale.
        #[tokio::test]
        async fn a_sweep_does_not_take_another_versions_spot_for_a_stale_one() {
            let (server, mirror) = watching_other().await;
            server.reroute("/Items", list(&[]));
            let before = server.request_count_matching("ids=");
            refresh_user_state(&mirror.weak(), UserStateReason::Timer).await;
            assert_eq!(server.request_count_matching("ids="), before);
            let wanted = at(3, Some((OTHER, OTHER_LENGTH)), SPOT);
            assert_eq!(title(&mirror).await, Some(wanted));
        }
    }
}
