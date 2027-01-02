//! docs/34: the DLNA renderer HA discovers as a media_player. One owner task opens, lingers,
//! closes and announces it; each HTTP connection is a task answering one request.

use std::net::{IpAddr, Ipv4Addr, SocketAddr, SocketAddrV4};
use std::sync::Weak;
use std::time::{Duration, SystemTime};

use httparse::{Request, Status, EMPTY_HEADER};
use jellyfin_api::{dlna, models::BaseItemDto, JellyfinClient};
use jellyfin_core::{RemoteControl, Volume, FALLBACK_VOLUME};
use media_cache::AppPresence;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream, UdpSocket};
use tokio::sync::watch;

use crate::object::{live_session_locked, JellybeamCore, SharedState, State};
use crate::remote::{deliver_remote, volume_source, CapsInput, RemoteCommandFfi};

/// docs/34 §2: fixed, so a stored LOCATION and a manual add survive restarts.
pub(crate) const PORT: u16 = 8202;
pub(crate) const SSDP_GROUP: SocketAddr =
    SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::new(239, 255, 255, 250), 1900));
const LINGER: Duration = Duration::from_millis(if cfg!(test) { 1_000 } else { 60_000 });
/// docs/34 §1: while open and HA isn't connected, the full announce repeats this often.
const REANNOUNCE: Duration = Duration::from_millis(if cfg!(test) { 6_000 } else { 900_000 });
/// Bounds one connection; connections are served in turn, so this is also the longest stall.
const DEADLINE: Duration = Duration::from_millis(if cfg!(test) { 500 } else { 5_000 });
const GRANT: Duration = Duration::from_secs(300);
/// HA renews 60 s before a grant ends (G6), so a sub with more left is still held.
const FRESH: Duration = Duration::from_secs(30);
const MAX_BODY: usize = 16 * 1024;
const MAX_SUBS: usize = 16;
const MAX_ART: usize = 2 << 20;
const MAX_PEER_SUBS: usize = 4;
/// Byebye before alive is what makes HA reconnect after a restart or a new IP (K10-K12).
const FULL: &[&str] = &[dlna::BYEBYE, dlna::BYEBYE, dlna::ALIVE, dlna::ALIVE];
const OK: &str = "200 OK";
const BAD: &str = "400 Bad Request";
const REFUSED: &str = "412 Precondition Failed";
const NOT_FOUND: &str = "404 Not Found";

/// The playing session; `epoch` is the account it reports to, and `parked` holds while that is not
/// the installed account, which then takes no commands.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct LiveTrack {
    pub(crate) play_session_id: String,
    pub(crate) item_id: String,
    pub(crate) epoch: u64,
    pub(crate) paused: bool,
    pub(crate) parked: bool,
}

/// Redacts the ids: they name the viewer's media. Prints `LiveTrack(epoch, paused, parked)`.
impl std::fmt::Debug for LiveTrack {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "LiveTrack{:?}", (self.epoch, self.paused, self.parked))
    }
}

/// Until when a background idle spell keeps the renderer open; `None` while none runs.
type Until = Option<SystemTime>;
type Subs = Vec<Sub>;

/// The owner task's state its handlers share: the GENA subs, whether an event to one failed
/// since the last announce pass, and when a request last came in.
#[derive(Default)]
struct Held {
    subs: Subs,
    failed: bool,
    seen: Option<SystemTime>,
}

/// docs/34 §3: one GENA subscription; `seq` is its next event's SEQ.
pub(crate) struct Sub {
    sid: String,
    svc: &'static str,
    cb: String,
    seq: u32,
    expires: SystemTime,
}

/// docs/34 §2: the owner task's fixed inputs; its subscriptions and socket live in [`Self::run`].
pub(crate) struct Renderer {
    pub(crate) state: Weak<SharedState>,
    pub(crate) http: jellyfin_api::HttpClient,
    pub(crate) udn: String,
    pub(crate) desc: String,
    pub(crate) playing: watch::Receiver<Option<LiveTrack>>,
}

pub(crate) fn is_on(caps: CapsInput) -> bool {
    caps.dlna_mode()
        .is_some_and(|mode| mode != RemoteControl::Off)
}

/// docs/34 §1: whether the renderer is open and until when a linger holds it: open while on and
/// foreground or playing; once open, a background idle spell keeps it [`LINGER`] past its start.
fn lifecycle(on: bool, active: bool, open: bool, linger: Until, now: SystemTime) -> (bool, Until) {
    let until = linger.unwrap_or(now + LINGER);
    match (on, active, open) {
        (true, true, _) => (true, None),
        (true, false, true) if now < until => (true, Some(until)),
        _ => (false, None),
    }
}

/// docs/34 §1: alive only while HA is connected on an unchanged route IP (a sub with more than
/// [`FRESH`] left, or a request within [`LINGER`] from an HA that polls); else the full
/// byebye-then-alive, the one HA reconnects on.
fn reannounce_kinds(held: &Held, same_ip: bool, now: SystemTime) -> &'static [&'static str] {
    let polled = held.seen.is_some_and(|at| at + LINGER > now);
    let held = same_ip && (polled || held.subs.iter().any(|s| s.expires > now + FRESH));
    &FULL[if held { 2 } else { 0 }..]
}

/// A UDP socket connected toward `target` (nothing sent) and its local address, the route IP;
/// `None` without a route.
async fn connect_toward(target: SocketAddr) -> Option<(UdpSocket, IpAddr)> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).await.ok()?;
    socket.connect(target).await.ok()?;
    let ip = socket.local_addr().ok()?.ip();
    Some((socket, ip))
}

/// Sends `kinds(route IP)` for every NT from [`connect_toward`]'s socket; `None` without a route.
async fn announce(
    udn: &str,
    port: u16,
    target: SocketAddr,
    kinds: impl FnOnce(IpAddr) -> &'static [&'static str],
) -> Option<IpAddr> {
    let (socket, ip) = connect_toward(target).await?;
    let location = format!("http://{ip}:{port}/desc.xml");
    for nts in kinds(ip) {
        for packet in dlna::ssdp_packets(udn, &location, nts) {
            let _ = socket.send(packet.as_bytes()).await;
        }
    }
    Some(ip)
}

async fn or_pending<F: std::future::Future>(future: Option<F>) -> F::Output {
    match future {
        Some(future) => future.await,
        None => std::future::pending().await,
    }
}

