//! Hour pack — Slice 22 (v23.2.29) + Hour three civic (v23.2.35)
//!
//! One file remembers the Charter door and the civic book.
//! Old SpaceSession-only and hour-two-only JSON still load.
//! Contact: info@Rathor.ai

use serde::{Deserialize, Serialize};

use crate::embassy::Embassy;
use crate::fabricator::Fabricator;
use crate::infra_spill::InfraWitness;
use crate::ledger_bind::{ContractState, LedgerBoard};
use crate::space_law::SpaceSession;
use crate::vertical_factory::VerticalFactory;

/// SAVE-VERSION-8 — hour pack save version. 0 = written before stamping.
pub const HOUR_TWO_V: u16 = 1;

/// On-disk hour state. Flattened session keeps 23.2.28 files readable.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HourTwoPack {
    #[serde(default)]
    pub v: u16,
    #[serde(flatten)]
    pub session: SpaceSession,
    #[serde(default)]
    pub factory: VerticalFactory,
    #[serde(default)]
    pub witness: InfraWitness,
    #[serde(default)]
    pub board: LedgerBoard,
    #[serde(default)]
    pub fabricator: Fabricator,
    #[serde(default)]
    pub embassy: Embassy,
    #[serde(default)]
    pub complete: bool,
    #[serde(default)]
    pub hour_three_complete: bool,
}

impl Default for HourTwoPack {
    fn default() -> Self {
        Self {
            v: HOUR_TWO_V,
            session: SpaceSession::default(),
            factory: VerticalFactory::default(),
            witness: InfraWitness::default(),
            board: LedgerBoard::default(),
            fabricator: Fabricator::default(),
            embassy: Embassy::default(),
            complete: false,
            hour_three_complete: false,
        }
    }
}

impl HourTwoPack {
    /// SAVE-VERSION-8. v0 is stamp-only to v1. A newer stamp loads defaults; the file is ignored.
    pub fn from_json(raw: &str) -> Self {
        if Self::stamp_is_newer(raw) {
            return Self::default();
        }
        if let Ok(pack) = serde_json::from_str::<HourTwoPack>(raw) {
            return Self { v: HOUR_TWO_V, ..pack };
        }
        if let Ok(session) = serde_json::from_str::<SpaceSession>(raw) {
            return Self {
                session,
                ..Default::default()
            };
        }
        Self::default()
    }

    /// SAVE-VERSION-8. True when `raw` carries a stamp newer than this build. Do not write over it.
    pub fn stamp_is_newer(raw: &str) -> bool {
        serde_json::from_str::<serde_json::Value>(raw).ok().and_then(|j| j.get("v")?.as_u64()).is_some_and(|v| v > u64::from(HOUR_TWO_V))
    }

    pub fn ledger_settled(&self) -> bool {
        self.board
            .open()
            .map(|c| c.state == ContractState::Settled)
            .unwrap_or(false)
    }

    /// Hour two is held when the House is live, the spill was seen, and Bind settled.
    pub fn mark_complete(&mut self) {
        self.complete = self.session.charter_skin_live()
            && self.witness.seen
            && self.ledger_settled();
    }

    /// Hour three is a house latch. Once the book is held, a hex stub embassy
    /// (not seated) must not clear it — travel writes hex climate, not the house book.
    pub fn mark_hour_three(&mut self) {
        if self.hour_three_complete {
            return;
        }
        self.hour_three_complete = self.fabricator.pack.unlocked() && self.embassy.seated;
    }

    /// Hex stub embassy must not replace the house seat or drop the book flag.
    /// `prior` is the on-disk house pack before this persist.
    pub fn keep_house_book_over_hex_stub(&mut self, prior: &HourTwoPack) {
        if prior.hour_three_complete {
            self.hour_three_complete = true;
        }
        if prior.embassy.seated && !self.embassy.seated {
            self.embassy = prior.embassy.clone();
        }
        if prior.complete {
            self.complete = true;
        }
    }

