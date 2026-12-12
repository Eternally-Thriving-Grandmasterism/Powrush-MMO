//! Pause / Ledger face — S3 (v23.2.52) + stranger-pass wait line (v23.2.61)
//!
//! House name · seals (when dressed) · week tons + restored · lethal only if declared.
//! Shown on I (satchel) and/or L (Ledger sash) — and Q plate reuses seal caption.
//! No second HUD.
//! Before charter / Bind-only pre-Settled: never a blank panel — wait line.
//! No talent tree · no peer count · no fake online.
//! Contact: info@Rathor.ai

use crate::house_name::{HouseName, UNNAMED};
use crate::week_audit::WeekAudit;

/// Same clause standing uses when lethal is already declared.
pub const LETHAL_DECLARED_LINE: &str = "lethal is declared — the hex will remember";

/// L1 hex sign (Settings / Q / Ledger confirm). Not a weapon. Default off.
pub const HEX_ADMITS_HARM: &str = "this hex admits harm";

/// Confirm row while Settled + book and still off.
pub const HEX_ADMITS_HARM_OFF: &str = "this hex admits harm · off";

/// Pre-charter L press — honest refuse, never blank.
pub const NOT_YOUR_CHARTER: &str = "Not your charter";

/// House bill prefix on the Ledger plate. Deliberately not the "this week"
/// wording: a reader must be able to tell the summed House bill from the
/// single yard they are standing in.
pub const HOUSE_WEEK_PREFIX: &str = "House week";

/// Bind-only / pre-Settled L press — ledger not yours yet.
pub const LEDGER_WAITS: &str = "the ledger waits";

/// Compose the Pause/Ledger face lines (house · week · optional lethal).
pub fn face_lines(house_display: &str, week: &WeekAudit, declared_lethal: bool) -> String {
    let house = {
        let t = house_display.trim();
        if t.is_empty() {
            UNNAMED
        } else {
            t
        }
    };
    let mut out = String::new();
    out.push_str(house);
    out.push('\n');
    out.push_str(&house_week_line(week));
    if declared_lethal {
        out.push('\n');
        out.push_str(LETHAL_DECLARED_LINE);
    }
    out
}

/// Face from persisted HouseName + week audit + lethal flag.
/// When seals resolved, inserts Seal · … (heritage string) under the house name.
/// Week line is the House bill ("House week"), not the yard slab ("this week").
pub fn face_from(house: &HouseName, week: &WeekAudit, declared_lethal: bool) -> String {
    let mut out = String::new();
    out.push_str(house.display_name());
    if let Some(dress) = house.dress_line_for_plate() {
        out.push('\n');
        out.push_str(&dress);
    }
    out.push('\n');
    out.push_str(&house_week_line(week));
    if declared_lethal {
        out.push('\n');
        out.push_str(LETHAL_DECLARED_LINE);
    }
    out
}

/// One House bill: tons and restored added across the rooms that persist a
/// week. Speech only — summing never writes a hex.
/// Prefix is House week so a stranger can tell bill from yard slab.
pub fn house_week_line(week: &WeekAudit) -> String {
    let (tons, restored) = week.tons_and_restored();
    format!("{HOUSE_WEEK_PREFIX} · {tons} tons · {restored} restored")
}

/// Seal caption for the Q founding plate (same dress line as Pause face).
pub fn q_plate_seal_line(house: &HouseName) -> Option<String> {
    house.dress_line_for_plate()
}

/// One-line wait copy when L opens before Settled / without charter.
/// Prefer *Not your charter* off-charter; *the ledger waits* once Bind skin is live but unsettled.
pub fn wait_line_before_settled(charter_live: bool) -> &'static str {
    if charter_live {
        LEDGER_WAITS
    } else {
        NOT_YOUR_CHARTER
    }
}

