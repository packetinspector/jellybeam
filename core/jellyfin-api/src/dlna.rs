//! docs/34 §2: the DLNA renderer's wire text (SSDP NOTIFY, SOAP replies, GENA events, the
//! description and SCPDs), shaped to what HA 2026.12 accepted in the spikes, not full UPnP.

use std::time::Duration;

use crate::models::BaseItemDto;
use crate::HttpClient;

pub const ALIVE: &str = "ssdp:alive";
pub const BYEBYE: &str = "ssdp:byebye";
/// What GetProtocolInfo and the ConnectionManager event advertise: `*`, which HA's media browser takes as
/// "plays anything" and so offers play on every item (docs/34 §2).
pub const SINK: &str = "*";
pub const AVT_SCPD: &str = include_str!("dlna/avt.xml");
pub const RC_SCPD: &str = include_str!("dlna/rc.xml");
pub const CM_SCPD: &str = include_str!("dlna/cm.xml");
/// The one SOAP fault: UPnP 501 "Action Failed".
pub const SOAP_FAULT: &str = include_str!("dlna/fault.xml");
pub const TICKS_PER_SECOND: i64 = 10_000_000;

/// The device description; HA needs all three services listed or it refuses the device (G3).
pub fn description(udn: &str, friendly_name: &str) -> String {
    include_str!("dlna/desc.xml")
        .replace("$UDN", udn)
        .replace("$NAME", &escape(friendly_name))
}

/// One NOTIFY per advertised NT; `ST` repeats NT because HA's matcher keys on it (K2).
pub fn ssdp_packets(udn: &str, location: &str, nts: &str) -> Vec<String> {
    let alive = match nts {
        ALIVE => format!("CACHE-CONTROL: max-age=1800\r\nLOCATION: {location}\r\nSERVER: Android/1 UPnP/1.0 Jellybeam/1\r\n"),
        _ => String::new(),
    };
    let u = "urn:schemas-upnp-org";
    let nts_list = format!("upnp:rootdevice {udn} {u}:device:MediaRenderer:1 {u}:service:AVTransport:1 {u}:service:RenderingControl:1 {u}:service:ConnectionManager:1");
    nts_list
        .split(' ')
        .map(|nt| {
            let usn = if nt == udn { nt.to_string() } else { format!("{udn}::{nt}") };
            format!("NOTIFY * HTTP/1.1\r\nHOST: 239.255.255.250:1900\r\nNT: {nt}\r\nNTS: {nts}\r\nUSN: {usn}\r\nST: {nt}\r\n{alive}\r\n")
        })
        .collect()
}

/// `ticks` (100 ns) as UPnP `H:MM:SS`; negative reads as zero.
pub fn hms(ticks: i64) -> String {
    let s = ticks.max(0) / TICKS_PER_SECOND;
    format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

/// A UPnP `H:MM:SS[.F]`, padded or not (HA seeks to `0:5:0`, K5), as ticks; saturates.
pub fn ticks_of_hms(time: &str) -> Option<i64> {
    let parts = time
        .split('.')
        .next()?
        .split(':')
        .map(|p| p.parse::<u32>().map(i64::from));
    let [h, m, s]: [i64; 3] = parts.collect::<Result<Vec<_>, _>>().ok()?.try_into().ok()?;
    Some((h * 3600 + m * 60 + s).saturating_mul(TICKS_PER_SECOND))
}

/// The text of SOAP argument `name`, prefixed or attributed; no unescape (ids sit in URL paths);
/// `None` for a self-closing element, which has no text.
pub fn soap_arg<'a>(body: &'a str, name: &str) -> Option<&'a str> {
    let (at, _) = body.match_indices(name).find(|&(at, _)| {
        body[..at].ends_with(['<', ':']) && body[at + name.len()..].starts_with(['>', ' '])
    })?;
    let rest = &body[at..];
    let open = rest.find('>')?;
    (!rest[..open].ends_with('/')).then_some(())?;
    rest.get(open + 1..rest.find("</")?)
}

/// docs/34 §2: the item id a play_media URI names (`/Videos/<id>/`, `/Audio/<id>/`, `/Items/<id>`
/// ending the path, so an image URL names none, `jellybeam://play/<id>`); never its query, which
/// carries the token.
pub fn item_id_of(uri: &str) -> Option<&str> {
    let path = uri.split(['?', '#']).next()?;
    let at = ["/Videos/", "/Audio/", "/Items/", "jellybeam://play/"];
    let (_, rest) = at.iter().find_map(|at| path.split_once(at))?;
    let id = rest.split('/').next()?;
    let ends = rest == id || !path.contains("/Items/");
    (ends && uuid::Uuid::try_parse(id).is_ok()).then_some(id)
}

