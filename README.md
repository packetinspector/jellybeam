<div align="center">

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/readme/hero-dark.webp"><img src="docs/readme/hero-light.webp" width="100%" alt="Jellybeam. The fast Jellyfin client for Android TV."></picture>

<a href="https://github.com/packetinspector/jellybeam/releases/latest"><img src="docs/readme/download.webp" height="52" alt="Download for TV"></a>&nbsp;&nbsp;<a href="https://jellybeam.app/install/"><img src="docs/readme/guide.webp" height="52" alt="Install guide"></a>

Downloader code **`4767819`**

<img src="https://img.shields.io/badge/Android%20TV-6.0%2B-A8CB6B?style=flat-square&labelColor=1D1814" alt="Android TV 6.0 or newer"> <img src="https://img.shields.io/badge/Jellyfin-10.11%20to%2012.x-A8CB6B?style=flat-square&labelColor=1D1814" alt="Jellyfin 10.11 to 12.x"> <img src="https://img.shields.io/badge/licence-GPL--3.0-A8CB6B?style=flat-square&labelColor=1D1814" alt="GPL-3.0 licence">

</div>

<br>

<table>
<tr>
<td width="33%" align="center" valign="top"><picture><img src="docs/readme/m-fast.webp" height="92" alt=""></picture><br><br><b>Built around milliseconds</b><br>Startup, time to play and every press of the remote. Speed is what we work on first.</td>
<td width="33%" align="center" valign="top"><picture><img src="docs/readme/m-grinning.webp" height="92" alt=""></picture><br><br><b>Full anime subtitles</b><br>Karaoke, signs and embedded fonts, drawn on the TV by our own Rust renderer.</td>
<td width="33%" align="center" valign="top"><picture><img src="docs/readme/m-happy.webp" height="92" alt=""></picture><br><br><b>Direct Play by default</b><br>4K, HDR, Dolby Vision, Atmos and DTS, played from the original file.</td>
</tr>
<tr>
<td width="33%" align="center" valign="top"><picture><img src="docs/readme/m-searching.webp" height="92" alt=""></picture><br><br><b>One search for everything</b><br>Your library and Seerr in the same results. Request what's missing from the couch.</td>
<td width="33%" align="center" valign="top"><picture><img src="docs/readme/m-curious.webp" height="92" alt=""></picture><br><br><b>Pick your version</b><br>1080p or 4K, theatrical or extended. Choose when you press Play.</td>
<td width="33%" align="center" valign="top"><picture><img src="docs/readme/m-excited.webp" height="92" alt=""></picture><br><br><b>QuickView</b><br>Everything you're in the middle of on one screen, with a Resume button.</td>
</tr>
<tr>
<td width="33%" align="center" valign="top"><picture><img src="docs/readme/m-watching.webp" height="92" alt=""></picture><br><br><b>Full remote control</b><br>Run the TV from the Jellyfin app, Home Assistant or your own scripts.</td>
<td width="33%" align="center" valign="top"><picture><img src="docs/readme/m-base.webp" height="92" alt=""></picture><br><br><b>Watch together</b><br>Shared rooms through SyncPlay. Everyone picks their own audio and subtitles.</td>
<td width="33%" align="center" valign="top"><picture><img src="docs/readme/m-sleepy.webp" height="92" alt=""></picture><br><br><b>Music too</b><br>Gapless albums, synced lyrics and a visualizer, and it keeps playing while you browse.</td>
</tr>
</table>

<br>

<img src="docs/readme/home.webp" width="100%" alt="The Jellybeam home screen, with Sintel ready to resume and a Continue Watching row.">

## Anime subtitles, as the fansubbers made them

<picture><img src="docs/readme/m-grinning.webp" height="150" align="right" alt=""></picture>

Jellybeam draws ASS/SSA subtitles with its own renderer, a port of libass written in Rust. The whole script is drawn on the TV while the video stays in Direct Play.

