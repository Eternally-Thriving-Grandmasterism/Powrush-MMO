//! JOURNEY-CLEAN-1 (UI-DOCTRINE-1 card 1, guard G4 seed). Words a player may read. The seed holds one check: is a line player text,
//! or a machine note (a file path piece, a code path, a snake_case or CamelCase token, a check mark used as data)? PERSONA-LITE-1
//! adds the glossary here.

/// Path pieces of the Steam sync labels and other file notes.
const PATH_PIECES: &[&str] = &["/os", "/portable", "journey/", "lattice/", "::"];

/// True when `s` reads as words for a player, false when it carries a machine note.
pub fn is_player_text(s: &str) -> bool {
    if PATH_PIECES.iter().any(|p| s.contains(p)) {
        return false;
    }
    let chars: Vec<char> = s.chars().collect();
    for (i, w) in chars.windows(2).enumerate() {
        // A check mark straight after a word is a status flag, not prose.
        if w[1] == '✓' && w[0].is_alphanumeric() {
            return false;
        }
        // snake_case: an underscore between two letters or digits.
        if w[0] == '_' && i > 0 && chars[i - 1].is_alphanumeric() && w[1].is_alphanumeric() {
            return false;
        }
        // CamelCase type name: lower, then upper, then lower inside one word ("JourneyKind"; "PvP" stays).
        if w[0].is_lowercase() && w[1].is_uppercase() && chars.get(i + 2).is_some_and(|c| c.is_lowercase()) {
            return false;
        }
    }
    true
}

/// HUD-NOW-1 (guard G5) — one player name per object. `retired` words must not come back in player text.
pub struct Name {
    pub object: &'static str,
    pub name: &'static str,
    pub retired: &'static [&'static str],
}

/// The names table. Proposed words, for Sherif's veto: "glow" (the tendable orbs in the yard). "sprint" is already the plates' word.
pub const NAMES: &[Name] = &[
    Name { object: "the tendable orbs in the yard", name: "glow", retired: &["glowing node", "Sanctuary ember", "Horizon seed"] },
    Name { object: "the run key", name: "sprint", retired: &["Shift run", "LT run"] },
];

/// TEND-FEEL-1 — the player's name for an object an internal name stands for: a retired word maps to its one name,
/// so "Sanctuary ember" and "Horizon seed" read "glow". Any other name is already the player's word.
pub fn player_name(internal: &str) -> &str {
    NAMES.iter().find(|n| n.retired.iter().any(|r| r.eq_ignore_ascii_case(internal))).map_or(internal, |n| n.name)
}

/// The first retired word found in `s`, ignoring case.
pub fn retired_in(s: &str) -> Option<&'static str> {
    let low = s.to_lowercase();
    NAMES.iter().flat_map(|n| n.retired.iter().copied()).find(|r| low.contains(&r.to_lowercase()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// PW3 — the table has one name per object and no object twice, and no retired word is also a current name.
    #[test]
    fn pw3_names_table_has_one_name_per_object() {
        for (i, a) in NAMES.iter().enumerate() {
            for b in &NAMES[i + 1..] {
                assert!(a.object != b.object && !a.name.eq_ignore_ascii_case(b.name), "{} / {}", a.object, b.object);
            }
            assert!(a.retired.iter().all(|r| !NAMES.iter().any(|n| n.name.eq_ignore_ascii_case(r))), "{}", a.object);
            assert!(!a.retired.is_empty() && a.retired.iter().all(|r| !a.name.eq_ignore_ascii_case(r)), "{}", a.object);
        }
        assert_eq!(retired_in("Walk to a glowing node"), Some("glowing node"));
        assert_eq!(retired_in("Walk to a glow · Shift sprint"), None);
    }

    /// PW4 — no retired word in the source text of the files that put words on the Now card, its goal and its prompts (comments and tests left out).
    #[test]
    fn pw4_no_retired_alias_in_ui_source_text() {
        for (file, src) in [
            ("climate_visible.rs", include_str!("climate_visible.rs")),
            ("first_session_guidance.rs", include_str!("first_session_guidance.rs")),
            ("goals_book.rs", include_str!("goals_book.rs")),
            ("first_harvest_epiphany.rs", include_str!("first_harvest_epiphany.rs")),
        ] {
            let prod = src.split("#[cfg(test)]\nmod ").next().unwrap();
            for (n, line) in prod.lines().enumerate() {
                if line.trim_start().starts_with("//") { continue; }
                assert_eq!(retired_in(line), None, "{file}:{} {line}", n + 1);
            }
        }
    }

    #[test]
    fn pw0_sync_notes_and_code_tokens_are_not_player_text() {
        for bad in ["journey/os✓ journey/portable✓", "lattice/os·", "a ✓ b done✓", "shared::user_persist", "last_carry_note", "JourneyKind::Note", "a JourneyKind b"] {
            assert!(!is_player_text(bad), "{bad}");
        }
        for good in ["Swore the Wellsworn oath", "Flowed outward · lattice share (total 1.0)", "PvP is off", "Sealed Caps Across Climates — same principle, three climates", "✓ done", "_ alone", ""] {
            assert!(is_player_text(good), "{good}");
        }
    }
}