    pub fn line(&self, door_ready: bool) -> &'static str {
        if self.hour_three_complete {
            "Hour three held · the book is yours"
        } else if self.complete {
            "Hour two held · the yard remembers"
        } else if self.session.charter_skin_live() && self.witness.seen {
            "L Ledger · E Bind then escort"
        } else {
            self.session.hour_two_line(door_ready)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::space_law::{CharterKind, HexFlag};

    #[test]
    fn old_session_json_still_loads() {
        let raw = r#"{"charter_id":"house-local","hex":"Frontier","kind":"House","warrant":{"h":0.0,"i":0.0,"c":0.0,"f":0.0,"x":0.0,"repair":0.0,"return_cargo":0.0,"council":0.0,"tend_spill":0.0}}"#;
        let pack = HourTwoPack::from_json(raw);
        assert_eq!(pack.session.hex, HexFlag::Frontier);
        assert_eq!(pack.session.charter_id.as_deref(), Some("house-local"));
        assert!(pack.session.charter_skin_live());
        assert!(!pack.complete);
        assert!(!pack.hour_three_complete);
        assert!(!pack.factory.founded);
    }

    #[test]
    fn settle_marks_hour_two_held() {
        let mut pack = HourTwoPack::default();
        assert_eq!(pack.line(true), "Tab Charter — the ridge is open");
        assert!(pack.session.take_frontier_ridge());
        pack.session.charter_id = Some("house-local".into());
        pack.session.kind = CharterKind::House;
        pack.factory.found_house();
        pack.witness.ensure_offline_extractor();
        pack.witness.seen = true;
        pack.board.ensure_i2("local-i2");
        assert_eq!(pack.act_until_settled(), "settled");
        pack.mark_complete();
        assert!(pack.complete);
        assert_eq!(pack.line(true), "Hour two held · the yard remembers");
    }

    /// Playtest H2-L: Settled is Bind/escort, not Digit3 / option 3 / lethal.
    #[test]
    fn bind_not_option_three_marks_settled() {
        let mut pack = HourTwoPack::default();
        assert!(pack.session.take_frontier_ridge());
        pack.session.charter_id = Some("house-local".into());
        pack.session.kind = CharterKind::House;
        pack.factory.found_house();
        pack.witness.ensure_offline_extractor();
        pack.witness.seen = true;
        pack.board.ensure_i2("local-i2");
        assert_eq!(
            pack.board.open().map(|c| c.win),
            Some(crate::ledger_bind::WinCondition::BindEscort),
            "default win is Bind, not option 3 / lethal"
        );
        assert_eq!(pack.act_until_settled(), "settled");
        pack.mark_complete();
        assert!(pack.complete);
        assert!(pack.ledger_settled());
        let json = serde_json::to_string(&pack).expect("pack json");
        let loaded = HourTwoPack::from_json(&json);
        assert!(loaded.complete);
        assert!(loaded.ledger_settled());
        assert_eq!(loaded.session.charter_id.as_deref(), Some("house-local"));
    }

    #[test]
    fn proof_pack_and_seat_mark_hour_three() {
        let mut pack = HourTwoPack::default();
        assert_eq!(pack.fabricator.craft_next(), "planted");
        assert_eq!(pack.fabricator.craft_next(), "crafted");
        assert_eq!(pack.fabricator.craft_next(), "unlocked");
        pack.embassy.ensure_lamp(&pack.fabricator.pack);
        assert_eq!(pack.embassy.request_seat(), "seated");
        pack.mark_hour_three();
        assert!(pack.hour_three_complete);
        assert_eq!(pack.line(true), "Hour three held · the book is yours");
    }

    impl HourTwoPack {
        fn act_until_settled(&mut self) -> &'static str {
            let mut last = "idle";
            for _ in 0..8 {
                last = self.board.act_local();
                if last == "settled" {
                    break;
                }
            }
            last
        }
    }

    #[test]
    fn peace_json_is_not_complete() {
        let pack = HourTwoPack::from_json("{}");
        assert_eq!(pack.session.hex, HexFlag::Peace);
        let mut p = pack;
        p.mark_complete();
        assert!(!p.complete);
        p.mark_hour_three();
        assert!(!p.hour_three_complete);
    }

