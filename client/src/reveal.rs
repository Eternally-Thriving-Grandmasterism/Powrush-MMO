//! GOALS-ALWAYS-1 (UI-DOCTRINE-1 G11). The reveal ladder as one pure table, so later cards read one ladder instead of scattering their own gates.
//! An element shows when its rung is reached, never before. A rung, once reached, is saved with the save (powrush_reveal.json) and never goes down.
//! The rungs follow events in play, not the clock. This card wires R0 to R2 and R5 (the first hours done); R3 and R4 are combat events and are
//! wired by the combat cards, which only have to call [RevealState::reach]. R7 (online and PvP) and R8 (groups, build view) are reserved in the
//! doctrine and are not rows here.
use bevy::prelude::*;
use crate::first_session_guidance::FirstSessionGuidance;
use crate::title_screen::LaunchDoor;

pub const REVEAL_SAVE: &str = "powrush_reveal.json";

/// DOCTRINE §1, R0 to R6, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Rung { #[default] Door, Yard, FirstTend, FirstFight, FirstWin, Hours, Systems }

impl Rung {
    fn from_u8(n: u64) -> Rung { [Rung::Door, Rung::Yard, Rung::FirstTend, Rung::FirstFight, Rung::FirstWin, Rung::Hours, Rung::Systems].get(n as usize).copied().unwrap_or(Rung::Systems) }
}

/// What the ladder gates. One row each in [LADDER].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Element { CharacterPlate, NowCard, Waypoint, MoveHint, GlowLabel, GoalsKey, TakeLabel, FightKeys, HealthBars, StrikeHint, LevelUp, Satchel, Places, Ledger, SystemSlab }

/// The doctrine's table: the rung at which each element first shows.
pub const LADDER: [(Element, Rung); 15] = [
    (Element::CharacterPlate, Rung::Door),
    (Element::NowCard, Rung::Yard), (Element::Waypoint, Rung::Yard), (Element::MoveHint, Rung::Yard), (Element::GlowLabel, Rung::Yard),
    (Element::GoalsKey, Rung::FirstTend), (Element::TakeLabel, Rung::FirstTend),
    (Element::FightKeys, Rung::FirstFight), (Element::HealthBars, Rung::FirstFight), (Element::StrikeHint, Rung::FirstFight),
    (Element::LevelUp, Rung::FirstWin), (Element::Satchel, Rung::FirstWin),
    (Element::Places, Rung::Hours), (Element::Ledger, Rung::Hours),
    (Element::SystemSlab, Rung::Systems),
];

pub fn rung_of(e: Element) -> Rung { LADDER.iter().find(|(x, _)| *x == e).map_or(Rung::Systems, |(_, r)| *r) }
/// True once `at` has reached the element's rung.
pub fn shown(e: Element, at: Rung) -> bool { at >= rung_of(e) }
/// The highest rung the game's own state proves: in the yard, one tend done, or the first hours done.
pub fn rung_for(in_yard: bool, tends: u32, hours_done: bool) -> Rung {
    if hours_done { Rung::Hours } else if tends >= 1 { Rung::FirstTend } else if in_yard { Rung::Yard } else { Rung::Door }
}

/// The saved ladder: the highest rung reached, and whether the save has been told how to bring H's hidden things back.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RevealState { pub rung: Rung, pub h_told: bool }

impl RevealState {
    /// Raise the rung. It never goes down. True when it rose.
    pub fn reach(&mut self, at: Rung) -> bool { if at > self.rung { self.rung = at; true } else { false } }
    pub fn to_json(&self) -> String { format!("{{\"schema\":\"powrush_reveal_v1\",\"rung\":{},\"h_told\":{}}}", self.rung as u8, self.h_told) }
    pub fn from_json(raw: &str) -> Option<RevealState> {
        let v: serde_json::Value = serde_json::from_str(raw).ok()?;
        v.get("schema")?.as_str()?.starts_with("powrush_reveal").then_some(())?;
        Some(RevealState { rung: Rung::from_u8(v.get("rung")?.as_u64()?), h_told: v.get("h_told").and_then(|b| b.as_bool()).unwrap_or(false) })
    }
}

