//! NPC-DIALOGUE-PORTRAIT-1 (Phase B, Card 4): regal NPC Dialogue & Portrait panel
//! and living-hub ambient greeting for Sanctuary's quest-giver, Warden Vance.
//!
//! Design doc: serves docs/GDD.md section 6 (Inventory / UI index, which lists
//! docs/UI_AND_VFX_DIRECTION.md) and Sherif's Dec 19 rulings t3328u-t3331u (real
//! quests, NPC quest-givers and lore for the per-peoples starting zones, built
//! like Classic/TBC WoW racial starts and Oblivion, only better). 0 conflicts
//! with Sherif's rulings. Role line keeps the canon "Sanctuary Marshal" title
//! from client/src/starting_quests.rs (the card brief's "Sanctuary Keeper" is
//! not a canon title).
//!
//! - Upgrades the real E Talk loop instead of duplicating it: the panel opens
//!   whenever `StartingQuestState::dialogue_open` is set by QUEST-SANCTUARY-1,
//!   and its Accept / Complete / Continue / Farewell buttons are forwarded to
//!   that card's driver through `PortraitDialogueBridge`, so rewards, toasts,
//!   level-ups and the E-ownership hold stay exactly as before. The legacy text
//!   card stays spawned but hidden while this module presents the dialogue.
//! - Portrait medallion: layered gold frame, royal-purple ring, cobalt crest and
//!   a grounded Marshal bust (broad pauldrons, gorget, visored helm with a
//!   flat gold-trimmed brow ridge), with the role subtitle.
//! - Quest-stage narrative (available / in progress / ready to turn in /
//!   completed), structured Objectives with live progress and checkmarks, and
//!   Rewards preview chips.
//! - Oblivion-style lore topics (Sanctuary, The Threshold, The Forge, Mercy
//!   Journey, plus the quest topic) swap the dialogue body with a short fade.
//! - Living hub: a warm overhead greeting near Warden Vance when the player
//!   walks up, auto-fading, with a cooldown and a leave-radius re-arm. It is
//!   display-only (no input, no prompt term), so strikes are never blocked and
//!   STRIKE_OVER_PROMPT is untouched.
//! - Coexistence (r2): when Title, pause, licences, Places, Keybinds (O),
//!   Inventory (I), the World Map (Y) or My Mercy Journey (M) covers an open
//!   dialogue, the dialogue closes before the QUEST-SANCTUARY-1 driver reads
//!   E / Enter / Esc, so it is never left open invisibly. Reads no key of its
//!   own.

use bevy::prelude::*;
use bevy::ui::{Pressed, UiTargetCamera};
use bevy::ui_widgets::Button;

use crate::abundance_journey_echo::AbundanceJourneyEcho;
use crate::hex_travel::HexTravelState;
use crate::human_inventory::HumanInventory;
use crate::human_presence::SoftPresence;
use crate::keybind_remap::{CaptureState, KeybindPanel};
use crate::map_minimap::MapState;
use crate::starting_quests::{
    PortraitDialogueBridge, QuestGiver, QuestObjectiveKind, QuestPhase, StartingQuestState,
    QUEST_GIVER_SPOT,
};
use crate::title_screen::{HouseLabel, LaunchDoor};
use crate::ui_above_world::{LivedUiCamera, LIVED_UI_Z_LEDGER};
use crate::ui_kit;

// --- Palette: deep obsidian / indigo panels, gold borders, royal purple and cobalt accents. ---
const PANEL_BG: Color = Color::srgb(0.045, 0.035, 0.090);
const INSET_BG: Color = Color::srgb(0.075, 0.055, 0.140);
const CHIP_BG: Color = Color::srgb(0.120, 0.080, 0.230);
const GOLD: Color = Color::srgb(0.86, 0.70, 0.32);
const GOLD_SOFT: Color = Color::srgb(0.95, 0.84, 0.54);
const PURPLE: Color = Color::srgb(0.55, 0.36, 0.86);
const PURPLE_DEEP: Color = Color::srgb(0.26, 0.12, 0.46);
const PURPLE_BTN: Color = Color::srgb(0.22, 0.10, 0.36);
const COBALT: Color = Color::srgb(0.14, 0.34, 0.86);
const COBALT_DEEP: Color = Color::srgb(0.08, 0.16, 0.46);
const LOGO_ORANGE: Color = Color::srgb(1.0, 0.55, 0.16);
const TEXT_MAIN: Color = Color::srgb(0.95, 0.93, 0.99);
const TEXT_DIM: Color = Color::srgb(0.74, 0.70, 0.86);
const DONE_GREEN: Color = Color::srgb(0.36, 0.90, 0.62);
const HELM_STEEL: Color = Color::srgb(0.70, 0.76, 0.90);
const VISOR: Color = Color::srgb(0.10, 0.08, 0.20);
const RUBY: Color = Color::srgb(0.92, 0.16, 0.36);

/// Every colour this panel paints, for the vivid regal palette guard.
pub const PALETTE: [[f32; 3]; 17] = [
    [0.045, 0.035, 0.090],
    [0.075, 0.055, 0.140],
    [0.120, 0.080, 0.230],
    [0.86, 0.70, 0.32],
    [0.95, 0.84, 0.54],
    [0.55, 0.36, 0.86],
    [0.26, 0.12, 0.46],
    [0.22, 0.10, 0.36],
    [0.14, 0.34, 0.86],
    [0.08, 0.16, 0.46],
    [1.0, 0.55, 0.16],
    [0.95, 0.93, 0.99],
    [0.74, 0.70, 0.86],
    [0.36, 0.90, 0.62],
    [0.70, 0.76, 0.90],
    [0.10, 0.08, 0.20],
    [0.92, 0.16, 0.36],
];

pub const PANEL_WIDTH_PX: f32 = 780.0;
/// Seconds for the lore-topic body cross-fade.
pub const BODY_FADE_SECS: f32 = 0.28;
/// Ground distance (m) at which Warden Vance greets an approaching player.
pub const BARK_RANGE: f32 = 6.5;
/// Walking past this distance (m) re-arms the greeting.
pub const BARK_LEAVE_RANGE: f32 = 9.5;
/// Greeting visible time (s), including the fade-out.
pub const BARK_SHOW_SECS: f32 = 5.0;
pub const BARK_FADE_SECS: f32 = 1.2;
/// Minimum seconds between greetings.
pub const BARK_COOLDOWN_SECS: f32 = 40.0;
/// Height (m) above the quest-giver base where the greeting floats.
const BARK_LIFT: f32 = 4.4;
const BARK_W_PX: f32 = 330.0;

// --- NPC metadata ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HubNpc {
    WardenVance,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NpcMeta {
    pub npc: HubNpc,
    pub name: &'static str,
    pub role: &'static str,
    pub banner: &'static str,
}

pub const WARDEN_VANCE: NpcMeta = NpcMeta {
    npc: HubNpc::WardenVance,
    name: "Warden Vance",
    role: "Sanctuary Marshal",
    banner: "Coalition Reach · Sanctuary Prime",
};

/// Sanctuary hub NPCs this panel can present (Warden Vance is the one hub quest-giver today).
pub const HUB_NPCS: [NpcMeta; 1] = [WARDEN_VANCE];

/// Role subtitle, e.g. `WARDEN VANCE · SANCTUARY MARSHAL`.
pub fn role_subtitle(meta: &NpcMeta) -> String {
    format!(
        "{} · {}",
        meta.name.to_uppercase(),
        meta.role.to_uppercase()
    )
}

// --- Quest-stage dialogue -------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DialogueStage {
    #[default]
    Available,
    InProgress,
    ReadyToTurnIn,
    Completed,
}

impl DialogueStage {
    pub fn from_phase(phase: QuestPhase) -> Self {
        match phase {
            QuestPhase::Available => Self::Available,
            QuestPhase::Active => Self::InProgress,
            QuestPhase::ReadyToTurnIn => Self::ReadyToTurnIn,
            QuestPhase::AllCompleted => Self::Completed,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Available => "QUEST AVAILABLE",
            Self::InProgress => "IN PROGRESS",
            Self::ReadyToTurnIn => "READY TO TURN IN",
            Self::Completed => "CHAIN COMPLETE",
        }
    }
}

/// The quest facts the panel draws, copied from the live `StartingQuestState`.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct QuestView {
    pub stage: DialogueStage,
    pub quest_index: usize,
    pub title: String,
    pub lore: String,
    pub turn_in_lore: String,
    pub objective_label: String,
    pub objective: Option<QuestObjectiveKind>,
    pub progress: u32,
    pub target: u32,
    pub mined: bool,
    pub forged: bool,
    pub reward_summary: String,
    pub completed_titles: Vec<String>,
}

pub fn quest_view(state: &StartingQuestState) -> QuestView {
    if state.heartwood_dialogue {
        return heartwood_quest_view(state);
    }
    if state.depths_dialogue {
        return depths_quest_view(state);
    }
    if state.well_dialogue {
        return well_quest_view(state);
    }
    if state.taun_dialogue {
        return taun_quest_view(state);
    }
    if state.tbs_dialogue {
        return tbs_quest_view(state);
    }
    if state.stalactite_dialogue {
        return stalactite_quest_view(state);
    }
    if state.unbound_dialogue {
        return unbound_quest_view(state);
    }
    let stage = DialogueStage::from_phase(state.phase);
    let zone = state.sanctuary_zone();
    let completed_titles = state
        .completed_ids
        .iter()
        .filter_map(|id| zone.quests.iter().find(|q| q.id == *id))
        .map(|q| q.title.to_string())
        .collect();
    let mut v = QuestView {
        stage,
        quest_index: state.quest_index,
        completed_titles,
        ..default()
    };
    if let Some(q) = state.current_quest() {
        v.title = q.title.to_string();
        v.lore = q.lore.to_string();
        v.turn_in_lore = q.turn_in_lore.to_string();
        v.objective_label = q.objective_label.to_string();
        v.objective = Some(q.objective);
        v.progress = state.progress.min(q.target);
        v.target = q.target;
        v.mined = state.mined_in_quest;
        v.forged = state.forged_in_quest;
        v.reward_summary = q.reward.summary.to_string();
    }
    v
}


fn heartwood_quest_view(state: &StartingQuestState) -> QuestView {
    let q = crate::starting_quests::heartwood_quest();
    let stage = DialogueStage::from_phase(state.heartwood_phase);
    QuestView {
        stage,
        quest_index: 0,
        title: q.title.to_string(),
        lore: q.lore.to_string(),
        turn_in_lore: q.turn_in_lore.to_string(),
        objective_label: q.objective_label.to_string(),
        objective: Some(q.objective),
        progress: state.heartwood_progress.min(q.target),
        target: q.target,
        mined: false,
        forged: false,
        reward_summary: q.reward.summary.to_string(),
        completed_titles: Vec::new(),
    }
}

fn depths_quest_view(state: &StartingQuestState) -> QuestView {
    let q = crate::starting_quests::depths_quest();
    let stage = DialogueStage::from_phase(state.depths_phase);
    QuestView {
        stage,
        quest_index: 0,
        title: q.title.to_string(),
        lore: q.lore.to_string(),
        turn_in_lore: q.turn_in_lore.to_string(),
        objective_label: q.objective_label.to_string(),
        objective: Some(q.objective),
        progress: state.depths_progress.min(q.target),
        target: q.target,
        mined: false,
        forged: false,
        reward_summary: q.reward.summary.to_string(),
        completed_titles: Vec::new(),
    }
}

