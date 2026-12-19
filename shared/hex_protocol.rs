//! F1 — shared hex shard protocol types (v23.2.54)
//!
//! protocol_id `powrush.hex.v1` · protocol_rev `1`.
//! Pure serde shapes + reject helpers. Default: no listen socket / no WS client.
//! F8: outbound WS gated by POWRUSH_NET=localhost (see hex_listen).
//! No server unpark. Default remains offline client authority.
//! Contact: info@Rathor.ai

use serde::{Deserialize, Serialize};

/// Wire protocol identity. Mismatch → [`RejectCode::Proto`].
pub const PROTOCOL_ID: &str = "powrush.hex.v1";
/// Wire revision. Bump only with a steward PROTOCOL.md change.
pub const PROTOCOL_REV: u32 = 1;
/// Envelope `v` for this rev.
pub const ENVELOPE_V: u32 = 1;

/// JSON envelope — every message on the wire (when net exists).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Envelope {
    pub v: u32,
    pub pid: String,
    pub kind: String,
    pub hex: String,
    pub house: String,
    pub seq: u64,
    pub ts_ms: u64,
    pub body: serde_json::Value,
}

impl Envelope {
    pub fn new(kind: impl Into<String>, hex: impl Into<String>, house: impl Into<String>, seq: u64, ts_ms: u64, body: serde_json::Value) -> Self {
        Self {
            v: ENVELOPE_V,
            pid: PROTOCOL_ID.into(),
            kind: kind.into(),
            hex: hex.into(),
            house: house.into(),
            seq,
            ts_ms,
            body,
        }
    }

    /// Pid / rev / envelope version check. Wrong → PROTO.
    pub fn check_proto(&self, peer_rev: u32) -> Result<(), RejectCode> {
        if self.v != ENVELOPE_V || self.pid != PROTOCOL_ID || peer_rev != PROTOCOL_REV {
            return Err(RejectCode::Proto);
        }
        Ok(())
    }
}

/// Client → shard op kinds (also used offline as local intent tags).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Op {
    Tend,
    Take,
    Flow,
    Reserve,
    Mend,
    Lane,
    Bind,
    DeclareLethal,
    ClearLethal,
    NameHouse,
    RequestSeat,
    SnapshotReq,
    Hello,
}

impl Op {
    pub fn as_str(self) -> &'static str {
        match self {
            Op::Tend => "tend",
            Op::Take => "take",
            Op::Flow => "flow",
            Op::Reserve => "reserve",
            Op::Mend => "mend",
            Op::Lane => "lane",
            Op::Bind => "bind",
            Op::DeclareLethal => "declare_lethal",
            Op::ClearLethal => "clear_lethal",
            Op::NameHouse => "name_house",
            Op::RequestSeat => "request_seat",
            Op::SnapshotReq => "snapshot_req",
            Op::Hello => "hello",
        }
    }
}

/// Shard → client reply kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShardKind {
    Apply,
    Reject,
    Snapshot,
    Week,
    Presence,
    HelloOk,
    HelloNo,
}

impl ShardKind {
    pub fn as_str(self) -> &'static str {
        match self {
            ShardKind::Apply => "apply",
            ShardKind::Reject => "reject",
            ShardKind::Snapshot => "snapshot",
            ShardKind::Week => "week",
            ShardKind::Presence => "presence",
            ShardKind::HelloOk => "hello_ok",
            ShardKind::HelloNo => "hello_no",
        }
    }
}

/// Reject codes — steward-locked set for v1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RejectCode {
    StaleSeq,
    NoTake,
    NotCharter,
    NoBook,
    NoPack,
    BadReserve,
    Teleport,
    Proto,
    CopyDenied,
}