We built it to be fast on TV hardware, then went looking for the hardest subtitle files we could find and tested it on those: wall-to-wall karaoke, tens of thousands of lines, fonts by the megabyte.

- **Karaoke** with syllable timing, glow and movement
- **Signs and title cards** placed, rotated, blurred and animated as scripted
- **Fonts embedded in the MKV**, loaded in the background so the video starts just as fast
- **Separate `.ass` files** next to the video, which never force a transcode
- **Video comes first.** If a scene is too heavy for your TV, the subtitles get simpler and the film keeps playing

Turn it on in **Settings > Subtitles > Full styling**. It's experimental, so it's off by default.

<img src="docs/readme/karaoke.webp" width="100%" alt="A karaoke line over Sintel in romaji and Japanese, half filled with gold as it is sung, with the English translation at the bottom.">

<p><img src="docs/readme/sign-card.webp" width="49.5%" alt="An animated name card for the dragon Scales, drawn on a slanted green banner."> <img src="docs/readme/sign-title.webp" width="49.5%" alt="A flashback title in Japanese, above a normal line of dialogue."></p>

## We work in milliseconds

<picture><img src="docs/readme/m-fast.webp" height="104" align="right" alt=""></picture>

Speed is the first thing we work on and the last thing we check. There are three waits we care about, and we time all of them on a real TV.

- **Startup.** Your library is stored on the TV, so Home fills in from there instead of waiting for the server.
- **Time to play.** Jellybeam gets a film ready while you're still reading about it, so there's less left to do when you press Play.
- **Every press in between.** Opening a season, filtering and searching your library all happen on the TV.

Underneath it's a Rust core with a native Kotlin interface, and no web view. Holding Left or Right is quick too: Glide Seek flies through a film at up to 120x with thumbnails.

<img src="docs/readme/glide-seek.webp" width="100%" alt="Glide Seek at 30x with a thumbnail above the progress bar.">

## The original file, untouched

<picture><img src="docs/readme/m-happy.webp" height="140" align="right" alt=""></picture>

Jellybeam asks your TV what it can decode and plays the file as it is. Transcoding is off until you allow it, and if something can't play, you get the reason.

- **Video:** 4K, HDR10 and Dolby Vision on TVs that support them
- **Audio:** Atmos, TrueHD, DTS and DTS-HD, passed to your receiver or decoded on the TV
- **Skipping:** intros, recaps, credits and ads, automatically or with a button

<p><img src="docs/readme/player.webp" width="49.5%" alt="Sintel playing with a plain subtitle."> <img src="docs/readme/controls.webp" width="49.5%" alt="The player controls, with a Direct Play label."></p>

## QuickView

<picture><img src="docs/readme/m-excited.webp" height="130" align="right" alt=""></picture>

One screen for everything you've started.

- **What's left:** episodes to go, minutes to go and when you'd finish
- **One press** to resume, restart or jump to the next episode
- **Recently added** underneath, for when you're between shows

QuickView is a preview. You'll find it under Home in the menu.

<img src="docs/readme/quickview.webp" width="100%" alt="QuickView. Six titles in progress; the Sherlock Holmes row is open, showing 7 of 10 episodes watched, a season map and a Resume button.">

## Big libraries, easy to get around

<picture><img src="docs/readme/m-searching.webp" height="130" align="right" alt=""></picture>

- **Jump to a letter** from the rail on the right
- **Filter** by genre, decade or unwatched, and sort by name, date, year or length
- **Random episode** or next unwatched, from the menu on any series
- **Live updates:** new things on the server show up by themselves

<img src="docs/readme/library.webp" width="100%" alt="A film library as a wall of posters, with a letter rail on the right.">

<p><img src="docs/readme/movie.webp" width="49.5%" alt="A movie page with its poster, cast and file details."> <img src="docs/readme/filter.webp" width="49.5%" alt="The sort and filter strip open above the library."></p>

## 1080p or 4K? Choose when you press Play

