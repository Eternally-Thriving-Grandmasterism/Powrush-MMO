//! Phase R — local hex faction standing (v23.2.37)
//!
//! Standing beside climate. Same verbs write both.
//! declared_lethal flips only via L1 hex sign / Ledger 3 after Settled + Hour three (opt-in).
//! No race select. No second HUD. Contact: info@Rathor.ai

use serde::{Deserialize, Serialize};

/// SAVE-VERSION-4. Stamp this build writes as `"v"`. No `"v"` on disk is v0 (tag-era file).
pub const SHARD_STANDING_V: u16 = 1;

/// Local hex law. Peace / Bind default. Fighting = Ledger 3 only (parked).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShardStanding {
    /// SAVE-VERSION-4. Absent reads as 0 (v0); `from_json` migrates it to `SHARD_STANDING_V`.
    #[serde(default)] pub v: u16,
    pub hex_id: String,
    /// 0..1 civic calm
    pub peace: f32,
    /// 0..1 shared thriving (mirrors climate feel, not a second bar)
    pub harmony: f32,
    /// 0..1 take / lane pressure
    pub consumption: f32,
    /// 0..1 mend / reserve / care stewardship
    pub steward: f32,
    /// Reserved for hybrid heat; starts at 0
    pub human_hybrid_heat: f32,
    /// Opt-in hex sign after Settled + book. Never default E. Missing/unknown → off.
    #[serde(default)]
    pub declared_lethal: bool,
    /// Blood tariff units paid this week (not refunded on clear).
    #[serde(default)]
    pub tariff_paid: u32,
    pub updated_at: u64,
}

impl Default for ShardStanding {
    fn default() -> Self {
        Self {
            v: SHARD_STANDING_V,
            hex_id: "local-hex".into(),
            peace: 0.72,
            harmony: 0.55,
            consumption: 0.12,
            steward: 0.40,
            human_hybrid_heat: 0.0,
            declared_lethal: false,
            tariff_paid: 0,
            updated_at: 0,
        }
    }
}

impl ShardStanding {
    pub fn clamp_fields(&mut self) {
        self.peace = self.peace.clamp(0.0, 1.0);
        self.harmony = self.harmony.clamp(0.0, 1.0);
        self.consumption = self.consumption.clamp(0.0, 1.0);
        self.steward = self.steward.clamp(0.0, 1.0);
        self.human_hybrid_heat = self.human_hybrid_heat.clamp(0.0, 1.0);
        // declared_lethal is set only by declare_lethal / clear_lethal — clamp does not wipe it.
    }

    fn touch(&mut self) {
        self.updated_at = self.updated_at.saturating_add(1);
        self.clamp_fields();
    }

    pub fn on_care_tend(&mut self) {
        self.peace = (self.peace + 0.05).clamp(0.0, 1.0);
        self.harmony = (self.harmony + 0.05).clamp(0.0, 1.0);
        self.steward = (self.steward + 0.04).clamp(0.0, 1.0);
        self.consumption = (self.consumption - 0.02).clamp(0.0, 1.0);
        self.touch();
    }

    pub fn on_glowing_take(&mut self) {
        self.consumption = (self.consumption + 0.06).clamp(0.0, 1.0);
        self.harmony = (self.harmony - 0.03).clamp(0.0, 1.0);
        self.peace = (self.peace - 0.02).clamp(0.0, 1.0);
        self.touch();
    }

    pub fn on_tired_refuse(&mut self) {
        self.consumption = (self.consumption + 0.04).clamp(0.0, 1.0);
        self.peace = (self.peace - 0.05).clamp(0.0, 1.0);
        self.harmony = (self.harmony - 0.03).clamp(0.0, 1.0);
        self.touch();
    }

    pub fn on_flow(&mut self) {
        self.peace = (self.peace + 0.06).clamp(0.0, 1.0);
        self.harmony = (self.harmony + 0.06).clamp(0.0, 1.0);
        self.consumption = (self.consumption - 0.04).clamp(0.0, 1.0);
        self.touch();
    }