/// Settled + Hour three / book held — the only moment the hex sign may confirm.
pub fn lethal_sign_eligible(settled: bool, book_held: bool) -> bool {
    settled && book_held
}

/// Settings / Q / Ledger confirm row. Wait copy when Settled+book not held.
/// Declared → "this hex admits harm". Else off. Never a combat verb.
pub fn lethal_sign_row(
    settled: bool,
    book_held: bool,
    charter_live: bool,
    declared: bool,
) -> &'static str {
    if !lethal_sign_eligible(settled, book_held) {
        wait_line_before_settled(charter_live)
    } else if declared {
        HEX_ADMITS_HARM
    } else {
        HEX_ADMITS_HARM_OFF
    }
}

/// L sash body: full house+week face when charter skin is live (Bind or Settled);
/// wait line when L opens without charter — never blank.
/// `settled` reserved for callers that want Bind-only wait copy via `wait_line_before_settled`.
pub fn ledger_sash_body(
    charter_live: bool,
    settled: bool,
    house: &HouseName,
    week: &WeekAudit,
    declared_lethal: bool,
) -> String {
    let _ = settled;
    if charter_live {
        face_from(house, week, declared_lethal)
    } else {
        wait_line_before_settled(false).to_string()
    }
}

/// Bind-only / pre-Settled panel body: wait line (never blank) until Settled.
pub fn bind_only_before_settled_body(charter_live: bool, settled: bool) -> Option<&'static str> {
    if settled {
        None
    } else {
        Some(wait_line_before_settled(charter_live))
    }
}

