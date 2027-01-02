# 07 — Home & browse behavior spec

This is the behavioral contract for Home and library browsing on Compose for TV.
dp≈px below.

## 1. Home screen composition

The ViewModel owns the initial snapshot load. Composition and the first host-resume
event do not request duplicate loads; later host resumes (which cut the refresh rest, so a return from playback shows at once), returns to Home, and
mirror changes still refresh, including changes received during the initial load.

Shelf order, empty-shelf hiding and the hero are decided in the core (`core/ffi/src/home/classic.rs`, docs/25 §3); `size` is the Shelf size setting (10/20/30, default 20):
1. Hero banner — only when shelf 0 is Continue Watching; no hero otherwise, and the shelves then start below the floating masthead (`contentTopInset`).
2. "Continue Watching" — `mirror.resume(size)`, hidden if empty. Grace windows (`media-cache/src/watch_grace.rs`, constants, no setting): a saved position under 2 min is not started; a Movie with ≤ 10 min left or any other video with ≤ 2 min left is watched (movie credits run 5–10 min, TV credits 30–120 s). Each window is capped at 20% of runtime so short items still resume. The same rule, as SQL in `watch_grace::in_progress_sql!`, filters `resume()` and defines its partial index `idx_items_in_progress`, so the shelf reads only the rows it shows. Applied where mirror rows become cards, so Continue Watching, progress bars, the hero and Detail's Play/Resume (and the start position it plays from) all agree; stopping playback inside the end window marks the item played on the server so Next Up advances.
3. "Next Up" — `mirror.next_up(size + resume.len())`, de-duplicated against Continue Watching ids (`home/blocks.rs`); hidden if empty after dedup. The server's list is re-fetched by one refresher (`sync::next_up_refresher`): the first request fetches at once, further ones within a 1.5 s cooldown collapse into one fetch at its end. Requests come from launch, every WebSocket (re)connect (a `UserDataChanged` sent while offline is lost), library changes, an episode's stop or watched/unwatched mark here, and an episode's `UserDataChanged` from another device, so returning Home after an episode shows the next one.
4. "Favorites" — `mirror.favorites(size)`: the user's favorite movies, shows, seasons, episodes and collections across every library, most recently played first (a show or season counts its episodes' plays), then by name. Poster shelf; hidden if empty or when Settings › Home › Favorites row is off.
5. "Latest in {library name}" — one shelf per view in server order, `latest(id, size, hide_watched)`; hidden if empty; hidden libraries skipped before querying.
6. Chosen collections — one poster shelf per collection this account chose (`home_collections`, docs/09), in saved order, after Latest. It shows the first `size` titles in the collection's own order, or, with Shuffle on, in an order that changes at the device's local midnight (Kotlin passes the day with each snapshot, so the next load or refresh picks it up; no timer). The header counts every title, and the row ends in a "See all" card that opens the collection. Titles from libraries hidden from Latest still show. A collection that is gone or has no titles has no shelf; a repeated entry gives one.
   They are chosen in Settings › Home › Collection rows, offered only on the Classic layout and only when the server has a Collections library or something is saved. Settings reads the collection list when the Home section opens, and only if something is saved. The page lists every collection on the left and the chosen rows in Home's order on the right, and reads the list once per opening:
   - Left: OK ticks (the row goes last) or unticks; holding Up or Down jumps a letter; Right goes to the same collection on the right, else the last row; Left goes to the Settings menu, and Right there returns to the same place.
   - Right: OK on Move lifts the row, Up and Down carry it, OK or Left puts it down, Back puts it back; Remove takes the row off Home.
   - Each change is saved at once, a move when it is put down. Back leaves the page for the row that opened it; moving the menu to another section closes it.
   - A chosen collection the server no longer has stays listed as "No longer on the server" until removed; that label needs a completed first sync and a Collections library, so an offline or unsynced server never shows it.

Shelves beyond the first two mount progressively, one per frame, once initial focus has landed, rather than composing every shelf's cards in the first content frame. Any D-pad move or focus-memory restore that reaches an unmounted shelf mounts the rest immediately before the move completes.

