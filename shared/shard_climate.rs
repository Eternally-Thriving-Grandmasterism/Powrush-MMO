//! Phase Q — solo shard climate ledger (v23.2.36)
//!
//! One hex remembers thriving vs tired. Same verbs as the lived hour.
//! Visible face stays well speech (Idle / Glowing / Tended / Resting / Stressed).
//! Persist: data/powrush_shard_climate.json
//! Method D stub: optional `seed_u64` / `gen_epoch` (serde default) — GenShare
//! A JSONL (`data/powrush_genshare.jsonl`) remains the primary offline recipe.
//! Contact: info@Rathor.ai

use serde::{Deserialize, Serialize};

/// SAVE-VERSION-6. Stamp this build writes as `"v"`. No `"v"` on disk is v0 (tag-era file).
pub const SHARD_CLIMATE_V: u16 = 1;

/// Native one-hex climate. Ra-Thor may read; it does not write.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShardClimate {
    /// SAVE-VERSION-6. Absent reads as 0 (v0); `from_json` migrates it to `SHARD_CLIMATE_V`.
    #[serde(default)] pub v: u16,
    pub hex_id: String,
    /// 0..1 thriving signal
    pub harmony: f32,
    /// 0..1 tired signal
    pub stress: f32,
    /// Passive recovery rate (not a second HUD)
    pub regen: f32,
    /// Repair-rights pool. Never loot.
    pub reserve_pool: u32,
    pub restored_count: u32,
    /// Tons only after LaneCrate has run
    pub tons_moved: u32,
    pub updated_at: u64,
    /// Method D (optional): GenShare seed piggyback. Prefer A JSONL as primary.
    /// Absent on load → None / 0 via serde default. Soft — climate schema stays hairy-safe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed_u64: Option<u64>,
    /// Method D (optional): climate epoch for GenShare match. Prefer A JSONL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gen_epoch: Option<u64>,
}

impl Default for ShardClimate {
    fn default() -> Self {
        Self {
            v: SHARD_CLIMATE_V,
            hex_id: "local-hex".into(),
            harmony: 0.55,
            stress: 0.15,
            regen: 0.08,
            reserve_pool: 0,
            restored_count: 0,
            tons_moved: 0,
            updated_at: 0,
            seed_u64: None,
            gen_epoch: None,
        }
    }
}

impl ShardClimate {
    pub fn clamp_fields(&mut self) {
        self.harmony = self.harmony.clamp(0.0, 1.0);
        self.stress = self.stress.clamp(0.0, 1.0);
        self.regen = self.regen.clamp(0.0, 1.0);
    }

    fn touch(&mut self) {
        self.updated_at = self.updated_at.saturating_add(1);
        self.clamp_fields();
    }

    /// Hold-E care tend: stress ↓ harmony ↑ regen ↑
    pub fn on_care_tend(&mut self) {
        self.stress = (self.stress - 0.08).clamp(0.0, 1.0);
        self.harmony = (self.harmony + 0.06).clamp(0.0, 1.0);
        self.regen = (self.regen + 0.03).clamp(0.0, 1.0);
        self.touch();
    }

    /// Tend at a room's own node (the Threshold pipe). The care-tend feel plus
    /// the restored↑ the shard's `tend` op already records for the week, so the
    /// room keeps ink a House bill can read. Not a take: no tons, no satchel,
    /// no pool.
    pub fn on_room_tend(&mut self) {
        self.restored_count = self.restored_count.saturating_add(1);
        self.on_care_tend();
    }

    /// Tap E on Glowing: satchel already filled; stress ↑ small
    pub fn on_glowing_take(&mut self) {
        self.stress = (self.stress + 0.06).clamp(0.0, 1.0);
        self.harmony = (self.harmony - 0.02).clamp(0.0, 1.0);
        self.touch();
    }

    /// Take attempted on Resting/Stressed: no-take + extra stress
    pub fn on_tired_refuse(&mut self) {
        self.stress = (self.stress + 0.10).clamp(0.0, 1.0);
        self.harmony = (self.harmony - 0.04).clamp(0.0, 1.0);
        self.touch();
    }

