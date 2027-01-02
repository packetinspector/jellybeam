# 09 — Settings

The settings surface honors the architecture line: **Rust owns settings persistence
semantics and every decision that reads a setting; Kotlin renders the settings screen
and calls coarse-grained FFI.**

## Storage (Rust, core/ffi)

One `settings.json` in the core data dir (next to session.json), owned by the
ffi crate. Whole-record FFI, no per-field chatter:

- `get_settings() -> Settings` (uniffi Record; defaults when file absent)
- `set_settings(Settings)` — persist, update memory, and apply side effects
  (e.g. re-push NextUpOptions to the mirror). A persistence failure is logged;
  the in-memory change still applies.

Only changes to cutoff or rewatching options trigger an immediate Next Up
refresh; unrelated settings do not fetch that shelf. Playback preload
invalidation remains independent of this refresh decision.

JSON stores replace the previous file by renaming a complete temporary sibling;
a failed or interrupted write does not truncate the saved preferences. This is
atomic replacement, not a power-loss durability guarantee or a transaction with
the in-memory state and mirror side effects.

`Settings` fields (types from playback-policy::prefs where they exist):
- `next_up_cutoff_days: Option<u32>` + `next_up_rewatching: bool` → mapped onto
  media-cache `NextUpOptions` via `set_next_up_options` on apply.
- `accent_color: String` (default `pistacchio`) → the Appearance accent, stored as a
  key; Kotlin resolves it (`accentSchemeFor`) and an unknown key shows the default.
- `background_color: String` (default `notte`) → the Appearance background (Notte, Grafite,
  Notte blu, Nero), a key resolved by `groundSchemeFor`. It recolours the page, cards, panels,
  hairlines and scrims, the player's skip pills and toasts included; video, the OSD's own
  near-black scrims (docs/12 §0) and the ambient screen stay as they are; text, accent and
  season-chip state colours (filled, dashed, label) do not change; chip fills and borders follow the ground. The picker's third row; OK applies, Back keeps. Settings
  are device-wide, so an account switch keeps it. A cold start shows the Notte splash, then the
  saved ground once settings load.
- `visualizer_pattern: String` (default `swirl`), `visualizer_auto_change:
  bool` (default true) and `ambient_style: String` (`cover` default /
  `visualizer`) → the music visualizer's last chosen pattern, whether it
  changes patterns by itself, and what the ambient screen draws (docs/30 §8);
  keys are resolved in Kotlin, retired pattern keys open their successor and
  any other unknown key reads as the default.
- `hidden_library_ids: Vec<String>` → home_snapshot skips these views.
- `hide_watched_in_latest: bool` → latest(..., hide_watched) wiring.
- `home_shelf_size: u32` (presets [10,20,30], default 20) → the limit for
  resume, next_up, favorites and every latest shelf in home_snapshot.
- `home_show_favorites: bool` (default true) → whether home_snapshot returns
  the Favorites shelf; the drawer's Favorites entry ignores it (docs/07 §5).
- `home_collections: Vec<HomeCollection { account_key, id, name }>` (default
  empty) → the collection rows home_snapshot adds for the installed account, in
  list order (docs/07 §1). `name` is for showing the entry once the collection is
  gone; a removed account's entries stay, so signing in again brings them back.
- `home_collections_shuffle: bool` (default false) → device-wide; every
  collection row takes a new order each local day.
- `home_resume_art: ResumeArt` (`Episode` default / `SeriesThumb` / `Poster`) →
  Kotlin-only: the art Continue Watching and Next Up draw (docs/07 §1). `load`
  maps the retired bool `home_resume_posters: true` to `Poster` when the new key
  is absent; the new key wins, and the old key is never written back.
- `startup_screen: Option<String>` (view id; None = Home) — Kotlin resolves at
  launch, stale id falls back to Home (docs/07 §5).
- `skip_back_secs/skip_forward_secs: u32` (SkipLengthPrefs semantics; presets
  [5,10,15,30,60], default 10/10) — PlaybackScreen seek magnitudes.
- `language: LanguagePrefs` (audio/subtitle + SubtitleMode) — consumed by
  `resolve_track_selection` in the player's prepare/load path.
- Subtitle style: `subtitle_scale`, `subtitle_position`, `subtitle_bold`,
  `subtitle_background_opacity`, `subtitle_color` (White default / SoftWhite /
  Yellow / LightGreen) and `subtitle_use_system_style` (Android's caption
  style replaces color, bold, background and edge; size and position still
  apply). Curated presets only, no free color picker: four colors cover
  the real needs (HDR glare, classic yellow, color-vision preference) and
  the system toggle is the escape hatch.
  `subtitle_full_ass_styling` (default false while it is new) renders
  ASS/SSA tracks as authored through the substation overlay (docs/13); off
  keeps Media3's simplified text rendering. These style presets never apply to
  those tracks either way.
- `autoplay: AutoplayPrefs` (enabled, delay_secs; default true/10).
- `playback_quality: PlaybackQuality` (DirectPlay default / Auto / Cap {
  max_bps }) — docs/18; read by `prepare_playback` and
  `prepare_transcode_fallback`, never by Kotlin's playback path directly.
- Per-series track memory: separate `track-prefs.json` (SeriesTrackPref map),
  owned by the ffi crate the same way as `settings.json`.

## Kotlin

- Settings screen (Jellybeam style, D-pad list; reachable from the nav drawer) —
  reads/writes the whole record via CoreGateway.
- Row changes update the UI immediately and serialize their whole-record writes
  in input order, so a slow earlier save cannot overwrite a newer selection.
- Consumers re-read via a `settingsFlow` (ChangeEvent-style callback or simple
  StateFlow refreshed after set_settings). Changing a setting Home reads also
  sends `Refresh`, so a retained Home re-reads.
- A saved value this build can't read falls back to that field's default; the
  rest of the record loads.
- Track selection: `resolve_track_selection` runs in the prepare/load path, backed by
  per-series memory and subtitle mode, with the Media3 track mapping in `PlayerHolder`.