A refresh that changes a shelf's first card (new item in Latest, a reorder or finished item in Continue Watching or Next Up) rewinds that shelf to its start, so the new card shows at the left instead of off-screen (`shelvesToRewind`). The shelf holding focus, or owed it back on return (docs/15 §3), rewinds only while it sits at its start (its old first card still at the start edge, with new cards peeking in before it): the new cards show and focus stays on the same card, now further right. A focused shelf scrolled away from its start is never moved; its new cards are a Left press away. A shelf seen for the first time is left as laid out.

Hero: item = shelves[0].items[0]. Full-bleed backdrop (own tag, else ancestor), 42% viewport height, min 320px. Eyebrow = series name (episodes only); title = item name; metadata = `"S{s} E{e} · {runtime} · {year}"` (episode) / `"{year}"` (movie). Resume + "More Info" buttons.

Card sizes:
- Resume shelves (Continue Watching, Next Up): uniform 16:9 single row (movies draw their backdrop, never a stretched poster), row height solved so 6.5 cards fit across the shelf (`CardFormatting.resumeCardWidthDp`, clamp [172, 280]dp). The Home setting "Resume art" (`home_resume_art`, docs/09) picks the art: `Episode` (default) the episode's own still, then the parent backdrop (`resumeArtSource`); `SeriesThumb` the series' 16:9 Thumb (`ParentThumbItemId`/`ParentThumbImageTag`), else the series backdrop, else the placeholder, never the episode's still (a non-episode uses its own Thumb, else its backdrop); `Poster` both shelves draw the Latest poster cells instead: series poster for episodes, progress bar, S·E tag. Both non-default modes are spoiler-free.
- Favorites and Latest shelves: uniform 2:3 poster, `CELL_WIDTH = 160`px.

Poster-slot image requests are bucketed to the nearest of a small fixed set of server widths (`CardFormatting.bucketedImageWidth`) rather than each surface's exact drawn size, so Home's POSTER shelf, the library grid, and Detail's hero-poster placeholder key all share one 240-wide rendition instead of fragmenting the server's resize cache.

Card text:
- Poster card: 2 fixed lines — title 14px/Medium 1-line ellipsis; metadata 12px (year). Title `TEXT_PRIMARY` focused / `TEXT_SECONDARY` unfocused; metadata `TEXT_SECONDARY`/`TEXT_TERTIARY`. Lines reserve height even when empty (cards bottom-align).
- Resume card: 3 fixed lines (52px total: 20+16+16) — title / series name (episodes, 60% opacity) / `"S{s} E{e} · {remaining} left"` (drop missing halves, never "S? E?").

Progress bar: 3px, inside the art's bottom edge. `fraction = position_ticks/runtime_ticks` clamped 0..1; shown only if runtime present AND position > 0 (`CardFormatting.watchProgress`). Fill = accent; track = accent @30%.