<picture><img src="docs/readme/m-curious.webp" height="130" align="right" alt=""></picture>

For libraries with more than one version of the same film.

- **Every version in one list**, with its picture, sound, subtitles, length and file size
- **Direct Play shown before you start**, so you know what your TV will get
- **Picks up where you were.** On Jellyfin 12, Play goes back to the version you last watched, at your spot
- **Change your mind** any time with "Play another version" in the ··· menu

<img src="docs/readme/versions.webp" width="100%" alt="The version picker open beside a movie page, listing a 1080p and a 4K version with the details of the selected file.">

## One search for your library and Seerr

<picture><img src="docs/readme/m-searching.webp" height="130" align="right" alt=""></picture>

Type once. Your own library answers as you type, and Seerr follows underneath with what you don't have yet. Your results never wait for Seerr's.

- **Request it** right there, in HD or 4K
- **Browse Discover** for what's trending and coming up
- **Green ticks** mark what you already own

<img src="docs/readme/discover.webp" width="100%" alt="Discover, with Trending and Movies shelves. Posters already in the library carry a green tick.">

## Control it from anywhere

<picture><img src="docs/readme/m-watching.webp" height="150" align="right" alt=""></picture>

Jellybeam takes Jellyfin's remote control commands, so whatever drives your server can drive the TV.

- **Play on TV** from the Jellyfin app on your phone or the web
- **Line things up:** send a whole list, play something next or add it to the end
- **Full playback control:** pause, seek, skip, audio, subtitles and volume
- **Type on your phone** and the text lands in the search box on the TV
- **Automate it** with Home Assistant or a script: start a film, pause for the doorbell, put a message on the screen

It works for video and music, and one switch in Settings turns it off.

## Music too

<picture><img src="docs/readme/m-happy.webp" height="140" align="right" alt=""></picture>

- **Gapless albums**, played from the original files
- **Synced lyrics** that scroll with the song
- **Background play** while you browse, or after you leave the app
- **Queue, Instant Mix and playlists**
- **A visualizer** with ten patterns

<img src="docs/readme/music.webp" width="100%" alt="Now Playing with album art, a queue strip and playback buttons.">

<p><img src="docs/readme/lyrics.webp" width="49.5%" alt="Synced lyrics beside the album art."> <img src="docs/readme/visualizer.webp" width="49.5%" alt="The radial visualizer."></p>

## Twelve colours

Pick one and the whole app follows, mascot included. There are four backgrounds as well, one of them pure black for OLED.

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/readme/colours-dark.webp"><img src="docs/readme/colours-light.webp" width="100%" alt="The mascot in all twelve colours: Pistacchio, Menta, Puffo, Mirtillo, Lavanda, Fragola, Bosco, Pino, Oceano, Mirtillo scuro, Prugna and Amarena."></picture>

<img src="docs/readme/colours-screens.webp" width="100%" alt="Home in Fragola and Puffo, QuickView in Lavanda and Amarena.">

## Install

<table>
<tr>
<td width="72" align="center"><picture><img src="docs/readme/step1.webp" width="40" alt="1"></picture></td>
<td><b>Get Downloader</b><br>Install <a href="https://www.aftvnews.com/downloader/">Downloader</a> from the Play Store on your TV and allow it to install unknown apps.</td>
<td width="170" rowspan="3" align="center"><picture><img src="docs/readme/m-excited.webp" height="150" alt=""></picture></td>
</tr>
<tr>
<td align="center"><picture><img src="docs/readme/step2.webp" width="40" alt="2"></picture></td>
<td><b>Enter <code>4767819</code></b><br>That fetches the latest version. Choose Install when it asks.</td>
</tr>
<tr>
<td align="center"><picture><img src="docs/readme/step3.webp" width="40" alt="3"></picture></td>
<td><b>Connect to your server</b><br>Jellybeam finds servers on your network, or you can type the address. Sign in with Quick Connect or a password.</td>
</tr>
</table>