fn well_quest_view(state: &StartingQuestState) -> QuestView {
    let q = crate::quest_the_well::well_quest();
    let stage = DialogueStage::from_phase(state.well_phase);
    QuestView {
        stage,
        quest_index: 0,
        title: q.title.to_string(),
        lore: q.lore.to_string(),
        turn_in_lore: q.turn_in_lore.to_string(),
        objective_label: q.objective_label.to_string(),
        objective: Some(q.objective),
        progress: state.well_progress.min(q.target),
        target: q.target,
        mined: false,
        forged: false,
        reward_summary: q.reward.summary.to_string(),
        completed_titles: Vec::new(),
    }
}

fn taun_quest_view(state: &StartingQuestState) -> QuestView {
    let q = crate::quest_taun::taun_quest();
    let stage = DialogueStage::from_phase(state.taun_phase);
    QuestView {
        stage,
        quest_index: 0,
        title: q.title.to_string(),
        lore: q.lore.to_string(),
        turn_in_lore: q.turn_in_lore.to_string(),
        objective_label: q.objective_label.to_string(),
        objective: Some(q.objective),
        progress: state.taun_progress.min(q.target),
        target: q.target,
        mined: false,
        forged: false,
        reward_summary: q.reward.summary.to_string(),
        completed_titles: Vec::new(),
    }
}

fn unbound_quest_view(state: &StartingQuestState) -> QuestView {
    let q = crate::quest_unbound::unbound_quest();
    let stage = DialogueStage::from_phase(state.unbound_phase);
    QuestView {
        stage,
        quest_index: 0,
        title: q.title.to_string(),
        lore: q.lore.to_string(),
        turn_in_lore: q.turn_in_lore.to_string(),
        objective_label: q.objective_label.to_string(),
        objective: Some(q.objective),
        progress: state.unbound_progress.min(q.target),
        target: q.target,
        mined: false,
        forged: false,
        reward_summary: q.reward.summary.to_string(),
        completed_titles: Vec::new(),
    }
}

fn stalactite_quest_view(state: &StartingQuestState) -> QuestView {
    let q = crate::quest_stalactite::stalactite_quest();
    let stage = DialogueStage::from_phase(state.stalactite_phase);
    QuestView {
        stage,
        quest_index: 0,
        title: q.title.to_string(),
        lore: q.lore.to_string(),
        turn_in_lore: q.turn_in_lore.to_string(),
        objective_label: q.objective_label.to_string(),
        objective: Some(q.objective),
        progress: state.stalactite_progress.min(q.target),
        target: q.target,
        mined: false,
        forged: false,
        reward_summary: q.reward.summary.to_string(),
        completed_titles: Vec::new(),
    }
}

fn tbs_quest_view(state: &StartingQuestState) -> QuestView {
    let q = crate::quest_tbs::tbs_quest();
    let stage = DialogueStage::from_phase(state.tbs_phase);
    QuestView {
        stage,
        quest_index: 0,
        title: q.title.to_string(),
        lore: q.lore.to_string(),
        turn_in_lore: q.turn_in_lore.to_string(),
        objective_label: q.objective_label.to_string(),
        objective: Some(q.objective),
        progress: state.tbs_progress.min(q.target),
        target: q.target,
        mined: false,
        forged: false,
        reward_summary: q.reward.summary.to_string(),
        completed_titles: Vec::new(),
    }
}

/// Quest topic label in the topic list.
pub fn quest_topic_label(v: &QuestView) -> String {
    if v.stage == DialogueStage::Completed {
        "Sanctuary's Charge".to_string()
    } else {
        v.title.clone()
    }
}

/// Stage narrative spoken by Warden Vance on the quest topic.
pub fn stage_narrative(v: &QuestView) -> String {
    match v.stage {
        DialogueStage::Available => {
            if v.quest_index == 0 {
                v.lore.clone()
            } else {
                format!("Well met again, traveler. {}", v.lore)
            }
        }
        DialogueStage::InProgress => format!(
            "The work is not finished yet, traveler. {}: {} of {}. Return to me when it is done.",
            v.objective_label, v.progress, v.target
        ),
        DialogueStage::ReadyToTurnIn => v.turn_in_lore.clone(),
        DialogueStage::Completed => {
            "You have completed the Sanctuary Prime opening chain. The courtyard beacons are active, the Forge burns, and the Reach road is open ahead of you. Ask me anything about Sanctuary."
                .to_string()
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjectiveLine {
    pub text: String,
    pub done: bool,
}

/// Structured objective rows with live progress and checkmarks.
pub fn objective_lines(v: &QuestView) -> Vec<ObjectiveLine> {
    let ready = matches!(v.stage, DialogueStage::ReadyToTurnIn);
    match (v.stage, v.objective) {
        (DialogueStage::Completed, _) => {
            let mut rows: Vec<ObjectiveLine> = v
                .completed_titles
                .iter()
                .map(|t| ObjectiveLine {
                    text: t.clone(),
                    done: true,
                })
                .collect();
            // r2: keep the legacy card's next-step signpost.
            rows.push(ObjectiveLine {
                text: CHAIN_COMPLETE_OBJECTIVE.to_string(),
                done: false,
            });
            rows
        }
        (_, Some(QuestObjectiveKind::MineAndForge)) => {
            let started = v.stage != DialogueStage::Available;
            let mined = started && (v.mined || ready || v.progress >= 1);
            let forged = started && (v.forged || ready || v.progress >= 2);
            vec![
                ObjectiveLine {
                    text: format!("Mine ore from an Ore Vein ({}/1)", u32::from(mined)),
                    done: mined,
                },
                ObjectiveLine {
                    text: format!(
                        "Forge a blade at the Sanctuary Forge ({}/1)",
                        u32::from(forged)
                    ),
                    done: forged,
                },
            ]
        }
        (_, Some(_)) => {
            let progress = if v.stage == DialogueStage::Available {
                0
            } else {
                v.progress
            };
            vec![ObjectiveLine {
                text: format!("{} ({}/{})", v.objective_label, progress, v.target),
                done: ready || (v.target > 0 && progress >= v.target),
            }]
        }
        (_, None) => Vec::new(),
    }
}

/// Reward preview chips.
pub fn reward_chips(v: &QuestView) -> Vec<String> {
    if v.stage == DialogueStage::Completed {
        // r2: the legacy card's completed-chain status line.
        return vec![CHAIN_COMPLETE_STATUS.to_string()];
    }
    if v.reward_summary.is_empty() {
        return vec!["Sanctuary's thanks".to_string()];
    }
    v.reward_summary
        .split('·')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

// --- Actions --------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogueAction {
    Accept,
    Complete,
    Continue,
    Farewell,
}

/// Primary button for the current stage.
pub fn primary_action(stage: DialogueStage) -> DialogueAction {
    match stage {
        DialogueStage::Available => DialogueAction::Accept,
        DialogueStage::ReadyToTurnIn => DialogueAction::Complete,
        DialogueStage::InProgress | DialogueStage::Completed => DialogueAction::Continue,
    }
}

pub fn action_label(action: DialogueAction) -> &'static str {
    match action {
        DialogueAction::Accept => "Accept",
        DialogueAction::Complete => "Complete",
        DialogueAction::Continue => "Continue",
        DialogueAction::Farewell => "Farewell",
    }
}

/// Forward a panel action to the QUEST-SANCTUARY-1 driver.
pub fn forward_action(bridge: &mut PortraitDialogueBridge, action: DialogueAction) {
    match action {
        DialogueAction::Farewell => bridge.close_request = true,
        DialogueAction::Accept | DialogueAction::Complete | DialogueAction::Continue => {
            bridge.primary_request = true;
        }
    }
}

// --- Oblivion-style lore topics -------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum LoreTopic {
    #[default]
    Quest,
    Sanctuary,
    Threshold,
    Forge,
    MercyJourney,
    /// RACIAL-STARTERS-1: the player's own people and homeland.
    Peoples,
}

impl LoreTopic {
    pub const LORE: [Self; 5] = [
        Self::Sanctuary,
        Self::Threshold,
        Self::Forge,
        Self::MercyJourney,
        Self::Peoples,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Quest => "Your Charge",
            Self::Sanctuary => "Sanctuary",
            Self::Threshold => "The Threshold",
            Self::Forge => "The Forge",
            Self::MercyJourney => "Mercy Journey",
            Self::Peoples => "Your People",
        }
    }
}

/// Lore body for a topic. The quest topic speaks the stage narrative.
/// The peoples topic speaks the Human profile (see `topic_body_for`).
pub fn topic_body(topic: LoreTopic, v: &QuestView) -> String {
    topic_body_for(topic, v, crate::starting_quests::PeoplesId::Human)
}

/// RACIAL-STARTERS-1: lore body for a topic, with the peoples topic and the
/// opening marshal greeting taken from that people's `RacialStarterProfile`.
pub fn topic_body_for(
    topic: LoreTopic,
    v: &QuestView,
    peoples: crate::starting_quests::PeoplesId,
) -> String {
    let profile = crate::racial_starters::profile_for(peoples);
    match topic {
        LoreTopic::Peoples => {
            format!("{} {}", profile.marshal_greeting, profile.lore_topic_body)
        }
        LoreTopic::Quest => stage_narrative(v),
        LoreTopic::Sanctuary => "Sanctuary Prime is the Coalition's sheltered yard, home to Humans and Ambrosians alike. The Coalition watch keeps the yard safe, and no blade may harm another soul inside it.".to_string(),
        LoreTopic::Threshold => "Past the Reach gate the land climbs toward Heartwood and the Threshold shelf above it. Hostiles prowl the Reach edge, and the Threshold Sentry is the one hostile droid that walks those heights.".to_string(),
        LoreTopic::Forge => "The Sanctuary Forge turns Ore Vein ore into steel. Mine a vein, hammer a blade at the anvil, and temper it further; even plain gear can carry a Conqueror's +N edge.".to_string(),
        LoreTopic::MercyJourney => "Your Mercy Journey is the record of what you have tended, carried and restored. Press M whenever you wish to read it; mercy kept is strength kept.".to_string(),
    }
}

// --- Guards ---------------------------------------------------------------------------------

/// Screen / panel state the dialogue and greeting must respect.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GuardInput {
    pub in_yard: bool,
    pub menu_captured: bool,
    pub keybinds_open: bool,
    pub keybind_capturing: bool,
    pub inventory_open: bool,
    pub world_map_open: bool,
    pub journey_open: bool,
    pub dialogue_open: bool,
    pub in_sanctuary: bool,
}

/// The portrait panel shows only for an open dialogue in the live yard, with no
/// menu, Keybinds capture, Inventory, World Map or Mercy Journey over it.
pub fn panel_visible(g: &GuardInput) -> bool {
    g.dialogue_open
        && g.in_yard
        && g.in_sanctuary
        && !g.menu_captured
        && !g.keybinds_open
        && !g.keybind_capturing
        && !g.inventory_open
        && !g.world_map_open
        && !g.journey_open
}

/// The ambient greeting never shows over the dialogue, menus or other panels.
pub fn bark_allowed(g: &GuardInput) -> bool {
    g.in_yard
        && g.in_sanctuary
        && !g.dialogue_open
        && !g.menu_captured
        && !g.keybinds_open
        && !g.inventory_open
        && !g.world_map_open
        && !g.journey_open
}

// --- Ambient greeting lifecycle -------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct BarkState {
    /// Seconds since the current greeting began; None while silent.
    pub showing_for: Option<f32>,
    /// Seconds since the last greeting began; None if never greeted.
    pub since_last: Option<f32>,
    /// False after a greeting until the player walks beyond `BARK_LEAVE_RANGE`.
    pub armed: bool,
    pub greeted_once: bool,
}