Badges: unplayed-count only for Series/Season/BoxSet, accent pill, count > 0. A Series or Season counts its mirrored non-virtual episodes not shown as watched, read with the card, so a watch change that reaches only the episode (another client's WebSocket push, a local stop) moves it at once; the server's stored count shows until the show's episodes are mirrored. A watch-state write names the episode's series and season in its change event, so an open grid re-reads those cards. Watched Movie/Episode (played, not mid-progress) gets a checkmark badge (~20px, top-right, black scrim + white check) — never both. No "unwatched" mark.

Every card-derived value above (art source, progress bar, badge, timing label, and text) is recomputed from the card's own current field values on each recomposition rather than cached from a card's first render — a lazy-list item key is the item id, which stays stable across a mirror refresh even though the `Card` instance behind it is replaced. A resume position, watched flip, or metadata/tag refresh landing after the first render is reflected immediately, not stuck on the value the card first rendered with.

## 2. Card details

- Episode title format: `"E{n} · {name}"` (`CardFormatting.episodeTitle` — NOT "{n}. {name}"). Bare name if no index_number.
- Series-name line on resume-shelf episode cards, and on poster cards for episodes and seasons.
- Poster card lines (`CardFormatting.posterLines`): an episode reads `"E{n} · {name}"` over `"{series} · S{s}"` and carries an `"S{s} E{e}"` tag bottom-left on its art, because a poster episode shows its series' poster; a season reads its server name over the series name; everything else is title over year.
- Collection card (library grid, BoxSet items): the front poster with up to two more fanned behind it, offset up-right and dimmer, inside the normal poster cell (the front shrinks to make room; grid columns and focus behavior are unchanged, and the ring/scale belong to the front poster). The front is the collection's own poster, else member 0; the layers behind are the next members. Members are read lazily per visible card from the mirror and cached per library screen (re-read when a member changes), so the grid never waits on them. Badge = the number of items in the collection, watched or not, shown once members load; caption is the server name over a mono `N UNPLAYED` / `ALL WATCHED` line, counted as the collection page counts unwatched members (the server's episode-level count only until members load). Home rows keep the plain poster.
- Watched state = checkmark badge only; focus = ring only; never combined, no watched-dimming.
- Virtual episodes (`is_virtual`): art at 40% opacity; status line `"Airs {abbrev date}"` if premiere_date parseable and future, else `"Missing"`; no runtime; no play affordance (navigation still allowed).
- Poster (2:3) art fallback (`CardFormatting.posterArtSource`): own primary_tag ONLY if item_type != Episode → (series_id, series_primary_tag) → placeholder.
- 16:9 art fallback (`CardFormatting.railArtSource`): own primary_tag → (parent_backdrop_item_id, parent_backdrop_tag) → placeholder.
- Series-thumb art (`CardFormatting.seriesThumbArtSource`, Continue Watching / Next Up only): an episode reads (parent_thumb_item_id, parent_thumb_tag, kind Thumb) → (parent_backdrop_item_id, parent_backdrop_tag) → placeholder, never its own primary_tag; any other item reads its own thumb_tag → `backdropArtSource`. The parent thumb columns come from the server's `ParentThumbItemId`/`ParentThumbImageTag` (mirror schema v17).
- Missing-artwork placeholder: static SURFACE_PANEL box with the item NAME centered in small tertiary text (never initials/blank). Pre-texture loading placeholder: flat SURFACE_RAISED + skeleton pulse (0.85↔1.0 opacity, 2s), no text. The pulse stops once failed image requests exhaust their retries and resumes if a later foreground return triggers another load.
- An empty Home keeps a focusable explanatory message so Left can open the drawer before the first titles arrive, after sync failure, or when every shelf is hidden. The normal focus-memory path restores this target on drawer close and transfers to content when it arrives.
- Blurhash: interim only — texture → blurhash → pulsing flat. Art fetched over the network cross-fades in (150ms); art from the disk or memory cache appears at once with no fade, except a full-bleed detail backdrop, which also fades in from disk (popping in at that size reads as a flash). The interim chain stays hidden for the first 250 ms of a load, so cached art never flashes flat → blurhash → art.
- Failed load: Coil never retries a request that ended in error, so a card would keep its blurhash for as long as the screen lives; `CardArtImage` retries with backoff (2 s, 4 s, 8 s, three attempts) and once more, with a fresh attempt budget, when the app returns to the foreground. The blurhash stays up meanwhile; nothing is re-requested for a card that succeeded.

## 3. Library grid

- Default sort NameAsc (root.rs:2763); menu options: DateCreatedDesc ("Date Added"), PremiereDateDesc ("Premiere"). Season→episodes always IndexNumber sort.
  Movies and TV Shows libraries have a sticky per-library sort/filter state with a summary line, an Up-to-open strip, and a right-edge index rail — see `docs/16-library-sort-filter.md`. Other library types keep the plain NameAsc grid.
