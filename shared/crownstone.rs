//! Crownstone set-piece — Slice 11 (v23.2.15)
//!
//! A witnessed stone. Integrity visible. Path stays Unset.
//! Not the Hivelord trilemma, not Brood Spire, not an F-key.
//! Contact: info@Rathor.ai

use serde::{Deserialize, Serialize};

/// Destroy / purify / sabotage stay named and idle. This slice does not fire them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CrownPath {
    #[default]
    Unset,
    Purify,
    Destroy,
    Sabotage,
}

impl CrownPath {
    pub fn label(self) -> &'static str {
        match self {
            CrownPath::Unset => "Unset",
            CrownPath::Purify => "Purify",
            CrownPath::Destroy => "Destroy",
            CrownPath::Sabotage => "Sabotage",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CrownstoneState {
    pub integrity: f32,
    pub owner: Option<String>,
    pub corruption: f32,
    pub path: CrownPath,
    pub witnessed: bool,
    pub last_line: String,
}

impl Default for CrownstoneState {
    fn default() -> Self {
        Self {
            integrity: 1.0,
            owner: None,
            corruption: 0.0,
            path: CrownPath::Unset,
            witnessed: false,
            last_line: String::new(),
        }
    }
}

impl CrownstoneState {
    pub fn reveal(&mut self) {
        if self.last_line.is_empty() {
            self.last_line = "Crownstone · integrity 1 · path Unset · E Witness".into();
        }
    }

    /// See the stone. Does not pick a path. Does not fire a kill.
    pub fn witness(&mut self) -> &'static str {
        if self.witnessed {
            return "idle";
        }
        self.witnessed = true;
        self.last_line = "The stone is seen — path waits · integrity 1 · no owner".into();
        "witnessed"
    }

    pub fn slab_line(&self) -> String {
        if self.last_line.is_empty() {
            "Crownstone · integrity 1 · path Unset · E Witness".into()
        } else {
            self.last_line.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_path_is_unset() {
        let c = CrownstoneState::default();
        assert_eq!(c.path, CrownPath::Unset);
        assert!(!c.witnessed);
        assert_eq!(c.integrity, 1.0);
        assert!(c.owner.is_none());
        assert_eq!(c.corruption, 0.0);
        let blob = format!("{c:?}");
        assert!(!blob.to_lowercase().contains("hivelord"));
    }

    #[test]
    fn witness_once_leaves_path_unset() {
        let mut c = CrownstoneState::default();
        c.reveal();
        assert_eq!(c.witness(), "witnessed");
        assert!(c.witnessed);
        assert_eq!(c.path, CrownPath::Unset);
        assert_eq!(c.witness(), "idle");
        assert!(c.last_line.contains("path waits"));
    }

    // CROWNSTONE-EDGE-TESTS-1 (Lane B, tests only): the exact default, the witness-once gate, what a witness
    // may and may not change, exact lines, the four path names and the save shape. Path stays Unset throughout.

    const CS_OPEN: &str = "Crownstone · integrity 1 · path Unset · E Witness";
    const CS_SEEN: &str = "The stone is seen — path waits · integrity 1 · no owner";
    const CS_PATHS: [CrownPath; 4] = [CrownPath::Unset, CrownPath::Purify, CrownPath::Destroy, CrownPath::Sabotage];

    fn cs_loaded(path: CrownPath) -> CrownstoneState {
        CrownstoneState { integrity: 0.5, owner: Some("Mira".into()), corruption: 0.25, path, witnessed: false, last_line: "kept".into() }
    }

    #[test]
    fn cs1_default_and_the_open_line() {
        assert_eq!(CrownstoneState::default(), CrownstoneState { integrity: 1.0, owner: None, corruption: 0.0, path: CrownPath::Unset, witnessed: false, last_line: String::new() });
        assert_eq!(CrownPath::default(), CrownPath::Unset);
        let mut c = CrownstoneState::default();
        assert_eq!((c.slab_line().as_str(), c.last_line.as_str()), (CS_OPEN, ""), "an empty line reads the open copy without storing it");
        c.reveal();
        assert_eq!(c.last_line, CS_OPEN);
        let before = c.clone();
        c.reveal();
        assert_eq!(c, before, "reveal twice is the same");
        let mut kept = cs_loaded(CrownPath::Unset);
        kept.reveal();
        assert_eq!((kept.last_line.as_str(), kept.slab_line().as_str()), ("kept", "kept"), "reveal never overwrites a line");
    }

    #[test]
    fn cs2_witness_works_once_and_a_refusal_changes_nothing() {
        let mut c = CrownstoneState::default();
        assert_eq!(c.witness(), "witnessed");
        assert_eq!(c, CrownstoneState { witnessed: true, last_line: CS_SEEN.into(), ..Default::default() }, "a witness sets the flag and the line and nothing else");
        for _ in 0..3 {
            let before = c.clone();
            assert_eq!(c.witness(), "idle");
            assert_eq!(c, before, "a repeat witness is the same refusal");
        }
        let mut loaded = CrownstoneState { witnessed: true, ..cs_loaded(CrownPath::Unset) };
        let before = loaded.clone();
        assert_eq!((loaded.witness(), &loaded), ("idle", &before), "a loaded witnessed stone is never re-witnessed");
    }

    #[test]
    fn cs3_a_witness_never_picks_a_path_or_touches_the_stone() {
        for path in CS_PATHS {
            let mut c = cs_loaded(path);
            assert_eq!(c.witness(), "witnessed", "{path:?}");
            let want = CrownstoneState { witnessed: true, last_line: CS_SEEN.into(), ..cs_loaded(path) };
            assert_eq!(c, want, "{path:?}: path, integrity, owner and corruption are exactly as loaded");
        }
        let mut c = CrownstoneState::default();
        c.reveal();
        c.witness();
        assert_eq!((c.path, c.integrity, c.corruption, c.owner.is_none()), (CrownPath::Unset, 1.0, 0.0, true), "the walk reveal then witness leaves the path Unset");
        let mut after = c.clone();
        after.reveal();
        assert_eq!((after.last_line.as_str(), after.slab_line().as_str()), (CS_SEEN, CS_SEEN), "reveal after a witness keeps the seen line");
    }

    #[test]
    fn cs4_path_names_labels_and_wire_names() {
        for (p, label) in CS_PATHS.into_iter().zip(["Unset", "Purify", "Destroy", "Sabotage"]) {
            assert_eq!(p.label(), label);
            assert_eq!(serde_json::to_string(&p).unwrap(), format!("\"{label}\""), "the wire name is the label");
            assert_eq!(serde_json::from_str::<CrownPath>(&format!("\"{label}\"")).unwrap(), p);
        }
        for bad in ["\"unset\"", "\"Hivelord\"", "\"\"", "0"] {
            assert!(serde_json::from_str::<CrownPath>(bad).is_err(), "{bad}");
        }
        let labels: std::collections::BTreeSet<_> = CS_PATHS.iter().map(|p| p.label()).collect();
        assert_eq!(labels.len(), 4, "four distinct labels");
    }

    #[test]
    fn cs5_every_shipped_line_is_honest_and_names_no_fired_path() {
        for line in [CS_OPEN, CS_SEEN] {
            let low = line.to_lowercase();
            for bad in ["hivelord", "brood", "kill", "destroy", "purify", "sabotage", "dps", "gold", "f-key", "damage"] { assert!(!low.contains(bad), "{line}: {bad}"); }
        }
        assert!(CS_OPEN.contains("E Witness") && CS_OPEN.contains("path Unset"));
        assert!(CS_SEEN.contains("path waits"));
        let blob = format!("{:?}", CrownstoneState::default()).to_lowercase();
        assert!(!blob.contains("hivelord") && !blob.contains("brood"));
    }

    #[test]
    fn cs6_save_shape_round_trips_and_every_field_is_required() {
        let mut c = cs_loaded(CrownPath::Purify);
        c.witness();
        let v = serde_json::to_value(&c).unwrap();
        let mut keys: Vec<&str> = v.as_object().unwrap().keys().map(|k| k.as_str()).collect();
        keys.sort();
        assert_eq!(keys, ["corruption", "integrity", "last_line", "owner", "path", "witnessed"]);
        assert_eq!((v["path"].as_str(), v["owner"].as_str(), v["witnessed"].as_bool()), (Some("Purify"), Some("Mira"), Some(true)));
        assert_eq!(serde_json::from_value::<CrownstoneState>(v.clone()).unwrap(), c);
        assert_eq!(serde_json::to_value(CrownstoneState::default()).unwrap()["owner"], serde_json::Value::Null, "no owner saves as null");
        for k in keys {
            let mut cut = v.clone();
            cut.as_object_mut().unwrap().remove(k);
            let loads = serde_json::from_value::<CrownstoneState>(cut).is_ok();
            assert_eq!(loads, k == "owner", "{k}: only the Option can be left out");
        }
    }
}