    #[test]
    fn hex_stub_embassy_does_not_unlatch_house_book() {
        let prior = crate::stranger_loop_proof::hour_three_held_fixture();
        assert!(prior.hour_three_complete);
        assert!(prior.embassy.seated);
        let mut live = prior.clone();
        live.embassy = crate::embassy::Embassy {
            lamp_live: false,
            seated: false,
            ..Default::default()
        };
        live.mark_hour_three();
        assert!(
            live.hour_three_complete,
            "mark_hour_three is a house latch — stub seat must not drop the book"
        );
        live.keep_house_book_over_hex_stub(&prior);
        assert!(live.embassy.seated);
        assert_eq!(live.embassy, prior.embassy);
        assert!(live.complete);
    }

    use crate::ledger_bind::LedgerBoard;

    fn ht_held() -> HourTwoPack {
        crate::stranger_loop_proof::hour_three_held_fixture()
    }

    fn ht_json(p: &HourTwoPack) -> serde_json::Value {
        serde_json::to_value(p).unwrap()
    }

    fn ht_with(key: &str, v: serde_json::Value) -> String {
        let mut j = ht_json(&ht_held());
        j[key] = v;
        j.to_string()
    }

    fn ht_without(key: &str) -> String {
        let mut j = ht_json(&ht_held());
        assert!(j.as_object_mut().unwrap().remove(key).is_some(), "{key}");
        j.to_string()
    }

    /// The parts that only live in the pack, not in the flattened session.
    fn ht_pack_only(p: &HourTwoPack) -> (bool, bool, bool, bool, bool, bool) {
        (p.complete, p.hour_three_complete, p.embassy.seated, p.fabricator.pack.unlocked(), p.factory.founded, p.witness.seen)
    }

    /// ht1: a held pack round-trips equal and byte-stable and writes `"v": 1`.
    /// No `v` and `v: 0` migrate to v1 and keep every part; unknown keys (the
    /// client's extra keys on the same file) are tolerated and keep every part.
    #[test]
    fn ht1_round_trip_migrate_and_unknown_keys() {
        let held = ht_held();
        assert_eq!(ht_pack_only(&held), (true, true, true, true, true, true), "fixture is fully held");
        let raw = serde_json::to_string(&held).unwrap();
        assert_eq!(ht_json(&held)["v"], serde_json::json!(HOUR_TWO_V));
        let back = HourTwoPack::from_json(&raw);
        assert_eq!(back, held);
        assert_eq!(serde_json::to_string(&back).unwrap(), raw);
        assert_eq!(HourTwoPack::default().v, HOUR_TWO_V);
        for raw in [ht_without("v"), ht_with("v", serde_json::json!(0)), ht_with("gate_seal", serde_json::json!({ "sealed": true })), ht_with("stance", serde_json::json!("x"))] {
            assert_eq!(HourTwoPack::from_json(&raw), held, "{raw}");
        }
    }

    /// ht2: `stamp_is_newer` flags exactly a top-level unsigned `v` above 1
    /// (including values too big for u16), and a newer stamp loads defaults:
    /// the whole file is ignored, even its readable session.
    #[test]
    fn ht2_newer_stamp_is_ignored_whole() {
        for v in [serde_json::json!(2), serde_json::json!(65535), serde_json::json!(70000), serde_json::json!(u64::MAX)] {
            let raw = ht_with("v", v.clone());
            assert!(HourTwoPack::stamp_is_newer(&raw), "{v}");
            assert_eq!(HourTwoPack::from_json(&raw), HourTwoPack::default(), "{v}");
        }
        for v in [serde_json::json!(0), serde_json::json!(1), serde_json::json!(null), serde_json::json!(2.0), serde_json::json!("2"), serde_json::json!(-2), serde_json::json!([2])] {
            assert!(!HourTwoPack::stamp_is_newer(&ht_with("v", v.clone())), "{v}");
        }
        for raw in ["", "{", "null", "[{\"v\":2}]", "{\"V\":2}", "{\"board\":{\"v\":2}}"] {
            assert!(!HourTwoPack::stamp_is_newer(raw), "{raw:?}");
        }
        assert!(!HourTwoPack::stamp_is_newer(&ht_without("v")));
    }