impl BarkState {
    pub fn new() -> Self {
        Self {
            armed: true,
            ..default()
        }
    }

    /// Advance by `dt` seconds with the player `dist` metres from Warden Vance.
    pub fn tick(&mut self, dt: f32, dist: f32, allowed: bool) {
        if let Some(s) = self.since_last.as_mut() {
            *s += dt;
        }
        if self.greeted_once && dist > BARK_LEAVE_RANGE {
            self.armed = true;
        }
        if let Some(t) = self.showing_for.as_mut() {
            *t += dt;
            if *t >= BARK_SHOW_SECS || !allowed {
                self.showing_for = None;
            }
            return;
        }
        let cooled = self.since_last.is_none_or(|s| s >= BARK_COOLDOWN_SECS);
        if allowed && self.armed && cooled && dist <= BARK_RANGE {
            self.showing_for = Some(0.0);
            self.since_last = Some(0.0);
            self.armed = false;
            self.greeted_once = true;
        }
    }

    /// Opacity of the greeting, 1 while held and fading over the last `BARK_FADE_SECS`.
    pub fn alpha(&self) -> f32 {
        match self.showing_for {
            None => 0.0,
            Some(t) => {
                let left = BARK_SHOW_SECS - t;
                (left / BARK_FADE_SECS).clamp(0.0, 1.0)
            }
        }
    }
}

/// Stage-aware greeting line.
pub fn bark_line(stage: DialogueStage) -> &'static str {
    match stage {
        DialogueStage::Available => "Well met, traveler. Sanctuary has need of you.",
        DialogueStage::InProgress => "Good to see you, traveler. How goes your charge?",
        DialogueStage::ReadyToTurnIn => "There you are! Come, tell me how it went.",
        DialogueStage::Completed => "Welcome back, friend of Sanctuary.",
    }
}

// --- Resources & components -----------------------------------------------------------------

#[derive(Resource, Debug, Default)]
pub struct PortraitPanelState {
    pub topic: LoreTopic,
    pub fade: f32,
    pub was_open: bool,
    pub body: String,
}

#[derive(Resource, Debug, Default)]
pub struct HubBark(pub BarkState);

#[derive(Component)]
struct PortraitRoot;
#[derive(Component)]
struct BarkRoot;
#[derive(Component)]
struct BarkText;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum PanelText {
    Banner,
    Role,
    Stage,
    Body,
    QuestStep,
    PrimaryLabel,
    Hint,
}

#[derive(Component, Clone, Copy)]
struct TopicBtn(LoreTopic);
#[derive(Component, Clone, Copy)]
struct TopicLabel(LoreTopic);
#[derive(Component)]
struct PrimaryBtn;
#[derive(Component)]
struct FarewellBtn;
#[derive(Component, Clone, Copy)]
struct ObjectiveRow(usize);
#[derive(Component, Clone, Copy)]
struct ObjectiveMark(usize);
#[derive(Component)]
struct ObjectiveMarkText;
#[derive(Component, Clone, Copy)]
struct ObjectiveText(usize);
#[derive(Component, Clone, Copy)]
struct RewardChip(usize);
#[derive(Component, Clone, Copy)]
struct RewardChipText(usize);

const OBJECTIVE_ROWS: usize = 3;
const REWARD_CHIPS: usize = 4;

/// r2: completed-chain lines carried over verbatim from the legacy card
/// (`drive_quest_dialogue`, QUEST-SANCTUARY-1), so the portrait panel keeps the
/// "Explore Coalition Reach & Heartwood" signpost after the opening chain.
pub const CHAIN_COMPLETE_HEADING: &str = "Sanctuary Prime Secured";
pub const CHAIN_COMPLETE_OBJECTIVE: &str = "Objective: Explore Coalition Reach & Heartwood";
pub const CHAIN_COMPLETE_STATUS: &str = "All 3 Sanctuary opening quests completed";

fn circle(size: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        width: Val::Px(size),
        height: Val::Px(size),
        left: Val::Px((MEDALLION - size) * 0.5),
        top: Val::Px((MEDALLION - size) * 0.5),
        border_radius: BorderRadius::all(Val::Percent(50.0)),
        ..default()
    }
}

const MEDALLION: f32 = 150.0;

fn abs(left: f32, top: f32, w: f32, h: f32, radius: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(left),
        top: Val::Px(top),
        width: Val::Px(w),
        height: Val::Px(h),
        border_radius: BorderRadius::all(Val::Px(radius)),
        ..default()
    }
}

/// CANON-POLISH-1: named parts of the Marshal portrait medallion.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum PortraitPart {
    Pauldron,
    Gorget,
    Helm,
    BrowRidge,
    Visor,
}

#[derive(Component)]
struct MarshalPortraitRoot;

#[derive(Component)]
struct DraekPortraitRoot;

/// QUEST-DEPTHS-1: Draek Dominion Commander medallion.
/// Obsidian and violet chitin plates, overlapping pauldrons, amethyst eyes.
fn spawn_draek_medallion(p: &mut ChildSpawnerCommands) {
    const OBSIDIAN: Color = Color::srgb(0.07, 0.05, 0.10);
    const CHITIN: Color = Color::srgb(0.28, 0.12, 0.42);
    const PLATE: Color = Color::srgb(0.42, 0.20, 0.62);
    const AMETHYST: Color = Color::srgb(0.72, 0.38, 0.98);
    const SEAM: Color = Color::srgb(0.58, 0.28, 0.86);
    p.spawn((Node {
        width: Val::Px(MEDALLION),
        height: Val::Px(MEDALLION),
        ..default()
    },))
        .with_children(|m| {
            m.spawn((circle(MEDALLION), BackgroundColor(SEAM)));
            m.spawn((circle(MEDALLION - 10.0), BackgroundColor(OBSIDIAN)));
            m.spawn((
                circle(MEDALLION - 18.0),
                BackgroundColor(CHITIN),
                BorderColor::all(PLATE),
            ));
            // Overlapping chitin pauldrons.
            m.spawn((abs(10.0, 96.0, 50.0, 30.0, 8.0), BackgroundColor(PLATE)));
            m.spawn((abs(90.0, 96.0, 50.0, 30.0, 8.0), BackgroundColor(PLATE)));
            m.spawn((abs(16.0, 104.0, 38.0, 18.0, 6.0), BackgroundColor(OBSIDIAN)));
            m.spawn((abs(96.0, 104.0, 38.0, 18.0, 6.0), BackgroundColor(OBSIDIAN)));
            // Plated cuirass with a violet seam.
            m.spawn((abs(40.0, 108.0, 70.0, 40.0, 8.0), BackgroundColor(CHITIN)));
            m.spawn((abs(72.0, 112.0, 6.0, 30.0, 2.0), BackgroundColor(SEAM)));
            // Angular helm, not a reptile snout.
            m.spawn((abs(46.0, 36.0, 58.0, 62.0, 6.0), BackgroundColor(OBSIDIAN)));
            m.spawn((abs(50.0, 40.0, 50.0, 18.0, 4.0), BackgroundColor(PLATE)));
            m.spawn((abs(42.0, 58.0, 12.0, 32.0, 3.0), BackgroundColor(CHITIN)));
            m.spawn((abs(96.0, 58.0, 12.0, 32.0, 3.0), BackgroundColor(CHITIN)));
            // Amethyst eyes.
            m.spawn((abs(56.0, 66.0, 12.0, 8.0, 3.0), BackgroundColor(AMETHYST)));
            m.spawn((abs(82.0, 66.0, 12.0, 8.0, 3.0), BackgroundColor(AMETHYST)));
            m.spawn((abs(48.0, 54.0, 54.0, 5.0, 2.0), BackgroundColor(SEAM)));
        });
}

