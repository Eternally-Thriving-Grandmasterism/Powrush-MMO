//! F2–F4 — join / drop / presence / offline fallback helpers (v23.2.55)
//!
//! Authority rules beside `hex_protocol` shapes. No listen socket. No WS.
//! No server unpark. Default remains offline client authority.
//! Contact: info@Rathor.ai

use serde::{Deserialize, Serialize};

use crate::hex_protocol::{
    reject_copy_without_consent, reject_declare_lethal_before_book, reject_rev_mismatch,
    reject_take_on_tired, BookFlags, Envelope, HelloBody, Presence, RejectCode, ShardKind,
    Snapshot, SnapshotClimate, WellFace, PROTOCOL_ID, PROTOCOL_REV,
};

/// Who owns the ledger right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthorityMode {
    /// Client owns L0 disk. Online UI grey.
    Offline,
    /// Shard owns apply/reject/snapshot after hello_ok.
    Online,
}

impl Default for AuthorityMode {
    fn default() -> Self {
        AuthorityMode::Offline
    }
}

/// Outcome of a join / hello attempt.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JoinOutcome {
    /// hello_ok after consent — shard authority; local yard remains.
    Joined { local_yard_remains: bool },
    /// Player cancelled before consent — stay offline.
    CancelledStayOffline,
    /// COPY_DENIED / hello_no — stay offline.
    CopyDeniedStayOffline { code: RejectCode },
    /// PROTO — stay offline.
    ProtoStayOffline,
}

/// Leave or net-drop result: always offline with a certified snapshot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LeaveOutcome {
    pub mode: AuthorityMode,
    pub snapshot: Snapshot,
    pub login_wall: bool,
}

/// Conceptual L0 disk fixture for disconnect / book survival tests.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiskFixture {
    pub snapshot: Snapshot,
    pub book: BookFlags,
    pub authority: AuthorityMode,
}

impl DiskFixture {
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(raw: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(raw)
    }
}

/// Event-log style climate lineage for one hex (no silent merge).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HexEventLog {
    pub hex_id: String,
    pub lineage: String,
    pub climate: SnapshotClimate,
    pub events: Vec<String>,
}

impl HexEventLog {
    pub fn thrive(hex_id: &str) -> Self {
        Self {
            hex_id: hex_id.into(),
            lineage: "thrive".into(),
            climate: SnapshotClimate {
                hex_id: hex_id.into(),
                harmony: 0.82,
                stress: 0.08,
                regen: 0.18,
                reserve_pool: 4,
                restored_count: 3,
                tons_moved: 12,
            },
            events: vec!["tend".into(), "mend".into(), "lane".into(), "week_thrive".into()],
        }
    }

    pub fn poor(hex_id: &str) -> Self {
        Self {
            hex_id: hex_id.into(),
            lineage: "poor".into(),
            climate: SnapshotClimate {
                hex_id: hex_id.into(),
                harmony: 0.28,
                stress: 0.72,
                regen: 0.03,
                reserve_pool: 0,
                restored_count: 0,
                tons_moved: 40,
            },
            events: vec!["take".into(), "take".into(), "stress_spike".into(), "week_poor".into()],
        }
    }
}

/// Attempt join. Cancel / deny / proto → offline. Consent + ok → online; yard remains.
pub fn attempt_join(consent_copy: bool, cancelled: bool, peer_rev: u32) -> JoinOutcome {
    if cancelled {
        return JoinOutcome::CancelledStayOffline;
    }
    if reject_rev_mismatch(PROTOCOL_ID, peer_rev).is_err() {
        return JoinOutcome::ProtoStayOffline;
    }
    match reject_copy_without_consent(consent_copy) {
        Ok(()) => JoinOutcome::Joined {
            local_yard_remains: true,
        },
        Err(code) => JoinOutcome::CopyDeniedStayOffline { code },
    }
}