    /// ht3: every pack-only part has a serde default, so dropping any one of
    /// them keeps the rest of the file (only that part reads default).
    #[test]
    fn ht3_each_pack_part_defaults_alone() {
        let held = ht_held();
        for key in ["factory", "witness", "board", "fabricator", "embassy", "complete", "hour_three_complete"] {
            let p = HourTwoPack::from_json(&ht_without(key));
            assert_eq!(p.session, held.session, "{key}");
            let mut want = held.clone();
            match key {
                "factory" => want.factory = Default::default(),
                "witness" => want.witness = Default::default(),
                "board" => want.board = Default::default(),
                "fabricator" => want.fabricator = Default::default(),
                "embassy" => want.embassy = Default::default(),
                "complete" => want.complete = false,
                _ => want.hour_three_complete = false,
            }
            assert_eq!(p, want, "{key}");
        }
    }

    /// ht4: the fallback ladder, pinned as today. A pack that does not parse
    /// whole, but whose session does, loads the session only: one bad pack
    /// field (a float or null stamp, a non-bool flag, a null part) drops the
    /// book flags, seat, fabricator, factory and witness. A missing session
    /// field (hex, kind, warrant) loads full defaults. Not JSON loads defaults.
    #[test]
    fn ht4_fallback_ladder_drops_pack_parts_on_one_bad_field() {
        let held = ht_held();
        for (key, v) in [
            ("v", serde_json::json!(2.0)), ("v", serde_json::json!(null)), ("v", serde_json::json!(-1)),
            ("complete", serde_json::json!("yes")), ("hour_three_complete", serde_json::json!(1)),
            ("embassy", serde_json::json!(null)), ("factory", serde_json::json!(5)),
        ] {
            let p = HourTwoPack::from_json(&ht_with(key, v.clone()));
            assert_eq!(p.session, held.session, "{key}={v}: session kept");
            assert_eq!(p, HourTwoPack { session: held.session.clone(), ..Default::default() }, "{key}={v}");
            assert_eq!(ht_pack_only(&p), (false, false, false, false, false, false), "{key}={v}");
        }
        for key in ["hex", "kind", "warrant"] {
            assert_eq!(HourTwoPack::from_json(&ht_without(key)), HourTwoPack::default(), "missing {key}");
        }
        assert!(HourTwoPack::from_json(&ht_without("charter_id")).hour_three_complete, "charter_id is optional");
        for raw in ["", "{", "{}", "null", "[]", "1", "{\"hex\":\"Frontier\"}"] {
            assert_eq!(HourTwoPack::from_json(raw), HourTwoPack::default(), "{raw:?}");
        }
    }

    /// ht5: `mark_complete` needs all three (live charter skin, spill seen,
    /// first contract Settled) and recomputes every call, so it is not a latch.
    /// `ledger_settled` reads only the first contract.
    #[test]
    fn ht5_mark_complete_needs_all_three_and_recomputes() {
        let held = ht_held();
        assert!(held.ledger_settled());
        for (skin, seen, settled) in [(true, true, true), (false, true, true), (true, false, true), (true, true, false), (false, false, false)] {
            let mut p = held.clone();
            if !skin {
                p.session.hex = crate::space_law::HexFlag::Peace;
            }
            p.witness.seen = seen;
            if !settled {
                p.board.contracts[0].state = ContractState::Escorting;
            }
            p.mark_complete();
            assert_eq!(p.complete, skin && seen && settled, "{skin} {seen} {settled}");
        }
        let mut no_id = held.clone();
        no_id.session.charter_id = None;
        no_id.mark_complete();
        assert!(!no_id.complete, "charter id is part of the skin");

        let mut empty = held.clone();
        empty.board = LedgerBoard::default();
        assert!(!empty.ledger_settled());
        let mut second = held.clone();
        let mut first = second.board.contracts[0].clone();
        first.state = ContractState::Posted;
        second.board.contracts.insert(0, first);
        assert!(!second.ledger_settled(), "only the first contract counts");
        for st in [ContractState::Posted, ContractState::Taken, ContractState::Tribunal, ContractState::Failed, ContractState::Expired] {
            let mut p = held.clone();
            p.board.contracts[0].state = st;
            assert!(!p.ledger_settled(), "{st:?}");
        }
    }

