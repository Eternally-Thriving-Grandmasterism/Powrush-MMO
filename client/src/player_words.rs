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

#[cfg(test)]
mod tests {
    use super::*;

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