fn sync_draek_portrait(
    quests: Option<Res<StartingQuestState>>,
    mut marshal: Query<&mut Visibility, (With<MarshalPortraitRoot>, Without<DraekPortraitRoot>)>,
    mut draek: Query<&mut Visibility, (With<DraekPortraitRoot>, Without<MarshalPortraitRoot>)>,
) {
    let show_draek = quests.as_deref().is_some_and(|q| q.depths_dialogue && q.dialogue_open);
    for mut vis in &mut marshal {
        vis.set_if_neq(if show_draek {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
    for mut vis in &mut draek {
        vis.set_if_neq(if show_draek {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// Layered stylized portrait medallion of the Sanctuary Marshal.
fn spawn_medallion(p: &mut ChildSpawnerCommands) {
    p.spawn((Node {
        width: Val::Px(MEDALLION),
        height: Val::Px(MEDALLION),
        ..default()
    },))
        .with_children(|m| {
            // Gold outer frame, royal-purple ring, cobalt crest field.
            m.spawn((circle(MEDALLION), BackgroundColor(GOLD)));
            m.spawn((circle(MEDALLION - 10.0), BackgroundColor(PURPLE_DEEP)));
            m.spawn((
                circle(MEDALLION - 18.0),
                BackgroundColor(COBALT_DEEP),
                BorderColor::all(PURPLE),
                bevy::ui::Outline {
                    width: Val::Px(2.0),
                    offset: Val::Px(0.0),
                    color: PURPLE,
                },
            ));
            // Broad armoured pauldrons, layered gold over cobalt plate.
            m.spawn((
                abs(14.0, 100.0, 44.0, 28.0, 12.0),
                BackgroundColor(GOLD),
                PortraitPart::Pauldron,
            ));
            m.spawn((
                abs(92.0, 100.0, 44.0, 28.0, 12.0),
                BackgroundColor(GOLD),
                PortraitPart::Pauldron,
            ));
            m.spawn((abs(18.0, 105.0, 36.0, 20.0, 9.0), BackgroundColor(COBALT)));
            m.spawn((abs(96.0, 105.0, 36.0, 20.0, 9.0), BackgroundColor(COBALT)));
            // Cuirass with a ruby heraldic buckle.
            m.spawn((abs(38.0, 110.0, 74.0, 38.0, 12.0), BackgroundColor(COBALT)));
            m.spawn((
                abs(38.0, 110.0, 74.0, 38.0, 12.0),
                BorderColor::all(GOLD),
                bevy::ui::Outline {
                    width: Val::Px(2.0),
                    offset: Val::Px(-2.0),
                    color: GOLD,
                },
            ));
            m.spawn((abs(67.0, 122.0, 16.0, 16.0, 4.0), BackgroundColor(RUBY)));
            // High collar and gorget rising to the chin.
            m.spawn((
                abs(54.0, 96.0, 42.0, 18.0, 5.0),
                BackgroundColor(GOLD),
                PortraitPart::Gorget,
            ));
            m.spawn((
                abs(58.0, 100.0, 34.0, 11.0, 3.0),
                BackgroundColor(HELM_STEEL),
            ));
            // Visored Coalition helm: flat crown, cheek guards, dark visor slit.
            m.spawn((
                abs(48.0, 40.0, 54.0, 60.0, 10.0),
                BackgroundColor(HELM_STEEL),
                PortraitPart::Helm,
            ));
            m.spawn((abs(48.0, 40.0, 54.0, 16.0, 6.0), BackgroundColor(COBALT)));
            m.spawn((abs(44.0, 62.0, 10.0, 34.0, 4.0), BackgroundColor(COBALT)));
            m.spawn((abs(96.0, 62.0, 10.0, 34.0, 4.0), BackgroundColor(COBALT)));
            // Clean flat brow ridge with gold trim, and the visor slit below it.
            m.spawn((
                abs(46.0, 56.0, 58.0, 7.0, 2.0),
                BackgroundColor(GOLD),
                PortraitPart::BrowRidge,
            ));
            m.spawn((
                abs(54.0, 67.0, 42.0, 8.0, 2.0),
                BackgroundColor(VISOR),
                PortraitPart::Visor,
            ));
            m.spawn((abs(73.0, 75.0, 4.0, 18.0, 1.0), BackgroundColor(GOLD)));
        });
}

fn spawn_panel(mut cmd: Commands) {
    cmd.spawn((
        PortraitRoot,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            top: Val::Px(150.0),
            margin: UiRect::left(Val::Px(-PANEL_WIDTH_PX * 0.5 + 30.0)),
            width: Val::Px(PANEL_WIDTH_PX),
            padding: UiRect::all(Val::Px(4.0)),
            border: UiRect::all(Val::Px(3.0)),
            border_radius: BorderRadius::all(Val::Px(14.0)),
            flex_direction: FlexDirection::Column,
            ..default()
        },
        BackgroundColor(GOLD),
        BorderColor::all(GOLD_SOFT),
        GlobalZIndex(LIVED_UI_Z_LEDGER + 2),
        Visibility::Hidden,
    ))
    .with_children(|frame| {
        frame
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::all(Val::Px(18.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(18.0),
                    ..default()
                },
                BackgroundColor(PANEL_BG),
                BorderColor::all(PURPLE),
            ))
            .with_children(|body| {
                // Left: portrait medallion, role subtitle, topic list.
                body.spawn(Node {
                    width: Val::Px(176.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(10.0),
                    ..default()
                })
                .with_children(|left| {
                    left.spawn((
                        MarshalPortraitRoot,
                        Node {
                            width: Val::Px(MEDALLION),
                            height: Val::Px(MEDALLION),
                            ..default()
                        },
                        Visibility::Inherited,
                    ))
                    .with_children(|slot| {
                        spawn_medallion(slot);
                    });
                    left.spawn((
                        DraekPortraitRoot,
                        Node {
                            width: Val::Px(MEDALLION),
                            height: Val::Px(MEDALLION),
                            ..default()
                        },
                        Visibility::Hidden,
                    ))
                    .with_children(|slot| {
                        spawn_draek_medallion(slot);
                    });
                    left.spawn((
                        Text::new(role_subtitle(&WARDEN_VANCE)),
                        ui_kit::font(15.0),
                        TextColor(GOLD_SOFT),
                        TextLayout::justify(Justify::Center),
                        PanelText::Role,
                    ));
                    left.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(5.0),
                            padding: UiRect::top(Val::Px(6.0)),
                            border: UiRect::top(Val::Px(1.0)),
                            ..default()
                        },
                        BorderColor::all(PURPLE_DEEP),
                    ))
                    .with_children(|topics| {
                        topics.spawn((
                            Text::new("TOPICS"),
                            ui_kit::font(12.0),
                            TextColor(PURPLE),
                            TextLayout::justify(Justify::Center),
                            Node {
                                align_self: AlignSelf::Center,
                                ..default()
                            },
                        ));
                        for topic in std::iter::once(LoreTopic::Quest).chain(LoreTopic::LORE) {
                            topics
                                .spawn((
                                    Button,
                                    TopicBtn(topic),
                                    Node {
                                        width: Val::Percent(100.0),
                                        padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                                        border: UiRect::all(Val::Px(1.5)),
                                        border_radius: BorderRadius::all(Val::Px(6.0)),
                                        justify_content: JustifyContent::Center,
                                        ..default()
                                    },
                                    BackgroundColor(INSET_BG),
                                    BorderColor::all(PURPLE_DEEP),
                                ))
                                .with_children(|b| {
                                    b.spawn((
                                        Text::new(topic.label()),
                                        ui_kit::font(15.0),
                                        TextColor(TEXT_MAIN),
                                        TopicLabel(topic),
                                    ));
                                });
                        }
                    });
                });

                // Right: banner, title, stage, body, objectives, rewards, actions.
                body.spawn(Node {
                    flex_grow: 1.0,
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(9.0),
                    ..default()
                })
                .with_children(|right| {
                    right
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|top| {
                            top.spawn((
                                Text::new(WARDEN_VANCE.banner),
                                ui_kit::font(13.0),
                                TextColor(TEXT_DIM),
                                PanelText::Banner,
                            ));
                            top.spawn((
                                Node {
                                    padding: UiRect::axes(Val::Px(10.0), Val::Px(3.0)),
                                    border: UiRect::all(Val::Px(1.5)),
                                    border_radius: BorderRadius::all(Val::Px(10.0)),
                                    ..default()
                                },
                                BackgroundColor(PURPLE_BTN),
                                BorderColor::all(GOLD),
                            ))
                            .with_children(|chip| {
                                chip.spawn((
                                    Text::new("QUEST AVAILABLE"),
                                    ui_kit::font(12.0),
                                    TextColor(GOLD_SOFT),
                                    PanelText::Stage,
                                ));
                            });
                        });
                    right.spawn((
                        Text::new("Sanctuary Muster"),
                        ui_kit::font(28.0),
                        TextColor(GOLD_SOFT),
                        PanelText::QuestStep,
                    ));
                    right
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                min_height: Val::Px(96.0),
                                padding: UiRect::all(Val::Px(12.0)),
                                border: UiRect::left(Val::Px(3.0)),
                                border_radius: BorderRadius::all(Val::Px(6.0)),
                                ..default()
                            },
                            BackgroundColor(INSET_BG),
                            BorderColor::all(LOGO_ORANGE),
                        ))
                        .with_children(|b| {
                            b.spawn((
                                Text::new(""),
                                ui_kit::font(17.0),
                                TextColor(TEXT_MAIN),
                                PanelText::Body,
                            ));
                        });

                    // Objectives.
                    right
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::all(Val::Px(10.0)),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(5.0),
                                border: UiRect::all(Val::Px(1.0)),
                                border_radius: BorderRadius::all(Val::Px(6.0)),
                                ..default()
                            },
                            BackgroundColor(INSET_BG),
                            BorderColor::all(PURPLE_DEEP),
                        ))
                        .with_children(|ob| {
                            ob.spawn((
                                Text::new("OBJECTIVES"),
                                ui_kit::font(12.0),
                                TextColor(PURPLE),
                            ));
                            for i in 0..OBJECTIVE_ROWS + 1 {
                                ob.spawn((
                                    ObjectiveRow(i),
                                    Node {
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(8.0),
                                        ..default()
                                    },
                                    Visibility::Hidden,
                                ))
                                .with_children(|row| {
                                    row.spawn((
                                        ObjectiveMark(i),
                                        Node {
                                            width: Val::Px(18.0),
                                            height: Val::Px(18.0),
                                            border: UiRect::all(Val::Px(1.5)),
                                            border_radius: BorderRadius::all(Val::Px(4.0)),
                                            justify_content: JustifyContent::Center,
                                            align_items: AlignItems::Center,
                                            ..default()
                                        },
                                        BorderColor::all(GOLD),
                                        BackgroundColor(PANEL_BG),
                                    ))
                                    .with_children(|mk| {
                                        mk.spawn((
                                            ObjectiveMarkText,
                                            Text::new(""),
                                            ui_kit::font(13.0),
                                            TextColor(DONE_GREEN),
                                        ));
                                    });
                                    row.spawn((
                                        ObjectiveText(i),
                                        Text::new(""),
                                        ui_kit::font(16.0),
                                        TextColor(TEXT_MAIN),
                                    ));
                                });
                            }
                        });

                    // Rewards.
                    right
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(8.0),
                            flex_wrap: FlexWrap::Wrap,
                            row_gap: Val::Px(6.0),
                            ..default()
                        })
                        .with_children(|rw| {
                            rw.spawn((
                                Text::new("REWARDS"),
                                ui_kit::font(12.0),
                                TextColor(PURPLE),
                                Node {
                                    margin: UiRect::right(Val::Px(4.0)),
                                    ..default()
                                },
                            ));
                            for i in 0..REWARD_CHIPS {
                                rw.spawn((
                                    RewardChip(i),
                                    Node {
                                        padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                                        border: UiRect::all(Val::Px(1.5)),
                                        border_radius: BorderRadius::all(Val::Px(12.0)),
                                        ..default()
                                    },
                                    BackgroundColor(CHIP_BG),
                                    BorderColor::all(GOLD),
                                    Visibility::Hidden,
                                ))
                                .with_children(|c| {
                                    c.spawn((
                                        RewardChipText(i),
                                        Text::new(""),
                                        ui_kit::font(14.0),
                                        TextColor(GOLD_SOFT),
                                    ));
                                });
                            }
                        });

                    // Actions.
                    right
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            margin: UiRect::top(Val::Px(4.0)),
                            ..default()
                        })
                        .with_children(|row| {
                            row.spawn((
                                Text::new("E / Enter to confirm · Esc to close"),
                                ui_kit::font(12.0),
                                TextColor(TEXT_DIM),
                                PanelText::Hint,
                            ));
                            row.spawn(Node {
                                column_gap: Val::Px(10.0),
                                ..default()
                            })
                            .with_children(|btns| {
                                btns.spawn((
                                    Button,
                                    FarewellBtn,
                                    Node {
                                        padding: UiRect::axes(Val::Px(20.0), Val::Px(8.0)),
                                        border: UiRect::all(Val::Px(1.5)),
                                        border_radius: BorderRadius::all(Val::Px(6.0)),
                                        ..default()
                                    },
                                    BackgroundColor(INSET_BG),
                                    BorderColor::all(PURPLE),
                                ))
                                .with_children(|b| {
                                    b.spawn((
                                        Text::new("Farewell"),
                                        ui_kit::font(16.0),
                                        TextColor(TEXT_MAIN),
                                    ));
                                });
                                btns.spawn((
                                    Button,
                                    PrimaryBtn,
                                    Node {
                                        padding: UiRect::axes(Val::Px(26.0), Val::Px(8.0)),
                                        border: UiRect::all(Val::Px(2.0)),
                                        border_radius: BorderRadius::all(Val::Px(6.0)),
                                        ..default()
                                    },
                                    BackgroundColor(PURPLE_BTN),
                                    BorderColor::all(GOLD_SOFT),
                                ))
                                .with_children(|b| {
                                    b.spawn((
                                        Text::new("Accept"),
                                        ui_kit::font(17.0),
                                        TextColor(GOLD_SOFT),
                                        PanelText::PrimaryLabel,
                                    ));
                                });
                            });
                        });
                });
            });
    });
}

