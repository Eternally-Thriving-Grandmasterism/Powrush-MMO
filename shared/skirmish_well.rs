//! Skirmish well — Slice 15 (v23.2.22)
//!
//! Practice travelers hold the first well. E contests. Dawn after loss.
//! Mercy aftercare. No corpse-grey. No F-key. Contact: info@Rathor.ai

use serde::{Deserialize, Serialize};

/// Same three anchors the harvest nodes and practice travelers already use.
pub const WELL_ANCHORS: [(f32, f32, f32); 3] = [
    (3.6, 0.55, 0.0),
    (-2.4, 0.55, 3.1),
    (1.2, 0.55, -3.4),
];

pub const CONTEST_REACH: f32 = 2.4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum WellHold {
    #[default]
    Traveler,
    Human,
    Aftercare,
}

impl WellHold {
    pub fn label(self) -> &'static str {
        match self {
            WellHold::Traveler => "Mira holds",
            WellHold::Human => "yours",
            WellHold::Aftercare => "dawn after loss",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SkirmishWell {
    pub index: usize,
    pub hold: WellHold,
    pub wins: u32,
    pub losses: u32,
    pub last_line: String,
}

impl Default for SkirmishWell {
    fn default() -> Self {
        Self {
            index: 0,
            hold: WellHold::Traveler,
            wins: 0,
            losses: 0,
            last_line: String::new(),
        }
    }
}

impl SkirmishWell {
    pub fn reveal(&mut self) {
        if self.last_line.is_empty() {
            self.last_line = "Well · Mira holds · E Contest".into();
        }
    }

    pub fn wants_interact(&self) -> bool {
        matches!(self.hold, WellHold::Traveler | WellHold::Aftercare)
    }

    pub fn contest(&mut self) -> &'static str {
        if self.hold != WellHold::Traveler {
            return "idle";
        }
        self.hold = WellHold::Human;
        self.wins = self.wins.saturating_add(1);
        self.last_line = "The well is yours — Mira stepped back".into();
        "won"
    }

    pub fn traveler_answers(&mut self) -> &'static str {
        if self.hold != WellHold::Human {
            return "idle";
        }
        self.hold = WellHold::Aftercare;
        self.losses = self.losses.saturating_add(1);
        self.last_line = "Dawn after loss — you still walk · E Rise".into();
        "lost"
    }