    /// ht6: `mark_hour_three` sets on Proof Pack unlocked AND seated, and once
    /// held it never clears.
    #[test]
    fn ht6_mark_hour_three_is_a_latch() {
        let held = ht_held();
        for (repair, logi, seated) in [(true, true, true), (false, true, true), (true, false, true), (true, true, false), (false, false, false)] {
            let mut p = HourTwoPack { hour_three_complete: false, ..held.clone() };
            p.fabricator.pack.repair = repair;
            p.fabricator.pack.logi = logi;
            p.embassy.seated = seated;
            p.mark_hour_three();
            assert_eq!(p.hour_three_complete, repair && logi && seated, "{repair} {logi} {seated}");
        }
        let mut p = HourTwoPack { hour_three_complete: true, ..Default::default() };
        p.mark_hour_three();
        assert!(p.hour_three_complete);
    }

    /// ht7: keeping the house book over a hex stub only ever adds. Prior flags
    /// are kept; a false prior never clears a live flag; the prior embassy
    /// comes back only when the prior was seated and the live one is not.
    #[test]
    fn ht7_keep_house_book_only_adds() {
        let held = ht_held();
        let mut bare = HourTwoPack::default();
        bare.keep_house_book_over_hex_stub(&HourTwoPack::default());
        assert_eq!(bare, HourTwoPack::default());

        let mut live = held.clone();
        live.keep_house_book_over_hex_stub(&HourTwoPack::default());
        assert_eq!(live, held, "an empty prior never clears");

        let other_seat = crate::embassy::Embassy { seated: true, last_line: "live seat".into(), ..held.embassy.clone() };
        let mut live = HourTwoPack { embassy: other_seat.clone(), ..held.clone() };
        live.keep_house_book_over_hex_stub(&held);
        assert_eq!(live.embassy, other_seat, "a seated live embassy is not replaced");

        let unseated_prior = HourTwoPack { embassy: crate::embassy::Embassy { last_line: "prior".into(), ..Default::default() }, ..HourTwoPack::default() };
        let mut live = HourTwoPack { embassy: crate::embassy::Embassy { last_line: "live".into(), ..Default::default() }, ..HourTwoPack::default() };
        live.keep_house_book_over_hex_stub(&unseated_prior);
        assert_eq!(live.embassy.last_line, "live", "an unseated prior is not copied");

        for (complete, h3) in [(true, false), (false, true)] {
            let prior = HourTwoPack { complete, hour_three_complete: h3, ..Default::default() };
            let mut live = HourTwoPack::default();
            live.keep_house_book_over_hex_stub(&prior);
            assert_eq!((live.complete, live.hour_three_complete), (complete, h3));
        }
    }

    /// ht8: `line` priority. Hour three beats hour two beats the Ledger prompt
    /// beats the session line, and `door_ready` only reaches the session line.
    #[test]
    fn ht8_line_priority() {
        let held = ht_held();
        for door in [true, false] {
            assert_eq!(held.line(door), "Hour three held · the book is yours");
            assert_eq!(HourTwoPack { hour_three_complete: false, ..held.clone() }.line(door), "Hour two held · the yard remembers");
            let prompt = HourTwoPack { hour_three_complete: false, complete: false, ..held.clone() };
            assert_eq!(prompt.line(door), "L Ledger · E Bind then escort");
            let mut unseen = prompt.clone();
            unseen.witness.seen = false;
            assert_eq!(unseen.line(door), "Frontier · L Ledger · Q House");
        }
        assert_eq!(HourTwoPack::default().line(true), "Tab Charter — the ridge is open");
        assert_eq!(HourTwoPack::default().line(false), "Peace · tend then allocate");
        let mut seen_in_peace = HourTwoPack::default();
        seen_in_peace.witness.seen = true;
        assert_eq!(seen_in_peace.line(true), "Tab Charter — the ridge is open", "a seen spill without a live skin is not the Ledger prompt");
        let peace_held = HourTwoPack { complete: true, ..Default::default() };
        assert_eq!(peace_held.line(false), "Hour two held · the yard remembers", "the flag wins even in Peace");
    }
}