impl Renderer {
    /// docs/34 §1: the owner task. Applies [`lifecycle`] on every wake; re-announces on a
    /// foreground edge, and in full after a failed event (K23), on a new route IP, probed each
    /// wake while open, or each [`REANNOUNCE`] while open and HA isn't connected; sends AVTransport events on each `now_playing` change; serves one
    /// connection at a time. Ends when the core drops.
    pub(crate) async fn run(
        mut self,
        mut caps: watch::Receiver<CapsInput>,
        mut presence: watch::Receiver<AppPresence>,
        port: u16,
        target: SocketAddr,
    ) {
        let mut held = Held::default();
        let mut open: Option<(TcpListener, u16)> = None;
        let (mut linger, mut route, mut was_fg) = (None, None, false);
        let (mut due, mut tick) = (None, false);
        loop {
            let fg = *presence.borrow_and_update() == AppPresence::Foreground;
            let on = is_on(*caps.borrow_and_update());
            let active = fg || self.playing.borrow().is_some();
            let now = SystemTime::now();
            let (want, until) = lifecycle(on, active, open.is_some(), linger, now);
            linger = until;
            let moved = open.is_some() && connect_toward(target).await.map(|(_, ip)| ip) != route;
            match (open.as_ref().map(|(_, local)| *local), want) {
                (None, true) => {
                    let bound = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port)).await;
                    if let Ok(listener) = bound.inspect_err(|e| tracing::warn!(%e, "dlna bind")) {
                        let local = listener.local_addr().map_or(port, |a| a.port());
                        route = announce(&self.udn, local, target, |_| FULL).await;
                        open = Some((listener, local));
                        due = Some(tokio::time::Instant::now() + REANNOUNCE);
                    }
                }
                (Some(_), false) => {
                    (open, due) = (None, None);
                    held = Held::default();
                    announce(&self.udn, port, target, |_| &FULL[..2]).await;
                }
                (Some(local), true)
                    if held.failed
                        || moved
                        || (fg && !was_fg)
                        // docs/34 §1: the interval alone sends nothing to a connected HA.
                        || (tick && reannounce_kinds(&held, true, now).len() == FULL.len()) =>
                {
                    let trusted = |ip| !held.failed && Some(ip) == route;
                    let kinds = |ip| reannounce_kinds(&held, trusted(ip), now);
                    route = announce(&self.udn, local, target, kinds).await;
                }
                _ => {}
            }
            (was_fg, held.failed, tick) = (fg, false, false);
            tokio::select! {
                changed = caps.changed() => if changed.is_err() { return },
                changed = presence.changed() => if changed.is_err() { return },
                changed = self.playing.changed() => match changed {
                    Ok(()) => self.emit(&mut held, |s| s.svc == "avt", None).await,
                    Err(_) => return,
                },
                // A deadline, not a sleep per wake: HA's polls would otherwise push it back forever.
                () = or_pending(due.map(tokio::time::sleep_until)) => {
                    (due, tick) = (Some(tokio::time::Instant::now() + REANNOUNCE), true);
                }
                accepted = or_pending(open.as_ref().map(|(l, _)| l.accept())) => {
                    // An accept error (EMFILE) repeats at once; a pause keeps it from spinning.
                    let Ok((tcp, peer)) = accepted else {
                        tokio::time::sleep(Duration::from_millis(100)).await;
                        continue;
                    };
                    held.seen = Some(SystemTime::now());
                    let served = self.serve(&mut held, tcp, peer.ip());
                    if let Ok(Some(sid)) = tokio::time::timeout(DEADLINE, served).await {
                        self.emit(&mut held, |s| s.sid == sid, None).await;
                    }
                }
                () = or_pending(linger.map(|at| {
                    tokio::time::sleep(at.duration_since(SystemTime::now()).unwrap_or_default())
                })) => {}
            }
        }
    }

    /// docs/34 §2: reads one request (a head and at most [`MAX_BODY`]), answers it and closes;
    /// returns a new subscription's SID, whose first event follows the reply.
    async fn serve(&self, held: &mut Held, mut tcp: TcpStream, peer: IpAddr) -> Option<String> {
        let mut buf = Vec::new();
        let (reply, sid) = loop {
            buf.reserve(4096);
            if tcp.read_buf(&mut buf).await.ok()? == 0 || buf.len() > MAX_BODY + 4096 {
                break (dlna::http_response(BAD, "", ""), None);
            }
            let mut headers = [EMPTY_HEADER; 32];
            let mut req = Request::new(&mut headers);
            let Ok(Status::Complete(head)) = req.parse(&buf) else {
                continue;
            };
            match header(&req, "CONTENT-LENGTH").map_or(Some(0), |v| v.parse().ok()) {
                Some(len) if len <= MAX_BODY && buf.len() < head + len => continue,
                Some(len) if len <= MAX_BODY => {
                    let body = std::str::from_utf8(&buf[head..head + len]).unwrap_or_default();
                    break self.respond(held, &req, body, peer).await;
                }
                _ => break (dlna::http_response(BAD, "", ""), None),
            }
        };
        let _ = tcp.write_all(&reply).await;
        sid
    }

    /// docs/34 §2: `Host` must be an IP literal on every method, so a DNS-rebinding page can't
    /// read us, and a POST must name its SOAPACTION.
    async fn respond(
        &self,
        held: &mut Held,
        req: &Request<'_, '_>,
        body: &str,
        peer: IpAddr,
    ) -> (Vec<u8>, Option<String>) {
        let ip_host = header(req, "HOST")
            .is_some_and(|h| h.parse::<SocketAddr>().is_ok() || h.parse::<IpAddr>().is_ok());
        let ok = |body: &str| dlna::http_response(OK, "", body);
        let subs = &mut held.subs;
        let reply = match (req.method, req.path) {
            _ if !ip_host => dlna::http_response(BAD, "", ""),
            (Some("GET"), Some("/desc.xml")) => ok(&self.desc),
            (Some("GET"), Some("/avt.xml")) => ok(dlna::AVT_SCPD),
            (Some("GET"), Some("/rc.xml")) => {
                let mode = self.read(|s| s.remote_caps.borrow().dlna_mode());
                let fixed = mode == Some(RemoteControl::FixedVolume);
                // docs/34 §2: a fixed volume lists no SetVolume or SetMute, so HA offers no control.
                let rc = dlna::RC_SCPD.split_inclusive('\n');
                let kept: String = rc.filter(|l| !fixed || !l.contains("<name>Set")).collect();
                ok(&kept)
            }
            (Some("GET"), Some("/cm.xml")) => ok(dlna::CM_SCPD),
            (Some("GET"), Some(path)) if path.starts_with("/art/") => match self.art().await {
                Some(jpeg) => dlna::http_reply(OK, "image/jpeg", "", &jpeg),
                None => dlna::http_response(NOT_FOUND, "", ""),
            },
            (Some("POST"), _) => self.soap(held, req, body).await,
            (Some("SUBSCRIBE"), Some(path)) => match subscribe(subs, req, path, peer) {
                Some((sid, new)) => {
                    let headers = format!("SID: {sid}\r\nTIMEOUT: Second-300\r\n");
                    return (dlna::http_response(OK, &headers, ""), new.then_some(sid));
                }
                None => dlna::http_response(REFUSED, "", ""),
            },
            (Some("UNSUBSCRIBE"), _) => {
                let before = subs.len();
                subs.retain(|s| Some(s.sid.as_str()) != header(req, "SID"));
                dlna::http_response(if subs.len() < before { OK } else { REFUSED }, "", "")
            }
            _ => dlna::http_response(NOT_FOUND, "", ""),
        };
        (reply, None)
    }

    /// docs/34 §2: actions by SOAPACTION's name, answered in the URN of the control path posted to,
    /// never the header's: the reads, then the controls [`Self::command`] sends; every other
    /// action, and a control that can't go out, is the one fault.
    async fn soap(&self, held: &mut Held, req: &Request<'_, '_>, body: &str) -> Vec<u8> {
        let service = match req.path {
            Some("/ctl/avt") => "AVTransport",
            Some("/ctl/rc") => "RenderingControl",
            Some("/ctl/cm") => "ConnectionManager",
            _ => return dlna::http_response(NOT_FOUND, "", ""),
        };
        let Some(action) = header(req, "SOAPACTION") else {
            return dlna::http_response(BAD, "", "");
        };
        let (_, name) = action.trim_matches('"').split_once('#').unwrap_or_default();
        let state = transport_state(self.playing.borrow().as_ref());
        let args = match name {
            "GetTransportInfo" => format!("<CurrentTransportState>{state}</CurrentTransportState><CurrentTransportStatus>OK</CurrentTransportStatus><CurrentSpeed>1</CurrentSpeed>"),
            "GetPositionInfo" => {
                let at = self.read(|s| live_session_locked(s).map(|r| r.last_position()));
                let host = header(req, "HOST").unwrap_or_default();
                let item = self.live_item().await;
                let item = item.as_ref().map(|(id, dto)| (id.as_str(), dto));
                dlna::position_info(item, at.unwrap_or(0), host)
            }
            "GetMediaInfo" => "<NrTracks>1</NrTracks><MediaDuration>0:00:00</MediaDuration><CurrentURI></CurrentURI><CurrentURIMetaData></CurrentURIMetaData><NextURI></NextURI><NextURIMetaData></NextURIMetaData><PlayMedium>NETWORK</PlayMedium><RecordMedium>NOT_IMPLEMENTED</RecordMedium><WriteStatus>NOT_IMPLEMENTED</WriteStatus>".to_string(),
            "GetCurrentTransportActions" => "<Actions>Play,Pause,Stop,Seek,Next,Previous</Actions>".to_string(),
            "GetProtocolInfo" => format!("<Source></Source><Sink>{}</Sink>", dlna::SINK),
            "GetVolume" => format!("<CurrentVolume>{}</CurrentVolume>", self.volume().level),
            "GetMute" => format!("<CurrentMute>{}</CurrentMute>", u8::from(self.volume().muted)),
            _ if self.command(held, name, body).await.is_some() => String::new(),
            _ => return dlna::http_response("500 Internal Server Error", "", dlna::SOAP_FAULT),
        };
        dlna::http_response(OK, "", &dlna::soap_ok(service, name, &args))
    }

    /// docs/34 §2: a control action as the remote command it names, for the live track unless it
    /// plays an item or sets the volume; `None`, the fault, when it can't go out.
    async fn command(&self, held: &mut Held, name: &str, body: &str) -> Option<()> {
        use crate::remote::PlaystateCommandFfi as P;
        let track = self.playing.borrow().clone();
        let command = match name {
            "SetAVTransportURI" => {
                return self
                    .play(dlna::item_id_of(dlna::soap_arg(body, "CurrentURI")?)?)
                    .await;
            }
            "SetVolume" | "SetMute" => return self.set_volume(held, name, body).await,
            // docs/34 §2: HA brackets play_media with these, idle or parked; nothing here plays.
            "Play" | "Stop" if track.as_ref().is_none_or(|t| t.parked) => return Some(()),
            "Play" => P::Unpause,
            "Pause" => P::Pause,
            "Stop" => P::Stop,
            "Next" => P::NextTrack,
            "Previous" => P::PreviousTrack,
            "Seek" => P::Seek {
                position_ticks: dlna::ticks_of_hms(dlna::soap_arg(body, "Target")?)?,
            },
            _ => return None,
        };
        let epoch = track.filter(|t| !t.parked)?.epoch;
        deliver_remote(&self.state, epoch, RemoteCommandFfi::Playstate { command }).then_some(())
    }

    /// docs/34 §2: plays `item` on the installed account, resolved as a bus Play is, within the
    /// connection's [`DEADLINE`]; `None`, the fault, when it resolves to nothing or isn't delivered.
    async fn play(&self, item: &str) -> Option<()> {
        let epoch = self.read(|s| Some(s.account.current_client()?.0))?;
        let (client, mirror) = self.account(epoch)?;
        let request = jellyfin_api::PlayRequest::now(vec![item.to_string()]);
        let play = crate::remote::enrich_play(client, mirror, request).await?;
        deliver_remote(&self.state, epoch, play).then_some(())
    }

    /// docs/31 §4.4: SetVolume or SetMute to the current account while the volume is adjustable;
    /// the RC event echoes the commanded state, which the listener may not have applied yet.
    async fn set_volume(&self, held: &mut Held, name: &str, body: &str) -> Option<()> {
        use crate::remote::GeneralCommandFfi as G;
        let epoch = self.read(|s| {
            let adjustable =
                s.remote_caps.borrow().dlna_mode() == Some(RemoteControl::AdjustableVolume);
            adjustable.then_some(s.account.current_client()?.0)
        })?;
        let mut echo = self.volume();
        let command = if name == "SetVolume" {
            let level: u8 = dlna::soap_arg(body, "DesiredVolume")?.parse().ok()?;
            echo.level = level.min(100);
            G::SetVolume { level: echo.level }
        } else if matches!(dlna::soap_arg(body, "DesiredMute")?, "1" | "true") {
            echo.muted = true;
            G::Mute
        } else {
            echo.muted = false;
            G::Unmute
        };
        deliver_remote(&self.state, epoch, RemoteCommandFfi::General { command }).then_some(())?;
        self.emit(held, |s| s.svc == "rc", Some(echo)).await;
        Some(())
    }

    /// The live item's id and DTO, mirror first; `None` while idle or on a failed fetch.
    async fn live_item(&self) -> Option<(String, BaseItemDto)> {
        let track = self.playing.borrow().clone()?;
        let (client, mirror) = self.account(track.epoch)?;
        let fetch = JellybeamCore::fetch_play_item_async(&client, &mirror, &track.item_id, &[]);
        let dto = fetch.await.ok()?.dto;
        Some((track.item_id, dto))
    }

    /// docs/34 §2: the live item's Primary image, fetched with the account's token, which never
    /// reaches the reply; `None` while idle or on a failed fetch.
    async fn art(&self) -> Option<Vec<u8>> {
        let track = self.playing.borrow().clone()?;
        let (client, _) = self.account(track.epoch)?;
        let id = &track.item_id;
        let path = format!("/Items/{id}/Images/Primary?maxWidth=600&format=Jpg");
        client.fetch_delivery_bytes(&path, MAX_ART).await.ok()
    }

    /// The client and open mirror of account `epoch`, the current or the parked one.
    fn account(&self, epoch: u64) -> Option<(JellyfinClient, media_cache::Mirror)> {
        let account = self.read(|s| JellybeamCore::account_for_epoch_locked(s, epoch).ok())?;
        account.require_open().ok()
    }

    /// `read` over the core's state under one lock; `None` once the core is gone.
    fn read<T>(&self, read: impl FnOnce(&State) -> Option<T>) -> Option<T> {
        read(&self.state.upgrade()?.lock())
    }

    /// docs/34 §3: sends each picked live sub its service's current event, the RC level `echo` or
    /// else the listener's, and bumps its SEQ; a sub whose POST fails is dropped and sets
    /// `held.failed`.
    async fn emit(&self, held: &mut Held, pick: impl Fn(&Sub) -> bool, echo: Option<Volume>) {
        let now = SystemTime::now();
        held.subs.retain(|s| s.expires > now);
        let sends = held.subs.iter_mut().filter(|s| pick(s)).map(|s| {
            let (seq, body) = (s.seq, self.event(s.svc, echo));
            s.seq = seq.wrapping_add(1);
            dlna::gena_notify(&self.http, &s.cb, &s.sid, seq, body)
        });
        let sent = futures_util::future::join_all(sends).await;
        held.failed |= sent.contains(&false);
        let mut sent = sent.into_iter();
        held.subs
            .retain(|s| !pick(s) || sent.next().unwrap_or(true));
    }

    fn event(&self, svc: &str, echo: Option<Volume>) -> String {
        match svc {
            "avt" => {
                let state = transport_state(self.playing.borrow().as_ref());
                // docs/34 §3: STOPPED clears the track fields, or HA keeps showing the last title.
                let cleared = r#"<CurrentTrackMetaData val=""/><CurrentTrackURI val=""/><CurrentTrackDuration val="0:00:00"/>"#;
                let cleared = if state == "STOPPED" { cleared } else { "" };
                let inner = format!(r#"<TransportState val="{state}"/>{cleared}"#);
                dlna::last_change("AVT", &inner)
            }
            "rc" => {
                let Volume { level, muted } = echo.unwrap_or_else(|| self.volume());
                let muted = u8::from(muted);
                let inner = format!(
                    r#"<Volume channel="Master" val="{level}"/><Mute channel="Master" val="{muted}"/>"#
                );
                dlna::last_change("RCS", &inner)
            }
            _ => dlna::propertyset("SinkProtocolInfo", dlna::SINK),
        }
    }

    /// docs/31 §4.4: the listener's volume; [`FALLBACK_VOLUME`] without one, as a report reads it.
    fn volume(&self) -> Volume {
        let listener = self.read(|s| s.remote_listener.clone());
        listener.map_or(FALLBACK_VOLUME, |l| (volume_source(l).0)())
    }
}

