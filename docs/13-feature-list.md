# Jellybeam TV — feature list

## Shipped

**Brand & identity** — the Jellybeam identity throughout: adaptive launcher icon
(a flat vector mascot on its own dark ground, with the face cut out, so
launchers that redraw app tiles, such as Plume with colour icons on, show it as a
green tile, and Android 13+ themed icons get a clean silhouette) and the Google TV
banner; the header lockup on every top-level screen (mascot beside the
two-tone wordmark, `Jelly` in Panna and `beam` in Pistacchio, kerned only
between the y and the b, in Bagel Fat One -- a face used for that word and
nothing else); the About header; and the UI-state mascot on screens with no
content only -- Home with a reachable server and empty libraries (one factual
title and body plus a `host:port │ N LIBRARIES │ 0 ITEMS` strip, no button),
Search with no matches, and the Quick Connect pairing code -- never over
posters, backdrops, video or a populated shelf; on launch, a system splash
(Android 12+ SplashScreen, Notte background and the painted mascot) hands off
immediately, with no cross-fade, to a Compose launch screen -- mascot, rayed
wordmark, and a status line naming the saved server's host, or reporting it
unreachable, while the session resolves; on a cold start it stays up to 1 s
more for Home's first data, so Home appears finished instead of flashing its
loading skeleton.
<!-- verified: app/src/main/res/mipmap-anydpi-v26/ic_launcher.xml; app/src/main/res/drawable-v26/ic_launcher_foreground.xml; tools/launcher-icon/check.py; app/src/main/res/drawable-xhdpi/banner.png; app/src/main/kotlin/tv/jellybeam/ui/theme/JellybeamWordmark.kt; app/src/main/kotlin/tv/jellybeam/ui/theme/JellybeamLockup.kt; app/src/main/kotlin/tv/jellybeam/ui/home/HomeScreen.kt EmptyLibraryState/HomeMasthead; app/src/main/kotlin/tv/jellybeam/ui/common/EmptyStateFormat.kt; app/src/main/kotlin/tv/jellybeam/ui/search/SearchScreen.kt SearchNoResults; app/src/main/kotlin/tv/jellybeam/ui/signin/SignInScreen.kt quick connect column; app/src/main/kotlin/tv/jellybeam/ui/settings/AboutSection.kt; app/src/main/kotlin/tv/jellybeam/ui/launch/LaunchScreen.kt; app/src/main/res/values/themes.xml Theme.Jellybeam.Starting; app/src/main/kotlin/tv/jellybeam/MainActivity.kt installSplashScreen, holdLaunchForHome; app/src/main/kotlin/tv/jellybeam/data/LaunchWarmup.kt awaitHome -->

**QuickView (preview)** — a second Home, opened from the side menu entry
right under Home (docs/32): one row per show or movie you are in the middle
of, grouped by show from the server's Next Up and Continue Watching, newest
first, at most eight; the focused row opens in place with a season map (the share of
the show watched as a score, beside up to twelve season columns that slide with your
season, with "Season N" under yours and "◀ N earlier" / "N more ▶" counts), this
season's episode map (one tick per episode, bins past 40, skipped episodes
hollow, a caret over what the focused button plays) and up to five buttons --
Resume, Restart, the next episode, skipped episodes, Random episode (a
shuffle icon) for a favourite show or one with two or more seasons, All episodes, or Details on a movie, every button with its icon; the open row shows the poster in one fixed frame per kind (a movie's is shorter, with no season map) and scrolls once per move; a fact line says how many of the season are still to watch and, only when
it can be proven, that the show ends; a caught-up line names shows finished in
the last month; Recently added shows not-started movies and shows, newest
first, with "ends at" times, and More opens the All movies or All shows page
(every one across libraries, with the full sort and filter strip) newest first
and unwatched; Your libraries shows
each library's size and how much is watched, with two length chips (Under
30 min, About an hour) whose lists show one card per show with its fitting
episode count, newest added first, and a Movie night chip ("ends by 11:00") that
opens All movies, unwatched and finishing by then, with an Ends by filter; an
info line says what the focused chip lists; Shuffle plays a
random movie (from the start) or episode from your favourites, a collection or
a genre, uniform over titles (a movie weighs as one show), and remembers the
pick per account. No added-on dates or counts are
shown anywhere, and nothing runs until the screen is opened.
<!-- verified: core/ffi/src/home/quickview.rs; app/src/main/kotlin/tv/jellybeam/ui/home/quickview/; app/src/main/kotlin/tv/jellybeam/ui/library/LibraryViewKind.kt; app/src/main/kotlin/tv/jellybeam/ui/nav/NavDrawerHost.kt -->