impl RejectCode {
    pub fn as_str(self) -> &'static str {
        match self {
            RejectCode::StaleSeq => "STALE_SEQ",
            RejectCode::NoTake => "NO_TAKE",
            RejectCode::NotCharter => "NOT_CHARTER",
            RejectCode::NoBook => "NO_BOOK",
            RejectCode::NoPack => "NO_PACK",
            RejectCode::BadReserve => "BAD_RESERVE",
            RejectCode::Teleport => "TELEPORT",
            RejectCode::Proto => "PROTO",
            RejectCode::CopyDenied => "COPY_DENIED",
        }
    }
}

/// Reject body on the wire.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RejectBody {
    pub code: RejectCode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// Hello body — client proposes rev; shard answers hello_ok / hello_no.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HelloBody {
    pub protocol_rev: u32,
    #[serde(default)]
    pub consent_copy: bool,
}

/// Presence = houses array only. Never carry client-side n_online.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Presence {
    pub houses: Vec<String>,
}

/// Book flags inside a ledger snapshot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BookFlags {
    #[serde(default)]
    pub hour_two_held: bool,
    #[serde(default)]
    pub hour_three_held: bool,
}

/// House face inside a ledger snapshot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SnapshotHouse {
    pub house_id: String,
    pub house_name: String,
}

impl Default for SnapshotHouse {
    fn default() -> Self {
        Self {
            house_id: "local-hex".into(),
            house_name: "Unnamed House".into(),
        }
    }
}

/// Climate slice of the ledger snapshot (wire-stable fields).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SnapshotClimate {
    pub hex_id: String,
    pub harmony: f32,
    pub stress: f32,
    pub regen: f32,
    pub reserve_pool: u32,
    pub restored_count: u32,
    pub tons_moved: u32,
}

impl Default for SnapshotClimate {
    fn default() -> Self {
        Self {
            hex_id: "local-hex".into(),
            harmony: 0.55,
            stress: 0.15,
            regen: 0.08,
            reserve_pool: 0,
            restored_count: 0,
            tons_moved: 0,
        }
    }
}

/// Standing slice of the ledger snapshot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SnapshotStanding {
    pub hex_id: String,
    pub peace: f32,
    pub harmony: f32,
    pub consumption: f32,
    pub steward: f32,
    pub human_hybrid_heat: f32,
    #[serde(default)]
    pub declared_lethal: bool,
    #[serde(default)]
    pub tariff_paid: u32,
}

impl Default for SnapshotStanding {
    fn default() -> Self {
        Self {
            hex_id: "local-hex".into(),
            peace: 0.72,
            harmony: 0.55,
            consumption: 0.12,
            steward: 0.40,
            human_hybrid_heat: 0.0,
            declared_lethal: false,
            tariff_paid: 0,
        }
    }
}

/// Week slice of the ledger snapshot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SnapshotWeek {
    pub week_id: String,
    pub tons_moved: u32,
    pub restored_count: u32,
}

impl Default for SnapshotWeek {
    fn default() -> Self {
        Self {
            week_id: "local-week".into(),
            tons_moved: 0,
            restored_count: 0,
        }
    }
}

/// Full ledger snapshot — climate / standing / week / book / house.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Snapshot {
    pub climate: SnapshotClimate,
    pub standing: SnapshotStanding,
    pub week: SnapshotWeek,
    pub book: BookFlags,
    pub house: SnapshotHouse,
}

/// Well / node tiredness for take gating (local or shard-side).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WellFace {
    Idle,
    Glowing,
    Tended,
    Resting,
    Stressed,
}

impl WellFace {
    pub fn is_tired(self) -> bool {
        matches!(self, WellFace::Resting | WellFace::Stressed)
    }
}

/// declare_lethal before book → NO_BOOK.
pub fn reject_declare_lethal_before_book(hour_three_held: bool) -> Result<(), RejectCode> {
    if hour_three_held {
        Ok(())
    } else {
        Err(RejectCode::NoBook)
    }
}

/// declare_lethal before Settled (hour two held) → NOT_CHARTER.
pub fn reject_declare_lethal_before_settled(hour_two_held: bool) -> Result<(), RejectCode> {
    if hour_two_held {
        Ok(())
    } else {
        Err(RejectCode::NotCharter)
    }
}