- 2:3 posters. Library flex sizing (`grid.rs:60-109`): target 7 columns at 1500px window (~175px pitch), cell clamp [120, 220]px, cells stretch to fill the row.
- NO query pagination: `children_checked(view_id, sort, 0, u32::MAX)` in one snapshot (OFFSET paging across readers can dup/omit rows during sync). Virtualize at render by row; cancel image fetches >2 rows behind the viewport top on scroll.
- Season→episode: a GRID of fixed 160px-wide 16:9 episode cards (`columns_for_width`), each: 1-line `"E{n} · {name}"`, 1-line runtime/virtual status, 2-line clamped overview (fixed 68px text block). Seasons = horizontal tab strip above (name only, accent underline on selection).

### 3.1 Plugin channel views: folder listing

A `ViewKind.CHANNEL` view (a Jellyfin plugin channel, e.g. a DVR
recordings plugin) and each `ChannelFolderItem` folder inside it
(`ViewKind.CHANNEL_FOLDER`) render as a full-width row list, not the
poster grid: the items have no art or runtime and mostly share a name,
so only a date column tells them apart. Rows are 64dp, 4dp apart, inside
the same page margin and under the same 28sp title as the grid:

- leading 132dp column, Martian Mono: folders show `FOLDER`; recordings
  show the local date (`Sat, Aug 30`, or `Aug 30, 2025` outside the
  current year) over the local time (`8:00 AM`, or `08:00` when the
  device uses 24-hour time);
- name in Archivo SemiBold 20sp `Panna`, one line; recordings add the
  server overview as a one-line 14sp `Grigio` second line when present;
- trailing 48dp: `✓` (`Pistacchio`) when played, `RESUME` when partly
  played, `›` on folders.

Order comes from the server: folders by name, recordings newest first.
Focus is the standard ring on the row (docs/15 §1.2, no scale, no sibling
dim) with a `Surface` fill behind the focused row; focus memory and the
becoming-top restore are the grid's (`card:<id>` keys). Page Up/Down and
the Channel rocker are not mapped here (library grids only). Opening a
folder pushes another list; opening a recording opens Detail, whose
Play/Resume plays it.

## 4. Focus & interaction (D-pad)

- Internal focus position exists (shelf 0, col 0) as soon as a screen mounts, and the
  ring shows from that moment, *before* the first D-pad press. A TV remote has no
  pointer/hover equivalent, so on a fresh screen the very first thing rendered is
  already "focused" somewhere with no visible indication of it -- unlike a
  trackpad-driven desktop, there is no "haven't touched anything yet" state where an
  invisible cursor reads as intentional rather than broken. There is no engagement
  latch gating this: `isFocused` is never gated on an engagement flag, and
  Home/Library/Search carry no `engaged` state.