    pub fn dawn(&mut self) -> &'static str {
        if self.hold != WellHold::Aftercare {
            return "idle";
        }
        self.hold = WellHold::Traveler;
        self.last_line = "Dawn — Mira holds the well again · E Contest".into();
        "dawn"
    }

    pub fn act(&mut self) -> &'static str {
        match self.hold {
            WellHold::Traveler => self.contest(),
            WellHold::Aftercare => self.dawn(),
            WellHold::Human => "idle",
        }
    }

    pub fn slab_line(&self) -> String {
        if self.last_line.is_empty() {
            "Well · Mira holds · E Contest".into()
        } else {
            self.last_line.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contest_win_then_dawn_after_loss() {
        let mut w = SkirmishWell::default();
        assert_eq!(w.hold, WellHold::Traveler);
        assert_eq!(w.contest(), "won");
        assert_eq!(w.hold, WellHold::Human);
        assert_eq!(w.traveler_answers(), "lost");
        assert_eq!(w.hold, WellHold::Aftercare);
        assert!(w.last_line.contains("Dawn"));
        assert!(!w.last_line.to_lowercase().contains("corpse"));
        assert_eq!(w.dawn(), "dawn");
        assert_eq!(w.hold, WellHold::Traveler);
    }

    #[test]
    fn no_f_key_and_anchors_match_hour() {
        let w = SkirmishWell::default();
        let blob = format!("{w:?}").to_lowercase();
        assert!(!blob.contains("f-key"));
        assert_eq!(WELL_ANCHORS[0], (3.6, 0.55, 0.0));
        assert_eq!(WELL_ANCHORS.len(), 3);
    }

    // SKIRMISH-WELL-EDGE-TESTS-1 (Lane B, tests only): the whole hold transition table, counters and their
    // saturation, refused calls changing nothing, exact shipped lines, the act dispatch, anchors and the save shape.

    const SW_OPEN: &str = "Well · Mira holds · E Contest";
    const SW_WON: &str = "The well is yours — Mira stepped back";
    const SW_LOST: &str = "Dawn after loss — you still walk · E Rise";
    const SW_DAWN: &str = "Dawn — Mira holds the well again · E Contest";
    const SW_HOLDS: [WellHold; 3] = [WellHold::Traveler, WellHold::Human, WellHold::Aftercare];

    fn sw_at(hold: WellHold) -> SkirmishWell { SkirmishWell { index: 2, hold, wins: 5, losses: 7, last_line: "kept".into() } }

    #[test]
    fn sw1_each_call_works_from_exactly_one_hold_and_refuses_the_rest() {
        // (call, hold it works from, result, hold after)
        type Call = fn(&mut SkirmishWell) -> &'static str;
        let table: [(&str, Call, WellHold, &str, WellHold); 3] = [
            ("contest", SkirmishWell::contest, WellHold::Traveler, "won", WellHold::Human),
            ("traveler_answers", SkirmishWell::traveler_answers, WellHold::Human, "lost", WellHold::Aftercare),
            ("dawn", SkirmishWell::dawn, WellHold::Aftercare, "dawn", WellHold::Traveler),
        ];
        for (name, call, from, said, to) in table {
            for hold in SW_HOLDS {
                let (mut w, before) = (sw_at(hold), sw_at(hold));
                let got = call(&mut w);
                if hold == from {
                    assert_eq!((got, w.hold), (said, to), "{name} from {hold:?}");
                } else {
                    assert_eq!((got, &w), ("idle", &before), "{name} from {hold:?}: refused, nothing changes at all");
                }
            }
        }
    }

    #[test]
    fn sw2_counters_move_only_on_their_own_turn_and_saturate() {
        let mut w = SkirmishWell::default();
        for round in 1..=3u32 {
            assert_eq!(w.contest(), "won");
            assert_eq!((w.wins, w.losses), (round, round - 1), "a win counts once, before the answer");
            assert_eq!(w.traveler_answers(), "lost");
            assert_eq!((w.wins, w.losses), (round, round));
            w.dawn();
            assert_eq!((w.wins, w.losses, w.hold), (round, round, WellHold::Traveler), "dawn counts nothing");
        }
        let mut top = SkirmishWell { wins: u32::MAX, losses: u32::MAX, ..Default::default() };
        assert_eq!(top.contest(), "won");
        assert_eq!(top.traveler_answers(), "lost");
        assert_eq!((top.wins, top.losses, top.hold), (u32::MAX, u32::MAX, WellHold::Aftercare), "counters saturate, never wrap to 0");
        let mut near = SkirmishWell { wins: u32::MAX - 1, ..Default::default() };
        near.contest();
        assert_eq!(near.wins, u32::MAX);
    }

    #[test]
    fn sw3_every_shipped_line_is_exact_and_refusals_keep_the_line() {
        let mut w = SkirmishWell::default();
        assert_eq!((w.slab_line().as_str(), w.last_line.as_str()), (SW_OPEN, ""), "an empty line reads the open copy without storing it");
        w.reveal();
        assert_eq!(w.last_line, SW_OPEN);
        let mut kept = sw_at(WellHold::Traveler);
        kept.reveal();
        assert_eq!(kept.last_line, "kept", "reveal never overwrites a line");
        assert_eq!(kept.slab_line(), "kept");
        let mut seen = vec![SW_OPEN.to_string()];
        for (step, want) in [(SkirmishWell::contest as fn(&mut SkirmishWell) -> &'static str, SW_WON), (SkirmishWell::traveler_answers, SW_LOST), (SkirmishWell::dawn, SW_DAWN)] {
            step(&mut w);
            assert_eq!((w.last_line.as_str(), w.slab_line().as_str()), (want, want));
            seen.push(want.to_string());
            let again = w.clone();
            let refused = [SkirmishWell::traveler_answers as fn(&mut SkirmishWell) -> &'static str, SkirmishWell::dawn, SkirmishWell::contest]
                .iter().map(|f| { let mut c = again.clone(); (f(&mut c), c == again) }).filter(|(r, _)| *r == "idle").count();
            assert_eq!(refused, 2, "from each hold exactly two of the three calls are refused");
        }
        assert_eq!([WellHold::Traveler.label(), WellHold::Human.label(), WellHold::Aftercare.label()], ["Mira holds", "yours", "dawn after loss"]);
        for line in seen {
            let low = line.to_lowercase();
            for bad in ["corpse", "f-key", "gold", "kill", "dps", "death", "dead"] { assert!(!low.contains(bad), "{line}: {bad}"); }
        }
    }

    #[test]
    fn sw4_act_is_contest_or_dawn_and_wants_interact_matches_it() {
        for hold in SW_HOLDS {
            let (mut a, mut c, mut d) = (sw_at(hold), sw_at(hold), sw_at(hold));
            let (got, want) = (a.act(), match hold { WellHold::Traveler => c.contest(), WellHold::Aftercare => d.dawn(), WellHold::Human => "idle" });
            assert_eq!(got, want, "{hold:?}");
            assert_eq!(a, match hold { WellHold::Traveler => c, WellHold::Aftercare => d, WellHold::Human => sw_at(hold) }, "{hold:?}: act changes exactly what its call changes");
            assert_eq!(sw_at(hold).wants_interact(), hold != WellHold::Human, "{hold:?}: E is live unless you hold the well");
            assert_eq!(sw_at(hold).wants_interact(), sw_at(hold).act() != "idle", "{hold:?}: E is live exactly when act does something");
        }
        let mut w = SkirmishWell::default();
        let path: Vec<&str> = (0..4).map(|_| w.act()).collect();
        assert_eq!(path, ["won", "idle", "idle", "idle"], "act alone cannot answer for the traveler: you hold until Mira does");
    }

    #[test]
    fn sw5_defaults_index_and_anchors() {
        assert_eq!(SkirmishWell::default(), SkirmishWell { index: 0, hold: WellHold::Traveler, wins: 0, losses: 0, last_line: String::new() });
        assert_eq!(WellHold::default(), WellHold::Traveler);
        let mut w = sw_at(WellHold::Traveler);
        w.contest();
        w.traveler_answers();
        w.dawn();
        assert_eq!(w.index, 2, "no transition moves the index");
        assert_eq!(CONTEST_REACH, 2.4);
        assert_eq!(WELL_ANCHORS, [(3.6, 0.55, 0.0), (-2.4, 0.55, 3.1), (1.2, 0.55, -3.4)]);
        for (i, a) in WELL_ANCHORS.iter().enumerate() {
            for b in &WELL_ANCHORS[i + 1..] {
                let d = ((a.0 - b.0).powi(2) + (a.2 - b.2).powi(2)).sqrt();
                assert!(d > CONTEST_REACH, "two wells are never one contest apart: {a:?} {b:?}");
            }
        }
    }

    #[test]
    fn sw6_save_shape_round_trips_and_every_field_is_required() {
        let mut w = SkirmishWell { index: 1, ..Default::default() };
        w.contest();
        let v = serde_json::to_value(&w).unwrap();
        assert_eq!(v, serde_json::json!({"index": 1, "hold": "Human", "wins": 1, "losses": 0, "last_line": SW_WON}));
        assert_eq!(serde_json::from_value::<SkirmishWell>(v.clone()).unwrap(), w);
        for k in ["index", "hold", "wins", "losses", "last_line"] {
            let mut cut = v.clone();
            cut.as_object_mut().unwrap().remove(k);
            assert!(serde_json::from_value::<SkirmishWell>(cut).is_err(), "{k} is required");
        }
        for (h, n) in SW_HOLDS.into_iter().zip(["Traveler", "Human", "Aftercare"]) {
            assert_eq!(serde_json::to_string(&h).unwrap(), format!("\"{n}\""));
        }
        let mut bad = v;
        bad["hold"] = serde_json::json!("Mira");
        assert!(serde_json::from_value::<SkirmishWell>(bad).is_err());
    }
}