    pub fn on_reserve(&mut self) {
        self.steward = (self.steward + 0.07).clamp(0.0, 1.0);
        self.peace = (self.peace + 0.02).clamp(0.0, 1.0);
        self.touch();
    }

    pub fn on_mend(&mut self) {
        self.steward = (self.steward + 0.08).clamp(0.0, 1.0);
        self.harmony = (self.harmony + 0.03).clamp(0.0, 1.0);
        self.touch();
    }

    pub fn on_lane(&mut self) {
        self.consumption = (self.consumption + 0.03).clamp(0.0, 1.0);
        self.steward = (self.steward + 0.04).clamp(0.0, 1.0);
        self.touch();
    }

    /// Ledger 3 after Hour three held. Returns false if book missing or already lethal.
    pub fn declare_lethal(&mut self, hour_three_held: bool) -> bool {
        if !hour_three_held || self.declared_lethal {
            return false;
        }
        self.declared_lethal = true;
        self.harmony = (self.harmony - 0.18).clamp(0.0, 1.0);
        self.peace = (self.peace - 0.12).clamp(0.0, 1.0);
        self.consumption = (self.consumption + 0.15).clamp(0.0, 1.0);
        self.tariff_paid = self.tariff_paid.saturating_add(1);
        self.touch();
        true
    }

    /// L1 sign confirm on THIS hex only. Reuses `declare_lethal` — no second flag.
    /// Settled + book required. Otherwise false (caller shows wait / not your charter).
    pub fn confirm_hex_sign(&mut self, settled: bool, book_held: bool) -> bool {
        if !settled || !book_held {
            return false;
        }
        self.declare_lethal(true)
    }

    /// Mercy / second L clears the flag. Tariff already paid stays.
    pub fn clear_lethal(&mut self) -> bool {
        if !self.declared_lethal {
            return false;
        }
        self.declared_lethal = false;
        self.peace = (self.peace + 0.06).clamp(0.0, 1.0);
        self.touch();
        true
    }

    /// Optional one clause — not a standing HUD.
    pub fn slab_line(&self) -> Option<&'static str> {
        if self.declared_lethal {
            // Unreachable in Phase R after clamp; kept for later opt-in speech.
            Some("lethal is declared — the hex will remember")
        } else if self.peace >= 0.70 && self.harmony >= 0.55 && self.consumption <= 0.35 {
            Some("the yard holds peace")
        } else if self.consumption >= 0.55 || self.peace <= 0.40 {
            Some("standing thins — tend the hex")
        } else if self.steward >= 0.65 {
            Some("stewardship is writing the hex")
        } else {
            None
        }
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(raw: &str) -> Result<Self, serde_json::Error> {
        let mut s = serde_json::from_str::<Self>(raw)?.migrate()?;
        s.clamp_fields();
        Ok(s)
    }

    /// SAVE-VERSION-4. v0 → v1 is stamp-only: v1 is the v0 fields plus `v`. A newer stamp is refused.
    pub(crate) fn migrate(mut self) -> Result<Self, serde_json::Error> {
        match self.v {
            0 => self.v = 1,
            SHARD_STANDING_V => {}
            _ => return Err(serde::de::Error::custom("shard standing stamp is newer than this build")),
        }
        Ok(self)
    }