/// take on tired well → NO_TAKE.
pub fn reject_take_on_tired(face: WellFace) -> Result<(), RejectCode> {
    if face.is_tired() {
        Err(RejectCode::NoTake)
    } else {
        Ok(())
    }
}

/// protocol_rev / pid mismatch → PROTO.
pub fn reject_rev_mismatch(peer_pid: &str, peer_rev: u32) -> Result<(), RejectCode> {
    if peer_pid != PROTOCOL_ID || peer_rev != PROTOCOL_REV {
        Err(RejectCode::Proto)
    } else {
        Ok(())
    }
}

/// Join without copy consent → COPY_DENIED.
pub fn reject_copy_without_consent(consent_copy: bool) -> Result<(), RejectCode> {
    if consent_copy {
        Ok(())
    } else {
        Err(RejectCode::CopyDenied)
    }
}

/// seq must be strictly greater than last applied.
pub fn reject_stale_seq(seq: u64, last_applied: u64) -> Result<(), RejectCode> {
    if seq <= last_applied {
        Err(RejectCode::StaleSeq)
    } else {
        Ok(())
    }
}

/// request_seat without Proof Pack → NO_PACK.
pub fn reject_seat_without_pack(pack_unlocked: bool) -> Result<(), RejectCode> {
    if pack_unlocked {
        Ok(())
    } else {
        Err(RejectCode::NoPack)
    }
}

/// F1 law: default client does not listen; server stays parked.
pub fn default_client_listens() -> bool {
    false
}

pub fn server_unparked_v1() -> bool {
    false
}