    /// R 1 flow: stress ↓; Resting leans Glowing (node side elsewhere)
    pub fn on_flow(&mut self) {
        self.stress = (self.stress - 0.12).clamp(0.0, 1.0);
        self.harmony = (self.harmony + 0.05).clamp(0.0, 1.0);
        self.regen = (self.regen + 0.02).clamp(0.0, 1.0);
        self.touch();
    }

    /// R 2 reserve: reserve_pool ↑; well may cool one tick
    pub fn on_reserve(&mut self) {
        self.reserve_pool = self.reserve_pool.saturating_add(1);
        self.stress = (self.stress - 0.03).clamp(0.0, 1.0);
        self.touch();
    }

    /// MendSpool: restored_count ↑ toward Tended
    pub fn on_mend(&mut self) {
        self.restored_count = self.restored_count.saturating_add(1);
        self.harmony = (self.harmony + 0.04).clamp(0.0, 1.0);
        self.stress = (self.stress - 0.05).clamp(0.0, 1.0);
        self.touch();
    }

    /// LaneCrate: tons_moved ↑
    pub fn on_lane(&mut self) {
        self.tons_moved = self.tons_moved.saturating_add(1);
        self.touch();
    }

    /// Haul leg: one refined crate delivered to a dest hex. Distinct from civic `on_lane`.
    pub fn on_haul(&mut self) {
        self.tons_moved = self.tons_moved.saturating_add(1);
        self.touch();
    }

    /// DeclaredLethal blood tariff: prefer reserve_pool, else restored_count debt.
    /// Returns units paid. Week score stays tons + restored (not kills).
    pub fn on_lethal_declare(&mut self) -> u32 {
        self.stress = (self.stress + 0.14).clamp(0.0, 1.0);
        self.harmony = (self.harmony - 0.16).clamp(0.0, 1.0);
        let paid = if self.reserve_pool > 0 {
            self.reserve_pool = self.reserve_pool.saturating_sub(1);
            1
        } else if self.restored_count > 0 {
            self.restored_count = self.restored_count.saturating_sub(1);
            1
        } else {
            0
        };
        self.touch();
        paid
    }

    /// Optional slab — not a second HUD.
    pub fn slab_line(&self) -> Option<&'static str> {
        if self.stress >= 0.55 {
            Some("the well is tired")
        } else if self.harmony >= 0.60 && self.stress <= 0.30 {
            Some("the yard is circulating")
        } else {
            None
        }
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    /// SAVE-VERSION-6. Wire bytes stay as before the stamp: this is `to_json` without `"v"` (the loopback share payload).
    pub fn to_wire_json(&self) -> Result<String, serde_json::Error> {
        Ok(serde_json::to_string_pretty(self)?.replacen(&format!("  \"v\": {},\n", self.v), "", 1))
    }

    pub fn from_json(raw: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str::<Self>(raw)?.migrate()
    }

    /// SAVE-VERSION-6. v0 → v1 is stamp-only: v1 is the v0 fields plus `v`. A newer stamp is refused.
    pub(crate) fn migrate(mut self) -> Result<Self, serde_json::Error> {
        match self.v {
            0 => self.v = 1,
            SHARD_CLIMATE_V => {}
            _ => return Err(serde::de::Error::custom("shard climate stamp is newer than this build")),
        }
        Ok(self)
    }