/// docs/34 §3: a SID renews for [`GRANT`]; a new sub needs a callback on the peer's own IP (no
/// SSRF) within [`MAX_PEER_SUBS`] and [`MAX_SUBS`]. Returns the SID and whether it is new.
fn subscribe(subs: &mut Subs, req: &Request, path: &str, peer: IpAddr) -> Option<(String, bool)> {
    let now = SystemTime::now();
    subs.retain(|s| s.expires > now);
    let svc = path.strip_prefix("/evt/")?;
    let svc = ["avt", "rc", "cm"].into_iter().find(|s| *s == svc)?;
    if let Some(sid) = header(req, "SID") {
        subs.iter_mut().find(|s| s.sid == sid)?.expires = now + GRANT;
        return Some((sid.to_string(), false));
    }
    let cb = header(req, "CALLBACK")?.trim_matches(['<', '>']);
    let peers = |s: &&Sub| callback_ip(&s.cb) == Some(peer);
    let held = subs.iter().filter(peers).count();
    let room = held < MAX_PEER_SUBS && subs.len() < MAX_SUBS;
    (room && callback_ip(cb) == Some(peer)).then_some(())?;
    let sid = format!("uuid:{}", uuid::Uuid::new_v4());
    let (cb, expires) = (cb.to_string(), now + GRANT);
    subs.push(Sub {
        sid: sid.clone(),
        svc,
        cb,
        seq: 0,
        expires,
    });
    Some((sid, true))
}

fn transport_state(track: Option<&LiveTrack>) -> &'static str {
    match track.map(|t| t.paused) {
        None => "STOPPED",
        Some(true) => "PAUSED_PLAYBACK",
        Some(false) => "PLAYING",
    }
}

fn callback_ip(callback: &str) -> Option<IpAddr> {
    url::Url::parse(callback).ok()?.host_str()?.parse().ok()
}

