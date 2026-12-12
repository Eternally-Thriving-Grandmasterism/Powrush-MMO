//! U — divergent shard save-slots (v23.2.43)
//!
//! Two hex files can diverge: thrive vs poor. Local only.
//! Contact: info@Rathor.ai

use serde::{Deserialize, Serialize};

use crate::shard_climate::ShardClimate;
use crate::shard_standing::ShardStanding;
use crate::week_audit::WeekAudit;

/// Named local shard slot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShardSlot {
    pub slot_id: String,
    pub display_name: String,
    pub climate: ShardClimate,
    pub standing: ShardStanding,
    pub week: WeekAudit,
}

impl ShardSlot {
    pub fn thrive(slot_id: &str) -> Self {
        let mut climate = ShardClimate {
            hex_id: slot_id.into(),
            harmony: 0.82,
            stress: 0.08,
            regen: 0.18,
            ..Default::default()
        };
        climate.hex_id = slot_id.into();
        let mut standing = ShardStanding {
            hex_id: slot_id.into(),
            peace: 0.85,
            harmony: 0.82,
            consumption: 0.10,
            steward: 0.70,
            ..Default::default()
        };
        standing.hex_id = slot_id.into();
        let mut week = WeekAudit::default();
        week.sync_from_climate(climate.tons_moved, climate.restored_count);
        Self {
            slot_id: slot_id.into(),
            display_name: "thrive".into(),
            climate,
            standing,
            week,
        }
    }

    pub fn poor(slot_id: &str) -> Self {
        let mut climate = ShardClimate {
            hex_id: slot_id.into(),
            harmony: 0.28,
            stress: 0.72,
            regen: 0.03,
            ..Default::default()
        };
        climate.hex_id = slot_id.into();
        let mut standing = ShardStanding {
            hex_id: slot_id.into(),
            peace: 0.32,
            harmony: 0.28,
            consumption: 0.68,
            steward: 0.22,
            ..Default::default()
        };
        standing.hex_id = slot_id.into();
        let mut week = WeekAudit::default();
        week.sync_from_climate(climate.tons_moved, climate.restored_count);
        Self {
            slot_id: slot_id.into(),
            display_name: "poor".into(),
            climate,
            standing,
            week,
        }
    }

    pub fn path_climate(&self) -> String {
        format!("data/shards/{}/powrush_shard_climate.json", self.slot_id)
    }

    pub fn path_standing(&self) -> String {
        format!("data/shards/{}/powrush_shard_standing.json", self.slot_id)
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(raw: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(raw)
    }
}

/// Two divergent local worlds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShardBank {
    pub active: String,
    pub thrive: ShardSlot,
    pub poor: ShardSlot,
}

impl Default for ShardBank {
    fn default() -> Self {
        Self {
            active: "thrive".into(),
            thrive: ShardSlot::thrive("hex-thrive"),
            poor: ShardSlot::poor("hex-poor"),
        }
    }
}

impl ShardBank {
    pub fn active_slot(&self) -> &ShardSlot {
        if self.active == "poor" {
            &self.poor
        } else {
            &self.thrive
        }
    }

    pub fn select(&mut self, which: &str) {
        if which == "poor" || which == "thrive" {
            self.active = which.into();
        }
    }

