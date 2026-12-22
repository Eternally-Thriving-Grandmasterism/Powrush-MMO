//! Species redemption v0 — Slice 12 (v23.2.16)
//!
//! One tend offered to the Sylvaris grove. Five progresses exist; only Sylvaris moves.
//! Not boarding, not Hivelord, not a Brood Spire. Contact: info@Rathor.ai

use serde::{Deserialize, Serialize};

/// Five enslaved-species progresses + moral weight. v0 only ticks Sylvaris.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpeciesRedemptionState {
    pub veythari: f32,
    pub korrath: f32,
    pub sylvaris: f32,
    pub luminari: f32,
    pub voidweaver: f32,
    pub moral_weight: f32,
    pub events: u32,
    pub last_line: String,
}

impl Default for SpeciesRedemptionState {
    fn default() -> Self {
        Self {
            veythari: 0.0,
            korrath: 0.0,
            sylvaris: 0.0,
            luminari: 0.0,
            voidweaver: 0.0,
            moral_weight: 0.0,
            events: 0,
            last_line: String::new(),
        }
    }
}

impl SpeciesRedemptionState {
    pub fn reveal(&mut self) {
        if self.last_line.is_empty() {
            self.last_line = "Sylvaris grove · progress 0 · E Offer a tend".into();
        }
    }