/// docs/34 §2 (G7, K22): GetPositionInfo's arguments at `at` ticks for `item` (id, DTO; `None`:
/// idle), its art on `host`; names are verbatim, escaped in the DIDL and the DIDL again as SOAP text.
pub fn position_info(item: Option<(&str, &BaseItemDto)>, at: i64, host: &str) -> String {
    let at = hms(at);
    let dur = hms(item.and_then(|(_, i)| i.run_time_ticks).unwrap_or(0));
    let meta = item.map_or(String::new(), |(id, item)| {
        escape(&didl(item, &dur, host, id))
    });
    format!("<Track>1</Track><TrackDuration>{dur}</TrackDuration><TrackMetaData>{meta}</TrackMetaData><TrackURI></TrackURI><RelTime>{at}</RelTime><AbsTime>{at}</AbsTime><RelCount>2147483647</RelCount><AbsCount>2147483647</AbsCount>")
}

/// HA titles by dc:title (no programTitle needed) and types by upnp:class (G7).
fn didl(item: &BaseItemDto, dur: &str, host: &str, id: &str) -> String {
    use crate::models::BaseItemKind as K;
    let episode = item.type_ == Some(K::Episode);
    let number = |n: Option<i32>| n.filter(|_| episode).map(|n| n.to_string());
    let tags = [
        ("dc:title", item.name.clone()),
        ("upnp:seriesTitle", item.series_name.clone()),
        ("upnp:episodeSeason", number(item.parent_index_number)),
        ("upnp:episodeNumber", number(item.index_number)),
        ("upnp:artist", item.artists.first().cloned()),
        ("upnp:album", item.album.clone()),
    ];
    let tag =
        |(name, text): (&str, Option<String>)| Some(format!("<{name}>{}</{name}>", escape(&text?)));
    let tags: String = tags.into_iter().filter_map(tag).collect();
    let class = match item.type_ {
        Some(K::Episode) => "videoItem.videoBroadcast",
        Some(K::Audio) => "audioItem.musicTrack",
        _ => "videoItem.movie",
    };
    format!(
        r#"<DIDL-Lite xmlns="urn:schemas-upnp-org:metadata-1-0/DIDL-Lite/" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:upnp="urn:schemas-upnp-org:metadata-1-0/upnp/"><item id="1" parentID="0" restricted="1">{tags}<upnp:class>object.item.{class}</upnp:class><upnp:albumArtURI>http://{host}/art/{id}</upnp:albumArtURI><res duration="{dur}"></res></item></DIDL-Lite>"#
    )
}

/// The reply to SOAP action `name` in UPnP `service`'s namespace (`AVTransport`, ...).
pub fn soap_ok(service: &str, name: &str, args: &str) -> String {
    format!(
        r#"<?xml version="1.0"?><s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/" s:encodingStyle="http://schemas.xmlsoap.org/soap/encoding/"><s:Body><u:{name}Response xmlns:u="urn:schemas-upnp-org:service:{service}:1">{args}</u:{name}Response></s:Body></s:Envelope>"#
    )
}