**Browsing & library** — mirror-backed instant browse everywhere (local SQLite
mirror, no server round-trip for navigation; the library list in the menu follows
server changes live, and a library's sort and filter choice is saved even if you leave
right after changing it); Home shelves (resume, next-up,
favorites, latest, per-library visibility; a music library's Latest shows one square card per album,
OK opens the album and the remote's Play plays it, or pauses and resumes it when it is the album playing; a user-set shelf size caps every row, a row whose newest card changes jumps back to its start so new titles show at the left (the row you are on does too while it sits at its start, focus staying on your card; scrolled along, it keeps your place),
and Next Up never repeats a Continue Watching title and moves on as soon as an
episode is finished or marked watched, here or on another device; watched, unwatched and
partly watched changes from other clients show after a launch, a return to the app, a
reconnect, or within 5 minutes while open (docs/07); a show's unwatched-episode badge
counts its episodes as the cards show them, so it follows every watch change at once; grace windows keep a
2-minute sample out of Continue Watching and count a stop in the credits (last
10 min of a movie, last 2 min of anything else) as watched, Next Up included; a Home
setting picks the Continue Watching and Next Up art: the episode's own still
(default), the series' 16:9 thumb, or the 2:3 series poster, the last two
spoiler-free); Favorites (docs/16 §2.7):
a Home row of your favorite movies, shows, seasons, episodes and collections,
most recently played first, and a Favorites page under Home in the drawer while
any exist, the same sortable grid with a Type filter; a favorited episode shows
its series' poster with an S·E tag, and favorites set on another device land on
the next launch or reconnect; collection rows on Classic Home (docs/07 §1):
choose collections and their order in Settings › Home, per account, each a row
under Latest that ends in See all, optionally shuffled anew each day; library
grid (Page Up / Page Down, or the remote's Channel Up / Down rocker, move
focus by one screenful of rows in the same column, one screenful per press however fast -- library grids only, never Home, detail pages, or a plugin
channel's live folder-listing); Movies and TV Shows libraries sort and
filter in place (docs/16): a permanent summary line under the title names
the count, the active sort with its direction, and every active filter;
resting on a movie poster shows, in the header's empty corner, when it
would end if started now, when it was last played, and when it was
added, all from the mirror with no request; a movie's detail page shows
`ENDS 11:24 PM` beside its library name, following the 12h/24h setting;
Up from the top row opens a strip that pushes the grid down (sort by Name
using the server's sort name, so leading articles are ignored and numbered
titles run in natural order, Date added, Year, Runtime, Select flips direction; filter by a Watched chip
that cycles Any / Unwatched / Watched (judged by what the card shows, so a few seconds in still counts as unwatched and the last minutes count as watched), plus Has unwatched on TV Shows, by
Genre, by Years by decade, and on TV Shows by Continuing / Ended; Reset;
the strip closes as soon as focus leaves it); a permanent index rail on the right edge jumps
the grid live by letter, month/year, decade, or duration band (an empty library shows
`Nothing here yet`, and Left opens the drawer and Back leaves as usual); everything
is answered from the local mirror (genres and series status are now
mirrored) and sticks per library across restarts; series/season/episode pages
(duplicate-Season resilient, virtual/unaired episodes shown as non-playable
rows with airing status, junk Folder-as-season-child filtered; with Show missing episodes on, season chips part-fill for partly missing seasons and a dashed outline for seasons with nothing on the server, unaired episodes not counted); movie,
series and episode detail pages laid out as one flow (poster, two-line
title, metadata, actions, a four-line synopsis with a focusable MORE ↓ stop
that opens the full text as a panel, a one-line directed-by / written-by /
studio credit, the outlined spec capsule -- its audio cell carries an ATMOS or
DTS:X suffix in the accent tier when the default track is object-based, read
from the server's spatial-format field or, on servers that only say so in the
stream profile, from there; its last cell says what Play will do on this TV:
DIRECT PLAY, WILL TRANSCODE (with the reason, e.g. AV1) or, in amber, WON'T
PLAY (AV1) when the Quality mode is Direct Play or the server doesn't allow
this user to transcode, judged against the same device profile the server is
sent, for the version the other cells describe, docs/18 §6 -- and a fixed-width cast row whose
names and characters wrap to two lines before they truncate --
nothing overlaps however long the title, synopsis, or a cast name runs, and
nothing moves while the page loads: each region still waiting on its data -- eyebrow,
genre chips, credits, spec capsule, cast, Up Next, season chips, episode shelf --
holds its final size as a quiet pulsing skeleton and fades its content in; a
region that turns out empty collapses once, docs/11 §Loading state; a movie's
spec capsule sits just under its synopsis and credits whether or not it has a
cast; the credits line shows directors and writers as whole names with the
rest counted as "+N", dropping the studio first, so it stays one line however
many there are; art downloads run up to eight at a time per server on their own queue,
so cast portraits and the backdrop land together instead of in waves);
selecting a cast member opens a person page (portrait, name, birth and death
details, biography, "In your library" with their movies and series, and --
when Discover is connected -- "Not in your library" with their remaining
credits, omitted silently if Discover is unreachable);
collections are first-class: in the Collections library each collection is a
stacked card (its poster, or the first member's, with the next two fanned
behind it, an item-count badge, `N UNPLAYED` / `ALL WATCHED`
caption), and opens a collection page -- full-bleed backdrop (the collection's
or the first member's), `COLLECTION` eyebrow, name, `N ITEMS | N WATCHED |
years` line, a Play pill that continues with the first unwatched member (a
series continues at its next episode; `Play again` once everything is watched)
with the target and runtime or S·E underneath, and one row of member posters
in server order with watched checks, an `UP NEXT` tag and `Series · N seasons`
or `year · runtime` captions (docs/11 §Collection, docs/07 §2);
a `···` action panel at position two of every detail page's button row
(a 330dp side panel that pushes the page column over rather than covering
it; This title / Playback / Library groups under heading bands, never
scrolls, focus lands on the row the page state predicts; mark watched/unwatched for a movie, episode, series or season
with a one-time confirmation on the bulk marks; add/remove favorite; play
next unwatched, play from the beginning, play one random episode; go to
series from an episode; add to an existing collection; refresh metadata
for administrators; a Trailers & extras level listing a title's trailers and
special features (behind the scenes, featurettes, interviews, deleted scenes
and the rest) by the server's own names, each played from the start in the
player and never touching the title's resume point, Next Up or Continue
Watching -- rows that cannot apply are absent, counts and
episode numbers are shown as trailing subtext, and every action reports
with one toast; docs/19-detail-action-menu.md);
a Trailer pill at position three on movie pages when the movie has a
trailer something can play: its own trailer file in the player, else its
YouTube trailer in an installed YouTube app (docs/19 §1.6);
search (mirror-backed, live results as you type, grouped under a header per type in a fixed order --
Films, Series, Episodes, Artists, Albums, Songs, Playlists -- with art by type and song rows that play on OK and open the song menu on a held OK or Menu;
no matches names the library kinds searched; with Discover connected, Seerr
results follow in their own labelled "From Discover" section after a longer pause
(two characters or more; a hint above the field counts them while they are below the fold),
never delaying library results, minus titles the library results already show;
docs/14 "Unified search"); hidden libraries (per-library Home
visibility toggle); hide-watched-in-Latest; startup screen (Home or a chosen
library, stale id falls back to Home); password or Jellyfin Quick Connect sign-in
(an address typed without a scheme gets http://, and a failed attempt says what
went wrong in plain words -- not a valid address, server unreachable with the
reason, HTTPS not offered so try http://, the server's certificate refused
(no http:// advice), answered but not a Jellyfin server
with the HTTP status, or wrong username or password -- in a card kept on
screen above the Sign in button on a scrollable form; a saved token that the
server rejects is still the separate "authorization expired" path);
LAN server autodetection on the Sign In / Add Server screens (Jellyfin UDP
discovery, never a gate: manual URL stays primary; saved servers shown inert;
a server whose published URL omits its port advertises a dead address, so each
hit is probed and, on failure, replaced by the first reachable of `https://host`,
`https://host:8920`, `http://host:8096` and the same on the responder's IP);
multi-server/multi-account session persistence, instant account switching
(a video keeps playing on its own server, next-up included, while you browse
another, every server's library sync pausing until it ends; removing its account
stops it; an expired-token error prompts only for the
account it came from while you are using it, never for the one you switched
to),
add-server, in-place password/Quick Connect reauthorization of expired saved
accounts (preserving their mirror), automatic reauthorization routing when
playback discovers an expired token, and confirmation-gated server removal
(credentials and isolated local cache), with server/account names shown verbatim;
an optional per-account lock: a D-pad pattern of 4 to 12 presses, set on any account and
removed on the active one in Manage Servers, that a locked account must pass before it is shown
after a cold start, a return to the app, a drawer switch or a removal landing (a player or
picture-in-picture does not relock; the screensaver does), with the jelly mascot and no dots,
every press from the 4th checked in order (only the 4-press check counts a miss), the entry
reset after a 2 s pause, 12 presses or OK with a lasting "That's not the pattern", saved
30 s to 5 min waits after four free misses, Back always leaving, remote Play,
Watch Together and music unaffected, and Remove server as the way out when it is forgotten
(docs/33);
a user renamed on the server shows the new name at the next session check (launch,
account switch, or a return to the app), with no new sign-in;
Jellyfin server compatibility 10.11 through 12.x: every request authenticates
with the standard `Authorization: MediaBrowser` header, and the URLs handed to
the image loader and player carry the token as `ApiKey`, the only query form
Jellyfin 12 still accepts (12.0 removed the legacy `api_key`/`X-Emby-*`
methods; no `/emby` or `/mediabrowser` route prefixes are used); exit confirmation (double-press
Back on Home before quitting);
series pages open on the resume/next-up season (viewer's own season choice is
never overridden). A plugin channel library (`ViewKind.CHANNEL`, e.g. a
TVHeadend recordings library) shows in the drawer like any other library but
is browsed live, straight from the server rather than the offline mirror --
its content is never synced, so it is always current, including on return to
an already-open folder. Because a channel's folders/recordings have no art,
no runtime, and mostly identical names (a daily programme), the channel and
its folders (`ViewKind.CHANNEL`/`ViewKind.CHANNEL_FOLDER`) render as a
folder-listing instead of the poster grid: one full-width row per item,
alphabetical for a channel's own folders, newest-first for a folder's
recordings, each recording row showing its own date/time and (when the
server sent one) its per-episode overview as a second line, plus a played
checkmark, a RESUME tag, or a disclosure glyph. Its recordings play as Direct
Play through the server's static stream even when the server, having no
codec facts from the plugin, reports Direct Play as unsupported and offers
only a transcode; every single-file video kind (`Video`, `MusicVideo`,
`Recording`) gets the same Play/Resume action as a movie.
<!-- verified: app/src/main/kotlin/tv/jellybeam/ui/detail/DetailRegions.kt regionShow(); app/src/main/kotlin/tv/jellybeam/ui/detail/DetailSkeletons.kt RegionReveal; app/src/main/kotlin/tv/jellybeam/ui/detail/DetailScreen.kt; core/jellyfin-core/src/playback.rs is_codec_blind()/choose(); core/jellyfin-api/src/lib.rs stream_url() item-id path; core/ffi/src/types.rs ViewKind::ChannelFolder, LiveSort; core/ffi/src/object.rs live_children() sort mapping; app/src/main/kotlin/tv/jellybeam/ui/detail/DetailFormatting.kt OTHER_SINGLE_VIDEO_ITEM_TYPES; app/src/main/kotlin/tv/jellybeam/data/CoreGateway.kt liveChildren() doc comment; app/src/main/kotlin/tv/jellybeam/nav/Screen.kt screenForLibraryCard(); app/src/main/kotlin/tv/jellybeam/ui/library/LibraryViewModel.kt ViewKind.isLive branches/liveSortFor() in refresh()/loadNextPage()/onBecameTop(); app/src/main/kotlin/tv/jellybeam/ui/library/LibraryScreen.kt ChannelFolderList diversion; app/src/main/kotlin/tv/jellybeam/ui/library/ChannelFolderList.kt; app/src/main/kotlin/tv/jellybeam/ui/library/RecordingFormatting.kt --> Empty Home retains D-pad access to libraries and server management, including before the first titles arrive. A first sign-in keeps the loading skeleton until its first sync writes titles, so an empty library message appears only for a library that is really empty.


**Music** (docs/29) — a music library opens on its last-used tab (Albums the
first time): Albums, Artists, Songs, Playlists and Genres pills that switch on
OK, a sort strip with the count, the focused album's or artist's facts top
right, and an A–Z rail when the list is longer than a screen; every list pages
100 at a time. Artists shows album artists or all artists (performers credited
per track read `APPEARS ON n`); Genres are tiles named verbatim; Playlists
starts with a New playlist tile that names a new empty playlist in the side
panel and opens it. Album pages keep the cover, the spec capsule (codec, rate,
bit depth or bitrate) and the genre fixed while the tracks scroll, with disc
headers on multi-disc albums and focus on the playing track; artist pages show
Play all, Most played and the albums; song lists (all, favorite songs,
recently played, a genre) show PLAYS and when each was played or added;
playlist pages number rows by position and, coming back to one, show songs
added or removed from another screen. Reorder songs (a playlist's ···)
swaps the actions for a `REORDERING │ ▲▼ MOVE │ OK DROP │ BACK CANCEL`
banner: OK picks a row up (accent, indent, ↕), Up/Down move it, OK drops it
on the server and Back puts it back; a refused move puts the rows back and
names the song. Music plays in the background with its own player, gapless,
Direct Play by default: it keeps playing on Home, in other screens and after
leaving the app (with the system Now Playing card), and media keys control it
everywhere; starting a video stops it, starting music closes a video in the
mini player, and leaving the account that plays it stops it. A music bar sits
at the bottom of browse screens while music plays (art, title, artist,
progress, previous, play/pause, next; OK on the title opens Now Playing) and
never covers the focused card, on any screen; the nav drawer gains a two-line
Now playing entry while music plays; a Current dot marks the playing song
wherever it is listed. Now Playing shows the art, title, artist link, the queue strip
(focus it to seek), shuffle and repeat, the next song, when the song ends, the
Direct Play or transcode line, favorite (it stays set when the song comes
back), lyrics beside the art when the song has them (synced lyrics follow
the song), and Stop, which ends the music and clears the music bar (the bar has Stop too). Music left playing on a kept account keeps its art, line and source
name, but Now Playing hides favorite and ··· and a queue row offers no Go to
album, since those would act on the account now in use. The Queue screen shows the
playing song, what you queued and the rest of the source in the order that
will play; OK plays a row, a held OK or Menu offers Play next, Move, Remove
and Go to album, and Clear queue keeps the playing song. After 2 minutes with
no input, an ambient screen shows the art, title and artist
drifting slowly, cross-fading to a new spot on each new song; paused, the
sleepy mascot and `PAUSED │ m:ss` join them, and after 10 minutes paused it
lets the system screensaver take over. It starts on any screen while music is
playing or paused, never while a video plays, the app is in the background, a
dialog or menu is open or the keyboard shows; any key closes it and leaves you
on the same screen with the same focus.
Page or Channel Up/Down skip to the next or previous song on music screens,
Now Playing, the visualizer and the music bar. A ··· menu opened by holding
OK never acts on that same press.
Settings › Playback › Music shows Normalize volume (off by default) once any song
carried a loudness gain, and plays songs at the server's measured level.
**Visualizer** (docs/30): a Visualizer button on Now Playing opens a
full-screen visualizer in colours drawn from the chosen accent: ten
patterns (Bars, Radial, Waterfall, Kaleidoscope, Swirl, Fire, Phosphor,
Superscope, Ridgeline, Ripples) with trails and flowing colour
that follow the kick, snare, hi-hat, tempo and phrases. Patterns change by
themselves on a beat about every 30 seconds with a crossfade (Settings ›
Playback › Music › Change patterns automatically); Left/Right switch at once (the name
shows briefly and the choice is remembered), Up/Down go to the next or
previous song, OK plays or pauses, Back returns to the button; a short key
hint shows each time it opens. Flashes are limited to three a second, always. It follows the
song in time, freezes when paused, and shows "Visualizer needs decoded audio"
for passthrough audio. Settings › Playback › Music › Ambient screen picks Cover art or
Visualizer for the ambient screen. On devices without OpenGL ES 3.0 the button and Settings say it needs 3.0 and name the version the device reports; a user who never opens it pays nothing for it.
On Home, a music library's Latest is a shelf of square album cards, and the
remote's Play key plays the focused album; search groups Artists, Albums, Songs
and Playlists under their own headers.
Music items get the same panel as videos from their page's ··· or a held OK / Menu on any song row (albums, song lists, playlists, the Songs tab, search, the queue, Now Playing):
favorite in place, go to album or artist, play next, add to queue, Instant Mix, add to a playlist (the seven
most recently changed with a mark on those already holding the song, all playlists, or a new one named in
the panel), remove from the playlist it was opened in, and refresh metadata for administrators; the music bar
confirms queue and playlist adds for three seconds; Instant Mix (artist, album, playlist, song, genre list)
shows loading dots after 400 ms, Back cancels it with the queue untouched, a mix opens Now Playing, and an
empty or failed one says there is no mix yet; Most played shows each song's play count, and an
album's facts its play count.
<!-- verified: app/src/main/kotlin/tv/jellybeam/ui/music/MusicLibraryScreen.kt; app/src/main/kotlin/tv/jellybeam/ui/music/MusicLibraryViewModel.kt createPlaylist; app/src/main/kotlin/tv/jellybeam/ui/home/classic/ShelfAssembly.kt albumPlayKey; app/src/main/kotlin/tv/jellybeam/ui/nav/NavDrawerHost.kt Now playing row; app/src/main/kotlin/tv/jellybeam/ui/music/MusicMenuModel.kt buildMusicMenu InQueue; app/src/main/kotlin/tv/jellybeam/ui/music/MusicAlbumScreen.kt MusicPlaylistScreen/ReorderBanner; app/src/main/kotlin/tv/jellybeam/ui/music/PlaylistReorder.kt; app/src/main/kotlin/tv/jellybeam/ui/music/MusicArtistScreen.kt; app/src/main/kotlin/tv/jellybeam/ui/music/MusicSongsScreen.kt; app/src/main/kotlin/tv/jellybeam/ui/music/MusicBar.kt; app/src/main/kotlin/tv/jellybeam/ui/music/MusicNowPlayingScreen.kt; app/src/main/kotlin/tv/jellybeam/ui/music/MusicQueueScreen.kt; app/src/main/kotlin/tv/jellybeam/ui/music/AmbientLogic.kt; app/src/main/kotlin/tv/jellybeam/ui/music/AmbientHost.kt; app/src/main/kotlin/tv/jellybeam/ui/music/AmbientScreen.kt; app/src/main/kotlin/tv/jellybeam/player/music/MusicService.kt normalizationVolume; app/src/main/kotlin/tv/jellybeam/ui/settings/SettingsSections.kt playback/normalize_volume playback/ambient_screen; app/src/main/kotlin/tv/jellybeam/ui/music/VisualizerScreen.kt; visualizer/src/main/kotlin/tv/jellybeam/visualizer/gl/VisualizerEngine.kt; app/src/main/kotlin/tv/jellybeam/JellybeamApp.kt beforePlayback -->

**Navigation** — a left-edge nav drawer (Home, QuickView, Now playing while music plays, Favorites; LIBRARIES with every
library; a divider, then Discover when connected, Search, Watch together and Settings;
SERVERS with Manage servers, whose first action is Add server)
opens with D-pad Left from the first column of any screen and closes with Right or Back.
It opens on the page you are on, or on Now playing from a page with no row of its own, never
on the connected server.
The open drawer is 260dp wide under the screens' own logo header: one-line 15sp rows with a
line icon, the same rows and accent focus fill as the Settings rail, a dot on the page you are on and on
the connected server, and a dot at the end of Settings when an update is out; the list scrolls
ahead of focus the way Settings does. Library icons follow
the library's type (movies, shows, collections, music, music videos, home videos, books;
anything else a folder), never its name. A long name ends in "…" and scrolls once when
focused. With 5 or more libraries, the first 3 show and the rest fold into an
"N more libraries" row (Down from it reaches Discover in one press); OK opens them in
place, "Show fewer" folds them again, and every open starts folded. Its
closed edge is always visible as a menu spine: a thin non-focusable strip
with a centred chevron, so the gesture is discoverable without a focus
stop in the gutter, a coach mark, or any copy, and the open drawer widens
out of that same strip rather than sliding in over it (docs/07 §5). Never on Search or
during playback. Servers rows (and Manage Servers) read `user@Server Name`, using the name
configured on the server verbatim; until an account has been active once, its host stands
in, never the full URL.
<!-- verified: app/src/main/kotlin/tv/jellybeam/ui/nav/NavDrawerHost.kt accountDrawerLabel(); core/ffi/src/types.rs AccountInfo.server_name; app/src/main/kotlin/tv/jellybeam/ui/nav/MenuSpine.kt -->

**Discover & requests** — optional Jellyseerr/Overseerr integration: a
"Discover" side-drawer entry (shown only once connected) with Trending/
Movies/TV/Upcoming Movies/Upcoming TV shelves, paged Movies/TV grids with
sort (popularity/release date/rating/title) and genre filtering, live
Discover search (its own screen, and a section under the main Search results), and a title detail page (backdrop, genres, cast, critic/
audience scores, availability, Similar/Recommended shelves) with Request
and Request 4K (per-server quality-profile/root-folder picker when the
server exposes more than one option, TV per-season picker with already-
covered seasons shown inert), Cancel request, a "Go to library" shortcut
for titles already in the Jellyfin library (a failed request or cancel shows
its error and keeps both actions off until the title can be re-read; the
shelves and My Requests refresh in place after a request, reloading once
when you return to them; while a request or cancel runs its pills stay
focused but dimmed, and focus lands back on the pill that started it, or
the one that replaced it, once the dialog closes), and a My Requests page; connect
via Jellyfin login, Seerr local login, or an API key from Settings >
Discover. Trailer opens the YouTube link in an installed YouTube app
directly (SmartTube included; any other real handler otherwise, never the
TV's browser stub) and says so when nothing can play it. Zero impact on cold start (a local-only "is Discover configured"
check gates the drawer entry; no Seerr network call happens until the
Discover screen or its Settings section is opened) and fails open to an
inline message if the Seerr server is unreachable, never affecting Jellyfin
browsing or playback. Every Discover card list is de-duplicated before it
reaches a grid or shelf (a popularity-sorted browse can repeat a title on the
next page; a person's cast-plus-crew credits can repeat one), paging carries
on by itself past a page that added nothing, and My Requests keys its cells by
request id so one title with several requests shows each of them. A request
or cancel made on a title shows on Discover and My Requests when you go back,
and connecting or disconnecting reloads them; the request and cancel buttons
stay busy until the refreshed title is on screen (a second press does nothing),
a failed request or cancel shows its message beside the title with the buttons
still usable, and a failed Discover
search says search isn't available instead of "No matches". A Seerr
watchlist: the title page has an "Add to watchlist" / "On watchlist" pill
(dimmed while it saves, focus stays on it; a failure shows its message and
re-reads the title), and Discover opens with a Watchlist shelf, newest first,
whenever the list has titles. Up or Down into a Discover shelf lands on its first
visible card (the first card, or where you left that shelf scrolled), not the
card that happens to sit above or below. Both are hidden on API-key connections, which
act as the key's owner rather than you.

**Playback** — Direct Play by default, with an opt-in Quality setting
(docs/18): Direct Play never transcodes, plays every file this TV can play and refuses
the rest, by the same rule as the detail page's DIRECT PLAY label; Auto Direct Plays whatever this TV can decode and transcodes only
on local evidence (no declared decoder for the codec, the tolerate-levels
setting off, a software-only decoder, a decode error, or no supported track);
a decoder that fails mid-video restarts in place: once where Auto can transcode
instead, otherwise again only a minute of video further on (docs/18 §7);
20/8/3 Mbps presets transcode everything at that rate. The OSD's Direct Play line and
stats headline read TRANSCODE with the reason when one is active; Media3
ExoPlayer + Jellyfin's FFmpeg
audio decoder extension; HDR10/Dolby Vision passthrough as-is (playing an SDR title from an HDR mini player leaves HDR once, at the swap); Dolby Atmos
(EAC3-JOC) delivered intact — the spatial bitstream reaches the receiver
unmodified, so Atmos engages where other clients' paths lose it;
tolerate-mislabeled-codec-levels toggle (device-profile + player
decoder selection, default on); FFmpeg TrueHD/DTS/DTS-HD decoder preference
toggles (local renderer choice only, never affects Direct Play negotiation);
pure-black letterbox background; resume + progress reporting, crash-safe local
resume checkpoints; trickplay seek preview (the server's own thumbnail
tiles, region-decoded per tile so no sprite sheet is ever held as a bitmap;
Small / Medium / Large panel via Settings > OSD, default Medium);
chapter markers + chapter-jump transport (also on the remote: Page Up or
Channel Up jumps to the next chapter's start, Page Down or Channel Down to the
current chapter's start, or the previous chapter's when within 5s of it --
OSD hidden or visible, never revealing it; a centre flash names the chapter);
skip intro/credits/recap/preview/
commercial with per-type Ask/Auto-skip/Off (commercial defaults to Auto-skip),
Auto-skip shows an Undo toast (Select undoes it while the OSD is hidden; with the OSD up, Select acts on the focused control and Up focuses the skip pill); autoplay next episode with a countdown card whose
depleting rule and "IN {n}" numeral count down per frame to the exact hand-over
instant (dismissible, independent of OSD idle-fade); a "Still watching?" inactivity
guard (configurable: off, after N episodes, or after N hours with no input) that
replaces the countdown card with an explicit "Keep Watching" prompt once tripped
(Back stops), the same depleting rule and numeral counting down the answer timeout,
reset by any key press — Stop reports the finished episode normally, never starts or
marks the next one, and returns to its detail page;
track selection
(audio/subtitle) remembered per series, and per item for a movie, by language plus Forced/SDH, title and format (an "English" pick stays plain English even when an episode lists "English Forced" or "English SDH" first); a transcode starts on the remembered or preferred audio and subtitle, and a failed subtitle or audio switch during one keeps the current stream playing with a short notice; switching between subtitles a transcode already carries never restarts it, so it also works in watch-together;
Settings › Subtitles sets Subtitle mode (Default, Always, Only forced, Off) and Subtitle language (used by Always, which prefers the plain track over Forced or SDH), Settings › Playback sets Audio language (both list Any first, then languages A–Z by their shown name, wrapping in left-aligned lines);
subtitle mode Default/Always/
OnlyForced/None (OnlyForced keeps a burned-in forced track when a transcode hides the audio language; a remembered language matches whether the next episode ships it embedded, burned in or as a sidecar); subtitle styling (size, vertical position, text color, bold,
background opacity, or Android's system caption style); skip back/forward length presets (5/10/15/30/60s, default 10/10);
a subtitle delay control (a "Subtitle delay" row ends the picker's Subtitles section while a real subtitle is selected; Select hides the OSD and opens a top strip with the signed value, a direction line and a ruler, where Left/Right shift the cues by 50 ms (250 ms once held a second) up to 5 s either way, OK resets, Back returns to the video; kept per item for the app session, reset when another subtitle track is picked, and shown on the stats sheet);
on-demand playback-stats sheet with live pipeline stats (video/audio/subtitle
stream breakdown, buffered-ahead time, allocated buffer size, network estimate,
playback state, dropped frames, plus the source file's name/size); a separate, on-demand library-info panel for the current
title (episode/season identity, plot, air/premiere and library-added dates,
watch count and last-watch date, content/community/critic ratings when
available, genres, director/writer, studio, and runtime); one unified track-selector control for the shared
audio/subtitle picker listing tracks in the file's order, whichever decoder plays each (a row's label is the server's title or the language's name; its meta adds the format, Forced and SDH, e.g. `SRT · SDH`);
on the Direct Play setting, picking audio this TV can't decode keeps the current track and says so (docs/18 §3.1);
while a server transcode plays, the audio list is the source's audio streams, labelled as in Direct Play, with the delivered one selected, and picking another renegotiates the transcode with it at the same position, speed and play/pause state (refused in a watch-together group; docs/18 §3.1);
external playback orchestration through an exported PLAY intent or
`jellybeam://play/&lt;item-id&gt;` deep link (active server/account, resume semantics,
any UUID spelling treated as the same item the UI plays,
with an on-demand server lookup when the mirror has not cached the item yet),
optionally from the beginning or at a given time (`?from=start`, `?t=&lt;seconds&gt;` or the
matching extras); the same intent for the item in the mini player just brings it
back fullscreen (sent over the fullscreen player, it shrinks into the mini player like Home); an exported OPEN_DETAIL intent or `jellybeam://item/&lt;item-id&gt;` opens
an item's detail page (docs/05); a request still waiting (server not reached yet) when you leave the app is dropped, never played on a later return;
focus-dwell preload: sustained focus on a playable Home/hero/QuickView/library-grid/episode
card—or reaching its high-intent Play/Resume action—prefetches the playback
handshake, trimming press-Play latency, and re-arms itself while focus stays put
past the cache's lifetime (for about 2.5 minutes, then an idle screen stops asking); also fires for the next episode while the
autoplay countdown card shows and when you rest on the player's Next or Previous, and a same-item Play press joins an in-flight
prefetch instead of restarting it; an Auto-quality transcode started after the
prefetch skips one server negotiation; metadata only, toggleable, and bounded to one
cancellable request so browsing cannot build a speculative network backlog;
redesigned player OSD (spec of record: docs/12-osd-ux-spec.md, read from
source; docs/jellybeam-osd-handoff/ holds the design history) — glyph-only
control buttons with no containers, rings, or per-button captions (focus
reads as a color change alone), a thinned position scrubber (played fill +
chapter ticks, no buffered fill), and flat-tint info/stats sheets with no
blur; two density modes via Settings > OSD's "Minimal | Full" (default
Full) — Full adds a codec strip, an ENDS wall-clock readout, and speed +
stats controls; restructured control row (episode previous/next for
episodic content, resolved from the local mirror with one post-load server
fallback for newly/deep-linked items, a combined audio-and-subtitles button with a
non-default-track dot, a scrolling chapters menu when markers exist (numbered rows, real chapter titles wrapped underneath, opening on the playing chapter), and separate
library-info and playback-stats sheets); playback speed control, 0.5–2x
(Full mode, per-session only — not persisted across playback sessions),
ENDS-aware; server-configured item and series names shown verbatim; exact
stored video dimensions in playback stats plus crop-aware resolution tiers
in the codec strip; files that can't seek (e.g. MKV with no index) never restart from 0:00 on a seek -- skip buttons dim, a short "can't seek" notice shows, and skip pills, auto-skip and the Chapters button step aside; silent one-step hidden-OSD Left/Right seeking using the
configured interval, with no chrome reveal or unused thumbnail work on a
first press; holding Left/Right past 500ms enters hold-to-seek, a
continuous accelerating glide (6x/30x/120x tiers, then a duration-scaled
tier that crosses the whole file in ~8s) over a minimal traversal
bar/tile/chip surface -- Glide Seek with trickplay: the thumbnail stays on
screen through the whole hold, re-sampled at most ~7 times a second at any
speed and never blanking mid-gesture, with sheets prefetched one ahead in
the glide direction under a one-in-flight/one-queued budget so a VPN or a
weak TV sees the same pacing as a LAN -- committing exactly one seek on release without
touching autoplay, up-next, or watched state even at the end clamp;
routine sub-750ms decoder repositioning does not
flash a misleading network-buffering prompt; center transient flash on on-screen
transport actions; idle auto-hide (now 5s) with paused/panel-open exceptions and
a deliberate Back chain (close panel, hide OSD, then exit playback);
MediaSession publication while playing (TV system UI, global play/pause,
Assistant see and control the player); optional mini player (Settings >
Playback, default off -- spec: docs/17-mini-player.md): Back or Home during
playback shrinks the video into the system picture-in-picture window and keeps
it playing while you browse; playing anything else (in-app, PLAY intent, deep
link) swaps the new item into the same player and expands it; Next Up
autoplays inside the window; dismissing the window from the system UI or
exiting Jellybeam stops playback with a final position report, never a headless
player.

**Fast start** — container metadata is read through a small buffer, so a long MKV whose seek index sits at the end of the file reaches its first frame up to ~0.4 s sooner on a TV (docs/18 §5.3); after the first play, such a file's seek index is kept on the device, so later starts skip reading it entirely (docs/18 §5.4).
**Resilience** — passthrough audio no longer jumps ahead after a seek (Media3 with the upstream position fix, docs/06), so a skip never parks playback in an endless buffering state and the next item never stutters; an observe-only audio clock check logs any position that still runs ahead of what has played, the clock's drift rate once a minute and any change in passthrough support (numbers only, docs/18 §5.1); network-aware load retry policy riding out Wi-Fi radio stalls
(up to 90s of retries before surfacing an error); a Direct Play stream a proxy or router cuts off mid-file (e.g. during a long pause) reopens where it stopped instead of ending or switching to a transcode; an automatic buffer that starts each video at 15–60 s / 64 MB for a fast start, holds more after every time a slow stream runs dry (up to 8x), and never grows past what the TV's memory can hold, shown on the stats sheet as the buffer's cap (docs/18 §5.5); transcodes are bounded on the server's side (docs/18 §7): a failing server conversion is retried once and then reported, a burst of skips restarts the server's encode at most twice, a file whose streams end early stops asking the server once it runs dry and ends at the real end as a normal, watched end, a video that freezes with nothing loading gets one automatic re-seek and, if it is still frozen, stops with a message instead of spinning, video the TV can't decode ends with a message naming the codec instead of a black picture, and a software decoder's transcode is scaled to the size it can decode;
reconnect with backoff on transient network errors, frozen resume position
preserved across the interlock; transactional sync/sign-in (add-server and
view-snapshot writes are all-or-nothing, revoked-library cleanup on
snapshot refresh, and a reconciliation sweep never prunes an item that arrived while it was running); background library sync yields while a stream is playing so the network and SQLite stay with playback; folder and collection browse sort names case-insensitively like the library grid; serialized play-next transitions; per-profile codec
ceilings from a device-capability probe. The websocket connection that
feeds live mirror updates supervises itself with capped exponential
backoff and jitter, so a dropped socket (screen off, brief Wi-Fi loss, a
server restart) reconnects on its own with no app-level retry logic and no
Android lifecycle hook needed for correctness — every successful reconnect
triggers a resume+delta+reconcile pass that heals whatever changed while
disconnected. Switching accounts or removing the active
account stops that socket and its reconnect loop outright rather than
leaving it running in the background. Card art (Home, Library, Search, and
Discover posters) that fails to load retries on its own instead of showing
a blank/blurhash tile for the rest of that screen's life: bounded backoff
(up to three attempts, 2s/4s/8s) restarts automatically on a failed load,
plus one immediate retry whenever the app returns to the foreground. Art from the disk or memory cache appears at once with no fade and no placeholder flash; only art fetched over the network cross-fades in, and slower loads show the blurhash or pulse after a 250 ms grace. Static named fallbacks for missing artwork; loading pulses stop when image retries are exhausted, avoiding perpetual animation on incomplete libraries. The Home sync pill names the library being synced by its server-configured name with an item count ("Syncing Movies — 40 of 120…"), during the cold-start skeleton and for background syncs after it, and never shows a library id; it stays hidden while a video plays (the sync waits for playback, mini player included). Failed or cancelled initial library syncs release their syncing state and buffered-update waiters without recording a successful sync cursor.
<!-- verified: core/jellyfin-core/src/event_bus.rs EventBus::spawn/supervise (Backoff, USEFUL_CONNECTION_DURATION), EventBusHandle::shutdown; core/ffi/src/object.rs open_begin/build_bundle/open_finish, stop_event_bus and its callers dispose_account_reset/open_begin/open_finish/Drop -->
<!-- verified: app/src/main/kotlin/tv/jellybeam/ui/cards/CardArt.kt IMAGE_LOAD_MAX_RETRIES = 3, IMAGE_LOAD_RETRY_BASE_MS = 2000L, imageRetryDelayMs, CardArtImage's retryAttempt/retryToken LaunchedEffects; app/src/main/kotlin/tv/jellybeam/AppForeground.kt resumeCount, bumped from MainActivity.onResume; app/src/main/kotlin/tv/jellybeam/ui/discover/DiscoverPosterCard.kt SeerrPosterArt (same recipe) -->


**Accounts** — each account signs in with its own device identity, derived
from the install and the server address, so a direct account and a
multi-server proxy account over the same Jellyfin server never revoke each
other's token (Jellyfin logs out a user's session when the same device id
signs in again, and a proxy forwards the client's id to its backends); a
saved token keeps the identity it was issued to until its next sign-in. An
expired or revoked token opens re-authorization from whichever screen hit it
-- Detail, Home, Library, Search, not only Play -- and, because browsing reads
the local mirror and would never notice, the saved token is also checked with
one authenticated request at launch, on account switch and on return to the
foreground (at most once a minute), and a live-events connection the server
rejects prompts too, even while the app sits idle; the screen underneath
is left alone while the prompt is up; Seerr's own sign-in failures never
trigger it.
<!-- verified: core/ffi/src/device_id.rs for_server; core/ffi/src/object.rs client_identity/saved_identity, install_authenticated_session, reauthorization_account; core/jellyfin-api/src/lib.rs JellyfinClient::check; app/src/main/kotlin/tv/jellybeam/data/CoreGateway.kt ffi()/noteCoreFailure; data/CoreExceptions.kt routesToReauthorization; player/PlaybackActivity.kt AuthorizationRecoveryCoordinator; MainActivity.kt authorizationRecoveryCoordinator collector, checkSession; core/ffi/src/object.rs validate_session, bus_reauthorization_locked, ChangeListener::on_unauthorized -->

**Several versions of one title** — on Jellyfin 12 a movie or episode with several versions
shows once in Continue Watching and Next Up, and Play resumes the version last watched, at its
spot. A longer or shorter cut shows its own progress and time left, and counts as watched at its
own end (docs/07 Several versions). Play asks which version when none is active (always on 10.11,
which never names one): each row says picture and sound, and the focused one lists its tracks,
subtitles, length, size, file name, whether it plays directly and whether it starts over; the
··· menu's "Play another version" asks any time. Looking and backing out never touch what is playing.
Home, QuickView and the library readout name the active version and the count ("Remux · 4 versions"),
the title's page shows the count after its year and length, and the active version's length, tracks
and size, scrub previews are the playing version's, and the next episode plays the version of the
same name.
<!-- verified: app/src/main/kotlin/tv/jellybeam/player/VersionPrompt.kt; ui/detail/DetailActionPanel.kt VersionPickerPanel; ui/cards/CardFormatting.kt withVersions, versionCount; ui/detail/DetailFormatting.kt movieMetaLine, episodeHeaderItems; core/ffi/src/object.rs must_ask, starts_at, needs_version_choice; core/media-cache/src/writer.rs write_version_spots, apply_set_versions; core/media-cache/src/sync.rs resolve_titles, learn_versions, resume_refresher; core/media-cache/src/query.rs play_item; core/ffi/src/object.rs negotiate_admitted, played_version, build_preload_cache, open_begin, describe_version, followed_name, trickplay_tile_url -->

**Server compatibility** — support floor 10.11; the server's version is
captured from `/System/Info/Public` at sign-in and persisted on the
per-server session record (known offline at startup, survives restarts),
refreshed on session restore, account switch, token reauthorization, every
websocket reconnect (a server upgrade restarts the server and drops the
socket) and a five-minute backstop poll while the app is on screen, with a changed value emitted as a
refresh event so gated screens re-evaluate; `server_at_least(major, minor)`
fails closed (unknown version means "not at least") so 12.0-only calls stay
on the 10.11 path until the version is known. The server's own name rides
the same refresh and persist path for the About section.
<!-- verified: core/jellyfin-api/src/lib.rs ServerVersion/PublicServerInfo/refresh_public_system_info; core/ffi/src/session.rs SessionFile.server_version/server_name; core/ffi/src/object.rs State.server_version, server_at_least, refresh_server_version_once, spawn_server_version_poll, spawn_bus_forwarder, SERVER_VERSION_REFRESH_INTERVAL, on_background; core/media-cache/src/lib.rs foreground_tick; app/src/main/kotlin/tv/jellybeam/data/CoreGateway.kt serverAtLeast -->

**Performance** — embedded Baseline Profile (`app/src/main/baseline-prof.txt`,
merged with the profiles Compose/Coil/lifecycle ship): the release APK
carries an ART profile covering the app's own code, the uniffi/JNA bridge,
Media3, OkHttp, and the Kotlin stdlib, so sideloaded installs get
profile-guided AOT without any manual `cmd package compile` step. AGP also
emits the matching `.dm` next to the APK; `./build.sh install` sideloads
both so the device compiles at install time. Debug-gated perf logging
(`docs/10-perf-logging.md`) reports the profile's compilation status once
per process. The Rust core ships link-time optimized and stripped, and the
APK packages only the ABIs the core is built for. Cold start gets a head
start: session restore, the mirror open and Home's first snapshot begin at
process start and overlap the first frame instead of waiting for it. Home, Library, and Detail stay live during a sync burst
instead of freezing on stale data until it quiets down: a shared scheduler
refreshes the screen on top at the first change and then at most every
500ms, while a hidden screen (under another page, the player, sign-in or
server management) does no work and refreshes once when it is back on top,
so finishing a playback costs Home a couple of reads instead of a burst. It
replaces a resetting debounce that could never fire while the mirror kept
delivering changes every ~250ms. The nav drawer's library list
uses a lighter conflate-and-delay loop with the same leading-refresh/
bounded-rate/guaranteed-trailing-refresh shape, sized for its much smaller
payload.
<!-- verified: core/Cargo.toml [profile.release]; app/build.gradle.kts ndkVersion, abiFilters; app/src/main/kotlin/tv/jellybeam/data/LaunchWarmup.kt; app/src/main/kotlin/tv/jellybeam/JellybeamApp.kt AppGraph.launchWarmup; app/src/main/kotlin/tv/jellybeam/ui/common/ChangeRefreshScheduler.kt (+ActiveWhileTop); app/src/main/kotlin/tv/jellybeam/ui/home/common/HomeFeed.kt changeRefreshScheduler; app/src/main/kotlin/tv/jellybeam/ui/library/LibraryViewModel.kt changeRefreshScheduler; app/src/main/kotlin/tv/jellybeam/ui/detail/DetailViewModel.kt changeRefreshScheduler; app/src/main/kotlin/tv/jellybeam/MainActivity.kt JellybeamRoot drawer changeEvents conflate; core/media-cache/src/lib.rs recv_changes 250ms window -->

**Settings** — whole-record Rust-owned settings store (`get_settings`/
`set_settings`, tolerant load/migration, atomic file replacement and ordered
Settings-screen saves); Appearance section (twelve accent colours in light and
deep shades, and four backgrounds -- Notte, Grafite, Notte blu and pure-black
Nero -- that recolour pages, cards, panels and scrims, each with a live preview;
OK applies across the app at once, Back keeps the current one; the header mascot and wordmark follow the accent and appear in
the preview, while launcher art, the launch screen and other mascot poses stay Pistacchio); Home section (Next Up cutoff
presets + rewatching toggle, per-library Home visibility, shelf size (10/20/30,
default 20, every Home row), Resume art chips for Continue Watching and Next Up (Episode / Series thumb / Poster), Favorites row toggle, hide-watched-in-Latest,
startup screen picker, clock toggle, show/hide missing episodes); Playback
section (skip back/forward, Quality chips (Direct Play / Auto / 20 / 8 / 3
Mbps, default Direct Play), autoplay enabled + delay, mini player toggle
(default off; greyed with a note on devices without picture-in-picture), Still
watching? group (mode: off/after episodes/after hours, episode/hour
thresholds, answer timeout, button-presses-reset-the-count toggle — greyed
with a note when autoplay is off), per-segment skip behaviour, Advanced group:
tolerate-mislabeled-levels + preload-on-focus + FFmpeg audio decoder
preferences); OSD section (player OSD density, Minimal/Full, default Full; seek preview size, Small/Medium/Large, default Medium);
Subtitles section (size, position, text color White/Soft white/Yellow/Light
green with swatches, bold, background presets; a "Use system caption style"
toggle hands color, font and background to Android's caption settings; a
change made from the mini player applies when the player returns to full
screen; styled (SSA) and image (PGS, VobSub) subtitles keep their own
colors, size and placement; a "Full styling for styled subtitles" toggle,
off by default while it is new, renders ASS/SSA as authored and at full
sharpness -- a karaoke-heavy scene too heavy for the device to draw every
frame lowers the frame rate, and resolution drops only when drawing the
pixels themselves is what's slow -- off shows them simplified);
Discover section
(Jellyseerr/Overseerr connect/disconnect: server address, auth method,
credentials -- the identity field reads "Email address" for a Seerr account, a
rejected sign-in says so in plain words instead of an HTTP status, a refusal on Seerr's
own side names the fix -- Seerr can't sign in to its Jellyfin (Jellyseerr 2.x against
Jellyfin 12), the sign-in method is switched off, or the Jellyfin user isn't in Seerr yet
with new sign-ins off -- and focus follows
Connect, Disconnect and its confirmation instead of being lost); About section (a centred brand header -- mark beside wordmark, then descriptor,
version and build, a Kotlin / Rust / Media3 / Direct Play pill -- rising beside
the Settings title so the page fits one screen, then the connected server as
stat cards, never option rows: a Server card with the server's own name and
version, product / operating system / architecture when the account may read
`/System/Info`, address and account, its running / restart-pending /
update-available state in the card header, and the mirrored library's item
counts as one-line Library tiles (number then a singular or plural unit, three
to a row), one per non-empty type -- counted from the local mirror, so a
multi-server proxy's merged library reads correctly, with one number size per
page that shrinks so every unit shows whole; a long unit that still can't fit
falls back to a short form (EPS, SETS, VIDEOS) and ellipsizes only if even that
overflows at the number's floor, and the tiles are short
enough that the focused Server card fits below the header; a Local Mirror card --
items mirrored, database size, last full sync, last change check, sync state,
with the live-events connection in its header; and a This Device card with the
Android and Media3 versions and the device id; hairline-ruled label/value
rows (Archivo labels, monospace values); each card is a quiet focusable
block so the D-pad walks and scrolls them, and the pane's scroll snaps so the
brand header is either fully shown or fully scrolled off, never half-clipped;
there is no Refresh control --
every entry into the section re-fetches the details and re-persists the
server's name and version for the version gate); every option row carries a
one-line description that fades in for the focused row (fixed row heights --
64dp toggle rows, 76dp chip rows -- no reflow), and the pane remembers the
last focused row per section; Troubleshooting section (Diagnostic logging
toggle with status, Crash reports toggle, Report a problem, Clear log).

**App updates** — docs/26: Settings > Updates checks GitHub Releases for a
newer build (automatic checks on by default, with a switch, run after launch
or a return to the app at most hourly, retrying 15 minutes after a failure; a quiet Settings
indicator, never a dialog), shows the release notes as readable native text,
and downloads and verifies the APK with its matching performance profile
before Android's own install confirmation. Cancel keeps the verified
download; Later hides the indicator until tomorrow. Installation always
needs Android's confirmation, and playback defers checks and installs.
<!-- verified: app/src/main/kotlin/tv/jellybeam/ui/settings/UpdatesSection.kt; app/src/main/kotlin/tv/jellybeam/updates/UpdateCoordinator.kt; app/src/main/kotlin/tv/jellybeam/updates/AndroidUpdateInstaller.kt; app/src/main/kotlin/tv/jellybeam/updates/ReleaseNotes.kt; core/app-updates/src/policy.rs; core/ffi/src/updates.rs -->

**Language** — docs/27: US English and French, following the TV's system
language (no in-app setting); any other language shows US English. Every
user-visible string is a resource, so a contributed translation ships by
adding its code to one list.
Dates, times and numbers already follow the TV's locale.
<!-- verified: app/build.gradle.kts shippedLanguages; app/src/main/kotlin/tv/jellybeam/i18n/AppLocale.kt; app/src/main/kotlin/tv/jellybeam/i18n/UiStrings.kt; app/src/test/kotlin/tv/jellybeam/i18n/I18nTest.kt -->

**User reporting** — docs/21: a redacted diagnostic log (off by default;
Settings > Troubleshooting) recorded as a 2000-line / 256 KB ring off the
hot path with per-process aliases in place of item and server ids, Rust
`tracing` WARN/ERROR forwarded into the same ring, perf-tier lines mirrored
when the docs/10 gate is on, audio-clock data (drift rate per minute, any clock fault with its rule; numbers only) so a sync report needs no adb; Report a problem serves a frozen snapshot
(summary, full log, JSON) on the local network behind a QR-coded random
path for ten minutes, shows "Opened on a phone" / "Log downloaded", and the
phone page opens a prefilled GitHub issue form; crash capture (on by
default, own toggle) with a next-launch Report now / Later / Discard
dialog. Nothing leaves the TV until the user submits on GitHub.
<!-- verified: app/src/main/kotlin/tv/jellybeam/diag/DiagLog.kt, ReportServer.kt, CrashCapture.kt; ui/report/ReportScreen.kt; core/ffi/src/diag.rs; .github/ISSUE_TEMPLATE/tv-bug.yml -->

**Focus and selection** — one precedence rule for every screen and OSD
surface (docs/15-focus-and-selection.md): on entry, restored focus (the
element the viewer left, matched by stable id, never by index) > the
selected/current item > the surface's one declared fallback; a submenu,
picker, sheet or dialog returns focus to the control that opened it;
memory survives push/pop, returning from playback, and configuration
changes, and is discarded on sign-out. One shared mechanism (`FocusMemory`
+ `FocusRestorer`, `ui/focus/`) replaces per-screen restore code. Focus is
the 3dp Pistacchio ring only; selection is a fill (controls) or a leading
check (list rows); "current" is a dot (drawer row, playing
chapter). Stacked rows never overpaint a neighbour's ring, and a ring is
never cut at the screen edge. A page left holding no focus (a touch tap, a
removed item) takes it back on the next D-pad press; a Retry that reloads
a page lands on its first action. Leaving Add server, server management or
reauthorization with Back returns to the page underneath with its focus and
scroll restored. Sign-in surfaces start on Quick Connect (or a discovered
server), never in a text field, and Sign in and Remove stay focused while
they run. On every text field (sign-in, Search, Discover search, Discover
settings, New playlist) OK opens the on-screen keyboard and Up/Down move on,
from every remote, including ones whose OK sends Enter.
<!-- verified: app/src/main/kotlin/tv/jellybeam/ui/focus/FocusOwner.kt, ui/common/JellybeamTextField.kt, FocusMemory.kt, LayerReentry.kt, RingClearance.kt; MainActivity.kt RetainedScreenLayer/rememberSaveableStateHolder; ui/cards/CardArt.kt focusRing zIndex; ui/detail/DetailScreen.kt, ui/settings/SettingsScreen.kt, ui/search/SearchScreen.kt FocusRestorer call sites; player/PlaybackScreen.kt restoreInvokerFocus/OsdRowLeading -->

**Watch Together** (docs/28) -- watch with other accounts on the same server
through its own SyncPlay, no plugin. The menu's Watch together opens a live room
list (each room's name, members as the server names them, head count, In lobby
/ Playing / Paused / Waiting), refreshed every 5 s only while it shows; one press
joins, and a playing room drops you into the player at the group's position. A
title's ⋯ menu starts a room named "<you>'s group" (with " 2" and on if that name is
taken): a lobby with the name every member sees, members as they join, and Start (from the beginning or
your resume point); with a title playing in the mini player, Stop ends it and opens the room. In the player everyone's pause and seek moves the whole
group, everyone gets the skip-intro pill and the host's own auto-skip setting skips
for the group, a readout shows the room name, the members and the latest join or leave, a
stall offers "press Play to start without them" and Leave, and each viewer keeps their own audio, subtitles and
quality. When the host leaves the lobby, guests are told and leave too. An
account without access sees one plain screen and the list makes no requests.
<!-- verified: app/src/main/kotlin/tv/jellybeam/ui/watchtogether/RoomsPane.kt, WatchTogetherViewModel.kt, WatchTogetherScreen.kt, LobbyFormat.kt; app/src/main/kotlin/tv/jellybeam/player/SyncPlayExecutor.kt, GroupOsd.kt, SyncPlayView.kt; app/src/main/kotlin/tv/jellybeam/ui/detail/DetailMenuModel.kt; core/playback-policy/src/syncplay.rs; core/ffi/src/syncplay.rs -->

## Why Jellybeam — differentiators

*(For marketing-site use. Every bullet below is verified against the current
source tree; file paths are cited in HTML comments and are not meant for
public display.)*

**Plays everything, honestly**

- Direct Play is the default and refuses rather than quietly downgrading:
  when your TV can't play a file, Jellybeam tells you why instead of handing
  you a transcode. A file it can play plays directly, even when the server
  would rather transcode it. Transcoding is strictly opt-in:
  Auto keeps Direct Playing everything your TV's decoders can actually
  handle and transcodes only on local evidence, and a bitrate preset
  transcodes everything at the rate you chose. When a file fails to play
  and Auto falls back to a transcode, the server re-encodes the track that
  failed rather than handing the same stream back, and your subtitle and
  audio choice carries over to the transcoded stream. Subtitles you turned
  off are never burned into a transcode. Text subtitles (SRT and WebVTT,
  embedded or as a file next to the media) are never burned in either: in
  a transcode the player draws them, in your subtitle style and delay, and
  switching between them is instant. The first one chosen after Off
  re-requests the stream once; the one your language settings or series
  memory pick is in the first request, so a transcode never restarts at
  start-up to add it. Subtitles that can only be burned in (such
  as ASS) are still listed in the picker while transcoding; the one burned
  in shows selected, the tracks dot lights when it isn't the file's
  default, and choosing Off or another track re-requests the stream with
  the new choice; a paused video stays paused through the switch.
  <!-- verified: core/jellyfin-core/src/device_profile.rs transcoding_profile(caps) + android_subtitle_profiles (Hls before External); core/ffi/src/types.rs embedded_subtitles_of; core/ffi/src/object.rs fallback_options(); PlaybackViewModel choiceBeforeReload/armReapply/reapplyChoice, manifestTrackInfos + transcodeStreamRows -->
  <!-- verified: core/ffi/src/object.rs resolve_plan() (up_front(), shared with the Detail cell. Direct Play mode: a profile_miss -> CoreError::WouldTranscode, else attempt-anyway Direct Play; Auto: up-front transcode on a missing video decoder, or any miss with tolerate_mislabeled_levels off, else attempt-anyway Direct Play; Cap: force_transcode negotiation); app/src/main/kotlin/tv/jellybeam/player/LocalPlayability.kt, SoftwareDecoder.kt + PlaybackViewModel.maybeFallBackToTranscode() are the runtime fallback triggers -->

- Works with Jellyfin 10.11 through 12.x, including 12.0's default of
  refusing legacy authorization: the app never depended on the removed
  `api_key` query token, `X-Emby-*` headers or `/emby` route prefixes
  that break older third-party clients on upgrade.
  <!-- verified: core/jellyfin-api/src/lib.rs auth_header() (MediaBrowser scheme with Token), image_url/trickplay_tile_url/stream_url builders (ApiKey query; on 12.0 trickplay tiles were the TV's only endpoint that rejected the old form -- images and static streams are anonymous), core/jellyfin-api/src/ws.rs connect() (Authorization header on the socket upgrade; crate-level, the TV does not open the socket today); live suite run against jellyfin/jellyfin:12.0 -->

- The device profile Jellybeam sends the server is built from a real,
  on-device probe of your TV's actual decoder hardware (codecs, profiles,
  levels, resolutions) at every startup, not a canned capabilities list —
  and playback waits for that probe before it ever asks the server what it
  can play.
  <!-- verified: app/src/main/kotlin/tv/jellybeam/player/DeviceCapsProbe.kt probeUnsafe() (MediaCodecList enumeration); app/src/main/kotlin/tv/jellybeam/JellybeamApp.kt deviceCapsReady CompletableDeferred; app/src/main/kotlin/tv/jellybeam/data/CoreGateway.kt line ~519 deviceCapsReady?.await() -->
- An advanced "tolerate mislabeled codec levels" toggle (on by default) lets
  a file whose container over-states its own HEVC level — common with
  sloppy encoders — still Direct Play at full HDR quality instead of being
  needlessly refused and transcoded; the hardware decoder is asked directly
  whether it can actually handle the stream.
  <!-- verified: core/jellyfin-core/src/device_profile.rs android_video_codec_profiles() doc comment and tolerate_mislabeled_levels gating; app/src/main/kotlin/tv/jellybeam/player/DecoderSelection.kt MediaCodecSelector wrapping -->
- Jellyfin's own FFmpeg audio decoder extension is bundled, so TrueHD,
  DTS, DTS-HD, and EAC3 decode on-device instead of forcing a server-side
  transcode; TrueHD/DTS/DTS-HD each have their own on/off preference in
  Settings.
  <!-- verified: gradle/libs.versions.toml jellyfin-media3-ffmpeg-decoder; core/jellyfin-core/src/device_profile.rs ANDROID_DIRECT_PLAY_AUDIO_CODECS; app/src/main/kotlin/tv/jellybeam/ui/settings/SettingsSections.kt preferFfmpegTrueHd/preferFfmpegDts/preferFfmpegDtsHd -->
- Embedded subtitles just work, because Direct Play delivers the whole
  file: SRT, TTML, WebVTT, ASS/SSA, and bitmap PGS/VobSub tracks all
  render straight from the container — including ASS, which several
  Android clients can't show without a transcode. (With full styling
  off, ASS styling is simplified relative to a full libass renderer: text and basic styling
  render; elaborate typesetting is approximated, and at most 8 lines show
  at once, stacked rather than drawn over each other, with bottom lines
  rising above the OSD like any subtitle. External sidecar files load too — see the next item.) ASS
  tracks are never parsed while the file is read: only the chosen track
  is, a line at a time as playback reaches it, so an effects-heavy file
  with tens of thousands of lines per track buffers like any other, even
  with subtitles off.
  <!-- verified live on-device (embedded ASS rendering during Direct Play); app/src/main/kotlin/tv/jellybeam/player/ass/AssMedia3.kt AssAwareSubtitleParserFactory declines raw SSA, PlainSsa.kt PlainSsaRenderer parses the chosen track with Media3's SsaParser; device_profile.rs declares ass/ssa (like PGS/VobSub) as Embed+Encode, since an Encode-only format makes the server refuse Direct Play whenever it is the default or selected track -->
- External subtitle files (.srt/.vtt/.ttml/.ass/.ssa next to the media)
  appear in the subtitle picker beside the embedded tracks, tagged
  External, without leaving Direct Play (in a transcode, .srt and .vtt
  files reach the player with the stream instead), and join auto-selection and
  per-series memory. An .ass file never costs a transcode to burn it in
  (nor a refusal in Direct Play mode): with full styling on it renders as
  authored through the styled overlay, otherwise as plain text. A
  file loads only when chosen, so playback starts just as fast, and
  choosing or switching never rebuffers the video. While it loads the row
  reads Loading…; a missing or malformed file reads Unavailable, puts
  subtitles back to Off with a short notice, and never interrupts the video.
  <!-- verified: core/ffi/src/types.rs external_subtitles_of (IsExternal only) + SessionSidecars; core/ffi/src/object.rs fetch_external_subtitle + load_ass_sidecar, build_android_profile_for_quality + negotiate_playback_source (ASS External only where Direct Play may answer; Auto re-asks a transcode without it); app/src/main/kotlin/tv/jellybeam/player/ExternalSubtitles.kt + SidecarCues.kt + PlaybackViewModel.showSidecar + PlayerHolder.showAssSidecar + PlaybackScreen sidecar feed + TrackChoiceText.kt; docs/18 §3.2 -->
- With Settings > Subtitles "Full styling for styled subtitles" on (off by
  default), ASS/SSA renders as authored: embedded fonts, signs, karaoke,
  drawings, clips, blur and animation, through substation, a pure-Rust port
  of libass, driven by a Rust engine (`core/ass-render`) that owns tracks,
  fonts and the frame and draws into its own surface between the video and
  the OSD. Every track is treated as untrusted: input, font, memory and
  per-frame work limits sized for a 32-bit TV bound hostile files, and a
  refused frame shows nothing and backs off instead of stalling. Fonts are
  never read before the first frame, styled or not: the player jumps over
  an MKV's attachments in one go, then, once a styled track is shown, reads
  each attachment's header and range-fetches its fonts in the background,
  and that track waits for them (at most 5 s, including up to 1 s for the
  item's subtitle choice) rather than appear in a stand-in font. They are de-duplicated and capped per item,
  and freed when the item ends; the default font follows the dialogue's
  script (Latin, CJK, Arabic, Hebrew, Thai) from Android's own system
  fonts, and a glyph the style's font lacks comes from an attached font,
  then Android's outline fonts (CJK, Arabic, Hebrew, Thai, Devanagari,
  Tibetan, symbols). A font the script names but the file doesn't attach is
  not looked up among Android's installed fonts, so its text takes those
  defaults, and emoji show only from an attached font (Android's own emoji
  are colour bitmaps the renderer can't draw). Bottom dialogue rises above the OSD while it is up; positioned
  signs stay put. A render-cost guard steps the overlay down to 75% and
  50% resolution, then 12 updates a second, when a scene is too heavy, and
  back up once it has headroom; video never waits on subtitles, and
  neither does leaving the player. Files
  without a styled track never load the renderer, and files that store
  tens of MB of fonts before the video, or tens of thousands of lines in
  their first seconds, start as fast as any other. Fonts download only
  while a styled track shows and the item's subtitle choice is made (at
  most 1 s), so a file whose default subtitle the viewer's settings turn
  off fetches none. The
  overlay repaints only the regions whose images changed. Lines that began
  before a resume, seek or track switch show at once: the player reads just
  those lines back from the file's index instead of waiting for the next
  one. Colours follow the script's `YCbCr Matrix` header onto the video's
  colour space, as scripts timed against VSFilter expect. Two VSFilter
  behaviours libass lacks are on: `\be` blur keeps its strength at any
  render size (a 4K video or a lowered render quality no longer softens
  signs), and fallback glyphs match the main font's size. A line with no
  spaces (CJK, long URLs) wraps where Unicode allows instead of running off
  screen.
  <!-- verified: core/ass-render (engine.rs, limits.rs, fonts.rs, budget.rs, script.rs, colour.rs); app/src/main/kotlin/tv/jellybeam/player/ass/ (MatroskaCues.kt, MatroskaAttachments.kt, AssMatroskaExtractor in AssMedia3.kt); emulator run of substation's open test set T01-T12 (T10 needs HEVC Main10) plus seek-span, system-glyph and colour-matrix files -->
- Pure-black letterbox bars — no washed-out gray edges on OLED panels
  during scope/widescreen content.
  <!-- verified: app/src/main/kotlin/tv/jellybeam/player/PlaybackScreen.kt Color.Black background + setBackgroundColor/setShutterBackgroundColor BLACK, three-layer letterbox -->
- Browse and request new movies & shows (Jellyseerr/Overseerr) right from
  the couch — zero impact on startup or browsing speed.
  <!-- verified: core/ffi/src/seerr.rs seerr_status() doc comment "Local-file-only read (zero network): whether Discover is configured... Safe to call near startup"; app/src/main/kotlin/tv/jellybeam/MainActivity.kt discoverConfigured LaunchedEffect keyed off gateway.seerrStatus() only, separate from the startup restoreSession/openMirror effect; app/src/main/kotlin/tv/jellybeam/ui/discover/DiscoverViewModel.kt fetches seerr_home() only on its own init, never from app startup -->

**Instant everywhere**

- The entire server library — every show, season, episode, and image
  reference — mirrors into a local SQLite database, so browsing never
  waits on a network round trip. A websocket connection pushes server-side
  changes to the mirror live — a library scan adding an episode, or the same
  account marking something watched from another device, shows up within a
  second with no refresh — with a delta sync on every start plus a
  five-minute reconcile pass while the app is on screen as the backstop for
  whatever the socket misses while disconnected (screen off, brief network loss, a server restart);
  every screen refreshes live as the mirror changes. A title page for a
  movie or episode closes when the title is removed from the library, and a
  season or episode list that fails to load says so with a Retry instead of
  showing an empty series.
  <!-- verified: core/media-cache/src/schema.rs; core/media-cache/src/sync.rs RECONCILE_INTERVAL + delta_sync + apply_bus_event NeedsReconcile handling; core/ffi/src/object.rs open_mirror (jellyfin_core::EventBus::spawn + spawn_bus_forwarder), spawn_listener_task (mirror change stream); core/jellyfin-core/src/event_bus.rs supervise() reconnect/backoff; core/ffi/tests/live_local_server.rs websocket_delivers_a_change_made_by_another_session measured ~0.8 s against 10.10.7 and 12.0 dev servers; on the TV against the live server the same day, a played-flag change from another device produced exactly one Home refresh ~2 s later (0 refreshes in the idle 15 s before), observed through PerfLog's ffi.homeSnapshot lines -->
- Sorting and filtering a library never leaves the grid and never asks
  the server: sort field, direction, watched state, genre, decade, and
  series status are all mirror queries answered in milliseconds, with a
  right-edge index rail that jumps by letter, month, decade, or duration.
  A filter combination that matches nothing opens the filter strip on its
  own with focus on it, so Reset is one press away instead of stranding
  focus on a grid with no posters.
  <!-- verified: core/media-cache/src/query.rs library_grid_checked()/library_grid_groups()/library_genres(); app/src/main/kotlin/tv/jellybeam/ui/library/LibrarySortStrip.kt; app/src/main/kotlin/tv/jellybeam/ui/library/IndexRail.kt; docs/16-library-sort-filter.md -->
- Search is instant, powered by a real SQLite FTS5 full-text index —
  results appear as you type, entirely against the local mirror, matching
  word prefixes in titles, original titles and series names (not synopses).
  <!-- verified: core/media-cache/src/schema.rs "CREATE VIRTUAL TABLE IF NOT EXISTS search USING fts5(" -->
- All local writes go through a single dedicated writer thread with strict
  command ordering, so the mirror can never be corrupted by concurrent
  writes racing each other.
  <!-- verified: core/media-cache/src/writer.rs top-of-file doc comment "The single writer: owns the read-write Connection, drains a command..." -->
- Multi-server, multi-account sign-in with instant switching — changing
  the active account swaps local state and installs a new client
  synchronously, with zero network round trip. A D-pad-native server manager
  can refresh an expired credential in place by password or Quick Connect
  without losing the account's mirror, or remove any saved account and its
  isolated local mirror; removing the active account safely falls back to
  another saved account or Sign In. Reauthorization is identity-bound, so
  approving Quick Connect as a different user cannot replace the selected
  account. If playback is the first live request to discover that a saved
  token expired, Jellybeam exits the failed player and opens that account's
  reauthorization screen automatically instead of leaving an unauthorized
  toast as a dead end. Refreshing a saved account that isn't the one being
  browsed updates its credential without switching to it. Removing an account
  also signs that device session out on the server, best effort and never
  holding up the removal. A damaged account list is set
  aside rather than overwritten, so saved accounts aren't silently lost.
  <!-- verified: core/ffi/src/object.rs install_reauthenticated_session parked branch, spawn_logout; core/ffi/src/session.rs open_list/quarantine_corrupt; core/ffi/src/error.rs typed Unauthorized mapping; core/ffi/src/object.rs switch_session()/reauthorize_session()/complete_quick_connect_reauthorization()/remove_session(); app/src/main/kotlin/tv/jellybeam/player/PlaybackViewModel.kt + PlaybackActivity.kt; app/src/main/kotlin/tv/jellybeam/MainActivity.kt authorizationRecoveryCoordinator collector; object.rs reauthorization_* and remove_session_* tests -->
- Jellyfin Quick Connect lets you authorize the TV from an already signed-in
  Jellyfin client instead of typing a username and password with a remote. The
  short code is displayed on TV; its secret stays in memory, polling stops when
  you leave the screen or once the code expires (10 minutes), the address may be
  typed without `http://`, and approval commits through the same transactional
  mirror-before-account-switch path as password sign-in.
  <!-- verified: core/jellyfin-api/src/lib.rs quick_connect_* / authenticate_with_quick_connect; core/ffi/src/object.rs initiate_quick_connect()/poll_quick_connect()/complete_quick_connect(); app/src/main/kotlin/tv/jellybeam/ui/signin/SignInViewModel.kt -->
- Finds your Jellyfin server on the LAN at sign-in — no typing URLs with a
  remote. A broadcast discovery request answers with whatever's on the
  network within about 1.5 seconds; it's strictly an accelerator, never a
  gate, so a firewalled network or a Docker/Kubernetes deployment that
  doesn't forward the discovery port simply falls back to the always-visible
  manual URL field, and a server you've already saved shows up inert rather
  than inviting a duplicate sign-in.
  <!-- verified: core/jellyfin-api/src/discovery.rs discover_local_servers(); core/ffi/src/discovery.rs JellybeamCore::discover_servers()/mark_already_saved(); app/src/main/kotlin/tv/jellybeam/ui/signin/SignInViewModel.kt startDiscovery() -->
- Real, measured Compose performance work, not guesswork: Home's shelf
  list is deliberately an eager-composed column rather than a `LazyColumn`
  because the lazy version measured worse on real TV hardware (up-navigation
  p90 regressed from 65ms to 129ms on the reference target device); frame-metrics
  logging is built in to catch regressions.
  <!-- verified: app/src/main/kotlin/tv/jellybeam/ui/home/HomeScreen.kt comment above the root Column ("Deliberately an EAGER scrolling Column..."); app/src/main/kotlin/tv/jellybeam/perf/PerfLog.kt usage in MainActivity.kt startFrameMetrics -->
- Playback start has been through a dedicated latency audit: pooled
  keep-alive HTTP connections for the player's data source, untouched
  default buffering tuned for the common case, focus-dwell handshake
  preloading, and a measured fast-start path that invokes ExoPlayer before
  composing noncritical player chrome (53ms median from SELECT to ExoPlayer
  on the reference target device, down from 118–122ms). Instrumented phase and first-frame
  markers keep it honest going forward.
  <!-- verified on-device; docs/10-perf-logging.md Playback-start timeline; app/src/main/kotlin/tv/jellybeam/player/PlaybackActivity.kt installPlaybackUiAfterPlayerLoad(); PlaybackViewModel.kt concurrent settings/prepare startup; PlayerHolder.kt playback phase marks -->
- Ahead-of-time compiled out of the box: the APK embeds a Baseline
  Profile, so a sideloaded install runs ART-compiled code after its first
  background optimization pass (or immediately, when installed with the
  bundled `.dm`) instead of spending its first days interpreting and
  JIT-compiling the UI. Browse frame times on the reference target device
  measured roughly half of the JIT-cold numbers once compiled.
  <!-- verified: app/src/main/baseline-prof.txt; app/build.gradle.kts profileinstaller dependency; build.sh install; docs/10-perf-logging.md "Profile status" -->

**Respects your library**

- Server-configured names — libraries, servers, accounts — are always
  shown exactly as configured. Jellybeam never prettifies or renames what the
  server sent.
  <!-- verified: app/src/main/kotlin/tv/jellybeam/data/CoreGateway.kt "server-configured libraries, names shown verbatim (CLAUDE.md hard rule)"; app/src/main/kotlin/tv/jellybeam/ui/home/HomeViewModel.kt; app/src/main/kotlin/tv/jellybeam/ui/nav/NavDrawerHost.kt -->
- No analytics, no crash-reporting SDK, no telemetry of any kind — the
  app contacts configured services and, when enabled, GitHub Releases for
  update discovery. Installation always requires Android confirmation.
  <!-- verified: gradle/libs.versions.toml and app/build.gradle.kts contain no analytics/crash-reporting dependency; app/src/main/AndroidManifest.xml declares INTERNET, ACCESS_NETWORK_STATE and REQUEST_INSTALL_PACKAGES; core/app-updates/src/policy.rs pins the GitHub repository -->
- Audio and subtitle track choices are remembered per series, not per
  episode, so a show's dub/subtitle preference sticks across every episode
  without re-selecting it. Choosing subtitles Off is remembered too: the
  next episode stays subtitle-free even when the default mode would turn
  them on.
  <!-- verified: core/playback-policy/src/prefs.rs per-series lookup doc comments (TrackMemory::Off); core/ffi/src/track_prefs.rs "Load previously saved per-series track prefs"; PlaybackViewModel.chooseSubtitle remembers TrackMemoryFfi.Off; docs/18 §3.1 -->
- Trickplay scrubbing shows the server's own thumbnail tiles while you
  seek, and keeps showing them through an accelerating hold-to-seek: the
  only Jellyfin client we know of that does. The thumbnail is re-sampled
  at a readable pace whatever the speed, never blanks mid-hold, and sheets
  are fetched one ahead under a fixed budget, so it behaves the same over
  a VPN as on a LAN and stays cheap on a weak TV.
  <!-- verified: app/src/main/kotlin/tv/jellybeam/player/TrickplaySeekPreviewController.kt; core/playback-policy/src/trickplay.rs (glide_tunables, glide_sample, glide_want_list, should_abandon_sheet); app/src/main/kotlin/tv/jellybeam/player/TrickplayPreviewer.kt (one in flight, one queued, hold-last, region decode); app/src/main/kotlin/tv/jellybeam/player/GlideSeekController.kt refreshSurface; emulator against a Jellyfin 12 dev server -->
- The OSD keeps playback diagnostics and library knowledge distinct: live
  buffer/network/stream statistics remain in technical info, while a separate
  catalog panel fetches fresh plot, episode number, air date, watch history,
  available content/community/critic ratings, director/writer, and studio only when opened. It
  adds no work to the time-to-play path.
  <!-- verified: app/src/main/kotlin/tv/jellybeam/player/PlaybackScreen.kt LibraryInfoOverlayPanel; PlaybackViewModel.kt openLibraryInfoOverlay(); LibraryInfoFormat.kt -->
- Five segment types — intro, recap, preview, commercial, and
  outro/credits — each get their own independent Ask / Auto-skip / Off
  setting, not one blanket "skip intro" toggle.
  <!-- verified: app/src/main/kotlin/tv/jellybeam/ui/settings/SettingsViewModel.kt skipIntro/skipRecap/skipPreview/skipCommercial/skipOutro; app/src/main/kotlin/tv/jellybeam/ui/settings/SettingsSections.kt -->
- Autoplay's next-episode countdown is timed off the show's own credits
  segment, not a fixed offset from the end of the file. With credits set to
  Auto-skip the card comes forward by the autoplay delay, so it is seen in
  full and its countdown ends exactly where the credits start; the next
  episode begins there.
  <!-- verified: core/playback-policy/src/segments.rs next_episode_trigger_remaining_secs; app/src/main/kotlin/tv/jellybeam/player/PlaybackViewModel.kt evaluateNextUp() playableSecs -->
- Falling asleep mid-binge doesn't mark the rest of the season watched: after
  a configurable run of untouched autoplay (N episodes or N hours since the
  last button press) the countdown card gives way to a "Still watching?"
  "Keep Watching" prompt (Back stops) whose depleting countdown rule and
  "IN {n}" numeral count down the answer timeout — a key press resets both
  back to the full timeout. Stop reports the finished episode, never
  starts or marks the next one, and drops you on that next episode's detail
  page so the true resume point survives. Remote input resets the count by
  default, optionally ignored so the guard only counts autoplay
  transitions/elapsed time straight through seeks and pauses. The
  ask/countdown decision is a pure Rust state machine driven by two counter
  updates, nothing per tick; the on-screen countdown itself ticks per frame
  in Compose off a wall-clock deadline, not the Rust decision.
  <!-- verified: core/playback-policy/src/still_watching.rs InactivityState::decide; core/ffi/src/still_watching.rs note_player_input()/note_episode_finished(); app/src/main/kotlin/tv/jellybeam/player/PlaybackViewModel.kt evaluateNextUp()/stillWatchingStop(); app/src/main/kotlin/tv/jellybeam/player/StillWatchingCountdown.kt -->
- A video paused for 10 minutes stops holding the screen on, so the TV's own
  screen timeout and screensaver take over (the same rule as music); when the
  screensaver starts, the paused video closes with its progress saved.
  <!-- verified: app/src/main/kotlin/tv/jellybeam/player/PlaybackActivity.kt screenKeptOn; app/src/test/kotlin/tv/jellybeam/player/ScreenKeptOnTest.kt -->
- Outro/credits Auto-skip never races the "Still watching?"/next-up decision:
  it waits for that decision before seeking past the segment, a countdown
  that ran out at the credits hands over before the skip can seek, a seek
  that lands inside the credits advances with no card flash, and reaching
  the file's true end while the decision is still pending waits for it
  instead of exiting the player early.
  <!-- verified: app/src/main/kotlin/tv/jellybeam/player/PlaybackViewModel.kt evaluateAutoSkip()/handlePlaybackEnded()/evaluateNextUp(); app/src/main/kotlin/tv/jellybeam/player/NextUpCountdown.kt countdownOutcome() -->

**Built to survive real networks and real libraries**

- A multi-second Wi-Fi radio stall doesn't interrupt playback: a 60-second
  / 64MB rebuffer window plus up to 90 seconds of quiet network-aware
  retries absorbs the stall before any error ever reaches the screen.
  <!-- verified: app/src/main/kotlin/tv/jellybeam/player/LoadRetryPolicy.kt GIVE_UP_BUDGET_MS = 90_000L, RECOVERY_RESET_AFTER_MS = 60_000L; app/src/main/kotlin/tv/jellybeam/player/PlayerHolder.kt maxBufferMs = 60_000 -->
- Watch progress is checkpointed to local storage roughly every 10 seconds
  during playback, so a force-killed app (low memory, a crash, a yanked
  power cord) never loses more than a few seconds of resume position.
  <!-- verified: core/ffi/src/object.rs LOCAL_PROGRESS_CHECKPOINT_INTERVAL = Duration::from_secs(10); "The mirror checkpoint is what survives an Android force-stop" -->
- Library-list replacement atomically cleans up revoked access; item
  enumeration removes absent membership only after a complete response.
  Failed, repeated, or inconsistent pages preserve prior membership and
  do not advance the delta cursor. Sync also correctly
  resolves servers with duplicate Season rows, and converges cleanly when
  the server swaps a virtual (unaired) episode's id for the real one once
  it airs.
  <!-- verified: core/media-cache/src/writer.rs replace_views_removes_absent_view_and_its_scoped_items_atomically test; core/media-cache/src/query.rs duplicate-Season resilience comments; core/media-cache/src/sync.rs reconcile_converges_a_virtual_to_real_episode_id_swap -->
- MediaSession is published while playing, so the TV's system UI, the
  global play/pause remote button, and Assistant can all see and control
  what's on screen.
  <!-- verified: app/src/main/kotlin/tv/jellybeam/player/MediaSessionHolder.kt; gradle/libs.versions.toml androidx-media3-session comment -->
- Remote media keys act whether or not the on-screen controls are showing:
  Stop ends playback and saves the position (like Back, and also while the
  next title is still loading or the "Still watching?" card is up), Fast
  Forward and Rewind skip by the Settings skip-forward and skip-back seconds,
  and Play / Pause toggle playback without restarting a finished item. Next
  and Previous skip to the next or previous episode or remote-list item, the
  same as the on-screen buttons, and only while there is one. Media
  keys pressed before the first frame are ignored rather than reaching another
  app. Keys a button-remapper app or the cast shell sends work too, in
  fullscreen and in the mini player.
  <!-- verified: app/src/main/kotlin/tv/jellybeam/player/MediaKeyRouter.kt MediaKeyRouter/MediaKeys; app/src/test/kotlin/tv/jellybeam/player/MediaKeyRouterTest.kt; PlaybackViewModel.stopFromRemote -->
- Remote control from the server (docs/31): Jellyfin web and phone "Play
  on", Home Assistant and scripts calling the Sessions API can drive the TV.
  Play starts a movie, an episode, a series (its next up), a list of videos
  (Next and Previous walk it, it plays on at each item's end and beats the
  next-up card) or music, including titles added since the last sync;
  Play Next and Play Last queue. Pause, resume, seek, skip, rewind, fast
  forward and stop work in fullscreen, in the mini player (also over another
  app) and on music with Jellybeam hidden. Audio and subtitle switches,
  system volume and mute (offered only when the TV's volume isn't fixed) and
  messages as a toast work too, and the controller shows the real state
  within a second. Beyond the official client: the phone types into any
  focused text field (search, sign-in), a full D-pad with Back, Home, Search
  and Settings shortcuts, library letter jumps, the ··· menu, the player's
  controls, chapters/speed menu and stats sheet, mini player ↔ fullscreen,
  and music repeat and shuffle. Settings › Playback › Allow remote control
  (on by default) turns it all off. A Play or page request while Jellybeam
  is in the background with nothing on screen is dropped, never queued.
  Through a multi-server proxy, control works from clients signed in
  through the same proxy. Costs nothing until a command arrives: one
  capabilities post per server connection.
  <!-- verified: app/src/main/kotlin/tv/jellybeam/player/RemoteControl.kt route/RemoteControlBridge; app/src/test/kotlin/tv/jellybeam/player/RemoteControlTest.kt; core/ffi/src/remote.rs CapsLink; core/jellyfin-api/src/remote.rs; core/jellyfin-core/src/reporting.rs Edges -->
- Home Assistant media player (docs/34): with Settings › Playback › Show in
  Home Assistant on (off by default; needs Allow remote control), Home
  Assistant's built-in DLNA integration discovers the TV on its own (no
  HACS, phone or pairing) and shows it as a media player: what's playing,
  with series, season, episode or artist and album, position, state and
  art, plus play, pause, stop, seek, next, previous, volume (when the TV's
  volume isn't fixed) and playing a Jellyfin item by its URL. Listens only
  while Jellybeam is in front or playing, and a minute after, announcing
  itself again every 15 minutes while Home Assistant isn't connected; costs
  nothing while off.
  <!-- verified: core/ffi/src/dlna/mod.rs Renderer::run/lifecycle; core/jellyfin-api/src/dlna.rs; app/src/main/kotlin/tv/jellybeam/ui/settings/SettingsSections.kt playback/dlna_renderer -->

## Planned

- Byte-level preload (buffering actual media bytes ahead of Play, not just
  the playback handshake -- see Shipped/Playback's focus-dwell preload for
  the metadata-only tier already in place).
- "Included in" row on Detail from the 12.0-only `GET /Items/{id}/Collections`
  endpoint, behind `server_at_least(12, 0)` (the route is a 404 on 10.11;
  the Add-to-collection panel keeps deriving membership from the mirror's
  per-collection member lists on older servers and as the fallback).
- `VideoRotation` device-profile condition behind the same gate (an unknown
  condition value fails `PlaybackInfo` on 10.11), only after a platform
  check with a rotated phone recording: Media3 applies rotation metadata on
  hardware decoders, so the TV may need no condition at all. Features whose
  new fields are simply absent on older servers (original-language audio
  preference, episode version picker) need no gate.
- Header-borne token for the image, trickplay and stream fetchers
  (deferred): today the token rides those URLs as `ApiKey`; moving it to an
  `Authorization` header keeps it out of logs and caches but needs the token
  in Kotlin, a host-scoped interceptor shared by Coil and the player, and a
  device pass. Held until the debug log exists and performance work is
  quieter.

## Explicitly not planned

Transcoding-by-default, silent/unattended app installation,
About-window physics.
