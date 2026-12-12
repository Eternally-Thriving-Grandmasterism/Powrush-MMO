//! F8 — loopback-only listen bind + hello/session helpers (v23.2.57)
//!
//! Pure rules for `powrush-shard --listen`. No TLS theatre. No public bind.
//! Presence = real seated houses only. Contact: info@Rathor.ai

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::hex_join::{authority_after_join, attempt_join, leave_or_drop, AuthorityMode, LeaveOutcome};
use crate::hex_protocol::{
    Envelope, HelloBody, Presence, RejectBody, RejectCode, ShardKind, Snapshot, PROTOCOL_ID,
    PROTOCOL_REV,
};
use crate::hex_shard_apply::{apply_envelope, seat_house, ApplyOutcome, ShardLedger};

/// Default steward localhost listen (loopback only).
pub const DEFAULT_LOCALHOST_LISTEN: &str = "127.0.0.1:7788";

/// Why a listen bind was refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ListenRefuse {
    BadAddr(String),
    PublicOrNonLoopback(String),
    Wildcard(String),
}

impl ListenRefuse {
    pub fn as_str(&self) -> &str {
        match self {
            ListenRefuse::BadAddr(s)
            | ListenRefuse::PublicOrNonLoopback(s)
            | ListenRefuse::Wildcard(s) => s.as_str(),
        }
    }
}

/// Parse and validate `--listen` — loopback only. Refuse `0.0.0.0` / `::` / non-loopback.
pub fn validate_listen_bind(raw: &str) -> Result<SocketAddr, ListenRefuse> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ListenRefuse::BadAddr("empty listen addr".into()));
    }
    // Reject wildcard spellings before parse (parse may map 0.0.0.0 ok).
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("0.0.0.0")
        || lower.starts_with("[::]")
        || lower.starts_with("::")
        || lower.starts_with("[::0]")
        || lower.starts_with("*")
    {
        return Err(ListenRefuse::Wildcard(format!(
            "refusing public/wildcard bind {trimmed} — loopback only"
        )));
    }
    let addr: SocketAddr = trimmed
        .parse()
        .map_err(|e| ListenRefuse::BadAddr(format!("bad listen addr {trimmed}: {e}")))?;
    if !ip_is_loopback(addr.ip()) {
        return Err(ListenRefuse::PublicOrNonLoopback(format!(
            "refusing non-loopback bind {} — loopback only",
            addr.ip()
        )));
    }
    Ok(addr)
}

fn ip_is_loopback(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_loopback() || v4 == Ipv4Addr::LOCALHOST,
        IpAddr::V6(v6) => v6.is_loopback() || v6 == Ipv6Addr::LOCALHOST,
    }
}

/// Listen is unparked for loopback in F8 (still not the client default door).
pub fn listen_loopback_enabled() -> bool {
    true
}

/// POWRUSH_NET env — F8 wire door. Default off. Outbound WS only for `localhost`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PowrushNet {
    #[default]
    Off,
    /// Client may open outbound WS to a loopback shard. Title Online stays grey.
    Localhost,
}

impl PowrushNet {
    pub fn as_str(self) -> &'static str {
        match self {
            PowrushNet::Off => "off",
            PowrushNet::Localhost => "localhost",
        }
    }

    /// Outbound WS intent — only localhost. Never opens a listen socket.
    pub fn may_outbound_ws(self) -> bool {
        matches!(self, PowrushNet::Localhost)
    }

    /// Client never listens (shard bin is the listen door).
    pub fn opens_listen_socket(self) -> bool {
        false
    }

    /// Title Online row stays disabled/grey even when Localhost.
    pub fn title_online_enabled(self) -> bool {
        false
    }
}

/// Parse `POWRUSH_NET`. Unknown / empty / missing → Off. Only `localhost` enables outbound.
pub fn parse_powrush_net_from(raw: Option<&str>) -> PowrushNet {
    match raw {
        None => PowrushNet::Off,
        Some(v) => {
            let t = v.trim().to_ascii_lowercase();
            match t.as_str() {
                "localhost" | "loopback" | "127.0.0.1" => PowrushNet::Localhost,
                "off" | "0" | "false" | "no" | "" => PowrushNet::Off,
                // Legacy "on"/"true" do NOT open sockets in F8 — Settings/env door is localhost.
                _ => PowrushNet::Off,
            }
        }
    }
}

pub fn parse_powrush_net() -> PowrushNet {
    parse_powrush_net_from(std::env::var("POWRUSH_NET").ok().as_deref())
}

pub fn client_may_outbound_ws() -> bool {
    parse_powrush_net().may_outbound_ws()
}

pub fn client_opens_listen_socket() -> bool {
    parse_powrush_net().opens_listen_socket()
}

/// Default shard URL when POWRUSH_NET=localhost (hint only; client may override later).
pub fn default_localhost_shard_url() -> &'static str {
    "ws://127.0.0.1:7788"
}

/// Settings LAN loopback is the only persisted value that unlocks this door.
fn lan_value_is_loopback(lan: &str) -> bool {
    lan.trim().eq_ignore_ascii_case("loopback")
}

/// Resolve the F8 flag: Settings **LAN · loopback** OR existing `POWRUSH_NET=localhost`.
/// Never treats `on` / public bind as a door. Does not write the env. Title stays grey.
pub fn resolve_powrush_net(settings_lan: &str, env: Option<&str>) -> PowrushNet {
    if lan_value_is_loopback(settings_lan) {
        return PowrushNet::Localhost;
    }
    parse_powrush_net_from(env)
}

