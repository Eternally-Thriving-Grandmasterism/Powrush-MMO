//! Hybrid Matrix v0 — Slice 13 (v23.2.17)
//!
//! Double vision under a visible ledger. Stability is the tell.
//! Not a second body, not racial modules, not an F-key.
//! Contact: info@Rathor.ai

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HybridMatrix {
    pub stability: f32,
    pub attuned: bool,
    pub last_line: String,
}

impl Default for HybridMatrix {
    fn default() -> Self {
        Self {
            stability: 1.0,
            attuned: false,
            last_line: String::new(),
        }
    }
}

impl HybridMatrix {
    pub fn reveal(&mut self) {
        if self.last_line.is_empty() {
            self.last_line = "Hybrid · stability 1 · E Attune (double vision)".into();
        }
    }

    /// See both songs. Does not fuse a module. Does not fire combat.
    pub fn attune(&mut self) -> &'static str {
        if self.attuned {
            return "idle";
        }
        self.attuned = true;
        self.last_line = "Double vision — the ledger still holds · stability 1".into();
        "attuned"
    }

    pub fn slab_line(&self) -> String {
        if self.last_line.is_empty() {
            "Hybrid · stability 1 · E Attune (double vision)".into()
        } else {
            self.last_line.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_stable_not_a_module() {
        let h = HybridMatrix::default();
        assert_eq!(h.stability, 1.0);
        assert!(!h.attuned);
        let blob = format!("{h:?}").to_lowercase();
        assert!(!blob.contains("juke"));
        assert!(!blob.contains("swarm"));
        assert!(!blob.contains("f-key"));
    }

    #[test]
    fn attune_once() {
        let mut h = HybridMatrix::default();
        assert_eq!(h.attune(), "attuned");
        assert!(h.attuned);
        assert_eq!(h.stability, 1.0);
        assert_eq!(h.attune(), "idle");
    }

    // HYBRID-MATRIX-EDGE-TESTS-1 (Lane B, tests only): the exact default and open line, attune works once and
    // changes only the flag and the line, a refusal changes nothing, reveal never overwrites, loaded stability is
    // never touched, the exact lines stay honest, and the save shape. Both lines are shipped copy, pinned as they stand.

    const OPEN: &str = "Hybrid · stability 1 · E Attune (double vision)";
    const SEEN: &str = "Double vision — the ledger still holds · stability 1";

    fn loaded(stability: f32, attuned: bool, line: &str) -> HybridMatrix { HybridMatrix { stability, attuned, last_line: line.into() } }

    #[test]
    fn hm1_the_default_and_the_open_line() {
        let h = HybridMatrix::default();
        assert_eq!(h, loaded(1.0, false, ""));
        assert_eq!(h.slab_line(), OPEN, "an empty line reads the open copy");
        assert_eq!(h.last_line, "", "reading the slab does not store it");
        let mut r = h.clone();
        r.reveal();
        assert_eq!((r.last_line.as_str(), r.attuned, r.stability), (OPEN, false, 1.0));
        assert_eq!(r.slab_line(), OPEN);
        let again = r.clone();
        r.reveal();
        assert_eq!(r, again, "a second reveal changes nothing");
    }

    #[test]
    fn hm2_attune_works_once_and_changes_only_the_flag_and_the_line() {
        let mut h = HybridMatrix::default();
        assert_eq!(h.attune(), "attuned");
        assert_eq!(h, loaded(1.0, true, SEEN), "whole-struct: only attuned and last_line moved");
        assert_eq!(h.slab_line(), SEEN);
        let once = h.clone();
        for _ in 0..3 { assert_eq!(h.attune(), "idle"); assert_eq!(h, once, "a refused attune changes nothing"); }
        let mut revealed = HybridMatrix::default();
        revealed.reveal();
        assert_eq!(revealed.attune(), "attuned");
        assert_eq!(revealed.last_line, SEEN, "attune replaces the open line");
    }

    #[test]
    fn hm3_a_loaded_matrix_keeps_its_stability_and_an_attuned_one_is_never_attuned_again() {
        for st in [0.0, 0.25, 1.0, 7.5, -3.0, f32::INFINITY] {
            let mut h = loaded(st, false, "kept");
            assert_eq!(h.attune(), "attuned");
            assert_eq!((h.stability, h.last_line.as_str()), (st, SEEN), "stability {st} is never written by attune");
        }
        let mut done = loaded(0.5, true, "old line");
        assert_eq!(done.attune(), "idle");
        assert_eq!(done, loaded(0.5, true, "old line"), "a loaded attuned matrix keeps its own line and is not re-attuned");
        let mut nan = loaded(f32::NAN, false, "");
        assert_eq!(nan.attune(), "attuned");
        assert!(nan.stability.is_nan(), "NaN stability is carried as loaded");
    }

    #[test]
    fn hm4_reveal_never_overwrites_and_the_slab_shows_the_stored_line() {
        let mut h = loaded(1.0, false, "something already said");
        h.reveal();
        assert_eq!(h.last_line, "something already said");
        assert_eq!(h.slab_line(), "something already said");
        let mut seen = loaded(1.0, true, SEEN);
        seen.reveal();
        assert_eq!(seen.last_line, SEEN);
        assert_eq!(loaded(1.0, true, "").slab_line(), OPEN, "an attuned matrix with an empty saved line still shows the open copy");
        assert_eq!(loaded(1.0, false, " ").slab_line(), " ", "a blank but non-empty line is shown as it is");
    }

    #[test]
    fn hm5_the_shipped_lines_are_exact_and_honest() {
        assert_ne!(OPEN, SEEN);
        for line in [OPEN, SEEN] {
            let l = line.to_lowercase();
            assert!(l.contains("stability 1"), "{line}");
            for bad in ["juke", "swarm", "f-key", "module", "damage", "kill", "dps", "gold", "hivelord", "combat", "hp"] {
                assert!(!l.contains(bad), "{line}: {bad}");
            }
        }
        assert!(OPEN.contains("E Attune") && !SEEN.contains("E Attune"), "the key prompt is only on the open line");
        let mut h = HybridMatrix::default();
        h.reveal();
        assert_eq!(h.last_line, OPEN);
        h.attune();
        assert_eq!(h.last_line, SEEN);
    }

    #[test]
    fn hm6_the_save_shape_round_trips_and_every_field_is_required() {
        for h in [HybridMatrix::default(), loaded(0.5, true, SEEN), loaded(1.0, false, OPEN)] {
            let v = serde_json::to_value(&h).unwrap();
            assert_eq!(v.as_object().unwrap().len(), 3, "exactly three keys");
            assert_eq!(serde_json::from_value::<HybridMatrix>(v).unwrap(), h);
        }
        let full = serde_json::json!({ "stability": 1.0, "attuned": true, "last_line": "x" });
        assert_eq!(serde_json::from_value::<HybridMatrix>(full.clone()).unwrap(), loaded(1.0, true, "x"));
        for key in ["stability", "attuned", "last_line"] {
            let mut cut = full.clone();
            cut.as_object_mut().unwrap().remove(key);
            assert!(serde_json::from_value::<HybridMatrix>(cut).is_err(), "{key} is required");
        }
        let mut extra = full.clone();
        extra.as_object_mut().unwrap().insert("unknown".into(), serde_json::json!(1));
        assert_eq!(serde_json::from_value::<HybridMatrix>(extra).unwrap(), loaded(1.0, true, "x"), "an unknown key is ignored");
        assert!(serde_json::from_value::<HybridMatrix>(serde_json::json!({ "stability": "1", "attuned": true, "last_line": "x" })).is_err());
    }
}