/// `text` as XML text: markup escaped, and the C0 controls XML 1.0 forbids dropped.
pub fn escape(text: &str) -> String {
    let legal = |c: &char| !matches!(c, '\0'..='\x08' | '\x0B' | '\x0C' | '\x0E'..='\x1F');
    let text: String = text.chars().filter(legal).collect();
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// A LastChange propertyset for metadata namespace `ns` (`AVT`, `RCS`) over `<InstanceID val="0">`'s
/// children; AVTransport sends TransportState (cleared track fields with STOPPED), as HA re-reads
/// the position after each (K4, K19).
pub fn last_change(ns: &str, inner: &str) -> String {
    let event = format!(
        r#"<Event xmlns="urn:schemas-upnp-org:metadata-1-0/{ns}/"><InstanceID val="0">{inner}</InstanceID></Event>"#
    );
    propertyset("LastChange", &escape(&event))
}

pub fn propertyset(name: &str, value: &str) -> String {
    format!(
        r#"<?xml version="1.0"?><e:propertyset xmlns:e="urn:schemas-upnp-org:event-1-0"><e:property><{name}>{value}</{name}></e:property></e:propertyset>"#
    )
}

/// One `Connection: close` XML response; `headers` are CRLF-terminated lines.
pub fn http_response(status: &str, headers: &str, body: &str) -> Vec<u8> {
    http_reply(
        status,
        "text/xml; charset=\"utf-8\"",
        headers,
        body.as_bytes(),
    )
}

/// [`http_response`] with a body of content type `kind`.
pub fn http_reply(status: &str, kind: &str, headers: &str, body: &[u8]) -> Vec<u8> {
    let len = body.len();
    let head = format!("HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {len}\r\nConnection: close\r\n{headers}\r\n");
    [head.as_bytes(), body].concat()
}

/// Posts one GENA event to `cb`; true on a 2xx within 2 s.
/// docs/34 §3: GENA's client never follows a redirect, so a subscriber can't bounce our events
/// past the peer-IP check to another host.
pub fn event_client() -> HttpClient {
    let client = reqwest::Client::builder().redirect(reqwest::redirect::Policy::none());
    client.build().expect("static reqwest options")
}

pub async fn gena_notify(http: &HttpClient, cb: &str, sid: &str, seq: u32, body: String) -> bool {
    let notify = reqwest::Method::from_bytes(b"NOTIFY").expect("NOTIFY is an HTTP token");
    let request = http.request(notify, cb).timeout(Duration::from_secs(2));
    let request = request.header("CONTENT-TYPE", r#"text/xml; charset="utf-8""#);
    let request = request
        .header("NT", "upnp:event")
        .header("NTS", "upnp:propchange");
    let request = request.header("SID", sid).header("SEQ", seq).body(body);
    request.send().await.is_ok_and(|r| r.status().is_success())
}

#[cfg(test)]
mod tests {
    use super::*;

    const UDN: &str = "uuid:00000000-0000-4000-8000-000000000001";

    #[test]
    fn notify_packets_carry_st_and_alive_adds_location() {
        let location = "http://192.0.2.1:8202/desc.xml";
        let alive = ssdp_packets(UDN, location, ALIVE);
        assert_eq!(
            alive[0],
            "NOTIFY * HTTP/1.1\r\nHOST: 239.255.255.250:1900\r\nNT: upnp:rootdevice\r\nNTS: ssdp:alive\r\n\
             USN: uuid:00000000-0000-4000-8000-000000000001::upnp:rootdevice\r\nST: upnp:rootdevice\r\n\
             CACHE-CONTROL: max-age=1800\r\nLOCATION: http://192.0.2.1:8202/desc.xml\r\n\
             SERVER: Android/1 UPnP/1.0 Jellybeam/1\r\n\r\n"
        );
        let nts: Vec<&str> = alive
            .iter()
            .filter_map(|p| p.lines().find_map(|l| l.strip_prefix("NT: ")))
            .collect();
        assert_eq!(
            nts,
            [
                "upnp:rootdevice",
                UDN,
                "urn:schemas-upnp-org:device:MediaRenderer:1",
                "urn:schemas-upnp-org:service:AVTransport:1",
                "urn:schemas-upnp-org:service:RenderingControl:1",
                "urn:schemas-upnp-org:service:ConnectionManager:1",
            ]
        );
        assert!(
            alive[1].contains(&format!("USN: {UDN}\r\n")),
            "the UDN's USN is bare"
        );
        for packet in &alive {
            let nt = packet.lines().find_map(|l| l.strip_prefix("NT: "));
            let st = packet.lines().find_map(|l| l.strip_prefix("ST: "));
            assert_eq!(nt, st, "ST repeats NT: {packet}");
        }
        let byebye = ssdp_packets(UDN, location, BYEBYE);
        assert_eq!(byebye.len(), 6);
        assert!(byebye.iter().all(|p| p.contains("NTS: ssdp:byebye\r\n")
            && !p.contains("LOCATION")
            && !p.contains("max-age")));
    }

    #[test]
    fn hms_ticks_table() {
        let s = TICKS_PER_SECOND;
        let rows: [(&str, Option<i64>); 8] = [
            ("0:5:0", Some(300 * s)),
            ("00:05:00", Some(300 * s)),
            ("1:02:03.500", Some(3723 * s)),
            ("0:05", None),
            ("0:0:0:0", None),
            ("a:00:00", None),
            ("-1:00:00", None),
            ("4294967295:59:59", Some(i64::MAX)),
        ];
        for (text, ticks) in rows {
            assert_eq!(ticks_of_hms(text), ticks, "{text}");
        }
        assert_eq!(hms(3723 * s + 9), "1:02:03");
        assert_eq!(hms(59 * s), "0:00:59");
        assert_eq!(hms(-5), "0:00:00");
    }

    #[test]
    fn last_change_golden() {
        assert_eq!(
            last_change("AVT", r#"<TransportState val="PAUSED_PLAYBACK"/>"#),
            r#"<?xml version="1.0"?><e:propertyset xmlns:e="urn:schemas-upnp-org:event-1-0"><e:property><LastChange>&lt;Event xmlns=&quot;urn:schemas-upnp-org:metadata-1-0/AVT/&quot;&gt;&lt;InstanceID val=&quot;0&quot;&gt;&lt;TransportState val=&quot;PAUSED_PLAYBACK&quot;/&gt;&lt;/InstanceID&gt;&lt;/Event&gt;</LastChange></e:property></e:propertyset>"#
        );
        assert_eq!(
            last_change(
                "RCS",
                r#"<Volume channel="Master" val="70"/><Mute channel="Master" val="1"/>"#
            ),
            r#"<?xml version="1.0"?><e:propertyset xmlns:e="urn:schemas-upnp-org:event-1-0"><e:property><LastChange>&lt;Event xmlns=&quot;urn:schemas-upnp-org:metadata-1-0/RCS/&quot;&gt;&lt;InstanceID val=&quot;0&quot;&gt;&lt;Volume channel=&quot;Master&quot; val=&quot;70&quot;/&gt;&lt;Mute channel=&quot;Master&quot; val=&quot;1&quot;/&gt;&lt;/InstanceID&gt;&lt;/Event&gt;</LastChange></e:property></e:propertyset>"#
        );
    }

    #[test]
    fn soap_arg_table() {
        let rows = [
            (
                "<u:Seek><Unit>REL_TIME</Unit><Target>0:5:0</Target></u:Seek>",
                Some("0:5:0"),
            ),
            ("<u:Seek><u:Target>0:5:0</u:Target></u:Seek>", Some("0:5:0")),
            (
                r#"<Target xmlns:dt="urn:x" dt:dt="string">0:5:0</Target>"#,
                Some("0:5:0"),
            ),
            ("<SeekTarget>1</SeekTarget><Target>2</Target>", Some("2")),
            ("<Target></Target>", Some("")),
            ("<Unit>REL_TIME</Unit>", None),
            ("<Target/><Unit>REL_TIME</Unit>", None),
            ("<Target /><Unit>REL_TIME</Unit>", None),
        ];
        for (body, expected) in rows {
            assert_eq!(soap_arg(body, "Target"), expected, "{body}");
        }
    }

    #[test]
    fn item_id_of_table() {
        let dashed = "00000000-0000-4000-8000-000000000001";
        let plain: &str = &dashed.replace('-', "");
        let rows = [
            (
                format!("http://192.0.2.1:8096/Videos/{plain}/stream?static=true&ApiKey=tok"),
                Some(plain),
            ),
            (
                format!("http://192.0.2.1:8096/Audio/{dashed}/universal?ApiKey=tok"),
                Some(dashed),
            ),
            (format!("http://192.0.2.1:8096/Items/{plain}"), Some(plain)),
            (
                format!("http://192.0.2.1:8096/Items/{plain}/Images/Primary"),
                None,
            ),
            (format!("jellybeam://play/{dashed}"), Some(dashed)),
            (format!("http://h.test/Items?ids={plain}"), None),
            ("http://h.test/Videos/not-an-id/stream".to_string(), None),
            ("http://h.test/video.mp4".to_string(), None),
            (String::new(), None),
        ];
        for (uri, expected) in rows {
            assert_eq!(item_id_of(&uri), expected, "{uri}");
        }
    }

    #[test]
    fn escape_table() {
        let rows = [
            (r#"A & <B> "C""#, "A &amp; &lt;B&gt; &quot;C&quot;"),
            ("tab\tline\ncr\r", "tab\tline\ncr\r"),
            ("a\u{0}b\u{8}c\u{B}d\u{C}e\u{E}f\u{1F}g", "abcdefg"),
        ];
        for (text, expected) in rows {
            assert_eq!(escape(text), expected, "{text:?}");
        }
    }

    #[test]
    fn position_info_golden() {
        use crate::models::{BaseItemDto, BaseItemKind};
        let episode = BaseItemDto {
            name: Some(r#"A & <B> "C""#.to_string()),
            type_: Some(BaseItemKind::Episode),
            series_name: Some("S & T".to_string()),
            parent_index_number: Some(2),
            index_number: Some(5),
            run_time_ticks: Some(42 * 60 * TICKS_PER_SECOND),
            ..Default::default()
        };
        let (id, host) = ("00000000-0000-4000-8000-000000000001", "192.0.2.1:8202");
        let args = position_info(Some((id, &episode)), 65 * TICKS_PER_SECOND, host);
        assert_eq!(
            soap_ok("AVTransport", "GetPositionInfo", &args),
            r#"<?xml version="1.0"?><s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/" s:encodingStyle="http://schemas.xmlsoap.org/soap/encoding/"><s:Body><u:GetPositionInfoResponse xmlns:u="urn:schemas-upnp-org:service:AVTransport:1"><Track>1</Track><TrackDuration>0:42:00</TrackDuration><TrackMetaData>&lt;DIDL-Lite xmlns=&quot;urn:schemas-upnp-org:metadata-1-0/DIDL-Lite/&quot; xmlns:dc=&quot;http://purl.org/dc/elements/1.1/&quot; xmlns:upnp=&quot;urn:schemas-upnp-org:metadata-1-0/upnp/&quot;&gt;&lt;item id=&quot;1&quot; parentID=&quot;0&quot; restricted=&quot;1&quot;&gt;&lt;dc:title&gt;A &amp;amp; &amp;lt;B&amp;gt; &amp;quot;C&amp;quot;&lt;/dc:title&gt;&lt;upnp:seriesTitle&gt;S &amp;amp; T&lt;/upnp:seriesTitle&gt;&lt;upnp:episodeSeason&gt;2&lt;/upnp:episodeSeason&gt;&lt;upnp:episodeNumber&gt;5&lt;/upnp:episodeNumber&gt;&lt;upnp:class&gt;object.item.videoItem.videoBroadcast&lt;/upnp:class&gt;&lt;upnp:albumArtURI&gt;http://192.0.2.1:8202/art/00000000-0000-4000-8000-000000000001&lt;/upnp:albumArtURI&gt;&lt;res duration=&quot;0:42:00&quot;&gt;&lt;/res&gt;&lt;/item&gt;&lt;/DIDL-Lite&gt;</TrackMetaData><TrackURI></TrackURI><RelTime>0:01:05</RelTime><AbsTime>0:01:05</AbsTime><RelCount>2147483647</RelCount><AbsCount>2147483647</AbsCount></u:GetPositionInfoResponse></s:Body></s:Envelope>"#
        );

        let song = BaseItemDto {
            name: Some("Song".to_string()),
            type_: Some(BaseItemKind::Audio),
            artists: vec!["Artist".to_string()],
            album: Some("Album".to_string()),
            parent_index_number: Some(1),
            index_number: Some(3),
            ..Default::default()
        };
        let music = position_info(Some((id, &song)), 0, host);
        for part in [
            "&lt;dc:title&gt;Song&lt;/dc:title&gt;&lt;upnp:artist&gt;Artist&lt;/upnp:artist&gt;&lt;upnp:album&gt;Album&lt;/upnp:album&gt;",
            "object.item.audioItem.musicTrack",
        ] {
            assert!(music.contains(part), "{part} in {music}");
        }
        assert!(
            !music.contains("episode"),
            "a track number is no episode: {music}"
        );
        let idle = position_info(None, 0, "");
        assert!(
            idle.contains("<TrackDuration>0:00:00</TrackDuration><TrackMetaData></TrackMetaData>"),
            "{idle}"
        );
    }

    /// docs/34 §3: a 307 from the subscriber is a failed event, never a NOTIFY to the next host.
    #[tokio::test]
    async fn events_do_not_follow_a_redirect() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let other = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("other");
        let redirector = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("redirector");
        let to = format!("http://{}/stolen", other.local_addr().expect("addr"));
        let cb = format!("http://{}/cb", redirector.local_addr().expect("addr"));
        tokio::spawn(async move {
            let (mut tcp, _) = redirector.accept().await.expect("accept");
            let _ = tcp.read(&mut [0; 4096]).await;
            let reply = format!("HTTP/1.1 307 Temporary Redirect\r\nLocation: {to}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            tcp.write_all(reply.as_bytes()).await.expect("reply");
        });
        let sent = gena_notify(&event_client(), &cb, "uuid:s", 0, String::new()).await;
        assert!(!sent, "a redirect is a failed event");
        let reached = tokio::time::timeout(Duration::from_millis(300), other.accept()).await;
        assert!(reached.is_err(), "nothing reaches the redirect target");
    }
}