    /// SAVE-VERSION-6. True when `raw` carries a stamp newer than this build. Do not write over it.
    pub fn stamp_is_newer(raw: &str) -> bool {
        serde_json::from_str::<serde_json::Value>(raw).ok().and_then(|j| j.get("v")?.as_u64()).is_some_and(|v| v > u64::from(SHARD_CLIMATE_V))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn optional_genshare_fields_default_on_legacy_json() {
        let raw = r#"{"hex_id":"local-hex","harmony":0.55,"stress":0.15,"regen":0.08,"reserve_pool":0,"restored_count":0,"tons_moved":0,"updated_at":1}"#;
        let c = ShardClimate::from_json(raw).unwrap();
        assert!(c.seed_u64.is_none());
        assert!(c.gen_epoch.is_none());
        assert_eq!(c.hex_id, "local-hex");
    }

    #[test]
    fn tend_save_load_keeps_stress() {
        let mut c = ShardClimate::default();
        let before = c.stress;
        c.on_care_tend();
        assert!(c.stress < before);
        let stress = c.stress;
        let raw = c.to_json().unwrap();
        let loaded = ShardClimate::from_json(&raw).unwrap();
        assert!((loaded.stress - stress).abs() < 1e-6);
        assert_eq!(loaded.hex_id, "local-hex");
    }

    /// The second well must leave ink, or a House bill can never see it.
    #[test]
    fn room_tend_restores_without_taking() {
        let mut c = ShardClimate::default();
        let before = c.clone();

        c.on_room_tend();

        assert_eq!(c.restored_count, 1, "a tend leaves restored ink");
        assert_eq!(c.tons_moved, before.tons_moved, "a tend is not a haul");
        assert_eq!(c.reserve_pool, before.reserve_pool, "no pool moved");
        assert!(c.stress < before.stress, "it still feels like a care tend");
        assert!(c.harmony > before.harmony);
    }

    #[test]
    fn glowing_take_raises_stress() {
        let mut c = ShardClimate::default();
        let before = c.stress;
        c.on_glowing_take();
        assert!(c.stress > before);
    }

    #[test]
    fn tired_refuse_extra_stress() {
        let mut c = ShardClimate {
            stress: 0.4,
            ..Default::default()
        };
        c.on_tired_refuse();
        assert!(c.stress >= 0.5);
    }

    #[test]
    fn flow_lowers_stress() {
        let mut c = ShardClimate {
            stress: 0.7,
            ..Default::default()
        };
        c.on_flow();
        assert!(c.stress < 0.7);
    }

    #[test]
    fn reserve_raises_pool() {
        let mut c = ShardClimate::default();
        c.on_reserve();
        assert_eq!(c.reserve_pool, 1);
        c.on_reserve();
        assert_eq!(c.reserve_pool, 2);
    }

    #[test]
    fn mend_and_lane() {
        let mut c = ShardClimate::default();
        c.on_mend();
        c.on_lane();
        assert_eq!(c.restored_count, 1);
        assert_eq!(c.tons_moved, 1);
    }

    #[test]
    fn lethal_raises_stress_and_spends_reserve() {
        let mut c = ShardClimate {
            reserve_pool: 2,
            stress: 0.2,
            harmony: 0.7,
            ..Default::default()
        };
        assert_eq!(c.on_lethal_declare(), 1);
        assert_eq!(c.reserve_pool, 1);
        assert!(c.stress > 0.2);
        assert!(c.harmony < 0.7);
    }

    #[test]
    fn slab_lines_are_one_sentence() {
        let tired = ShardClimate {
            stress: 0.7,
            ..Default::default()
        };
        assert_eq!(tired.slab_line(), Some("the well is tired"));
        let good = ShardClimate {
            harmony: 0.7,
            stress: 0.1,
            ..Default::default()
        };
        assert_eq!(good.slab_line(), Some("the yard is circulating"));
    }

    /// HL1 — a haul delivery moves one ton and nothing else: no restored, pool, harmony or stress.
    #[test]
    fn hl1_on_haul_moves_one_ton_only() {
        let mut c = ShardClimate::default();
        let before = c.clone();
        c.on_haul();
        assert_eq!(c, ShardClimate { tons_moved: 1, updated_at: 1, ..before.clone() });
        let mut lane = before;
        lane.on_lane();
        assert_eq!(lane, c);
        c.tons_moved = u32::MAX;
        c.on_haul();
        assert_eq!((c.tons_moved, c.updated_at), (u32::MAX, 2));
    }

    // SHARD-CLIMATE-EDGE-TESTS-1: exact verb steps, clamps and counters, the lethal
    // tariff order, slab edges and the save stamp. Tests only.

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    /// (harmony, stress, regen, reserve_pool, restored_count, tons_moved)
    type Shape = (f32, f32, f32, u32, u32, u32);

    fn shape(c: &ShardClimate) -> Shape {
        (
            c.harmony,
            c.stress,
            c.regen,
            c.reserve_pool,
            c.restored_count,
            c.tons_moved,
        )
    }

    fn assert_shape(c: &ShardClimate, want: Shape, what: &str) {
        let got = shape(c);
        assert!(
            near(got.0, want.0) && near(got.1, want.1) && near(got.2, want.2),
            "{what}: got {got:?} want {want:?}"
        );
        assert_eq!((got.3, got.4, got.5), (want.3, want.4, want.5), "{what}");
    }

    /// SC1: each verb's exact step from the default, touching nothing else.
    #[test]
    fn sc1_each_verb_takes_its_exact_step_from_default() {
        type Verb = fn(&mut ShardClimate);
        let table: [(&str, Verb, Shape); 9] = [
            ("care", |c| c.on_care_tend(), (0.61, 0.07, 0.11, 0, 0, 0)),
            ("room", |c| c.on_room_tend(), (0.61, 0.07, 0.11, 0, 1, 0)),
            ("take", |c| c.on_glowing_take(), (0.53, 0.21, 0.08, 0, 0, 0)),
            (
                "refuse",
                |c| c.on_tired_refuse(),
                (0.51, 0.25, 0.08, 0, 0, 0),
            ),
            ("flow", |c| c.on_flow(), (0.60, 0.03, 0.10, 0, 0, 0)),
            ("reserve", |c| c.on_reserve(), (0.55, 0.12, 0.08, 1, 0, 0)),
            ("mend", |c| c.on_mend(), (0.59, 0.10, 0.08, 0, 1, 0)),
            ("lane", |c| c.on_lane(), (0.55, 0.15, 0.08, 0, 0, 1)),
            ("haul", |c| c.on_haul(), (0.55, 0.15, 0.08, 0, 0, 1)),
        ];
        for (name, verb, want) in table {
            let mut c = ShardClimate {
                seed_u64: Some(7),
                gen_epoch: Some(9),
                ..Default::default()
            };
            verb(&mut c);
            assert_shape(&c, want, name);
            assert_eq!(c.updated_at, 1, "{name}");
            assert_eq!(
                (c.v, c.hex_id.as_str(), c.seed_u64, c.gen_epoch),
                (SHARD_CLIMATE_V, "local-hex", Some(7), Some(9)),
                "{name}"
            );
            verb(&mut c);
            assert_eq!(c.updated_at, 2, "{name}");
        }
        // Room tend is exactly a care tend plus one restored.
        let mut room = ShardClimate::default();
        room.on_room_tend();
        let mut care = ShardClimate::default();
        care.on_care_tend();
        care.restored_count = 1;
        assert_eq!(room, care);
    }

    /// SC2: every float stays in 0..=1 under repeats; counters and the clock saturate.
    #[test]
    fn sc2_clamps_hold_and_counters_saturate() {
        type Verb = fn(&mut ShardClimate);
        let verbs: [Verb; 9] = [
            |c| c.on_care_tend(),
            |c| c.on_room_tend(),
            |c| c.on_glowing_take(),
            |c| c.on_tired_refuse(),
            |c| c.on_flow(),
            |c| c.on_reserve(),
            |c| c.on_mend(),
            |c| c.on_lane(),
            |c| {
                c.on_lethal_declare();
            },
        ];
        for start in [0.0f32, 0.5, 1.0] {
            for verb in verbs {
                let mut c = ShardClimate {
                    harmony: start,
                    stress: start,
                    regen: start,
                    ..Default::default()
                };
                for _ in 0..200 {
                    verb(&mut c);
                    for x in [c.harmony, c.stress, c.regen] {
                        assert!((0.0..=1.0).contains(&x), "start {start}: {x}");
                    }
                }
            }
        }
        // End saturation.
        let mut c = ShardClimate::default();
        for _ in 0..50 {
            c.on_care_tend();
        }
        assert_eq!((c.harmony, c.stress, c.regen), (1.0, 0.0, 1.0));
        for _ in 0..50 {
            c.on_tired_refuse();
        }
        assert_eq!((c.harmony, c.stress), (0.0, 1.0));
        // Counters saturate at u32::MAX; the clock at u64::MAX.
        let mut c = ShardClimate {
            reserve_pool: u32::MAX,
            restored_count: u32::MAX,
            tons_moved: u32::MAX,
            updated_at: u64::MAX,
            ..Default::default()
        };
        c.on_reserve();
        c.on_mend();
        c.on_room_tend();
        c.on_lane();
        c.on_haul();
        assert_eq!(
            (c.reserve_pool, c.restored_count, c.tons_moved, c.updated_at),
            (u32::MAX, u32::MAX, u32::MAX, u64::MAX)
        );
        // clamp_fields: floats only.
        let mut c = ShardClimate {
            harmony: -1.0,
            stress: 2.0,
            regen: 5.0,
            reserve_pool: 3,
            restored_count: 4,
            tons_moved: 5,
            updated_at: 6,
            seed_u64: Some(1),
            gen_epoch: Some(2),
            ..Default::default()
        };
        c.clamp_fields();
        assert_eq!((c.harmony, c.stress, c.regen), (0.0, 1.0, 1.0));
        assert_eq!(
            (c.reserve_pool, c.restored_count, c.tons_moved, c.updated_at),
            (3, 4, 5, 6)
        );
        assert_eq!((c.seed_u64, c.gen_epoch), (Some(1), Some(2)));
        // A verb that does not move regen still clamps it on touch.
        let mut c = ShardClimate {
            regen: 3.0,
            ..Default::default()
        };
        c.on_lane();
        assert_eq!(c.regen, 1.0);
    }

    /// SC3: the lethal tariff spends reserve first, then restored, else pays nothing.
    #[test]
    fn sc3_lethal_tariff_order_and_effects() {
        let mut c = ShardClimate {
            reserve_pool: 2,
            restored_count: 3,
            ..Default::default()
        };
        assert_eq!(c.on_lethal_declare(), 1);
        assert_shape(&c, (0.39, 0.29, 0.08, 1, 3, 0), "reserve first");
        assert_eq!(c.updated_at, 1);
        let mut c = ShardClimate {
            reserve_pool: 0,
            restored_count: 2,
            ..Default::default()
        };
        assert_eq!(c.on_lethal_declare(), 1);
        assert_eq!((c.reserve_pool, c.restored_count), (0, 1));
        let mut c = ShardClimate {
            reserve_pool: 1,
            restored_count: 0,
            ..Default::default()
        };
        assert_eq!(c.on_lethal_declare(), 1);
        assert_eq!((c.reserve_pool, c.restored_count), (0, 0));
        // Nothing to pay: returns 0 but still costs climate and ticks.
        let mut c = ShardClimate::default();
        assert_eq!(c.on_lethal_declare(), 0);
        assert_shape(&c, (0.39, 0.29, 0.08, 0, 0, 0), "nothing to pay");
        assert_eq!(c.updated_at, 1);
        // Drains one unit per declare: pool 1 + restored 1 pays twice, then 0.
        let mut c = ShardClimate {
            reserve_pool: 1,
            restored_count: 1,
            tons_moved: 4,
            ..Default::default()
        };
        let paid: Vec<u32> = (0..3).map(|_| c.on_lethal_declare()).collect();
        assert_eq!(paid, vec![1, 1, 0]);
        assert_eq!((c.reserve_pool, c.restored_count, c.tons_moved), (0, 0, 4));
        assert_eq!(c.updated_at, 3);
    }

    /// SC4: slab line inclusive edges, checked with the neighbouring f32 values.
    #[test]
    fn sc4_slab_line_edges() {
        let up = |x: f32| f32::from_bits(x.to_bits() + 1);
        let down = |x: f32| f32::from_bits(x.to_bits() - 1);
        let at = |harmony: f32, stress: f32| {
            ShardClimate {
                harmony,
                stress,
                ..Default::default()
            }
            .slab_line()
        };
        const TIRED: Option<&str> = Some("the well is tired");
        const CIRC: Option<&str> = Some("the yard is circulating");
        assert_eq!(ShardClimate::default().slab_line(), None);
        assert_eq!(at(0.0, 0.55), TIRED);
        assert_eq!(at(1.0, 0.55), TIRED);
        assert_eq!(at(0.0, 1.0), TIRED);
        assert_eq!(at(0.0, down(0.55)), None);
        assert_eq!(at(0.60, 0.30), CIRC);
        assert_eq!(at(1.0, 0.0), CIRC);
        assert_eq!(at(down(0.60), 0.30), None);
        assert_eq!(at(0.60, up(0.30)), None);
        assert_eq!(at(1.0, down(0.55)), None);
        for line in [TIRED, CIRC].into_iter().flatten() {
            assert!(!line.contains('\n') && !line.is_empty());
        }
    }

    /// SC5: save / wire shape, migration, refusal, required and optional keys.
    #[test]
    fn sc5_save_and_wire_shape_and_migration() {
        let c = ShardClimate {
            harmony: 0.25,
            stress: 0.75,
            regen: 0.5,
            reserve_pool: 3,
            restored_count: 4,
            tons_moved: 5,
            updated_at: 6,
            ..Default::default()
        };
        let raw = c.to_json().unwrap();
        let j: serde_json::Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(j["v"], 1);
        assert_eq!(
            j.as_object().unwrap().len(),
            9,
            "None seeds are skipped: {raw}"
        );
        for k in [
            "v",
            "hex_id",
            "harmony",
            "stress",
            "regen",
            "reserve_pool",
            "restored_count",
            "tons_moved",
            "updated_at",
        ] {
            assert!(j.get(k).is_some(), "missing {k}");
        }
        assert_eq!(ShardClimate::from_json(&raw).unwrap(), c);
        // Seeds present only when Some, and round-trip.
        let seeded = ShardClimate {
            seed_u64: Some(u64::MAX),
            gen_epoch: Some(0),
            ..c.clone()
        };
        let sraw = seeded.to_json().unwrap();
        let sj: serde_json::Value = serde_json::from_str(&sraw).unwrap();
        assert_eq!(sj.as_object().unwrap().len(), 11);
        assert_eq!(ShardClimate::from_json(&sraw).unwrap(), seeded);
        // Wire: the same bytes minus the stamp line; loads back as v1.
        let wire = c.to_wire_json().unwrap();
        assert_eq!(wire, raw.replacen("  \"v\": 1,\n", "", 1));
        let wj: serde_json::Value = serde_json::from_str(&wire).unwrap();
        assert!(wj.get("v").is_none());
        assert_eq!(wj.as_object().unwrap().len(), 8);
        assert_eq!(ShardClimate::from_json(&wire).unwrap(), c);
        // v0 and absent stamp migrate to 1; newer refused.
        let v0 = raw.replacen("\"v\": 1", "\"v\": 0", 1);
        assert_eq!(ShardClimate::from_json(&v0).unwrap().v, 1);
        for newer in [2u32, u16::MAX as u32] {
            let r = raw.replacen("\"v\": 1", &format!("\"v\": {newer}"), 1);
            let e = ShardClimate::from_json(&r).unwrap_err().to_string();
            assert!(e.contains("newer"), "{e}");
        }
        // Required fields error when missing; an unknown key is ignored.
        for k in [
            "hex_id",
            "harmony",
            "stress",
            "regen",
            "reserve_pool",
            "restored_count",
            "tons_moved",
            "updated_at",
        ] {
            let mut m = j.clone();
            m.as_object_mut().unwrap().remove(k);
            assert!(ShardClimate::from_json(&m.to_string()).is_err(), "{k}");
        }
        let mut extra = j.clone();
        extra["future_key"] = serde_json::json!(true);
        assert_eq!(ShardClimate::from_json(&extra.to_string()).unwrap(), c);
    }

    /// SC6: stamp_is_newer truth table and migrate directly.
    #[test]
    fn sc6_stamp_is_newer_and_migrate() {
        for (raw, want) in [
            ("{}", false),
            ("{\"v\":0}", false),
            ("{\"v\":1}", false),
            ("{\"v\":2}", true),
            ("{\"v\":18446744073709551615}", true),
            ("{\"v\":\"2\"}", false),
            ("{\"v\":-1}", false),
            ("{\"v\":2.0}", false),
            ("{\"v\":null}", false),
            ("[2]", false),
            ("not json", false),
            ("", false),
        ] {
            assert_eq!(ShardClimate::stamp_is_newer(raw), want, "{raw}");
        }
        let at = |v: u16| ShardClimate {
            v,
            ..Default::default()
        };
        assert_eq!(at(0).migrate().unwrap().v, 1);
        assert_eq!(at(1).migrate().unwrap(), at(1));
        assert!(at(2).migrate().is_err());
        assert!(at(u16::MAX).migrate().is_err());
        assert_eq!(SHARD_CLIMATE_V, 1);
    }
}