    pub fn diverge_line(&self) -> String {
        format!(
            "shards · thrive stress {:.2} · poor stress {:.2}",
            self.thrive.climate.stress, self.poor.climate.stress
        )
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(raw: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(raw)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_slots_diverge() {
        let bank = ShardBank::default();
        assert!(bank.thrive.climate.harmony > bank.poor.climate.harmony);
        assert!(bank.poor.climate.stress > bank.thrive.climate.stress);
        assert_ne!(bank.thrive.path_climate(), bank.poor.path_climate());
    }

    #[test]
    fn select_poor_then_thrive() {
        let mut bank = ShardBank::default();
        bank.select("poor");
        assert_eq!(bank.active_slot().display_name, "poor");
        bank.select("thrive");
        assert_eq!(bank.active_slot().display_name, "thrive");
    }

    #[test]
    fn json_roundtrip() {
        let bank = ShardBank::default();
        let loaded = ShardBank::from_json(&bank.to_json().unwrap()).unwrap();
        assert_eq!(loaded.thrive.slot_id, "hex-thrive");
        assert_eq!(loaded.poor.slot_id, "hex-poor");
    }

    // SHARD-SLOTS-TESTS-1: round-trip, boundary and edge-case cover. Tests only;
    // the thrive/poor numbers are compared to each other, never changed.

    use crate::shard_climate::SHARD_CLIMATE_V;
    use crate::shard_standing::SHARD_STANDING_V;
    use crate::week_audit::WEEK_AUDIT_V;

    fn check_slot_shape(slot: &ShardSlot, id: &str, name: &str) {
        assert_eq!(slot.slot_id, id);
        assert_eq!(slot.display_name, name);
        assert_eq!(slot.climate.hex_id, id, "climate hex follows the slot id");
        assert_eq!(slot.standing.hex_id, id, "standing hex follows the slot id");
        assert_eq!(slot.climate.v, SHARD_CLIMATE_V);
        assert_eq!(slot.standing.v, SHARD_STANDING_V);
        assert_eq!(slot.week.v, WEEK_AUDIT_V);
        assert_eq!(slot.week.tons_moved, slot.climate.tons_moved, "week synced from climate");
        assert_eq!(slot.week.restored_count, slot.climate.restored_count);
        assert_eq!(slot.week.updated_at, 1, "one sync from a fresh week");
        assert_eq!(slot.climate.seed_u64, None);
        assert_eq!(slot.climate.gen_epoch, None);
    }

    #[test]
    fn sst1_constructors_bind_ids_stamps_and_week() {
        check_slot_shape(&ShardSlot::thrive("hex-a"), "hex-a", "thrive");
        check_slot_shape(&ShardSlot::poor("hex-b"), "hex-b", "poor");
        check_slot_shape(&ShardSlot::thrive(""), "", "thrive");
        check_slot_shape(&ShardSlot::poor("hex é \"q\""), "hex é \"q\"", "poor");
    }

    #[test]
    fn sst2_constructors_are_deterministic() {
        assert_eq!(ShardSlot::thrive("x"), ShardSlot::thrive("x"));
        assert_eq!(ShardSlot::poor("x"), ShardSlot::poor("x"));
        assert_ne!(ShardSlot::thrive("x"), ShardSlot::poor("x"));
        assert_eq!(ShardBank::default(), ShardBank::default());
    }

    #[test]
    fn sst3_thrive_and_poor_diverge_on_every_axis() {
        let (t, p) = (ShardSlot::thrive("t"), ShardSlot::poor("p"));
        assert!(t.climate.harmony > p.climate.harmony);
        assert!(t.climate.stress < p.climate.stress);
        assert!(t.climate.regen > p.climate.regen);
        assert!(t.standing.peace > p.standing.peace);
        assert!(t.standing.harmony > p.standing.harmony);
        assert!(t.standing.consumption < p.standing.consumption);
        assert!(t.standing.steward > p.standing.steward);
        // Standing harmony mirrors climate harmony in both slots.
        assert_eq!(t.standing.harmony, t.climate.harmony);
        assert_eq!(p.standing.harmony, p.climate.harmony);
        for v in [
            t.climate.harmony, t.climate.stress, t.climate.regen,
            p.climate.harmony, p.climate.stress, p.climate.regen,
            t.standing.peace, t.standing.consumption, t.standing.steward,
            p.standing.peace, p.standing.consumption, p.standing.steward,
        ] {
            assert!((0.0..=1.0).contains(&v), "{v} outside 0..1");
        }
    }

    #[test]
    fn sst4_default_bank() {
        let bank = ShardBank::default();
        assert_eq!(bank.active, "thrive");
        assert_eq!(bank.active_slot(), &bank.thrive);
        check_slot_shape(&bank.thrive, "hex-thrive", "thrive");
        check_slot_shape(&bank.poor, "hex-poor", "poor");
    }

    #[test]
    fn sst5_select_accepts_only_the_two_exact_names() {
        let mut bank = ShardBank::default();
        bank.select("poor");
        for ignored in ["", "Poor", "THRIVE", " thrive", "thrive ", "hex-thrive", "rich"] {
            bank.select(ignored);
            assert_eq!(bank.active, "poor", "select({ignored:?}) changed active");
        }
        bank.select("poor");
        assert_eq!(bank.active, "poor", "selecting the active slot again is a no-op");
        assert_eq!(bank.active_slot(), &bank.poor);
        bank.select("thrive");
        assert_eq!(bank.active_slot(), &bank.thrive);
    }

    #[test]
    fn sst6_select_only_changes_active() {
        let mut bank = ShardBank::default();
        let before = bank.clone();
        bank.select("poor");
        assert_eq!(bank.thrive, before.thrive);
        assert_eq!(bank.poor, before.poor);
        bank.select("thrive");
        assert_eq!(bank, before);
    }

    #[test]
    fn sst7_unknown_active_reads_as_thrive() {
        for active in ["", "Poor", "garbage"] {
            let bank = ShardBank { active: active.into(), ..ShardBank::default() };
            assert_eq!(bank.active_slot(), &bank.thrive, "active {active:?}");
        }
        let mut bank = ShardBank { active: "garbage".into(), ..ShardBank::default() };
        bank.select("thrive");
        assert_eq!(bank.active, "thrive", "select repairs an unknown active name");
    }

    #[test]
    fn sst8_paths_follow_the_slot_id() {
        let slot = ShardSlot::thrive("hex-7");
        assert_eq!(slot.path_climate(), "data/shards/hex-7/powrush_shard_climate.json");
        assert_eq!(slot.path_standing(), "data/shards/hex-7/powrush_shard_standing.json");
        assert_ne!(slot.path_climate(), slot.path_standing());
        // Same id, same paths, whichever constructor made it.
        let poor = ShardSlot::poor("hex-7");
        assert_eq!(poor.path_climate(), slot.path_climate());
        assert_eq!(poor.path_standing(), slot.path_standing());
        let bank = ShardBank::default();
        assert_ne!(bank.thrive.path_standing(), bank.poor.path_standing());
    }

    #[test]
    fn sst9_slot_json_round_trip_is_lossless_and_stable() {
        for slot in [
            ShardSlot::thrive("hex-thrive"),
            ShardSlot::poor("hex-poor"),
            ShardSlot::thrive("hex é \"q\" \\ /"),
        ] {
            let once = slot.to_json().unwrap();
            let back = ShardSlot::from_json(&once).unwrap();
            assert_eq!(back, slot);
            assert_eq!(back.to_json().unwrap(), once, "second save writes the same bytes");
        }
    }

    #[test]
    fn sst10_bank_json_round_trip_is_lossless_and_stable() {
        let mut bank = ShardBank::default();
        bank.select("poor");
        bank.thrive.climate.seed_u64 = Some(u64::MAX);
        bank.thrive.climate.gen_epoch = Some(0);
        bank.poor.standing.tariff_paid = 3;
        bank.poor.standing.declared_lethal = true;
        let once = bank.to_json().unwrap();
        let back = ShardBank::from_json(&once).unwrap();
        assert_eq!(back, bank);
        assert_eq!(back.active_slot(), &back.poor);
        assert_eq!(back.to_json().unwrap(), once);
    }

    #[test]
    fn sst11_optional_seed_fields_are_left_out_when_none() {
        let json = ShardSlot::thrive("x").to_json().unwrap();
        assert!(!json.contains("seed_u64"));
        assert!(!json.contains("gen_epoch"));
        let mut slot = ShardSlot::thrive("x");
        slot.climate.seed_u64 = Some(7);
        let json = slot.to_json().unwrap();
        assert!(json.contains("\"seed_u64\": 7"));
        assert!(!json.contains("gen_epoch"));
    }

    #[test]
    fn sst12_malformed_json_is_an_error_not_a_panic() {
        for bad in ["", "{", "null", "[]", "{}", "\"thrive\""] {
            assert!(ShardBank::from_json(bad).is_err(), "bank accepted {bad:?}");
            assert!(ShardSlot::from_json(bad).is_err(), "slot accepted {bad:?}");
        }
        let bank = serde_json::to_value(ShardBank::default()).unwrap();
        for field in ["active", "thrive", "poor"] {
            let mut v = bank.clone();
            v.as_object_mut().unwrap().remove(field);
            assert!(ShardBank::from_json(&v.to_string()).is_err(), "missing {field}");
        }
        let slot = serde_json::to_value(ShardSlot::thrive("x")).unwrap();
        for field in ["slot_id", "display_name", "climate", "standing", "week"] {
            let mut v = slot.clone();
            v.as_object_mut().unwrap().remove(field);
            assert!(ShardSlot::from_json(&v.to_string()).is_err(), "missing {field}");
        }
        let mut v = slot.clone();
        v["climate"]["stress"] = serde_json::json!("high");
        assert!(ShardSlot::from_json(&v.to_string()).is_err(), "string stress");
        let mut v = slot.clone();
        v["climate"]["stress"] = serde_json::Value::Null;
        assert!(ShardSlot::from_json(&v.to_string()).is_err(), "null stress");
        let mut v = slot;
        v["week"]["tons_moved"] = serde_json::json!(-1);
        assert!(ShardSlot::from_json(&v.to_string()).is_err(), "negative tons");
        let mut v = bank;
        v["active"] = serde_json::json!(1);
        assert!(ShardBank::from_json(&v.to_string()).is_err(), "numeric active");
    }

    #[test]
    fn sst13_unknown_extra_fields_are_ignored() {
        let mut v = serde_json::to_value(ShardBank::default()).unwrap();
        v["future"] = serde_json::json!(true);
        v["thrive"]["future"] = serde_json::json!(1);
        let back = ShardBank::from_json(&v.to_string()).unwrap();
        assert_eq!(back, ShardBank::default());
    }

    #[test]
    fn sst14_diverge_line_formats_two_decimals() {
        let mut bank = ShardBank::default();
        bank.thrive.climate.stress = 0.5;
        bank.poor.climate.stress = 1.0;
        assert_eq!(bank.diverge_line(), "shards · thrive stress 0.50 · poor stress 1.00");
        bank.thrive.climate.stress = 0.0;
        bank.poor.climate.stress = 0.25;
        assert_eq!(bank.diverge_line(), "shards · thrive stress 0.00 · poor stress 0.25");
        let d = ShardBank::default();
        assert_eq!(
            d.diverge_line(),
            format!(
                "shards · thrive stress {:.2} · poor stress {:.2}",
                d.thrive.climate.stress, d.poor.climate.stress
            )
        );
        // The line does not depend on which slot is active.
        let mut p = ShardBank::default();
        p.select("poor");
        assert_eq!(p.diverge_line(), d.diverge_line());
    }
}