/// Settings LAN listen/bind address. **127.0.0.1 only** (`DEFAULT_LOCALHOST_LISTEN`).
/// Off / unknown / `on` / `0.0.0.0` → refuse. Client must not bind when this is Err.
pub fn settings_lan_listen_bind(lan: &str) -> Result<SocketAddr, ListenRefuse> {
    if !lan_value_is_loopback(lan) {
        return Err(ListenRefuse::BadAddr(
            "LAN off — no listen, no outbound from Settings".into(),
        ));
    }
    // Hard-coded F8 loopback. Never a caller-supplied public or wildcard addr.
    let addr = validate_listen_bind(DEFAULT_LOCALHOST_LISTEN)?;
    if addr.ip() != IpAddr::V4(Ipv4Addr::LOCALHOST) {
        return Err(ListenRefuse::PublicOrNonLoopback(
            "LAN door is 127.0.0.1 only".into(),
        ));
    }
    Ok(addr)
}

/// True only when Settings LAN is loopback — existing localhost outbound intent.
/// Does not enable Title Online. Does not set `POWRUSH_NET=on`.
pub fn settings_lan_may_outbound(lan: &str) -> bool {
    lan_value_is_loopback(lan)
}

/// Payload the loopback lab may send: existing L0 GenShare JSONL line + climate JSON.
/// No fake peers, no player counts, no combat. Empty → None (send nothing).
pub fn loopback_share_payload(genshare_line: &str, climate_json: &str) -> Option<String> {
    let g = genshare_line.trim();
    let c = climate_json.trim();
    if g.is_empty() && c.is_empty() {
        return None;
    }
    if !g.is_empty() && !g.starts_with('{') {
        return None;
    }
    if !c.is_empty() && !c.starts_with('{') {
        return None;
    }
    let blob = if g.is_empty() {
        c.to_string()
    } else if c.is_empty() {
        g.to_string()
    } else {
        format!("{g}\n{c}")
    };
    let lower = blob.to_ascii_lowercase();
    if lower.contains("peer_count")
        || lower.contains("player_count")
        || lower.contains("\"combat\"")
        || lower.contains("+str")
        || lower.contains("0.0.0.0")
    {
        return None;
    }
    Some(blob)
}

/// Title / Settings Online stub must never write `POWRUSH_NET=on`.
pub fn title_never_sets_powrush_net_on() -> bool {
    parse_powrush_net_from(Some("on")) == PowrushNet::Off && !PowrushNet::Off.title_online_enabled()
}

/// Hello session reply for one inbound hello envelope.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HelloSession {
    Ok {
        house: String,
        presence: Presence,
    },
    No {
        code: RejectCode,
        reason: Option<String>,
    },
}

/// Handle JSON hello → hello_ok / hello_no.
/// v1: a second local House on the same hex may hello_ok (minimal copy-with-consent).
pub fn handle_hello(ledger: &mut ShardLedger, env: &Envelope) -> HelloSession {
    if env.check_proto(PROTOCOL_REV).is_err() {
        return HelloSession::No {
            code: RejectCode::Proto,
            reason: Some(format!("want {PROTOCOL_ID} rev {PROTOCOL_REV}")),
        };
    }
    if env.kind != "hello" {
        return HelloSession::No {
            code: RejectCode::Proto,
            reason: Some(format!("expected hello got {}", env.kind)),
        };
    }
    let body: HelloBody = match serde_json::from_value(env.body.clone()) {
        Ok(b) => b,
        Err(_) => HelloBody {
            protocol_rev: PROTOCOL_REV,
            consent_copy: false,
        },
    };
    let outcome = attempt_join(body.consent_copy, false, body.protocol_rev);
    match authority_after_join(&outcome) {
        AuthorityMode::Online => {
            if let Err(code) = seat_house(ledger, &env.house) {
                return HelloSession::No {
                    code,
                    reason: Some("soft cap reached".into()),
                };
            }
            // Minimal copy-with-consent: adopt house face when empty-ish / first seat.
            if !env.house.is_empty() {
                ledger.snapshot.house.house_id = env.house.clone();
            }
            HelloSession::Ok {
                house: env.house.clone(),
                presence: ledger.presence.clone(),
            }
        }
        AuthorityMode::Offline => {
            let code = match outcome {
                crate::hex_join::JoinOutcome::CopyDeniedStayOffline { code } => code,
                crate::hex_join::JoinOutcome::ProtoStayOffline => RejectCode::Proto,
                _ => RejectCode::CopyDenied,
            };
            HelloSession::No {
                code,
                reason: Some("hello_no".into()),
            }
        }
    }
}

/// Build wire reply envelope for hello session.
pub fn hello_reply_envelope(hex: &str, house: &str, session: &HelloSession, ts_ms: u64) -> Envelope {
    match session {
        HelloSession::Ok { presence, .. } => Envelope::new(
            ShardKind::HelloOk.as_str(),
            hex,
            house,
            0,
            ts_ms,
            json!({ "presence": presence, "protocol_rev": PROTOCOL_REV }),
        ),
        HelloSession::No { code, reason } => Envelope::new(
            ShardKind::HelloNo.as_str(),
            hex,
            house,
            0,
            ts_ms,
            serde_json::to_value(RejectBody {
                code: *code,
                reason: reason.clone(),
            })
            .unwrap_or(json!({})),
        ),
    }
}

