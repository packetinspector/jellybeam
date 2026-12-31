# 32 — QuickView

Status: **in progress.** The second Home layout under docs/25, built around
what the viewer is in the middle of. During its preview it is reached from the
side menu, not from the Settings › Home picker (§2).

Assumptions every rule here depends on:

- One person per account; the app has no profiles.
- A viewer is in 4 to 8 shows and 0 to 2 movies at a time.
- Rows go down the screen, not across; little horizontal scrolling.
- Plain wording: never "Finish series" or "Start over".
- **No play counts.** Only the played flag, the resume position and
  `last_played_date` are read. `items.play_count` is never read for any
  QuickView output.
- **No air dates.** Nothing depends on upcoming episodes.
- **No `date_created` as a date or a count.** The server's "date added"
  behaviour is configurable and unknowable from the client, so the date an item
  was added is never shown, bucketed into days, or counted ("N this week",
  "new since"). It is used only to order newest first, exactly as Classic's
  Latest shelves are (docs/07 §1).
- Spoilers are not a concern here; the viewer already picks thumbnail types.

## 1. The screen

The canvas is 1920×1080 px, 1 dp = 2 px; content starts at x = 80 px. Top to
bottom: the top bar, **In progress** (the board), the caught-up line, **New on
your server**, **Your libraries** (the ledger). The Shuffle chooser is a side
panel over the right edge.

### 1.1 Top bar

- The wordmark at the left (shared with Classic, `ui/home/common/`).
- At the right: **Shuffle**, **Search**, then the clock (when Settings › Clock
  is on).
- A solid band 124 px tall in the frame colour. Content scrolls under it.
- Shuffle reads "Shuffle" until first used, then "Shuffle · {source name}",
  the name verbatim from the server.

### 1.2 In progress (the board)

Heading "In progress", caption "LAST WATCHED FIRST".

**Rows.** The board is the server's Next Up (mirrored, `meta.next_up_ids`)
plus Continue Watching, **grouped by show**:

- One row per series that has a Continue Watching episode or a Next Up
  episode. The row shows the part-played episode if there is one, else the
  series' Next Up episode. Only episodes and movies make rows; other kinds in
  Continue Watching stay on Classic.
- One row per movie in Continue Watching.
- After an episode finishes here, the server's Next Up can lag the local
  watched mark. Until its next refresh, the row stays, without a play button
  (Random episode and All episodes only), so focus never jumps to another
  show. This covers a show whose row came from Continue Watching too. With
  Settings' rewatching on, a watched Next Up episode is an ordinary Next row.
- Order: newest `last_played_date` of the series' episodes (or of the movie),
  newest first. This differs from Classic, which shows the two lists apart.
- **Cap: 8 rows.** Past the cap, the oldest rows are dropped, never paged.

What Next Up means is the server's rule, never re-derived. On the dev server
(JF 12, probed 2026-11-24) Next Up is the episode after the **furthest**
played episode of the series, not after the most recently played one: jumping
forward is followed, jumping back is not. QuickView shows what the server
says; Classic shows the same episode.