From a computer: download the APK from [Releases](https://github.com/packetinspector/jellybeam/releases/latest) and run `adb install jellybeam-tv-<version>.apk`. The [install guide](https://jellybeam.app/install/) walks through every step.

## Everything else

Open the one you're curious about.

<details>
<summary><picture><img src="docs/readme/bar-playback.webp" width="95%" align="middle" alt="Playback and formats"></picture></summary>
<br>

| | |
|---|---|
| **Audio** | TrueHD, DTS, DTS-HD, Atmos and E-AC3, decoded on the TV or passed through |
| **Transcoding** | Never (default), only when needed, or always. The player shows `TRANSCODE` while it's on |
| **Mislabelled HEVC** | Files that claim a higher level than they need still play directly |
| **Skipping** | Intros, recaps, previews, ads and credits: skip, ask or leave in, set for each |
| **Next episode** | Counts down from the credits, and asks if you're still watching after a while |
| **Glide Seek** | 6x, 30x, then 120x with thumbnails. It seeks once, when you let go |
| **Mini player** | Keeps the video in a corner while you browse. Turn it on in Settings > Playback |

<br>
</details>
<details>
<summary><picture><img src="docs/readme/bar-subs.webp" width="95%" align="middle" alt="Subtitles"></picture></summary>
<br>

<img align="right" src="docs/readme/sub-picker.webp" width="420" alt="The subtitle picker, listing embedded tracks and an external ASS file.">

- **Embedded:** SRT, WebVTT, TTML, ASS, PGS and VobSub
- **Separate files:** SRT, WebVTT, TTML and ASS
- **Plain subtitles:** change the size, colour, position and delay
- **Styled subtitles:** keep their own fonts, colours and placement
- **Per series:** your language choice is remembered
- **Colours and blur** match what scripts made for VSFilter expect

<br clear="right">

<br>
</details>
<details>
<summary><picture><img src="docs/readme/bar-library.webp" width="95%" align="middle" alt="Library and menus"></picture></summary>
<br>

- Filter by watched, genre or decade. Sort by name, date, year or length.
- The ··· menu plays a random episode or the next unwatched one, marks a season as watched, or adds to a collection.
- A series opens on the season you're on.
- Add as many servers and accounts as you like. Lock any of them with a pattern on the remote's arrows.
- English and French, following your TV's language.

<br>
</details>
<details>
<summary><picture><img src="docs/readme/bar-seerr.webp" width="95%" align="middle" alt="Seerr requests"></picture></summary>
<br>

- Browse trending, upcoming, films and TV, with sorting and genres.
- Keep a watchlist, and see it first when you open Discover.
- Request in HD or 4K and choose the quality, folder and seasons.
- Without a Seerr server it stays hidden and makes no requests.

<br>
</details>
<details>
<summary><picture><img src="docs/readme/bar-music.webp" width="95%" align="middle" alt="Music"></picture></summary>
<br>

<img align="right" src="docs/readme/album.webp" width="420" alt="An album page with its track list and the music bar along the bottom.">

- Gapless playback of the original files
- A queue you can rearrange
- Instant Mix, favourites and playlists
- A visualizer that follows the beat in your colour
- Drifting cover art after two idle minutes

<br clear="right">

<br>
</details>
<details>
<summary><picture><img src="docs/readme/bar-together.webp" width="95%" align="middle" alt="Watch together"></picture></summary>
<br>

- Start a room from any title and others on your server can join.
- When one person pauses or skips, everyone does.
- It uses Jellyfin's SyncPlay, so there's no plugin to install.

<br>
</details>
<details>
<summary><picture><img src="docs/readme/bar-privacy.webp" width="95%" align="middle" alt="Privacy"></picture></summary>
<br>

- No analytics and no crash reporting.
- Update checks ask GitHub for the latest version, and you can turn them off.
- Bug reports only go out when you send them yourself.

<br>
</details>
<details>
<summary><picture><img src="docs/readme/bar-hood.webp" width="95%" align="middle" alt="Under the hood"></picture></summary>
<br>

- The library, syncing and every playback decision are written in Rust. Kotlin and Compose draw the interface.
- Changes on the server arrive live, without a refresh.
- The app ships with a Baseline Profile for faster starts.
- [docs/10](docs/10-perf-logging.md) explains what we time and how.

<br>
</details>
<details>
<summary><picture><img src="docs/readme/bar-adb.webp" width="95%" align="middle" alt="Control it from adb"></picture></summary>
<br>

Play an item (resumes where you left off):

```sh
adb shell am start -a tv.jellybeam.action.PLAY \
  -p tv.jellybeam --es tv.jellybeam.extra.ITEM_ID '<item-id>'
```

```sh
adb shell am start -a android.intent.action.VIEW \
  -p tv.jellybeam -d 'jellybeam://play/<item-id>'
```

Start from the beginning, or at a time (milliseconds for the extra, seconds for the link):

```sh
adb shell am start -a tv.jellybeam.action.PLAY -p tv.jellybeam \
  --es tv.jellybeam.extra.ITEM_ID '<item-id>' --ez tv.jellybeam.extra.START_FROM_BEGINNING true
```

```sh
adb shell am start -a tv.jellybeam.action.PLAY -p tv.jellybeam \
  --es tv.jellybeam.extra.ITEM_ID '<item-id>' --el tv.jellybeam.extra.START_MS 1500000
```

```sh
adb shell am start -a android.intent.action.VIEW -p tv.jellybeam -d 'jellybeam://play/<item-id>?t=1500'
```

```sh
adb shell am start -a android.intent.action.VIEW -p tv.jellybeam -d 'jellybeam://play/<item-id>?from=start'
```

Sending PLAY for the item in the mini player brings it back fullscreen; add a start time to jump there instead. Sent while that item plays fullscreen, the same PLAY shrinks it into the mini player like Home does; send it again to expand.

Open an item's detail page:

```sh
adb shell am start -a android.intent.action.VIEW -p tv.jellybeam -d 'jellybeam://item/<item-id>'
```

Pause, play, stop or skip the video that's playing, and read where it is:

```sh
adb shell input keyevent KEYCODE_MEDIA_PAUSE
```

```sh
adb shell dumpsys media_session
```

`KEYCODE_MEDIA_PLAY`, `_STOP`, `_FAST_FORWARD` and `_REWIND` work the same way. Everything takes only a Jellyfin item id; the active account plays it.

<br>
</details>

## Build it yourself

Everything runs in one Docker container, so you don't need Android Studio or Rust installed.

```sh
./build.sh image     # once
./build.sh release   # minified APK with its Baseline Profile
./build.sh test      # Rust workspace tests, then Kotlin unit tests
```

Start with [docs/00](docs/00-START-HERE.md). [CONTRIBUTING.md](CONTRIBUTING.md) covers what we check before taking a change.

## Something broke?

<picture><img src="docs/readme/m-curious.webp" height="130" align="right" alt=""></picture>

On the TV, open **Settings > Troubleshooting > Report a problem** and scan the code with your phone. Your device and server version are already filled in, and attaching the log is up to you. You can also open an [issue](https://github.com/packetinspector/jellybeam/issues/new/choose).

On a Mac? Try [Jellybeam for macOS](https://github.com/packetinspector/jellybeam-macos).

<br clear="right">

<div align="center">

<picture><img src="docs/readme/m-sleepy.webp" height="130" alt=""></picture>

<sub>GPL-3.0-or-later. The Jellybeam name, wordmark and mascot are reserved; see <a href="TRADEMARKS.md">TRADEMARKS.md</a>.<br>Jellybeam is an independent project and is not affiliated with the Jellyfin project.<br>Screenshots show public-domain films and shows, Blender Foundation open movies (CC BY) and invented albums on a demo server.</sub>

</div>
