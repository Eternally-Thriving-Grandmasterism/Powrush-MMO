//! War week — Slice 9 (v23.2.13)
//!
//! Score = tons delivered + nodes restored. Not loot. Not lethal.
//! Declared hex stays Frontier jurisdiction. Local graph.
//! Contact: info@Rathor.ai

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct WarWeek {
    pub declared: bool,
    pub tons: f32,
    pub restored: u32,
    pub last_line: String,
}

impl WarWeek {
    pub fn score(&self) -> f32 {
        self.tons + self.restored as f32
    }

    pub fn declare(&mut self) -> &'static str {
        if self.declared {
            return "idle";
        }
        self.declared = true;
        self.last_line = "War week declared — score is tons plus restored nodes".into();
        "declared"
    }

    /// Ingest from the living graph: logi crates are tons, mend is restored.
    pub fn ingest(&mut self, tons: f32, restored: u32) {
        self.tons = tons;
        self.restored = restored;
        if self.declared {
            self.last_line = self.line();
        }
    }

    pub fn line(&self) -> String {
        if !self.declared {
            return "Tab Chart · declare War week (tons + restored, not loot)".into();
        }
        format!(
            "War week · {:.0} tons · {} restored · score {:.0} · hex gone green",
            self.tons,
            self.restored,
            self.score()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn score_is_tons_plus_restored() {
        let mut w = WarWeek::default();
        assert_eq!(w.declare(), "declared");
        w.ingest(3.0, 2);
        assert_eq!(w.score(), 5.0);
        assert!(w.line().contains("3 tons"));
        assert!(w.line().contains("2 restored"));
        assert!(!w.line().to_lowercase().contains("kill"));
        assert!(!w.line().to_lowercase().contains("loot"));
    }

    #[test]
    fn undeclared_has_zero_score() {
        let w = WarWeek::default();
        assert!(!w.declared);
        assert_eq!(w.score(), 0.0);
    }

    // WAR-WEEK-EDGE-TESTS-1 (Lane B, tests only): the declare-once gate, ingest overwriting rather than adding,
    // when the line is stored, exact line text and its rounding, score arithmetic and the save shape.

    const WW_TAB: &str = "Tab Chart · declare War week (tons + restored, not loot)";
    const WW_DECLARED: &str = "War week declared — score is tons plus restored nodes";

    fn ww_up(tons: f32, restored: u32) -> WarWeek { WarWeek { declared: true, tons, restored, last_line: String::new() } }

    #[test]
    fn ww1_declare_works_once_and_a_refusal_changes_nothing() {
        let mut w = WarWeek { tons: 4.0, restored: 2, ..Default::default() };
        assert_eq!(w.declare(), "declared");
        assert_eq!(w, WarWeek { declared: true, tons: 4.0, restored: 2, last_line: WW_DECLARED.into() }, "declaring touches only the flag and the line");
        w.ingest(9.0, 1);
        let before = w.clone();
        for _ in 0..3 {
            assert_eq!(w.declare(), "idle");
            assert_eq!(w, before, "a second declare keeps the progress line, not the declare line");
        }
        let mut early = WarWeek { declared: true, last_line: "kept".into(), ..Default::default() };
        assert_eq!((early.declare(), early.last_line.as_str()), ("idle", "kept"), "a loaded declared week is never re-declared");
    }

    #[test]
    fn ww2_ingest_overwrites_and_stores_the_line_only_once_declared() {
        let mut w = WarWeek::default();
        w.ingest(3.0, 2);
        assert_eq!((w.tons, w.restored, w.last_line.as_str(), w.declared), (3.0, 2, "", false), "an undeclared week keeps the numbers but writes no line");
        assert_eq!(w.line(), WW_TAB, "and still shows the declare prompt");
        assert_eq!(w.declare(), "declared");
        assert_eq!((w.tons, w.restored, w.last_line.as_str()), (3.0, 2, WW_DECLARED), "declaring does not rewrite the numbers into the line");
        w.ingest(1.0, 0);
        assert_eq!((w.tons, w.restored), (1.0, 0), "ingest replaces, never adds, and may go down");
        assert_eq!(w.last_line, w.line());
        assert_eq!(w.last_line, "War week · 1 tons · 0 restored · score 1 · hex gone green");
        w.ingest(1.0, 0);
        assert_eq!(w.last_line, w.line(), "re-ingesting the same numbers is stable");
    }

    #[test]
    fn ww3_score_is_the_plain_f32_sum() {
        for (t, r, want) in [(0.0f32, 0u32, 0.0f32), (0.5, 3, 3.5), (3.0, 2, 5.0), (0.25, 0, 0.25), (1e6, 1, 1_000_001.0)] {
            assert_eq!(ww_up(t, r).score(), want, "{t} + {r}");
            assert_eq!(WarWeek { declared: false, ..ww_up(t, r) }.score(), want, "the score does not depend on declaring");
        }
        assert_eq!(ww_up(0.0, u32::MAX).score(), u32::MAX as f32, "restored converts to f32 (rounded up at the top, no overflow)");
        assert_eq!(ww_up(f32::MAX, 5).score(), f32::MAX, "a huge tons value swallows the count");
        assert_eq!(ww_up(f32::INFINITY, 1).score(), f32::INFINITY);
        assert_eq!(ww_up(-5.0, 2).score(), -3.0, "negative tons are taken as given (current behaviour)");
    }

    #[test]
    fn ww4_the_declared_line_is_exact_and_rounds_each_number_alone() {
        assert_eq!(ww_up(3.0, 2).line(), "War week · 3 tons · 2 restored · score 5 · hex gone green");
        assert_eq!(ww_up(0.0, 0).line(), "War week · 0 tons · 0 restored · score 0 · hex gone green", "the hex line shows even with nothing done");
        assert_eq!(ww_up(1234567.0, 7).line(), "War week · 1234567 tons · 7 restored · score 1234574 · hex gone green");
        assert_eq!(ww_up(0.4, 0).line(), "War week · 0 tons · 0 restored · score 0 · hex gone green");
        assert_eq!(ww_up(0.6, 0).line(), "War week · 1 tons · 0 restored · score 1 · hex gone green");
        assert_eq!(ww_up(0.4, 1).line(), "War week · 0 tons · 1 restored · score 1 · hex gone green", "score 1.4 shows as 1");
        assert_eq!(ww_up(2.5, 1).line(), "War week · 2 tons · 1 restored · score 4 · hex gone green", "tons 2.5 shows 2 and score 3.5 shows 4: the shown parts do not add up (current behaviour)");
        assert_eq!(ww_up(u32::MAX as f32, 0).line().split(" · ").nth(1), Some("4294967296 tons"));
        for t in [0.0f32, 3.0] { assert_eq!(WarWeek { declared: false, ..ww_up(t, 9) }.line(), WW_TAB, "undeclared always shows the prompt"); }
    }

    #[test]
    fn ww5_every_line_is_honest_and_not_loot() {
        let mut w = WarWeek::default();
        let mut lines = vec![w.line()];
        w.declare();
        lines.push(w.last_line.clone());
        for (t, r) in [(0.0, 0), (3.0, 2), (1e9, u32::MAX)] { w.ingest(t, r); lines.push(w.last_line.clone()); }
        assert!(lines.iter().all(|l| !l.is_empty()));
        for l in &lines {
            let low = l.to_lowercase();
            for bad in ["kill", "lethal", "gold", "dps", "damage", "death", "reward", "prize"] { assert!(!low.contains(bad), "{l}: {bad}"); }
        }
        assert!(lines[0].contains("not loot"), "the prompt says what the score is not");
    }

    #[test]
    fn ww6_save_shape_round_trips_and_every_field_is_required() {
        let mut w = WarWeek::default();
        w.declare();
        w.ingest(2.5, 4);
        let v = serde_json::to_value(&w).unwrap();
        let mut keys: Vec<&str> = v.as_object().unwrap().keys().map(|k| k.as_str()).collect();
        keys.sort();
        assert_eq!(keys, ["declared", "last_line", "restored", "tons"]);
        assert_eq!(serde_json::from_value::<WarWeek>(v.clone()).unwrap(), w);
        assert_eq!(serde_json::from_str::<WarWeek>(&serde_json::to_string(&w).unwrap()).unwrap(), w);
        for k in keys {
            let mut cut = v.clone();
            cut.as_object_mut().unwrap().remove(k);
            assert!(serde_json::from_value::<WarWeek>(cut).is_err(), "{k} is required");
        }
        assert_eq!(WarWeek::default(), WarWeek { declared: false, tons: 0.0, restored: 0, last_line: String::new() });
    }
}