/// Steward-honest: no peer / online / talent / kill / gold / Market chrome.
/// Credit ≠ gold; Market HOLD — bill face is tons + restored only.
pub fn face_is_steward_honest(face: &str) -> bool {
    let low = face.to_lowercase();
    !low.contains("peer")
        && !low.contains("online")
        && !low.contains("players")
        && !low.contains("talent")
        && !low.contains("kill")
        && !low.contains("dps")
        && !low.contains("gold")
        && !low.contains("market")
        && !low.contains("price")
        && !low.contains("sell")
        && !low.contains("ticker")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::house_name::HouseName;
    use crate::week_audit::WeekAudit;

    fn week(tons: u32, restored: u32) -> WeekAudit {
        let mut w = WeekAudit::default();
        w.sync_from_climate(tons, restored);
        w
    }

    #[test]
    fn face_includes_house_and_tons_restored() {
        let mut house = HouseName::default();
        house.confirm("Keep Yard");
        let face = face_from(&house, &week(3, 2), false);
        assert!(face.contains("Keep Yard"), "got {face}");
        assert!(face.contains("3 tons"), "got {face}");
        assert!(face.contains("2 restored"), "got {face}");
        assert!(face.contains(HOUSE_WEEK_PREFIX), "got {face}");
        assert!(!face.contains("this week"), "House bill must not read as yard slab: {face}");
        assert!(!face.contains(LETHAL_DECLARED_LINE));
        assert!(face_is_steward_honest(&face));
    }

    #[test]
    fn unnamed_house_when_skipped() {
        let mut house = HouseName::default();
        house.skip();
        let face = face_from(&house, &week(0, 0), false);
        assert!(face.starts_with(UNNAMED), "got {face}");
        assert!(face.contains("0 tons"));
        assert!(face.contains("0 restored"));
        assert!(!face.contains(LETHAL_DECLARED_LINE));
    }

    #[test]
    fn face_and_q_plate_show_seal_when_dressed() {
        let mut house = HouseName::default();
        house.confirm("Keep Yard");
        house.set_seals(&["well"]);
        house.confirm_seals();
        house.set_heritage("human");
        let face = face_from(&house, &week(1, 0), false);
        assert!(face.contains("Keep Yard"), "got {face}");
        assert!(face.contains("Seal · Well"), "got {face}");
        assert!(face.contains("human"), "got {face}");
        assert!(face.contains("1 tons"), "got {face}");
        assert_eq!(
            q_plate_seal_line(&house).as_deref(),
            Some("Seal · Well · human")
        );
        assert!(face_is_steward_honest(&face));
    }

    #[test]
    fn lethal_absent_when_false() {
        let face = face_lines(UNNAMED, &week(1, 1), false);
        assert!(!face.contains("lethal"));
        assert!(!face.contains(LETHAL_DECLARED_LINE));
        assert!(face_is_steward_honest(&face));
    }

    #[test]
    fn lethal_present_when_declared() {
        let face = face_lines("Named Keep", &week(4, 1), true);
        assert!(face.contains("Named Keep"));
        assert!(face.contains("4 tons"));
        assert!(face.contains("1 restored"));
        assert!(face.contains(LETHAL_DECLARED_LINE));
        assert!(face_is_steward_honest(&face));
    }

    #[test]
    fn no_peer_count_string() {
        let face = face_lines(UNNAMED, &week(2, 5), true);
        assert!(!face.to_lowercase().contains("peer"));
        assert!(!face.to_lowercase().contains("online"));
        assert!(!face.to_lowercase().contains("players"));
        assert!(!face.to_lowercase().contains("talent"));
        assert!(face_is_steward_honest(&face));
    }

    #[test]
    fn empty_house_display_becomes_unnamed() {
        let face = face_lines("   ", &week(0, 1), false);
        assert!(face.starts_with(UNNAMED), "got {face}");
    }

    #[test]
    fn pre_settled_wait_line_never_blank() {
        assert_eq!(wait_line_before_settled(false), NOT_YOUR_CHARTER);
        assert_eq!(wait_line_before_settled(true), LEDGER_WAITS);
        let mut house = HouseName::default();
        house.skip();
        let early = ledger_sash_body(false, false, &house, &week(0, 0), false);
        assert_eq!(early, NOT_YOUR_CHARTER);
        assert!(!early.is_empty());
        // Bind-only before Settled: dedicated wait copy (never blank).
        assert_eq!(
            bind_only_before_settled_body(true, false),
            Some(LEDGER_WAITS)
        );
        assert_eq!(
            bind_only_before_settled_body(false, false),
            Some(NOT_YOUR_CHARTER)
        );
        assert_eq!(bind_only_before_settled_body(true, true), None);
        // Charter live (Bind or Settled) → L2 face with Unnamed + week 0/0.
        let face = ledger_sash_body(true, false, &house, &week(0, 0), false);
        assert!(face.contains(UNNAMED));
        assert!(face.contains("0 tons"));
        assert!(face.contains("0 restored"));
        assert!(!face.contains("lethal"));
        let settled = ledger_sash_body(true, true, &house, &week(0, 0), false);
        assert!(settled.contains(UNNAMED));
        assert!(!settled.contains("lethal"));
    }

    /// The walked fail: a bill that reads exactly like the yard proves nothing.
    #[test]
    fn house_week_line_is_distinct_from_the_single_yard_week() {
        let yard = week(1, 1);
        let house = week(3, 2);

        let yard_line = yard.slab_line();
        let house_line = house_week_line(&house);

        assert_eq!(house_line, "House week · 3 tons · 2 restored");
        assert!(house_line.starts_with(HOUSE_WEEK_PREFIX));
        assert!(!house_line.contains("this week"));
        assert_ne!(house_line, yard_line);
        // Same numbers must still read as two different claims.
        assert_ne!(house_week_line(&yard), yard_line);
        assert!(face_is_steward_honest(&house_line));
        assert!(!house_line.to_lowercase().contains("market"));
    }

    /// L face is the House bill — tons + restored, never kill / gold / Market.
    #[test]
    fn house_bill_face_refuses_kill_gold_market() {
        let mut house = HouseName::default();
        house.confirm("Keep Yard");
        let face = face_from(&house, &week(5, 3), false);
        let lines = face_lines("Keep Yard", &week(5, 3), false);
        for sample in [&face, &lines, &house_week_line(&week(5, 3))] {
            assert!(sample.contains(HOUSE_WEEK_PREFIX), "got {sample}");
            assert!(sample.contains("5 tons"), "got {sample}");
            assert!(sample.contains("3 restored"), "got {sample}");
            assert!(!sample.contains("this week"), "got {sample}");
            let low = sample.to_lowercase();
            assert!(!low.contains("kill"), "got {sample}");
            assert!(!low.contains("gold"), "got {sample}");
            assert!(!low.contains("market"), "got {sample}");
            assert!(!low.contains("price"), "got {sample}");
            assert!(!low.contains("sell"), "got {sample}");
            assert!(!low.contains("ticker"), "got {sample}");
            assert!(face_is_steward_honest(sample), "got {sample}");
        }
        // Yard slab stays distinct wording for the single room.
        assert!(week(5, 3).slab_line().starts_with("this week"));
    }

    #[test]
    fn l1_sign_default_off_requires_settled_and_book() {
        assert!(!lethal_sign_eligible(false, false));
        assert!(!lethal_sign_eligible(true, false));
        assert!(!lethal_sign_eligible(false, true));
        assert!(lethal_sign_eligible(true, true));
        assert_eq!(
            lethal_sign_row(false, false, false, false),
            NOT_YOUR_CHARTER
        );
        assert_eq!(lethal_sign_row(true, false, true, false), LEDGER_WAITS);
        assert_eq!(lethal_sign_row(false, true, true, false), LEDGER_WAITS);
        assert_eq!(
            lethal_sign_row(true, true, true, false),
            HEX_ADMITS_HARM_OFF
        );
        assert_eq!(lethal_sign_row(true, true, true, true), HEX_ADMITS_HARM);
        assert!(!HEX_ADMITS_HARM_OFF.to_lowercase().contains("combat"));
        assert!(!HEX_ADMITS_HARM.contains("kill"));
    }

    fn dressed(name: &str, seals: &[&str], heritage: Option<&str>) -> HouseName {
        let mut h = HouseName::default();
        h.confirm(name);
        h.set_seals(seals);
        h.confirm_seals();
        if let Some(x) = heritage {
            assert!(h.set_heritage(x));
        }
        h
    }

    /// PL1: face_lines exact text, trim and fallback, and the lethal line only last.
    #[test]
    fn pl1_face_lines_exact_text_trim_and_lethal_last() {
        assert_eq!(
            face_lines("Keep", &week(3, 2), false),
            "Keep\nHouse week · 3 tons · 2 restored"
        );
        assert_eq!(
            face_lines("Keep", &week(3, 2), true),
            format!("Keep\nHouse week · 3 tons · 2 restored\n{LETHAL_DECLARED_LINE}")
        );
        // Trim both ends; inner spacing stays.
        assert_eq!(
            face_lines("  A  B \t", &week(0, 0), false),
            "A  B\nHouse week · 0 tons · 0 restored"
        );
        for blank in ["", " ", "\t", "\n", " \t\n "] {
            assert_eq!(
                face_lines(blank, &week(1, 1), false),
                format!("{UNNAMED}\nHouse week · 1 tons · 1 restored"),
                "blank {blank:?}"
            );
        }
        // Line counts: 2 without lethal, 3 with; lethal is the last line.
        let off = face_lines("K", &week(9, 9), false);
        let on = face_lines("K", &week(9, 9), true);
        assert_eq!(off.lines().count(), 2);
        assert_eq!(on.lines().count(), 3);
        assert_eq!(on.lines().last(), Some(LETHAL_DECLARED_LINE));
        assert!(on.starts_with(&off));
        assert!(!off.ends_with('\n') && !on.ends_with('\n'));
        // Extreme counts print in full.
        assert_eq!(
            face_lines("K", &week(u32::MAX, u32::MAX), false),
            format!("K\nHouse week · {} tons · {} restored", u32::MAX, u32::MAX)
        );
    }

    /// PL2: face_from exact lines for undressed, dressed (none / seals / heritage) and lethal.
    #[test]
    fn pl2_face_from_exact_lines_dress_and_lethal() {
        let mut plain = HouseName::default();
        plain.confirm("Keep Yard");
        assert_eq!(
            face_from(&plain, &week(3, 2), false),
            "Keep Yard\nHouse week · 3 tons · 2 restored"
        );
        // Undressed face_from equals face_lines on the display name.
        for lethal in [false, true] {
            assert_eq!(
                face_from(&plain, &week(3, 2), lethal),
                face_lines(plain.display_name(), &week(3, 2), lethal)
            );
        }
        // A fresh, never-named house reads Unnamed with no dress line.
        let fresh = HouseName::default();
        assert_eq!(
            face_from(&fresh, &week(0, 0), false),
            format!("{UNNAMED}\nHouse week · 0 tons · 0 restored")
        );
        assert_eq!(q_plate_seal_line(&fresh), None);
        // Seals resolved but empty → "Seal · none".
        let none = dressed("Keep", &[], None);
        assert_eq!(
            face_from(&none, &week(1, 0), false),
            "Keep\nSeal · none\nHouse week · 1 tons · 0 restored"
        );
        assert_eq!(q_plate_seal_line(&none).as_deref(), Some("Seal · none"));
        // Seals + heritage, with lethal: four lines in order.
        let full = dressed("Keep", &["well", "grove"], Some("human"));
        let face = face_from(&full, &week(2, 1), true);
        let lines: Vec<&str> = face.lines().collect();
        assert_eq!(
            lines,
            vec![
                "Keep",
                "Seal · Well · Grove · human",
                "House week · 2 tons · 1 restored",
                LETHAL_DECLARED_LINE,
            ]
        );
        assert_eq!(q_plate_seal_line(&full), full.dress_line_for_plate());
        assert!(face_is_steward_honest(&face));
    }

    /// PL3: the House bill line exact form at edges, and the prefix constant.
    #[test]
    fn pl3_house_week_line_exact_at_edges() {
        assert_eq!(HOUSE_WEEK_PREFIX, "House week");
        assert_eq!(
            house_week_line(&week(0, 0)),
            "House week · 0 tons · 0 restored"
        );
        assert_eq!(
            house_week_line(&week(1, 0)),
            "House week · 1 tons · 0 restored"
        );
        assert_eq!(
            house_week_line(&week(0, 1)),
            "House week · 0 tons · 1 restored"
        );
        assert_eq!(
            house_week_line(&week(u32::MAX, 0)),
            format!("House week · {} tons · 0 restored", u32::MAX)
        );
        assert_eq!(
            house_week_line(&WeekAudit::default()),
            "House week · 0 tons · 0 restored"
        );
        // Tons and restored are not swapped.
        assert_ne!(house_week_line(&week(7, 2)), house_week_line(&week(2, 7)));
        // Same numbers as the yard slab, only the prefix differs.
        let w = week(4, 6);
        assert_eq!(
            house_week_line(&w).strip_prefix(HOUSE_WEEK_PREFIX),
            w.slab_line().strip_prefix("this week")
        );
    }

    /// PL4: every row of the eligibility, sign-row, wait and Bind-only tables.
    #[test]
    fn pl4_sign_row_wait_and_bind_only_full_tables() {
        for settled in [false, true] {
            for book in [false, true] {
                assert_eq!(lethal_sign_eligible(settled, book), settled && book);
                for charter in [false, true] {
                    for declared in [false, true] {
                        let want = if !(settled && book) {
                            if charter {
                                LEDGER_WAITS
                            } else {
                                NOT_YOUR_CHARTER
                            }
                        } else if declared {
                            HEX_ADMITS_HARM
                        } else {
                            HEX_ADMITS_HARM_OFF
                        };
                        assert_eq!(
                            lethal_sign_row(settled, book, charter, declared),
                            want,
                            "s{settled} b{book} c{charter} d{declared}"
                        );
                    }
                }
            }
        }
        // Once eligible, charter does not matter.
        assert_eq!(lethal_sign_row(true, true, false, true), HEX_ADMITS_HARM);
        assert_eq!(
            lethal_sign_row(true, true, false, false),
            HEX_ADMITS_HARM_OFF
        );
        // Not eligible: declared does not leak the harm line.
        assert_eq!(lethal_sign_row(true, false, false, true), NOT_YOUR_CHARTER);
        assert_eq!(lethal_sign_row(false, true, true, true), LEDGER_WAITS);
        assert_eq!(bind_only_before_settled_body(false, true), None);
        assert_eq!(bind_only_before_settled_body(true, true), None);
        assert_eq!(
            bind_only_before_settled_body(true, false),
            Some(LEDGER_WAITS)
        );
        assert_eq!(
            bind_only_before_settled_body(false, false),
            Some(NOT_YOUR_CHARTER)
        );
    }

    /// PL5: the L sash body ignores `settled`; no charter is always the refuse line.
    #[test]
    fn pl5_ledger_sash_body_ignores_settled_and_refuses_without_charter() {
        let houses = [
            HouseName::default(),
            dressed("Keep", &["ember"], Some("human")),
        ];
        for house in &houses {
            for settled in [false, true] {
                for lethal in [false, true] {
                    assert_eq!(
                        ledger_sash_body(false, settled, house, &week(5, 5), lethal),
                        NOT_YOUR_CHARTER
                    );
                    assert_eq!(
                        ledger_sash_body(true, settled, house, &week(5, 5), lethal),
                        face_from(house, &week(5, 5), lethal)
                    );
                }
            }
        }
        // Lethal shows on the sash only through the charter face.
        let h = HouseName::default();
        assert!(ledger_sash_body(true, true, &h, &week(0, 0), true).ends_with(LETHAL_DECLARED_LINE));
        assert!(!ledger_sash_body(false, true, &h, &week(0, 0), true).contains("lethal"));
    }

    /// PL6: each banned word fails honesty alone, any case, inside a longer word too.
    #[test]
    fn pl6_steward_honest_each_word_any_case_and_constants() {
        let banned = [
            "peer", "online", "players", "talent", "kill", "dps", "gold", "market", "price",
            "sell", "ticker",
        ];
        for w in banned {
            assert!(!face_is_steward_honest(w), "{w}");
            assert!(!face_is_steward_honest(&w.to_uppercase()), "{w}");
            assert!(!face_is_steward_honest(&format!("a {w}s b")), "{w}");
        }
        for ok in [
            "",
            "House week · 0 tons · 0 restored",
            "Seal · Well · human",
            "player",
            "kil",
        ] {
            assert!(face_is_steward_honest(ok), "{ok}");
        }
        assert_eq!(
            LETHAL_DECLARED_LINE,
            "lethal is declared — the hex will remember"
        );
        assert_eq!(HEX_ADMITS_HARM, "this hex admits harm");
        assert_eq!(HEX_ADMITS_HARM_OFF, "this hex admits harm · off");
        assert_eq!(NOT_YOUR_CHARTER, "Not your charter");
        assert_eq!(LEDGER_WAITS, "the ledger waits");
        for c in [
            LETHAL_DECLARED_LINE,
            HEX_ADMITS_HARM,
            HEX_ADMITS_HARM_OFF,
            NOT_YOUR_CHARTER,
            LEDGER_WAITS,
            HOUSE_WEEK_PREFIX,
        ] {
            assert!(!c.is_empty() && face_is_steward_honest(c), "{c}");
        }
    }
}