- Ring width 3dp, focused-art brightness lift 12% (`CardArt.kt`'s `RING_WIDTH`/
  brightness-lift constants). Every other border-based focus style in the app (tab
  chips, hero buttons, Settings' row cards) uses that same 3dp/2dp-outset ring via a
  shared `Modifier.focusRing` instead of each hand-rolling its own border. The
  constants in `CardArt.kt` are authoritative where §6 and this list disagree.
- Sibling-dim (dimming other cells in the focused row) is not shipped: the ring alone
  carries focus, with no dimming of unfocused siblings. No `rowDim` computation exists
  in the source.
- Edge fades: 48px gradient at strip edges (`STRIP_EDGE_FADE`); left fade only once scrolled >0.5px, right fade only while more content remains. Strips get −12px clip slack (`FOCUS_RING_CLEARANCE`) so rings aren't clipped.
- Focus recipe (fires as one unit): art scales 1.04× about center (art box only, absolutely positioned so siblings never reflow); 12% brightness lift; 3dp PISTACCHIO ring 3dp clear of the unscaled art edge (total outset 6dp), radius matching art (2dp). No shadow/glow on art, ever. Border-alone focus is banned. No other focus overlay: the app root replaces Compose's default indication (a 10% black wash over the whole focused clickable, title included) with none. List rows: no scale — SURFACE_RAISED fill + the same ring.

## 5. Navigation model

- Startup: persisted startup_screen matched against current session's libraries; Home default; stale id → Home (root.rs:2588-2601).
- Enter/click on ANY card (Home or Library) opens Detail — never direct play (root.rs:4040-4097). Playback starts only from Detail's Play/Resume, or the episode-thumbnail one-click-play glyph (bottom-left of 16:9 thumb).
- On an Episode detail page, activating a sibling episode swaps in place (`nav.replace`) — Back skips visited siblings; from Series/Season detail it pushes (`nav.go`).
- **Detail opens on the mirror card.** Library grid, Home shelf (and hero) and search cards
  cross the FFI without the overview, which no list cell draws (`Card::list_cell`); every other read
  keeps it. Opening Detail from a card without one reads
  `card_by_id` first and pushes the full card, so the overview is there on the first frame
  (docs/11 Loading state); the push lands only while it is the newest open, on the stack it was
  asked from, with no Back pressed since (Back at the Home root moves no stack but still drops it).
  A card that already carries its overview, or opens a music page, navigates at once. A read that
  fails opens on the card it was given; Detail then takes the overview from the item record.
- History: browser-style back/forward stacks over Home / Library{id} / Detail{item_id}. Each stack entry carries an id from a counter that only grows, assigned at push; it keys the entry's retained layer and ViewModel, so pushing past the retention cap never re-keys an entry that stays.
- **Browse reads.** `children_read` / `season_episodes_read` / `series_episodes_read` / `series_summary_read` return `NotReady` (mirror not open), `Failed` (query failed) or a result (`Items`, possibly empty; `Resolved`, possibly with no target). A screen keeps loading on `NotReady` for at most 10 s, then reads it as `Failed`; it shows an error with Retry on `Failed`, and treats only an empty `Items` as empty. A series page's list error follows the newest read of each list (seasons, the series summary, the selected season's episodes): a stale failure after a newer success never raises it. The library list (`views`) is read when the mirror opens and again on a views change or a merged `Refresh` (never on item changes); the core's change listener is registered before the mirror opens so no early event is lost, and Home and the drawer share it. A Movie/Episode page closes on a `Removed` for its item, or on a `Refresh` after which the mirror no longer holds it (a failed probe never closes it); it pops only its own entry, and only while that entry is on top. A playback stop reaching a page across an epoch gap (stops conflated) counts as a stop of an unknown item, so the page refreshes.
- **Nav drawer and menu spine.** The drawer opens on D-pad Left
  once `moveFocus(Left)` fails inside the screen (a true left edge, never a guess) and closes
  on Right or Back. Its closed edge is always on screen as the *menu spine*: a non-focusable
  19dp strip at x = 0, full viewport height, in the drawer's own `SurfacePanel` at 40%
  opacity while closed and solid once open (a solid strip dominated the TV) with a 1px
  `Hairline` right border and a 13dp `Grigio` left chevron centred in the viewport. It lives
  inside the page gutter (content still starts at 32/40dp) and no layout value changes in any
  state. It never reacts to focus: a first-column "reached" state (wider strip, brighter
  chevron, lighter fill, accent wash) was built and removed the same day, since any change as
  focus moved between the hero buttons read as flicker on the TV. Opening widens the same box to the
  260dp panel over 220ms ease-out, its fill shifting from `SurfacePanel` to `Surface` (chevron out over the first 80ms, rows in over the last
  120ms); closing is the exact reverse over 160ms. The chevron is never accent-coloured, the
  strip is never a focus target, and the feature carries no copy, coach mark, or setting.
  Not on Search or Discover Search (no drawer there) and not during playback.