    /// One local tend. Does not free a unit. Does not fire a Hivelord.
    pub fn offer_tend(&mut self) -> &'static str {
        if self.events > 0 {
            return "idle";
        }
        self.sylvaris = (self.sylvaris + 0.25).min(1.0);
        self.moral_weight = (self.moral_weight + 0.10).min(1.0);
        self.events = 1;
        self.last_line = "A tend offered — the grove answers · Sylvaris 0.25".into();
        "tended"
    }

    pub fn slab_line(&self) -> String {
        if self.last_line.is_empty() {
            "Sylvaris grove · progress 0 · E Offer a tend".into()
        } else {
            self.last_line.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_zero_five() {
        let s = SpeciesRedemptionState::default();
        assert_eq!(s.sylvaris, 0.0);
        assert_eq!(s.veythari, 0.0);
        assert_eq!(s.events, 0);
        let blob = format!("{s:?}").to_lowercase();
        assert!(!blob.contains("hivelord"));
        assert!(!blob.contains("brood"));
    }

    #[test]
    fn one_tend_moves_sylvaris_only() {
        let mut s = SpeciesRedemptionState::default();
        assert_eq!(s.offer_tend(), "tended");
        assert!((s.sylvaris - 0.25).abs() < 0.001);
        assert_eq!(s.veythari, 0.0);
        assert_eq!(s.korrath, 0.0);
        assert!(s.moral_weight > 0.0);
        assert_eq!(s.offer_tend(), "idle");
    }

    // SPECIES-REDEMPTION-EDGE-TESTS-1 (Lane B, tests only): the exact one-tend step, the once-only gate, the
    // caps, the four fields that must not move, exact lines and the save shape. Every number is a pinned value.

    const SR_OPEN: &str = "Sylvaris grove · progress 0 · E Offer a tend";
    const SR_TENDED: &str = "A tend offered — the grove answers · Sylvaris 0.25";

    fn sr_loaded() -> SpeciesRedemptionState {
        SpeciesRedemptionState { veythari: 0.3, korrath: 0.4, sylvaris: 0.5, luminari: 0.6, voidweaver: 0.7, moral_weight: 0.2, events: 0, last_line: "kept".into() }
    }

    #[test]
    fn sr1_one_tend_from_default_changes_exactly_three_fields_and_the_line() {
        let mut s = SpeciesRedemptionState::default();
        assert_eq!(s.offer_tend(), "tended");
        assert_eq!(s, SpeciesRedemptionState { sylvaris: 0.25, moral_weight: 0.10, events: 1, last_line: SR_TENDED.into(), ..Default::default() });
        assert_eq!(SpeciesRedemptionState::default(), SpeciesRedemptionState { veythari: 0.0, korrath: 0.0, sylvaris: 0.0, luminari: 0.0, voidweaver: 0.0, moral_weight: 0.0, events: 0, last_line: String::new() });
    }

    #[test]
    fn sr2_the_gate_is_events_above_zero_and_a_refusal_changes_nothing() {
        for events in [1u32, 2, u32::MAX] {
            let mut s = SpeciesRedemptionState { events, ..sr_loaded() };
            let before = s.clone();
            assert_eq!(s.offer_tend(), "idle", "events {events}");
            assert_eq!(s, before, "events {events}: nothing moves, not even the line");
        }
        let mut done = SpeciesRedemptionState::default();
        done.offer_tend();
        for _ in 0..3 {
            let before = done.clone();
            assert_eq!(done.offer_tend(), "idle");
            assert_eq!(done, before, "a second, third, fourth offer is the same refusal");
        }
        let mut fresh = SpeciesRedemptionState { events: 0, ..sr_loaded() };
        assert_eq!(fresh.offer_tend(), "tended", "only the events count gates it, not the progress already held");
        assert_eq!(fresh.events, 1);
    }

    #[test]
    fn sr3_progress_and_weight_cap_at_one_and_are_otherwise_added_exactly() {
        for (from, want) in [(0.0f32, 0.25f32), (0.5, 0.75), (0.75, 1.0), (0.76, 1.0), (0.9, 1.0), (1.0, 1.0)] {
            let mut s = SpeciesRedemptionState { sylvaris: from, ..Default::default() };
            s.offer_tend();
            assert_eq!(s.sylvaris, want, "sylvaris {from}");
        }
        for (from, want) in [(0.0f32, 0.10f32), (0.5, 0.5 + 0.10), (0.9, 1.0), (0.95, 1.0), (1.0, 1.0)] {
            let mut s = SpeciesRedemptionState { moral_weight: from, ..Default::default() };
            s.offer_tend();
            assert_eq!(s.moral_weight, want, "moral weight {from}");
        }
        let mut over = SpeciesRedemptionState { sylvaris: 2.0, moral_weight: 3.0, ..Default::default() };
        over.offer_tend();
        assert_eq!((over.sylvaris, over.moral_weight), (1.0, 1.0), "a value loaded above 1 is pulled down to the cap (current behaviour)");
    }

    #[test]
    fn sr4_the_four_other_species_never_move() {
        for (v, k, l, w) in [(0.0f32, 0.0f32, 0.0f32, 0.0f32), (0.3, 0.4, 0.6, 0.7), (1.0, 1.0, 1.0, 1.0), (-0.5, 9.0, f32::MAX, 0.001)] {
            let mut s = SpeciesRedemptionState { veythari: v, korrath: k, luminari: l, voidweaver: w, ..Default::default() };
            s.offer_tend();
            assert_eq!((s.veythari, s.korrath, s.luminari, s.voidweaver), (v, k, l, w));
        }
        let mut s = sr_loaded();
        s.offer_tend();
        assert_eq!(s, SpeciesRedemptionState { sylvaris: 0.75, moral_weight: 0.2 + 0.10, events: 1, last_line: SR_TENDED.into(), ..sr_loaded() }, "from a loaded state exactly sylvaris, weight, events and line change");
    }

    #[test]
    fn sr5_every_shipped_line_is_exact_and_stays_honest() {
        let mut s = SpeciesRedemptionState::default();
        assert_eq!((s.slab_line().as_str(), s.last_line.as_str()), (SR_OPEN, ""), "an empty line reads the open copy without storing it");
        s.reveal();
        assert_eq!(s.last_line, SR_OPEN);
        s.offer_tend();
        assert_eq!((s.last_line.as_str(), s.slab_line().as_str()), (SR_TENDED, SR_TENDED));
        s.reveal();
        assert_eq!(s.last_line, SR_TENDED, "reveal never overwrites a line");
        let mut kept = sr_loaded();
        kept.reveal();
        assert_eq!((kept.last_line.as_str(), kept.slab_line().as_str()), ("kept", "kept"));
        for line in [SR_OPEN, SR_TENDED] {
            let low = line.to_lowercase();
            for bad in ["hivelord", "brood", "free", "boarding", "kill", "dps", "gold", "f-key"] { assert!(!low.contains(bad), "{line}: {bad}"); }
        }
    }

    #[test]
    fn sr6_save_shape_round_trips_and_every_field_is_required() {
        let mut s = sr_loaded();
        s.offer_tend();
        let v = serde_json::to_value(&s).unwrap();
        let mut keys: Vec<&str> = v.as_object().unwrap().keys().map(|k| k.as_str()).collect();
        keys.sort();
        assert_eq!(keys, ["events", "korrath", "last_line", "luminari", "moral_weight", "sylvaris", "veythari", "voidweaver"]);
        assert_eq!(serde_json::from_value::<SpeciesRedemptionState>(v.clone()).unwrap(), s);
        assert_eq!(serde_json::from_str::<SpeciesRedemptionState>(&serde_json::to_string(&s).unwrap()).unwrap(), s);
        for k in keys {
            let mut cut = v.clone();
            cut.as_object_mut().unwrap().remove(k);
            assert!(serde_json::from_value::<SpeciesRedemptionState>(cut).is_err(), "{k} is required");
        }
    }
}