/// The rung the player has: the saved one, or the one the game's state proves, whichever is higher.
pub fn effective(saved: Option<&RevealState>, in_yard: bool, tends: u32, hours_done: bool) -> Rung {
    saved.map_or(Rung::Door, |s| s.rung).max(rung_for(in_yard, tends, hours_done))
}

pub struct RevealPlugin;
impl Plugin for RevealPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RevealState>().add_systems(Startup, load_reveal).add_systems(Update, update_reveal);
    }
}

fn load_reveal(mut state: ResMut<RevealState>) {
    if let Some(saved) = shared::user_persist::read_named(REVEAL_SAVE).ok().and_then(|raw| RevealState::from_json(&raw)) { *state = saved; }
}

/// Raise the saved rung from the game's state, and write the file only when it changed.
fn update_reveal(mut state: ResMut<RevealState>, door: Option<Res<LaunchDoor>>, guidance: Option<Res<FirstSessionGuidance>>, mut written: Local<Option<String>>) {
    let g = guidance.as_deref();
    let at = rung_for(door.as_deref().copied() == Some(LaunchDoor::InYard), g.map_or(0, |g| g.harvests_completed), g.is_some_and(|g| g.hour_three_held));
    if at > state.rung { state.rung = at; }
    let json = state.to_json();
    match written.as_deref() {
        None => *written = Some(json),
        Some(last) if last != json => {
            if let Err(e) = shared::user_persist::write_named(REVEAL_SAVE, &json) { warn!(target: "powrush::reveal", "reveal write failed: {e}"); } else { *written = Some(json); }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const ALL: [Rung; 7] = [Rung::Door, Rung::Yard, Rung::FirstTend, Rung::FirstFight, Rung::FirstWin, Rung::Hours, Rung::Systems];

    /// RL1 — every element shows at its rung and not one rung before; the table has no repeats; the first rung shows only the plate and the doctrine's R1 and R2 rows match.
    #[test]
    fn rl1_each_element_appears_only_at_its_rung() {
        for (i, (e, r)) in LADDER.iter().enumerate() {
            assert!(shown(*e, *r), "{e:?} at {r:?}");
            if *r != Rung::Door { assert!(!shown(*e, ALL[*r as usize - 1]), "{e:?} one rung early"); }
            assert!(LADDER.iter().skip(i + 1).all(|(x, _)| x != e), "{e:?} listed twice");
        }
        assert_eq!(ALL.iter().map(|r| LADDER.iter().filter(|(e, _)| shown(*e, *r)).count()).collect::<Vec<_>>(), [1, 5, 7, 10, 12, 14, 15], "elements shown per rung");
        assert!(!shown(Element::GoalsKey, Rung::Yard) && shown(Element::GoalsKey, Rung::FirstTend), "J Goals waits for the first tend");
        assert!(shown(Element::NowCard, Rung::Yard) && !shown(Element::NowCard, Rung::Door));
        assert_eq!((rung_for(false, 0, false), rung_for(true, 0, false), rung_for(true, 1, false), rung_for(true, 3, true)), (Rung::Door, Rung::Yard, Rung::FirstTend, Rung::Hours));
    }

    /// RL2 — a rung once reached is saved and never goes down: it round-trips through the file text, an older or garbled file leaves the default, and reaching a lower rung does nothing.
    #[test]
    fn rl2_a_rung_once_reached_is_saved() {
        let mut s = RevealState::default();
        assert!(s.reach(Rung::FirstTend) && !s.reach(Rung::Yard) && !s.reach(Rung::FirstTend) && s.rung == Rung::FirstTend);
        s.h_told = true;
        assert_eq!(RevealState::from_json(&s.to_json()), Some(s));
        assert_eq!(effective(Some(&s), false, 0, false), Rung::FirstTend, "a saved rung holds even at the title");
        assert_eq!(effective(None, true, 1, false), Rung::FirstTend, "no file: the state proves it");
        assert_eq!(RevealState::from_json("{\"schema\":\"powrush_reveal_v1\",\"rung\":2}"), Some(RevealState { rung: Rung::FirstTend, h_told: false }), "h_told defaults off");
        assert_eq!((RevealState::from_json("nope"), RevealState::from_json("{\"schema\":\"other\",\"rung\":3}")), (None, None));
    }
}