fn spawn_bark(
    mut cmd: Commands,
    ui_cam: Query<Entity, With<LivedUiCamera>>,
    existing: Query<(), With<BarkRoot>>,
) {
    if !existing.is_empty() {
        return;
    }
    let Ok(cam) = ui_cam.single() else {
        return;
    };
    cmd.spawn((
        BarkRoot,
        Node {
            position_type: PositionType::Absolute,
            width: Val::Px(BARK_W_PX),
            padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
            border: UiRect::all(Val::Px(1.5)),
            border_radius: BorderRadius::all(Val::Px(12.0)),
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(PANEL_BG.with_alpha(0.92)),
        BorderColor::all(GOLD),
        UiTargetCamera(cam),
        GlobalZIndex(30),
        Visibility::Hidden,
    ))
    .with_children(|b| {
        b.spawn((
            BarkText,
            Text::new(""),
            ui_kit::font(15.0),
            TextColor(GOLD_SOFT),
            TextLayout::justify(Justify::Center),
        ));
    });
}

// --- Systems --------------------------------------------------------------------------------

#[derive(bevy::ecs::system::SystemParam)]
struct GuardSources<'w> {
    door: Option<Res<'w, LaunchDoor>>,
    label: Option<Res<'w, HouseLabel>>,
    licences: Option<Res<'w, crate::licences_screen::LicencesScreen>>,
    places: Option<Res<'w, crate::hex_travel::PlacesPlate>>,
    keybinds: Option<Res<'w, KeybindPanel>>,
    inventory: Option<Res<'w, HumanInventory>>,
    map: Option<Res<'w, MapState>>,
    journey: Option<Res<'w, AbundanceJourneyEcho>>,
    travel: Option<Res<'w, HexTravelState>>,
}

impl GuardSources<'_> {
    /// `dialogue_open` is filled in by the caller, which already borrows
    /// `StartingQuestState` (r2: the closer borrows it mutably).
    fn read(&self) -> GuardInput {
        let door = self.door.as_deref().copied();
        GuardInput {
            in_yard: door.is_none_or(|d| d == LaunchDoor::InYard),
            menu_captured: crate::title_screen::keys_captured(
                self.door.as_deref(),
                self.label.as_deref(),
                self.licences.as_deref(),
                self.places.as_deref(),
            ),
            keybinds_open: self.keybinds.as_deref().is_some_and(|k| k.open),
            keybind_capturing: self
                .keybinds
                .as_deref()
                .is_some_and(|k| k.open && matches!(k.capture, CaptureState::Listening(_))),
            inventory_open: self.inventory.as_deref().is_some_and(|i| i.open),
            world_map_open: self.map.as_deref().is_some_and(|m| m.world_open),
            journey_open: self.journey.as_deref().is_some_and(|j| j.panel_open),
            dialogue_open: false,
            in_sanctuary: self.travel.as_deref().is_none_or(|t| {
                matches!(
                    t.current,
                    shared::hex_travel::PlaceId::Sanctuary
                        | shared::hex_travel::PlaceId::Heartwood
                        | shared::hex_travel::PlaceId::Depths
                        | shared::hex_travel::PlaceId::TheWell
                        | shared::hex_travel::PlaceId::Taun
                        | shared::hex_travel::PlaceId::BroodSpire
                        | shared::hex_travel::PlaceId::StalactiteCity
                )
            }),
        }
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct PanelClicks<'w, 's> {
    topics: Query<'w, 's, &'static TopicBtn, Added<Pressed>>,
    primary: Query<'w, 's, (), (Added<Pressed>, With<PrimaryBtn>)>,
    farewell: Query<'w, 's, (), (Added<Pressed>, With<FarewellBtn>)>,
}

type PanelRoots<'w, 's> = Query<'w, 's, &'static mut Visibility, With<PortraitRoot>>;

type PanelTexts<'w, 's> = Query<
    'w,
    's,
    (
        &'static PanelText,
        &'static mut Text,
        &'static mut TextColor,
    ),
    (
        Without<TopicLabel>,
        Without<ObjectiveText>,
        Without<ObjectiveMarkText>,
        Without<RewardChipText>,
    ),
>;
type TopicButtons<'w, 's> = Query<
    'w,
    's,
    (
        &'static TopicBtn,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
    ),
>;
type TopicLabels<'w, 's> = Query<
    'w,
    's,
    (&'static TopicLabel, &'static mut Text),
    (
        Without<PanelText>,
        Without<ObjectiveText>,
        Without<ObjectiveMarkText>,
        Without<RewardChipText>,
    ),
>;
type ObjectiveRows<'w, 's> =
    Query<'w, 's, (&'static ObjectiveRow, &'static mut Visibility), Without<PortraitRoot>>;
type ObjectiveTexts<'w, 's> = Query<
    'w,
    's,
    (
        &'static ObjectiveText,
        &'static mut Text,
        &'static mut TextColor,
    ),
    (
        Without<PanelText>,
        Without<TopicLabel>,
        Without<ObjectiveMarkText>,
    ),
>;
type RewardChips<'w, 's> = Query<
    'w,
    's,
    (&'static RewardChip, &'static mut Visibility),
    (Without<PortraitRoot>, Without<ObjectiveRow>),
>;
type RewardChipTexts<'w, 's> = Query<
    'w,
    's,
    (&'static RewardChipText, &'static mut Text),
    (
        Without<PanelText>,
        Without<TopicLabel>,
        Without<ObjectiveText>,
        Without<ObjectiveMarkText>,
    ),
>;

#[derive(bevy::ecs::system::SystemParam)]
struct PanelViews<'w, 's> {
    texts: PanelTexts<'w, 's>,
    topic_btns: TopicButtons<'w, 's>,
    topic_labels: TopicLabels<'w, 's>,
    rows: ObjectiveRows<'w, 's>,
    marks: Query<'w, 's, (&'static ObjectiveMark, &'static Children)>,
    mark_texts: Query<'w, 's, &'static mut Text, With<ObjectiveMarkText>>,
    obj_texts: ObjectiveTexts<'w, 's>,
    chips: RewardChips<'w, 's>,
    chip_texts: RewardChipTexts<'w, 's>,
}

#[derive(bevy::ecs::system::SystemParam)]
struct PanelInputs<'w> {
    time: Option<Res<'w, Time>>,
    guards: GuardSources<'w>,
    quests: Option<Res<'w, StartingQuestState>>,
    bridge: Option<ResMut<'w, PortraitDialogueBridge>>,
    /// RACIAL-STARTERS-1: hides the greeting during the flyover intro.
    intro: Option<Res<'w, crate::racial_starters::RacialIntroState>>,
}

/// r2 (Clerk RETURN 7929369792, blocker 1): an open dialogue must never be
/// invisible. Whenever the portrait panel could not show an open dialogue
/// (Inventory, Keybinds, World Map, My Mercy Journey, Title, pause, licences,
/// Places, or outside Sanctuary), close the dialogue before
/// `drive_quest_dialogue` reads E / Enter / Esc, and reset the portrait topic
/// state, so no hidden dialogue can accept, complete or swallow a key.
fn close_dialogue_under_other_panels(
    guards: GuardSources,
    quests: Option<ResMut<StartingQuestState>>,
    mut panel: ResMut<PortraitPanelState>,
    bridge: Option<ResMut<PortraitDialogueBridge>>,
) {
    let Some(mut quests) = quests else {
        return;
    };
    if !quests.dialogue_open {
        return;
    }
    let g = GuardInput {
        dialogue_open: true,
        ..guards.read()
    };
    if panel_visible(&g) {
        return;
    }
    quests.dialogue_open = false;
    panel.was_open = false;
    panel.topic = LoreTopic::Quest;
    panel.fade = 1.0;
    if let Some(mut b) = bridge {
        b.primary_request = false;
        b.close_request = false;
    }
}

fn mark_portrait_presenting(bridge: Option<ResMut<PortraitDialogueBridge>>) {
    if let Some(mut b) = bridge {
        b.presenting = true;
    }
}

