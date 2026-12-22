//! Identity persist — Slice 1 (v23.2.5)
//!
//! charter_id, WarrantWeight, CharterKind, lethal_count, repair_ratio.
//! Band is computed. Peace still reports live W = 0.
//! No tradecraft, no method replay. Contact: info@Rathor.ai

use serde::{Deserialize, Serialize};
use shared::space_law::{CharterKind, HexFlag, SpaceSession, WarrantBand, WarrantWeight};

/// Play-state bound to a DID. Not the signing key.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IdentityPersist {
    pub did: String,
    pub charter_id: Option<String>,
    pub kind: CharterKind,
    pub warrant: WarrantWeight,
    pub lethal_count: u32,
    pub repair_ratio: f32,
}

impl IdentityPersist {
    pub fn new(did: impl Into<String>) -> Self {
        Self {
            did: did.into(),
            charter_id: None,
            kind: CharterKind::PatchworkFirm,
            warrant: WarrantWeight::default(),
            lethal_count: 0,
            repair_ratio: 0.0,
        }
    }

    pub fn band(&self, hex: HexFlag) -> WarrantBand {
        self.warrant.band(hex)
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }

    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(s)
    }

    /// Apply into the hour session. Hex stays with the world, not the DID.
    pub fn apply_to_session(&self, session: &mut SpaceSession) {
        session.charter_id = self.charter_id.clone();
        session.kind = self.kind;
        session.warrant = self.warrant;
    }

    /// Bridge export: listed fields only. No hunt/sabotage methods.
    pub fn bridge_export(&self, hex: HexFlag) -> serde_json::Value {
        serde_json::json!({
            "did": self.did,
            "charter_id": self.charter_id,
            "kind": self.kind,
            "warrant_live": self.warrant.live(hex),
            "band": self.band(hex).label(),
            "lethal_count": self.lethal_count,
            "repair_ratio": self.repair_ratio,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_keeps_charter_and_kind() {
        let mut p = IdentityPersist::new("did:powrush:test");
        p.charter_id = Some("iec-1".into());
        p.kind = CharterKind::CoOp;
        p.warrant.i = 4.0;
        let json = p.to_json().unwrap();
        let q = IdentityPersist::from_json(&json).unwrap();
        assert_eq!(q.charter_id.as_deref(), Some("iec-1"));
        assert_eq!(q.kind, CharterKind::CoOp);
        assert!((q.warrant.i - 4.0).abs() < 0.01);
        assert!(!json.to_lowercase().contains("sabotage"));
        assert!(!json.to_lowercase().contains("tradecraft"));
    }

    #[test]
    fn peace_live_w_stays_zero_after_load() {
        let mut p = IdentityPersist::new("did:powrush:test");
        p.warrant.h = 80.0;
        let mut session = SpaceSession::default();
        p.apply_to_session(&mut session);
        assert_eq!(session.hex, HexFlag::Peace);
        assert_eq!(session.warrant_live(), 0.0);
        assert_eq!(p.band(HexFlag::Peace), WarrantBand::Clean);
        let export = p.bridge_export(HexFlag::Peace);
        assert_eq!(export["warrant_live"], 0.0);
        assert_eq!(export["band"], "Clean");
    }

    #[test]
    fn frontier_band_is_readable() {
        let mut p = IdentityPersist::new("did:powrush:test");
        p.warrant.i = 25.0; // 0.80 * 25 = 20 → Cited (15–34)
        assert_eq!(p.band(HexFlag::Frontier), WarrantBand::Cited);
        assert!(p.bridge_export(HexFlag::Frontier)["warrant_live"].as_f64().unwrap() > 15.0);
        p.warrant.i = 50.0; // 0.80 * 50 = 40 → Wanted (35–64)
        assert_eq!(p.band(HexFlag::Frontier), WarrantBand::Wanted);
    }

    // RSIL-EDGE-TESTS-1: malformed input, idempotency and reset/reconnect cases. Tests only.

    #[test]
    fn rsil_p1_new_has_the_documented_defaults() {
        let p = IdentityPersist::new("did:powrush:x");
        assert_eq!(p.did, "did:powrush:x");
        assert_eq!(p.charter_id, None);
        assert_eq!(p.kind, CharterKind::PatchworkFirm);
        assert_eq!(p.warrant, WarrantWeight::default());
        assert_eq!(p.lethal_count, 0);
        assert_eq!(p.repair_ratio, 0.0);
    }

    #[test]
    fn rsil_p2_json_round_trip_is_lossless_and_stable() {
        let mut p = IdentityPersist::new("did:powrush:abc");
        p.charter_id = Some("grove-7".into());
        p.kind = CharterKind::ChoirAtelier;
        p.warrant.c = 3.5;
        p.lethal_count = u32::MAX;
        p.repair_ratio = 0.25;
        let once = p.to_json().unwrap();
        let q = IdentityPersist::from_json(&once).unwrap();
        assert_eq!(q, p);
        assert_eq!(q.to_json().unwrap(), once, "second save writes the same bytes");
    }

    #[test]
    fn rsil_p3_none_charter_round_trips_as_none() {
        let p = IdentityPersist::new("did:powrush:abc");
        let json = p.to_json().unwrap();
        assert!(json.contains("\"charter_id\":null"));
        assert_eq!(IdentityPersist::from_json(&json).unwrap().charter_id, None);
    }

    #[test]
    fn rsil_p4_malformed_json_is_an_error_not_a_panic() {
        for bad in ["", "{", "null", "[]", "42", "\"did\"", "{\"did\":}"] {
            assert!(IdentityPersist::from_json(bad).is_err(), "accepted {bad:?}");
        }
    }

    #[test]
    fn rsil_p5_missing_or_mistyped_fields_are_errors() {
        let good = IdentityPersist::new("did:powrush:abc").to_json().unwrap();
        let v: serde_json::Value = serde_json::from_str(&good).unwrap();
        for field in ["did", "kind", "warrant", "lethal_count", "repair_ratio"] {
            let mut w = v.clone();
            w.as_object_mut().unwrap().remove(field);
            assert!(IdentityPersist::from_json(&w.to_string()).is_err(), "missing {field} accepted");
        }
        let mut w = v.clone();
        w["lethal_count"] = serde_json::json!(-1);
        assert!(IdentityPersist::from_json(&w.to_string()).is_err(), "negative lethal_count accepted");
        let mut w = v.clone();
        w["lethal_count"] = serde_json::json!(u64::from(u32::MAX) + 1);
        assert!(IdentityPersist::from_json(&w.to_string()).is_err(), "u32 overflow accepted");
        let mut w = v.clone();
        w["kind"] = serde_json::json!("NotAKind");
        assert!(IdentityPersist::from_json(&w.to_string()).is_err(), "unknown kind accepted");
        let mut w = v;
        w["did"] = serde_json::json!(7);
        assert!(IdentityPersist::from_json(&w.to_string()).is_err(), "numeric did accepted");
    }

    #[test]
    fn rsil_p6_unknown_extra_fields_are_ignored() {
        let good = IdentityPersist::new("did:powrush:abc").to_json().unwrap();
        let mut v: serde_json::Value = serde_json::from_str(&good).unwrap();
        v["future_field"] = serde_json::json!(1);
        let q = IdentityPersist::from_json(&v.to_string()).unwrap();
        assert_eq!(q, IdentityPersist::new("did:powrush:abc"));
    }

    #[test]
    fn rsil_p7_apply_to_session_is_idempotent_and_keeps_the_hex() {
        let mut p = IdentityPersist::new("did:powrush:abc");
        p.charter_id = Some("iec-1".into());
        p.kind = CharterKind::House;
        p.warrant.i = 9.0;
        let mut session = SpaceSession { hex: HexFlag::War, ..SpaceSession::default() };
        p.apply_to_session(&mut session);
        let after_once = session.clone();
        p.apply_to_session(&mut session); // reconnect replays the load
        assert_eq!(session, after_once);
        assert_eq!(session.hex, HexFlag::War, "hex stays with the world");
        assert_eq!(session.charter_id.as_deref(), Some("iec-1"));
        assert_eq!(session.kind, CharterKind::House);
        assert_eq!(session.warrant, p.warrant);
    }

    #[test]
    fn rsil_p8_fresh_identity_resets_a_loaded_session() {
        let mut loaded = IdentityPersist::new("did:powrush:old");
        loaded.charter_id = Some("iec-1".into());
        loaded.kind = CharterKind::CoOp;
        loaded.warrant.x = 5.0;
        let mut session = SpaceSession { hex: HexFlag::Frontier, ..SpaceSession::default() };
        loaded.apply_to_session(&mut session);
        IdentityPersist::new("did:powrush:new").apply_to_session(&mut session);
        assert_eq!(session.charter_id, None);
        assert_eq!(session.kind, CharterKind::PatchworkFirm);
        assert_eq!(session.warrant, WarrantWeight::default());
        assert_eq!(session.hex, HexFlag::Frontier);
    }

    #[test]
    fn rsil_p9_bridge_export_has_exactly_the_listed_fields() {
        let p = IdentityPersist::new("did:powrush:abc");
        for hex in [HexFlag::Peace, HexFlag::Frontier, HexFlag::War, HexFlag::ContestableCharter] {
            let export = p.bridge_export(hex);
            let mut keys: Vec<&str> = export.as_object().unwrap().keys().map(|k| k.as_str()).collect();
            keys.sort_unstable();
            assert_eq!(
                keys,
                ["band", "charter_id", "did", "kind", "lethal_count", "repair_ratio", "warrant_live"]
            );
            assert!(export.get("warrant").is_none(), "raw accumulators never leave");
        }
    }

    #[test]
    fn rsil_p10_bridge_export_does_not_change_the_persist() {
        let mut p = IdentityPersist::new("did:powrush:abc");
        p.warrant.h = 12.0;
        let before = p.clone();
        let a = p.bridge_export(HexFlag::Frontier);
        let b = p.bridge_export(HexFlag::Frontier);
        assert_eq!(a, b);
        assert_eq!(p, before);
    }
}