    /// SAVE-VERSION-4. True when `raw` carries a stamp newer than this build. Do not write over it.
    pub fn stamp_is_newer(raw: &str) -> bool {
        serde_json::from_str::<serde_json::Value>(raw).ok().and_then(|j| j.get("v")?.as_u64()).is_some_and(|v| v > u64::from(SHARD_STANDING_V))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_lethal_is_false() {
        let s = ShardStanding::default();
        assert!(!s.declared_lethal);
        assert_eq!(s.human_hybrid_heat, 0.0);
    }

    #[test]
    fn care_tend_raises_peace_and_steward() {
        let mut s = ShardStanding::default();
        let p = s.peace;
        let st = s.steward;
        s.on_care_tend();
        assert!(s.peace > p);
        assert!(s.steward > st);
        assert!(!s.declared_lethal);
    }

    #[test]
    fn take_raises_consumption() {
        let mut s = ShardStanding::default();
        let c = s.consumption;
        s.on_glowing_take();
        assert!(s.consumption > c);
    }

    #[test]
    fn flow_raises_peace() {
        let mut s = ShardStanding {
            peace: 0.4,
            ..Default::default()
        };
        s.on_flow();
        assert!(s.peace > 0.4);
    }

    #[test]
    fn reserve_and_mend_raise_steward() {
        let mut s = ShardStanding::default();
        s.on_reserve();
        s.on_mend();
        assert!(s.steward > 0.40);
    }

    #[test]
    fn clamp_preserves_declared_lethal() {
        let mut s = ShardStanding::default();
        assert!(s.declare_lethal(true));
        s.clamp_fields();
        assert!(s.declared_lethal);
        assert_eq!(s.tariff_paid, 1);
    }

    #[test]
    fn declare_requires_hour_three() {
        let mut s = ShardStanding::default();
        assert!(!s.declare_lethal(false));
        assert!(!s.declared_lethal);
        assert!(s.declare_lethal(true));
        assert!(s.declared_lethal);
    }

    #[test]
    fn clear_keeps_tariff_paid() {
        let mut s = ShardStanding::default();
        assert!(s.declare_lethal(true));
        assert!(s.clear_lethal());
        assert!(!s.declared_lethal);
        assert_eq!(s.tariff_paid, 1);
    }

    #[test]
    fn json_roundtrip() {
        let mut s = ShardStanding::default();
        s.on_lane();
        let raw = s.to_json().unwrap();
        let loaded = ShardStanding::from_json(&raw).unwrap();
        assert_eq!(loaded.updated_at, s.updated_at);
        assert!(!loaded.declared_lethal);
    }

    #[test]
    fn missing_declared_lethal_is_off() {
        let raw = r#"{"hex_id":"local-hex","peace":0.72,"harmony":0.55,"consumption":0.12,"steward":0.40,"human_hybrid_heat":0.0,"updated_at":0}"#;
        let loaded = ShardStanding::from_json(raw).unwrap();
        assert!(!loaded.declared_lethal);
        assert_eq!(loaded.tariff_paid, 0);
    }

    #[test]
    fn confirm_hex_sign_requires_settled_and_book() {
        let mut s = ShardStanding::default();
        assert!(!s.confirm_hex_sign(false, false));
        assert!(!s.confirm_hex_sign(true, false));
        assert!(!s.confirm_hex_sign(false, true));
        assert!(!s.declared_lethal);
        assert!(s.confirm_hex_sign(true, true));
        assert!(s.declared_lethal);
        assert!(!s.confirm_hex_sign(true, true));
    }

    // SHARD-STANDING-EDGE-TESTS-1 (Lane B, tests only): the exact step each verb takes, the clamp at both ends and
    // the update counter, the lethal declare and clear gates with their exact effects, the slab line order and its
    // inclusive edges, and the save stamp, migration and clamp on load. Every rate and threshold is COUNCIL CHOICE
    // and pinned as it stands.

    const EPS: f32 = 1e-5;

    fn at(s: &ShardStanding, peace: f32, harmony: f32, consumption: f32, steward: f32) -> bool {
        [(s.peace, peace), (s.harmony, harmony), (s.consumption, consumption), (s.steward, steward)].iter().all(|(a, b)| (a - b).abs() < EPS)
    }

    fn with(peace: f32, harmony: f32, consumption: f32, steward: f32) -> ShardStanding {
        ShardStanding { peace, harmony, consumption, steward, ..ShardStanding::default() }
    }

    #[test]
    fn ss1_each_verb_takes_its_exact_step_and_touches_nothing_else() {
        type Verb = fn(&mut ShardStanding);
        let table: [(&str, Verb, [f32; 4]); 7] = [
            ("care tend", ShardStanding::on_care_tend, [0.77, 0.60, 0.10, 0.44]),
            ("glowing take", ShardStanding::on_glowing_take, [0.70, 0.52, 0.18, 0.40]),
            ("tired refuse", ShardStanding::on_tired_refuse, [0.67, 0.52, 0.16, 0.40]),
            ("flow", ShardStanding::on_flow, [0.78, 0.61, 0.08, 0.40]),
            ("reserve", ShardStanding::on_reserve, [0.74, 0.55, 0.12, 0.47]),
            ("mend", ShardStanding::on_mend, [0.72, 0.58, 0.12, 0.48]),
            ("lane", ShardStanding::on_lane, [0.72, 0.55, 0.15, 0.44]),
        ];
        for (name, verb, want) in table {
            let mut s = ShardStanding::default();
            verb(&mut s);
            assert!(at(&s, want[0], want[1], want[2], want[3]), "{name}: {s:?}");
            assert_eq!((s.updated_at, s.v, s.hex_id.as_str(), s.human_hybrid_heat, s.declared_lethal, s.tariff_paid), (1, SHARD_STANDING_V, "local-hex", 0.0, false, 0), "{name}");
            verb(&mut s);
            assert_eq!(s.updated_at, 2, "{name}: every verb counts one update");
        }
        let d = ShardStanding::default();
        assert_eq!((d.v, d.hex_id.as_str(), d.updated_at, d.tariff_paid), (1, "local-hex", 0, 0));
        assert!(at(&d, 0.72, 0.55, 0.12, 0.40));
    }

    #[test]
    fn ss2_every_field_stays_in_range_and_the_counter_saturates() {
        let verbs: [fn(&mut ShardStanding); 7] = [ShardStanding::on_care_tend, ShardStanding::on_glowing_take, ShardStanding::on_tired_refuse, ShardStanding::on_flow, ShardStanding::on_reserve, ShardStanding::on_mend, ShardStanding::on_lane];
        for start in [with(1.0, 1.0, 1.0, 1.0), with(0.0, 0.0, 0.0, 0.0), ShardStanding::default()] {
            for (k, verb) in verbs.iter().enumerate() {
                let mut s = start.clone();
                for _ in 0..200 { verb(&mut s); }
                for (name, v) in [("peace", s.peace), ("harmony", s.harmony), ("consumption", s.consumption), ("steward", s.steward)] { assert!((0.0..=1.0).contains(&v), "verb {k} {name} {v}"); }
                assert_eq!(s.updated_at, 200);
            }
        }
        let mut top = with(1.0, 1.0, 0.0, 1.0);
        top.on_care_tend();
        assert!(at(&top, 1.0, 1.0, 0.0, 1.0), "already at the ends: nothing to add or take");
        let mut full = with(1.0, 1.0, 1.0, 1.0);
        full.on_tired_refuse();
        assert!(at(&full, 0.95, 0.97, 1.0, 1.0), "{full:?}");
        let mut late = ShardStanding { updated_at: u64::MAX, ..ShardStanding::default() };
        late.on_mend();
        assert_eq!(late.updated_at, u64::MAX, "the counter saturates");
        let mut wild = ShardStanding { peace: 7.0, harmony: -2.0, consumption: 1.5, steward: -0.1, human_hybrid_heat: 9.0, declared_lethal: true, tariff_paid: 3, ..ShardStanding::default() };
        wild.clamp_fields();
        assert_eq!((wild.peace, wild.harmony, wild.consumption, wild.steward, wild.human_hybrid_heat), (1.0, 0.0, 1.0, 0.0, 1.0));
        assert!(wild.declared_lethal && wild.tariff_paid == 3 && wild.updated_at == 0, "clamp never wipes the flag or the tariff and does not count as an update");
    }

    #[test]
    fn ss3_declare_confirm_and_clear_have_exact_gates_and_effects() {
        let mut s = ShardStanding::default();
        assert!(s.declare_lethal(true));
        assert!(at(&s, 0.60, 0.37, 0.27, 0.40), "{s:?}");
        assert_eq!((s.declared_lethal, s.tariff_paid, s.updated_at), (true, 1, 1));
        let once = s.clone();
        assert!(!s.declare_lethal(true) && !s.declare_lethal(false), "already declared");
        assert_eq!(s, once, "a refusal changes nothing");
        assert!(!ShardStanding::default().declare_lethal(false));
        let fresh = ShardStanding::default();
        let mut f = fresh.clone();
        assert!(!f.declare_lethal(false));
        assert_eq!(f, fresh, "no hour three, no change");
        for (settled, book, want) in [(false, false, false), (true, false, false), (false, true, false), (true, true, true)] {
            let mut c = fresh.clone();
            assert_eq!(c.confirm_hex_sign(settled, book), want, "settled {settled} book {book}");
            assert_eq!(c.declared_lethal, want);
            if !want { assert_eq!(c, fresh, "refused signs change nothing"); } else { assert_eq!(c, once, "a confirmed sign is exactly declare_lethal"); }
        }
        assert!(s.clear_lethal());
        assert!(!s.declared_lethal && s.tariff_paid == 1, "the tariff stays paid");
        assert!(at(&s, 0.66, 0.37, 0.27, 0.40), "{s:?}");
        assert_eq!(s.updated_at, 2);
        let cleared = s.clone();
        assert!(!s.clear_lethal());
        assert_eq!(s, cleared, "clearing twice changes nothing");
        assert!(s.declare_lethal(true) && s.tariff_paid == 2, "declaring again pays again");
        let mut max = ShardStanding { tariff_paid: u32::MAX, ..ShardStanding::default() };
        assert!(max.declare_lethal(true));
        assert_eq!(max.tariff_paid, u32::MAX, "the tariff saturates");
        let mut v = ShardStanding::default();
        v.declare_lethal(true);
        for verb in [ShardStanding::on_care_tend, ShardStanding::on_flow, ShardStanding::on_lane] { verb(&mut v); assert!(v.declared_lethal, "no verb clears the flag"); }
    }

    #[test]
    fn ss4_the_slab_line_order_and_its_inclusive_edges() {
        let holds = "the yard holds peace";
        let thins = "standing thins — tend the hex";
        let steward = "stewardship is writing the hex";
        let lethal = "lethal is declared — the hex will remember";
        assert_eq!(ShardStanding::default().slab_line(), Some(holds));
        assert_eq!(with(0.70, 0.55, 0.35, 0.0).slab_line(), Some(holds), "all three edges are inclusive");
        assert_eq!(with(0.6999, 0.55, 0.35, 0.0).slab_line(), None);
        assert_eq!(with(0.70, 0.5499, 0.35, 0.0).slab_line(), None);
        assert_eq!(with(0.70, 0.55, 0.3501, 0.0).slab_line(), None);
        assert_eq!(with(0.9, 0.9, 0.0, 1.0).slab_line(), Some(holds), "holding peace beats stewardship");
        assert_eq!(with(0.5, 0.5, 0.55, 0.0).slab_line(), Some(thins), "consumption at 0.55 thins");
        assert_eq!(with(0.5, 0.5, 0.5499, 0.0).slab_line(), None);
        assert_eq!(with(0.40, 0.5, 0.0, 0.0).slab_line(), Some(thins), "peace at 0.40 thins");
        assert_eq!(with(0.4001, 0.5, 0.0, 0.0).slab_line(), None);
        assert_eq!(with(0.9, 0.9, 0.9, 1.0).slab_line(), Some(thins), "thinning beats stewardship");
        assert_eq!(with(0.5, 0.5, 0.2, 0.65).slab_line(), Some(steward), "steward at 0.65 is the last clause");
        assert_eq!(with(0.5, 0.5, 0.2, 0.6499).slab_line(), None);
        let mut l = with(0.9, 0.9, 0.0, 1.0);
        l.declared_lethal = true;
        assert_eq!(l.slab_line(), Some(lethal), "a declared hex always says so first");
        let mut d = ShardStanding::default();
        d.declare_lethal(true);
        assert_eq!(d.slab_line(), Some(lethal), "reachable after declare_lethal, whatever the numbers");
        for line in [holds, thins, steward, lethal] { let l = line.to_lowercase(); for bad in ["kill", "dps", "gold", "f-key", "wage", "hivelord"] { assert!(!l.contains(bad), "{line}: {bad}"); } }
    }

    #[test]
    fn ss5_the_save_stamps_migrates_refuses_newer_and_clamps_on_load() {
        let mut s = ShardStanding::default();
        s.on_care_tend();
        s.declare_lethal(true);
        let back = ShardStanding::from_json(&s.to_json().unwrap()).unwrap();
        assert_eq!(back, s, "a round trip is exact");
        let v: serde_json::Value = serde_json::to_value(&s).unwrap();
        assert_eq!(v["v"], 1);
        assert_eq!(v.as_object().unwrap().len(), 10, "exactly ten keys");
        for key in ["v", "hex_id", "peace", "harmony", "consumption", "steward", "human_hybrid_heat", "declared_lethal", "tariff_paid", "updated_at"] { assert!(v.get(key).is_some(), "wire key {key}"); }
        let mut raw = v.clone();
        raw.as_object_mut().unwrap().remove("v");
        assert_eq!(ShardStanding::from_json(&raw.to_string()).unwrap().v, 1, "no stamp is v0 and migrates to 1");
        raw["v"] = serde_json::json!(0);
        assert_eq!(ShardStanding::from_json(&raw.to_string()).unwrap().v, 1, "an explicit 0 migrates too");
        raw["v"] = serde_json::json!(2);
        assert!(ShardStanding::from_json(&raw.to_string()).unwrap_err().to_string().contains("newer"), "a newer stamp is refused");
        raw["v"] = serde_json::json!(u64::from(u16::MAX));
        assert!(ShardStanding::from_json(&raw.to_string()).is_err());
        raw["v"] = serde_json::json!(1);
        raw["peace"] = serde_json::json!(7.0);
        raw["harmony"] = serde_json::json!(-2.0);
        raw["human_hybrid_heat"] = serde_json::json!(5.0);
        let loaded = ShardStanding::from_json(&raw.to_string()).unwrap();
        assert_eq!((loaded.peace, loaded.harmony, loaded.human_hybrid_heat), (1.0, 0.0, 1.0), "out-of-range values are clamped on load");
        assert!(loaded.declared_lethal && loaded.tariff_paid == 1, "and the flag and tariff are kept");
        for key in ["hex_id", "peace", "harmony", "consumption", "steward", "human_hybrid_heat", "updated_at"] {
            let mut cut = v.clone();
            cut.as_object_mut().unwrap().remove(key);
            assert!(ShardStanding::from_json(&cut.to_string()).is_err(), "{key} is required");
        }
        for key in ["v", "declared_lethal", "tariff_paid"] {
            let mut cut = v.clone();
            cut.as_object_mut().unwrap().remove(key);
            assert!(ShardStanding::from_json(&cut.to_string()).is_ok(), "{key} may be absent");
        }
        let mut extra = v.clone();
        extra["unknown"] = serde_json::json!(1);
        assert_eq!(ShardStanding::from_json(&extra.to_string()).unwrap(), s, "an unknown key is ignored");
    }

    #[test]
    fn ss6_stamp_is_newer_reads_only_a_numeric_v_above_this_build() {
        for (raw, want) in [("{\"v\":2}", true), ("{\"v\":1}", false), ("{\"v\":0}", false), ("{}", false), ("{\"v\":\"2\"}", false), ("{\"v\":-1}", false), ("{\"v\":2.5}", false), ("{\"v\":99999999999}", true), ("not json", false), ("[]", false), ("null", false), ("{\"v\":null}", false)] {
            assert_eq!(ShardStanding::stamp_is_newer(raw), want, "{raw}");
        }
        assert!(!ShardStanding::stamp_is_newer(&ShardStanding::default().to_json().unwrap()), "what this build writes is not newer");
        assert_eq!(SHARD_STANDING_V, 1);
        let m = ShardStanding { v: 0, ..ShardStanding::default() }.migrate().unwrap();
        assert_eq!(m.v, 1);
        assert!(ShardStanding { v: 2, ..ShardStanding::default() }.migrate().is_err());
    }
}