/// Env mirror — POWRUSH_NET default off (honest offline).
/// F8: only `localhost` / `loopback` / `127.0.0.1` enable outbound WS intent.
/// Legacy on/true/yes do **not** open sockets (Settings/env door is localhost).
pub fn net_enabled() -> bool {
    match std::env::var("POWRUSH_NET") {
        Ok(v) => {
            let t = v.trim().to_ascii_lowercase();
            matches!(t.as_str(), "localhost" | "loopback" | "127.0.0.1")
        }
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reject_declare_lethal_before_book_is_no_book() {
        assert_eq!(
            reject_declare_lethal_before_book(false),
            Err(RejectCode::NoBook)
        );
        assert_eq!(reject_declare_lethal_before_book(true), Ok(()));
        assert_eq!(RejectCode::NoBook.as_str(), "NO_BOOK");
        assert_eq!(
            reject_declare_lethal_before_settled(false),
            Err(RejectCode::NotCharter)
        );
        assert_eq!(reject_declare_lethal_before_settled(true), Ok(()));
        assert_eq!(RejectCode::NotCharter.as_str(), "NOT_CHARTER");
    }

    #[test]
    fn reject_take_on_tired_is_no_take() {
        assert_eq!(
            reject_take_on_tired(WellFace::Resting),
            Err(RejectCode::NoTake)
        );
        assert_eq!(
            reject_take_on_tired(WellFace::Stressed),
            Err(RejectCode::NoTake)
        );
        assert_eq!(reject_take_on_tired(WellFace::Glowing), Ok(()));
        assert_eq!(RejectCode::NoTake.as_str(), "NO_TAKE");
    }

    #[test]
    fn presence_has_no_n_online_field() {
        let p = Presence {
            houses: vec!["Unnamed House".into(), "Oak".into()],
        };
        let raw = serde_json::to_string(&p).expect("ser");
        assert!(raw.contains("houses"));
        assert!(!raw.contains("n_online"));
        let back: Presence = serde_json::from_str(&raw).expect("de");
        assert_eq!(back.houses.len(), 2);
        // Client must not invent a count field on the struct.
        let v: serde_json::Value = serde_json::from_str(&raw).unwrap();
        assert!(v.get("n_online").is_none());
    }

    #[test]
    fn rev_mismatch_is_proto() {
        assert_eq!(
            reject_rev_mismatch("powrush.hex.v1", 2),
            Err(RejectCode::Proto)
        );
        assert_eq!(
            reject_rev_mismatch("other.pid", PROTOCOL_REV),
            Err(RejectCode::Proto)
        );
        assert_eq!(reject_rev_mismatch(PROTOCOL_ID, PROTOCOL_REV), Ok(()));
        let env = Envelope::new("hello", "local-hex", "h1", 1, 0, serde_json::json!({}));
        assert_eq!(env.check_proto(99), Err(RejectCode::Proto));
        assert_eq!(env.check_proto(PROTOCOL_REV), Ok(()));
        assert_eq!(RejectCode::Proto.as_str(), "PROTO");
    }

    #[test]
    fn envelope_round_trip_op_and_reject() {
        let body = serde_json::json!({ "protocol_rev": 1, "consent_copy": true });
        let env = Envelope::new(Op::Hello.as_str(), "local-hex", "local-house", 1, 1_700_000_000_000, body);
        let raw = serde_json::to_string(&env).unwrap();
        let back: Envelope = serde_json::from_str(&raw).unwrap();
        assert_eq!(back.pid, PROTOCOL_ID);
        assert_eq!(back.kind, "hello");
        assert_eq!(back.v, ENVELOPE_V);

        let rej = RejectBody {
            code: RejectCode::CopyDenied,
            reason: Some("no consent".into()),
        };
        let rraw = serde_json::to_string(&rej).unwrap();
        assert!(rraw.contains("COPY_DENIED"));
        let rback: RejectBody = serde_json::from_str(&rraw).unwrap();
        assert_eq!(rback.code, RejectCode::CopyDenied);
    }

    #[test]
    fn default_net_path_no_listen_no_unpark() {
        assert!(!default_client_listens());
        assert!(!server_unparked_v1());
        // Without POWRUSH_NET=localhost, net stays off.
        std::env::remove_var("POWRUSH_NET");
        assert!(!net_enabled());
    }

    #[test]
    fn snapshot_shape_has_ledger_parts() {
        let s = Snapshot::default();
        let raw = serde_json::to_value(&s).unwrap();
        for key in ["climate", "standing", "week", "book", "house"] {
            assert!(raw.get(key).is_some(), "missing {key}");
        }
        assert!(raw.get("n_online").is_none());
    }

    #[test]
    fn reject_helpers_cover_pack_seq_copy() {
        assert_eq!(reject_seat_without_pack(false), Err(RejectCode::NoPack));
        assert_eq!(reject_stale_seq(3, 3), Err(RejectCode::StaleSeq));
        assert_eq!(reject_stale_seq(4, 3), Ok(()));
        assert_eq!(reject_copy_without_consent(false), Err(RejectCode::CopyDenied));
        assert_eq!(reject_copy_without_consent(true), Ok(()));
    }

    #[test]
    fn op_and_shard_kind_wire_names() {
        assert_eq!(Op::DeclareLethal.as_str(), "declare_lethal");
        assert_eq!(Op::SnapshotReq.as_str(), "snapshot_req");
        assert_eq!(ShardKind::HelloOk.as_str(), "hello_ok");
        assert_eq!(ShardKind::HelloNo.as_str(), "hello_no");
        assert_eq!(ShardKind::Presence.as_str(), "presence");
    }
    const HP_CODES: [RejectCode; 9] = [
        RejectCode::StaleSeq, RejectCode::NoTake, RejectCode::NotCharter, RejectCode::NoBook, RejectCode::NoPack,
        RejectCode::BadReserve, RejectCode::Teleport, RejectCode::Proto, RejectCode::CopyDenied,
    ];
    const HP_OPS: [Op; 13] = [
        Op::Tend, Op::Take, Op::Flow, Op::Reserve, Op::Mend, Op::Lane, Op::Bind, Op::DeclareLethal,
        Op::ClearLethal, Op::NameHouse, Op::RequestSeat, Op::SnapshotReq, Op::Hello,
    ];
    const HP_KINDS: [ShardKind; 7] = [
        ShardKind::Apply, ShardKind::Reject, ShardKind::Snapshot, ShardKind::Week, ShardKind::Presence,
        ShardKind::HelloOk, ShardKind::HelloNo,
    ];
    const HP_FACES: [WellFace; 5] = [WellFace::Idle, WellFace::Glowing, WellFace::Tended, WellFace::Resting, WellFace::Stressed];

    fn hp_json<T: Serialize>(t: &T) -> String {
        serde_json::to_string(t).unwrap()
    }

    /// hp1: every reject code's `as_str` is exactly its serde name, all nine are
    /// distinct, each round-trips, and the wire refuses other spellings.
    #[test]
    fn hp1_reject_codes_as_str_matches_serde_and_is_unique() {
        let mut seen = std::collections::BTreeSet::new();
        for c in HP_CODES {
            assert_eq!(hp_json(&c), format!("\"{}\"", c.as_str()), "{c:?}");
            assert_eq!(serde_json::from_str::<RejectCode>(&hp_json(&c)).unwrap(), c);
            assert!(seen.insert(c.as_str()), "duplicate {}", c.as_str());
        }
        for bad in ["\"stale_seq\"", "\"StaleSeq\"", "\"STALE-SEQ\"", "\"\"", "\"GOLD\"", "3"] {
            assert!(serde_json::from_str::<RejectCode>(bad).is_err(), "{bad}");
        }
    }

    /// hp2: every op and shard kind's `as_str` is exactly its serde name, all are
    /// distinct, and the wire refuses other spellings.
    #[test]
    fn hp2_op_and_shard_kind_as_str_matches_serde() {
        let mut seen = std::collections::BTreeSet::new();
        for op in HP_OPS {
            assert_eq!(hp_json(&op), format!("\"{}\"", op.as_str()), "{op:?}");
            assert_eq!(serde_json::from_str::<Op>(&hp_json(&op)).unwrap(), op);
            assert!(seen.insert(op.as_str()), "duplicate {}", op.as_str());
        }
        for k in HP_KINDS {
            assert_eq!(hp_json(&k), format!("\"{}\"", k.as_str()), "{k:?}");
            assert_eq!(serde_json::from_str::<ShardKind>(&hp_json(&k)).unwrap(), k);
            assert!(seen.insert(k.as_str()), "op and shard kind names overlap at {}", k.as_str());
        }
        for bad in ["\"Tend\"", "\"declareLethal\"", "\"DECLARE_LETHAL\"", "\"hello-ok\"", "\"\""] {
            assert!(serde_json::from_str::<Op>(bad).is_err(), "{bad}");
            assert!(serde_json::from_str::<ShardKind>(bad).is_err(), "{bad}");
        }
    }

    /// hp3: exactly Resting and Stressed are tired; take is refused on exactly
    /// those; faces use snake_case on the wire.
    #[test]
    fn hp3_well_faces_tired_set_and_names() {
        let tired: Vec<WellFace> = HP_FACES.into_iter().filter(|f| f.is_tired()).collect();
        assert_eq!(tired, vec![WellFace::Resting, WellFace::Stressed]);
        for f in HP_FACES {
            assert_eq!(reject_take_on_tired(f).is_err(), f.is_tired(), "{f:?}");
            if f.is_tired() {
                assert_eq!(reject_take_on_tired(f), Err(RejectCode::NoTake));
            }
        }
        let names: Vec<String> = HP_FACES.iter().map(hp_json).collect();
        assert_eq!(names, ["\"idle\"", "\"glowing\"", "\"tended\"", "\"resting\"", "\"stressed\""]);
    }

    /// hp4: `check_proto` refuses each of the three mismatches on its own (envelope
    /// v, pid, peer rev), compares the pid exactly, and passes only all three right.
    #[test]
    fn hp4_check_proto_each_leg_and_exact_pid() {
        let good = Envelope::new("tend", "hx", "h", 1, 0, serde_json::Value::Null);
        assert_eq!(good.check_proto(PROTOCOL_REV), Ok(()));
        for v in [0, 2, u32::MAX] {
            assert_eq!(Envelope { v, ..good.clone() }.check_proto(PROTOCOL_REV), Err(RejectCode::Proto), "v {v}");
        }
        for pid in ["", "powrush.hex.v2", "Powrush.hex.v1", "powrush.hex.v1 ", " powrush.hex.v1", "powrush.hex"] {
            assert_eq!(Envelope { pid: pid.into(), ..good.clone() }.check_proto(PROTOCOL_REV), Err(RejectCode::Proto), "{pid:?}");
            assert_eq!(reject_rev_mismatch(pid, PROTOCOL_REV), Err(RejectCode::Proto), "{pid:?}");
        }
        for rev in [0, 2, u32::MAX] {
            assert_eq!(good.check_proto(rev), Err(RejectCode::Proto), "rev {rev}");
            assert_eq!(reject_rev_mismatch(PROTOCOL_ID, rev), Err(RejectCode::Proto), "rev {rev}");
        }
        // Kind, hex, house, seq and body are not protocol legs.
        let odd = Envelope::new("", "", "", 0, u64::MAX, serde_json::json!([1, 2]));
        assert_eq!(odd.check_proto(PROTOCOL_REV), Ok(()));
    }

    /// hp5: an envelope needs every field (none default), keeps an arbitrary JSON
    /// body exactly, and round-trips byte-stable.
    #[test]
    fn hp5_envelope_fields_required_and_body_kept() {
        let env = Envelope::new("name_house", "hx", "h-1", 7, 9, serde_json::json!({ "house_name": "Oak", "n": [1, null, 2.5] }));
        let raw = hp_json(&env);
        let back: Envelope = serde_json::from_str(&raw).unwrap();
        assert_eq!(back, env);
        assert_eq!(hp_json(&back), raw);
        let full: serde_json::Value = serde_json::from_str(&raw).unwrap();
        for key in ["v", "pid", "kind", "hex", "house", "seq", "ts_ms", "body"] {
            let mut j = full.clone();
            j.as_object_mut().unwrap().remove(key);
            assert!(serde_json::from_value::<Envelope>(j).is_err(), "missing {key}");
        }
        let mut j = full.clone();
        j["seq"] = serde_json::json!(-1);
        assert!(serde_json::from_value::<Envelope>(j).is_err(), "negative seq");
        let mut j = full;
        j["body"] = serde_json::Value::Null;
        assert_eq!(serde_json::from_value::<Envelope>(j).unwrap().body, serde_json::Value::Null);
    }

    /// hp6: a reject body omits `reason` when there is none and reads a missing
    /// reason as None; hello's `consent_copy` defaults to false, so a hello that
    /// does not say it consents is COPY_DENIED; `protocol_rev` is required.
    #[test]
    fn hp6_reject_body_reason_and_hello_consent_default() {
        let bare = RejectBody { code: RejectCode::StaleSeq, reason: None };
        assert_eq!(hp_json(&bare), r#"{"code":"STALE_SEQ"}"#);
        assert_eq!(serde_json::from_str::<RejectBody>(r#"{"code":"STALE_SEQ"}"#).unwrap(), bare);
        assert_eq!(serde_json::from_str::<RejectBody>(r#"{"code":"STALE_SEQ","reason":null}"#).unwrap(), bare);
        let said = RejectBody { code: RejectCode::Proto, reason: Some(String::new()) };
        assert_eq!(hp_json(&said), r#"{"code":"PROTO","reason":""}"#, "an empty reason is still written");
        assert!(serde_json::from_str::<RejectBody>(r#"{"reason":"x"}"#).is_err());

        let hello: HelloBody = serde_json::from_str(r#"{"protocol_rev":1}"#).unwrap();
        assert!(!hello.consent_copy);
        assert_eq!(reject_copy_without_consent(hello.consent_copy), Err(RejectCode::CopyDenied));
        let yes: HelloBody = serde_json::from_str(r#"{"protocol_rev":1,"consent_copy":true}"#).unwrap();
        assert_eq!(reject_copy_without_consent(yes.consent_copy), Ok(()));
        assert!(serde_json::from_str::<HelloBody>(r#"{"consent_copy":true}"#).is_err());
        assert!(serde_json::from_str::<HelloBody>(r#"{"protocol_rev":1,"consent_copy":"yes"}"#).is_err());
    }

    /// hp7: snapshot defaults and optional fields. Book flags and the standing's
    /// `declared_lethal` / `tariff_paid` default when absent (to false / 0, so an
    /// old snapshot never reads as lethal or held); every other slice and field is
    /// required; the default snapshot round-trips byte-stable.
    #[test]
    fn hp7_snapshot_defaults_optional_and_required_fields() {
        let s = Snapshot::default();
        let raw = hp_json(&s);
        assert_eq!(serde_json::from_str::<Snapshot>(&raw).unwrap(), s);
        assert_eq!(hp_json(&serde_json::from_str::<Snapshot>(&raw).unwrap()), raw);
        assert!(!s.book.hour_two_held && !s.book.hour_three_held);
        assert!(!s.standing.declared_lethal);
        assert_eq!(s.standing.tariff_paid, 0);
        assert_eq!((s.house.house_id.as_str(), s.house.house_name.as_str()), ("local-hex", "Unnamed House"));
        assert_eq!((s.climate.hex_id.as_str(), s.standing.hex_id.as_str(), s.week.week_id.as_str()), ("local-hex", "local-hex", "local-week"));

        let full: serde_json::Value = serde_json::from_str(&raw).unwrap();
        let mut j = full.clone();
        j["book"] = serde_json::json!({});
        j["standing"].as_object_mut().unwrap().remove("declared_lethal");
        j["standing"].as_object_mut().unwrap().remove("tariff_paid");
        let old: Snapshot = serde_json::from_value(j).unwrap();
        assert_eq!(old, s);
        for slice in ["climate", "standing", "week", "book", "house"] {
            let mut j = full.clone();
            j.as_object_mut().unwrap().remove(slice);
            assert!(serde_json::from_value::<Snapshot>(j).is_err(), "missing {slice}");
        }
        for (slice, key) in [("climate", "harmony"), ("climate", "tons_moved"), ("standing", "peace"), ("week", "week_id"), ("house", "house_name")] {
            let mut j = full.clone();
            j[slice].as_object_mut().unwrap().remove(key);
            assert!(serde_json::from_value::<Snapshot>(j).is_err(), "missing {slice}.{key}");
        }
    }

    /// hp8: the boolean gates pass on exactly one input each, and the seq gate is
    /// strict at every edge of u64.
    #[test]
    fn hp8_gates_exact_and_seq_edges() {
        assert_eq!((reject_seat_without_pack(false), reject_seat_without_pack(true)), (Err(RejectCode::NoPack), Ok(())));
        assert_eq!(reject_declare_lethal_before_book(false), Err(RejectCode::NoBook));
        assert_eq!(reject_declare_lethal_before_settled(false), Err(RejectCode::NotCharter));
        assert_eq!((reject_copy_without_consent(false), reject_copy_without_consent(true)), (Err(RejectCode::CopyDenied), Ok(())));
        for (seq, last, ok) in [
            (0, 0, false), (1, 0, true), (0, 1, false), (u64::MAX, u64::MAX, false),
            (u64::MAX, u64::MAX - 1, true), (0, u64::MAX, false), (u64::MAX, 0, true),
        ] {
            assert_eq!(reject_stale_seq(seq, last).is_ok(), ok, "seq {seq} last {last}");
            if !ok {
                assert_eq!(reject_stale_seq(seq, last), Err(RejectCode::StaleSeq));
            }
        }
    }
}