**Started and watched** follow the grace windows everywhere on this screen
(docs/07 §1, `watch_grace`): anything stopped inside the start grace (under
2 min, or 20% of a short runtime) is not started, so a movie stopped after 90 s
is still new; anything stopped inside the end grace (a movie's last 10 min,
an episode's last 2 min) counts as watched.

**Skipped episodes** are the row season's non-virtual episodes before the
row's episode that are neither watched nor in progress. They are computed in
the core for drawing only, and the app never marks them watched.

**A closed row**, 96 px tall:

- A 128×72 thumbnail (the series' 16:9 art by the Resume art setting's chain,
  docs/07 §1); MOVIE label for movies.
- Title, then a second line: "Resume S7 E17 · 12m left", "Next S7 E10", or
  for a movie "Resume · 1h 2m left · ends 10:43 PM".
- A compact episode map, 380 px wide (§1.4), with its label under it.
- The fact line (§1.5), and at the right edge when it was last watched:
  "TONIGHT", "YESTERDAY", "{n} DAYS AGO" up to 6, then a short date in the
  TV's locale. From `last_played_date` only.

**The focused row opens in place** on a PANEL background with a HAIRLINE
outline. Only the focused row opens. Each row kind has one fixed frame ("F1
wide"): a show's is 357 px tall, a movie's 240 px (it has no season map).
Positions are px from the content box (12 px in from the left, 28 px from the
right); show / movie where they differ:

- A **2:3 poster** at x 0, 24 px from the frame's top and bottom: 206×309 /
  128×192. A show uses the series poster; a movie its own.
- The title (32 px) and fact line (24 px) at x 238 / 160, top 100 / 24.
- The **season map** (§1.4, shows only): the score at x 910, top 24; the
  season columns from x 1090, top 22; the counts line at top 140.
- **This season's episode map** at x 910, bar top 196 / 33, 810 px wide (a
  movie's one bar), with a caret over the episode the focused button would play
  and its 24 px label 8 px under it. The label ends at least 18 px above the
  buttons, so a focused button's ring never touches it.
- At most **five buttons** in one row (§1.3) at the title's x less 12, top
  272 / 156. Every button has a glyph (§1.3). Left and Right move between
  them; the caret follows.
- The last-watched date at the bottom right, level with the buttons (20 px
  GRIGIO).

**The caught-up line** sits under the board: "CAUGHT UP · {name} · {name}".
A series is caught up when one of its episodes was watched within the last
W days (W = 30, or the Next Up cutoff setting when that is shorter), it has no
episode in progress, and the server's Next Up holds none of its episodes. This
is decided before the cap, so a show dropped by the cap is never "caught up". At most 6 names, newest
first, each verbatim. Not focusable: these shows are reachable from the
libraries. Hidden when empty.

**Empty board.** With no rows and no caught-up shows, the board shows one line,
"Nothing in progress. Pick something below.", and focus starts in New.

### 1.3 Buttons on an open row

| Row state | Buttons, in order |
|---|---|
| Series, episode part-played | ▶ Resume E{n} · {time} left (primary) · ↺ Restart E{n} · ⏭ E{n+1} · {runtime}m (if in this season, unwatched) |
| Series, next episode unstarted, no skipped | ▶ Play E{n} · {runtime}m (primary) · ⏭ E{n+1} · {runtime}m (if in this season, unwatched) |
| Series, with skipped episodes | ▶ Play E{n} · {runtime}m (primary) · ⏭ E{s} · skipped, for the first two skipped |
| Series, waiting for Next Up | (no play button) |
| then, for a **favourited** series or one with 2+ watchable seasons | ⤨ Random episode (glyph only, its name kept for accessibility) |
| then, always for a series | ≡ All episodes, always last |
| Movie in progress | ▶ Resume · ends {time} (primary) · ↺ Play from the beginning · ≡ Details (last) |

- At most five by construction.
- After any play button, focus returns to the row's first button; All
  episodes and Details keep their place for the return from Detail.
- Restart and Play from the beginning start at 0; Resume starts at the saved
  position; Play starts an unstarted episode. Playback is the same launch
  Classic's hero uses, with normal autoplay after.
- Random episode plays a uniformly random non-virtual episode of that series,
  at its saved position, through the same core function as Shuffle (§1.8).
- All episodes opens the series' Detail page, which lands on the season of its
  next or resume episode (docs/11); Details opens the movie's.
- Labels use the episode number within its season; `{runtime}` is whole
  minutes, rounded up; a missing runtime drops the " · {runtime}m". Times
  left read as the app's cards do ("12m", "1h 2m").
- "ends {time}" is now + remaining runtime, in the TV's 12/24-hour format,
  with "+1" when it ends after midnight (as Detail's readout).

### 1.4 Episode map

**Season map** (open row, x 910 to the right edge): a score on the left: the show's
watched share in large PANNA type, never 0% or 100% unless exactly so, over
"{w} OF {t} / EPISODES" (20 px mono; non-virtual non-Specials episodes shown watched, never
`play_count`). Beside it, for more than one watchable season, twelve
bottom-aligned 45 px slots, 8 px apart, 100 px tall: one column per season, height by episode
count (the longest is full height, a floor of 30 px), filled from the bottom
in PANNA-2 by the share watched over UNWATCHED, the row's season ringed 3 px in
the accent, no text on a column. The window shows one season behind the row's,
then ahead; near the end it slides back so all twelve are real seasons; twelve
or fewer seasons sit left-aligned. Under them one 24 px line on every
multi-season show: "Season {c}" in bold accent from its column's left edge;
"◀ {c − 1} earlier" ending 20 px before it (not on season 1); "{N − c} more ▶"
ending at the window's last column, never starting within 300 px of
"Season {c}", hidden on the last season and while the row's season is in a
full window's last three columns. Specials and all-virtual
seasons are left out. The core computes the window, counts and score.

**This season:** one tick per non-virtual episode, up to 40. Above 40, ticks
are bins of `ceil(n / 40)` episodes, each shaded by its share played and
outlined (hollow) when it holds a skipped episode. A part-played episode shows
its progress as an accent fill inside its tick. Played ticks are PANNA-2,
unplayed UNWATCHED, hollow ones a 2 px PANNA-2 outline; on the open row ticks
are 22 px tall, 6 px apart up to twelve and 4 px above, under a 22 × 12 px
caret whose top sits 17 px above them. Label "S{s} · E{n} OF {count}", plus
" · EACH TICK = {k} EPISODES" when binned and, on the open row, " · {u} TO
WATCH" (24 px PANNA-2). A part-filled bin is drawn as two rectangles, never
a gradient (docs/brand.md).

`{count}` is what the mirror holds for the season.

A **movie** shows one bar: position over runtime, labelled "{m} MIN IN OF
{runtime}".

### 1.5 Fact line

One short phrase per row, from mirrored fields only; a title with several versions adds its label
(docs/07 Several versions):

| Row | Fact line |
|---|---|
| Part-way through a season | "8 to watch in season 7 · about 2h 50m" (the season's non-virtual episodes not shown watched, skipped ones included; the sum of their remaining runtimes) |
| Provably the last episodes | "4 left · then the show is over" |
| With skipped episodes | "19 to watch in season 5, 3 of them skipped" |
| Movie | "{year} · {runtime}" (the time left is already on the row) |

**Finishable** — the show is over after this season only when all of these
hold: the series' status is "Ended", this is its last non-Specials season in
the mirror, and the season has no virtual episodes. Air dates are never used.
"About" totals round to 10 minutes; a season with an unknown runtime drops
the " · about …" half.

### 1.6 Recently added

Heading "Recently added", caption "NOT STARTED YET · NEW EPISODES OF YOUR
SHOWS ARE IN THE LIST ABOVE". It is deliberately not a row of cards that looks
like the board.

- Two groups side by side, "NEW MOVIES" and "NEW SHOWS". A new movie has
  `played = 0` and no saved position. A new show is a series none of whose
  episodes is played or part-played. New episodes of a show being watched
  never appear here; they surface on the board.
- Up to **four** poster cards per group, newest first (the Latest order:
  `date_created` descending, non-virtual only), then a **More** card,
  "MORE MOVIES" / "MORE SHOWS", which opens the All movies / All shows page
  (§1.9) newest added first and unwatched. No counts.
- Under each poster: its runtime ("2H 29M") or season count ("2 SEASONS").
- **The info line** under the cards shows the focused card's title and facts,
  and when it would end if started now: "MOVIE · 2H 29M · ENDS 11:10 PM", or
  "SHOW · 1 SEASON · 8 EPISODES · E1 ENDS 10:30 PM". While focus is
  elsewhere the line is blank, keeping its height.
- Hidden libraries are excluded; the section hides when both groups are empty.

### 1.7 Your libraries (the ledger)

Heading "Your libraries". At its right, under the caption
"PICK BY HOW LONG YOU HAVE", two counted chips and Movie night:

| Chip | Contents |
|---|---|
| Under 30 min | not-started, non-virtual episodes and movies with runtime under 30 min |
| About an hour | the same, 45 to 75 min inclusive |
| Movie night · ends by {time} | the All movies page (§1.9); no count |

A band chip counts its list's cards (one per show, §1.9) and opens it; a count
of 0 is dimmed and skipped by focus. Movie night shows while a visible movies
library holds a movie. Its {time} is the first :00/:30 mark at least two hours
out on the local clock, re-read each minute; OK opens the Movie night page set
to Unwatched and ending by that time, other saved filters kept. Under the
chips an info line says what the focused chip lists ("Shows with unwatched
episodes under 30 min, and short movies · newest added first"; Movie night
names its time and that the next page filters); blank, at the same height,
elsewhere.

Then one row per visible library, in server order (Channel and music views
skipped):

- the library name verbatim, mono, accent ink;
- the item total (movies; series for a shows library);
- a watched bar: "892 WATCHED · 312 NOT" for movies, "14,220 EPISODES ·
  38% WATCHED" for shows (non-virtual episodes);
- a fact line: "{n} in progress" (its items in Continue Watching), or, with
  none, "{n} unwatched".

A collections (boxsets) library hides its watched bar and lists its first
collection names instead. OK on a library row opens that library on top of
QuickView, with its own remembered sort and filter (docs/16 §5); Back returns.

### 1.8 Shuffle

**OK on Shuffle always opens the chooser**, with the last source focused, so
the last source is two presses away. The button's label shows the last pick;
only the source name is shortened when long.

The chooser is a side panel 660 px wide on PANEL with a HAIRLINE left edge:
"SHUFFLE", "Play something random from…", "Your last pick is already selected,
so it's two presses next time." Then one row per source: a kind label
(FAVORITES, COLLECTION, GENRE), the name verbatim (favourites read "Favorites"),
and its counts ("4 SHOWS · 3 MOVIES"; a zero part is left out). Footer "OK PLAYS · BACK CLOSES".

- **Sources** are read when the chooser opens, not on every refresh: favourite
  series and movies (one row, when any); every collection, and every genre, with
  at least one pickable title: a series that has a non-virtual episode, or a
  non-virtual movie. Counts count only those titles.
  Ordered by kind as listed, then by name. Hidden libraries are excluded.
- **The pick is uniform over titles, then over episodes:** one title
  uniformly from the source, where a movie is one title like a show. A movie
  plays from the start, never resumed; for a series, one non-virtual episode
  uniformly from it, played at its saved position. One core function serves
  Shuffle and the row's Random episode, which picks from its series only.
- **One pick at a time.** A second OK while a pick runs does nothing; Back
  closes the chooser and drops the pick.
- **After a pick** the chooser closes, the pick plays, and the source is
  saved for the signed-in account (`QuickViewSettings.shuffle_sources`, keyed
  by the account's mirror key). Each account remembers its own. If the saved
  source no longer exists, the label falls back to "Shuffle" and the chooser
  opens on its first row. A pick that finds nothing reloads the list.
- No sources at all: the Shuffle button is hidden.

### 1.9 Lists the sections open

Each list opens in Library as a pseudo-view, as Favorites does
(`quickview_list_view`, ids `quickview:*`): the All movies or All shows page,
or a band chip's contents. A band list shows one card per
show (its count pill = that show's episodes in the band; OK opens Detail) and
movies as themselves, newest added first. The core serves each population
through the grid queries, leaving hidden libraries out, with one fixed order
and no sort or filter strip. Its title is the section's label; it refreshes
on any library change.

**All movies** and **All shows** are the exception: cross-library pages (every
non-virtual movie, or series, of the visible libraries of that type, any watch
state) with Library's full sort and filter strip and saved prefs. More opens
one newest added first and unwatched; Movie night opens All movies under its
own title. All movies adds an **Ends by** filter (docs/16 §2.2): the remaining runtime
must fit before the chosen time. Its options are the next six :00/:30 marks
from an hour out; a time already passed counts as no filter.

### 1.10 Focus and D-pad

Follows docs/15.

| Zone | Up | Down | Left | Right | OK | Back |
|---|---|---|---|---|---|---|
| Top bar | — | first board row, first button | previous button | next button | Shuffle: open the chooser. Search: open it. | first board row |
| Board | previous row; from the first row, the top bar | next row; from the last row, New | previous button; from the first, the drawer | next button | run the focused button | to the first button; on the first row's first button, leaves QuickView |
| New | the last board row | the ledger chips | previous card; from the first, the drawer | next card | open the title; More opens the list | the first board row |
| Ledger | from the chips, New; from a row, the row above (the first row goes to the chips) | the next row | from the first chip or any row, the drawer | the next chip | open | the first board row |
| Chooser | previous source | next source | close | — | play from it | close |

- **Opening a row** resets button focus to its first button, so "Down, then
  OK" always plays the next thing.
- **The view scrolls** so the focused zone sits under the top bar, and so
  focus stays two closed rows above the bottom margin, showing what comes next.
  A row's focus asks for its open frame's height before it opens, so each move
  scrolls once: a second scroll after the growth would jump for a frame on a TV
  with animations off.
- **Initial focus** is the first board row's first button; with an empty
  board, New's first card.
- **Focus restore** on return from Detail or playback goes through the shared
  `FocusMemory`, keyed by identity: the show for a row, the item for a New
  card, the library for a ledger row. What left falls back within its zone: a
  row to the first row; a New card to its group's first card, then the other
  group's; a chip that dropped to zero to the next counted chip, then the first
  library; a library to the first library, then the chips; past that, the
  initial-focus chain.
- Closing the chooser returns focus to Shuffle.

## 2. Where it plugs in (docs/25)

| Piece | Value |
|---|---|
| `HomeLayout` variant | `QuickView`, on disk `"quickview"` (fixed once shipped) |
| `HomeSnapshot` variant | `QuickView { home: QuickViewHome }` |
| Rust module | `core/ffi/src/home/quickview.rs`, using `blocks.rs` |
| Kotlin package | `ui/home/quickview/`, spec object `QuickViewLayout` |
| Strings | `res/values/strings_home_quickview.xml` |
| Settings | `Settings.quickview: QuickViewSettings` (`shuffle_sources`, per account), `#[serde(default)]` |
| Indexes | `IndexGroup::QuickView`, built on first use (docs/25 §4.8) |

**Preview entry.** During the preview QuickView is not in the Settings › Home
picker. The side menu has a "QuickView" entry directly under Home that opens
`Screen.QuickView`, whose content is `HomeLayout.QUICK_VIEW.spec.Screen(args)`.
So the drawer and `Screen` name the layout's enum value, never its package; the
boundary test (docs/25 §5.6) still holds. docs/25's switching machinery (§6.4)
is not needed until QuickView joins the picker.

**Links push.** Search, Detail, a library and a list open on top of
QuickView, so Back returns to it (the side menu's own picks still replace).
The preview screen emits no `home.*` startup marks; those belong to Home.

**Shared feed, no new watchers.** `QuickViewViewModel` owns one `HomeFeed`
exactly as Classic's does: the same change-event scheduler, sync polls,
`viewsState` and `isTop` gating. It lives in the `Screen.QuickView` entry's
store, so leaving the screen clears it and its feed. It never takes the
`LaunchWarmup` prefetch (that belongs to the first Home of a cold launch). No
collector, timer or app-wide work exists while the screen isn't open.

**Rust owns what, Kotlin owns how** (docs/25 §3). The core decides rows, their
order and cap, each row's episode, skipped episodes, the buttons and their
targets, the map's ticks and bins, fact kinds and their numbers, caught-up
names, New's cards, chip counts, library summaries, sources and the random
pick. Kotlin formats every string from that data and owns layout and focus.

## 3. Data

All from the mirror; the builder is local and synchronous (docs/25 §4.9).
Every new query has a query-plan test that fails on a full scan of `items`.
Indexes only QuickView needs go in `IndexGroup::QuickView`, built the first
time the screen opens. Until it and the Favorites and LatestWatched groups are
built, the record says `ready = false` and the screen shows its skeleton; the
build's `Refresh` fills it. A failed build leaves the queries running
unindexed for the session rather than a skeleton forever.

- Board: `resume()` and `next_up()` (the existing blocks), grouped by
  `series_id`; per-series newest `last_played_date`.
- Per board series: the row season's episodes (played, position, runtime,
  virtual) and per-season played/total counts (`season_episode_counts` gains a
  played column rather than a near-copy).
- Caught up: series with an episode played in the last 30 days, minus board
  series.
- New: not-started movies and series, newest first, 5 per group (4 shown, the
  fifth decides whether More shows).
- Ledger: per-library totals and watched counts; three runtime-band counts.
- Shuffle: sources with series and movie counts; the random pick reads one
  source's title ids, then, for a series, its non-virtual episode ids.

## 4. Verification

Rust (`quickview.rs` and `media-cache`):
- Board grouping, order and cap of 8; a series with both a resume and a Next
  Up episode is one row showing the resume episode; movies.
- Skipped resolution; the §1.3 button table, every row state and truncation.
- Ticks at 10, 40 and 41 episodes; bins at 260 (bins of 7).
- Finishable only when §1.5's three conditions hold.
- Caught-up classification and its 30-day window.
- New membership (a series with one part-played episode is not new).
- Runtime bands at their boundaries.
- Shuffle sources and counts; the uniform-over-titles pick with a seeded RNG
  (a movie from the start);
  the fallback when the saved source is gone.
- A high `play_count` changes no output.
- `date_created` reaches no output field; it only orders.
- Query-plan tests; the settings round-trip for `"quickview"` and the
  unknown-value fallback.

Kotlin:
- ViewModel mapping and extractor tests; the boundary test.
- Focus-map tests for §1.10.
- String formatting: when-labels, ends-at times, durations.

Device (release APK, emulator):
- The feature plan's acceptance rows: entry from the drawer, each zone's keys,
  each button kind playing the right episode at the right position, Back, an
  empty board, an empty New, the chooser's open, close, pick and fallback.
- The dev-server request log shows no request from QuickView beyond playback
  and the existing refreshers.
- Cold start and Home `dataReady` unchanged with QuickView never opened.
