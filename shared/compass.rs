//! Compass tells — Slice 14 (v23.2.18)
//!
//! Live W at 20 and 60. Peace is silent 0. UI never shows the formula.
//! Contact: info@Rathor.ai

use crate::space_law::{HexFlag, WarrantWeight};

/// Climate tell. None in Peace. None below 20.
pub fn tell(weight: &WarrantWeight, hex: HexFlag) -> Option<&'static str> {
    if hex == HexFlag::Peace {
        return None;
    }
    let w = weight.live(hex);
    if w >= 60.0 {
        Some("Compass · 60 — the air thickens")
    } else if w >= 20.0 {
        Some("Compass · 20 — a cited wind")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peace_is_silent() {
        let mut w = WarrantWeight::default();
        w.x = 40.0;
        assert_eq!(tell(&w, HexFlag::Peace), None);
    }

    #[test]
    fn twenty_and_sixty() {
        let mut w = WarrantWeight::default();
        w.x = 10.0; // 2.00 * 10 = 20
        assert_eq!(tell(&w, HexFlag::Frontier), Some("Compass · 20 — a cited wind"));
        w.x = 30.0; // 60
        assert_eq!(tell(&w, HexFlag::Frontier), Some("Compass · 60 — the air thickens"));
        w.x = 0.0;
        assert_eq!(tell(&w, HexFlag::Frontier), None);
    }

    // COMPASS-EDGE-TESTS-1 (Lane B, tests only): Peace silence against any weight, the inclusive 20 and 60 edges
    // down to one float step either side, every non-Peace hex reading the same, the order of the two tells,
    // the offsets that pull a tell down, and the exact shipped lines. 20 and 60 are COUNCIL CHOICE thresholds.

    use crate::space_law::WarrantBand;

    const CITED: Option<&str> = Some("Compass · 20 — a cited wind");
    const THICK: Option<&str> = Some("Compass · 60 — the air thickens");
    const LIVE_HEXES: [HexFlag; 3] = [HexFlag::Frontier, HexFlag::War, HexFlag::ContestableCharter];

    fn up(x: f32) -> f32 { f32::from_bits(x.to_bits() + 1) }
    fn down(x: f32) -> f32 { f32::from_bits(x.to_bits() - 1) }
    fn wx(x: f32) -> WarrantWeight { WarrantWeight { x, ..WarrantWeight::default() } }

    #[test]
    fn cp1_peace_is_silent_whatever_the_weight() {
        for w in [WarrantWeight::default(), wx(10.0), wx(30.0), wx(1.0e9), wx(f32::INFINITY), WarrantWeight { h: 500.0, i: 500.0, c: 500.0, f: 500.0, x: 500.0, ..WarrantWeight::default() }] {
            assert_eq!(tell(&w, HexFlag::Peace), None, "{w:?}");
        }
        assert_eq!(tell(&wx(30.0), HexFlag::Frontier), THICK, "the same weight outside Peace is loud");
    }

    #[test]
    fn cp2_twenty_and_sixty_are_inclusive_and_exact_to_one_float_step() {
        for hex in LIVE_HEXES {
            assert_eq!(tell(&wx(down(10.0)), hex), None, "just under 20 is silent in {hex:?}");
            assert_eq!(tell(&wx(10.0), hex), CITED, "20 itself speaks");
            assert_eq!(tell(&wx(up(10.0)), hex), CITED);
            assert_eq!(tell(&wx(down(30.0)), hex), CITED, "just under 60 is still the cited wind");
            assert_eq!(tell(&wx(30.0), hex), THICK, "60 itself is the louder tell");
            assert_eq!(tell(&wx(up(30.0)), hex), THICK);
            assert_eq!(tell(&wx(1.0e9), hex), THICK);
            assert_eq!(tell(&wx(f32::INFINITY), hex), THICK);
        }
    }

    #[test]
    fn cp3_every_live_hex_reads_the_same_and_the_tell_follows_live_w() {
        for x in [0.0, 5.0, 9.99, 10.0, 14.0, 29.9, 30.0, 45.0] {
            let w = wx(x);
            let want = if w.live(HexFlag::Frontier) >= 60.0 { THICK } else if w.live(HexFlag::Frontier) >= 20.0 { CITED } else { None };
            for hex in LIVE_HEXES { assert_eq!(tell(&w, hex), want, "x {x} {hex:?}"); }
        }
        let mut first_cited = None;
        let mut first_thick = None;
        let mut last = 0;
        for k in 0..=80 {
            let t = tell(&wx(k as f32 * 0.5), HexFlag::War);
            let rank = if t == THICK { 2 } else if t == CITED { 1 } else { 0 };
            assert!(rank >= last, "the tell never goes quieter as the weight rises (step {k})");
            last = rank;
            if rank >= 1 && first_cited.is_none() { first_cited = Some(k as f32 * 0.5); }
            if rank == 2 && first_thick.is_none() { first_thick = Some(k as f32 * 0.5); }
        }
        assert_eq!((first_cited, first_thick), (Some(10.0), Some(30.0)));
    }

    #[test]
    fn cp4_offsets_pull_the_tell_down_and_a_negative_sum_is_silent() {
        let base = wx(30.0);
        assert_eq!(tell(&base, HexFlag::Frontier), THICK);
        assert_eq!(tell(&WarrantWeight { repair: 100.0, ..base }, HexFlag::Frontier), CITED, "60 less 40 is exactly 20");
        for w in [WarrantWeight { repair: 30.0, ..base }, WarrantWeight { return_cargo: 40.0, ..base }, WarrantWeight { council: 60.0, ..base }, WarrantWeight { tend_spill: 80.0, ..base }] {
            assert_ne!(tell(&w, HexFlag::Frontier), THICK, "{w:?}: each offset can bring 60 down");
        }
        for w in [WarrantWeight { repair: 1.0e6, ..base }, WarrantWeight { repair: 5.0, ..WarrantWeight::default() }, WarrantWeight { x: -50.0, ..WarrantWeight::default() }] {
            assert_eq!(tell(&w, HexFlag::War), None, "{w:?}: live W never goes below 0, so nothing speaks");
        }
        let one_of_each = WarrantWeight { h: 20.0, i: 20.0, c: 20.0, f: 20.0, x: 10.0, ..WarrantWeight::default() };
        assert_eq!(tell(&one_of_each, HexFlag::Frontier), THICK, "every offender adds to the one live W");
    }

    #[test]
    fn cp5_a_nan_component_reads_as_silence_and_the_tell_is_pure() {
        for w in [wx(f32::NAN), WarrantWeight { h: f32::NAN, x: 30.0, ..WarrantWeight::default() }] {
            assert_eq!(w.live(HexFlag::Frontier), 0.0, "NaN raw is floored to 0 by max");
            assert_eq!(tell(&w, HexFlag::Frontier), None);
        }
        let w = wx(30.0);
        let copy = w;
        assert_eq!((tell(&w, HexFlag::War), tell(&w, HexFlag::War)), (THICK, THICK), "same answer twice");
        assert_eq!(w, copy, "the weight is only read");
    }

    #[test]
    fn cp6_exact_lines_and_they_never_show_the_formula() {
        for (line, other) in [(CITED.unwrap(), "60"), (THICK.unwrap(), "20")] {
            assert!(line.starts_with("Compass · "), "{line}");
            assert!(!line.contains(other), "{line}: a line names only its own threshold");
            let lower = line.to_lowercase();
            for bad in ["w =", "w=", "warrant", "weight", "formula", "0.55", "2.00", "kill", "dps", "damage", "f-key", "hivelord"] {
                assert!(!lower.contains(bad), "{line}: {bad}");
            }
            assert_eq!(line.chars().filter(|c| c.is_ascii_digit()).count(), 2, "{line}: only the threshold digits");
        }
        assert_eq!(WarrantBand::from_weight(wx(10.0).live(HexFlag::Frontier)), WarrantBand::Cited, "the 20 tell lines up with the Cited band");
    }
}