/// Authority after a join outcome.
pub fn authority_after_join(outcome: &JoinOutcome) -> AuthorityMode {
    match outcome {
        JoinOutcome::Joined { .. } => AuthorityMode::Online,
        JoinOutcome::CancelledStayOffline
        | JoinOutcome::CopyDeniedStayOffline { .. }
        | JoinOutcome::ProtoStayOffline => AuthorityMode::Offline,
    }
}

/// hello_no body with COPY_DENIED → offline.
pub fn hello_no_keeps_offline(code: RejectCode) -> AuthorityMode {
    let _ = code;
    AuthorityMode::Offline
}

/// Leave or net drop: last certified snapshot, offline, no login wall.
pub fn leave_or_drop(last_certified: Snapshot) -> LeaveOutcome {
    LeaveOutcome {
        mode: AuthorityMode::Offline,
        snapshot: last_certified,
        login_wall: false,
    }
}

/// Disconnect mid-tend: in-flight tend dropped; disk keeps last snapshot + book.
pub fn disconnect_mid_tend(disk: &DiskFixture) -> DiskFixture {
    DiskFixture {
        snapshot: disk.snapshot.clone(),
        book: disk.book.clone(),
        authority: AuthorityMode::Offline,
    }
}

/// Presence must be shard-authored houses only. Client-supplied n_online is rejected.
pub fn presence_from_shard(houses: Vec<String>) -> Presence {
    Presence { houses }
}

/// Returns Err if a JSON presence payload tries to carry client-authored n_online.
pub fn reject_client_authored_n_online(raw: &str) -> Result<Presence, &'static str> {
    let v: serde_json::Value = serde_json::from_str(raw).map_err(|_| "bad_json")?;
    if v.get("n_online").is_some() {
        return Err("client_cannot_author_n_online");
    }
    let p: Presence = serde_json::from_value(v).map_err(|_| "bad_presence")?;
    Ok(p)
}

/// Never merge two divergent hex histories silently.
pub fn merge_hex_histories_silent(a: &HexEventLog, b: &HexEventLog) -> Result<HexEventLog, &'static str> {
    if a.hex_id == b.hex_id && a.lineage != b.lineage {
        return Err("never_merge_two_hex_histories_silently");
    }
    if a == b {
        return Ok(a.clone());
    }
    Err("never_merge_two_hex_histories_silently")
}

/// F2–F4 law mirrors: still no listen / no unpark.
pub fn join_slice_listens() -> bool {
    false
}