/// Apply a client op envelope; return apply / reject wire envelope. Persist caller writes snapshot.
pub fn apply_client_op(ledger: &mut ShardLedger, env: &Envelope, ts_ms: u64) -> Envelope {
    let outcome = apply_envelope(ledger, env);
    match outcome {
        ApplyOutcome::Applied { seq, op } => Envelope::new(
            ShardKind::Apply.as_str(),
            &ledger.hex_id,
            &env.house,
            seq,
            ts_ms,
            json!({ "op": op, "seq": seq }),
        ),
        ApplyOutcome::Rejected { code, reason } => Envelope::new(
            ShardKind::Reject.as_str(),
            &ledger.hex_id,
            &env.house,
            env.seq,
            ts_ms,
            serde_json::to_value(RejectBody { code, reason }).unwrap_or(json!({})),
        ),
    }
}

/// Presence count = real houses.len() only — never invent.
pub fn presence_house_count(presence: &Presence) -> usize {
    presence.houses.len()
}

/// Unseat a house on client drop; book/house snapshot stay intact.
pub fn client_drop(ledger: &mut ShardLedger, house: &str) -> LeaveOutcome {
    ledger.presence.houses.retain(|h| h != house);
    leave_or_drop(ledger.snapshot.clone())
}

/// Snapshot + book survive drop (fixture helper).
pub fn drop_keeps_book_and_house(before: &Snapshot, after_drop: &LeaveOutcome) -> bool {
    after_drop.mode == AuthorityMode::Offline
        && !after_drop.login_wall
        && after_drop.snapshot.book == before.book
        && after_drop.snapshot.house == before.house
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hex_protocol::{WellFace, ENVELOPE_V};
    use crate::hex_shard_apply::fixture_snapshot;

    #[test]
    fn refuse_public_and_wildcard_bind() {
        assert!(matches!(
            validate_listen_bind("0.0.0.0:7788"),
            Err(ListenRefuse::Wildcard(_))
        ));
        assert!(matches!(
            validate_listen_bind("[::]:7788"),
            Err(ListenRefuse::Wildcard(_))
        ));
        assert!(matches!(
            validate_listen_bind("8.8.8.8:7788"),
            Err(ListenRefuse::PublicOrNonLoopback(_))
        ));
        assert!(matches!(
            validate_listen_bind("192.168.1.10:7788"),
            Err(ListenRefuse::PublicOrNonLoopback(_))
        ));
    }

    #[test]
    fn accept_loopback_bind() {
        let a = validate_listen_bind("127.0.0.1:7788").expect("loopback");
        assert!(a.ip().is_loopback());
        assert_eq!(a.port(), 7788);
        let b = validate_listen_bind("127.0.0.1:0").expect("ephemeral");
        assert!(b.ip().is_loopback());
    }

    #[test]
    fn powrush_net_off_default_no_sockets() {
        assert_eq!(parse_powrush_net_from(None), PowrushNet::Off);
        assert_eq!(parse_powrush_net_from(Some("off")), PowrushNet::Off);
        assert_eq!(parse_powrush_net_from(Some("ON")), PowrushNet::Off);
        assert_eq!(parse_powrush_net_from(Some("true")), PowrushNet::Off);
        let off = PowrushNet::Off;
        assert!(!off.may_outbound_ws());
        assert!(!off.opens_listen_socket());
        assert!(!off.title_online_enabled());
    }

    #[test]
    fn powrush_net_localhost_outbound_only_title_grey() {
        let n = parse_powrush_net_from(Some("localhost"));
        assert_eq!(n, PowrushNet::Localhost);
        assert!(n.may_outbound_ws());
        assert!(!n.opens_listen_socket());
        assert!(!n.title_online_enabled());
        assert_eq!(default_localhost_shard_url(), "ws://127.0.0.1:7788");
    }

    #[test]
    fn hello_ok_seats_house_presence_real() {
        let mut ledger = ShardLedger::from_snapshot("hex_local_0", fixture_snapshot("hex_local_0"), 0);
        let env = Envelope::new(
            "hello",
            "hex_local_0",
            "h-a",
            1,
            1,
            json!({ "protocol_rev": 1, "consent_copy": true }),
        );
        let s = handle_hello(&mut ledger, &env);
        assert!(matches!(s, HelloSession::Ok { .. }));
        assert_eq!(presence_house_count(&ledger.presence), 1);
        assert_eq!(ledger.presence.houses, vec!["h-a".to_string()]);

        // Second local House on same hex may hello_ok (v1).
        let env2 = Envelope::new(
            "hello",
            "hex_local_0",
            "h-b",
            2,
            2,
            json!({ "protocol_rev": 1, "consent_copy": true }),
        );
        let s2 = handle_hello(&mut ledger, &env2);
        assert!(matches!(s2, HelloSession::Ok { .. }));
        assert_eq!(presence_house_count(&ledger.presence), 2);
    }

    #[test]
    fn hello_no_without_consent() {
        let mut ledger = ShardLedger::from_snapshot("hex_local_0", fixture_snapshot("hex_local_0"), 0);
        let env = Envelope::new(
            "hello",
            "hex_local_0",
            "h-a",
            1,
            1,
            json!({ "protocol_rev": 1, "consent_copy": false }),
        );
        let s = handle_hello(&mut ledger, &env);
        assert!(matches!(
            s,
            HelloSession::No {
                code: RejectCode::CopyDenied,
                ..
            }
        ));
        assert_eq!(presence_house_count(&ledger.presence), 0);
    }

    #[test]
    fn take_on_glowing_applies_once() {
        let mut ledger = ShardLedger::from_snapshot("hex_local_0", fixture_snapshot("hex_local_0"), 0);
        ledger.well = WellFace::Glowing;
        let env = Envelope {
            v: ENVELOPE_V,
            pid: PROTOCOL_ID.into(),
            kind: "take".into(),
            hex: "hex_local_0".into(),
            house: "h-fixture".into(),
            seq: 1,
            ts_ms: 1,
            body: json!({}),
        };
        let reply = apply_client_op(&mut ledger, &env, 1);
        assert_eq!(reply.kind, "apply");
        assert_eq!(ledger.snapshot.climate.tons_moved, 1);
    }

    #[test]
    fn take_on_tired_rejects_no_take() {
        let mut ledger = ShardLedger::from_snapshot("hex_local_0", fixture_snapshot("hex_local_0"), 0);
        ledger.well = WellFace::Resting;
        let env = Envelope::new("take", "hex_local_0", "h-fixture", 1, 1, json!({}));
        let reply = apply_client_op(&mut ledger, &env, 1);
        assert_eq!(reply.kind, "reject");
        let body: RejectBody = serde_json::from_value(reply.body).unwrap();
        assert_eq!(body.code, RejectCode::NoTake);
    }

    #[test]
    fn kill_shard_mid_session_client_offline_house_intact() {
        let mut ledger = ShardLedger::from_snapshot("hex_local_0", fixture_snapshot("hex_local_0"), 0);
        ledger.snapshot.book.hour_two_held = true;
        ledger.snapshot.house.house_name = "Oak".into();
        let _ = seat_house(&mut ledger, "h-oak");
        let before = ledger.snapshot.clone();
        let leave = client_drop(&mut ledger, "h-oak");
        assert!(drop_keeps_book_and_house(&before, &leave));
        assert!(!ledger.presence.houses.iter().any(|h| h == "h-oak"));
        assert_eq!(leave.snapshot.house.house_name, "Oak");
        assert!(leave.snapshot.book.hour_two_held);
    }

    #[test]
    fn listen_loopback_unparked_client_door_still_quiet() {
        assert!(listen_loopback_enabled());
        assert!(!PowrushNet::Off.opens_listen_socket());
        assert!(!PowrushNet::Localhost.opens_listen_socket());
    }

    #[test]
    fn settings_lan_off_no_listen_no_outbound_title_grey() {
        assert!(title_never_sets_powrush_net_on());
        assert_eq!(resolve_powrush_net("off", None), PowrushNet::Off);
        assert_eq!(resolve_powrush_net("on", Some("on")), PowrushNet::Off);
        assert!(!settings_lan_may_outbound("off"));
        assert!(settings_lan_listen_bind("off").is_err());
        assert!(settings_lan_listen_bind("0.0.0.0").is_err());
        assert!(settings_lan_listen_bind("on").is_err());
        // Env localhost still the existing F8 outbound door when LAN is off (today).
        assert_eq!(
            resolve_powrush_net("off", Some("localhost")),
            PowrushNet::Localhost
        );
        assert!(!PowrushNet::Localhost.title_online_enabled());
    }

    #[test]
    fn settings_lan_loopback_bind_is_127_only_and_may_send_l0_climate() {
        let addr = settings_lan_listen_bind("loopback").expect("loopback");
        assert_eq!(addr.ip(), IpAddr::V4(Ipv4Addr::LOCALHOST));
        assert_eq!(addr.port(), 7788);
        assert_eq!(addr.to_string(), DEFAULT_LOCALHOST_LISTEN);
        assert!(validate_listen_bind("0.0.0.0:7788").is_err());
        assert!(settings_lan_may_outbound("loopback"));
        assert_eq!(resolve_powrush_net("loopback", None), PowrushNet::Localhost);
        assert_eq!(resolve_powrush_net("loopback", Some("off")), PowrushNet::Localhost);
        // Never a public bind, never Title Online, never POWRUSH_NET=on.
        assert!(!PowrushNet::Localhost.title_online_enabled());
        assert!(!PowrushNet::Localhost.opens_listen_socket());
        assert!(title_never_sets_powrush_net_on());
        let line = r#"{"v":1,"house":"Yard","hex":"local-hex","epoch":1,"seed_u64":7,"climate_digest":"aa","dress":"Seal · Grove"}"#;
        let climate = r#"{"hex_id":"local-hex","harmony":0.55,"stress":0.15}"#;
        let payload = loopback_share_payload(line, climate).unwrap();
        assert!(payload.contains("seed_u64"));
        assert!(payload.contains("harmony"));
        assert!(!payload.contains("peer_count"));
        assert!(!payload.contains("0.0.0.0"));
        assert!(loopback_share_payload("", "").is_none());
        assert!(loopback_share_payload(line, r#"{"peer_count":2}"#).is_none());
    }

    // HEX-LISTEN-EDGE-TESTS-1: bind validation table, net parsing and resolution,
    // the share-payload gate, hello and apply envelopes, drop. Tests only; no test
    // here reads or writes the process env or opens a socket.

    use crate::hex_shard_apply::soft_cap_houses;

    fn hello(house: &str, rev: u32, consent: bool) -> Envelope {
        Envelope::new(
            "hello",
            "hex_local_0",
            house,
            1,
            1,
            json!({ "protocol_rev": rev, "consent_copy": consent }),
        )
    }

    fn ledger() -> ShardLedger {
        ShardLedger::from_snapshot("hex_local_0", fixture_snapshot("hex_local_0"), 0)
    }

    /// HX1: every bind shape, its error variant and exact message.
    #[test]
    fn hx1_bind_validation_table_and_messages() {
        for ok in [
            "127.0.0.1:7788",
            "  127.0.0.1:80  ",
            "127.0.0.2:1",
            "127.255.255.254:65535",
            "[::1]:7788",
            "127.0.0.1:0",
        ] {
            let a = validate_listen_bind(ok).unwrap_or_else(|e| panic!("{ok:?}: {e:?}"));
            assert!(a.ip().is_loopback(), "{ok:?}");
        }
        assert_eq!(
            validate_listen_bind(" 127.0.0.1:81 ").unwrap().to_string(),
            "127.0.0.1:81"
        );
        for wild in [
            "0.0.0.0:7788",
            "0.0.0.0",
            " 0.0.0.0:1",
            "[::]:7788",
            "[::0]:7788",
            "::1",
            "::",
            "*:7788",
            "*",
        ] {
            assert!(
                matches!(validate_listen_bind(wild), Err(ListenRefuse::Wildcard(_))),
                "{wild:?}"
            );
        }
        for public in [
            "8.8.8.8:7788",
            "10.0.0.1:1",
            "128.0.0.1:1",
            "126.255.255.255:1",
            "[2001:db8::1]:1",
            "[::ffff:127.0.0.1]:80",
            "[fe80::1]:1",
        ] {
            assert!(
                matches!(
                    validate_listen_bind(public),
                    Err(ListenRefuse::PublicOrNonLoopback(_))
                ),
                "{public:?}"
            );
        }
        for bad in [
            "",
            "   ",
            "\t\n",
            "127.0.0.1",
            "localhost:7788",
            "abc",
            "127.0.0.1:99999",
            "127.0.0.1:-1",
            "127.0.0.1:7788 x",
            "1.2.3:4",
        ] {
            assert!(
                matches!(validate_listen_bind(bad), Err(ListenRefuse::BadAddr(_))),
                "{bad:?}"
            );
        }
        // Exact messages.
        assert_eq!(
            validate_listen_bind("  ").unwrap_err(),
            ListenRefuse::BadAddr("empty listen addr".into())
        );
        assert_eq!(
            validate_listen_bind(" 0.0.0.0:7788 ").unwrap_err(),
            ListenRefuse::Wildcard(
                "refusing public/wildcard bind 0.0.0.0:7788 — loopback only".into()
            )
        );
        assert_eq!(
            validate_listen_bind("8.8.8.8:7788").unwrap_err().as_str(),
            "refusing non-loopback bind 8.8.8.8 — loopback only"
        );
        assert!(validate_listen_bind("127.0.0.1")
            .unwrap_err()
            .as_str()
            .starts_with("bad listen addr 127.0.0.1: "));
        // as_str returns the inner text for every variant; serde uses snake_case.
        for (r, j) in [
            (ListenRefuse::BadAddr("x".into()), r#"{"bad_addr":"x"}"#),
            (
                ListenRefuse::PublicOrNonLoopback("x".into()),
                r#"{"public_or_non_loopback":"x"}"#,
            ),
            (ListenRefuse::Wildcard("x".into()), r#"{"wildcard":"x"}"#),
        ] {
            assert_eq!(r.as_str(), "x");
            assert_eq!(serde_json::to_string(&r).unwrap(), j);
            assert_eq!(serde_json::from_str::<ListenRefuse>(j).unwrap(), r);
        }
        assert_eq!(
            validate_listen_bind(DEFAULT_LOCALHOST_LISTEN)
                .unwrap()
                .to_string(),
            DEFAULT_LOCALHOST_LISTEN
        );
    }

    /// HX2: net parsing, resolution and the Settings LAN door, all pure.
    #[test]
    fn hx2_net_parse_resolve_and_settings_lan_tables() {
        for on in [
            "localhost",
            "loopback",
            "127.0.0.1",
            " LocalHost ",
            "LOOPBACK",
            "\t127.0.0.1\n",
        ] {
            assert_eq!(
                parse_powrush_net_from(Some(on)),
                PowrushNet::Localhost,
                "{on:?}"
            );
        }
        for off in [
            "off",
            "0",
            "false",
            "no",
            "",
            "  ",
            "on",
            "ON",
            "1",
            "true",
            "yes",
            "lan",
            "0.0.0.0",
            "local",
            "localhost:7788",
            "ws://127.0.0.1:7788",
        ] {
            assert_eq!(
                parse_powrush_net_from(Some(off)),
                PowrushNet::Off,
                "{off:?}"
            );
        }
        assert_eq!(parse_powrush_net_from(None), PowrushNet::Off);
        assert_eq!(PowrushNet::default(), PowrushNet::Off);
        assert_eq!(PowrushNet::Off.as_str(), "off");
        assert_eq!(PowrushNet::Localhost.as_str(), "localhost");
        for n in [PowrushNet::Off, PowrushNet::Localhost] {
            assert_eq!(
                serde_json::to_string(&n).unwrap(),
                format!("\"{}\"", n.as_str())
            );
            assert_eq!(parse_powrush_net_from(Some(n.as_str())), n);
            assert!(!n.opens_listen_socket() && !n.title_online_enabled());
        }
        assert!(PowrushNet::Localhost.may_outbound_ws() && !PowrushNet::Off.may_outbound_ws());
        assert!(title_never_sets_powrush_net_on());
        assert!(listen_loopback_enabled());
        assert_eq!(default_localhost_shard_url(), "ws://127.0.0.1:7788");
        assert!(default_localhost_shard_url().ends_with(&DEFAULT_LOCALHOST_LISTEN[10..]));
        // Resolve: only a loopback LAN value wins over the env; trim and case ignored.
        for lan in ["loopback", "LOOPBACK", " Loopback ", "\tloopback\n"] {
            for env in [None, Some("off"), Some("on"), Some("localhost")] {
                assert_eq!(
                    resolve_powrush_net(lan, env),
                    PowrushNet::Localhost,
                    "{lan:?} {env:?}"
                );
            }
            assert!(settings_lan_may_outbound(lan), "{lan:?}");
            let a = settings_lan_listen_bind(lan).unwrap_or_else(|e| panic!("{lan:?}: {e:?}"));
            assert_eq!(a.to_string(), "127.0.0.1:7788");
        }
        for lan in [
            "off",
            "on",
            "",
            "  ",
            "loopback2",
            "localhost",
            "127.0.0.1",
            "0.0.0.0",
            "lan",
        ] {
            assert!(!settings_lan_may_outbound(lan), "{lan:?}");
            assert_eq!(
                settings_lan_listen_bind(lan).unwrap_err(),
                ListenRefuse::BadAddr("LAN off — no listen, no outbound from Settings".into()),
                "{lan:?}"
            );
            assert_eq!(resolve_powrush_net(lan, None), PowrushNet::Off, "{lan:?}");
            assert_eq!(
                resolve_powrush_net(lan, Some("on")),
                PowrushNet::Off,
                "{lan:?}"
            );
            assert_eq!(
                resolve_powrush_net(lan, Some("localhost")),
                PowrushNet::Localhost,
                "{lan:?}: env still opens the door"
            );
        }
    }

    /// HX3: the loopback share payload gate.
    #[test]
    fn hx3_loopback_share_payload_table() {
        let g = r#"{"seed_u64":7}"#;
        let c = r#"{"harmony":0.5}"#;
        assert_eq!(loopback_share_payload("", ""), None);
        assert_eq!(loopback_share_payload("  ", "\n\t"), None);
        assert_eq!(loopback_share_payload(g, "").as_deref(), Some(g));
        assert_eq!(loopback_share_payload("", c).as_deref(), Some(c));
        assert_eq!(
            loopback_share_payload(g, c),
            Some(format!("{g}\n{c}")),
            "genshare line first, climate second"
        );
        // Trimmed at both ends, exact output.
        assert_eq!(
            loopback_share_payload(&format!("  {g}\n"), &format!("\t{c}  ")),
            Some(format!("{g}\n{c}"))
        );
        // Either side must start with '{' when present.
        for (a, b) in [
            ("[1]", ""),
            ("", "[1]"),
            ("seed", c),
            (g, "harmony"),
            ("x{}", "{}"),
            ("{}", "x{}"),
        ] {
            assert_eq!(loopback_share_payload(a, b), None, "{a:?} {b:?}");
        }
        assert_eq!(loopback_share_payload("{}", "{}"), Some("{}\n{}".into()));
        // Each banned marker refuses from either side, in any case.
        for bad in [
            r#"{"peer_count":2}"#,
            r#"{"PEER_COUNT":2}"#,
            r#"{"player_count":2}"#,
            r#"{"Player_Count":2}"#,
            r#"{"combat":1}"#,
            r#"{"x":"+str"}"#,
            r#"{"x":"+STR"}"#,
            r#"{"bind":"0.0.0.0"}"#,
        ] {
            assert_eq!(loopback_share_payload(bad, ""), None, "{bad}");
            assert_eq!(loopback_share_payload("", bad), None, "{bad}");
            assert_eq!(loopback_share_payload(g, bad), None, "{bad}");
            assert_eq!(loopback_share_payload(bad, c), None, "{bad}");
        }
        // Near misses pass: the combat key must be exactly "combat" in quotes.
        for ok in [
            r#"{"combatant":1}"#,
            r#"{"combat_ready":1}"#,
            r#"{"peers":2}"#,
            r#"{"x":"127.0.0.1"}"#,
            r#"{"str":3}"#,
        ] {
            assert_eq!(loopback_share_payload(ok, "").as_deref(), Some(ok), "{ok}");
        }
    }

    /// HX4: hello refusals in order, exact reasons, and what a refusal leaves alone.
    #[test]
    fn hx4_hello_refusals_order_and_untouched_ledger() {
        let want = Some(format!("want {PROTOCOL_ID} rev {PROTOCOL_REV}"));
        let mut l = ledger();
        let before = l.clone();
        // Bad envelope version, protocol id, then kind.
        let mut e = hello("h-a", 1, true);
        e.v = ENVELOPE_V + 1;
        assert_eq!(
            handle_hello(&mut l, &e),
            HelloSession::No {
                code: RejectCode::Proto,
                reason: want.clone()
            }
        );
        let mut e = hello("h-a", 1, true);
        e.pid = "powrush.hex.v0".into();
        assert_eq!(
            handle_hello(&mut l, &e),
            HelloSession::No {
                code: RejectCode::Proto,
                reason: want.clone()
            }
        );
        let mut e = hello("h-a", 1, true);
        e.kind = "take".into();
        assert_eq!(
            handle_hello(&mut l, &e),
            HelloSession::No {
                code: RejectCode::Proto,
                reason: Some("expected hello got take".into())
            }
        );
        // A bad proto wins over a wrong kind.
        let mut e = hello("h-a", 1, true);
        e.v = 0;
        e.kind = "take".into();
        assert!(matches!(
            handle_hello(&mut l, &e),
            HelloSession::No { reason, .. } if reason == want
        ));
        // Body rev and consent: rev is checked before consent.
        for (rev, consent, code) in [
            (2, true, RejectCode::Proto),
            (0, true, RejectCode::Proto),
            (2, false, RejectCode::Proto),
            (1, false, RejectCode::CopyDenied),
        ] {
            assert_eq!(
                handle_hello(&mut l, &hello("h-a", rev, consent)),
                HelloSession::No {
                    code,
                    reason: Some("hello_no".into())
                },
                "rev {rev} consent {consent}"
            );
        }
        // A body that does not parse counts as no consent; a missing consent key too.
        for body in [
            json!({}),
            json!(null),
            json!("hi"),
            json!({"protocol_rev": "1"}),
            json!({"protocol_rev": 1}),
        ] {
            let e = Envelope::new("hello", "hex_local_0", "h-a", 1, 1, body.clone());
            assert_eq!(
                handle_hello(&mut l, &e),
                HelloSession::No {
                    code: RejectCode::CopyDenied,
                    reason: Some("hello_no".into())
                },
                "{body}"
            );
        }
        assert_eq!(
            l, before,
            "no refusal seats a house or touches the snapshot"
        );
    }

    /// HX5: hello_ok seats once, adopts the house id, and the soft cap refuses the 33rd.
    #[test]
    fn hx5_hello_ok_seating_adoption_and_soft_cap() {
        let mut l = ledger();
        let s = handle_hello(&mut l, &hello("h-a", 1, true));
        assert_eq!(
            s,
            HelloSession::Ok {
                house: "h-a".into(),
                presence: Presence {
                    houses: vec!["h-a".into()]
                }
            }
        );
        assert_eq!(l.snapshot.house.house_id, "h-a");
        // Same house again: still one seat; a new house is adopted as the face.
        assert!(matches!(
            handle_hello(&mut l, &hello("h-a", 1, true)),
            HelloSession::Ok { .. }
        ));
        assert_eq!(l.presence.houses, vec!["h-a".to_string()]);
        let s = handle_hello(&mut l, &hello("h-b", 1, true));
        assert_eq!(l.snapshot.house.house_id, "h-b");
        assert_eq!(
            s,
            HelloSession::Ok {
                house: "h-b".into(),
                presence: Presence {
                    houses: vec!["h-a".into(), "h-b".into()]
                }
            }
        );
        // An empty house id still seats an empty seat and does not become the face.
        let mut l2 = ledger();
        l2.snapshot.house.house_id = "keep".into();
        assert!(matches!(
            handle_hello(&mut l2, &hello("", 1, true)),
            HelloSession::Ok { .. }
        ));
        assert_eq!(l2.snapshot.house.house_id, "keep");
        assert_eq!(l2.presence.houses, vec![String::new()]);
        // Soft cap: fill 32; a new house is refused, a seated one still gets in.
        let mut full = ledger();
        for i in 0..soft_cap_houses() {
            assert!(matches!(
                handle_hello(&mut full, &hello(&format!("h{i}"), 1, true)),
                HelloSession::Ok { .. }
            ));
        }
        assert_eq!(presence_house_count(&full.presence), 32);
        let face = full.snapshot.house.house_id.clone();
        assert_eq!(
            handle_hello(&mut full, &hello("late", 1, true)),
            HelloSession::No {
                code: RejectCode::NoPack,
                reason: Some("soft cap reached".into())
            }
        );
        assert_eq!(presence_house_count(&full.presence), 32);
        assert_eq!(
            full.snapshot.house.house_id, face,
            "a refused house is not adopted"
        );
        assert!(matches!(
            handle_hello(&mut full, &hello("h0", 1, true)),
            HelloSession::Ok { .. }
        ));
        assert_eq!(presence_house_count(&full.presence), 32);
        assert_eq!(presence_house_count(&Presence::default()), 0);
    }

    /// HX6: hello reply envelopes and the session wire shape.
    #[test]
    fn hx6_hello_reply_envelopes_and_session_wire() {
        let presence = Presence {
            houses: vec!["h-a".into(), "h-b".into()],
        };
        let ok = HelloSession::Ok {
            house: "h-a".into(),
            presence: presence.clone(),
        };
        let e = hello_reply_envelope("hx", "h-a", &ok, 77);
        assert_eq!(
            (
                e.v,
                e.pid.as_str(),
                e.kind.as_str(),
                e.hex.as_str(),
                e.house.as_str(),
                e.seq,
                e.ts_ms
            ),
            (ENVELOPE_V, PROTOCOL_ID, "hello_ok", "hx", "h-a", 0, 77)
        );
        assert_eq!(
            e.body,
            json!({ "presence": { "houses": ["h-a", "h-b"] }, "protocol_rev": 1 })
        );
        let no = HelloSession::No {
            code: RejectCode::CopyDenied,
            reason: Some("hello_no".into()),
        };
        let e = hello_reply_envelope("hx", "h-z", &no, 5);
        assert_eq!(
            (
                e.kind.as_str(),
                e.hex.as_str(),
                e.house.as_str(),
                e.seq,
                e.ts_ms
            ),
            ("hello_no", "hx", "h-z", 0, 5)
        );
        assert_eq!(
            e.body,
            json!({ "code": "COPY_DENIED", "reason": "hello_no" })
        );
        let bare = HelloSession::No {
            code: RejectCode::Proto,
            reason: None,
        };
        assert_eq!(
            hello_reply_envelope("hx", "h", &bare, 0).body,
            json!({ "code": "PROTO" })
        );
        // Replies pass the proto check.
        assert!(hello_reply_envelope("hx", "h", &ok, 1)
            .check_proto(PROTOCOL_REV)
            .is_ok());
        // Session wire: snake_case variant keys.
        let j = serde_json::to_value(&ok).unwrap();
        assert_eq!(
            j,
            json!({ "ok": { "house": "h-a", "presence": { "houses": ["h-a", "h-b"] } } })
        );
        assert_eq!(serde_json::from_value::<HelloSession>(j).unwrap(), ok);
        let j = serde_json::to_value(&no).unwrap();
        assert_eq!(
            j,
            json!({ "no": { "code": "COPY_DENIED", "reason": "hello_no" } })
        );
        assert_eq!(serde_json::from_value::<HelloSession>(j).unwrap(), no);
    }

    /// HX7: client op replies: applied and rejected envelopes use the ledger's hex.
    #[test]
    fn hx7_apply_client_op_reply_envelopes() {
        let mut l = ledger();
        let flow = |seq: u64| Envelope::new("flow", "other_hex", "h-a", seq, 3, json!({}));
        let r = apply_client_op(&mut l, &flow(4), 99);
        assert_eq!(
            (
                r.kind.as_str(),
                r.hex.as_str(),
                r.house.as_str(),
                r.seq,
                r.ts_ms
            ),
            ("apply", "hex_local_0", "h-a", 4, 99),
            "hex comes from the ledger, ts from the caller"
        );
        assert_eq!(r.body, json!({ "op": "flow", "seq": 4 }));
        assert_eq!(l.last_seq, 4);
        assert_eq!(l.presence.houses, vec!["h-a".to_string()]);
        // Replaying the same or an older seq is refused; the reply carries the request seq.
        for seq in [4u64, 3, 0] {
            let r = apply_client_op(&mut l, &flow(seq), 100);
            assert_eq!(
                (
                    r.kind.as_str(),
                    r.hex.as_str(),
                    r.house.as_str(),
                    r.seq,
                    r.ts_ms
                ),
                ("reject", "hex_local_0", "h-a", seq, 100)
            );
            let body: RejectBody = serde_json::from_value(r.body).unwrap();
            assert_eq!(body.code, RejectCode::StaleSeq, "seq {seq}");
            assert_eq!(l.last_seq, 4);
        }
        // Unknown kind and bad proto are Proto rejects with their reasons.
        let r = apply_client_op(
            &mut l,
            &Envelope::new("dance", "hx", "h-a", 9, 1, json!({})),
            1,
        );
        let body: RejectBody = serde_json::from_value(r.body).unwrap();
        assert_eq!((r.kind.as_str(), r.seq), ("reject", 9));
        assert_eq!(
            (body.code, body.reason.as_deref()),
            (RejectCode::Proto, Some("unknown kind dance"))
        );
        let mut bad = flow(10);
        bad.v = 0;
        let body: RejectBody =
            serde_json::from_value(apply_client_op(&mut l, &bad, 1).body).unwrap();
        assert_eq!(
            body.reason,
            Some(format!("want {PROTOCOL_ID} rev {PROTOCOL_REV}"))
        );
        assert_eq!(l.last_seq, 4);
    }

    /// HX8: client drop unseats only that house and certifies the snapshot.
    #[test]
    fn hx8_client_drop_and_survival_truth_table() {
        let mut l = ledger();
        for h in ["h-a", "h-b", "h-c"] {
            seat_house(&mut l, h).unwrap();
        }
        l.snapshot.house.house_name = "Oak".into();
        let leave = client_drop(&mut l, "h-b");
        assert_eq!(
            l.presence.houses,
            vec!["h-a".to_string(), "h-c".to_string()]
        );
        assert_eq!(leave.mode, AuthorityMode::Offline);
        assert!(!leave.login_wall);
        assert_eq!(leave.snapshot, l.snapshot);
        // Unknown house and a second drop change nothing.
        for h in ["h-b", "nobody", ""] {
            client_drop(&mut l, h);
            assert_eq!(
                l.presence.houses,
                vec!["h-a".to_string(), "h-c".to_string()],
                "{h:?}"
            );
        }
        // Duplicate seats (set by hand) are all removed.
        l.presence.houses = vec!["x".into(), "y".into(), "x".into()];
        client_drop(&mut l, "x");
        assert_eq!(l.presence.houses, vec!["y".to_string()]);
        // Survival check: every field matters.
        let before = fixture_snapshot("hex_local_0");
        let good = leave_or_drop(before.clone());
        assert!(drop_keeps_book_and_house(&before, &good));
        let mut online = good.clone();
        online.mode = AuthorityMode::Online;
        assert!(!drop_keeps_book_and_house(&before, &online));
        let mut walled = good.clone();
        walled.login_wall = true;
        assert!(!drop_keeps_book_and_house(&before, &walled));
        let mut lost_book = good.clone();
        lost_book.snapshot.book.hour_two_held = !before.book.hour_two_held;
        assert!(!drop_keeps_book_and_house(&before, &lost_book));
        let mut lost_house = good.clone();
        lost_house.snapshot.house.house_name = "Elsewhere".into();
        assert!(!drop_keeps_book_and_house(&before, &lost_house));
        // Climate may differ without failing the check (only book and house are pinned).
        let mut moved = good;
        moved.snapshot.climate.tons_moved += 1;
        assert!(drop_keeps_book_and_house(&before, &moved));
    }
}
