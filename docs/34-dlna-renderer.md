# 34 — Home Assistant media player (DLNA renderer)

Status: implemented for the next release.

With **Show in Home Assistant** on, the TV announces itself on the local
network as a UPnP MediaRenderer. Home Assistant's built-in DLNA Digital Media
Renderer integration discovers it, without HACS, a phone or a pairing step,
and shows it as a `media_player`: what is playing, its state, position and
art, with play, pause, stop, seek, next, previous, volume and play_media.
Every command goes through the docs/31 remote-control owners, so it behaves
exactly like a Jellyfin "Play on" command.

## Setup in Home Assistant

The TV shows up by discovery, or by adding `http://<tv-ip>:8202/desc.xml` by
hand. Control (pause, seek, stop, volume) needs nothing else. To start media
from HA's media browser, add one Jellyfin integration in HA pointed at the
same server address the TV signs in with (a multi-server proxy's address, if
the TV uses one) and with the same account. The renderer plays the item id in
the URL HA sends, so ids from any other server don't resolve and that play
fails. HA's Jellyfin integration handles several servers poorly, so use one.

## 1. Lifecycle

- The setting (`dlna_renderer`, default off) only counts while **Allow remote
  control** is on; `CapsInput::dlna_mode` combines the two, and the volume
  mode (fixed or adjustable) comes from docs/31 §4.4.
- One owner task (`core/ffi/src/dlna/mod.rs` `Renderer::run`) is spawned the
  first time the mode turns on and lives as long as the core. With the
  setting never on, nothing is spawned, bound or sent.
- The renderer is open while the mode is on and the app is in the foreground
  or a stream plays (`now_playing`). After that it lingers 60 s in the
  background, then closes. Closing sends `ssdp:byebye` and drops every
  subscription. `lifecycle` is the pure rule, pinned by `lifecycle_table`.
- Announcing: SSDP NOTIFYs are sent from an unbound socket toward
  239.255.255.250:1900. Nothing binds port 1900 and no multicast lock or
  permission is needed. Each NOTIFY repeats NT in an `ST:` header, because
  HA's matcher keys on it.
- On opening, on a foreground edge, after any failed event (§3) and when the
  route IP changes (probed on each wake while open, without a send), the task
  announces again. It sends `byebye` ×2 then `alive` ×2, the form that makes
  HA reconnect after its own restart or a new TV IP. Only a foreground edge
  while HA is connected on the same IP (a fresh subscription, or a request in
  the last minute) sends `alive` alone (`reannounce_kinds`).
- Every 15 minutes while open (playback included), a deadline set when the
  renderer opens checks whether HA is connected: a fresh subscription, or a
  request within the last minute from an HA that polls because its SUBSCRIBE
  was refused. Connected, nothing is sent; otherwise the full byebye-then-alive
  goes out, so an HA that was down at the open finds the TV within 15 minutes.
  Other wakes don't move the deadline; closing clears it.

## 2. HTTP surface (port 8202)

The port is fixed, so HA's stored location and a manual add by URL survive
restarts. One connection is served at a time, bounded at 5 s and 16 KiB.

- Every request must carry an IP-literal `Host`, so a DNS-rebinding web page
  can't reach it. A POST must name its `SOAPACTION`.
- `GET /desc.xml` is the device description: friendlyName
  `Jellybeam (<device>)`, UDN derived from the install id (never the raw id).
  All three services are listed (AVTransport, RenderingControl,
  ConnectionManager); HA refuses a renderer without them.
- `GET /avt.xml`, `/rc.xml`, `/cm.xml` are the SCPDs. `/rc.xml` lists
  SetVolume and SetMute only while the volume mode is adjustable.
- `POST /ctl/{avt,rc,cm}` is SOAP, answered in that service's URN (never one
  the `SOAPACTION` names):
  - reads: GetTransportInfo, GetPositionInfo (RelTime from the session's
    last position; TrackMetaData DIDL with title, series, season, episode,
    artist, album, duration and art), GetMediaInfo, GetCurrentTransportActions,
    GetProtocolInfo, GetVolume, GetMute. GetProtocolInfo answers `*`: HA's media
    browser offers play only on items whose file type the renderer lists, and
    `*` lists every type;
  - commands: Play, Pause, Stop, Seek (REL_TIME), Next, Previous, through
    `deliver_remote` with the playing track's account epoch. A parked
    account's track takes no commands. Play and Stop while idle or parked
    succeed and do nothing: HA sends Stop before every play_media and Play
    after one only when it last saw the TV not playing;
  - play_media: SetAVTransportURI takes the item id from the URI (any
    Jellyfin `/Videos/<id>/`, `/Audio/<id>/`, `/Items/<id>` ending the path,
    or `jellybeam://play/<id>`; the query, with any token, is dropped),
    resolves it through `enrich_play` on the installed account within the
    5 s bound, plays it, then answers. An id that resolves to nothing, or an
    account no longer installed once it resolves, is the fault. So a SetAVTransportURI
    meant only to preload (HA's `autoplay: false`) plays too;
  - SetVolume and SetMute only when the volume mode is adjustable; the
    RenderingControl event echoes the commanded level.
  Anything else returns the one SOAP fault (501).
- `GET /art/<id>` serves the playing item's Primary image (600 px JPEG)
  through the signed-in client; 404 when nothing plays. No reply carries a
  token.
- `SUBSCRIBE` / `UNSUBSCRIBE /evt/{avt,rc,cm}`: see §3.

## 3. Events (GENA)

- A subscription lasts 300 s; HA renews 60 s before it ends. The callback
  must point at the subscriber's own IP (no SSRF), with at most 4
  subscriptions per peer and 16 in all.
- Events are LastChange (`TransportState` for AVTransport, which on STOPPED
  also empties `CurrentTrackMetaData`, `CurrentTrackURI` and
  `CurrentTrackDuration` so HA drops the last title; `Volume` and `Mute` for
  RenderingControl) sent with a 2 s timeout from a client that never follows
  a redirect. A failed event, the first after SUBSCRIBE and the volume echo
  included, drops its subscription, and the next pass announces in full
  (§1). HA re-reads GetPositionInfo after every event
  and polls every 10 s while playing or paused.

## 4. Cost

- Off: nothing (`setting_off_spawns_nothing_and_on_spawns_once`).
- On and closed: one parked task; while a receiver exists `StateGuard::drop`
  derives `now_playing` on state changes. That holds until the process ends,
  even after the setting goes off.
- On and open: a listener on 8202; per GetPositionInfo, one mirror-first
  item read; per art request, one image fetch; one timer wake per 15 minutes.

## 5. Tests

`core/jellyfin-api/src/dlna.rs` (wire text, DIDL golden, id parsing, no
redirect) and `core/ffi/src/dlna/mod.rs` (lifecycle and re-announce tables;
loopback runs of HA's configure flow, state edges, commands, play_media,
art, HTTP guards, dead callbacks, linger and the spawn-once rule).

## 6. Known limits

- The listener binds every interface, so any network the TV is on (a VPN
  included) reaches it, not only the LAN the announce goes to.
- Connections are served one at a time; a client that stalls holds the
  others for up to 5 s.
- The TV announces but does not answer M-SEARCH: an HA that never saw it
  finds it at the next open, foreground edge or 15-minute re-announce.
- A seek made on the TV reaches HA at its next 10 s poll; only transport
  state changes are evented.