pub fn join_slice_unparks_server() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hex_protocol::{
        reject_declare_lethal_before_settled, RejectBody, SnapshotHouse, SnapshotStanding,
        SnapshotWeek,
    };

    #[test]
    fn reject_declare_lethal_before_book_is_no_book() {
        assert_eq!(
            reject_declare_lethal_before_book(false),
            Err(RejectCode::NoBook)
        );
        assert_eq!(reject_declare_lethal_before_book(true), Ok(()));
        assert_eq!(
            reject_declare_lethal_before_settled(false),
            Err(RejectCode::NotCharter)
        );
        assert_eq!(reject_declare_lethal_before_settled(true), Ok(()));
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
    }

    #[test]
    fn presence_payload_rejects_client_n_online() {
        let honest = r#"{"houses":["Oak","Unnamed House"]}"#;
        let p = reject_client_authored_n_online(honest).expect("honest");
        assert_eq!(p.houses.len(), 2);
        assert!(!serde_json::to_string(&p).unwrap().contains("n_online"));

        let fake = r#"{"houses":["Oak"],"n_online":99}"#;
        assert_eq!(
            reject_client_authored_n_online(fake),
            Err("client_cannot_author_n_online")
        );

        let shard = presence_from_shard(vec!["Oak".into()]);
        let raw = serde_json::to_value(&shard).unwrap();
        assert!(raw.get("n_online").is_none());
    }

    #[test]
    fn rev_mismatch_is_proto() {
        assert_eq!(
            reject_rev_mismatch(PROTOCOL_ID, 2),
            Err(RejectCode::Proto)
        );
        assert_eq!(reject_rev_mismatch(PROTOCOL_ID, 1), Ok(()));
        let outcome = attempt_join(true, false, 99);
        assert_eq!(outcome, JoinOutcome::ProtoStayOffline);
        assert_eq!(authority_after_join(&outcome), AuthorityMode::Offline);
    }

    #[test]
    fn disconnect_mid_tend_keeps_last_snapshot_and_book() {
        let mut snap = Snapshot::default();
        snap.book = BookFlags {
            hour_two_held: true,
            hour_three_held: true,
        };
        snap.house = SnapshotHouse {
            house_id: "local-hex".into(),
            house_name: "Oak".into(),
        };
        snap.week = SnapshotWeek {
            week_id: "w1".into(),
            tons_moved: 7,
            restored_count: 2,
        };
        snap.standing = SnapshotStanding {
            declared_lethal: false,
            ..SnapshotStanding::default()
        };
        let disk = DiskFixture {
            snapshot: snap.clone(),
            book: snap.book.clone(),
            authority: AuthorityMode::Online,
        };
        // Conceptual tend in flight — never applied; disconnect.
        let after = disconnect_mid_tend(&disk);
        assert_eq!(after.authority, AuthorityMode::Offline);
        assert!(after.book.hour_two_held);
        assert!(after.book.hour_three_held);
        assert_eq!(after.snapshot.week.tons_moved, 7);
        assert_eq!(after.snapshot.house.house_name, "Oak");

        let raw = after.to_json().expect("ser");
        let loaded = DiskFixture::from_json(&raw).expect("de");
        assert_eq!(loaded.book.hour_three_held, true);
        assert_eq!(loaded.authority, AuthorityMode::Offline);
        assert!(!leave_or_drop(loaded.snapshot.clone()).login_wall);
        assert_eq!(leave_or_drop(loaded.snapshot).mode, AuthorityMode::Offline);
    }

    #[test]
    fn two_event_logs_diverge_climate_thrive_vs_poor() {
        let thrive = HexEventLog::thrive("local-hex");
        let poor = HexEventLog::poor("local-hex");
        assert_eq!(thrive.hex_id, poor.hex_id);
        assert!(thrive.climate.harmony > poor.climate.harmony);
        assert!(poor.climate.stress > thrive.climate.stress);
        assert_ne!(thrive.events, poor.events);
        assert_eq!(
            merge_hex_histories_silent(&thrive, &poor),
            Err("never_merge_two_hex_histories_silently")
        );
        // Same lineage round-trip ok.
        assert_eq!(
            merge_hex_histories_silent(&thrive, &thrive).unwrap().lineage,
            "thrive"
        );
        let raw_t = serde_json::to_string(&thrive).unwrap();
        let raw_p = serde_json::to_string(&poor).unwrap();
        let back_t: HexEventLog = serde_json::from_str(&raw_t).unwrap();
        let back_p: HexEventLog = serde_json::from_str(&raw_p).unwrap();
        assert!(back_t.climate.harmony > back_p.climate.harmony);
    }

    #[test]
    fn copy_denied_hello_no_keeps_offline() {
        let denied = attempt_join(false, false, PROTOCOL_REV);
        assert_eq!(
            denied,
            JoinOutcome::CopyDeniedStayOffline {
                code: RejectCode::CopyDenied
            }
        );
        assert_eq!(authority_after_join(&denied), AuthorityMode::Offline);
        assert_eq!(
            hello_no_keeps_offline(RejectCode::CopyDenied),
            AuthorityMode::Offline
        );

        let cancelled = attempt_join(true, true, PROTOCOL_REV);
        assert_eq!(cancelled, JoinOutcome::CancelledStayOffline);
        assert_eq!(authority_after_join(&cancelled), AuthorityMode::Offline);

        let ok = attempt_join(true, false, PROTOCOL_REV);
        assert_eq!(
            ok,
            JoinOutcome::Joined {
                local_yard_remains: true
            }
        );
        assert_eq!(authority_after_join(&ok), AuthorityMode::Online);

        let rej = RejectBody {
            code: RejectCode::CopyDenied,
            reason: Some("no consent".into()),
        };
        let env = Envelope::new(
            ShardKind::HelloNo.as_str(),
            "local-hex",
            "local-house",
            1,
            0,
            serde_json::to_value(&rej).unwrap(),
        );
        assert_eq!(env.kind, "hello_no");
        assert!(serde_json::to_string(&env).unwrap().contains("COPY_DENIED"));
    }

    #[test]
    fn join_hello_body_consent_round_trip() {
        let body = HelloBody {
            protocol_rev: PROTOCOL_REV,
            consent_copy: true,
        };
        let raw = serde_json::to_string(&body).unwrap();
        let back: HelloBody = serde_json::from_str(&raw).unwrap();
        assert!(back.consent_copy);
        assert_eq!(back.protocol_rev, 1);
    }

    #[test]
    fn join_slice_no_listen_no_unpark() {
        assert!(!join_slice_listens());
        assert!(!join_slice_unparks_server());
        assert_eq!(AuthorityMode::default(), AuthorityMode::Offline);
    }

    const HJ_CODES: [RejectCode; 9] = [
        RejectCode::StaleSeq, RejectCode::NoTake, RejectCode::NotCharter, RejectCode::NoBook, RejectCode::NoPack,
        RejectCode::BadReserve, RejectCode::Teleport, RejectCode::Proto, RejectCode::CopyDenied,
    ];

    fn hj_joined() -> JoinOutcome {
        JoinOutcome::Joined { local_yard_remains: true }
    }

    /// hj1: `attempt_join` over every input. Cancel wins over everything (even
    /// a bad rev with no consent); a rev mismatch wins over missing consent;
    /// only consent at the exact rev joins, and a join always keeps the yard.
    #[test]
    fn hj1_attempt_join_full_truth_table() {
        let denied = JoinOutcome::CopyDeniedStayOffline { code: RejectCode::CopyDenied };
        for consent in [false, true] {
            for rev in [0, PROTOCOL_REV, 2, u32::MAX] {
                let cancelled = attempt_join(consent, true, rev);
                assert_eq!(cancelled, JoinOutcome::CancelledStayOffline, "cancel {consent} {rev}");
                let want = if rev != PROTOCOL_REV {
                    JoinOutcome::ProtoStayOffline
                } else if consent {
                    hj_joined()
                } else {
                    denied.clone()
                };
                assert_eq!(attempt_join(consent, false, rev), want, "{consent} {rev}");
            }
        }
    }

    /// hj2: only a join is Online, whatever its yard flag; every other outcome
    /// and every hello_no code is Offline; Offline is the default.
    #[test]
    fn hj2_authority_after_every_outcome_and_code() {
        assert_eq!(authority_after_join(&hj_joined()), AuthorityMode::Online);
        assert_eq!(authority_after_join(&JoinOutcome::Joined { local_yard_remains: false }), AuthorityMode::Online);
        for o in [JoinOutcome::CancelledStayOffline, JoinOutcome::ProtoStayOffline] {
            assert_eq!(authority_after_join(&o), AuthorityMode::Offline, "{o:?}");
        }
        for code in HJ_CODES {
            assert_eq!(authority_after_join(&JoinOutcome::CopyDeniedStayOffline { code }), AuthorityMode::Offline, "{code:?}");
            assert_eq!(hello_no_keeps_offline(code), AuthorityMode::Offline, "{code:?}");
        }
        assert_eq!(AuthorityMode::default(), AuthorityMode::Offline);
    }

    /// hj3: wire names. Authority is snake_case; join outcomes are externally
    /// tagged snake_case with their fields; all round-trip; other spellings fail.
    #[test]
    fn hj3_authority_and_outcome_wire_names() {
        assert_eq!(serde_json::to_string(&AuthorityMode::Offline).unwrap(), "\"offline\"");
        assert_eq!(serde_json::to_string(&AuthorityMode::Online).unwrap(), "\"online\"");
        for bad in ["\"Offline\"", "\"ONLINE\"", "\"\"", "0"] {
            assert!(serde_json::from_str::<AuthorityMode>(bad).is_err(), "{bad}");
        }
        for (o, raw) in [
            (hj_joined(), r#"{"joined":{"local_yard_remains":true}}"#),
            (JoinOutcome::CancelledStayOffline, r#""cancelled_stay_offline""#),
            (JoinOutcome::CopyDeniedStayOffline { code: RejectCode::CopyDenied }, r#"{"copy_denied_stay_offline":{"code":"COPY_DENIED"}}"#),
            (JoinOutcome::ProtoStayOffline, r#""proto_stay_offline""#),
        ] {
            assert_eq!(serde_json::to_string(&o).unwrap(), raw);
            assert_eq!(serde_json::from_str::<JoinOutcome>(raw).unwrap(), o);
        }
        for bad in [r#""joined""#, r#"{"joined":{}}"#, r#""Joined""#, r#"{"copy_denied_stay_offline":{}}"#] {
            assert!(serde_json::from_str::<JoinOutcome>(bad).is_err(), "{bad}");
        }
    }

    /// hj4: leave or drop keeps the certified snapshot exactly, goes Offline and
    /// never shows a login wall; a disconnect keeps the disk's own snapshot and
    /// book as they are (even when the two disagree) and is Offline from either
    /// authority.
    #[test]
    fn hj4_leave_and_disconnect_keep_disk_exactly() {
        let mut snap = Snapshot::default();
        snap.house.house_name = "Oak".into();
        snap.week.tons_moved = 7;
        snap.book.hour_two_held = true;
        let out = leave_or_drop(snap.clone());
        assert_eq!(out, LeaveOutcome { mode: AuthorityMode::Offline, snapshot: snap.clone(), login_wall: false });

        let odd_book = BookFlags { hour_two_held: false, hour_three_held: true };
        for authority in [AuthorityMode::Online, AuthorityMode::Offline] {
            let disk = DiskFixture { snapshot: snap.clone(), book: odd_book.clone(), authority };
            let after = disconnect_mid_tend(&disk);
            assert_eq!(after, DiskFixture { authority: AuthorityMode::Offline, ..disk.clone() }, "{authority:?}");
            assert_eq!(after.book, odd_book, "the disk book is kept, not re-read from the snapshot");
            assert_eq!(after.snapshot.book, snap.book);
        }
    }

    /// hj5: the disk fixture round-trips byte-stable through its own json and
    /// needs all three parts; authority must be a known snake_case name.
    #[test]
    fn hj5_disk_fixture_json_required_parts() {
        let disk = DiskFixture { snapshot: Snapshot::default(), book: BookFlags { hour_two_held: true, hour_three_held: false }, authority: AuthorityMode::Online };
        let raw = disk.to_json().unwrap();
        let back = DiskFixture::from_json(&raw).unwrap();
        assert_eq!(back, disk);
        assert_eq!(back.to_json().unwrap(), raw);
        let full: serde_json::Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(full["authority"], serde_json::json!("online"));
        for key in ["snapshot", "book", "authority"] {
            let mut j = full.clone();
            j.as_object_mut().unwrap().remove(key);
            assert!(DiskFixture::from_json(&j.to_string()).is_err(), "missing {key}");
        }
        let mut j = full;
        j["authority"] = serde_json::json!("lan");
        assert!(DiskFixture::from_json(&j.to_string()).is_err());
        assert!(DiskFixture::from_json("").is_err());
    }

    /// hj6: presence guard. The `n_online` key is refused whatever its value
    /// (even null) and before the shape is checked; bad JSON and a bad shape
    /// get their own errors; houses are kept in order, duplicates included.
    /// Pinned as today: only that exact top-level key is refused, so other
    /// count-like keys pass and are dropped.
    #[test]
    fn hj6_presence_guard_edges() {
        for raw in [r#"{"houses":["Oak"],"n_online":0}"#, r#"{"houses":["Oak"],"n_online":null}"#, r#"{"n_online":"9"}"#, r#"{"houses":5,"n_online":1}"#] {
            assert_eq!(reject_client_authored_n_online(raw), Err("client_cannot_author_n_online"), "{raw}");
        }
        for raw in ["", "{", "not json"] {
            assert_eq!(reject_client_authored_n_online(raw), Err("bad_json"), "{raw:?}");
        }
        for raw in ["[]", "{}", r#"{"houses":"Oak"}"#, r#"{"houses":[1]}"#, r#"{"houses":null}"#, "null"] {
            assert_eq!(reject_client_authored_n_online(raw), Err("bad_presence"), "{raw}");
        }
        let p = reject_client_authored_n_online(r#"{"houses":["Oak","Ash","Oak"]}"#).unwrap();
        assert_eq!(p.houses, ["Oak", "Ash", "Oak"]);
        assert_eq!(reject_client_authored_n_online(r#"{"houses":[]}"#).unwrap(), Presence::default());
        for raw in [r#"{"houses":["Oak"],"N_online":9}"#, r#"{"houses":["Oak"],"online_count":9}"#, r#"{"houses":["Oak"],"meta":{"n_online":9}}"#] {
            let p = reject_client_authored_n_online(raw).unwrap_or_else(|e| panic!("{raw}: {e}"));
            assert!(!serde_json::to_string(&p).unwrap().contains("online"), "{raw}");
        }
        assert_eq!(presence_from_shard(vec!["b".into(), "a".into()]).houses, ["b", "a"]);
    }

    /// hj7: history merge. Only an identical log merges (to itself); a
    /// different lineage, hex, climate or event list is always refused with the
    /// one message, in both argument orders.
    #[test]
    fn hj7_merge_refuses_any_difference() {
        let t = HexEventLog::thrive("hx");
        assert_eq!(merge_hex_histories_silent(&t, &t.clone()), Ok(t.clone()));
        let mut other_hex = t.clone();
        other_hex.hex_id = "hy".into();
        let mut more_events = t.clone();
        more_events.events.push("tend".into());
        let mut other_climate = t.clone();
        other_climate.climate.tons_moved += 1;
        let mut other_hex_lineage = HexEventLog::poor("hy");
        other_hex_lineage.lineage = "thrive".into();
        for b in [HexEventLog::poor("hx"), HexEventLog::poor("hy"), other_hex, more_events, other_climate, other_hex_lineage] {
            assert_eq!(merge_hex_histories_silent(&t, &b), Err("never_merge_two_hex_histories_silently"), "{b:?}");
            assert_eq!(merge_hex_histories_silent(&b, &t), Err("never_merge_two_hex_histories_silently"), "{b:?}");
        }
    }

    /// hj8: the two fixtures. Each carries its hex id into the climate, stays
    /// within 0..=1 on the three rates, and pins its lineage and events; the
    /// thrive log is better on every climate number except tons moved.
    #[test]
    fn hj8_event_log_fixtures() {
        for id in ["local-hex", "", "hx 2"] {
            for log in [HexEventLog::thrive(id), HexEventLog::poor(id)] {
                assert_eq!((log.hex_id.as_str(), log.climate.hex_id.as_str()), (id, id));
                for r in [log.climate.harmony, log.climate.stress, log.climate.regen] {
                    assert!((0.0..=1.0).contains(&r), "{r}");
                }
                let back: HexEventLog = serde_json::from_str(&serde_json::to_string(&log).unwrap()).unwrap();
                assert_eq!(back, log);
            }
        }
        let (t, p) = (HexEventLog::thrive("h"), HexEventLog::poor("h"));
        assert_eq!((t.lineage.as_str(), p.lineage.as_str()), ("thrive", "poor"));
        assert_eq!(t.events, ["tend", "mend", "lane", "week_thrive"]);
        assert_eq!(p.events, ["take", "take", "stress_spike", "week_poor"]);
        assert!(t.climate.harmony > p.climate.harmony && t.climate.stress < p.climate.stress && t.climate.regen > p.climate.regen);
        assert!(t.climate.reserve_pool > p.climate.reserve_pool && t.climate.restored_count > p.climate.restored_count);
        assert!(t.climate.tons_moved < p.climate.tons_moved, "the poor hex moved more tons");
    }
}