- **Open drawer layout.** A fixed header band from 14 to 56dp (the screens' own lockup, mascot 35dp
  and wordmark 20sp, centred at 35dp, not focusable, never scrolls) above the list, whose first row
  starts at 68dp. Groups, in this order: Home, QuickView, Now playing (while music holds
  playback), Favorites; LIBRARIES (server order); a divider; Discover, Search, Watch together,
  Settings; SERVERS: one row per account, then Manage servers, whose first action is Add server
  (two presses from the drawer). Labels are Settings' section caps (12sp Grigio SemiBold, 1sp
  tracking) with 13dp above and 3dp below; the divider is a 1px Hairline inset 16dp in a 10.5dp
  band; neither is focusable. The list sits 18dp in from the screen edge (12dp from the right of
  the panel) so overscan never clips the fill, dots or icons. Rows are 36dp, one line, 16dp
  padding, a 16dp line icon (library icons from `collectionType`, folder when null, `mixed` or
  unknown) then the 15sp label at tracking 0; the two-line Now playing row is 52dp with a 13sp
  subline. Normal rows are Panna2; the current page and the connected account are bold Panna with
  a 6dp accent-ink dot centred in the row's left padding. The Settings rail uses the same menu row (height, type,
  padding, dot), without icons. Focus is the accent fill behind the
  row (`focusFill`, shared with the Settings rail), no ring and no motion: the old row clears and
  the new one fills in the same frame, ink `onAccent` and the dot `onAccent` on it (a gliding bar
  drifted against the list's own scroll and read as a jump on the TV). While an update is out,
  Settings carries a 6dp status dot at the row's end. A label that does not fit ends in "…" and
  scrolls sideways once while focused.
- **Opening focus.** The drawer opens on the current page's row; on a page with no row of its
  own (an album, an artist, a title's detail) on Now playing while that row shows, else on Home.
  A server row never takes it: the connected account's dot marks the server, not the page
  (`drawerOpenFocus`).
- **Scrolling.** The list uses Compose's default bring-into-view, like the Settings rail and
  pane: on a TV (`android.software.leanback`) that is Compose's pivot spec, which keeps the
  focused row about 30% down the list, so the list scrolls ahead of focus and stops at its end.
  Its viewport ends 16dp above the bottom edge, so underscan never clips a row, with a 1px
  Hairline at its top edge only while scrolled.
- **Library fold.** Up to 4 libraries all show (`DRAWER_LIBRARY_FIT`); with 5 or more the first
  3 show (typically Movies, TV and Music) then an "N more libraries"
  row in Grigio, which carries the current-page dot when the page is a hidden library (so the
  drawer opens on it). Down from it reaches the row after the libraries, Up the last shown library. OK opens the
  rest in place (focus stays on the slot, now the first revealed library) and adds "Show fewer"
  after the last; OK there folds them back with focus on the fold row. Neither row closes the
  drawer. Every open starts folded.
- **Favorites entry.** Last in the top group (after QuickView and Now playing), only while the user has at least one favorite
  (`has_favorites`, re-checked on every mirror change; the library list beside it moves only on a views change). It opens the Favorites page: the library grid scoped to every
  favorite (docs/16 §2.7). Settings › Home › Favorites row hides only the Home shelf.

## 6. Metrics (theme.rs)

| Token | Value | Role |
|---|---|---|
| TEXT_DISPLAY | 34px bold / 44 lh | hero title |
| TEXT_TITLE | 28px bold | header without hero |
| Section header | 20px semibold | shelf titles |
| Card title | 14px medium | |
| TEXT_METADATA | 13px | |
| TEXT_CAPTION | 11px semibold | badge digits |
| Spacing scale | 4/8/12/16/20/24/32/40 | shelf gap 20, page margin 32, hero inset 40 |
| CELL_GAP | 16px | card gutter |
| CELL_WIDTH | 160px | fixed grids/shelves |
| Resume card | 5.5 across, clamp [180,320], 16:9 | |
| List row | 60px + 4 gap; thumb 32×48 | |
| RADIUS_ART / CARD / PILL | 2 / 8 / 9999 | |
| Ring width/gap/outset | 3 / 3 / 6dp | `CardArt.kt` `RING_WIDTH`/`RING_GAP` |
| FOCUS_RING_CLEARANCE | 12px | strip clip slack |
| FOCUS_SCALE | 1.02 | |
| FOCUS_SIBLING_DIM | 0.5 | not shipped, ring alone carries focus (§4) |
| PROGRESS_HEIGHT | 3px | |
| Focus anim | 180ms in / 240ms out, bezier(0.2,0,0,1) | |
| Image fade | 150ms, network loads only | |
| Skeleton pulse | 2s, 0.85↔1.0 | |
| Fetch widths | poster 320 / backdrop 1280 / thumb 400 | |
| Accent | the chosen accent (docs/brand.md), default PISTACCHIO #A8CB6B | ring, progress, badge, primary button |

Structural rule for Compose: art boxes are fixed slots; focus growth applies to an inner
layer so siblings never reflow. Text blocks reserve fixed height regardless of content.

## Sync snapshot safety

Breadth, reconcile, delta, and collection walks share a completeness rule: a
consistent reported total must be reached; without a total, an empty page ends
the walk (a short page alone is insufficient). Repeated or missing item IDs,
inconsistent totals, failed fetches, and page-limit exhaustion abort completion.
Previously fetched metadata may update, but incomplete walks do not prune old
membership or advance the delta cursor. Breadth/delta/reconcile are bounded at
2,000 pages; collection walks retain their 100-page bound.

## Watch state from other clients

Played, unplayed, finished and partly watched changes made on another client
reach the mirror without a library edit, so delta sync can't see them and the
WebSocket only reports them while connected. One refresher per account mirror
closes that gap:

- **Triggers**: the warm startup pass (requested after Home's data is ready,
  never awaited), every WebSocket reconnect, the 5-minute reconcile timer, and
  the app returning to the foreground. Triggers coalesce, and the refresher
  runs one pass at a time, so a trigger during a pass costs exactly one rerun.
  A foreground or timer trigger within 30 s of the last pass is skipped;
  startup runs unless a pass already ran, and reconnect always runs. A parked account isn't
  refreshed on foreground.
- **Background**: while the app is off screen the reconcile timer and the
  server-version poll do no work. A tick that lands in the background waits
  for the return, then the timer restarts its full period; the return's own
  foreground pass is the only catch-up.
- **Pass**: Continue Watching (`/UserItems/Resume`), then an id-only walk of
  every played Movie, Episode, Video and Music Video under the snapshot rule
  above. The pass then compares the server's played and resume sets with the
  mirror's played and in-progress rows, re-fetches only the rows that differ
  (plus their season and series, so unplayed counts follow) and writes them in
  one transaction. Items the mirror doesn't have are left to breadth and
  reconcile.
- **Guards**: Continue Watching rows (the launch's own refresh included), Next Up rows and
  re-fetched rows go through one guarded write. A failed or incomplete walk
  writes no re-fetched rows. A row changed after the pass started is kept. An item stays protected from the moment its
  playback session opens until the server has its final Stopped report; if the
  stop retries give up or the app is killed first, the server's state wins on
  the next pass. The pass waits for initial sync and yields to playback
  (docs/18 §2.1). A changed episode asks Next Up to refresh.
- **Finished watches**: a stop inside the end window (§1 grace windows) is
  reported as a Stopped at the item's runtime, so the server marks it played
  in that one request; there is no follow-up mark played.
- **Ordering**: the newest action on an item wins. Mark watched/unwatched
  pauses the item's pending Stopped, waits for one already on the wire, and
  cancels it once the mark succeeds; a failed mark lets the Stopped resume
  retrying. "Newest" is per user: another account's play or mark of the same
  item leaves it alone. Playing the item again cancels its older Stopped retries (the new
  session's start resets the server's played flag anyway). A cancelled session
  may linger in the server's "now playing" list until the server's own idle
  cleanup.
- **Dead sockets**: the WebSocket closes itself after 2 × the server's
  `ForceKeepAlive` interval + 10 s without a text frame (130 s at the default
  60 s), so a session the server dropped silently reconnects and triggers a
  pass.

## Several versions

A server from 12 on lists a title once however many versions (cuts, resolutions) it has, but
Continue Watching and Next Up name the version last watched, under that version's own id.

- **One row per title.** A list entry for another version is applied to its title's row and never
  stored as a row. An unknown version is looked up in the background and both lists are read again
  once it is placed; the other entries land meanwhile.
- **One owner of the spot.** On such a title the resume position, the version it belongs to and
  that version's length move together. Only Continue Watching, a play on this TV and a clear write
  them. Item answers and change events carry the title's own spot, so theirs is ignored. Next Up
  picks a version only while there is no spot. A complete Continue Watching list clears the titles
  it leaves out, and a played flip clears at once.
- **A play belongs to its version.** Progress and stop give the spot to the version that played,
  and that version's length, not the title's, decides when the watch is finished. A finish or a
  mark leaves no version active.
- **One length.** While a version is active the title's length is that version's everywhere: Continue
  Watching, progress, time left, sorting, its page. The title's own length returns with the finish or
  mark.
- **Labels.** Home's hero, QuickView's open row and the library readout end their line with the active
  version's name and the count ("Remux · 4 versions"), the count alone with none active or a name not
  learned yet, nothing with one version. They read the mirror only, and a one-version row never looks
  a name up. A movie or episode page puts the count alone after year and length; the mirror's count is
  there at first paint, and without one (a server before 12) the page's own request brings it.
- **The page describes the active version,** or the title's own with none active: its tracks, container,
  size, length and what Play does with it (docs/18 §6); the player's stats
  and scrub tiles are those of the version playing. One the server never probed has no tracks, so the
  title's stay; one whose tiles the server has not built yet has no scrub preview.
- **A new version count** forgets which versions the title had, and a version picked without a spot;
  the next Continue Watching pass places them again, so one moved elsewhere takes its spot along.
- **Play** asks for the version the spot belongs to. With no version active, a Play pressed in the
  app opens the picker; on a server before 12, which never names one, it always does. External,
  remote, group and automatic starts never ask and get the server's choice or, in a series, the
  version below. A launch by a version's
  own id plays that version, reported under its title.
- **The next episode keeps the version.** A start that names no version and has none active takes the
  one named like the last version chosen in its series, from the reply that lists them all; it asks
  nothing more. No such name, one the server never probed, or one that needs a transcode when the
  server's choice plays directly (and no cap transcodes anyway) leaves the server's choice, and the
  name stays for the episode after, unless Next Up has named a version for it by then: Play plays what
  the label says. Only a version picked, stored or launched by its id replaces the name, once it plays.
  It outlives an account switch, as playback does; a preload uses it only while a video plays.
- **The picker is only UI.** Opening it, looking and Back reach neither player, PiP, music nor
  group; a pick is what starts playback. A new press, a player start, leaving the app or an account
  change closes it. It opens at once and its heading says loading, the count, or that loading failed.
  A Play press on a title the server has since cut to one version just plays it.
- **What the picker shows.** Its heading counts the versions and says how many resume, and where. A
  row says picture and main sound ("4K HDR10 · English EAC3 7.1"), never a file or server name; rows
  that read the same add the first of length, video codec and size that differs among them. The dot
  and the opening focus are the active version's; with none, focus opens on the first row. At most
  four rows show, the counts above and below saying what is out of view. Below them is what the
  focused version holds: picture, up to three sound tracks (the main one first, the rest summed up by
  language), subtitles by kind, the file and its server name verbatim, and what Play does with that
  version alone, worded as its page would (docs/18 §6). Under large system text the rows grow, and the lines that
  no longer fit are left out from the bottom up, never what Play does. One the server never probed says so and still
  plays. All of it comes with the page's one request.
- **Another length starts over.** A version more than 5 s longer or shorter than the spot's own
  starts at 0, and its details say so; an unknown length keeps the spot.
- **A version of the title already playing** is a new play when it is not the one playing; the same
  one only expands the mini player.
- **A deleted version** falls back once to the server's choice, only when the version was our stored
  one: a version a caller named fails instead.
- **Libraries without such a title** run none of this: the first one seen turns it on for good.
  Before 12 the server lists every version as its own item, so nothing changes there. A server
  upgraded to 12 gets one full resync.