fn header<'b>(req: &Request<'_, 'b>, name: &str) -> Option<&'b str> {
    let found = req
        .headers
        .iter()
        .find(|h| h.name.eq_ignore_ascii_case(name))?;
    std::str::from_utf8(found.value).ok().map(str::trim)
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};

    use super::*;
    use crate::object::tests::{
        auto_core, core_in_tempdir, core_with_two_versions, direct_play_fixture, playback_fixture,
        remote_recorder, switch_to_other_account, wait_until_for, RouteMockServer, OTHER_ITEM,
        TITLE,
    };
    use crate::object::JellybeamCore;
    use crate::remote::{GeneralCommandFfi, PlaystateCommandFfi, RemoteItems};
    use crate::settings::Settings;
    use crate::types::DeviceCaps;

    fn lo(last: u8) -> IpAddr {
        IpAddr::from([127, 0, 0, last])
    }

    /// Turns DLNA mode on and starts the renderer announcing to a loopback socket, on an
    /// ephemeral port; returns that socket.
    fn renderer(core: &JellybeamCore) -> std::net::UdpSocket {
        let ssdp = std::net::UdpSocket::bind("127.0.0.1:0").expect("ssdp socket");
        let state = core.lock_state();
        state.remote_caps.send_modify(|caps| {
            (caps.enabled, caps.dlna, caps.volume_adjustable) = (true, true, Some(true));
        });
        core.start_dlna_locked(&state, 0, ssdp.local_addr().expect("ssdp addr"));
        ssdp
    }

    /// Each packet's NTS until the socket is quiet for 300 ms, and the last LOCATION's port.
    fn announced(ssdp: &std::net::UdpSocket) -> (Vec<String>, u16) {
        let (mut nts, mut port, mut buf) = (Vec::new(), 0, [0u8; 2048]);
        ssdp.set_read_timeout(Some(Duration::from_secs(5)))
            .expect("timeout");
        while let Ok(n) = ssdp.recv(&mut buf) {
            ssdp.set_read_timeout(Some(Duration::from_millis(300)))
                .expect("timeout");
            let text = String::from_utf8_lossy(&buf[..n]).to_string();
            nts.push(header_of(&text, "NTS").unwrap_or_default());
            if let Some(location) = header_of(&text, "LOCATION") {
                let port_text = location
                    .rsplit(':')
                    .next()
                    .and_then(|p| p.split('/').next());
                port = port_text
                    .and_then(|p| p.parse().ok())
                    .expect("LOCATION port");
            }
        }
        (nts, port)
    }

    fn burst(kinds: &[&str]) -> Vec<String> {
        kinds
            .iter()
            .flat_map(|k| std::iter::repeat_n(k.to_string(), 6))
            .collect()
    }

    fn header_of(text: &str, name: &str) -> Option<String> {
        let head = text.split("\r\n\r\n").next()?;
        head.lines().find_map(|line| {
            let (key, value) = line.split_once(':')?;
            key.eq_ignore_ascii_case(name)
                .then(|| value.trim().to_string())
        })
    }

    /// Sends `request` from `from` and reads the reply until the renderer closes.
    fn send_from(core: &JellybeamCore, from: IpAddr, port: u16, request: &str) -> String {
        core.runtime().block_on(async {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            let socket = tokio::net::TcpSocket::new_v4().expect("socket");
            socket.bind((from, 0).into()).expect("bind source");
            let mut tcp = socket.connect((lo(1), port).into()).await.expect("connect");
            tcp.write_all(request.as_bytes()).await.expect("write");
            let mut reply = String::new();
            let _ = tcp.read_to_string(&mut reply).await;
            reply
        })
    }

    fn get(path: &str, host: &str) -> String {
        format!("GET {path} HTTP/1.1\r\nHost: {host}\r\n\r\n")
    }

    fn soap(service: &str, action: &str) -> String {
        soap_with(service, action, "")
    }

    /// A SOAP POST of `action` with `args` after its InstanceID, to `service`'s control path.
    fn soap_with(service: &str, action: &str, args: &str) -> String {
        let body = format!(
            r#"<?xml version="1.0"?><s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/"><s:Body><u:{action} xmlns:u="urn:schemas-upnp-org:service:{service}:1"><InstanceID>0</InstanceID>{args}</u:{action}></s:Body></s:Envelope>"#
        );
        let path = match service {
            "AVTransport" => "avt",
            "RenderingControl" => "rc",
            _ => "cm",
        };
        format!(
            "POST /ctl/{path} HTTP/1.1\r\nHost: 127.0.0.1\r\nSOAPACTION: \"urn:schemas-upnp-org:service:{service}:1#{action}\"\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        )
    }

    fn subscribe_to(svc: &str, callback: &str) -> String {
        format!("SUBSCRIBE /evt/{svc} HTTP/1.1\r\nHost: 127.0.0.1\r\nCALLBACK: <{callback}>\r\nNT: upnp:event\r\nTIMEOUT: Second-540\r\n\r\n")
    }

    fn with_sid(method: &str, svc: &str, sid: &str) -> String {
        format!("{method} /evt/{svc} HTTP/1.1\r\nHost: 127.0.0.1\r\nSID: {sid}\r\n\r\n")
    }

    fn status(reply: &str) -> &str {
        reply.lines().next().unwrap_or_default()
    }

    /// A callback server on `ip` (204 to a NOTIFY unless routed) and its `/notify` URL.
    fn sink(core: &JellybeamCore, ip: IpAddr) -> (String, RouteMockServer) {
        let server = core.runtime().block_on(RouteMockServer::start_on(ip));
        (format!("{}/notify", server.base_url), server)
    }

    /// Waits up to 5 s for `sink`'s `n` requests, then returns them all.
    fn events(sink: &RouteMockServer, n: usize) -> Vec<String> {
        let what = format!("{n} events");
        wait_until_for(
            Duration::from_secs(5),
            || sink.raw_requests().len() >= n,
            &what,
        );
        sink.raw_requests()
    }

    /// Waits for `sink`'s `nth` (from 1) event containing `needle`, e.g. a TransportState.
    fn wait_event(sink: &RouteMockServer, needle: &str, nth: usize) -> String {
        let named = || {
            sink.raw_requests()
                .into_iter()
                .filter(|r| r.contains(needle))
                .nth(nth - 1)
        };
        wait_until_for(Duration::from_secs(5), || named().is_some(), needle);
        named().expect("an event")
    }

    const OK_LINE: &str = "HTTP/1.1 200 OK";
    const FAULT_LINE: &str = "HTTP/1.1 500 Internal Server Error";

    fn sub(expires: SystemTime) -> Sub {
        let (sid, cb) = ("uuid:x".to_string(), "http://127.0.0.1:1/".to_string());
        Sub {
            sid,
            svc: "avt",
            cb,
            seq: 0,
            expires,
        }
    }

    #[test]
    fn lifecycle_table() {
        let t0 = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
        let ms = Duration::from_millis;
        let mut wrong = Vec::new();
        for on in [false, true] {
            for (fg, playing, open) in (0..8).map(|b| (b & 1 == 1, b & 2 == 2, b & 4 == 4)) {
                let active = fg || playing;
                let lingers = on && !active && open;
                let expected = (on && (active || open), lingers.then(|| t0 + LINGER));
                if lifecycle(on, active, open, None, t0) != expected {
                    wrong.push(format!("on {on} fg {fg} playing {playing} open {open}"));
                }
            }
        }
        let deadline = Some(t0 + LINGER);
        let rows = [
            (
                "a linger holds before its deadline",
                true,
                false,
                true,
                LINGER - ms(1),
                (true, deadline),
            ),
            (
                "a linger ends at its deadline",
                true,
                false,
                true,
                LINGER,
                (false, None),
            ),
            (
                "activity cancels a linger",
                true,
                true,
                true,
                ms(10),
                (true, None),
            ),
            (
                "setting off ends a linger",
                false,
                false,
                true,
                ms(10),
                (false, None),
            ),
            (
                "a closed renderer never lingers",
                true,
                false,
                false,
                ms(10),
                (false, None),
            ),
        ];
        for (name, on, active, open, after, expected) in rows {
            if lifecycle(on, active, open, deadline, t0 + after) != expected {
                wrong.push(name.to_string());
            }
        }
        assert!(wrong.is_empty(), "wrong rows: {wrong:?}");
    }

    #[test]
    fn reannounce_kinds_table() {
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
        let alive = &FULL[2..];
        let held = |subs, seen: Option<Duration>| Held {
            subs,
            failed: false,
            seen: seen.map(|ago| now - ago),
        };
        let rows: [(&str, Held, bool, &[&str]); 8] = [
            ("no sub", held(vec![], None), true, FULL),
            (
                "a sub with 31 s left",
                held(vec![sub(now + Duration::from_secs(31))], None),
                true,
                alive,
            ),
            (
                "a sub with 30 s left is due",
                held(vec![sub(now + FRESH)], None),
                true,
                FULL,
            ),
            (
                "a new route IP",
                held(vec![sub(now + GRANT)], None),
                false,
                FULL,
            ),
            (
                "one held sub among stale",
                held(vec![sub(now), sub(now + GRANT)], None),
                true,
                alive,
            ),
            (
                "a poll within the linger, no sub",
                held(vec![], Some(LINGER / 2)),
                true,
                alive,
            ),
            (
                "a poll a linger ago",
                held(vec![], Some(LINGER)),
                true,
                FULL,
            ),
            (
                "a recent poll on a new route IP",
                held(vec![], Some(LINGER / 2)),
                false,
                FULL,
            ),
        ];
        for (name, held, same_ip, expected) in rows {
            assert_eq!(reannounce_kinds(&held, same_ip, now), expected, "{name}");
        }
    }

    #[test]
    fn http_guards_refuse_names_missing_soapaction_big_bodies_and_stalls() {
        let (_dir, core) = core_in_tempdir();
        let ssdp = renderer(&core);
        let (_, port) = announced(&ssdp);
        let send = |request: &str| send_from(&core, lo(1), port, request);
        let ok = "HTTP/1.1 200 OK";
        assert_eq!(
            status(&send(&get("/desc.xml", &format!("127.0.0.1:{port}")))),
            ok
        );
        assert_eq!(status(&send(&get("/desc.xml", "127.0.0.1"))), ok, "bare IP");
        for host in ["renderer.test", "renderer.test:8202"] {
            assert_eq!(
                status(&send(&get("/desc.xml", host))),
                "HTTP/1.1 400 Bad Request",
                "{host}"
            );
            let named = soap("AVTransport", "GetTransportInfo")
                .replace("Host: 127.0.0.1", &format!("Host: {host}"));
            assert_eq!(
                status(&send(&named)),
                "HTTP/1.1 400 Bad Request",
                "POST to {host}"
            );
        }
        let no_action = "POST /ctl/avt HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: 0\r\n\r\n";
        assert_eq!(
            status(&send(no_action)),
            "HTTP/1.1 400 Bad Request",
            "no SOAPACTION"
        );
        let big = format!("POST /ctl/avt HTTP/1.1\r\nHost: 127.0.0.1\r\nSOAPACTION: \"x#GetTransportInfo\"\r\nContent-Length: {}\r\n\r\n", MAX_BODY + 1);
        assert_eq!(
            status(&send(&big)),
            "HTTP/1.1 400 Bad Request",
            "body over 16 KiB"
        );
        let unknown = send(&soap("AVTransport", "Record"));
        assert_eq!(status(&unknown), "HTTP/1.1 500 Internal Server Error");
        assert!(unknown.contains("<errorCode>501</errorCode>"), "{unknown}");
        let quoted = soap("AVTransport", "GetTransportInfo").replace(
            "SOAPACTION: \"urn:schemas-upnp-org:service:AVTransport:1#",
            "SOAPACTION: \"urn:x\"><y z=\"#",
        );
        let quoted = send(&quoted);
        let fixed =
            r#"<u:GetTransportInfoResponse xmlns:u="urn:schemas-upnp-org:service:AVTransport:1">"#;
        assert!(
            quoted.contains(fixed) && !quoted.contains("urn:x"),
            "the control path's URN, never the header's: {quoted}"
        );
        assert_eq!(
            status(&send(&get("/art", "127.0.0.1"))),
            "HTTP/1.1 404 Not Found"
        );

        let mut stalled = std::net::TcpStream::connect((lo(1), port)).expect("connect");
        stalled
            .write_all(b"GET /desc.xml HTTP/1.1\r\n")
            .expect("partial head");
        stalled
            .set_read_timeout(Some(DEADLINE * 6))
            .expect("timeout");
        assert_eq!(
            status(&send(&get("/desc.xml", "127.0.0.1"))),
            ok,
            "the next is served"
        );
        let mut cut = Vec::new();
        assert!(
            stalled.read_to_end(&mut cut).is_ok(),
            "the stall is closed, not left open"
        );
        assert!(cut.is_empty(), "a stall gets no reply");
    }

    #[test]
    fn ha_configure_flow_reads_descriptions_and_subscribes_three_services() {
        let (_dir, core) = core_in_tempdir();
        let ssdp = renderer(&core);
        let (_, port) = announced(&ssdp);
        let send = |from: u8, request: &str| send_from(&core, lo(from), port, request);
        let desc = send(1, &get("/desc.xml", "127.0.0.1"));
        for service in ["AVTransport", "RenderingControl", "ConnectionManager"] {
            assert!(
                desc.contains(&format!(
                    "<serviceId>urn:upnp-org:serviceId:{service}</serviceId>"
                )),
                "{service}"
            );
        }
        assert!(
            desc.contains("<friendlyName>Jellybeam (Android TV)</friendlyName>"),
            "{desc}"
        );
        assert!(desc.contains("<UDN>uuid:"), "{desc}");
        for (path, scpd) in [
            ("/avt.xml", dlna::AVT_SCPD),
            ("/rc.xml", dlna::RC_SCPD),
            ("/cm.xml", dlna::CM_SCPD),
        ] {
            assert!(send(1, &get(path, "127.0.0.1")).ends_with(scpd), "{path}");
        }
        let protocols = format!("<Sink>{}</Sink>", dlna::SINK);
        let reads = [
            ("ConnectionManager", "GetProtocolInfo", &*protocols),
            (
                "AVTransport",
                "GetTransportInfo",
                "<CurrentTransportState>STOPPED</CurrentTransportState>",
            ),
            (
                "AVTransport",
                "GetMediaInfo",
                "<PlayMedium>NETWORK</PlayMedium>",
            ),
            (
                "AVTransport",
                "GetCurrentTransportActions",
                "<Actions>Play,Pause,Stop,Seek,Next,Previous</Actions>",
            ),
            (
                "RenderingControl",
                "GetVolume",
                "<CurrentVolume>100</CurrentVolume>",
            ),
            (
                "RenderingControl",
                "GetMute",
                "<CurrentMute>0</CurrentMute>",
            ),
        ];
        for (service, action, part) in reads {
            let reply = send(1, &soap(service, action));
            let echo = format!(
                "<u:{action}Response xmlns:u=\"urn:schemas-upnp-org:service:{service}:1\">"
            );
            assert!(
                reply.contains(&echo) && reply.contains(part),
                "{action}: {reply}"
            );
        }

        let (callback, first_sink) = sink(&core, lo(1));
        let mut sids = Vec::new();
        for svc in ["avt", "rc", "cm"] {
            let reply = send(1, &subscribe_to(svc, &callback));
            assert_eq!(status(&reply), "HTTP/1.1 200 OK", "{svc}");
            assert_eq!(header_of(&reply, "TIMEOUT").as_deref(), Some("Second-300"));
            sids.push(header_of(&reply, "SID").expect("a SID"));
        }
        let firsts = events(&first_sink, 3);
        let parts = [
            "&lt;InstanceID val=&quot;0&quot;&gt;&lt;TransportState val=&quot;STOPPED&quot;/&gt;&lt;CurrentTrackMetaData val=&quot;&quot;/&gt;&lt;CurrentTrackURI val=&quot;&quot;/&gt;&lt;CurrentTrackDuration val=&quot;0:00:00&quot;/&gt;&lt;/InstanceID&gt;",
            "Volume channel=&quot;Master&quot; val=&quot;100&quot;",
            "<SinkProtocolInfo>*</SinkProtocolInfo>",
        ];
        for (sid, part) in sids.iter().zip(parts) {
            let first = firsts
                .iter()
                .find(|e| header_of(e, "SID").as_ref() == Some(sid))
                .expect("one first event per sub");
            assert!(first.starts_with("NOTIFY /notify HTTP/1.1"), "{first}");
            assert_eq!(header_of(first, "NT").as_deref(), Some("upnp:event"));
            assert_eq!(header_of(first, "SEQ").as_deref(), Some("0"));
            assert!(first.contains(part), "{part} in {first}");
        }

        let renewed = send(1, &with_sid("SUBSCRIBE", "avt", &sids[0]));
        assert_eq!(
            header_of(&renewed, "SID").as_ref(),
            Some(&sids[0]),
            "a renewal keeps its SID"
        );
        let unknown = "uuid:00000000-0000-4000-8000-000000000009";
        assert_eq!(
            status(&send(1, &with_sid("SUBSCRIBE", "avt", unknown))),
            "HTTP/1.1 412 Precondition Failed"
        );
        assert_eq!(
            status(&send(1, &with_sid("UNSUBSCRIBE", "avt", &sids[0]))),
            "HTTP/1.1 200 OK"
        );
        assert_eq!(
            status(&send(1, &with_sid("UNSUBSCRIBE", "avt", &sids[0]))),
            "HTTP/1.1 412 Precondition Failed"
        );
        assert_eq!(
            status(&send(1, &with_sid("SUBSCRIBE", "avt", &sids[0]))),
            "HTTP/1.1 412 Precondition Failed",
            "gone"
        );

        let (elsewhere, _elsewhere) = sink(&core, lo(2));
        let refused = "HTTP/1.1 412 Precondition Failed";
        assert_eq!(
            status(&send(1, &subscribe_to("avt", &elsewhere))),
            refused,
            "a callback off the peer's IP"
        );
        let (more, _more) = sink(&core, lo(1));
        for _ in 0..2 {
            assert_eq!(
                status(&send(1, &subscribe_to("avt", &more))),
                "HTTP/1.1 200 OK"
            );
        }
        assert_eq!(
            status(&send(1, &subscribe_to("avt", &more))),
            refused,
            "a fifth sub from one peer"
        );
        let mut keep = Vec::new();
        for peer in 2..=4 {
            let (callback, server) = sink(&core, lo(peer));
            for _ in 0..4 {
                assert_eq!(
                    status(&send(peer, &subscribe_to("avt", &callback))),
                    "HTTP/1.1 200 OK",
                    "peer {peer}"
                );
            }
            keep.push(server);
        }
        let (last, _last) = sink(&core, lo(5));
        assert_eq!(
            status(&send(5, &subscribe_to("avt", &last))),
            refused,
            "a seventeenth sub"
        );

        let _commands = remote_recorder(&core);
        let volume = send(1, &soap("RenderingControl", "GetVolume"));
        assert!(
            volume.contains("<CurrentVolume>37</CurrentVolume>"),
            "the listener's level: {volume}"
        );
        let mute = send(1, &soap("RenderingControl", "GetMute"));
        assert!(mute.contains("<CurrentMute>1</CurrentMute>"), "{mute}");
    }

    #[test]
    fn state_edges_notify_and_position_reads_follow_the_session() {
        let (_dir, core, _mock) = auto_core(vec![direct_play_fixture().1]);
        let ssdp = renderer(&core);
        let (_, port) = announced(&ssdp);
        let send = |request: &str| send_from(&core, lo(1), port, request);
        let read = |action: &str| send(&soap("AVTransport", action));
        let (callback, events) = sink(&core, lo(1));
        assert_eq!(
            status(&send(&subscribe_to("avt", &callback))),
            "HTTP/1.1 200 OK"
        );
        let seq = |event: &str| header_of(event, "SEQ").and_then(|n| n.parse::<u32>().ok());
        let stopped = seq(&wait_event(&events, "STOPPED", 1));

        let plan = core
            .prepare_playback_now("item-1".to_string(), false)
            .expect("plays");
        let playing = seq(&wait_event(&events, "PLAYING", 1));
        assert!(
            stopped == Some(0) && playing > stopped,
            "SEQ counts up: {stopped:?} {playing:?}"
        );
        assert!(read("GetTransportInfo").contains(">PLAYING<"));
        core.report_position(plan.play_session_id.clone(), 65 * dlna::TICKS_PER_SECOND);
        assert!(
            read("GetPositionInfo").contains("<RelTime>0:01:05</RelTime>"),
            "RelTime follows the report"
        );
        core.report_paused(plan.play_session_id.clone(), true);
        let paused = wait_event(&events, "PAUSED_PLAYBACK", 1);
        assert!(seq(&paused) > playing, "SEQ counts up");
        assert!(
            !paused.contains("RelTime"),
            "AVTransport events carry only TransportState"
        );
        assert!(read("GetTransportInfo").contains(">PAUSED_PLAYBACK<"));
        core.stop_playback(plan.play_session_id, 65 * dlna::TICKS_PER_SECOND);
        wait_event(&events, "STOPPED", 2);
        assert!(read("GetPositionInfo").contains("<RelTime>0:00:00</RelTime>"));
    }

    /// docs/34 §2: each transport action reaches the listener as its exact command, tagged with the
    /// live track's epoch; a parked track, or none, takes nothing and faults; volume goes out only
    /// while adjustable and its RC event carries the commanded state, not a re-read.
    #[test]
    fn commands_reach_the_listener_with_the_track_epoch_and_volume_echoes() {
        use PlaystateCommandFfi as P;
        let (_dir, core, _mock) = auto_core(vec![direct_play_fixture().1]);
        let ssdp = renderer(&core);
        let (_, port) = announced(&ssdp);
        let send = |service: &str, action: &str, args: &str| {
            send_from(&core, lo(1), port, &soap_with(service, action, args))
        };
        let delivered = remote_recorder(&core);
        assert_eq!(
            status(&send("AVTransport", "Pause", "")),
            FAULT_LINE,
            "idle"
        );
        assert!(
            delivered.try_recv().is_err(),
            "an idle Pause delivers nothing"
        );

        core.prepare_playback_now("item-1".to_string(), false)
            .expect("plays");
        let epoch = core.account_epoch();
        let seek = "<Unit>REL_TIME</Unit><Target>0:5:0</Target>";
        let rows = [
            ("Pause", "", P::Pause),
            ("Play", "", P::Unpause),
            ("Next", "", P::NextTrack),
            ("Previous", "", P::PreviousTrack),
            (
                "Seek",
                seek,
                P::Seek {
                    position_ticks: 300 * dlna::TICKS_PER_SECOND,
                },
            ),
            ("Stop", "", P::Stop),
        ];
        for (action, args, command) in rows {
            let reply = send("AVTransport", action, args);
            assert!(
                status(&reply) == OK_LINE && reply.contains(&format!("<u:{action}Response")),
                "{action}: {reply}"
            );
            let (at, got) = delivered.try_recv().expect("delivered before the reply");
            assert!(
                at == epoch && got == RemoteCommandFfi::Playstate { command },
                "{action}"
            );
        }
        let bad_seek = send("AVTransport", "Seek", "<Target>soon</Target>");
        assert_eq!(status(&bad_seek), FAULT_LINE, "an unreadable target");

        let (callback, events) = sink(&core, lo(1));
        let rc = send_from(&core, lo(1), port, &subscribe_to("rc", &callback));
        assert_eq!(status(&rc), OK_LINE);
        let level = |n: u8, muted: u8| {
            format!("Volume channel=&quot;Master&quot; val=&quot;{n}&quot;/&gt;&lt;Mute channel=&quot;Master&quot; val=&quot;{muted}&quot;")
        };
        wait_event(&events, &level(37, 1), 1);
        let general = |command| RemoteCommandFfi::General { command };
        let volume = [
            (
                "SetVolume",
                "<Channel>Master</Channel><DesiredVolume>70</DesiredVolume>",
                GeneralCommandFfi::SetVolume { level: 70 },
                level(70, 1),
            ),
            (
                "SetMute",
                "<Channel>Master</Channel><DesiredMute>0</DesiredMute>",
                GeneralCommandFfi::Unmute,
                level(37, 0),
            ),
        ];
        for (action, args, command, event) in volume {
            assert_eq!(status(&send("RenderingControl", action, args)), OK_LINE);
            let (at, got) = delivered.try_recv().expect("delivered");
            assert!(at == epoch && got == general(command), "{action}");
            wait_event(&events, &event, 1);
        }

        core.lock_state()
            .remote_caps
            .send_modify(|caps| caps.volume_adjustable = Some(false));
        let fixed = send(
            "RenderingControl",
            "SetVolume",
            "<DesiredVolume>70</DesiredVolume>",
        );
        assert_eq!(status(&fixed), FAULT_LINE, "a fixed volume");
        let scpd = send_from(&core, lo(1), port, &get("/rc.xml", "127.0.0.1"));
        assert!(
            scpd.contains("<name>GetVolume</name>")
                && !scpd.contains("<name>SetVolume</name>")
                && !scpd.contains("<name>SetMute</name>"),
            "a fixed volume lists no volume control: {scpd}"
        );
        switch_to_other_account(&core);
        assert_eq!(
            status(&send("AVTransport", "Pause", "")),
            FAULT_LINE,
            "parked"
        );
        assert_eq!(
            status(&send("AVTransport", "Stop", "")),
            OK_LINE,
            "a parked Stop succeeds, so HA's play_media goes on"
        );
        assert!(
            delivered.try_recv().is_err(),
            "fixed volume and a parked track deliver nothing"
        );
    }

    /// docs/34 §2: SetAVTransportURI plays its item at once, answered once it resolves, whether or
    /// not HA follows with Play; Play and Stop with no live track, or a parked one, succeed and
    /// deliver nothing; an id the server lacks, an account left and re-entered during the resolve,
    /// or no account faults and plays nothing; a command the listener throws on faults.
    #[test]
    fn play_media_sequence() {
        let id = "00000000-0000-4000-8000-0000000000a1";
        let uri = format!(
            "http://192.0.2.1:8096/Videos/{}/stream?static=true&ApiKey=tok",
            id.replace('-', "")
        );
        let set_uri = format!(
            "<CurrentURI>{}</CurrentURI><CurrentURIMetaData></CurrentURIMetaData>",
            dlna::escape(&uri)
        );
        let (_dir, core, mock) = auto_core(vec![direct_play_fixture().1]);
        let ssdp = renderer(&core);
        let (_, port) = announced(&ssdp);
        let send = |action: &str, args: &str| {
            status(&send_from(
                &core,
                lo(1),
                port,
                &soap_with("AVTransport", action, args),
            ))
            .to_string()
        };
        let delivered = remote_recorder(&core);
        let epoch = core.account_epoch();
        let plays_item = |got: Option<(u64, RemoteCommandFfi)>| {
            let ids = vec![id.to_string()];
            matches!(got, Some((at, RemoteCommandFfi::Play { play }))
                if at == epoch && play.items == RemoteItems::Video { ids })
        };
        assert_eq!(send("Stop", ""), OK_LINE, "HA's Stop from idle succeeds");
        assert!(delivered.try_recv().is_err(), "and delivers nothing");

        let item =
            serde_json::json!({ "Items": [{ "Id": id, "Type": "Movie", "MediaType": "Video" }] });
        mock.routes
            .route_with_query("GET", "/Items", "0000000000a1", 200, &item);
        let slow_item = mock
            .routes
            .gate_with_query("GET", "/Items", "0000000000a1", 0);
        let (waited, reply) = std::thread::scope(|scope| {
            let set = scope.spawn(|| send("SetAVTransportURI", &set_uri));
            std::thread::sleep(DEADLINE / 5);
            let waited = !set.is_finished() && delivered.try_recv().is_err();
            slow_item.open();
            (waited, set.join().expect("the SetAVTransportURI"))
        });
        assert!(
            waited,
            "SetAVTransportURI answers only once its item resolves"
        );
        assert_eq!(reply, OK_LINE, "a fetch inside the deadline plays");
        assert!(
            plays_item(delivered.try_recv().ok()),
            "a Play of the item, before the reply"
        );
        assert_eq!(send("Play", ""), OK_LINE, "HA's Play from idle succeeds");
        assert!(delivered.try_recv().is_err(), "and plays nothing twice");

        let plan = core
            .prepare_playback_now("item-1".to_string(), false)
            .expect("plays");
        assert_eq!(send("Stop", ""), OK_LINE);
        assert!(
            delivered.try_recv().ok()
                == Some((
                    epoch,
                    RemoteCommandFfi::Playstate {
                        command: PlaystateCommandFfi::Stop
                    }
                ))
        );
        assert_eq!(send("SetAVTransportURI", &set_uri), OK_LINE);
        assert!(
            plays_item(delivered.try_recv().ok()),
            "HA sends no Play while it saw PLAYING: the item plays anyway"
        );

        let unknown = "00000000-0000-4000-8000-0000000000a2";
        let none = serde_json::json!({"Items": [], "TotalRecordCount": 0});
        mock.routes
            .route_with_query("GET", "/Items", "0000000000a2", 200, &none);
        let set_unknown = set_uri.replace(&id.replace('-', ""), &unknown.replace('-', ""));
        assert_eq!(
            send("SetAVTransportURI", &set_unknown),
            FAULT_LINE,
            "an id the server lacks"
        );
        assert!(delivered.try_recv().is_err(), "and nothing plays");

        let fetched = mock.routes.log_snapshot();
        let hit = fetched
            .iter()
            .filter(|e| e.contains("/Items") && e.contains("0000000000a1"))
            .count();
        let slow_item = mock
            .routes
            .gate_with_query("GET", "/Items", "0000000000a1", hit);
        let (other, reply) = std::thread::scope(|scope| {
            let set = scope.spawn(|| send("SetAVTransportURI", &set_uri));
            std::thread::sleep(DEADLINE / 5);
            let other = switch_to_other_account(&core);
            core.switch_session(1 - other).expect("switches back");
            core.open_mirror().expect("reopens, as Kotlin does");
            slow_item.open();
            (other, set.join().expect("the SetAVTransportURI"))
        });
        assert_eq!(
            reply, FAULT_LINE,
            "the account was left and re-entered while it resolved"
        );
        assert!(
            delivered.try_recv().is_err(),
            "a stale resolve plays nothing"
        );
        core.switch_session(other).expect("parks the track");
        assert_eq!(send("Play", ""), OK_LINE, "a parked track's Play succeeds");
        assert_eq!(send("Stop", ""), OK_LINE, "and its Stop");
        assert!(
            delivered.try_recv().is_err(),
            "a parked track takes nothing"
        );
        core.switch_session(1 - other).expect("switches back");
        core.stop_playback(plan.play_session_id, 0);
        core.open_mirror().expect("reopens, as Kotlin does");
        let plan = core
            .prepare_playback_now("item-1".to_string(), false)
            .expect("plays");
        drop(delivered);
        assert_eq!(send("Pause", ""), FAULT_LINE, "a listener that throws");
        core.stop_playback(plan.play_session_id, 0);

        let (_idle_dir, idle) = core_in_tempdir();
        let (_, idle_port) = announced(&renderer(&idle));
        let idle_delivered = remote_recorder(&idle);
        let send = |action: &str, args: &str| {
            let request = soap_with("AVTransport", action, args);
            status(&send_from(&idle, lo(1), idle_port, &request)).to_string()
        };
        assert_eq!(
            send("SetAVTransportURI", &set_uri),
            FAULT_LINE,
            "no account"
        );
        assert!(
            idle_delivered.try_recv().is_err(),
            "no account: nothing goes out"
        );
    }

    /// docs/34 §2, docs/07 Several versions: a SetAVTransportURI naming a version's own id plays that
    /// id as named, asking nothing, and once it plays the renderer reports its title.
    #[test]
    fn a_version_id_plays_as_named_and_reports_its_title() {
        let (_dir, core, mock) = core_with_two_versions();
        let (_, info) = playback_fixture(
            "Sample Movie",
            &OTHER_ITEM.replace('-', ""),
            Some("mkv"),
            true,
            None,
            None,
            "s",
        );
        mock.route("POST", &format!("/Items/{TITLE}/PlaybackInfo"), 200, info);
        let ssdp = renderer(&core);
        let (_, port) = announced(&ssdp);
        let delivered = remote_recorder(&core);
        let uri = format!(
            "http://192.0.2.1:8096/Videos/{}/stream?static=true",
            OTHER_ITEM.replace('-', "")
        );
        let set_uri = format!(
            "<CurrentURI>{}</CurrentURI><CurrentURIMetaData></CurrentURIMetaData>",
            dlna::escape(&uri)
        );
        let reply = send_from(
            &core,
            lo(1),
            port,
            &soap_with("AVTransport", "SetAVTransportURI", &set_uri),
        );
        assert_eq!(
            status(&reply),
            OK_LINE,
            "the mirror places the version under its title"
        );
        let ids = vec![OTHER_ITEM.to_string()];
        assert!(
            matches!(delivered.try_recv(), Ok((_, RemoteCommandFfi::Play { play })) if play.items == RemoteItems::Video { ids }),
            "a Play of the version's own id, which the player starts without a picker"
        );

        core.prepare_playback_now(OTHER_ITEM.to_string(), false)
            .expect("plays");
        let info = send_from(&core, lo(1), port, &soap("AVTransport", "GetPositionInfo"));
        assert!(
            info.contains("&lt;dc:title&gt;Sample Movie&lt;/dc:title&gt;"),
            "{info}"
        );
        assert!(
            info.contains(&format!("/art/{TITLE}")),
            "the title's art: {info}"
        );
    }

    /// docs/34 §2: `/art` and GetPositionInfo's DIDL follow the live item only: 404 while idle, the
    /// server's image bytes without its token while playing.
    #[test]
    fn art_serves_only_current_item() {
        let (_dir, core, mock) = auto_core(vec![direct_play_fixture().1]);
        let mock = &mock.routes;
        mock.route(
            "GET",
            "/Items/item-1/Images/Primary",
            200,
            serde_json::json!("jpeg"),
        );
        let ssdp = renderer(&core);
        let (_, port) = announced(&ssdp);
        let art = || send_from(&core, lo(1), port, &get("/art/item-1", "127.0.0.1"));
        let not_found = "HTTP/1.1 404 Not Found";
        assert_eq!(status(&art()), not_found, "idle");

        let plan = core
            .prepare_playback_now("item-1".to_string(), false)
            .expect("plays");
        let info = send_from(&core, lo(1), port, &soap("AVTransport", "GetPositionInfo"));
        for part in [
            "&lt;dc:title&gt;Test Movie&lt;/dc:title&gt;",
            "&lt;upnp:albumArtURI&gt;http://127.0.0.1/art/item-1&lt;/upnp:albumArtURI&gt;",
        ] {
            assert!(info.contains(part), "{part} in {info}");
        }
        let image = art();
        assert!(
            image.starts_with("HTTP/1.1 200 OK\r\nContent-Type: image/jpeg\r\n"),
            "{image}"
        );
        assert!(
            image.ends_with("\r\n\r\n\"jpeg\""),
            "the server's bytes: {image}"
        );
        assert!(!image.contains("tok"), "no token in the reply");
        assert!(
            mock.log_snapshot()
                .iter()
                .any(|r| r.starts_with("GET /Items/item-1/Images/Primary?maxWidth=600&format=Jpg")),
            "{:?}",
            mock.log_snapshot()
        );
        core.stop_playback(plan.play_session_id, 0);
        assert_eq!(status(&art()), not_found, "idle again");
    }

    /// docs/34 §1, §3: any failed event, a first one after SUBSCRIBE included, drops its sub and
    /// re-announces in full, even while other fresh subs are held.
    #[test]
    fn a_dead_callback_drops_its_sub_and_reannounces_in_full() {
        let (_dir, core, _mock) = auto_core(vec![direct_play_fixture().1]);
        let ssdp = renderer(&core);
        let (_, port) = announced(&ssdp);
        let (callback, sink) = sink(&core, lo(1));
        let mut sids = Vec::new();
        for svc in ["avt", "rc", "cm"] {
            let reply = send_from(&core, lo(1), port, &subscribe_to(svc, &callback));
            sids.push(header_of(&reply, "SID").expect("a SID"));
        }
        events(&sink, 3);
        // The sink logs a request before it answers; the loop serves this only after the third reply.
        let desc = send_from(&core, lo(1), port, &get("/desc.xml", "127.0.0.1"));
        assert_eq!(status(&desc), "HTTP/1.1 200 OK");
        sink.route("NOTIFY", "/notify", 500, serde_json::Value::Null);

        core.prepare_playback_now("item-1".to_string(), false)
            .expect("plays");
        assert_eq!(
            announced(&ssdp).0,
            burst(FULL),
            "a failed event re-announces byebye first, though rc and cm hold fresh subs"
        );
        let renew = send_from(&core, lo(1), port, &with_sid("SUBSCRIBE", "avt", &sids[0]));
        assert_eq!(
            status(&renew),
            "HTTP/1.1 412 Precondition Failed",
            "the dead sub is dropped"
        );
        let late = send_from(&core, lo(1), port, &subscribe_to("rc", &callback));
        assert_eq!(status(&late), OK_LINE);
        assert_eq!(
            announced(&ssdp).0,
            burst(FULL),
            "a failed first event re-announces in full too"
        );
    }

    /// Each NTS sent while `wake` runs every 200 ms for `span`, drained without waiting for more.
    fn announced_after(ssdp: &std::net::UdpSocket, span: Duration, wake: impl Fn()) -> Vec<String> {
        let end = std::time::Instant::now() + span;
        while std::time::Instant::now() < end {
            wake();
            std::thread::sleep(Duration::from_millis(200));
        }
        let (mut nts, mut buf) = (Vec::new(), [0u8; 2048]);
        ssdp.set_read_timeout(Some(Duration::from_millis(300)))
            .expect("timeout");
        while let Ok(n) = ssdp.recv(&mut buf) {
            nts.push(header_of(&String::from_utf8_lossy(&buf[..n]), "NTS").unwrap_or_default());
        }
        nts
    }

    #[test]
    fn an_unheard_renderer_reannounces_in_full_each_interval_and_never_once_closed() {
        let (_dir, core) = core_in_tempdir();
        let ssdp = renderer(&core);
        announced(&ssdp);
        let wake = || core.lock_state().remote_caps.send_modify(|_| ());
        let early = announced_after(&ssdp, REANNOUNCE - Duration::from_secs(2), wake);
        assert!(early.is_empty(), "not before the interval, got {early:?}");
        let sent = announced_after(&ssdp, Duration::from_secs(3), wake);
        assert_eq!(sent, burst(FULL), "wakes don't push the deadline back");

        core.on_background();
        assert_eq!(
            announced(&ssdp).0,
            burst(&FULL[..2]),
            "the linger closes it"
        );
        let closed = announced_after(&ssdp, REANNOUNCE + Duration::from_secs(1), || ());
        assert!(closed.is_empty(), "closed: no timer, got {closed:?}");
    }

    #[test]
    fn a_held_sub_or_a_recent_poll_keeps_the_interval_quiet() {
        let (_dir, core) = core_in_tempdir();
        let ssdp = renderer(&core);
        let (_, port) = announced(&ssdp);
        let (callback, _events) = sink(&core, lo(1));
        let reply = send_from(&core, lo(1), port, &subscribe_to("avt", &callback));
        let sid = header_of(&reply, "SID").expect("a SID");
        let held = announced_after(&ssdp, REANNOUNCE + Duration::from_secs(1), || ());
        assert!(held.is_empty(), "a held sub: nothing, got {held:?}");

        send_from(&core, lo(1), port, &with_sid("UNSUBSCRIBE", "avt", &sid));
        let poll = || {
            send_from(&core, lo(1), port, &soap("AVTransport", "GetTransportInfo"));
        };
        let polled = announced_after(&ssdp, REANNOUNCE, poll);
        assert!(
            polled.is_empty(),
            "polls without a sub: nothing, got {polled:?}"
        );
    }

    #[test]
    fn open_linger_foreground_and_setting_off_announce_and_close() {
        let (_dir, core) = core_in_tempdir();
        let ssdp = renderer(&core);
        let (sent, first) = announced(&ssdp);
        assert_eq!(sent, burst(FULL), "opening sends byebye then alive");
        let served = |port| send_from(&core, lo(1), port, &get("/desc.xml", "127.0.0.1"));
        assert_eq!(status(&served(first)), "HTTP/1.1 200 OK");
        let (callback, events) = sink(&core, lo(1));
        let before = send_from(&core, lo(1), first, &subscribe_to("avt", &callback));
        let before = header_of(&before, "SID").expect("a SID");
        wait_event(&events, "STOPPED", 1);

        core.on_background();
        assert_eq!(
            announced(&ssdp).0,
            burst(&FULL[..2]),
            "the linger ends in byebye"
        );
        assert!(
            std::net::TcpStream::connect((lo(1), first)).is_err(),
            "and closes the port"
        );

        core.on_foreground();
        let (sent, port) = announced(&ssdp);
        assert_eq!(sent, burst(FULL), "reopening announces in full");
        let renew = send_from(&core, lo(1), port, &with_sid("SUBSCRIBE", "avt", &before));
        assert_eq!(
            status(&renew),
            "HTTP/1.1 412 Precondition Failed",
            "closing drops every sub"
        );
        let (callback, events) = sink(&core, lo(1));
        send_from(&core, lo(1), port, &subscribe_to("avt", &callback));
        wait_event(&events, "STOPPED", 1);
        core.on_background();
        std::thread::sleep(LINGER / 4);
        core.on_foreground();
        assert_eq!(
            announced(&ssdp).0,
            burst(&FULL[2..]),
            "a held sub on the same IP: alive only"
        );

        core.set_settings(Settings {
            dlna_renderer: false,
            ..core.get_settings()
        });
        assert_eq!(
            announced(&ssdp).0,
            burst(&FULL[..2]),
            "setting off sends byebye"
        );
        assert!(
            std::net::TcpStream::connect((lo(1), port)).is_err(),
            "and closes the port"
        );
    }

    #[test]
    fn setting_off_spawns_nothing_and_on_spawns_once() {
        let (_dir, core) = core_in_tempdir();
        core.on_background();
        let receivers = || core.lock_state().now_playing.receiver_count();
        let caps = DeviceCaps {
            max_streaming_bitrate: None,
            video: Vec::new(),
            volume_adjustable: true,
        };
        core.set_device_caps(caps.clone());
        core.set_settings(Settings {
            remote_control_enabled: true,
            dlna_renderer: false,
            ..core.get_settings()
        });
        assert_eq!(receivers(), 0, "off: no task, no now_playing receiver");
        let on = Settings {
            dlna_renderer: true,
            ..core.get_settings()
        };
        core.set_settings(on.clone());
        let started = receivers();
        assert!(started > 0, "on: the renderer starts");
        core.set_settings(on);
        core.set_device_caps(caps);
        assert_eq!(
            receivers(),
            started,
            "a second call starts no second renderer"
        );
    }
}