fn drive_portrait_panel(
    mut inputs: PanelInputs,
    mut panel: ResMut<PortraitPanelState>,
    clicks: PanelClicks,
    mut roots: PanelRoots,
    mut views: PanelViews,
) {
    let g = GuardInput {
        dialogue_open: inputs.quests.as_deref().is_some_and(|q| q.dialogue_open),
        ..inputs.guards.read()
    };
    let show = panel_visible(&g);
    for mut vis in &mut roots {
        vis.set_if_neq(if show {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
    let Some(quests) = inputs.quests.as_deref() else {
        return;
    };
    if !quests.dialogue_open {
        panel.was_open = false;
        return;
    }
    if !panel.was_open {
        panel.was_open = true;
        panel.topic = LoreTopic::Quest;
        panel.fade = 1.0;
    }
    let view = quest_view(quests);

    if show {
        for t in &clicks.topics {
            if panel.topic != t.0 {
                panel.topic = t.0;
                panel.fade = 0.0;
            }
        }
        if let Some(b) = inputs.bridge.as_deref_mut() {
            if !clicks.farewell.is_empty() {
                forward_action(b, DialogueAction::Farewell);
            } else if !clicks.primary.is_empty() {
                forward_action(b, primary_action(view.stage));
            }
        }
    }

    let dt = inputs
        .time
        .as_deref()
        .map_or(1.0 / 60.0, |t| t.delta_secs());
    panel.fade = (panel.fade + dt / BODY_FADE_SECS).min(1.0);
    let mut body = topic_body_for(panel.topic, &view, quests.peoples);
    if (quests.heartwood_dialogue || quests.depths_dialogue || quests.well_dialogue || quests.taun_dialogue || quests.tbs_dialogue || quests.stalactite_dialogue || quests.unbound_dialogue)
        && panel.topic == LoreTopic::Quest
        && view.stage == DialogueStage::Completed
    {
        body = view.turn_in_lore.clone();
    }
    panel.body = body.clone();

    let zone = if quests.unbound_dialogue {
        crate::quest_unbound::unbound_zone()
    } else if quests.stalactite_dialogue {
        crate::quest_stalactite::stalactite_zone()
    } else if quests.tbs_dialogue {
        crate::quest_tbs::tbs_zone()
    } else if quests.taun_dialogue {
        crate::quest_taun::taun_zone()
    } else if quests.well_dialogue {
        crate::quest_the_well::well_zone()
    } else if quests.depths_dialogue {
        crate::starting_quests::depths_zone()
    } else if quests.heartwood_dialogue {
        crate::starting_quests::heartwood_zone()
    } else {
        quests.sanctuary_zone()
    };
    let title = if panel.topic == LoreTopic::Quest {
        if view.stage == DialogueStage::Completed && !quests.heartwood_dialogue && !quests.depths_dialogue {
            // r2: the legacy card's completed-chain heading.
            CHAIN_COMPLETE_HEADING.to_string()
        } else if quests.heartwood_dialogue || quests.depths_dialogue || quests.well_dialogue || quests.taun_dialogue || quests.tbs_dialogue || quests.stalactite_dialogue || quests.unbound_dialogue {
            view.title.clone()
        } else {
            quest_topic_label(&view)
        }
    } else if panel.topic == LoreTopic::Peoples {
        crate::racial_starters::profile_for(quests.peoples)
            .lore_topic_label
            .to_string()
    } else {
        panel.topic.label().to_string()
    };
    let primary = primary_action(view.stage);
    for (field, mut text, mut color) in &mut views.texts {
        let want = match field {
            PanelText::Banner => zone.homeland_banner.to_string(),
            PanelText::Role => role_subtitle(&NpcMeta {
                name: zone.giver_name,
                role: zone.giver_title,
                ..WARDEN_VANCE
            }),
            PanelText::Stage => view.stage.label().to_string(),
            PanelText::Body => body.clone(),
            PanelText::QuestStep => title.clone(),
            PanelText::PrimaryLabel => action_label(primary).to_string(),
            PanelText::Hint => "E / Enter to confirm · Esc to close".to_string(),
        };
        if text.0 != want {
            text.0 = want;
        }
        if *field == PanelText::Body {
            let a = panel.fade;
            color.set_if_neq(TextColor(TEXT_MAIN.with_alpha(a)));
        }
    }

    for (btn, mut bg, mut border) in &mut views.topic_btns {
        let active = btn.0 == panel.topic;
        bg.set_if_neq(BackgroundColor(if active { PURPLE_BTN } else { INSET_BG }));
        border.set_if_neq(BorderColor::all(if active {
            GOLD_SOFT
        } else {
            PURPLE_DEEP
        }));
    }
    for (label, mut text) in &mut views.topic_labels {
        let want = if label.0 == LoreTopic::Quest {
            quest_topic_label(&view)
        } else {
            label.0.label().to_string()
        };
        if text.0 != want {
            text.0 = want;
        }
    }

    let objectives = objective_lines(&view);
    for (row, mut vis) in &mut views.rows {
        vis.set_if_neq(if row.0 < objectives.len() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    for (mark, children) in &views.marks {
        let done = objectives.get(mark.0).is_some_and(|o| o.done);
        for c in children.iter() {
            if let Ok(mut t) = views.mark_texts.get_mut(c) {
                let want = if done { "✓" } else { "" };
                if t.0 != want {
                    t.0 = want.to_string();
                }
            }
        }
    }
    for (ot, mut text, mut color) in &mut views.obj_texts {
        if let Some(o) = objectives.get(ot.0) {
            if text.0 != o.text {
                text.0 = o.text.clone();
            }
            color.set_if_neq(TextColor(if o.done { DONE_GREEN } else { TEXT_MAIN }));
        }
    }

    let chips = reward_chips(&view);
    for (chip, mut vis) in &mut views.chips {
        vis.set_if_neq(if chip.0 < chips.len() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    for (ct, mut text) in &mut views.chip_texts {
        if let Some(c) = chips.get(ct.0) {
            if text.0 != *c {
                text.0 = c.clone();
            }
        }
    }
}

type WorldCam<'w, 's> = Query<
    'w,
    's,
    (&'static Camera, &'static GlobalTransform),
    (With<Camera3d>, Without<LivedUiCamera>),
>;

type BarkRoots<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Node,
        &'static mut Visibility,
        &'static mut BackgroundColor,
    ),
    With<BarkRoot>,
>;

/// HUD-SCALE-1: the world camera plus the effective UiScale, as one system parameter.
#[derive(bevy::ecs::system::SystemParam)]
struct HubBarkView<'w, 's> {
    cam: WorldCam<'w, 's>,
    ui_scale: Option<Res<'w, UiScale>>,
}

fn hub_bark_ui_pos(vp_win: Vec2, ui_scale: f32) -> Vec2 {
    let vp = crate::hud_scale::window_vec2_to_ui(vp_win, ui_scale);
    Vec2::new(vp.x - BARK_W_PX * 0.5, (vp.y - 34.0).max(4.0))
}

fn drive_hub_bark(
    inputs: PanelInputs,
    presence: Option<Res<SoftPresence>>,
    mut bark: ResMut<HubBark>,
    givers: Query<&GlobalTransform, With<QuestGiver>>,
    view: HubBarkView,
    mut roots: BarkRoots,
    mut texts: Query<(&mut Text, &mut TextColor), With<BarkText>>,
) {
    let dt = inputs
        .time
        .as_deref()
        .map_or(1.0 / 60.0, |t| t.delta_secs());
    let g = GuardInput {
        dialogue_open: inputs.quests.as_deref().is_some_and(|q| q.dialogue_open),
        ..inputs.guards.read()
    };
    let giver = givers.iter().next();
    let here = presence.as_deref().map(|p| p.position);
    let dist = match (giver, here) {
        (Some(t), Some(p)) => Vec2::new(t.translation().x - p.x, t.translation().z - p.z).length(),
        (Some(_), None) => f32::MAX,
        (None, _) => {
            let _ = QUEST_GIVER_SPOT;
            f32::MAX
        }
    };
    // RACIAL-STARTERS-1: no overhead greeting while the homeland flyover intro
    // owns the camera (Playing or the Handoff blend-back) or while the arrival
    // banner welcomes the player, so the greeting fires cleanly in Done.
    let intro_showing = inputs
        .intro
        .as_deref()
        .is_some_and(|i| i.active() || i.phase == crate::racial_starters::IntroPhase::Arrival);
    let allowed = bark_allowed(&g) && giver.is_some() && !intro_showing;
    bark.0.tick(dt, dist, allowed);
    let alpha = bark.0.alpha();

    let screen = giver.zip(view.cam.single().ok()).and_then(|(t, (c, gt))| {
        c.world_to_viewport(gt, t.translation() + Vec3::Y * BARK_LIFT)
            .ok()
    });
    let stage = inputs
        .quests
        .as_deref()
        .map_or(DialogueStage::Available, |q| {
            DialogueStage::from_phase(q.phase)
        });
    for (mut node, mut vis, mut bg) in &mut roots {
        let Some(vp) = screen.filter(|_| alpha > 0.0 && bark_allowed(&g) && !intro_showing) else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        let eff = crate::hud_scale::sanitized_ui_scale(view.ui_scale.as_deref());
        let pos = hub_bark_ui_pos(vp, eff);
        node.left = Val::Px(pos.x);
        node.top = Val::Px(pos.y);
        vis.set_if_neq(Visibility::Visible);
        bg.set_if_neq(BackgroundColor(PANEL_BG.with_alpha(0.92 * alpha)));
    }
    for (mut text, mut color) in &mut texts {
        let want = format!("{}  \"{}\"", WARDEN_VANCE.name, bark_line(stage));
        if text.0 != want {
            text.0 = want;
        }
        color.set_if_neq(TextColor(GOLD_SOFT.with_alpha(alpha)));
    }
}

pub struct NpcDialoguePortraitPlugin;

impl Plugin for NpcDialoguePortraitPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PortraitPanelState>()
            .insert_resource(HubBark(BarkState::new()))
            .add_systems(Startup, (spawn_panel, mark_portrait_presenting))
            .add_systems(
                Update,
                (
                    close_dialogue_under_other_panels
                        .before(crate::starting_quests::drive_quest_dialogue),
                    drive_portrait_panel.after(crate::starting_quests::drive_quest_dialogue),
                    sync_draek_portrait.after(drive_portrait_panel),
                ),
            )
            .add_systems(
                PostUpdate,
                (spawn_bark, drive_hub_bark)
                    .chain()
                    .after(TransformSystems::Propagate),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::starting_quests::{StartingQuestsPlugin, SANCTUARY_QUESTS};

    fn view_for(stage: DialogueStage) -> QuestView {
        let q = &SANCTUARY_QUESTS[0];
        QuestView {
            stage,
            quest_index: 0,
            title: q.title.to_string(),
            lore: q.lore.to_string(),
            turn_in_lore: q.turn_in_lore.to_string(),
            objective_label: q.objective_label.to_string(),
            objective: Some(q.objective),
            progress: if stage == DialogueStage::ReadyToTurnIn {
                3
            } else {
                1
            },
            target: 3,
            reward_summary: q.reward.summary.to_string(),
            ..default()
        }
    }

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<HexTravelState>()
            .init_resource::<SoftPresence>()
            .init_resource::<crate::input::PlayerInput>()
            .insert_resource(LaunchDoor::InYard)
            .add_plugins((StartingQuestsPlugin, NpcDialoguePortraitPlugin));
        app.update();
        app
    }

    fn open_dialogue(app: &mut App) {
        app.world_mut()
            .resource_mut::<StartingQuestState>()
            .dialogue_open = true;
        app.update();
        app.update();
    }

    fn dialogue_open(app: &App) -> bool {
        app.world().resource::<StartingQuestState>().dialogue_open
    }

    fn legacy_vis(app: &mut App) -> Vec<Visibility> {
        let mut q = app
            .world_mut()
            .query_filtered::<&Visibility, With<crate::starting_quests::QuestDialogueRoot>>();
        q.iter(app.world()).copied().collect()
    }

    fn rendered_texts(app: &mut App) -> Vec<String> {
        let mut q = app.world_mut().query::<&Text>();
        q.iter(app.world()).map(|t| t.0.clone()).collect()
    }

    fn root_vis(app: &mut App) -> Visibility {
        let mut q = app
            .world_mut()
            .query_filtered::<&Visibility, With<PortraitRoot>>();
        *q.single(app.world()).expect("portrait root spawned")
    }

    fn press_button<M: Component>(app: &mut App) {
        let mut q = app.world_mut().query_filtered::<Entity, With<M>>();
        let e = q.iter(app.world()).next().expect("button");
        app.world_mut().entity_mut(e).insert(Pressed);
        app.update();
        app.world_mut().entity_mut(e).remove::<Pressed>();
    }

    fn press_topic(app: &mut App, topic: LoreTopic) {
        let mut q = app.world_mut().query::<(Entity, &TopicBtn)>();
        let e = q
            .iter(app.world())
            .find(|(_, t)| t.0 == topic)
            .map(|(e, _)| e)
            .expect("topic button");
        app.world_mut().entity_mut(e).insert(Pressed);
        app.update();
        app.world_mut().entity_mut(e).remove::<Pressed>();
    }

    fn body_text(app: &mut App) -> String {
        let mut q = app.world_mut().query::<(&PanelText, &Text)>();
        q.iter(app.world())
            .find(|(f, _)| **f == PanelText::Body)
            .map(|(_, t)| t.0.clone())
            .unwrap_or_default()
    }

    #[test]
    fn ndp1_portrait_metadata_names_warden_vance_marshal() {
        assert_eq!(HUB_NPCS.len(), 1);
        assert_eq!(WARDEN_VANCE.npc, HubNpc::WardenVance);
        assert_eq!(
            role_subtitle(&WARDEN_VANCE),
            "WARDEN VANCE · SANCTUARY MARSHAL"
        );
        let zone =
            crate::starting_quests::starting_zone_for(crate::starting_quests::PeoplesId::Human);
        assert_eq!(zone.giver_name, WARDEN_VANCE.name);
        assert_eq!(zone.giver_title, WARDEN_VANCE.role);
        for [r, g, b] in PALETTE {
            // Deep obsidian / indigo panel grounds are allowed; brown, beige and
            // mud (warm, low-saturation, red > green > blue) are not.
            let (max, min) = (r.max(g).max(b), r.min(g).min(b));
            let warm_mud = r >= g && g >= b && (max - min) < 0.30;
            let beige = r > 0.75 && g > 0.65 && b > 0.45 && b < g && (r - b) < 0.40;
            assert!(
                !warm_mud && !beige,
                "brown / beige / mud colour {:?}",
                [r, g, b]
            );
            assert!(
                b >= r - 0.05 || max >= 0.85,
                "cool regal ground {:?}",
                [r, g, b]
            );
        }
    }

    #[test]
    fn ndp1_stage_mapping_and_labels() {
        assert_eq!(
            DialogueStage::from_phase(QuestPhase::Available),
            DialogueStage::Available
        );
        assert_eq!(
            DialogueStage::from_phase(QuestPhase::Active),
            DialogueStage::InProgress
        );
        assert_eq!(
            DialogueStage::from_phase(QuestPhase::ReadyToTurnIn),
            DialogueStage::ReadyToTurnIn
        );
        assert_eq!(
            DialogueStage::from_phase(QuestPhase::AllCompleted),
            DialogueStage::Completed
        );
        assert_eq!(DialogueStage::ReadyToTurnIn.label(), "READY TO TURN IN");
    }

    #[test]
    fn ndp1_stage_narratives_follow_quest_progress() {
        let avail = view_for(DialogueStage::Available);
        assert_eq!(stage_narrative(&avail), SANCTUARY_QUESTS[0].lore);
        let prog = view_for(DialogueStage::InProgress);
        let p = stage_narrative(&prog);
        assert!(p.contains("not finished") && p.contains("1 of 3"), "{p}");
        let ready = view_for(DialogueStage::ReadyToTurnIn);
        assert_eq!(stage_narrative(&ready), SANCTUARY_QUESTS[0].turn_in_lore);
        let mut done = view_for(DialogueStage::Completed);
        done.objective = None;
        assert!(stage_narrative(&done).contains("opening chain"));
        let texts = [avail, prog, ready, done].map(|v| stage_narrative(&v));
        for i in 0..texts.len() {
            for j in i + 1..texts.len() {
                assert_ne!(texts[i], texts[j], "stages must read differently");
            }
        }
    }

    #[test]
    fn ndp1_objectives_show_live_progress_and_checkmarks() {
        let prog = view_for(DialogueStage::InProgress);
        let lines = objective_lines(&prog);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].text, "Activate courtyard beacons (1/3)");
        assert!(!lines[0].done);
        let ready = objective_lines(&view_for(DialogueStage::ReadyToTurnIn));
        assert!(ready[0].done && ready[0].text.ends_with("(3/3)"));
        let avail = objective_lines(&view_for(DialogueStage::Available));
        assert!(avail[0].text.ends_with("(0/3)") && !avail[0].done);

        let q2 = &SANCTUARY_QUESTS[1];
        let mut forge = QuestView {
            stage: DialogueStage::InProgress,
            objective: Some(q2.objective),
            objective_label: q2.objective_label.to_string(),
            mined: true,
            forged: false,
            progress: 1,
            target: 2,
            ..default()
        };
        let rows = objective_lines(&forge);
        assert_eq!(rows.len(), 2);
        assert!(rows[0].done && !rows[1].done, "{rows:?}");
        forge.forged = true;
        assert!(objective_lines(&forge).iter().all(|r| r.done));

        let done = QuestView {
            stage: DialogueStage::Completed,
            completed_titles: SANCTUARY_QUESTS
                .iter()
                .map(|q| q.title.to_string())
                .collect(),
            ..default()
        };
        let rows = objective_lines(&done);
        assert_eq!(rows.len(), 4);
        assert!(rows[..3].iter().all(|r| r.done));
        assert_eq!(rows[3].text, CHAIN_COMPLETE_OBJECTIVE);
        assert!(!rows[3].done, "the next-step signpost is not done yet");
    }

    #[test]
    fn ndp1_reward_chips_split_summary() {
        let chips = reward_chips(&view_for(DialogueStage::Available));
        assert_eq!(
            chips,
            vec!["+30 Tending XP".to_string(), "2 Bandages".to_string()]
        );
        let mut done = view_for(DialogueStage::Completed);
        done.reward_summary.clear();
        assert_eq!(reward_chips(&done), vec![CHAIN_COMPLETE_STATUS.to_string()]);
        let q3 = reward_chips(&QuestView {
            stage: DialogueStage::Available,
            reward_summary: SANCTUARY_QUESTS[2].reward.summary.to_string(),
            ..default()
        });
        assert_eq!(q3.len(), 3);
        assert!(q3.contains(&"Forged Blade".to_string()));
    }

    #[test]
    fn ndp1_lore_topics_swap_body_and_return_to_quest() {
        let v = view_for(DialogueStage::Available);
        let bodies: Vec<String> = LoreTopic::LORE.iter().map(|t| topic_body(*t, &v)).collect();
        for (i, b) in bodies.iter().enumerate() {
            assert!(b.len() > 40, "lore body too short: {b}");
            assert_ne!(*b, stage_narrative(&v));
            for other in bodies.iter().skip(i + 1) {
                assert_ne!(b, other);
            }
        }
        assert!(topic_body(LoreTopic::Threshold, &v).contains("Threshold Sentry"));
        assert!(topic_body(LoreTopic::MercyJourney, &v).contains('M'));
        assert_eq!(topic_body(LoreTopic::Quest, &v), stage_narrative(&v));
        assert_eq!(LoreTopic::Forge.label(), "The Forge");
    }

    #[test]
    fn ndp1_actions_map_to_stage_and_forward_to_bridge() {
        assert_eq!(
            primary_action(DialogueStage::Available),
            DialogueAction::Accept
        );
        assert_eq!(
            primary_action(DialogueStage::ReadyToTurnIn),
            DialogueAction::Complete
        );
        assert_eq!(
            primary_action(DialogueStage::InProgress),
            DialogueAction::Continue
        );
        assert_eq!(action_label(DialogueAction::Farewell), "Farewell");
        let mut b = PortraitDialogueBridge::default();
        forward_action(&mut b, DialogueAction::Accept);
        assert!(b.primary_request && !b.close_request);
        let mut b = PortraitDialogueBridge::default();
        forward_action(&mut b, DialogueAction::Farewell);
        assert!(b.close_request && !b.primary_request);
    }

    #[test]
    fn ndp1_panel_opens_with_dialogue_and_hides_legacy_card() {
        let mut app = app();
        assert_eq!(root_vis(&mut app), Visibility::Hidden);
        open_dialogue(&mut app);
        assert_eq!(root_vis(&mut app), Visibility::Visible);
        let mut legacy = app
            .world_mut()
            .query_filtered::<&Visibility, With<crate::starting_quests::QuestDialogueRoot>>();
        assert!(
            legacy.iter(app.world()).all(|v| *v == Visibility::Hidden),
            "legacy text card must stay hidden while the portrait presents"
        );
        assert_eq!(body_text(&mut app), SANCTUARY_QUESTS[0].lore);
    }

    #[test]
    fn ndp1_topic_click_swaps_rendered_body() {
        let mut app = app();
        open_dialogue(&mut app);
        press_topic(&mut app, LoreTopic::Sanctuary);
        assert_eq!(
            app.world().resource::<PortraitPanelState>().topic,
            LoreTopic::Sanctuary
        );
        let v = quest_view(app.world().resource::<StartingQuestState>());
        assert_eq!(body_text(&mut app), topic_body(LoreTopic::Sanctuary, &v));
        press_topic(&mut app, LoreTopic::Quest);
        assert_eq!(body_text(&mut app), SANCTUARY_QUESTS[0].lore);
    }

    #[test]
    fn ndp1_accept_button_accepts_quest_through_driver() {
        let mut app = app();
        open_dialogue(&mut app);
        press_button::<PrimaryBtn>(&mut app);
        app.update();
        let st = app.world().resource::<StartingQuestState>();
        assert_eq!(st.phase, QuestPhase::Active, "Accept starts the quest");
        assert!(!st.dialogue_open, "dialogue closes after Accept");
        app.update();
        assert_eq!(root_vis(&mut app), Visibility::Hidden);
    }

    #[test]
    fn ndp1_farewell_button_closes_without_accepting() {
        let mut app = app();
        open_dialogue(&mut app);
        press_button::<FarewellBtn>(&mut app);
        app.update();
        let st = app.world().resource::<StartingQuestState>();
        assert!(!st.dialogue_open);
        assert_eq!(st.phase, QuestPhase::Available, "Farewell never accepts");
    }

    #[test]
    fn ndp1_complete_button_turns_in_ready_quest() {
        let mut app = app();
        app.world_mut()
            .init_resource::<crate::harvest_feel::SoftRbePool>();
        {
            let mut st = app.world_mut().resource_mut::<StartingQuestState>();
            st.phase = QuestPhase::Active;
        }
        app.world_mut()
            .resource_mut::<crate::harvest_feel::SoftRbePool>()
            .tends = 3;
        app.update();
        assert_eq!(
            app.world().resource::<StartingQuestState>().phase,
            QuestPhase::ReadyToTurnIn
        );
        open_dialogue(&mut app);
        let mut q = app.world_mut().query::<(&PanelText, &Text)>();
        let label = q
            .iter(app.world())
            .find(|(f, _)| **f == PanelText::PrimaryLabel)
            .map(|(_, t)| t.0.clone());
        assert_eq!(label.as_deref(), Some("Complete"));
        press_button::<PrimaryBtn>(&mut app);
        app.update();
        let st = app.world().resource::<StartingQuestState>();
        assert_eq!(st.completed_ids, vec!["sanctuary_lights"]);
        assert_eq!(st.quest_index, 1);
    }

    #[test]
    fn ndp1_guards_hide_panel_for_menus_keybinds_and_other_panels() {
        let open = GuardInput {
            in_yard: true,
            in_sanctuary: true,
            dialogue_open: true,
            ..default()
        };
        assert!(panel_visible(&open));
        let blockers: [fn(&mut GuardInput); 8] = [
            |g| g.in_yard = false,
            |g| g.menu_captured = false || true,
            |g| g.keybinds_open = true,
            |g| g.keybind_capturing = true,
            |g| g.inventory_open = true,
            |g| g.world_map_open = true,
            |g| g.journey_open = true,
            |g| g.in_sanctuary = false,
        ];
        for (i, f) in blockers.iter().enumerate() {
            let mut g = open;
            f(&mut g);
            assert!(!panel_visible(&g), "blocker {i} must hide the panel");
        }
        let mut closed = open;
        closed.dialogue_open = false;
        assert!(!panel_visible(&closed));
    }

    #[test]
    fn ndp1_title_pause_and_inventory_hide_live_panel() {
        let mut app = app();
        open_dialogue(&mut app);
        assert_eq!(root_vis(&mut app), Visibility::Visible);
        // r2: a covering screen closes the dialogue instead of leaving it open
        // and invisible, so the player talks to Warden Vance again afterwards.
        app.world_mut().insert_resource(LaunchDoor::Title);
        app.update();
        assert_eq!(root_vis(&mut app), Visibility::Hidden, "Title hides");
        assert!(!dialogue_open(&app), "Title closes the dialogue");
        app.world_mut().insert_resource(LaunchDoor::InYard);
        open_dialogue(&mut app);
        assert_eq!(root_vis(&mut app), Visibility::Visible);
        let label = HouseLabel {
            settings_open: true,
            ..default()
        };
        app.world_mut().insert_resource(label);
        app.update();
        assert_eq!(root_vis(&mut app), Visibility::Hidden, "pause hides");
        assert!(!dialogue_open(&app), "pause closes the dialogue");
        app.world_mut().resource_mut::<HouseLabel>().settings_open = false;
        app.update();
        assert_eq!(root_vis(&mut app), Visibility::Hidden, "stays closed");
        open_dialogue(&mut app);
        assert_eq!(root_vis(&mut app), Visibility::Visible);
        app.world_mut().init_resource::<HumanInventory>();
        app.world_mut().resource_mut::<HumanInventory>().open = true;
        app.update();
        assert_eq!(root_vis(&mut app), Visibility::Hidden, "Inventory hides");
        assert!(!dialogue_open(&app), "Inventory closes the dialogue");
    }

    #[test]
    fn ndp1_keybind_capture_is_never_intercepted() {
        let mut app = app();
        open_dialogue(&mut app);
        app.world_mut().insert_resource(KeybindPanel {
            open: true,
            capture: CaptureState::Listening(crate::keybind_remap::KeybindAction::ALL[0]),
            ..default()
        });
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyJ);
        app.update();
        assert_eq!(root_vis(&mut app), Visibility::Hidden);
        assert!(
            app.world()
                .resource::<ButtonInput<KeyCode>>()
                .just_pressed(KeyCode::KeyJ),
            "captured key is left for Keybinds"
        );
        assert!(
            !dialogue_open(&app),
            "r2: opening Keybinds closes the dialogue instead of hiding it invisibly"
        );
    }

    #[test]
    fn ndp1_bark_lifecycle_cooldown_and_rearm() {
        let mut b = BarkState::new();
        b.tick(0.1, 20.0, true);
        assert_eq!(b.alpha(), 0.0, "far away: silent");
        b.tick(0.1, BARK_RANGE - 0.5, true);
        assert!(b.alpha() > 0.0, "approach greets");
        let mut t = 0.0;
        while t < BARK_SHOW_SECS + 0.2 {
            b.tick(0.1, 3.0, true);
            t += 0.1;
        }
        assert_eq!(b.alpha(), 0.0, "auto-fades out");
        b.tick(0.1, BARK_LEAVE_RANGE + 1.0, true);
        b.tick(0.1, 3.0, true);
        assert_eq!(b.alpha(), 0.0, "cooldown blocks a repeat greeting");
        b.tick(0.1, BARK_LEAVE_RANGE + 1.0, true);
        let mut t = 0.0;
        while t < BARK_COOLDOWN_SECS {
            b.tick(0.5, BARK_LEAVE_RANGE + 1.0, true);
            t += 0.5;
        }
        b.tick(0.1, 3.0, true);
        assert!(b.alpha() > 0.0, "after cooldown, returning greets");
        let mut t = 0.0;
        while t < BARK_SHOW_SECS + 0.2 {
            b.tick(0.1, 3.0, true);
            t += 0.1;
        }
        b.tick(BARK_COOLDOWN_SECS, 3.0, true);
        assert_eq!(
            b.alpha(),
            0.0,
            "standing near does not re-greet without leaving"
        );
        b.tick(0.1, BARK_LEAVE_RANGE + 1.0, true);
        b.tick(0.1, 3.0, true);
        assert!(b.alpha() > 0.0, "leaving and returning greets again");
        b.tick(0.1, 3.0, false);
        assert_eq!(b.alpha(), 0.0, "dialogue or menus cut the greeting");
    }

    #[test]
    fn ndp1_bark_lines_follow_stage_and_stay_out_of_combat_prompts() {
        let lines = [
            DialogueStage::Available,
            DialogueStage::InProgress,
            DialogueStage::ReadyToTurnIn,
            DialogueStage::Completed,
        ]
        .map(bark_line);
        for (i, l) in lines.iter().enumerate() {
            assert!(!l.is_empty() && l.len() < 60);
            assert!(
                !l.contains("press") && !l.contains('E') || l.contains("There"),
                "{l}"
            );
            for o in lines.iter().skip(i + 1) {
                assert_ne!(l, o);
            }
        }
        let g = GuardInput {
            in_yard: true,
            in_sanctuary: true,
            dialogue_open: true,
            ..default()
        };
        assert!(!bark_allowed(&g), "no greeting over the open dialogue");
        let strike_over_prompt = crate::combat_core::STRIKE_OVER_PROMPT;
        assert!(strike_over_prompt, "strike still wins over prompts");
    }

    #[test]
    fn ndp1_other_panels_close_dialogue_so_e_never_accepts_invisibly() {
        // (name, open the panel, close the panel)
        type SetPanel = fn(&mut App, bool);
        let panels: [(&str, SetPanel); 4] = [
            ("Inventory (I)", |app, on| {
                app.world_mut().init_resource::<HumanInventory>();
                app.world_mut().resource_mut::<HumanInventory>().open = on;
            }),
            ("Keybinds (O)", |app, on| {
                app.world_mut().init_resource::<KeybindPanel>();
                app.world_mut().resource_mut::<KeybindPanel>().open = on;
            }),
            ("World Map (Y)", |app, on| {
                app.world_mut().init_resource::<MapState>();
                app.world_mut().resource_mut::<MapState>().world_open = on;
            }),
            ("My Mercy Journey (M)", |app, on| {
                app.world_mut().init_resource::<AbundanceJourneyEcho>();
                app.world_mut()
                    .resource_mut::<AbundanceJourneyEcho>()
                    .panel_open = on;
            }),
        ];
        for (name, set) in panels {
            let mut app = app();
            open_dialogue(&mut app);
            assert!(dialogue_open(&app), "{name}: dialogue starts open");
            assert_eq!(root_vis(&mut app), Visibility::Visible);
            // Pick a lore topic so the topic reset is observable.
            press_topic(&mut app, LoreTopic::Forge);

            set(&mut app, true);
            app.update();
            assert!(
                !dialogue_open(&app),
                "{name}: opening the panel must close the dialogue"
            );
            assert_eq!(
                root_vis(&mut app),
                Visibility::Hidden,
                "{name}: portrait hidden"
            );
            assert!(
                legacy_vis(&mut app)
                    .iter()
                    .all(|v| *v == Visibility::Hidden),
                "{name}: legacy card hidden too"
            );
            let ps = app.world().resource::<PortraitPanelState>();
            assert!(
                !ps.was_open && ps.topic == LoreTopic::Quest,
                "{name}: topic reset"
            );

            // E while the panel is open must not accept.
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::KeyE);
            app.update();
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .release(KeyCode::KeyE);
            app.update();
            let st = app.world().resource::<StartingQuestState>();
            assert_eq!(st.phase, QuestPhase::Available, "{name}: E must not accept");
            assert!(!st.dialogue_open);

            // Closing the panel leaves the dialogue closed; E still cannot accept it.
            set(&mut app, false);
            app.update();
            assert!(!dialogue_open(&app), "{name}: dialogue stays closed");
            assert_eq!(root_vis(&mut app), Visibility::Hidden);
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::KeyE);
            app.update();
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .release(KeyCode::KeyE);
            app.update();
            assert_eq!(
                app.world().resource::<StartingQuestState>().phase,
                QuestPhase::Available,
                "{name}: E after closing the panel must not accept"
            );
        }
    }

    #[test]
    fn ndp1_e_still_accepts_while_portrait_is_showing() {
        let mut app = app();
        open_dialogue(&mut app);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyE);
        app.update();
        assert_eq!(
            app.world().resource::<StartingQuestState>().phase,
            QuestPhase::Active,
            "E accepts while the portrait panel shows the dialogue"
        );
    }

    #[test]
    fn ndp1_legacy_card_shows_when_portrait_plugin_is_absent() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<HexTravelState>()
            .init_resource::<SoftPresence>()
            .init_resource::<crate::input::PlayerInput>()
            .insert_resource(LaunchDoor::InYard)
            .add_plugins(StartingQuestsPlugin);
        app.update();
        open_dialogue(&mut app);
        assert!(dialogue_open(&app));
        let vis = legacy_vis(&mut app);
        assert!(
            !vis.is_empty() && vis.iter().all(|v| *v == Visibility::Visible),
            "{vis:?}"
        );
    }

    #[test]
    fn ndp1_completed_chain_keeps_legacy_lines_live() {
        let mut app = app();
        {
            let mut st = app.world_mut().resource_mut::<StartingQuestState>();
            st.phase = QuestPhase::AllCompleted;
            st.quest_index = SANCTUARY_QUESTS.len();
            st.completed_ids = SANCTUARY_QUESTS.iter().map(|q| q.id).collect();
        }
        open_dialogue(&mut app);
        assert_eq!(root_vis(&mut app), Visibility::Visible);
        let texts = rendered_texts(&mut app);
        for want in [
            CHAIN_COMPLETE_HEADING,
            CHAIN_COMPLETE_OBJECTIVE,
            CHAIN_COMPLETE_STATUS,
            "CHAIN COMPLETE",
        ] {
            assert!(texts.iter().any(|t| t == want), "missing {want:?}");
        }
        assert_eq!(CHAIN_COMPLETE_HEADING, "Sanctuary Prime Secured");
        assert_eq!(
            CHAIN_COMPLETE_OBJECTIVE,
            "Objective: Explore Coalition Reach & Heartwood"
        );
        assert_eq!(
            CHAIN_COMPLETE_STATUS,
            "All 3 Sanctuary opening quests completed"
        );
    }

    /// CANON-POLISH-1: the medallion is a grounded Marshal bust with nothing
    /// rising above the flat helm crown (no candle-flame plume).
    #[test]
    fn cp1_portrait_marshal_bust_has_flat_helm_and_no_plume() {
        let mut app = app();
        open_dialogue(&mut app);
        let world = app.world_mut();
        let mut q = world.query::<(&PortraitPart, &Node, &BackgroundColor)>();
        let parts: Vec<(PortraitPart, Node, Color)> = q
            .iter(world)
            .map(|(p, n, b)| (*p, n.clone(), b.0))
            .collect();
        let count = |want: PortraitPart| parts.iter().filter(|p| p.0 == want).count();
        assert_eq!(count(PortraitPart::Pauldron), 2, "two broad pauldrons");
        assert_eq!(count(PortraitPart::Gorget), 1, "high collar / gorget");
        assert_eq!(count(PortraitPart::Visor), 1, "visor slit");
        let helm = parts
            .iter()
            .find(|p| p.0 == PortraitPart::Helm)
            .expect("helm");
        let brow = parts
            .iter()
            .find(|p| p.0 == PortraitPart::BrowRidge)
            .expect("brow ridge");
        let top = |n: &Node| match n.top {
            Val::Px(v) => v,
            _ => panic!("px top"),
        };
        let height = |n: &Node| match n.height {
            Val::Px(v) => v,
            _ => panic!("px height"),
        };
        let width = |n: &Node| match n.width {
            Val::Px(v) => v,
            _ => panic!("px width"),
        };
        let helm_top = top(&helm.1);
        for (_, n, _) in &parts {
            assert!(
                top(n) >= helm_top,
                "nothing rises above the flat helm crown"
            );
        }
        assert!(
            width(&brow.1) > height(&brow.1) * 4.0,
            "brow ridge is a flat band"
        );
        assert!(
            top(&brow.1) > helm_top,
            "brow ridge sits across the helm front"
        );
        assert!(
            parts.iter().all(|p| p.2 != LOGO_ORANGE),
            "no orange candle-flame shape in the portrait"
        );
        for p in [
            PortraitPart::Pauldron,
            PortraitPart::Gorget,
            PortraitPart::BrowRidge,
        ] {
            assert!(
                parts.iter().any(|x| x.0 == p && x.2 == GOLD),
                "{p:?} carries gold trim"
            );
        }
    }

    /// CANON-POLISH-1: the portrait panel title shows the grounded Quest 1 name.
    #[test]
    fn cp1_portrait_panel_titles_quest_one_sanctuary_muster() {
        let mut app = app();
        open_dialogue(&mut app);
        let texts = rendered_texts(&mut app);
        assert!(texts.iter().any(|t| t == "Sanctuary Muster"), "{texts:?}");
        for t in &texts {
            let low = t.to_lowercase();
            assert!(!low.contains("lights of sanctuary"), "{t}");
            assert!(!low.contains("harmonic well"), "{t}");
            assert!(!low.contains("tend sanctuary glows"), "{t}");
        }
    }

    #[test]
    fn hub_bark_stays_anchored_on_target_under_ui_scale() {
        let vp_win = Vec2::new(900.0, 400.0);
        for scale in [0.7_f32, 2.0] {
            let pos = hub_bark_ui_pos(vp_win, scale);
            let center_x_win = (pos.x + BARK_W_PX * 0.5) * scale;
            assert!((center_x_win - vp_win.x).abs() < 1e-3, "x drift at {scale}");
            let expected_y = ((vp_win.y / scale) - 34.0).max(4.0);
            assert!((pos.y - expected_y).abs() < 1e-3, "y drift at {scale}");
        }
    }
}
