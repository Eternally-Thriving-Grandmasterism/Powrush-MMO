//! GOALS-BOOK-1 (gameplay-audit-1 card 3). The goals half of the Journey plate that J already opens: up to three things to do next,
//! each with what it gives, then the goals already finished. Pure derivation over a snapshot of state that already exists; it reads, it
//! writes nothing, saves nothing and adds no reward, currency or counter. A reward line names a thing the game really gives (an item,
//! a rank, a door), or says plainly that it is only a number on the week sheet or only opens the next step.
use shared::hex_travel::PlaceId;
use crate::first_session_guidance::GuidanceObjective;
use crate::wellsworn::{DrawStep, WellswornRank};

/// COUNCIL CHOICE: a press of the right stick opens and closes the list. Unused in the yard; View is the ridge, Start is pause, X / Y / D-pad are the sheets.
pub const GOALS_PAD_BUTTON: bevy::input::gamepad::GamepadButton = bevy::input::gamepad::GamepadButton::RightThumb;
/// Goals shown at once. COUNCIL CHOICE: three, so the plate stays a short list, not a log.
pub const GOALS_SHOWN: usize = 3;
/// Done goals shown under the open ones.
pub const DONE_SHOWN: usize = 3;

/// Everything the list is derived from, copied out of the game's own state.
#[derive(Debug, Clone)]
pub struct GoalsSnapshot {
    pub objective: GuidanceObjective,
    /// Glow nodes the current tend step asks for (0 when it asks for none).
    pub nodes_required: u32,
    /// The owned tree is standing and ready to chop, in Sanctuary.
    pub tree_ready: bool,
    pub place: PlaceId,
    /// Hour two held (the week's book).
    pub hour_two_held: bool,
    /// Hour three held (the book is yours); this opens Places.
    pub hour_three_held: bool,
    pub well_rank: Option<WellswornRank>,
    pub well_step: DrawStep,
    /// Times the Heartwood Prowler has been cleared on this save.
    pub heartwood_clears: u8,
    /// HOMELAND-PILOT-1: the homeland chain's step, for a person who has a homeland (a Human today); None for everyone else.
    pub reach: Option<crate::homeland::ReachStep>,
    /// NEXT-GOAL-1: the combat skill's level; None when the skill is not tracked (no combat step then).
    pub combat: Option<u32>,
    /// NEXT-GOAL-1: a live foe is in strike reach, so the Now card names the combat step.
    pub in_fight: bool,
    /// LEVEL-3-GOAL-1: the names of the class's keys 2 and 3, for the Level 3 step.
    pub kit_keys: [&'static str; 2],
    /// FIND-PICKUP-2: keys 2 and 3 are open now (the live KitState, a kept save's included), so there is no Level 3 step to point at.
    pub keys_open: bool,
}

impl Default for GoalsSnapshot {
    fn default() -> Self {
        Self { objective: GuidanceObjective::MoveAround, nodes_required: 0, tree_ready: false, place: PlaceId::Sanctuary, hour_two_held: false,
               hour_three_held: false, well_rank: None, well_step: DrawStep::Empty, heartwood_clears: 0, reach: None, combat: None, in_fight: false,
               kit_keys: ["Plate", "Wall"], keys_open: false }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Goal {
    pub title: String,
    pub how: String,
    pub reward: String,
    pub done: bool,
}

fn goal(title: &str, how: &str, reward: &str) -> Goal { Goal { title: title.into(), how: how.into(), reward: reward.into(), done: false } }
fn done(title: &str) -> Goal { Goal { title: title.into(), how: String::new(), reward: String::new(), done: true } }

fn count_word(n: u32) -> String {
    match n { 1 => "one".into(), 2 => "two".into(), 3 => "three".into(), 4 => "four".into(), 5 => "five".into(), n => n.to_string() }
}

/// The step of the first hours the guidance card is on. None once the hours are done.
fn step_goal(s: &GoalsSnapshot) -> Option<Goal> {
    use GuidanceObjective::*;
    Some(match s.objective {
        MoveAround | ApproachGlowingNode | HarvestWithInteract | FeelFirstEpiphany | MeetCouncilWhisper => {
            let title = if s.nodes_required > 1 { format!("Tend {} glows", count_word(s.nodes_required)) } else { "Tend a glow".to_string() };
            Goal { title, how: "Walk to a glow, then hold E to tend it.".into(), reward: "What you tend goes into your inventory (press I). The yard answers you.".into(), done: false }
        }
        OpenInventory => goal("Open your inventory", "Press I.", "You see what you tended. It opens the next step; there is nothing to carry yet."),
        ShareAbundance => goal("Share what you tended", "Press R, then 1 to give it to the flow or 2 to keep it in reserve.", "Your choice is written in your journey below."),
        StepCharter => goal("Step out to the ridge", "Press Tab once.", "The ridge opens. There is nothing to carry yet."),
        PlantHouse => goal("Plant a House stake", "Press Q.", "Your House stake stands in the yard and opens the Ledger."),
        OpenLedger | BindEscort => goal("Take a contract at the Ledger", "Press L to open it, press E to bind the contract, then escort it to the post.", "Hour two: the week's tons are restored. That is a number on the week sheet; there is nothing to carry yet."),
        HourTwoHeld | PlantFabricator => goal("Plant the fabricator", "Press Q.", "It mends the week. That is a number on the week sheet; there is nothing to carry yet."),
        EmbassySeat => goal("Take your seat at the Embassy lamp", "Stand at the lamp and press E.", "Hour three: the book becomes yours to keep, and the Places door opens."),
        HourThreeHeld | FreeExploration => return None,
    })
}

/// The Heartwood Prowler goal or the homeland chain's Prowler step already says to fight (the book is held).
fn prowler_named(s: &GoalsSnapshot) -> bool {
    s.hour_three_held && (s.heartwood_clears == 0 || s.reach == Some(crate::homeland::ReachStep::Prowler))
}

/// NEXT-GOAL-1: the combat step shows below this combat level, so it is a short ladder (Level 1 to 2, then 2 to 3), not a standing grind.
pub const COMBAT_STEP_BELOW: u32 = 3;

/// NEXT-GOAL-1: the one combat next step. "Strike the Prowler" until Level 2, then the pointer "Level 3 opens Plate and Wall" (LEVEL-3-GOAL-1: the class's keys 2 and 3). Not listed once the
/// book is held and the Heartwood Prowler goal or the homeland chain's Prowler step says to fight, and gone at Level 3. Before the book the
/// chain's Prowler step says "Finish the first hours to open the way out" (homeland.rs), which names no fight, so the step stays.
pub fn combat_goal(s: &GoalsSnapshot) -> Option<Goal> {
    let level = s.combat?;
    // LEVEL-3-GOAL-1: only "Strike the Prowler" repeats the Heartwood goal; the Level 2 step names what Level 3 opens, so it stays.
    // FIND-PICKUP-2: with keys 2 and 3 already open (a kept save) the Level 2 step has nothing to promise, so it is not listed.
    if level >= COMBAT_STEP_BELOW || (level < 2 && prowler_named(s)) || (level >= 2 && s.keys_open) { return None; }
    let reward = "Hits train your combat skill.";
    Some(if level < 2 {
        goal("Strike the Prowler", "Walk up to it, then click or press 1.", reward)
    } else {
        // LEVEL-3-GOAL-1: the step names what Level 3 opens, the class's keys 2 and 3.
        let [two, three] = s.kit_keys;
        let level3 = crate::class_kits::KIT_KEYS_LEVEL;
        goal(&format!("Level {level3} opens {two} and {three}"), &format!("Level {level} is yours. Keep landing hits."), &format!("{two} on key 2 and {three} on key 3."))
    })
}

fn tree_goal() -> Goal { goal("Chop your tree for wood", "Walk to your tree in the yard and press E.", "Wood, which you can refine with Q.") }

fn prowler_goal() -> Goal {
    goal("Defeat the Heartwood Prowler", "Press Esc, open Places, choose Heartwood, then strike with left click.",
         "A chance at a named find you can carry and equip. Your landed hits also train your combat skill.")
}

fn oath_goal(s: &GoalsSnapshot) -> Goal {
    let reward = "The rank Sworn, written in the oath book. There is nothing to carry.";
    match (s.well_rank, s.well_step) {
        (_, DrawStep::Poured) => goal("Swear the Wellsworn oath", "Press E at the Stavehold gate or the oath book.", reward),
        (_, DrawStep::Flask) => goal("Carry the flask to the gate", "Take the flask to the Stavehold gate and pour it on the ninth stave.", reward),
        _ => goal("Draw from the Verdant well", "Tend at the Verdant well, carry the flask to the Stavehold gate, then pour it on the ninth stave.", reward),
    }
}

fn oath_done(s: &GoalsSnapshot) -> bool { matches!(s.well_rank, Some(WellswornRank::Sworn | WellswornRank::Stave | WellswornRank::Wellkeeper)) }

/// Open goals first (at most [GOALS_SHOWN]), then done ones (at most [DONE_SHOWN]).
pub fn derive_goals(s: &GoalsSnapshot) -> Vec<Goal> {
    let mut open = Vec::new();
    if let Some(g) = step_goal(s) { open.push(g); }
    // LEVEL-3-GOAL-1: where the Prowler is already named, the Level 2 step comes after that goal, so the fight goal stays first.
    let (combat, combat_late) = (combat_goal(s), prowler_named(s));
    if let (Some(g), false) = (&combat, combat_late) { open.push(g.clone()); }
    let reach_goal = s.reach.and_then(|r| r.goal(s.hour_three_held));
    if let Some((title, how, reward)) = reach_goal { open.push(goal(title, how, reward)); }
    if s.tree_ready && s.place == PlaceId::Sanctuary { open.push(tree_goal()); }
    // HOMELAND-PILOT-1: the chain's Prowler step already names the Prowler, so it is not listed twice.
    let chain_names_prowler = s.reach == Some(crate::homeland::ReachStep::Prowler);
    if s.hour_three_held && s.heartwood_clears == 0 && !chain_names_prowler { open.push(prowler_goal()); }
    if let (Some(g), true) = (combat, combat_late) { open.push(g); }
    if !oath_done(s) { open.push(oath_goal(s)); }
    open.truncate(GOALS_SHOWN);
    let mut finished = Vec::new();
    if s.reach == Some(crate::homeland::ReachStep::Done) { finished.push(done(crate::homeland::DONE_LINE)); }
    if s.hour_three_held { finished.push(done("The first hours: the book is yours")); }
    if oath_done(s) { finished.push(done("Swore the Wellsworn oath")); }
    if s.heartwood_clears > 0 { finished.push(done("Defeated the Heartwood Prowler")); }
    finished.truncate(DONE_SHOWN);
    open.extend(finished);
    open
}

/// GOALS-ALWAYS-1: the title of the first open goal, the one the Now card keeps on screen. None when nothing is waiting. Titles are the list's own words.
/// NEXT-GOAL-1: with a foe in strike reach the combat step comes first, so the card in a fight no longer says "Tend three glows".
pub fn current_goal_title(s: &GoalsSnapshot) -> Option<String> {
    let goals = derive_goals(s);
    if s.in_fight { if let Some(c) = combat_goal(s).filter(|c| goals.contains(c)) { return Some(c.title); } }
    goals.into_iter().find(|g| !g.done).map(|g| g.title)
}

/// The text of the goals half. Open goals as three short lines each; done goals as one line.
pub fn goals_text(goals: &[Goal]) -> String {
    let open: Vec<&Goal> = goals.iter().filter(|g| !g.done).collect();
    let finished: Vec<&Goal> = goals.iter().filter(|g| g.done).collect();
    let mut out = String::new();
    if open.is_empty() { out.push_str("No goals waiting. The yard is yours."); }
    for g in open {
        if !out.is_empty() { out.push('\n'); }
        out.push_str(&format!("• {}\n  {}\n  Gives: {}", g.title, g.how, g.reward));
    }
    for g in finished { out.push_str(&format!("\n(done) {}", g.title)); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use GuidanceObjective as O;

    const ALL: [GuidanceObjective; 16] = [O::MoveAround, O::ApproachGlowingNode, O::HarvestWithInteract, O::OpenInventory, O::ShareAbundance, O::StepCharter, O::PlantHouse,
        O::OpenLedger, O::BindEscort, O::HourTwoHeld, O::PlantFabricator, O::EmbassySeat, O::HourThreeHeld, O::FeelFirstEpiphany, O::MeetCouncilWhisper, O::FreeExploration];
    fn snap(objective: GuidanceObjective) -> GoalsSnapshot { GoalsSnapshot { objective, nodes_required: 3, ..Default::default() } }
    fn open(goals: &[Goal]) -> Vec<&Goal> { goals.iter().filter(|g| !g.done).collect() }
    fn finished(goals: &[Goal]) -> Vec<&Goal> { goals.iter().filter(|g| g.done).collect() }
    fn book_held() -> GoalsSnapshot { GoalsSnapshot { objective: O::FreeExploration, hour_two_held: true, hour_three_held: true, ..Default::default() } }

    /// GB1 — a fresh save: the tend step and the well oath are open; nothing is done, no Heartwood goal before the book.
    #[test]
    fn gb1_fresh_save_lists_the_tend_step_and_the_oath() {
        let goals = derive_goals(&snap(O::MoveAround));
        let titles: Vec<&str> = open(&goals).iter().map(|g| g.title.as_str()).collect();
        assert_eq!(titles, ["Tend three glows", "Draw from the Verdant well"]);
        assert!(finished(&goals).is_empty());
    }

    /// GB2 — the first goal follows the step the guidance card is on, through the whole first hours; once the hours are held it is gone.
    #[test]
    fn gb2_the_first_goal_follows_the_guidance_step() {
        let first = |o: GuidanceObjective| derive_goals(&snap(o)).into_iter().find(|g| !g.done).map(|g| g.title);
        assert_eq!(first(O::OpenInventory).as_deref(), Some("Open your inventory"));
        assert_eq!(first(O::PlantHouse).as_deref(), Some("Plant a House stake"));
        assert_eq!(first(O::BindEscort).as_deref(), Some("Take a contract at the Ledger"));
        assert_eq!(first(O::PlantFabricator).as_deref(), Some("Plant the fabricator"));
        assert_eq!(first(O::EmbassySeat).as_deref(), Some("Take your seat at the Embassy lamp"));
        for o in [O::HourThreeHeld, O::FreeExploration] {
            assert_eq!(first(o.clone()).as_deref(), Some("Draw from the Verdant well"), "{o:?}: the hours are done, so the oath is first");
        }
        for o in ALL { assert!(!derive_goals(&snap(o.clone())).is_empty(), "{o:?}"); }
    }

    /// GB3 — after the book: the Heartwood Prowler goal opens, the book shows as done; not before the book.
    #[test]
    fn gb3_the_book_opens_the_prowler_goal() {
        let goals = derive_goals(&book_held());
        let titles: Vec<&str> = open(&goals).iter().map(|g| g.title.as_str()).collect();
        assert_eq!(titles, ["Defeat the Heartwood Prowler", "Draw from the Verdant well"]);
        assert_eq!(finished(&goals).iter().map(|g| g.title.as_str()).collect::<Vec<_>>(), ["The first hours: the book is yours"]);
        let before = derive_goals(&GoalsSnapshot { hour_two_held: true, ..snap(O::PlantFabricator) });
        assert!(before.iter().all(|g| !g.title.contains("Prowler")), "Places are closed until the book");
    }

    /// GB4 — finished goals move to the done lines and the open list can be empty, said plainly.
    #[test]
    fn gb4_finished_goals_move_to_done() {
        let s = GoalsSnapshot { well_rank: Some(WellswornRank::Sworn), heartwood_clears: 2, ..book_held() };
        let goals = derive_goals(&s);
        assert!(open(&goals).is_empty());
        assert_eq!(finished(&goals).len(), 3);
        let text = goals_text(&goals);
        assert!(text.starts_with("No goals waiting. The yard is yours."), "{text}");
        assert!(text.contains("(done) Swore the Wellsworn oath") && text.contains("(done) Defeated the Heartwood Prowler"));
        assert!(!text.contains("Gives:"));
        assert!(!oath_done(&GoalsSnapshot { well_rank: Some(WellswornRank::Drawn), ..book_held() }));
        for r in [WellswornRank::Sworn, WellswornRank::Stave, WellswornRank::Wellkeeper] { assert!(oath_done(&GoalsSnapshot { well_rank: Some(r), ..book_held() })); }
    }

    fn fighter(level: u32) -> GoalsSnapshot { GoalsSnapshot { combat: Some(level), ..snap(O::MoveAround) } }

    /// NG1 G1 — the combat step is one short ladder: "Strike the Prowler" at Level 1, the pointer "Strike on to Level 3" at Level 2, gone at Level 3;
    /// it sits right under the hours step; no combat skill tracked means no step; the Heartwood Prowler goal and the homeland Prowler step
    /// already say to fight, so it is not listed twice.
    #[test]
    fn ng1_g1_the_combat_step_is_a_short_ladder() {
        let titles = |s: &GoalsSnapshot| derive_goals(s).into_iter().filter(|g| !g.done).map(|g| g.title).collect::<Vec<_>>();
        assert_eq!(titles(&fighter(1)), ["Tend three glows", "Strike the Prowler", "Draw from the Verdant well"]);
        assert_eq!(titles(&fighter(2)), ["Tend three glows", "Level 3 opens Plate and Wall", "Draw from the Verdant well"]);
        assert_eq!(titles(&fighter(3)), ["Tend three glows", "Draw from the Verdant well"], "gone at Level 3");
        assert_eq!(titles(&fighter(40)), ["Tend three glows", "Draw from the Verdant well"]);
        assert_eq!(titles(&snap(O::MoveAround)), ["Tend three glows", "Draw from the Verdant well"], "no combat skill tracked, no step");
        let held = GoalsSnapshot { combat: Some(1), ..book_held() };
        assert_eq!(titles(&held), ["Defeat the Heartwood Prowler", "Draw from the Verdant well"], "the Heartwood goal already says it");
        let cleared = GoalsSnapshot { combat: Some(1), heartwood_clears: 1, ..book_held() };
        assert_eq!(titles(&cleared), ["Strike the Prowler", "Draw from the Verdant well"], "after a clear the step is a plain ladder again");
        // The chain's Prowler step names the fight only once the book is held; before it, it says to finish the first hours.
        let early = GoalsSnapshot { combat: Some(1), reach: Some(crate::homeland::ReachStep::Prowler), ..snap(O::MoveAround) };
        assert_eq!(titles(&early), ["Tend three glows", "Strike the Prowler", "Finish the first hours to open the way out"], "before the book the step stays");
        assert_eq!(current_goal_title(&GoalsSnapshot { in_fight: true, ..early.clone() }).as_deref(), Some("Strike the Prowler"), "and the card names it in a fight");
        let late = GoalsSnapshot { combat: Some(1), reach: Some(crate::homeland::ReachStep::Prowler), heartwood_clears: 1, ..book_held() };
        assert!(!titles(&late).iter().any(|t| t.starts_with("Strike")), "after the book the chain's step already says it: {:?}", titles(&late));
        assert_eq!(titles(&late)[0], "Defeat the Heartwood Prowler");
        let text = goals_text(&derive_goals(&fighter(2)));
        assert!(text.contains("• Level 3 opens Plate and Wall
  Level 2 is yours. Keep landing hits.
  Gives: Plate on key 2 and Wall on key 3."), "{text}");
    }

    /// NG1 G2 — the Now card's goal: with a foe in strike reach the combat step is first; out of reach, and at Level 3, the first open goal stays.
    #[test]
    fn ng1_g2_the_card_names_the_combat_step_only_in_a_fight() {
        let fight = |level: u32, in_fight: bool| current_goal_title(&GoalsSnapshot { in_fight, ..fighter(level) }).unwrap();
        assert_eq!(fight(1, true), "Strike the Prowler");
        assert_eq!(fight(2, true), "Level 3 opens Plate and Wall");
        assert_eq!(fight(1, false), "Tend three glows");
        assert_eq!(fight(2, false), "Tend three glows");
        assert_eq!(fight(3, true), "Tend three glows", "no combat step left to name");
        assert_eq!(current_goal_title(&GoalsSnapshot { in_fight: true, ..snap(O::MoveAround) }).as_deref(), Some("Tend three glows"), "no combat skill tracked");
    }

    /// NG1 W1 — the words: every new combat-step line is pinned, a title is 6 words at most and 44 characters at most, and so is every line.
    #[test]
    fn ng1_w1_the_combat_step_words_fit_the_doctrine() {
        let mut seen = Vec::new();
        for level in [1, 2] {
            let g = combat_goal(&fighter(level)).unwrap();
            for line in [&g.title, &g.how, &g.reward] { assert!(line.chars().count() <= 44, "{line}"); }
            assert!(g.title.split_whitespace().count() <= 6, "{}", g.title);
            seen.push((g.title, g.how, g.reward));
        }
        assert_eq!(seen, [
            ("Strike the Prowler".to_string(), "Walk up to it, then click or press 1.".to_string(), "Hits train your combat skill.".to_string()),
            ("Level 3 opens Plate and Wall".to_string(), "Level 2 is yours. Keep landing hits.".to_string(), "Plate on key 2 and Wall on key 3.".to_string()),
        ]);
        let card = crate::abundance_journey_echo::goal_line("Level 3 opens Plate and Wall", true);
        assert_eq!(card, "Level 3 opens Plate and Wall · J Goals");
        assert!(card.chars().count() <= crate::abundance_journey_echo::CARD_LINE_MAX);
    }

    /// LEVEL-3-GOAL-1 L3G-G1 — the Level 2 step names the class's own keys 2 and 3, inside the doctrine for every kit, with the J cue.
    #[test]
    fn l3g_g1_the_level_two_step_names_what_level_three_opens_for_every_kit() {
        for class in [shared::persona::ClassChoice::Unset, shared::persona::ClassChoice::Legionnaire, shared::persona::ClassChoice::Vaultlance] {
            let keys = crate::class_kits::key_actions(crate::class_kits::live_kit(class));
            let names = [crate::class_kits::key_name(keys[1]), crate::class_kits::key_name(keys[2])];
            let g = combat_goal(&GoalsSnapshot { kit_keys: names, ..fighter(2) }).unwrap();
            assert_eq!(g.title, format!("Level 3 opens {} and {}", names[0], names[1]), "{class:?}");
            assert_eq!(g.reward, format!("{} on key 2 and {} on key 3.", names[0], names[1]), "{class:?}");
            assert!(g.title.split_whitespace().count() <= 6 && crate::abundance_journey_echo::goal_line(&g.title, true).chars().count() <= 44, "{}", g.title);
            assert!(g.reward.chars().count() <= 44, "{}", g.reward);
        }
        let striker = GoalsSnapshot { kit_keys: ["Lance", "Step"], ..fighter(2) };
        assert_eq!(combat_goal(&striker).unwrap().title, "Level 3 opens Lance and Step");
        assert_eq!(crate::class_kits::KIT_KEYS_LEVEL, COMBAT_STEP_BELOW, "the step points at the level that opens the keys, and is gone there");
        assert_eq!(combat_goal(&fighter(1)).unwrap().title, "Strike the Prowler", "Level 1 is unchanged");
    }

    /// LEVEL-3-GOAL-1 L3G-H1 — in Heartwood with the book held, a Level 2 fighter still sees what Level 3 opens: the step is listed after
    /// the Heartwood goal (which stays first) and the Now card names it in the fight. "Strike the Prowler" is still not listed twice.
    #[test]
    fn l3g_h1_heartwood_at_level_two_keeps_the_level_three_line() {
        let titles = |s: &GoalsSnapshot| derive_goals(s).into_iter().filter(|g| !g.done).map(|g| g.title).collect::<Vec<_>>();
        let held = GoalsSnapshot { combat: Some(2), place: PlaceId::Heartwood, ..book_held() };
        assert_eq!(titles(&held), ["Defeat the Heartwood Prowler", "Level 3 opens Plate and Wall", "Draw from the Verdant well"]);
        assert_eq!(current_goal_title(&held).as_deref(), Some("Defeat the Heartwood Prowler"), "out of reach the fight goal stays first");
        assert_eq!(current_goal_title(&GoalsSnapshot { in_fight: true, ..held.clone() }).as_deref(), Some("Level 3 opens Plate and Wall"));
        let chain = GoalsSnapshot { reach: Some(crate::homeland::ReachStep::Prowler), in_fight: true, ..held.clone() };
        assert_eq!(current_goal_title(&chain).as_deref(), Some("Level 3 opens Plate and Wall"), "the chain's Prowler step too");
        assert!(!titles(&GoalsSnapshot { combat: Some(1), ..held.clone() }).iter().any(|t| t.starts_with("Strike")), "Level 1 is unchanged");
        assert_eq!(titles(&GoalsSnapshot { combat: Some(3), ..held }), ["Defeat the Heartwood Prowler", "Draw from the Verdant well"], "gone at Level 3");
    }

    /// FIND-PICKUP-2 FP2-G1 (was L3G-G2) — with keys 2 and 3 already open (a kept save) there is no Level 2 step: no "Strike on to
    /// Level 3" and no "Level 3 opens" line; Level 1 is unchanged; with the keys shut the Level 2 step names what Level 3 opens.
    #[test]
    fn fp2_g1_open_keys_drop_the_level_two_step() {
        assert_eq!(combat_goal(&GoalsSnapshot { keys_open: true, ..fighter(2) }), None);
        let titles = |s: &GoalsSnapshot| derive_goals(s).into_iter().filter(|g| !g.done).map(|g| g.title).collect::<Vec<_>>();
        assert_eq!(titles(&GoalsSnapshot { keys_open: true, ..fighter(2) }), ["Tend three glows", "Draw from the Verdant well"]);
        assert_eq!(combat_goal(&GoalsSnapshot { keys_open: true, ..fighter(1) }).unwrap().title, "Strike the Prowler");
        assert_eq!(combat_goal(&fighter(2)).unwrap().title, "Level 3 opens Plate and Wall");
    }

    /// GB5 — never more than three open goals, and the order is step, tree, Prowler, oath.
    #[test]
    fn gb5_three_open_goals_at_most() {
        let s = GoalsSnapshot { objective: O::OpenInventory, tree_ready: true, hour_three_held: true, ..Default::default() };
        let goals = derive_goals(&s);
        let titles: Vec<&str> = open(&goals).iter().map(|g| g.title.as_str()).collect();
        assert_eq!(titles, ["Open your inventory", "Chop your tree for wood", "Defeat the Heartwood Prowler"]);
    }

    /// HP9 — HOMELAND-PILOT-1: a Human's homeland step sits right under the hours step; the chain's Prowler step is not listed twice;
    /// the finished chain shows as done; everyone else's list is unchanged.
    #[test]
    fn hp9_the_homeland_chain_shows_on_the_goals_plate() {
        use crate::homeland::ReachStep as R;
        let titles = |s: &GoalsSnapshot| open(&derive_goals(s)).iter().map(|g| g.title.clone()).collect::<Vec<_>>();
        let fresh = GoalsSnapshot { reach: Some(R::Muster), ..snap(O::MoveAround) };
        assert_eq!(titles(&fresh), ["Tend three glows", "Answer the muster beacon", "Draw from the Verdant well"]);
        let road = GoalsSnapshot { reach: Some(R::Road), ..book_held() };
        assert_eq!(titles(&road), ["Walk the Coalition road to the gate", "Defeat the Heartwood Prowler", "Draw from the Verdant well"]);
        let prowler = GoalsSnapshot { reach: Some(R::Prowler), ..book_held() };
        assert_eq!(titles(&prowler).iter().filter(|t| t.contains("Prowler")).count(), 1, "the Prowler is named once");
        let done = derive_goals(&GoalsSnapshot { reach: Some(R::Done), heartwood_clears: 1, ..book_held() });
        assert!(done.iter().any(|g| g.done && g.title == crate::homeland::DONE_LINE));
        assert_eq!(derive_goals(&book_held()), derive_goals(&GoalsSnapshot { reach: None, ..book_held() }), "no homeland, no change");
    }

    /// GB6 — the oath goal walks its own steps: draw, carry, swear.
    #[test]
    fn gb6_the_oath_goal_walks_its_steps() {
        let title = |step: DrawStep, rank: Option<WellswornRank>| derive_goals(&GoalsSnapshot { well_step: step, well_rank: rank, ..book_held() })
            .into_iter().find(|g| g.title.contains("well") || g.title.contains("flask") || g.title.contains("oath")).map(|g| g.title).unwrap();
        assert_eq!(title(DrawStep::Empty, None), "Draw from the Verdant well");
        assert_eq!(title(DrawStep::Flask, Some(WellswornRank::Drawn)), "Carry the flask to the gate");
        assert_eq!(title(DrawStep::Poured, Some(WellswornRank::Drawn)), "Swear the Wellsworn oath");
    }

    /// GB7 — the tree goal is only there when the tree is ready and the player is in Sanctuary.
    #[test]
    fn gb7_the_tree_goal_needs_a_ready_tree_in_sanctuary() {
        let has = |s: &GoalsSnapshot| derive_goals(s).iter().any(|g| g.title.starts_with("Chop"));
        assert!(has(&GoalsSnapshot { tree_ready: true, ..snap(O::OpenInventory) }));
        assert!(!has(&snap(O::OpenInventory)));
        assert!(!has(&GoalsSnapshot { tree_ready: true, place: PlaceId::Heartwood, ..snap(O::OpenInventory) }));
    }

    /// GB8 — honest, plain rewards: every open goal says what it gives; the ones that are only a number or only a door say so; no jargon, no counters, no gold.
    #[test]
    fn gb8_rewards_are_plain_and_honest() {
        let mut all = Vec::new();
        for o in ALL { all.extend(derive_goals(&GoalsSnapshot { tree_ready: true, ..snap(o) })); }
        all.extend(derive_goals(&book_held()));
        assert!(all.iter().filter(|g| !g.done).all(|g| g.reward.len() > 12 && !g.how.is_empty() && !g.title.is_empty()));
        for g in all.iter().filter(|g| g.reward.contains("number on the week sheet")) { assert!(g.reward.contains("nothing to carry"), "{}", g.title); }
        let text = all.iter().map(|g| format!("{} {} {}", g.title, g.how, g.reward)).collect::<Vec<_>>().join("\n");
        for banned in ["XP", "RBE", "lattice", "Lattice", "persona", "Persona", "TOLC", "Objective", "gold", "credit", "Steady", "tier", "/3", "%"] { assert!(!text.contains(banned), "{banned}"); }
        assert!(!goals_text(&all).contains(" 1/"), "no counters");
        assert!(derive_goals(&book_held()).iter().any(|g| g.reward.contains("named find")), "the Prowler reward is the real one: a find you can carry");
    }

    /// GB9 — the text shape: bullet, how, Gives line per open goal; done goals one line each.
    #[test]
    fn gb9_text_shape() {
        let text = goals_text(&derive_goals(&GoalsSnapshot { well_rank: Some(WellswornRank::Sworn), ..book_held() }));
        assert_eq!(text, "• Defeat the Heartwood Prowler\n  Press Esc, open Places, choose Heartwood, then strike with left click.\n  Gives: A chance at a named find you can carry and equip. Your landed hits also train your combat skill.\n(done) The first hours: the book is yours\n(done) Swore the Wellsworn oath");
    }

    /// JOURNEY-CLEAN-1 (G4): every row the plate's "What you have done" list renders, read from the real spawned Text, is player text.
    #[test]
    fn jc3_done_rows_are_player_text() {
        use crate::abundance_journey_echo::*;
        use bevy::prelude::*;
        let mut lines: Vec<JourneyLine> = (0..6).map(|_| JourneyLine { text: "Mercy Transporter carried abundance to durable foundations · journey/os✓ journey/portable✓ lattice/os✓ lattice/portable✓".into(), kind: JourneyKind::Note }).collect();
        lines.push(JourneyLine { text: "Flowed outward · lattice share (total 1.0)".into(), kind: JourneyKind::FlowOutward });
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).insert_resource({ let mut e = AbundanceJourneyEcho::default(); e.lines = lines; e }).add_systems(Startup, spawn_echo_panel).add_systems(Update, update_echo_body).update();
        let w = app.world_mut();
        let body = w.query_filtered::<&Text, With<JourneyEchoBody>>().single(w).unwrap().0.clone();
        assert_eq!(body, "→ Flowed outward · lattice share (total 1.0)", "one real row, no sync rows, no '+N more'");
        let done = goals_text(&derive_goals(&GoalsSnapshot { well_rank: Some(WellswornRank::Sworn), heartwood_clears: 1, reach: Some(crate::homeland::ReachStep::Done), ..book_held() }));
        assert!(body.lines().chain(done.lines()).all(crate::player_words::is_player_text));
    }

    /// GB10 — read-only: no resource writes, no saves, no new reward type.
    #[test]
    fn gb10_look_only() {
        let body = include_str!("goals_book.rs").split("#[cfg(test)]").next().unwrap();
        for banned in ["ResMut", "write_named", "user_persist", "Commands", "Resource"] { assert!(!body.contains(banned), "{banned}"); }
    }
}
