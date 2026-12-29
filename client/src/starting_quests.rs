//! QUEST-SANCTUARY-1 — Reusable per-peoples starting-zone quest system and
//! Sanctuary Prime's playable 3-quest opening chain (Sherif Dec 19, 2026
//! rulings t3328u-t3331u).
//!
//! Each of the five canon playable peoples from docs/PLAYABLE_RACES.md has its
//! own StartingZoneDef slot (like Classic/TBC WoW racial starting zones,
//! leveled up for Powrush-MMO). Sanctuary's 3-quest opening chain is fully
//! playable and wired to real Sanctuary loops (glow tending, Ore Vein mining +
//! Forge smithing, and Reach-edge combat), with a named quest-giver NPC
//! (Warden Vance), floating 3D !/? overhead marker, regal Quest Dialogue card,
//! and live HUD quest tracker replacing the bare Walk to a glow / Tend three
//! glows stubs.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::Button;
use shared::hex_travel::PlaceId;

use crate::combat_core::{play_find, set_pulse, CombatState, HEALTH};
use crate::droid::DroidState;
use crate::fight_end::DROP_GROW;
use crate::find_label::{MarkVerb, WorldMark};
use crate::first_harvest_epiphany::FirstHarvestEpiphany;

#[cfg(test)]
use crate::first_session_guidance::FirstSessionGuidance;
use crate::forge::{CraftedGear, FORGED_BLADE};
use crate::hex_travel::HexTravelState;
use crate::human_presence::SoftPresence;
use crate::hunt_skin::{add_capped, Materials};
use crate::input::PlayerInput;
use crate::level_up::push_level_up;
use crate::local_settings::MasterMuteGain;
use crate::mercy_harvest_nodes::NearbyMercyNode;
use crate::player_lineage::{Lineage, PlayerLineage};
use crate::skill_xp::{SkillXp, COMBAT, MINING, SMITHING, TEND};
use crate::title_screen::LaunchDoor;
use crate::ui_above_world::{LivedUiPlate, LIVED_UI_Z_LEDGER};
use crate::ui_kit;

/// Sanctuary courtyard spot (x, z) for Warden Vance: right in front-left of
/// spawn (0, 0), completely clear of the Forge, all three Ore Veins, all three
/// Sanctuary glows, the Homeland beacon, and yard trees.
pub const QUEST_GIVER_SPOT: [f32; 2] = [-1.6, -2.2];
/// QUEST-HEARTWOOD-1: Heartwood arrival-side spot (x, z) for the Frame Steward.
/// Clear of spawn (0, 0), the three Heartwood Ore Vein outcrops, the three glows,
/// the Heartwood ward posts, and the yard trees.
pub const HEARTWOOD_QUEST_GIVER_SPOT: [f32; 2] = [1.5, 4.0];
/// QUEST-DEPTHS-1: Depths arrival-side spot (x, z) for the Dominion Commander.
/// North of spawn (0, 0), clear of the three tended lantern veins, the Deep
/// Lantern, the Peace node, and the three glows.
pub const DEPTHS_QUEST_GIVER_SPOT: [f32; 2] = [0.0, 4.6];
/// Ground talk reach (m) for E Talk at the quest-giver.
pub const QUEST_TALK_REACH: f32 = 3.2;
/// WorldMark height (m) above the quest-giver's base.
pub const QUEST_MARK_LIFT: f32 = 3.15;
/// Toast duration (s) for quest accept / complete pulses.
const QUEST_PULSE_SECS: f64 = 4.0;
/// Dialogue card width (logical px), centered cleanly with zero HUD overlap.
pub const DIALOGUE_WIDTH_PX: f32 = 520.0;

// ---- Vivid regal palette (gold, cobalt, royal purple, champagne, silver-blue; zero green/brown/beige) ----
pub const MARSHAL_COBALT: [f32; 3] = [0.12, 0.34, 0.88];
pub const MARSHAL_PURPLE: [f32; 3] = [0.42, 0.16, 0.72];
pub const MARSHAL_GOLD: [f32; 3] = [1.0, 0.82, 0.20];
pub const MARSHAL_CHAMPAGNE: [f32; 3] = [0.96, 0.90, 0.78];
pub const MARSHAL_STEEL: [f32; 3] = [0.68, 0.75, 0.88];
pub const MARSHAL_RUBY: [f32; 3] = [0.92, 0.14, 0.34];
pub const MARKER_GOLD: [f32; 3] = [1.0, 0.84, 0.12];
pub const MARKER_SILVER: [f32; 3] = [0.78, 0.84, 0.95];
pub const PEDESTAL_INDIGO: [f32; 3] = [0.16, 0.17, 0.36];

/// Every colour this module paints on 3D meshes, for the vivid palette guard.
pub const PALETTE: [[f32; 3]; 9] = [
    MARSHAL_COBALT,
    MARSHAL_PURPLE,
    MARSHAL_GOLD,
    MARSHAL_CHAMPAGNE,
    MARSHAL_STEEL,
    MARSHAL_RUBY,
    MARKER_GOLD,
    MARKER_SILVER,
    PEDESTAL_INDIGO,
];

/// The five canon playable peoples from docs/PLAYABLE_RACES.md.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum PeoplesId {
    #[default]
    Human,
    Cydruid,
    Quellorian,
    Draek,
    Ambrosian,
}

impl PeoplesId {
    pub const ALL: [Self; 5] = [
        Self::Human,
        Self::Cydruid,
        Self::Quellorian,
        Self::Draek,
        Self::Ambrosian,
    ];

    pub fn from_lineage(lineage: Lineage) -> Self {
        match lineage {
            Lineage::Human => Self::Human,
            Lineage::Cydruid => Self::Cydruid,
            Lineage::Quellorian => Self::Quellorian,
            Lineage::Draek => Self::Draek,
            Lineage::Ambrosian => Self::Ambrosian,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Human => "Human",
            Self::Cydruid => "Cydruid",
            Self::Quellorian => "Quellorian",
            Self::Draek => "Draek",
            Self::Ambrosian => "Ambrosian",
        }
    }
}

/// Real gameplay objective kinds wired directly to existing client loops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestObjectiveKind {
    /// Tend 3 Sanctuary glows (SoftRbePool::tends, hold-E tends only; r3).
    TendSanctuaryLights,
    /// Mine 1 ore at an Ore Vein AND forge 1 blade at the Sanctuary Forge.
    MineAndForge,
    /// Defeat a foe at the Reach edge (Sanctuary/Heartwood foe or Threshold Sentry).
    DefeatReachFoe,
    /// Placeholder slot for upcoming per-peoples starting zones.
    FutureZoneHook,
}

/// Real reward payout applied on quest completion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuestReward {
    pub skill_index: usize,
    pub skill_xp: u32,
    pub bandages: u32,
    pub ore: u32,
    pub scrap: u32,
    pub grant_forged_blade: bool,
    pub summary: &'static str,
}

/// One quest step in a playable peoples' starting-zone chain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuestDef {
    pub id: &'static str,
    pub title: &'static str,
    pub lore: &'static str,
    pub turn_in_lore: &'static str,
    pub objective_label: &'static str,
    pub objective: QuestObjectiveKind,
    pub target: u32,
    pub reward: QuestReward,
}

/// Reusable per-peoples starting-zone definition (one per canon playable people).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StartingZoneDef {
    pub peoples: PeoplesId,
    pub place: PlaceId,
    pub zone_name: &'static str,
    pub homeland_banner: &'static str,
    pub giver_name: &'static str,
    pub giver_title: &'static str,
    pub playable_now: bool,
    pub quests: &'static [QuestDef],
}

/// Sanctuary Prime's 3-quest opening chain.
pub const SANCTUARY_QUESTS: &[QuestDef] = &[
    QuestDef {
        id: "sanctuary_lights",
        title: "Sanctuary Muster",
        lore: "Welcome to Sanctuary Prime, recruit. Report for the muster: inspect and activate the three courtyard defense beacons so the Stavehold gate watch is ready.",
        turn_in_lore: "Muster logged, and every beacon is active. Take these field bandages and keep your stride.",
        objective_label: "Activate courtyard beacons",
        objective: QuestObjectiveKind::TendSanctuaryLights,
        target: 3,
        reward: QuestReward {
            skill_index: TEND,
            skill_xp: 30,
            bandages: 2,
            ore: 0,
            scrap: 0,
            grant_forged_blade: false,
            summary: "+30 Tending XP · 2 Bandages",
        },
    },
    QuestDef {
        id: "ore_and_steel",
        title: "Ore and Steel",
        lore: "Light keeps the dome standing, but steel keeps the road open. Mine ore from a courtyard Ore Vein and hammer a blade at the Sanctuary Forge.",
        turn_in_lore: "Clean edge and solid temper. Here is extra ore and scrap to keep your kit sharp.",
        objective_label: "Mine ore and forge a blade",
        objective: QuestObjectiveKind::MineAndForge,
        target: 2,
        reward: QuestReward {
            skill_index: SMITHING,
            skill_xp: 40,
            bandages: 0,
            ore: 2,
            scrap: 2,
            grant_forged_blade: false,
            summary: "+40 Smithing XP · 2 Ore · 2 Scrap",
        },
    },
    QuestDef {
        id: "edge_of_the_reach",
        title: "Edge of the Reach",
        lore: "Hostiles prowl just beyond the Sanctuary gate. Test your steel against a foe at the Reach edge or a Threshold Sentry, then report back.",
        turn_in_lore: "You held the line. Sanctuary Prime stands stronger with you in the Reach — the frontier is yours.",
        objective_label: "Defeat a foe at the Reach edge",
        objective: QuestObjectiveKind::DefeatReachFoe,
        target: 1,
        reward: QuestReward {
            skill_index: COMBAT,
            skill_xp: 60,
            bandages: 2,
            ore: 0,
            scrap: 0,
            grant_forged_blade: true,
            summary: "+60 Combat XP · Forged Blade · 2 Bandages",
        },
    },
];

const CYDRUID_PREVIEW: &[QuestDef] = &[QuestDef {
    id: "heartwood_calibration",
    title: "Heartwood Calibration",
    lore: "Report to the Frame Steward in the Heartwood. Ready your frame and check the Verdant Heartwood relays before you harvest.",
    turn_in_lore: "Frame checked and ready. The Heartwood relays are steady.",
    objective_label: "Check Heartwood relays",
    objective: QuestObjectiveKind::FutureZoneHook,
    target: 1,
    reward: QuestReward {
        skill_index: TEND,
        skill_xp: 30,
        bandages: 1,
        ore: 0,
        scrap: 0,
        grant_forged_blade: false,
        summary: "+30 Tending XP · 1 Bandage",
    },
}];

const QUELLORIAN_PREVIEW: &[QuestDef] = &[QuestDef {
    id: "harmonic_alignment",
    title: "Harmonic Alignment",
    lore: "Report to the Relay Captain at the Threshold. Secure the crystal relays at the Threshold overlook.",
    turn_in_lore: "Relays secured. The shelf is clear for the watch.",
    objective_label: "Secure the crystal relays",
    objective: QuestObjectiveKind::FutureZoneHook,
    target: 1,
    reward: QuestReward {
        skill_index: TEND,
        skill_xp: 30,
        bandages: 1,
        ore: 0,
        scrap: 0,
        grant_forged_blade: false,
        summary: "+30 Tending XP · 1 Bandage",
    },
}];

const DRAEK_PREVIEW: &[QuestDef] = &[QuestDef {
    id: "iron_muster",
    title: "Iron Muster",
    lore: "Weakness is recycled. Report to the Abyssal Depths relay and claim your Dominion issue.",
    turn_in_lore: "Order confirmed. Advance into the Depths.",
    objective_label: "Claim Dominion relay issue",
    objective: QuestObjectiveKind::FutureZoneHook,
    target: 1,
    reward: QuestReward {
        skill_index: COMBAT,
        skill_xp: 30,
        bandages: 0,
        ore: 1,
        scrap: 1,
        grant_forged_blade: false,
        summary: "+30 Combat XP · 1 Ore · 1 Scrap",
    },
}];

/// Registry of all five canon playable peoples' starting zones.
pub const STARTING_ZONES: [StartingZoneDef; 5] = [
    StartingZoneDef {
        peoples: PeoplesId::Human,
        place: PlaceId::Sanctuary,
        zone_name: "Sanctuary Prime",
        homeland_banner: "Coalition Reach · Sanctuary Prime",
        giver_name: "Warden Vance",
        giver_title: "Sanctuary Marshal",
        playable_now: true,
        quests: SANCTUARY_QUESTS,
    },
    StartingZoneDef {
        peoples: PeoplesId::Ambrosian,
        place: PlaceId::Sanctuary,
        zone_name: "Sanctuary Prime",
        homeland_banner: "Prism Choir · Sanctuary · The Well",
        giver_name: "Warden Vance",
        giver_title: "Sanctuary Marshal",
        playable_now: true,
        quests: SANCTUARY_QUESTS,
    },
    StartingZoneDef {
        peoples: PeoplesId::Cydruid,
        place: PlaceId::Heartwood,
        zone_name: "Verdant Heartwood",
        homeland_banner: "Cydruids of Heartwood · Verdant Heartwood",
        giver_name: "Frame Steward",
        giver_title: "Heartwood Frame Keeper",
        playable_now: false,
        quests: CYDRUID_PREVIEW,
    },
    StartingZoneDef {
        peoples: PeoplesId::Quellorian,
        // Threshold is the Quellorian landing (PLAYABLE_RACES.md 1.1); on the disk it
        // rides the Heartwood hex, and PlaceId has no separate Threshold variant.
        place: PlaceId::Heartwood,
        zone_name: "Crystal Spires",
        homeland_banner: "Aetherion Luminari · Crystal Spires",
        giver_name: "Relay Captain",
        giver_title: "Resonance Guide",
        playable_now: false,
        quests: QUELLORIAN_PREVIEW,
    },
    StartingZoneDef {
        peoples: PeoplesId::Draek,
        place: PlaceId::Depths,
        zone_name: "Abyssal Depths",
        homeland_banner: "Draek Dominion · Abyssal Depths",
        giver_name: "Dominion Commander",
        giver_title: "Dominion Tactician",
        playable_now: false,
        quests: DRAEK_PREVIEW,
    },
];

/// Look up the starting-zone definition for a playable people.
pub fn starting_zone_for(peoples: PeoplesId) -> &'static StartingZoneDef {
    match peoples {
        PeoplesId::Human => &STARTING_ZONES[0],
        PeoplesId::Ambrosian => &STARTING_ZONES[1],
        PeoplesId::Cydruid => &STARTING_ZONES[2],
        PeoplesId::Quellorian => &STARTING_ZONES[3],
        PeoplesId::Draek => &STARTING_ZONES[4],
    }
}

/// Lifecycle state of the current quest in the active starting-zone chain.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum QuestPhase {
    /// Overhead golden ! — quest is ready to accept from the quest-giver.
    #[default]
    Available,
    /// Overhead silver ? — quest accepted and in progress.
    Active,
    /// Overhead golden ? — objective complete, ready to turn in.
    ReadyToTurnIn,
    /// All quests in this starting-zone chain have been completed.
    AllCompleted,
}

/// SANCTUARY-GUIDE-SYNC-1: serializable snapshot of Sanctuary questline progress.
#[derive(Debug, Clone, Default)]
pub struct SanctuaryQuestSave {
    pub quest_index: Option<usize>,
    pub phase: Option<u8>,
    pub progress: Option<u32>,
    pub completed: Option<Vec<String>>,
    pub mined: Option<bool>,
    pub forged: Option<bool>,
    /// r2 (Clerk RETURN 7888367486): the pre-accept baselines, so a reload never credits pre-accept work.
    pub tends_at_accept: Option<u32>,
    pub ore_at_accept: Option<u32>,
    pub mining_xp_at_accept: Option<u32>,
    pub crafted_at_accept: Option<usize>,
    pub smithing_xp_at_accept: Option<u32>,
    pub predator_down_at_accept: Option<bool>,
    pub sentry_down_at_accept: Option<bool>,
}

/// Live client resource tracking the player's starting-zone questline.
#[derive(Resource, Debug, Clone)]
pub struct StartingQuestState {
    pub peoples: PeoplesId,
    pub quest_index: usize,
    pub phase: QuestPhase,
    pub progress: u32,
    pub dialogue_open: bool,
    /// While the dialogue is open, and until E is let go after it closes, the
    /// dialogue owns E so the harvest handler cannot overwrite the quest toast
    /// with "Step closer to ..." or tend a glow on the same press.
    pub hold_e_until_release: bool,
    pub baseline_tends: u32,
    pub carried_tends: u32,
    pub baseline_ore: u32,
    pub baseline_mining_xp: u32,
    pub baseline_crafted: usize,
    pub baseline_smithing_xp: u32,
    pub mined_in_quest: bool,
    pub forged_in_quest: bool,
    pub baseline_pred_down: bool,
    pub baseline_droid_down: bool,
    pub foe_defeated_in_quest: bool,
    pub completed_ids: Vec<&'static str>,
    /// r2: an Active save written before the baselines were saved has no tends baseline; the first sync
    /// after load takes the restored tend count as the baseline and keeps the carried progress.
    pub tends_baseline_pending: bool,
    /// QUEST-HEARTWOOD-1: Heartwood Calibration phase, kept apart from Sanctuary's chain.
    pub heartwood_phase: QuestPhase,
    pub heartwood_progress: u32,
    pub heartwood_baseline_tends: u32,
    pub heartwood_carried: u32,
    pub heartwood_baseline_wards: u32,
    pub heartwood_wards_pending: bool,
    /// After load, the first sync adopts the restored counters as watermarks
    /// without crediting the gap since the saved accept-time baseline.
    pub heartwood_watermarks_pending: bool,
    /// Which giver opened the shared dialogue. False is Warden Vance.
    pub heartwood_dialogue: bool,
    /// QUEST-DEPTHS-1: Iron Muster phase, kept apart from Sanctuary and Heartwood.
    pub depths_phase: QuestPhase,
    pub depths_progress: u32,
    pub depths_baseline_tends: u32,
    pub depths_carried: u32,
    pub depths_baseline_wards: u32,
    pub depths_wards_pending: bool,
    pub depths_watermarks_pending: bool,
    /// Which giver opened the shared dialogue. True with heartwood_dialogue false is the Dominion Commander.
    pub depths_dialogue: bool,
    /// QUEST-THE-WELL-1: Prism Choir Stations phase, kept apart from the other chains.
    pub well_phase: QuestPhase,
    pub well_progress: u32,
    /// Bit i is set when Prism Choir station i has been inspected.
    pub well_mask: u8,
    /// Which giver opened the shared dialogue. True is the Prism Choir Liaison in The Well.
    pub well_dialogue: bool,
    /// QUEST-TAUN-1: Nexus Relay Beacons phase, kept apart from the other chains.
    pub taun_phase: QuestPhase,
    pub taun_progress: u32,
    /// Bit i is set when Nexus relay beacon i has been inspected.
    pub taun_mask: u8,
    /// Which giver opened the shared dialogue. True is the Relay Captain in TAUN.
    pub taun_dialogue: bool,
    /// QUEST-TBS-1: Psionic Relay Nodes phase, kept apart from the other chains.
    pub tbs_phase: QuestPhase,
    pub tbs_progress: u32,
    /// Bit i is set when psionic relay node i has been inspected.
    pub tbs_mask: u8,
    /// Which giver opened the shared dialogue. True is the Dominion Commander in TBS.
    pub tbs_dialogue: bool,
    /// QUEST-STALACTITE-1: Conduit Relay Check phase, kept apart from the other chains.
    pub stalactite_phase: QuestPhase,
    pub stalactite_progress: u32,
    /// Bit i is set when frame conduit station i has been inspected.
    pub stalactite_mask: u8,
    /// Which giver opened the shared dialogue. True is the Frame Steward in Stalactite City.
    pub stalactite_dialogue: bool,
    /// UNBOUND-QUEST-1: Unbound Salvage phase, kept apart from the other chains.
    pub unbound_phase: QuestPhase,
    pub unbound_progress: u32,
    /// Bit i is set when Dominion salvage cache i has been recovered.
    pub unbound_mask: u8,
    /// Which giver opened the shared dialogue. True is the Camp Keeper at the Unbound Camp.
    pub unbound_dialogue: bool,
    /// INTENT-SEAM-1: stable ids of claimed quest rewards for idempotent replay safety.
    pub claimed_rewards: std::collections::BTreeSet<String>,
}

impl Default for StartingQuestState {
    fn default() -> Self {
        Self {
            peoples: PeoplesId::Human,
            quest_index: 0,
            phase: QuestPhase::Available,
            progress: 0,
            dialogue_open: false,
            hold_e_until_release: false,
            baseline_tends: 0,
            carried_tends: 0,
            baseline_ore: 0,
            baseline_mining_xp: 0,
            baseline_crafted: 0,
            baseline_smithing_xp: 0,
            mined_in_quest: false,
            forged_in_quest: false,
            baseline_pred_down: false,
            baseline_droid_down: false,
            foe_defeated_in_quest: false,
            completed_ids: Vec::new(),
            tends_baseline_pending: false,
            heartwood_phase: QuestPhase::Available,
            heartwood_progress: 0,
            heartwood_baseline_tends: 0,
            heartwood_carried: 0,
            heartwood_baseline_wards: 0,
            heartwood_wards_pending: false,
            heartwood_watermarks_pending: false,
            heartwood_dialogue: false,
            depths_phase: QuestPhase::Available,
            depths_progress: 0,
            depths_baseline_tends: 0,
            depths_carried: 0,
            depths_baseline_wards: 0,
            depths_wards_pending: false,
            depths_watermarks_pending: false,
            depths_dialogue: false,
            well_phase: QuestPhase::Available,
            well_progress: 0,
            well_mask: 0,
            well_dialogue: false,
            taun_phase: QuestPhase::Available,
            taun_progress: 0,
            taun_mask: 0,
            taun_dialogue: false,
            tbs_phase: QuestPhase::Available,
            tbs_progress: 0,
            tbs_mask: 0,
            tbs_dialogue: false,
            stalactite_phase: QuestPhase::Available,
            stalactite_progress: 0,
            stalactite_mask: 0,
            stalactite_dialogue: false,
            unbound_phase: QuestPhase::Available,
            unbound_progress: 0,
            unbound_mask: 0,
            unbound_dialogue: false,
            claimed_rewards: std::collections::BTreeSet::new(),
        }
    }
}

impl StartingQuestState {
    /// Active starting-zone definition for the Sanctuary playable chain.
    pub fn sanctuary_zone(&self) -> &'static StartingZoneDef {
        let z = starting_zone_for(self.peoples);
        if z.place == PlaceId::Sanctuary && z.playable_now {
            z
        } else {
            starting_zone_for(PeoplesId::Human)
        }
    }

    pub fn current_quest(&self) -> Option<&'static QuestDef> {
        if self.phase == QuestPhase::AllCompleted {
            return None;
        }
        self.sanctuary_zone().quests.get(self.quest_index)
    }

    /// True while Sanctuary's starting chain still drives the HUD tracker.
    pub fn sanctuary_chain_open(&self) -> bool {
        self.phase != QuestPhase::AllCompleted
    }

    /// Live HUD quest tracker line replacing the bare Tend three glows stub.
    pub fn hud_tracker_line(&self, place: PlaceId) -> Option<String> {
        if place == PlaceId::Heartwood {
            return self.heartwood_hud_tracker_line();
        }
        if place == PlaceId::Depths {
            // UNBOUND-QUEST-1: an accepted, unfinished Unbound Salvage quest owns the Depths tracker.
            if matches!(self.unbound_phase, QuestPhase::Active | QuestPhase::ReadyToTurnIn) {
                return self.unbound_hud_tracker_line();
            }
            return self.depths_hud_tracker_line();
        }
        if place == PlaceId::TheWell {
            return self.well_hud_tracker_line();
        }
        if place == PlaceId::Taun {
            return self.taun_hud_tracker_line();
        }
        if place == PlaceId::BroodSpire {
            return self.tbs_hud_tracker_line();
        }
        if place == PlaceId::StalactiteCity {
            return self.stalactite_hud_tracker_line();
        }
        if place != PlaceId::Sanctuary || !self.sanctuary_chain_open() {
            return None;
        }
        let zone = self.sanctuary_zone();
        let q = self.current_quest()?;
        match self.phase {
            QuestPhase::Available => Some(format!("Talk to {} (!)", zone.giver_name)),
            QuestPhase::Active => Some(format!("{} ({}/{})", q.title, self.progress.min(q.target), q.target)),
            QuestPhase::ReadyToTurnIn => Some(format!("Return to {} (?)", zone.giver_name)),
            QuestPhase::AllCompleted => None,
        }
    }

    /// Accept the currently available quest, snapshotting baselines for delta tracking.
    pub fn accept_current(
        &mut self,
        tends: u32,
        materials: Option<&Materials>,
        crafted: Option<&CraftedGear>,
        skills: Option<&SkillXp>,
        combat: Option<&CombatState>,
        droid: Option<&DroidState>,
    ) -> Option<&'static QuestDef> {
        if self.phase != QuestPhase::Available {
            return None;
        }
        let q = self.current_quest()?;
        self.phase = QuestPhase::Active;
        self.progress = 0;
        self.baseline_tends = tends;
        self.carried_tends = 0;
        self.mined_in_quest = false;
        self.forged_in_quest = false;
        self.foe_defeated_in_quest = false;
        self.baseline_pred_down = combat.is_some_and(|c| c.predator_taken >= HEALTH);
        self.baseline_droid_down = droid.is_some_and(|d| d.taken >= HEALTH);
        self.baseline_ore = materials.map_or(0, |m| m.ore);
        self.baseline_mining_xp = skills.map_or(0, |s| s.xp[MINING]);
        self.baseline_crafted = crafted.map_or(0, |g| g.count(FORGED_BLADE));
        self.baseline_smithing_xp = skills.map_or(0, |s| s.xp[SMITHING]);
        Some(q)
    }

    /// Update live objective progress from real gameplay resources.
    pub fn sync_progress(
        &mut self,
        tends: u32,
        materials: Option<&Materials>,
        crafted: Option<&CraftedGear>,
        skills: Option<&SkillXp>,
        combat: Option<&CombatState>,
        droid: Option<&DroidState>,
    ) {
        if !matches!(self.phase, QuestPhase::Active | QuestPhase::ReadyToTurnIn) {
            return;
        }
        let Some(q) = self.current_quest() else {
            return;
        };
        if self.tends_baseline_pending {
            self.tends_baseline_pending = false;
            self.baseline_tends = tends;
        }
        let next = match q.objective {
            // r2: carried_tends is the progress saved before a reload. Tends made since accept are
            // tends - baseline_tends once the tend count is restored, so take the larger of the two
            // (adding them would count post-accept tends made before the save twice).
            QuestObjectiveKind::TendSanctuaryLights => self
                .carried_tends
                .max(tends.saturating_sub(self.baseline_tends))
                .min(q.target),
            QuestObjectiveKind::MineAndForge => {
                let ore_now = materials.map_or(0, |m| m.ore);
                let mining_now = skills.map_or(0, |s| s.xp[MINING]);
                let crafted_now = crafted.map_or(0, |g| g.count(FORGED_BLADE));
                let smithing_now = skills.map_or(0, |s| s.xp[SMITHING]);
                if ore_now > self.baseline_ore || mining_now > self.baseline_mining_xp {
                    self.mined_in_quest = true;
                }
                if crafted_now > self.baseline_crafted || smithing_now > self.baseline_smithing_xp {
                    self.forged_in_quest = true;
                }
                u32::from(self.mined_in_quest) + u32::from(self.forged_in_quest)
            }
            QuestObjectiveKind::DefeatReachFoe => {
                let pred_down = combat.is_some_and(|c| c.predator_taken >= HEALTH);
                let droid_down = droid.is_some_and(|d| d.taken >= HEALTH);
                if !pred_down {
                    self.baseline_pred_down = false;
                }
                if !droid_down {
                    self.baseline_droid_down = false;
                }
                if (pred_down && !self.baseline_pred_down) || (droid_down && !self.baseline_droid_down) {
                    self.foe_defeated_in_quest = true;
                }
                u32::from(self.foe_defeated_in_quest)
            }
            QuestObjectiveKind::FutureZoneHook => 0,
        };
        self.progress = next.min(q.target);
        if self.progress >= q.target {
            self.phase = QuestPhase::ReadyToTurnIn;
        } else {
            self.phase = QuestPhase::Active;
        }
    }

    /// Complete the ready quest, apply its real rewards, and advance to the next step.
    pub fn complete_current(
        &mut self,
        materials: Option<&mut Materials>,
        crafted: Option<&mut CraftedGear>,
        skills: Option<&mut SkillXp>,
    ) -> Option<(&'static QuestDef, Option<(usize, u32)>)> {
        if self.phase != QuestPhase::ReadyToTurnIn {
            return None;
        }
        let q = self.current_quest()?;
        let reward = q.reward;
        let leveled = skills
            .and_then(|s| s.gain(reward.skill_index, reward.skill_xp))
            .map(|lvl| (reward.skill_index, lvl));
        if let Some(m) = materials {
            if reward.bandages > 0 {
                add_capped(&mut m.bandages, reward.bandages);
            }
            if reward.ore > 0 {
                add_capped(&mut m.ore, reward.ore);
            }
            if reward.scrap > 0 {
                add_capped(&mut m.scrap, reward.scrap);
            }
        }
        if reward.grant_forged_blade {
            if let Some(g) = crafted {
                g.add(FORGED_BLADE);
            }
        }
        self.completed_ids.push(q.id);
        self.quest_index += 1;
        self.progress = 0;
        self.carried_tends = 0;
        self.mined_in_quest = false;
        self.forged_in_quest = false;
        self.baseline_pred_down = false;
        self.baseline_droid_down = false;
        self.foe_defeated_in_quest = false;
        if self.quest_index >= self.sanctuary_zone().quests.len() {
            self.phase = QuestPhase::AllCompleted;
        } else {
            self.phase = QuestPhase::Available;
        }
        Some((q, leveled))
    }

    /// SANCTUARY-GUIDE-SYNC-1: compact save snapshot for local_session_persist.
    pub fn to_save(&self) -> SanctuaryQuestSave {
        let phase = match self.phase {
            QuestPhase::Available => 0,
            QuestPhase::Active => 1,
            QuestPhase::ReadyToTurnIn => 2,
            QuestPhase::AllCompleted => 3,
        };
        SanctuaryQuestSave {
            quest_index: Some(self.quest_index),
            phase: Some(phase),
            progress: Some(self.progress),
            completed: Some(self.completed_ids.iter().map(|s| (*s).to_string()).collect()),
            mined: Some(self.mined_in_quest),
            forged: Some(self.forged_in_quest),
            tends_at_accept: Some(self.baseline_tends),
            ore_at_accept: Some(self.baseline_ore),
            mining_xp_at_accept: Some(self.baseline_mining_xp),
            crafted_at_accept: Some(self.baseline_crafted),
            smithing_xp_at_accept: Some(self.baseline_smithing_xp),
            predator_down_at_accept: Some(self.baseline_pred_down),
            sentry_down_at_accept: Some(self.baseline_droid_down),
        }
    }

    /// SANCTUARY-GUIDE-SYNC-1: restore Sanctuary quest state from a local session save.
    /// Unknown/absent fields default cleanly to a fresh Available quest 0.
    pub fn from_save(
        saved: SanctuaryQuestSave,
        materials: Option<&Materials>,
        crafted: Option<&CraftedGear>,
        skills: Option<&SkillXp>,
    ) -> Self {
        let SanctuaryQuestSave {
            quest_index,
            phase: phase_u8,
            progress,
            completed,
            mined,
            forged,
            tends_at_accept,
            ore_at_accept,
            mining_xp_at_accept,
            crafted_at_accept,
            smithing_xp_at_accept,
            predator_down_at_accept,
            sentry_down_at_accept,
        } = saved;
        let mut st = Self::default();
        let quests = st.sanctuary_zone().quests;
        let len = quests.len();
        if let Some(ids) = completed {
            for raw in ids {
                if let Some(def) = quests.iter().find(|q| q.id == raw) {
                    if !st.completed_ids.contains(&def.id) {
                        st.completed_ids.push(def.id);
                    }
                }
            }
        }
        let idx = quest_index.unwrap_or(st.completed_ids.len()).min(len);
        st.quest_index = idx;
        st.phase = if idx >= len {
            QuestPhase::AllCompleted
        } else {
            match phase_u8 {
                Some(1) => QuestPhase::Active,
                Some(2) => QuestPhase::ReadyToTurnIn,
                Some(3) => QuestPhase::AllCompleted,
                _ => QuestPhase::Available,
            }
        };
        if let Some(q) = st.current_quest() {
            let prog = progress.unwrap_or(0).min(q.target);
            st.progress = prog;
            // r2 (Clerk RETURN 7888367486): restore the saved accept baselines. A save without them (an older
            // build) falls back: ore/XP/blade baselines take the loaded values (the sticky mined/forged flags
            // keep Quest 2 progress), foe baselines count a foe still down with no credit yet as already down,
            // and the tends baseline is taken on the first sync after load.
            let active = matches!(st.phase, QuestPhase::Active | QuestPhase::ReadyToTurnIn);
            st.baseline_ore = ore_at_accept.unwrap_or_else(|| materials.map_or(0, |m| m.ore));
            st.baseline_mining_xp = mining_xp_at_accept.unwrap_or_else(|| skills.map_or(0, |s| s.xp[MINING]));
            st.baseline_crafted = crafted_at_accept.unwrap_or_else(|| crafted.map_or(0, |g| g.count(FORGED_BLADE)));
            st.baseline_smithing_xp = smithing_xp_at_accept.unwrap_or_else(|| skills.map_or(0, |s| s.xp[SMITHING]));
            st.baseline_tends = tends_at_accept.unwrap_or(0);
            st.tends_baseline_pending = active && tends_at_accept.is_none();
            let legacy_down = active && prog == 0;
            st.baseline_pred_down = predator_down_at_accept.unwrap_or(legacy_down);
            st.baseline_droid_down = sentry_down_at_accept.unwrap_or(legacy_down);
            match q.objective {
                QuestObjectiveKind::TendSanctuaryLights => {
                    if matches!(st.phase, QuestPhase::Active | QuestPhase::ReadyToTurnIn) {
                        st.carried_tends = prog;
                    }
                }
                QuestObjectiveKind::MineAndForge => {
                    st.mined_in_quest = mined.unwrap_or(prog >= 1);
                    st.forged_in_quest = forged.unwrap_or(prog >= 2);
                }
                QuestObjectiveKind::DefeatReachFoe => {
                    st.foe_defeated_in_quest = prog >= 1 || st.phase == QuestPhase::ReadyToTurnIn;
                }
                QuestObjectiveKind::FutureZoneHook => {}
            }
        }
        st
    }
}



/// QUEST-HEARTWOOD-1: the Verdant Heartwood starting zone (Frame Steward).
pub fn heartwood_zone() -> &'static StartingZoneDef {
    &STARTING_ZONES[2]
}

pub fn heartwood_quest() -> &'static QuestDef {
    &heartwood_zone().quests[0]
}

impl StartingQuestState {
    pub fn heartwood_hud_tracker_line(&self) -> Option<String> {
        let zone = heartwood_zone();
        let q = heartwood_quest();
        match self.heartwood_phase {
            QuestPhase::Available => Some(format!("Talk to {} (!)", zone.giver_name)),
            QuestPhase::Active => Some(format!(
                "{} ({}/{})",
                q.objective_label,
                self.heartwood_progress.min(q.target),
                q.target
            )),
            QuestPhase::ReadyToTurnIn => Some(format!("Return to {} (?)", zone.giver_name)),
            QuestPhase::AllCompleted => None,
        }
    }

    pub fn accept_heartwood(&mut self, tends: u32, wards: u32) -> Option<&'static QuestDef> {
        if self.heartwood_phase != QuestPhase::Available {
            return None;
        }
        self.heartwood_phase = QuestPhase::Active;
        self.heartwood_progress = 0;
        self.heartwood_carried = 0;
        self.heartwood_baseline_tends = tends;
        self.heartwood_baseline_wards = wards;
        self.heartwood_wards_pending = true;
        Some(heartwood_quest())
    }

    /// Count Heartwood glow tends and ward tends from positive deltas of the
    /// last-observed watermarks. Watermarks advance every frame in every zone,
    /// so a tend made outside Heartwood is absorbed and is not credited on return.
    /// A drop (`current < last_seen`) is a counter reset, not progress.
    pub fn sync_heartwood_progress(&mut self, in_heartwood: bool, tends: u32, wards: u32) {
        let q = heartwood_quest();
        if self.heartwood_wards_pending {
            self.heartwood_wards_pending = false;
            self.heartwood_baseline_wards = wards;
            if self.heartwood_watermarks_pending {
                self.heartwood_watermarks_pending = false;
                self.heartwood_baseline_tends = tends;
            }
        } else if self.heartwood_watermarks_pending {
            self.heartwood_watermarks_pending = false;
            self.heartwood_baseline_tends = tends;
            self.heartwood_baseline_wards = wards;
        }
        let glow = tends.saturating_sub(self.heartwood_baseline_tends);
        let ward = wards.saturating_sub(self.heartwood_baseline_wards);
        self.heartwood_baseline_tends = tends;
        self.heartwood_baseline_wards = wards;
        let active = matches!(self.heartwood_phase, QuestPhase::Active | QuestPhase::ReadyToTurnIn);
        if active && in_heartwood {
            self.heartwood_carried = self.heartwood_carried.saturating_add(glow.max(ward));
        }
        if !active {
            return;
        }
        self.heartwood_progress = self.heartwood_carried.min(q.target);
        if self.heartwood_progress >= q.target {
            self.heartwood_phase = QuestPhase::ReadyToTurnIn;
        } else {
            self.heartwood_phase = QuestPhase::Active;
        }
    }

    pub fn complete_heartwood(
        &mut self,
        materials: Option<&mut Materials>,
        skills: Option<&mut SkillXp>,
    ) -> Option<(&'static QuestDef, Option<(usize, u32)>)> {
        if self.heartwood_phase != QuestPhase::ReadyToTurnIn {
            return None;
        }
        let q = heartwood_quest();
        let reward = q.reward;
        let leveled = skills
            .and_then(|s| s.gain(reward.skill_index, reward.skill_xp))
            .map(|lvl| (reward.skill_index, lvl));
        if let Some(m) = materials {
            if reward.bandages > 0 {
                add_capped(&mut m.bandages, reward.bandages);
            }
        }
        self.heartwood_phase = QuestPhase::AllCompleted;
        self.heartwood_progress = q.target;
        Some((q, leveled))
    }

    pub fn heartwood_to_save(&self) -> (Option<u8>, Option<u32>, Option<u32>, Option<u32>) {
        let phase = match self.heartwood_phase {
            QuestPhase::Available => 0,
            QuestPhase::Active => 1,
            QuestPhase::ReadyToTurnIn => 2,
            QuestPhase::AllCompleted => 3,
        };
        (
            Some(phase),
            Some(self.heartwood_progress),
            Some(self.heartwood_baseline_tends),
            Some(self.heartwood_baseline_wards),
        )
    }

    pub fn restore_heartwood(
        &mut self,
        phase: Option<u8>,
        progress: Option<u32>,
        tends_at_accept: Option<u32>,
        wards_at_accept: Option<u32>,
    ) {
        self.heartwood_phase = match phase {
            Some(1) => QuestPhase::Active,
            Some(2) => QuestPhase::ReadyToTurnIn,
            Some(3) => QuestPhase::AllCompleted,
            _ => QuestPhase::Available,
        };
        let target = heartwood_quest().target;
        self.heartwood_progress = progress.unwrap_or(0).min(target);
        self.heartwood_carried = if matches!(self.heartwood_phase, QuestPhase::Active | QuestPhase::ReadyToTurnIn) {
            self.heartwood_progress
        } else {
            0
        };
        self.heartwood_baseline_tends = tends_at_accept.unwrap_or(0);
        self.heartwood_baseline_wards = wards_at_accept.unwrap_or(0);
        self.heartwood_watermarks_pending = matches!(
            self.heartwood_phase,
            QuestPhase::Active | QuestPhase::ReadyToTurnIn
        );
    }
}

/// QUEST-DEPTHS-1: the Draek Dominion starting zone (Dominion Commander).
pub fn depths_zone() -> &'static StartingZoneDef {
    &STARTING_ZONES[4]
}

pub fn depths_quest() -> &'static QuestDef {
    &depths_zone().quests[0]
}

impl StartingQuestState {
    pub fn depths_hud_tracker_line(&self) -> Option<String> {
        let zone = depths_zone();
        let q = depths_quest();
        match self.depths_phase {
            QuestPhase::Available => Some(format!("Talk to {} (!)", zone.giver_name)),
            QuestPhase::Active => Some(format!(
                "{} ({}/{})",
                q.objective_label,
                self.depths_progress.min(q.target),
                q.target
            )),
            QuestPhase::ReadyToTurnIn => Some(format!("Return to {} (?)", zone.giver_name)),
            QuestPhase::AllCompleted => None,
        }
    }

    pub fn accept_depths(&mut self, tends: u32, wards: u32) -> Option<&'static QuestDef> {
        if self.depths_phase != QuestPhase::Available {
            return None;
        }
        self.depths_phase = QuestPhase::Active;
        self.depths_progress = 0;
        self.depths_carried = 0;
        self.depths_baseline_tends = tends;
        self.depths_baseline_wards = wards;
        self.depths_wards_pending = true;
        // The next sync adopts the live Depths counters as watermarks, so tends
        // made on this visit before the accept are not credited.
        self.depths_watermarks_pending = true;
        Some(depths_quest())
    }

    /// Count live Depths actions: Peace-node tends (`DepthsPeaceTend.tends`)
    /// and tended lantern veins (`DepthsVeins` stage). Both counters reset when
    /// the player leaves Depths. Positive deltas of the last-observed
    /// watermarks advance the quest. Watermarks advance every frame in every
    /// zone, so a change made outside Depths is absorbed and is not credited
    /// on return. A drop (`current < last_seen`) is a counter reset, not progress.
    pub fn sync_depths_progress(&mut self, in_depths: bool, peace_tends: u32, vein_stage: u32) {
        let tends = peace_tends;
        let wards = vein_stage;
        let q = depths_quest();
        if self.depths_wards_pending {
            self.depths_wards_pending = false;
            self.depths_baseline_wards = wards;
            if self.depths_watermarks_pending {
                self.depths_watermarks_pending = false;
                self.depths_baseline_tends = tends;
            }
        } else if self.depths_watermarks_pending {
            self.depths_watermarks_pending = false;
            self.depths_baseline_tends = tends;
            self.depths_baseline_wards = wards;
        }
        let glow = tends.saturating_sub(self.depths_baseline_tends);
        let ward = wards.saturating_sub(self.depths_baseline_wards);
        self.depths_baseline_tends = tends;
        self.depths_baseline_wards = wards;
        let active = matches!(self.depths_phase, QuestPhase::Active | QuestPhase::ReadyToTurnIn);
        if active && in_depths {
            self.depths_carried = self.depths_carried.saturating_add(glow.max(ward));
        }
        if !active {
            return;
        }
        self.depths_progress = self.depths_carried.min(q.target);
        if self.depths_progress >= q.target {
            self.depths_phase = QuestPhase::ReadyToTurnIn;
        } else {
            self.depths_phase = QuestPhase::Active;
        }
    }

    pub fn complete_depths(
        &mut self,
        materials: Option<&mut Materials>,
        skills: Option<&mut SkillXp>,
    ) -> Option<(&'static QuestDef, Option<(usize, u32)>)> {
        if self.depths_phase != QuestPhase::ReadyToTurnIn {
            return None;
        }
        let q = depths_quest();
        let reward = q.reward;
        let leveled = skills
            .and_then(|s| s.gain(reward.skill_index, reward.skill_xp))
            .map(|lvl| (reward.skill_index, lvl));
        if let Some(m) = materials {
            if reward.bandages > 0 {
                add_capped(&mut m.bandages, reward.bandages);
            }
            if reward.ore > 0 {
                add_capped(&mut m.ore, reward.ore);
            }
            if reward.scrap > 0 {
                add_capped(&mut m.scrap, reward.scrap);
            }
        }
        self.depths_phase = QuestPhase::AllCompleted;
        self.depths_progress = q.target;
        Some((q, leveled))
    }

    pub fn depths_to_save(&self) -> (Option<u8>, Option<u32>, Option<u32>, Option<u32>) {
        let phase = match self.depths_phase {
            QuestPhase::Available => 0,
            QuestPhase::Active => 1,
            QuestPhase::ReadyToTurnIn => 2,
            QuestPhase::AllCompleted => 3,
        };
        (
            Some(phase),
            Some(self.depths_progress),
            Some(self.depths_baseline_tends),
            Some(self.depths_baseline_wards),
        )
    }

    pub fn restore_depths(
        &mut self,
        phase: Option<u8>,
        progress: Option<u32>,
        tends_at_accept: Option<u32>,
        wards_at_accept: Option<u32>,
    ) {
        self.depths_phase = match phase {
            Some(1) => QuestPhase::Active,
            Some(2) => QuestPhase::ReadyToTurnIn,
            Some(3) => QuestPhase::AllCompleted,
            _ => QuestPhase::Available,
        };
        let target = depths_quest().target;
        self.depths_progress = progress.unwrap_or(0).min(target);
        self.depths_carried = if matches!(self.depths_phase, QuestPhase::Active | QuestPhase::ReadyToTurnIn) {
            self.depths_progress
        } else {
            0
        };
        self.depths_baseline_tends = tends_at_accept.unwrap_or(0);
        self.depths_baseline_wards = wards_at_accept.unwrap_or(0);
        self.depths_watermarks_pending = matches!(
            self.depths_phase,
            QuestPhase::Active | QuestPhase::ReadyToTurnIn
        );
    }
}

/// Core RETURN 7882525173: the quest accept and complete toasts. The clean-yard
/// HUD hides the Pulse on Classic and Minimal unless the line is registered.
pub const QUEST_ACCEPTED_PREFIX: &str = "Quest accepted: ";
pub const QUEST_COMPLETE_PREFIX: &str = "Quest complete: ";

pub fn pulse_line_is_quest(line: &str) -> bool {
    line.starts_with(QUEST_ACCEPTED_PREFIX) || line.starts_with(QUEST_COMPLETE_PREFIX)
}

pub fn quest_accepted_line(title: &str) -> String {
    format!("{QUEST_ACCEPTED_PREFIX}{title}")
}

pub fn quest_complete_line(title: &str) -> String {
    format!("{QUEST_COMPLETE_PREFIX}{title}")
}

/// Pure E-ownership check for the quest-giver NPC.
pub fn giver_gets_e(dist: f32, owned_elsewhere: bool) -> bool {
    dist <= QUEST_TALK_REACH && !owned_elsewhere
}

/// Pure check: vivid regal colour (not brown/beige/olive/green).
pub fn is_vivid_regal(rgb: [f32; 3]) -> bool {
    let [r, g, b] = rgb;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let green_dominant = g > r + 0.08 && g > b + 0.08;
    let muddy_brown = r > g && g > b && (r - b) < 0.35 && max < 0.65 && min > 0.12;
    !green_dominant && !muddy_brown && max >= 0.25
}

// ---- ECS Components ----

/// Marker on the spawned Sanctuary quest-giver NPC root.
#[derive(Component, Debug)]
pub struct QuestGiver;

/// QUEST-HEARTWOOD-1: the Frame Steward root in Heartwood.
#[derive(Component, Debug)]
pub struct HeartwoodQuestGiver;

/// QUEST-DEPTHS-1: the Dominion Commander root in Depths.
#[derive(Component, Debug)]
pub struct DepthsQuestGiver;

#[derive(Component, Debug)]
struct DepthsQuestMarkerRoot {
    base_y: f32,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum DepthsQuestMarkerPart {
    Exclaim,
    Question,
    Dot,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum GiverDress {
    Sanctuary,
    Heartwood,
    Depths,
}

#[derive(Component, Debug)]
struct HeartwoodQuestMarkerRoot {
    base_y: f32,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum HeartwoodQuestMarkerPart {
    Exclaim,
    Question,
    Dot,
}

/// Marker on the floating overhead marker root (bobs gently above the NPC).
#[derive(Component, Debug)]
struct QuestMarkerRoot {
    base_y: f32,
}

/// Sub-part of the overhead ! / ? quest marker.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum QuestMarkerPart {
    Exclaim,
    Question,
    Dot,
}

/// Cached handles for switching the overhead marker between radiant gold and cool silver.
#[derive(Resource, Debug, Clone)]
struct QuestMarkerMats {
    gold: Handle<StandardMaterial>,
    silver: Handle<StandardMaterial>,
}

// ---- Dialogue Modal UI Components ----

#[derive(Component, Debug)]
pub struct QuestDialogueRoot;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum QuestDialogueField {
    Banner,
    Title,
    Speaker,
    Lore,
    Objective,
    Reward,
    PrimaryLabel,
}

#[derive(Component, Debug)]
pub(crate) struct QuestDialoguePrimaryBtn;

#[derive(Component, Debug)]
pub(crate) struct QuestDialogueCloseBtn;

/// NPC-DIALOGUE-PORTRAIT-1: button requests from the regal NPC Dialogue & Portrait
/// panel. This card's driver still owns accept / complete / continue / Esc (and
/// the E-ownership hold), so the portrait panel only forwards its button presses
/// here. While this resource exists the legacy text card stays hidden and the
/// portrait panel presents the same dialogue.
#[derive(Resource, Debug, Default)]
pub struct PortraitDialogueBridge {
    pub primary_request: bool,
    pub close_request: bool,
    /// r2: true only once `NpcDialoguePortraitPlugin` is registered. The legacy
    /// text card is suppressed only while the portrait plugin presents.
    pub presenting: bool,
}

pub struct StartingQuestsPlugin;

impl Plugin for StartingQuestsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<StartingQuestState>()
            .init_resource::<PortraitDialogueBridge>()
            .add_systems(Startup, spawn_quest_dialogue_ui)
            .add_systems(
                Update,
                (
                    sync_peoples_and_giver,
                    sync_heartwood_giver,
                    sync_depths_giver,
                    sync_quest_progress,
                    interact_quest_giver,
                    drive_quest_dialogue,
                    animate_quest_marker,
                    animate_heartwood_quest_marker,
                    animate_depths_quest_marker,
                )
                    .chain()
                    // Core RETURN 7882525173 ordering check: run after tend_hunt, which
                    // rewrites hunt_claims_e every frame, and before the harvest handler
                    // reads it, the same order Ore Vein and Forge use.
                    .after(crate::hunt_skin::tend_hunt)
                    .before(crate::first_harvest_epiphany::handle_interact_harvest),
            );
    }
}

fn mat_lit(
    mats: &mut Assets<StandardMaterial>,
    rgb: [f32; 3],
    metallic: f32,
    roughness: f32,
) -> Handle<StandardMaterial> {
    mats.add(StandardMaterial {
        base_color: Color::srgb(rgb[0], rgb[1], rgb[2]),
        metallic,
        perceptual_roughness: roughness,
        ..default()
    })
}

fn mat_unlit(mats: &mut Assets<StandardMaterial>, rgb: [f32; 3]) -> Handle<StandardMaterial> {
    mats.add(StandardMaterial {
        base_color: Color::srgb(rgb[0], rgb[1], rgb[2]),
        emissive: LinearRgba::rgb(rgb[0] * 1.4, rgb[1] * 1.4, rgb[2] * 1.4),
        unlit: true,
        ..default()
    })
}

fn sync_peoples_and_giver(
    mut cmd: Commands,
    mut state: ResMut<StartingQuestState>,
    lineage: Option<Res<PlayerLineage>>,
    travel: Option<Res<HexTravelState>>,
    mut meshes: Option<ResMut<Assets<Mesh>>>,
    mut mats: Option<ResMut<Assets<StandardMaterial>>>,
    existing: Query<(Entity, &WorldMark), With<QuestGiver>>,
) {
    if let Some(l) = lineage {
        state.peoples = PeoplesId::from_lineage(l.current);
    }
    let place = travel.map_or(PlaceId::Sanctuary, |t| t.current);
    let want_here = place == PlaceId::Sanctuary;

    if !want_here {
        for (e, _) in &existing {
            cmd.entity(e).despawn();
        }
        if place != PlaceId::Heartwood && place != PlaceId::Depths && place != PlaceId::TheWell && place != PlaceId::Taun && place != PlaceId::BroodSpire && place != PlaceId::StalactiteCity {
            state.dialogue_open = false;
        }
        return;
    }

    if existing.iter().next().is_some() {
        return;
    }

    let zone = state.sanctuary_zone();
    let [gx, gz] = QUEST_GIVER_SPOT;
    let gy = crate::terrain::terrace_height(gx, gz);

    let root = cmd
        .spawn((
            Name::new("QuestGiver"),
            QuestGiver,
            Transform::from_xyz(gx, gy, gz),
            Visibility::Visible,
            WorldMark {
                place: PlaceId::Sanctuary,
                age: DROP_GROW,
                name: zone.giver_name,
                verb: MarkVerb::Talk,
                lift: QUEST_MARK_LIFT,
                claimed: false,
            },
        ))
        .id();

    let (Some(meshes), Some(mats)) = (meshes.as_deref_mut(), mats.as_deref_mut()) else {
        return;
    };
    dress_quest_giver(&mut cmd, root, meshes, mats, GiverDress::Sanctuary);
}

fn dress_quest_giver(
    cmd: &mut Commands,
    root: Entity,
    meshes: &mut Assets<Mesh>,
    mats: &mut Assets<StandardMaterial>,
    dress: GiverDress,
) {
    let heartwood = dress == GiverDress::Heartwood;
    let depths = dress == GiverDress::Depths;

    let m_pedestal = mat_lit(mats, PEDESTAL_INDIGO, 0.2, 0.7);
    let m_cobalt = mat_lit(mats, MARSHAL_COBALT, 0.30, 0.48);
    let m_purple = mat_lit(mats, MARSHAL_PURPLE, 0.16, 0.60);
    let m_gold = mat_lit(mats, MARSHAL_GOLD, 0.82, 0.24);
    let m_champagne = mat_lit(mats, MARSHAL_CHAMPAGNE, 0.10, 0.52);
    let m_steel = mat_lit(mats, MARSHAL_STEEL, 0.86, 0.24);
    let m_ruby = mats.add(StandardMaterial {
        base_color: Color::srgb(MARSHAL_RUBY[0], MARSHAL_RUBY[1], MARSHAL_RUBY[2]),
        emissive: LinearRgba::new(MARSHAL_RUBY[0] * 1.1, MARSHAL_RUBY[1] * 1.1, MARSHAL_RUBY[2] * 1.1, 1.0),
        metallic: 0.40,
        perceptual_roughness: 0.20,
        ..default()
    });
    let marker_gold = mat_unlit(mats, MARKER_GOLD);
    let marker_silver = mat_unlit(mats, MARKER_SILVER);
    cmd.insert_resource(QuestMarkerMats {
        gold: marker_gold.clone(),
        silver: marker_silver,
    });

    let pedestal = meshes.add(crate::prop_shapes::octagonal_plinth_mesh(0.72, 0.06, 0.02));
    let rim = meshes.add(crate::prop_shapes::octagonal_ring_mesh(0.68, 0.80, 0.04));
    let dais_kit = crate::world_props::VanceDaisKit::build(meshes, mats);
    let boot = meshes.add(crate::character_shapes::marshal_boot_mesh(0.44));
    let coat_skirt = meshes.add(crate::character_shapes::marshal_coat_skirt_mesh(0.62));
    let coat_hem = meshes.add(crate::prop_shapes::octagonal_ring_mesh(0.30, 0.37, 0.05));
    let cuirass = meshes.add(crate::character_shapes::marshal_cuirass_mesh(0.62));
    let belt = meshes.add(crate::character_shapes::marshal_belt_mesh(0.25, 0.19, 0.11));
    let buckle = meshes.add(crate::prop_shapes::faceted_gem_mesh(0.065, 0.11));
    let pauldron_left = meshes.add(crate::character_shapes::marshal_pauldron_mesh(-1.0));
    let pauldron_right = meshes.add(crate::character_shapes::marshal_pauldron_mesh(1.0));
    let arm = meshes.add(crate::character_shapes::marshal_arm_mesh(0.52));
    let cape = meshes.add(crate::character_shapes::marshal_cape_mesh(0.56, 1.08));
    let head = meshes.add(crate::character_shapes::marshal_head_mesh());
    let helm = meshes.add(crate::character_shapes::marshal_helm_mesh());
    let brow = meshes.add(crate::character_shapes::marshal_brow_ridge_mesh());
    let staff = meshes.add(crate::character_shapes::marshal_staff_mesh(1.88));
    let staff_gem = meshes.add(crate::prop_shapes::faceted_gem_mesh(0.11, 0.26));

    let exclaim_bar = meshes.add(crate::character_shapes::quest_exclaim_mesh());
    let question_hook = meshes.add(crate::character_shapes::quest_question_mesh());
    let dot_mesh = meshes.add(crate::prop_shapes::faceted_gem_mesh(0.095, 0.18));

    cmd.entity(root).with_children(|p| {
        crate::world_props::spawn_vance_dais(p, &dais_kit);
        p.spawn((
            Name::new("QuestGiverRim"),
            Mesh3d(rim),
            MeshMaterial3d(m_gold.clone()),
            Transform::from_xyz(0.0, 0.045, 0.0),
        ));
        p.spawn((
            Name::new("QuestGiverPedestal"),
            Mesh3d(pedestal),
            MeshMaterial3d(m_pedestal),
            Transform::from_xyz(0.0, 0.045, 0.0),
        ));
        // Armored Marshal greaves grounded squarely on top of the central pedestal (y = 0.105).
        for side in [-1.0_f32, 1.0] {
            p.spawn((
                Name::new("QuestGiverBoot"),
                Mesh3d(boot.clone()),
                MeshMaterial3d(m_steel.clone()),
                Transform::from_xyz(side * 0.14, 0.105, 0.0),
            ));
        }
        // Flared Sanctuary Marshal greatcoat skirt + gold hem trim.
        p.spawn((
            Name::new("QuestGiverRobe"),
            Mesh3d(coat_skirt),
            MeshMaterial3d(m_cobalt.clone()),
            Transform::from_xyz(0.0, 0.26, 0.0),
        ));
        p.spawn((
            Name::new("QuestGiverCoatHem"),
            Mesh3d(coat_hem),
            MeshMaterial3d(m_gold.clone()),
            Transform::from_xyz(0.0, 0.26, 0.0),
        ));
        // Heroic V-tapered Marshal cuirass & belted waist with ruby heraldic buckle.
        p.spawn((
            Name::new("QuestGiverTorso"),
            Mesh3d(cuirass),
            MeshMaterial3d(m_cobalt.clone()),
            Transform::from_xyz(0.0, 0.84, 0.0),
        ));
        p.spawn((
            Name::new("QuestGiverBelt"),
            Mesh3d(belt),
            MeshMaterial3d(m_gold.clone()),
            Transform::from_xyz(0.0, 0.82, 0.0),
        ));
        p.spawn((
            Name::new("QuestGiverBeltBuckle"),
            Mesh3d(buckle),
            MeshMaterial3d(m_ruby.clone()),
            Transform::from_xyz(0.0, 0.875, 0.19),
        ));
        // Sculpted winged gold pauldrons and armored arms/gauntlets.
        for side in [-1.0_f32, 1.0] {
            p.spawn((
                Name::new("QuestGiverPauldron"),
                Mesh3d(if side < 0.0 { pauldron_left.clone() } else { pauldron_right.clone() }),
                MeshMaterial3d(m_gold.clone()),
                // Positive unit scale on both shoulders: the left mesh is mirrored with outward winding.
                Transform::from_xyz(side * 0.34, 1.35, 0.0),
            ));
        }
        p.spawn((
            Name::new("QuestGiverArmLeft"),
            Mesh3d(arm.clone()),
            MeshMaterial3d(m_steel.clone()),
            Transform::from_xyz(-0.34, 1.29, 0.02)
                .with_rotation(Quat::from_rotation_z(-0.18) * Quat::from_rotation_x(0.10)),
        ));
        p.spawn((
            Name::new("QuestGiverArmRight"),
            Mesh3d(arm),
            MeshMaterial3d(m_steel.clone()),
            Transform::from_xyz(0.34, 1.29, 0.05)
                .with_rotation(Quat::from_rotation_z(0.24) * Quat::from_rotation_x(-0.34)),
        ));
        // Billowing royal-purple Marshal cloak draped cleanly behind the shoulders.
        p.spawn((
            Name::new("QuestGiverCape"),
            Mesh3d(cape),
            MeshMaterial3d(m_purple.clone()),
            Transform::from_xyz(0.0, 1.39, -0.17),
        ));
        // Sculpted Marshal head, visored helm with a flat crown, and a low gold brow ridge.
        p.spawn((
            Name::new("QuestGiverHead"),
            Mesh3d(head),
            MeshMaterial3d(m_champagne),
            Transform::from_xyz(0.0, 1.44, 0.0),
        ));
        p.spawn((
            Name::new("QuestGiverHelm"),
            Mesh3d(helm),
            MeshMaterial3d(m_cobalt),
            Transform::from_xyz(0.0, 1.56, 0.0),
        ));
        p.spawn((
            Name::new("QuestGiverCrest"),
            Mesh3d(brow),
            MeshMaterial3d(m_gold.clone()),
            Transform::from_xyz(0.0, 1.665, 0.15),
        ));
        // Sanctuary Marshal Standard-Staff planted cleanly on the right of the dais.
        p.spawn((
            Name::new("QuestGiverStaff"),
            Mesh3d(staff),
            MeshMaterial3d(m_steel),
            Transform::from_xyz(0.46, 0.105, 0.16),
        ));
        p.spawn((
            Name::new("QuestGiverStaffFinial"),
            Mesh3d(staff_gem),
            MeshMaterial3d(m_ruby),
            Transform::from_xyz(0.46, 2.02, 0.16),
        ));

        let mut marker = p.spawn((
            Name::new("QuestGiverMarkerRoot"),
            Transform::from_xyz(0.0, 2.24, 0.0),
            Visibility::Visible,
        ));
        if depths {
            marker.insert(DepthsQuestMarkerRoot { base_y: 2.24 });
        } else if heartwood {
            marker.insert(HeartwoodQuestMarkerRoot { base_y: 2.24 });
        } else {
            marker.insert(QuestMarkerRoot { base_y: 2.24 });
        }
        marker.with_children(|m| {
            let mut exclaim = m.spawn((
                Name::new("QuestGiverExclaimBar"),
                Mesh3d(exclaim_bar),
                MeshMaterial3d(marker_gold.clone()),
                Transform::from_xyz(0.0, 0.0, 0.0),
                Visibility::Visible,
            ));
            if depths { exclaim.insert(DepthsQuestMarkerPart::Exclaim); } else if heartwood { exclaim.insert(HeartwoodQuestMarkerPart::Exclaim); } else { exclaim.insert(QuestMarkerPart::Exclaim); }
            let mut question = m.spawn((
                Name::new("QuestGiverQuestionHook"),
                Mesh3d(question_hook),
                MeshMaterial3d(marker_gold.clone()),
                Transform::from_xyz(0.0, 0.0, 0.0),
                Visibility::Hidden,
            ));
            if depths { question.insert(DepthsQuestMarkerPart::Question); } else if heartwood { question.insert(HeartwoodQuestMarkerPart::Question); } else { question.insert(QuestMarkerPart::Question); }
            let mut dot = m.spawn((
                Name::new("QuestGiverMarkerDot"),
                Mesh3d(dot_mesh),
                MeshMaterial3d(marker_gold),
                Transform::from_xyz(0.0, 0.0, 0.0),
                Visibility::Visible,
            ));
            if depths { dot.insert(DepthsQuestMarkerPart::Dot); } else if heartwood { dot.insert(HeartwoodQuestMarkerPart::Dot); } else { dot.insert(QuestMarkerPart::Dot); }
        });
    });
}


fn sync_heartwood_giver(
    mut cmd: Commands,
    travel: Option<Res<HexTravelState>>,
    mut meshes: Option<ResMut<Assets<Mesh>>>,
    mut mats: Option<ResMut<Assets<StandardMaterial>>>,
    existing: Query<Entity, With<HeartwoodQuestGiver>>,
    mut state: ResMut<StartingQuestState>,
) {
    let place = travel.map_or(PlaceId::Sanctuary, |t| t.current);
    if place != PlaceId::Heartwood {
        for e in &existing {
            cmd.entity(e).despawn();
        }
        if state.heartwood_dialogue {
            state.dialogue_open = false;
            state.heartwood_dialogue = false;
        }
        return;
    }
    if existing.iter().next().is_some() {
        return;
    }
    let zone = heartwood_zone();
    let [gx, gz] = HEARTWOOD_QUEST_GIVER_SPOT;
    let gy = crate::terrain::terrace_height(gx, gz);
    let root = cmd
        .spawn((
            Name::new("QuestGiverHeartwood"),
            HeartwoodQuestGiver,
            Transform::from_xyz(gx, gy, gz),
            Visibility::Visible,
            WorldMark {
                place: PlaceId::Heartwood,
                age: DROP_GROW,
                name: zone.giver_name,
                verb: MarkVerb::Talk,
                lift: QUEST_MARK_LIFT,
                claimed: false,
            },
        ))
        .id();
    let (Some(meshes), Some(mats)) = (meshes.as_deref_mut(), mats.as_deref_mut()) else {
        return;
    };
    dress_quest_giver(&mut cmd, root, meshes, mats, GiverDress::Heartwood);
}

fn sync_depths_giver(
    mut cmd: Commands,
    travel: Option<Res<HexTravelState>>,
    mut meshes: Option<ResMut<Assets<Mesh>>>,
    mut mats: Option<ResMut<Assets<StandardMaterial>>>,
    existing: Query<Entity, With<DepthsQuestGiver>>,
    mut state: ResMut<StartingQuestState>,
) {
    let place = travel.map_or(PlaceId::Sanctuary, |t| t.current);
    if place != PlaceId::Depths {
        for e in &existing {
            cmd.entity(e).despawn();
        }
        if state.depths_dialogue {
            state.dialogue_open = false;
            state.depths_dialogue = false;
        }
        return;
    }
    if existing.iter().next().is_some() {
        return;
    }
    let zone = depths_zone();
    let [gx, gz] = DEPTHS_QUEST_GIVER_SPOT;
    let gy = crate::terrain::terrace_height(gx, gz);
    let root = cmd
        .spawn((
            Name::new("QuestGiverDepths"),
            DepthsQuestGiver,
            Transform::from_xyz(gx, gy, gz),
            Visibility::Visible,
            WorldMark {
                place: PlaceId::Depths,
                age: DROP_GROW,
                name: zone.giver_name,
                verb: MarkVerb::Talk,
                lift: QUEST_MARK_LIFT,
                claimed: false,
            },
        ))
        .id();
    let (Some(meshes), Some(mats)) = (meshes.as_deref_mut(), mats.as_deref_mut()) else {
        return;
    };
    dress_quest_giver(&mut cmd, root, meshes, mats, GiverDress::Depths);
}

#[derive(SystemParam)]
struct ProgressSources<'w> {
    pool: Option<Res<'w, crate::harvest_feel::SoftRbePool>>,
    materials: Option<Res<'w, Materials>>,
    crafted: Option<Res<'w, CraftedGear>>,
    skills: Option<Res<'w, SkillXp>>,
    combat: Option<Res<'w, CombatState>>,
    droid: Option<Res<'w, DroidState>>,
}

fn sync_quest_progress(
    mut state: ResMut<StartingQuestState>,
    src: ProgressSources,
    travel: Option<Res<HexTravelState>>,
    wards: Option<Res<crate::heartwood_wards::WardSession>>,
    depths_peace: Option<Res<crate::depths_landing::DepthsPeaceTend>>,
    depths_veins: Option<Res<crate::depths_landing::DepthsVeins>>,
) {
    // r3: Quest 1 counts hold-E tends only (pool.tends); harvests_completed also counts tap-E takes.
    let tends = src.pool.as_deref().map_or(0, |p| p.tends);
    let in_heartwood = travel.as_deref().is_some_and(|t| t.current == PlaceId::Heartwood);
    let ward_tends = wards.as_deref().map_or(0, |w| w.dress.tends);
    state.sync_heartwood_progress(in_heartwood, tends, ward_tends);
    let in_depths = travel.as_deref().is_some_and(|t| t.current == PlaceId::Depths);
    // Hands RETURN 8108608721: pool.tends and ward dress cannot rise in Depths.
    // Iron Muster reads the live Depths actions instead.
    let peace_tends = depths_peace.as_deref().map_or(0, |p| p.tends);
    let vein_stage = depths_veins.as_deref().map_or(0, |v| v.stage() as u32);
    state.sync_depths_progress(in_depths, peace_tends, vein_stage);
    state.sync_progress(
        tends,
        src.materials.as_deref(),
        src.crafted.as_deref(),
        src.skills.as_deref(),
        src.combat.as_deref(),
        src.droid.as_deref(),
    );
}

#[derive(SystemParam)]
struct InteractCtx<'w> {
    door: Option<Res<'w, LaunchDoor>>,
    presence: Option<Res<'w, SoftPresence>>,
    input: Option<Res<'w, PlayerInput>>,
    nearby: Option<Res<'w, NearbyMercyNode>>,
    epi: Option<ResMut<'w, FirstHarvestEpiphany>>,
}

type HeartwoodGiverMarks<'w, 's> = Query<'w, 's, (&'static mut WorldMark, &'static Transform), (With<HeartwoodQuestGiver>, Without<QuestGiver>)>;
type DepthsGiverMarks<'w, 's> = Query<'w, 's, (&'static mut WorldMark, &'static Transform), (With<DepthsQuestGiver>, Without<QuestGiver>, Without<HeartwoodQuestGiver>)>;

fn interact_quest_giver(
    mut state: ResMut<StartingQuestState>,
    mut ctx: InteractCtx,
    mut givers: Query<(&mut WorldMark, &Transform), With<QuestGiver>>,
    mut heartwood_givers: HeartwoodGiverMarks,
    mut depths_givers: DepthsGiverMarks,
) {
    let in_yard = ctx.door.as_deref().copied().unwrap_or(LaunchDoor::InYard) == LaunchDoor::InYard;
    if !in_yard {
        state.dialogue_open = false;
        return;
    }

    let here = ctx.presence.as_deref().map(|p| p.position.xz());
    let owned = ctx.nearby.as_deref().is_some_and(|n| n.in_range)
        || ctx
            .epi
            .as_deref()
            .is_some_and(|e| e.use_owned_elsewhere() || e.find_claims_e || e.hunt_claims_e);
    // Depths marks the whole hex as a Peace landing (depths_near), so Use is
    // never a Take there. That hex-wide flag must not keep E from the Dominion
    // Commander. A glow or any other door still owns E.
    let depths_owned = ctx.nearby.as_deref().is_some_and(|n| n.in_range)
        || ctx.epi.as_deref().is_some_and(|e| {
            e.use_owned_elsewhere_except_depths_hex() || e.find_claims_e || e.hunt_claims_e
        });
    let pressed = ctx.input.as_deref().is_some_and(|i| i.interact);
    let held = ctx.input.as_deref().is_some_and(|i| i.interact_held || i.interact);

    // The open dialogue owns E, and keeps it until E is released after the
    // dialogue closes, so the accept/complete press and its release never
    // reach the harvest handler (which would write "Step closer to ..." over
    // the quest toast, or tend a glow in reach).
    if state.dialogue_open {
        state.hold_e_until_release = true;
    } else if !held {
        state.hold_e_until_release = false;
    }
    if state.dialogue_open || state.hold_e_until_release {
        if let Some(epi) = ctx.epi.as_deref_mut() {
            epi.hunt_claims_e = true;
        }
        for (mut mark, _) in &mut givers {
            if mark.claimed {
                mark.claimed = false;
            }
        }
        for (mut mark, _) in &mut heartwood_givers {
            if mark.claimed {
                mark.claimed = false;
            }
        }
        for (mut mark, _) in &mut depths_givers {
            if mark.claimed {
                mark.claimed = false;
            }
        }
        return;
    }

    let mut claimed_any = false;
    for (mut mark, tf) in &mut givers {
        let dist = here.map_or(f32::MAX, |p| tf.translation.xz().distance(p));
        let claimed = giver_gets_e(dist, owned) && !state.dialogue_open;
        if mark.claimed != claimed {
            mark.claimed = claimed;
        }
        if claimed {
            claimed_any = true;
            if pressed {
                state.dialogue_open = true;
                state.heartwood_dialogue = false;
                state.depths_dialogue = false;
            }
        }
    }
    for (mut mark, tf) in &mut heartwood_givers {
        let dist = here.map_or(f32::MAX, |p| tf.translation.xz().distance(p));
        let claimed = giver_gets_e(dist, owned) && !state.dialogue_open;
        if mark.claimed != claimed {
            mark.claimed = claimed;
        }
        if claimed {
            claimed_any = true;
            if pressed {
                state.dialogue_open = true;
                state.heartwood_dialogue = true;
                state.depths_dialogue = false;
            }
        }
    }
    for (mut mark, tf) in &mut depths_givers {
        let dist = here.map_or(f32::MAX, |p| tf.translation.xz().distance(p));
        let claimed = giver_gets_e(dist, depths_owned) && !state.dialogue_open;
        if mark.claimed != claimed {
            mark.claimed = claimed;
        }
        if claimed {
            claimed_any = true;
            if pressed {
                state.dialogue_open = true;
                state.depths_dialogue = true;
                state.heartwood_dialogue = false;
            }
        }
    }

    if claimed_any {
        if let Some(epi) = ctx.epi.as_deref_mut() {
            epi.hunt_claims_e = true;
        }
    }
}

#[derive(SystemParam)]
pub(crate) struct RewardTargets<'w> {
    pub(crate) materials: Option<ResMut<'w, Materials>>,
    pub(crate) crafted: Option<ResMut<'w, CraftedGear>>,
    /// UNBOUND-QUEST-1: held named finds and plus drops, to read the Inventory gear slots on turn-in.
    pub(crate) finds: Option<Res<'w, crate::loot_drops::FoundFinds>>,
    pub(crate) plus: Option<Res<'w, crate::loot_plus::LootPlusState>>,
    pub(crate) skills: Option<ResMut<'w, SkillXp>>,
    pub(crate) epi: Option<ResMut<'w, FirstHarvestEpiphany>>,
    pool: Option<Res<'w, crate::harvest_feel::SoftRbePool>>,
    combat: Option<Res<'w, CombatState>>,
    droid: Option<Res<'w, DroidState>>,
    pub(crate) time: Option<Res<'w, Time>>,
    pub(crate) assets: Option<Res<'w, AssetServer>>,
    pub(crate) mute: Option<Res<'w, MasterMuteGain>>,
}

#[derive(SystemParam)]
pub(crate) struct DialogueUi<'w, 's> {
    pub(crate) roots: Query<'w, 's, &'static mut Visibility, With<QuestDialogueRoot>>,
    pub(crate) fields: Query<'w, 's, (&'static QuestDialogueField, &'static mut Text)>,
    pub(crate) primary_clicks: Query<'w, 's, (), (Added<Pressed>, With<QuestDialoguePrimaryBtn>)>,
    pub(crate) close_clicks: Query<'w, 's, (), (Added<Pressed>, With<QuestDialogueCloseBtn>)>,
}

fn spawn_quest_dialogue_ui(mut cmd: Commands) {
    cmd.spawn((
        (
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(110.0),
                left: Val::Percent(50.0),
                margin: UiRect::left(Val::Px(-DIALOGUE_WIDTH_PX * 0.5)),
                width: Val::Px(DIALOGUE_WIDTH_PX),
                max_width: Val::Percent(92.0),
                padding: UiRect::all(Val::Px(ui_kit::SPACE_2XL)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(ui_kit::SPACE_M),
                border: UiRect::all(Val::Px(ui_kit::BORDER_PLATE)),
                ..default()
            },
            ui_kit::plate(),
            crate::ui_frame::plate_frame(),
            Visibility::Hidden,
        ),
        GlobalZIndex(LIVED_UI_Z_LEDGER),
        QuestDialogueRoot,
        LivedUiPlate,
    ))
    .with_children(|p| {
        p.spawn((
            Text::new("Coalition Reach · Sanctuary Prime"),
            ui_kit::font(ui_kit::TYPE_HINT),
            TextColor(ui_kit::TITLE_TEXT_SECONDARY),
            QuestDialogueField::Banner,
        ));
        p.spawn((
            Text::new("Sanctuary Muster"),
            ui_kit::font(ui_kit::TYPE_CUE),
            TextColor(ui_kit::TITLE_BORDER),
            QuestDialogueField::Title,
        ));
        p.spawn((
            Text::new("Warden Vance · Sanctuary Marshal"),
            ui_kit::font(ui_kit::TYPE_CAPTION),
            TextColor(ui_kit::TITLE_TEXT_SECONDARY),
            QuestDialogueField::Speaker,
        ));
        p.spawn((
            Text::new(""),
            ui_kit::font(ui_kit::TYPE_READ),
            TextColor(ui_kit::TITLE_TEXT_PRIMARY),
            QuestDialogueField::Lore,
        ));

        p.spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(ui_kit::SPACE_M)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(ui_kit::SPACE_XS),
                border: UiRect::all(Val::Px(ui_kit::BORDER_HAIRLINE)),
                ..default()
            },
            BackgroundColor(ui_kit::TITLE_BTN_BG),
            BorderColor::all(ui_kit::TITLE_BORDER_MUTED),
        ))
        .with_children(|box_node| {
            box_node.spawn((
                Text::new("Objective: Activate courtyard beacons (0/3)"),
                ui_kit::font(ui_kit::TYPE_SMALL),
                TextColor(ui_kit::TITLE_TEXT_PRIMARY),
                QuestDialogueField::Objective,
            ));
            box_node.spawn((
                Text::new("Rewards: +30 Tending XP · 2 Bandages"),
                ui_kit::font(ui_kit::TYPE_SMALL),
                TextColor(ui_kit::TITLE_BORDER),
                QuestDialogueField::Reward,
            ));
        });

        p.spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            column_gap: Val::Px(ui_kit::SPACE_M),
            margin: UiRect::top(Val::Px(ui_kit::SPACE_XS)),
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Button,
                Node {
                    padding: UiRect::axes(Val::Px(ui_kit::SPACE_2XL), Val::Px(ui_kit::SPACE_M)),
                    border: UiRect::all(Val::Px(ui_kit::BORDER_PLATE)),
                    ..default()
                },
                BackgroundColor(ui_kit::TITLE_BTN_ACTIVE_BG),
                BorderColor::all(ui_kit::TITLE_BORDER),
                QuestDialoguePrimaryBtn,
            ))
            .with_children(|btn| {
                btn.spawn((
                    Text::new("[E] Accept Quest"),
                    ui_kit::font(ui_kit::TYPE_LABEL),
                    TextColor(ui_kit::TITLE_BTN_FG),
                    QuestDialogueField::PrimaryLabel,
                ));
            });

            row.spawn((
                Button,
                Node {
                    padding: UiRect::axes(Val::Px(ui_kit::SPACE_XL), Val::Px(ui_kit::SPACE_M)),
                    border: UiRect::all(Val::Px(ui_kit::BORDER_HAIRLINE)),
                    ..default()
                },
                BackgroundColor(ui_kit::TITLE_BTN_BG),
                BorderColor::all(ui_kit::TITLE_BORDER_MUTED),
                QuestDialogueCloseBtn,
            ))
            .with_children(|btn| {
                btn.spawn((
                    Text::new("[Esc] Close"),
                    ui_kit::font(ui_kit::TYPE_LABEL),
                    TextColor(ui_kit::TITLE_TEXT_SECONDARY),
                ));
            });
        });
    });
}

pub(crate) fn drive_quest_dialogue(
    mut cmd: Commands,
    mut state: ResMut<StartingQuestState>,
    mut keyboard: Option<ResMut<ButtonInput<KeyCode>>>,
    mut ui: DialogueUi,
    mut rewards: RewardTargets,
    mut just_opened: Local<bool>,
    mut bridge: Option<ResMut<PortraitDialogueBridge>>,
) {
    let open = state.dialogue_open;
    // r2: suppress the legacy card only while the portrait plugin presents the
    // dialogue. `close_dialogue_under_other_panels` closes the dialogue before
    // this driver runs whenever the portrait panel could not show it, so an
    // open dialogue here is always shown by the portrait panel.
    let portrait_presents = bridge.as_deref().is_some_and(|b| b.presenting);
    for mut vis in &mut ui.roots {
        vis.set_if_neq(if open && !portrait_presents {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
    if !open {
        *just_opened = false;
        // NPC-DIALOGUE-PORTRAIT-1: drop stale portrait button requests while closed.
        if let Some(b) = bridge.as_deref_mut() {
            b.primary_request = false;
            b.close_request = false;
        }
        return;
    }

    if state.heartwood_dialogue {
        drive_heartwood_dialogue(&mut cmd, &mut state, &mut keyboard, &mut ui, &mut rewards, &mut just_opened, &mut bridge);
        return;
    }
    if state.depths_dialogue {
        drive_depths_dialogue(&mut cmd, &mut state, &mut keyboard, &mut ui, &mut rewards, &mut just_opened, &mut bridge);
        return;
    }
    if state.unbound_dialogue {
        crate::quest_unbound::drive_unbound_dialogue(&mut cmd, &mut state, &mut keyboard, &mut ui, &mut rewards, &mut just_opened, &mut bridge);
        return;
    }
    if state.stalactite_dialogue {
        crate::quest_stalactite::drive_stalactite_dialogue(&mut cmd, &mut state, &mut keyboard, &mut ui, &mut rewards, &mut just_opened, &mut bridge);
        return;
    }
    if state.tbs_dialogue {
        crate::quest_tbs::drive_tbs_dialogue(&mut cmd, &mut state, &mut keyboard, &mut ui, &mut rewards, &mut just_opened, &mut bridge);
        return;
    }
    if state.taun_dialogue {
        crate::quest_taun::drive_taun_dialogue(&mut cmd, &mut state, &mut keyboard, &mut ui, &mut rewards, &mut just_opened, &mut bridge);
        return;
    }
    if state.well_dialogue {
        crate::quest_the_well::drive_well_dialogue(&mut cmd, &mut state, &mut keyboard, &mut ui, &mut rewards, &mut just_opened, &mut bridge);
        return;
    }
    let zone = state.sanctuary_zone();
    let (title, lore, objective, reward, btn_copy) = if let Some(q) = state.current_quest() {
        let lore_copy = if state.phase == QuestPhase::ReadyToTurnIn {
            q.turn_in_lore
        } else {
            q.lore
        };
        let btn = match state.phase {
            QuestPhase::Available => "[E] Accept Quest",
            QuestPhase::ReadyToTurnIn => "[E] Complete Quest",
            QuestPhase::Active | QuestPhase::AllCompleted => "[E] Continue",
        };
        (
            q.title.to_string(),
            lore_copy.to_string(),
            format!(
                "Objective: {} ({}/{})",
                q.objective_label,
                state.progress.min(q.target),
                q.target
            ),
            format!("Rewards: {}", q.reward.summary),
            btn.to_string(),
        )
    } else {
        (
            "Sanctuary Prime Secured".to_string(),
            "You have completed the Sanctuary Prime opening chain. The courtyard beacons are active, the Forge burns, and the Reach road is open ahead of you.".to_string(),
            "Objective: Explore Coalition Reach & Heartwood".to_string(),
            "All 3 Sanctuary opening quests completed".to_string(),
            "[E] Continue".to_string(),
        )
    };
    let speaker = format!("{} · {}", zone.giver_name, zone.giver_title);
    for (field, mut t) in &mut ui.fields {
        match field {
            QuestDialogueField::Banner => t.0 = zone.homeland_banner.to_string(),
            QuestDialogueField::Title => t.0 = title.clone(),
            QuestDialogueField::Speaker => t.0 = speaker.clone(),
            QuestDialogueField::Lore => t.0 = lore.clone(),
            QuestDialogueField::Objective => t.0 = objective.clone(),
            QuestDialogueField::Reward => t.0 = reward.clone(),
            QuestDialogueField::PrimaryLabel => t.0 = btn_copy.clone(),
        }
    }

    if !*just_opened {
        *just_opened = true;
        return;
    }

    let esc_pressed = keyboard
        .as_deref()
        .is_some_and(|k| k.just_pressed(KeyCode::Escape));
    let portrait_close = bridge
        .as_deref_mut()
        .is_some_and(|b| std::mem::take(&mut b.close_request));
    let close_clicked = !ui.close_clicks.is_empty() || portrait_close;
    if esc_pressed || close_clicked {
        if esc_pressed {
            if let Some(k) = keyboard.as_deref_mut() {
                k.clear_just_pressed(KeyCode::Escape);
            }
        }
        state.dialogue_open = false;
        *just_opened = false;
        return;
    }

    let e_pressed = keyboard
        .as_deref()
        .is_some_and(|k| k.just_pressed(KeyCode::KeyE) || k.just_pressed(KeyCode::Enter));
    let portrait_primary = bridge
        .as_deref_mut()
        .is_some_and(|b| std::mem::take(&mut b.primary_request));
    let primary_clicked = !ui.primary_clicks.is_empty() || portrait_primary;
    if !e_pressed && !primary_clicked {
        return;
    }
    // Core HOLD 7886434949: consume the Enter press the dialogue acted on, so a later system in the
    // same Update frame (the Worker Droids craft panel) can never act on the same press.
    if let Some(k) = keyboard.as_deref_mut() {
        k.clear_just_pressed(KeyCode::Enter);
    }

    let now = rewards.time.as_deref().map_or(0.0, |t| t.elapsed_secs_f64());
    match state.phase {
        QuestPhase::Available => {
            let tends_now = rewards.pool.as_deref().map_or(0, |p| p.tends);
            if let Some(q) = state.accept_current(
                tends_now,
                rewards.materials.as_deref(),
                rewards.crafted.as_deref(),
                rewards.skills.as_deref(),
                rewards.combat.as_deref(),
                rewards.droid.as_deref(),
            ) {
                if let Some(epi) = rewards.epi.as_mut() {
                    set_pulse(epi, quest_accepted_line(q.title), now + QUEST_PULSE_SECS);
                }
                play_find(&mut cmd, rewards.assets.as_deref(), rewards.mute.as_deref());
            }
            state.dialogue_open = false;
            *just_opened = false;
        }
        QuestPhase::ReadyToTurnIn => {
            if let Some((q, leveled)) = state.complete_current(
                rewards.materials.as_deref_mut(),
                rewards.crafted.as_deref_mut(),
                rewards.skills.as_deref_mut(),
            ) {
                if let Some(epi) = rewards.epi.as_mut() {
                    set_pulse(epi, quest_complete_line(q.title), now + QUEST_PULSE_SECS);
                }
                play_find(&mut cmd, rewards.assets.as_deref(), rewards.mute.as_deref());
                if let Some((skill_idx, lvl)) = leveled {
                    push_level_up(&mut cmd, skill_idx, lvl);
                }
            }
            state.dialogue_open = false;
            *just_opened = false;
        }
        QuestPhase::Active | QuestPhase::AllCompleted => {
            state.dialogue_open = false;
            *just_opened = false;
        }
    }
}


fn drive_heartwood_dialogue(
    cmd: &mut Commands,
    state: &mut StartingQuestState,
    keyboard: &mut Option<ResMut<ButtonInput<KeyCode>>>,
    ui: &mut DialogueUi,
    rewards: &mut RewardTargets,
    just_opened: &mut bool,
    bridge: &mut Option<ResMut<PortraitDialogueBridge>>,
) {
    let zone = heartwood_zone();
    let q = heartwood_quest();
    let lore_copy = if state.heartwood_phase == QuestPhase::ReadyToTurnIn {
        q.turn_in_lore
    } else {
        q.lore
    };
    let btn = match state.heartwood_phase {
        QuestPhase::Available => "[E] Accept Quest",
        QuestPhase::ReadyToTurnIn => "[E] Complete Quest",
        QuestPhase::Active | QuestPhase::AllCompleted => "[E] Continue",
    };
    let title = q.title.to_string();
    let objective = format!(
        "Objective: {} ({}/{})",
        q.objective_label,
        state.heartwood_progress.min(q.target),
        q.target
    );
    let reward = format!("Rewards: {}", q.reward.summary);
    let speaker = format!("{} - {}", zone.giver_name, zone.giver_title);
    for (field, mut t) in &mut ui.fields {
        match field {
            QuestDialogueField::Banner => t.0 = zone.homeland_banner.to_string(),
            QuestDialogueField::Title => t.0 = title.clone(),
            QuestDialogueField::Speaker => t.0 = speaker.clone(),
            QuestDialogueField::Lore => t.0 = lore_copy.to_string(),
            QuestDialogueField::Objective => t.0 = objective.clone(),
            QuestDialogueField::Reward => t.0 = reward.clone(),
            QuestDialogueField::PrimaryLabel => t.0 = btn.to_string(),
        }
    }
    if !*just_opened {
        *just_opened = true;
        return;
    }
    let esc_pressed = keyboard
        .as_deref()
        .is_some_and(|k| k.just_pressed(KeyCode::Escape));
    let portrait_close = bridge
        .as_deref_mut()
        .is_some_and(|b| std::mem::take(&mut b.close_request));
    let close_clicked = !ui.close_clicks.is_empty() || portrait_close;
    if esc_pressed || close_clicked {
        if esc_pressed {
            if let Some(k) = keyboard.as_deref_mut() {
                k.clear_just_pressed(KeyCode::Escape);
            }
        }
        state.dialogue_open = false;
        *just_opened = false;
        return;
    }
    let e_pressed = keyboard
        .as_deref()
        .is_some_and(|k| k.just_pressed(KeyCode::KeyE) || k.just_pressed(KeyCode::Enter));
    let portrait_primary = bridge
        .as_deref_mut()
        .is_some_and(|b| std::mem::take(&mut b.primary_request));
    let primary_clicked = !ui.primary_clicks.is_empty() || portrait_primary;
    if !e_pressed && !primary_clicked {
        return;
    }
    if let Some(k) = keyboard.as_deref_mut() {
        k.clear_just_pressed(KeyCode::Enter);
    }
    let now = rewards.time.as_deref().map_or(0.0, |t| t.elapsed_secs_f64());
    match state.heartwood_phase {
        QuestPhase::Available => {
            let tends_now = rewards.pool.as_deref().map_or(0, |p| p.tends);
            if state.accept_heartwood(tends_now, 0).is_some() {
                if let Some(epi) = rewards.epi.as_mut() {
                    set_pulse(epi, quest_accepted_line(q.title), now + QUEST_PULSE_SECS);
                }
                play_find(cmd, rewards.assets.as_deref(), rewards.mute.as_deref());
            }
        }
        QuestPhase::ReadyToTurnIn => {
            if let Some((done, leveled)) = state.complete_heartwood(
                rewards.materials.as_deref_mut(),
                rewards.skills.as_deref_mut(),
            ) {
                if let Some(epi) = rewards.epi.as_mut() {
                    set_pulse(epi, quest_complete_line(done.title), now + QUEST_PULSE_SECS);
                }
                play_find(cmd, rewards.assets.as_deref(), rewards.mute.as_deref());
                if let Some((skill_idx, lvl)) = leveled {
                    push_level_up(cmd, skill_idx, lvl);
                }
            }
        }
        QuestPhase::Active | QuestPhase::AllCompleted => {}
    }
    state.dialogue_open = false;
    *just_opened = false;
}

fn drive_depths_dialogue(
    cmd: &mut Commands,
    state: &mut StartingQuestState,
    keyboard: &mut Option<ResMut<ButtonInput<KeyCode>>>,
    ui: &mut DialogueUi,
    rewards: &mut RewardTargets,
    just_opened: &mut bool,
    bridge: &mut Option<ResMut<PortraitDialogueBridge>>,
) {
    let zone = depths_zone();
    let q = depths_quest();
    let lore_copy = if state.depths_phase == QuestPhase::ReadyToTurnIn {
        q.turn_in_lore
    } else {
        q.lore
    };
    let btn = match state.depths_phase {
        QuestPhase::Available => "[E] Accept Quest",
        QuestPhase::ReadyToTurnIn => "[E] Complete Quest",
        QuestPhase::Active | QuestPhase::AllCompleted => "[E] Continue",
    };
    let title = q.title.to_string();
    let objective = format!(
        "Objective: {} ({}/{})",
        q.objective_label,
        state.depths_progress.min(q.target),
        q.target
    );
    let reward = format!("Rewards: {}", q.reward.summary);
    let speaker = format!("{} - {}", zone.giver_name, zone.giver_title);
    for (field, mut t) in &mut ui.fields {
        match field {
            QuestDialogueField::Banner => t.0 = zone.homeland_banner.to_string(),
            QuestDialogueField::Title => t.0 = title.clone(),
            QuestDialogueField::Speaker => t.0 = speaker.clone(),
            QuestDialogueField::Lore => t.0 = lore_copy.to_string(),
            QuestDialogueField::Objective => t.0 = objective.clone(),
            QuestDialogueField::Reward => t.0 = reward.clone(),
            QuestDialogueField::PrimaryLabel => t.0 = btn.to_string(),
        }
    }
    if !*just_opened {
        *just_opened = true;
        return;
    }
    let esc_pressed = keyboard
        .as_deref()
        .is_some_and(|k| k.just_pressed(KeyCode::Escape));
    let portrait_close = bridge
        .as_deref_mut()
        .is_some_and(|b| std::mem::take(&mut b.close_request));
    let close_clicked = !ui.close_clicks.is_empty() || portrait_close;
    if esc_pressed || close_clicked {
        if esc_pressed {
            if let Some(k) = keyboard.as_deref_mut() {
                k.clear_just_pressed(KeyCode::Escape);
            }
        }
        state.dialogue_open = false;
        *just_opened = false;
        return;
    }
    let e_pressed = keyboard
        .as_deref()
        .is_some_and(|k| k.just_pressed(KeyCode::KeyE) || k.just_pressed(KeyCode::Enter));
    let portrait_primary = bridge
        .as_deref_mut()
        .is_some_and(|b| std::mem::take(&mut b.primary_request));
    let primary_clicked = !ui.primary_clicks.is_empty() || portrait_primary;
    if !e_pressed && !primary_clicked {
        return;
    }
    if let Some(k) = keyboard.as_deref_mut() {
        k.clear_just_pressed(KeyCode::Enter);
    }
    let now = rewards.time.as_deref().map_or(0.0, |t| t.elapsed_secs_f64());
    match state.depths_phase {
        QuestPhase::Available => {
            let tends_now = rewards.pool.as_deref().map_or(0, |p| p.tends);
            if state.accept_depths(tends_now, 0).is_some() {
                if let Some(epi) = rewards.epi.as_mut() {
                    set_pulse(epi, quest_accepted_line(q.title), now + QUEST_PULSE_SECS);
                }
                play_find(cmd, rewards.assets.as_deref(), rewards.mute.as_deref());
            }
        }
        QuestPhase::ReadyToTurnIn => {
            if let Some((done, leveled)) = state.complete_depths(
                rewards.materials.as_deref_mut(),
                rewards.skills.as_deref_mut(),
            ) {
                if let Some(epi) = rewards.epi.as_mut() {
                    set_pulse(epi, quest_complete_line(done.title), now + QUEST_PULSE_SECS);
                }
                play_find(cmd, rewards.assets.as_deref(), rewards.mute.as_deref());
                if let Some((skill_idx, lvl)) = leveled {
                    push_level_up(cmd, skill_idx, lvl);
                }
            }
        }
        QuestPhase::Active | QuestPhase::AllCompleted => {}
    }
    state.dialogue_open = false;
    *just_opened = false;
}

fn animate_quest_marker(
    state: Res<StartingQuestState>,
    time: Option<Res<Time>>,
    mats: Option<Res<QuestMarkerMats>>,
    mut roots: Query<(&QuestMarkerRoot, &mut Transform, &mut Visibility), Without<QuestMarkerPart>>,
    mut parts: Query<(&QuestMarkerPart, &mut Visibility, &mut MeshMaterial3d<StandardMaterial>), Without<QuestMarkerRoot>>,
) {
    let t = time.as_deref().map_or(0.0, |tm| tm.elapsed_secs());
    let bob = (t * 2.6).sin() * 0.08;
    let show_root = state.phase != QuestPhase::AllCompleted;

    for (mr, mut tf, mut vis) in &mut roots {
        tf.translation.y = mr.base_y + bob;
        tf.rotation = Quat::from_rotation_y(t * 0.9);
        vis.set_if_neq(if show_root {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }

    let show_exclaim = state.phase == QuestPhase::Available;
    let show_question = matches!(state.phase, QuestPhase::Active | QuestPhase::ReadyToTurnIn);
    let mat_handle = mats.as_deref().map(|m| {
        if state.phase == QuestPhase::Active {
            m.silver.clone()
        } else {
            m.gold.clone()
        }
    });

    for (part, mut vis, mut mat) in &mut parts {
        match part {
            QuestMarkerPart::Exclaim => {
                vis.set_if_neq(if show_exclaim { Visibility::Visible } else { Visibility::Hidden });
            }
            QuestMarkerPart::Question => {
                vis.set_if_neq(if show_question { Visibility::Visible } else { Visibility::Hidden });
            }
            QuestMarkerPart::Dot => {}
        }
        if let Some(h) = &mat_handle {
            if mat.0 != *h {
                mat.0 = h.clone();
            }
        }
    }
}


fn animate_heartwood_quest_marker(
    state: Res<StartingQuestState>,
    time: Option<Res<Time>>,
    mats: Option<Res<QuestMarkerMats>>,
    mut roots: Query<
        (&HeartwoodQuestMarkerRoot, &mut Transform, &mut Visibility),
        Without<HeartwoodQuestMarkerPart>,
    >,
    mut parts: Query<
        (
            &HeartwoodQuestMarkerPart,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        Without<HeartwoodQuestMarkerRoot>,
    >,
) {
    let t = time.as_deref().map_or(0.0, |tm| tm.elapsed_secs());
    let bob = (t * 2.6).sin() * 0.08;
    let show_root = state.heartwood_phase != QuestPhase::AllCompleted;
    for (mr, mut tf, mut vis) in &mut roots {
        tf.translation.y = mr.base_y + bob;
        tf.rotation = Quat::from_rotation_y(t * 0.9);
        vis.set_if_neq(if show_root {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
    let show_exclaim = state.heartwood_phase == QuestPhase::Available;
    let show_question = matches!(
        state.heartwood_phase,
        QuestPhase::Active | QuestPhase::ReadyToTurnIn
    );
    let mat_handle = mats.as_deref().map(|m| {
        if state.heartwood_phase == QuestPhase::Active {
            m.silver.clone()
        } else {
            m.gold.clone()
        }
    });
    for (part, mut vis, mut mat) in &mut parts {
        match part {
            HeartwoodQuestMarkerPart::Exclaim => {
                vis.set_if_neq(if show_exclaim {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                });
            }
            HeartwoodQuestMarkerPart::Question => {
                vis.set_if_neq(if show_question {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                });
            }
            HeartwoodQuestMarkerPart::Dot => {}
        }
        if let Some(h) = &mat_handle {
            if mat.0 != *h {
                mat.0 = h.clone();
            }
        }
    }
}

fn animate_depths_quest_marker(
    state: Res<StartingQuestState>,
    time: Option<Res<Time>>,
    mats: Option<Res<QuestMarkerMats>>,
    mut roots: Query<
        (&DepthsQuestMarkerRoot, &mut Transform, &mut Visibility),
        Without<DepthsQuestMarkerPart>,
    >,
    mut parts: Query<
        (
            &DepthsQuestMarkerPart,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        Without<DepthsQuestMarkerRoot>,
    >,
) {
    let t = time.as_deref().map_or(0.0, |tm| tm.elapsed_secs());
    let bob = (t * 2.6).sin() * 0.08;
    let show_root = state.depths_phase != QuestPhase::AllCompleted;
    for (mr, mut tf, mut vis) in &mut roots {
        tf.translation.y = mr.base_y + bob;
        tf.rotation = Quat::from_rotation_y(t * 0.9);
        vis.set_if_neq(if show_root {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
    let show_exclaim = state.depths_phase == QuestPhase::Available;
    let show_question = matches!(
        state.depths_phase,
        QuestPhase::Active | QuestPhase::ReadyToTurnIn
    );
    let mat_handle = mats.as_deref().map(|m| {
        if state.depths_phase == QuestPhase::Active {
            m.silver.clone()
        } else {
            m.gold.clone()
        }
    });
    for (part, mut vis, mut mat) in &mut parts {
        match part {
            DepthsQuestMarkerPart::Exclaim => {
                vis.set_if_neq(if show_exclaim {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                });
            }
            DepthsQuestMarkerPart::Question => {
                vis.set_if_neq(if show_question {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                });
            }
            DepthsQuestMarkerPart::Dot => {}
        }
        if let Some(h) = &mat_handle {
            if mat.0 != *h {
                mat.0 = h.clone();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forge::SANCTUARY_FORGE_SPOT;
    use crate::homeland::BEACON_SPOT;
    use crate::ore_vein::SANCTUARY_VEINS;

    #[test]
    fn qs1_registry_covers_all_five_canon_peoples_and_sanctuary_chain() {
        assert_eq!(STARTING_ZONES.len(), 5);
        for p in PeoplesId::ALL {
            let z = starting_zone_for(p);
            assert_eq!(z.peoples, p);
            assert!(!z.zone_name.is_empty());
            assert!(!z.giver_name.is_empty());
            assert!(!z.quests.is_empty());
        }
        let human = starting_zone_for(PeoplesId::Human);
        assert!(human.playable_now);
        assert_eq!(human.place, PlaceId::Sanctuary);
        assert_eq!(human.quests.len(), 3);
        assert_eq!(human.quests[0].id, "sanctuary_lights");
        assert_eq!(human.quests[1].id, "ore_and_steel");
        assert_eq!(human.quests[2].id, "edge_of_the_reach");
        assert_eq!(PeoplesId::from_lineage(Lineage::Cydruid), PeoplesId::Cydruid);
        assert_eq!(PeoplesId::from_lineage(Lineage::Quellorian), PeoplesId::Quellorian);
        assert_eq!(PeoplesId::from_lineage(Lineage::Draek), PeoplesId::Draek);
        assert_eq!(PeoplesId::from_lineage(Lineage::Ambrosian), PeoplesId::Ambrosian);
    }

    #[test]
    fn qs1_full_three_quest_lifecycle_and_real_reward_payouts() {
        let mut st = StartingQuestState::default();
        let mut materials = Materials::default();
        let mut crafted = CraftedGear::default();
        let mut skills = SkillXp::default();
        let mut combat = CombatState::default();
        let droid = DroidState::default();

        assert_eq!(st.phase, QuestPhase::Available);
        assert_eq!(
            st.hud_tracker_line(PlaceId::Sanctuary).as_deref(),
            Some("Talk to Warden Vance (!)")
        );

        let q1 = st
            .accept_current(0, Some(&materials), Some(&crafted), Some(&skills), Some(&combat), Some(&droid))
            .expect("accept q1");
        assert_eq!(q1.id, "sanctuary_lights");
        assert_eq!(st.phase, QuestPhase::Active);

        st.sync_progress(1, Some(&materials), Some(&crafted), Some(&skills), Some(&combat), Some(&droid));
        assert_eq!(
            st.hud_tracker_line(PlaceId::Sanctuary).as_deref(),
            Some("Sanctuary Muster (1/3)")
        );
        st.sync_progress(3, Some(&materials), Some(&crafted), Some(&skills), Some(&combat), Some(&droid));
        assert_eq!(st.phase, QuestPhase::ReadyToTurnIn);
        assert_eq!(
            st.hud_tracker_line(PlaceId::Sanctuary).as_deref(),
            Some("Return to Warden Vance (?)")
        );

        let (done1, _) = st
            .complete_current(Some(&mut materials), Some(&mut crafted), Some(&mut skills))
            .expect("complete q1");
        assert_eq!(done1.id, "sanctuary_lights");
        assert_eq!(skills.xp[TEND], 30);
        assert_eq!(materials.bandages, 2);
        assert_eq!(st.phase, QuestPhase::Available);
        assert_eq!(st.current_quest().unwrap().id, "ore_and_steel");

        st.accept_current(3, Some(&materials), Some(&crafted), Some(&skills), Some(&combat), Some(&droid))
            .expect("accept q2");
        materials.ore += 1;
        st.sync_progress(3, Some(&materials), Some(&crafted), Some(&skills), Some(&combat), Some(&droid));
        assert_eq!(st.progress, 1);
        assert_eq!(st.phase, QuestPhase::Active);
        crafted.add(FORGED_BLADE);
        st.sync_progress(3, Some(&materials), Some(&crafted), Some(&skills), Some(&combat), Some(&droid));
        assert_eq!(st.progress, 2);
        assert_eq!(st.phase, QuestPhase::ReadyToTurnIn);

        st.complete_current(Some(&mut materials), Some(&mut crafted), Some(&mut skills))
            .expect("complete q2");
        assert_eq!(skills.xp[SMITHING], 40);
        assert_eq!(materials.ore, 3);
        assert_eq!(materials.scrap, 2);
        assert_eq!(st.current_quest().unwrap().id, "edge_of_the_reach");

        st.accept_current(3, Some(&materials), Some(&crafted), Some(&skills), Some(&combat), Some(&droid))
            .expect("accept q3");
        combat.predator_taken = HEALTH;
        st.sync_progress(3, Some(&materials), Some(&crafted), Some(&skills), Some(&combat), Some(&droid));
        assert_eq!(st.phase, QuestPhase::ReadyToTurnIn);
        st.complete_current(Some(&mut materials), Some(&mut crafted), Some(&mut skills))
            .expect("complete q3");
        assert_eq!(skills.xp[COMBAT], 60);
        assert_eq!(crafted.count(FORGED_BLADE), 2);
        assert_eq!(materials.bandages, 4);
        assert_eq!(st.phase, QuestPhase::AllCompleted);
        assert_eq!(st.completed_ids, vec!["sanctuary_lights", "ore_and_steel", "edge_of_the_reach"]);
        assert_eq!(st.hud_tracker_line(PlaceId::Sanctuary), None);
    }

    #[test]
    fn qs1_quest_giver_clear_of_pads_glows_and_spawn() {
        let g = Vec2::from_array(QUEST_GIVER_SPOT);
        assert!(g.distance(Vec2::ZERO) >= 2.0, "clear of spawn (0, 0)");
        assert!(
            g.distance(Vec2::from_array(SANCTUARY_FORGE_SPOT)) >= 4.0,
            "clear of Sanctuary Forge pad"
        );
        for v in SANCTUARY_VEINS {
            assert!(
                g.distance(Vec2::from_array(v)) >= 3.0,
                "clear of Sanctuary Ore Vein {v:?}"
            );
        }
        assert!(
            g.distance(Vec2::from_array(BEACON_SPOT)) >= 5.0,
            "clear of Homeland Beacon"
        );
        for glow in [[3.6_f32, 0.0], [-2.4, 3.1], [1.2, -3.4]] {
            assert!(
                g.distance(Vec2::from_array(glow)) >= 2.8,
                "clear of Sanctuary glow {glow:?}"
            );
        }
    }

    #[test]
    fn qs1_palette_is_vivid_regal_with_no_green_brown_or_beige() {
        for rgb in PALETTE {
            assert!(is_vivid_regal(rgb), "non-regal or forbidden hue: {rgb:?}");
        }
    }

    #[test]
    fn qs1_dialogue_modal_opens_accepts_and_closes_cleanly() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<HexTravelState>()
            .init_resource::<SoftPresence>()
            .init_resource::<PlayerInput>()
            .init_resource::<Materials>()
            .init_resource::<CraftedGear>()
            .init_resource::<SkillXp>()
            .add_plugins(StartingQuestsPlugin);

        app.update();
        assert!(!app.world().resource::<StartingQuestState>().dialogue_open);

        app.world_mut().resource_mut::<SoftPresence>().position =
            Vec3::new(QUEST_GIVER_SPOT[0], 0.0, QUEST_GIVER_SPOT[1] + 1.5);
        app.world_mut().resource_mut::<PlayerInput>().interact = true;
        app.update();
        assert!(app.world().resource::<StartingQuestState>().dialogue_open);

        app.world_mut().resource_mut::<PlayerInput>().interact = false;
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyE);
        app.update();
        let st = app.world().resource::<StartingQuestState>();
        assert!(!st.dialogue_open, "modal closes after accepting");
        assert_eq!(st.phase, QuestPhase::Active);
        assert_eq!(st.current_quest().unwrap().id, "sanctuary_lights");
    }

    #[test]
    fn qs1_hud_tracker_replaces_bare_stub_and_updates_live() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(LaunchDoor::InYard)
            .init_resource::<HexTravelState>()
            .init_resource::<FirstSessionGuidance>()
            .init_resource::<crate::harvest_feel::SoftRbePool>()
            .init_resource::<crate::first_session_guidance::GoalLine>()
            .init_resource::<StartingQuestState>()
            .add_systems(
                Update,
                (
                    sync_quest_progress,
                    crate::first_session_guidance::update_goal_line,
                )
                    .chain(),
            );

        app.update();
        assert_eq!(
            app.world().resource::<crate::first_session_guidance::GoalLine>().0,
            "Talk to Warden Vance (!)",
            "replaces bare Tend three glows stub at start"
        );

        app.world_mut()
            .resource_mut::<StartingQuestState>()
            .accept_current(0, None, None, None, None, None);
        app.world_mut()
            .resource_mut::<crate::harvest_feel::SoftRbePool>()
            .tends = 2;
        app.world_mut()
            .resource_mut::<FirstSessionGuidance>()
            .harvests_completed = 2;
        app.update();
        assert_eq!(
            app.world()
                .resource::<crate::first_session_guidance::GoalLine>()
                .0,
            "Sanctuary Muster (2/3) · J Goals"
        );

        app.world_mut()
            .resource_mut::<crate::harvest_feel::SoftRbePool>()
            .tends = 3;
        app.world_mut()
            .resource_mut::<FirstSessionGuidance>()
            .harvests_completed = 3;
        app.update();
        assert_eq!(
            app.world().resource::<crate::first_session_guidance::GoalLine>().0,
            "Return to Warden Vance (?) · J Goals"
        );
    }

    #[test]
    fn qs1_quest_toasts_pass_clean_hide_on_classic_and_minimal() {
        for line in [
            quest_accepted_line("Sanctuary Muster"),
            quest_complete_line("Sanctuary Muster"),
            quest_accepted_line("Ore and Steel"),
            quest_complete_line("Edge of the Reach"),
        ] {
            assert!(pulse_line_is_quest(&line), "{line}");
            assert!(
                crate::hud_presets::pulse_passes_clean_hide(&line),
                "quest toast hidden by the clean-yard Pulse: {line}"
            );
        }
        assert!(!pulse_line_is_quest("Quest accepted:"));
        assert!(!crate::hud_presets::pulse_passes_clean_hide("Walk to a glow"));
    }

    #[test]
    fn qs1_giver_claims_e_after_tend_hunt_and_before_harvest() {
        let src = include_str!("starting_quests.rs");
        let build = src.split("impl Plugin for StartingQuestsPlugin").nth(1).unwrap();
        let build = build.split("fn mat_lit").next().unwrap();
        let hunt = build.find(".after(crate::hunt_skin::tend_hunt)").expect("ordered after tend_hunt");
        let harvest = build
            .find(".before(crate::first_harvest_epiphany::handle_interact_harvest)")
            .expect("ordered before handle_interact_harvest");
        assert!(build.contains("interact_quest_giver"), "the ordered chain includes the giver's E claim");
        assert!(hunt < harvest, "tend_hunt first, then the giver, then the harvest handler");
    }

    /// SANCTUARY-GUIDE-SYNC-1 — work performed BEFORE accepting Quest 1 / 2 / 3 must not advance
    /// the quest; only post-accept work advances and completes each quest.
    #[test]
    fn sgs1_quest_counts_only_post_accept_progress() {
        let mut st = StartingQuestState::default();
        let mut materials = Materials { ore: 4, hide: 2, scrap: 2, bandages: 0, cells: 0 };
        let mut crafted = CraftedGear::default();
        crafted.add(FORGED_BLADE);
        let mut skills = SkillXp::default();
        skills.xp[MINING] = 20;
        skills.xp[SMITHING] = 20;
        let mut combat = CombatState { predator_taken: HEALTH, ..Default::default() };
        let droid = DroidState::default();

        // Pre-accept tends (5) must NOT credit Quest 1.
        st.accept_current(5, Some(&materials), Some(&crafted), Some(&skills), Some(&combat), Some(&droid)).unwrap();
        st.sync_progress(5, Some(&materials), Some(&crafted), Some(&skills), Some(&combat), Some(&droid));
        assert_eq!((st.progress, st.phase), (0, QuestPhase::Active), "pre-accept tends must not count");
        st.sync_progress(7, Some(&materials), Some(&crafted), Some(&skills), Some(&combat), Some(&droid));
        assert_eq!((st.progress, st.phase), (2, QuestPhase::Active));
        st.sync_progress(8, Some(&materials), Some(&crafted), Some(&skills), Some(&combat), Some(&droid));
        assert_eq!((st.progress, st.phase), (3, QuestPhase::ReadyToTurnIn));
        st.complete_current(Some(&mut materials), Some(&mut crafted), Some(&mut skills)).unwrap();

        // Pre-accept Ore, Forged Blade, and XP must NOT credit Quest 2.
        st.accept_current(8, Some(&materials), Some(&crafted), Some(&skills), Some(&combat), Some(&droid)).unwrap();
        st.sync_progress(8, Some(&materials), Some(&crafted), Some(&skills), Some(&combat), Some(&droid));
        assert_eq!((st.progress, st.phase), (0, QuestPhase::Active), "pre-accept ore/blade must not count");
        materials.ore += 1;
        st.sync_progress(8, Some(&materials), Some(&crafted), Some(&skills), Some(&combat), Some(&droid));
        assert_eq!((st.progress, st.phase), (1, QuestPhase::Active));
        crafted.add(FORGED_BLADE);
        st.sync_progress(8, Some(&materials), Some(&crafted), Some(&skills), Some(&combat), Some(&droid));
        assert_eq!((st.progress, st.phase), (2, QuestPhase::ReadyToTurnIn));
        st.complete_current(Some(&mut materials), Some(&mut crafted), Some(&mut skills)).unwrap();

        // Already-down predator at acceptance must NOT credit Quest 3 until a foe is freshly defeated.
        st.accept_current(8, Some(&materials), Some(&crafted), Some(&skills), Some(&combat), Some(&droid)).unwrap();
        st.sync_progress(8, Some(&materials), Some(&crafted), Some(&skills), Some(&combat), Some(&droid));
        assert_eq!((st.progress, st.phase), (0, QuestPhase::Active), "already-down foe must not credit Quest 3");
        combat.predator_taken = 0;
        st.sync_progress(8, Some(&materials), Some(&crafted), Some(&skills), Some(&combat), Some(&droid));
        assert_eq!((st.progress, st.phase), (0, QuestPhase::Active));
        combat.predator_taken = HEALTH;
        st.sync_progress(8, Some(&materials), Some(&crafted), Some(&skills), Some(&combat), Some(&droid));
        assert_eq!((st.progress, st.phase), (1, QuestPhase::ReadyToTurnIn));
    }

    /// SANCTUARY-GUIDE-SYNC-1 r3 (Core observation 7889663803): Quest 1 counts hold-E tends only. Runs the real
    /// quest sync: a tap-E take after accept (harvests_completed +1, pool.harvests +1, pool.tends unchanged)
    /// does not advance Quest 1; one hold-E tend (pool.tends +1 and harvests_completed +1) advances it by
    /// exactly 1, so a take followed by a tend reads 1/3, never 2/3. Pre-accept tends stay excluded.
    #[test]
    fn sgs1_quest1_counts_hold_e_tends_not_tap_takes() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<FirstSessionGuidance>()
            .init_resource::<crate::harvest_feel::SoftRbePool>()
            .init_resource::<StartingQuestState>()
            .add_systems(Update, sync_quest_progress);
        // One pre-accept take.
        app.world_mut().resource_mut::<crate::harvest_feel::SoftRbePool>().harvests = 1;
        app.world_mut().resource_mut::<FirstSessionGuidance>().harvests_completed = 1;
        let pre_tends = app.world().resource::<crate::harvest_feel::SoftRbePool>().tends;
        app.world_mut().resource_mut::<StartingQuestState>().accept_current(pre_tends, None, None, None, None, None).unwrap();
        app.update();
        assert_eq!(app.world().resource::<StartingQuestState>().progress, 0);

        // Tap-E take after accept: harvests 1 -> 2, harvests_completed 1 -> 2, tends unchanged.
        app.world_mut().resource_mut::<crate::harvest_feel::SoftRbePool>().harvests = 2;
        app.world_mut().resource_mut::<FirstSessionGuidance>().harvests_completed = 2;
        app.update();
        assert_eq!((app.world().resource::<StartingQuestState>().progress, app.world().resource::<StartingQuestState>().phase), (0, QuestPhase::Active), "a tap-E take is not a tend");

        // One hold-E tend: tends 0 -> 1, harvests_completed 2 -> 3.
        app.world_mut().resource_mut::<crate::harvest_feel::SoftRbePool>().tends = 1;
        app.world_mut().resource_mut::<FirstSessionGuidance>().harvests_completed = 3;
        app.update();
        let st = app.world().resource::<StartingQuestState>();
        assert_eq!((st.progress, st.phase), (1, QuestPhase::Active), "one tend after accept -> 1/3, not 2/3");

        // Pre-accept tends are excluded: tends 2 at accept, one tend after -> 1/3.
        let mut st = StartingQuestState::default();
        st.accept_current(2, None, None, None, None, None).unwrap();
        st.sync_progress(3, None, None, None, None, None);
        assert_eq!(st.progress, 1);
    }

    /// CL1-V1: Warden Vance spawns with his full sculpted Marshal silhouette (greaves, coat,
    /// cuirass, winged pauldrons, cape, helm, brow ridge, staff) grounded on the dais and clear of
    /// the Sanctuary Marshal Banner Standard and overhead !/? quest marker.
    #[test]
    fn cl1_warden_vance_sculpted_marshal_silhouette_and_clearance() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<HexTravelState>()
            .init_resource::<SoftPresence>()
            .init_resource::<PlayerInput>()
            .init_resource::<Materials>()
            .init_resource::<CraftedGear>()
            .init_resource::<SkillXp>()
            .add_plugins(StartingQuestsPlugin);
        crate::test_env::single_thread(&mut app);
        app.update();

        let world = app.world();
        let names: Vec<String> = world
            .iter_entities()
            .filter_map(|e| e.get::<Name>().map(|n| n.as_str().to_string()))
            .collect();
        for want in [
            "QuestGiverBoot",
            "QuestGiverRobe",
            "QuestGiverCoatHem",
            "QuestGiverTorso",
            "QuestGiverBelt",
            "QuestGiverBeltBuckle",
            "QuestGiverPauldron",
            "QuestGiverArmLeft",
            "QuestGiverArmRight",
            "QuestGiverCape",
            "QuestGiverHead",
            "QuestGiverHelm",
            "QuestGiverCrest",
            "QuestGiverStaff",
            "QuestGiverStaffFinial",
            "QuestGiverExclaimBar",
            "QuestGiverQuestionHook",
            "QuestGiverMarkerDot",
        ] {
            assert!(names.iter().any(|n| n == want), "missing Warden Vance part: {want}");
        }

        // Staff stays cleanly clear of the back-left Marshal Banner Standard (-0.82, -0.56).
        let staff_tf = world
            .iter_entities()
            .find(|e| e.get::<Name>().is_some_and(|n| n.as_str() == "QuestGiverStaff"))
            .and_then(|e| e.get::<Transform>())
            .expect("staff transform");
        assert!(
            staff_tf.translation.xz().distance(Vec2::new(-0.82, -0.56)) > 1.2,
            "staff must not clip Marshal banner"
        );
        // CL1 r2 (Clerk 7896921242): both pauldrons spawn with positive scale (no mirrored winding).
        let pauldrons: Vec<(&Transform, &Mesh3d)> = world
            .iter_entities()
            .filter(|e| e.get::<Name>().is_some_and(|n| n.as_str() == "QuestGiverPauldron"))
            .filter_map(|e| Some((e.get::<Transform>()?, e.get::<Mesh3d>()?)))
            .collect();
        assert_eq!(pauldrons.len(), 2, "two Marshal pauldrons");
        for (tf, _) in &pauldrons {
            assert!(tf.scale.cmpgt(Vec3::ZERO).all(), "pauldron scale must be positive: {:?}", tf.scale);
        }
        assert_ne!(pauldrons[0].1 .0.id(), pauldrons[1].1 .0.id(), "left and right pauldrons use their own mirrored mesh");
        // Marker sits cleanly above the flat helm crown (top ~1.81) and staff finial.
        let marker_tf = world
            .iter_entities()
            .find(|e| e.get::<Name>().is_some_and(|n| n.as_str() == "QuestGiverMarkerRoot"))
            .and_then(|e| e.get::<Transform>())
            .expect("marker transform");
        assert!(
            marker_tf.translation.y >= 2.15,
            "marker clears Marshal helm"
        );
    }
}

/// CANON-POLISH-1 (Sherif t3495u-t3497u): registry, Quest 1 and Marshal silhouette stay canon.
#[cfg(test)]
mod cp1_tests {
    use super::*;

    const DRIFT: [&str; 9] = [
        "harmonic well",
        "cydruid conclave",
        "conclave",
        "artificer kael",
        "aether-seer",
        "solen",
        "overseer vex",
        "lights of sanctuary",
        "tend sanctuary glows",
    ];

    fn registry_lines() -> Vec<&'static str> {
        let mut out = Vec::new();
        for z in &STARTING_ZONES {
            out.extend([z.zone_name, z.homeland_banner, z.giver_name, z.giver_title]);
            for q in z.quests {
                out.extend([q.title, q.lore, q.turn_in_lore, q.objective_label]);
            }
        }
        out
    }

    #[test]
    fn cp1_registry_has_no_invented_names_or_glow_quest() {
        for line in registry_lines() {
            let low = line.to_lowercase();
            for bad in DRIFT {
                assert!(!low.contains(bad), "off-canon {bad:?} in {line:?}");
            }
        }
    }

    #[test]
    fn cp1_registry_banners_match_racial_starter_banners() {
        for p in PeoplesId::ALL {
            assert_eq!(
                starting_zone_for(p).homeland_banner,
                crate::racial_starters::homeland_banner(p),
                "{p:?} banner"
            );
        }
        assert_eq!(
            starting_zone_for(PeoplesId::Ambrosian).homeland_banner,
            "Prism Choir · Sanctuary · The Well"
        );
    }

    #[test]
    fn cp1_registry_uses_canon_offices_for_preview_givers() {
        assert_eq!(
            starting_zone_for(PeoplesId::Cydruid).giver_name,
            "Frame Steward"
        );
        assert_eq!(
            starting_zone_for(PeoplesId::Quellorian).giver_name,
            "Relay Captain"
        );
        assert_eq!(
            starting_zone_for(PeoplesId::Draek).giver_name,
            "Dominion Commander"
        );
    }

    #[test]
    fn cp1_quellorian_start_is_threshold_not_sanctuary() {
        let q = starting_zone_for(PeoplesId::Quellorian);
        assert_ne!(q.place, PlaceId::Sanctuary);
        // Threshold rides the Heartwood disk hex (no separate PlaceId variant).
        assert_eq!(q.place, PlaceId::Heartwood);
        assert_eq!(q.zone_name, "Crystal Spires");
    }

    #[test]
    fn cp1_sherif_kept_names_stay() {
        let h = starting_zone_for(PeoplesId::Human);
        assert_eq!(h.homeland_banner, "Coalition Reach · Sanctuary Prime");
        assert_eq!(h.giver_name, "Warden Vance");
        assert_eq!(
            starting_zone_for(PeoplesId::Ambrosian).giver_name,
            "Warden Vance"
        );
    }

    #[test]
    fn cp1_quest_one_is_grounded_sanctuary_muster() {
        let q = &SANCTUARY_QUESTS[0];
        assert_eq!(q.title, "Sanctuary Muster");
        assert_eq!(q.objective_label, "Activate courtyard beacons");
        for line in [q.title, q.lore, q.turn_in_lore, q.objective_label] {
            let low = line.to_lowercase();
            assert!(!low.contains("glow"), "glow wording in {line:?}");
            assert!(!low.contains("tend "), "tend wording in {line:?}");
        }
        assert!(q.lore.contains("defense beacons"));
    }

    #[test]
    fn cp1_quest_one_keeps_its_completion_trigger_and_reward() {
        let q = &SANCTUARY_QUESTS[0];
        assert_eq!(q.id, "sanctuary_lights");
        assert_eq!(q.objective, QuestObjectiveKind::TendSanctuaryLights);
        assert_eq!(q.target, 3);
        assert_eq!((q.reward.skill_xp, q.reward.bandages), (30, 2));
        let mut st = StartingQuestState::default();
        st.accept_current(0, None, None, None, None, None).unwrap();
        st.sync_progress(3, None, None, None, None, None);
        assert_eq!((st.progress, st.phase), (3, QuestPhase::ReadyToTurnIn));
    }

    #[test]
    fn cp1_hud_tracker_shows_sanctuary_muster() {
        let mut st = StartingQuestState::default();
        st.accept_current(0, None, None, None, None, None).unwrap();
        st.sync_progress(1, None, None, None, None, None);
        assert_eq!(
            st.hud_tracker_line(PlaceId::Sanctuary).as_deref(),
            Some("Sanctuary Muster (1/3)")
        );
    }

    fn positions(m: &Mesh) -> Vec<[f32; 3]> {
        match m.attribute(Mesh::ATTRIBUTE_POSITION).unwrap() {
            bevy::mesh::VertexAttributeValues::Float32x3(v) => v.clone(),
            _ => panic!("positions"),
        }
    }

    #[test]
    fn cp1_marshal_helm_crown_is_flat_not_a_cone() {
        let p = positions(&crate::character_shapes::marshal_helm_mesh());
        let top = p.iter().map(|v| v[1]).fold(f32::MIN, f32::max);
        let crown: Vec<&[f32; 3]> = p.iter().filter(|v| (v[1] - top).abs() < 1e-4).collect();
        let half_x = crown.iter().map(|v| v[0].abs()).fold(0.0, f32::max);
        let half_z = crown.iter().map(|v| v[2].abs()).fold(0.0, f32::max);
        assert!(
            half_x >= 0.12 && half_z >= 0.12,
            "crown half extents {half_x} x {half_z}"
        );
    }

    #[test]
    fn cp1_marshal_brow_ridge_is_low_flat_and_wide() {
        let p = positions(&crate::character_shapes::marshal_brow_ridge_mesh());
        let (lo, hi) = p.iter().fold((f32::MAX, f32::MIN), |(lo, hi), v| {
            (lo.min(v[1]), hi.max(v[1]))
        });
        let half_x = p.iter().map(|v| v[0].abs()).fold(0.0, f32::max);
        let half_z = p.iter().map(|v| v[2].abs()).fold(0.0, f32::max);
        assert!(hi - lo <= 0.06, "brow ridge height {}", hi - lo);
        assert!(half_x >= 0.15, "brow ridge spans the helm front: {half_x}");
        assert!(
            half_z <= 0.04,
            "brow ridge is a thin band, not a swept plume: {half_z}"
        );
    }

    #[test]
    fn cp1_in_world_marshal_crest_sits_on_the_brow_below_the_crown() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<HexTravelState>()
            .init_resource::<SoftPresence>()
            .init_resource::<PlayerInput>()
            .init_resource::<Materials>()
            .init_resource::<CraftedGear>()
            .init_resource::<SkillXp>()
            .add_plugins(StartingQuestsPlugin);
        crate::test_env::single_thread(&mut app);
        app.update();
        let world = app.world();
        let part = |want: &str| {
            world
                .iter_entities()
                .find(|e| e.get::<Name>().is_some_and(|n| n.as_str() == want))
                .map(|e| {
                    (
                        e.get::<Transform>().unwrap().translation,
                        e.get::<Mesh3d>().unwrap().0.clone(),
                    )
                })
                .unwrap_or_else(|| panic!("missing {want}"))
        };
        let (crest_t, crest_mesh) = part("QuestGiverCrest");
        let (helm_t, _) = part("QuestGiverHelm");
        let meshes = world.resource::<Assets<Mesh>>();
        let crest_top = positions(meshes.get(&crest_mesh).unwrap())
            .iter()
            .map(|v| v[1])
            .fold(f32::MIN, f32::max)
            + crest_t.y;
        let helm_top = 1.56 + 0.25;
        assert!(
            crest_top <= helm_top + 1e-3,
            "crest {crest_top} rises above helm crown {helm_top}"
        );
        assert!(
            crest_t.z > helm_t.z + 0.1,
            "brow ridge sits on the front of the helm"
        );
        assert!(crest_t.y > helm_t.y, "brow ridge sits on the helm");
    }

    fn qhw1_app(place: PlaceId) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(HexTravelState { current: place })
            .init_resource::<SoftPresence>()
            .init_resource::<PlayerInput>()
            .init_resource::<Materials>()
            .init_resource::<CraftedGear>()
            .init_resource::<SkillXp>()
            .add_plugins(StartingQuestsPlugin);
        app.update();
        app
    }

    #[test]
    fn qhw1_frame_steward_spawns_clear_and_despawns_on_leaving() {
        let mut app = qhw1_app(PlaceId::Heartwood);
        let spots: Vec<Vec2> = {
            let mut q = app.world_mut().query::<(&HeartwoodQuestGiver, &Transform)>();
            q.iter(app.world()).map(|(_, tf)| tf.translation.xz()).collect()
        };
        assert_eq!(spots.len(), 1, "one Frame Steward in Heartwood");
        let at = spots[0];
        assert!((at - Vec2::new(HEARTWOOD_QUEST_GIVER_SPOT[0], HEARTWOOD_QUEST_GIVER_SPOT[1])).length() < 1e-4);
        assert!(at.length() >= 3.2, "clear of spawn");
        for [x, z] in crate::ore_vein::HEARTWOOD_VEINS {
            assert!(at.distance(Vec2::new(x, z)) >= crate::ore_vein::OUTCROP_RADIUS + 0.6, "clear of outcrop");
        }
        for glow in [Vec2::new(3.6, 0.0), Vec2::new(-2.4, 3.1), Vec2::new(1.2, -3.4)] {
            assert!(at.distance(glow) >= 2.2, "clear of glow");
        }
        let sanctuary = app.world_mut().query::<&QuestGiver>().iter(app.world()).count();
        assert_eq!(sanctuary, 0, "Warden Vance stays out of Heartwood");
        let name = heartwood_zone().giver_name;
        let title = heartwood_zone().giver_title;
        assert_eq!((name, title), ("Frame Steward", "Heartwood Frame Keeper"));
        assert_eq!(heartwood_quest().title, "Heartwood Calibration");

        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary;
        app.update();
        let left = app.world_mut().query::<&HeartwoodQuestGiver>().iter(app.world()).count();
        assert_eq!(left, 0, "Frame Steward despawns on leaving Heartwood");
        let vance = app.world_mut().query::<&QuestGiver>().iter(app.world()).count();
        assert_eq!(vance, 1, "Warden Vance spawns in Sanctuary");
    }

    #[test]
    fn qhw1_heartwood_calibration_accept_progress_turn_in_pays_reward() {
        let mut st = StartingQuestState::default();
        assert_eq!(st.heartwood_phase, QuestPhase::Available);
        let q = st.accept_heartwood(4, 0).expect("accept");
        assert_eq!(q.title, "Heartwood Calibration");
        assert_eq!(st.heartwood_phase, QuestPhase::Active);
        st.sync_heartwood_progress(false, 6, 0);
        assert_eq!(st.heartwood_phase, QuestPhase::Active, "tends outside Heartwood do not count");
        st.sync_heartwood_progress(true, 4, 0);
        assert_eq!(st.heartwood_progress, 0);
        st.sync_heartwood_progress(true, 5, 0);
        assert_eq!(st.heartwood_phase, QuestPhase::ReadyToTurnIn);
        let mut mats = Materials::default();
        let mut skills = SkillXp::default();
        let before_xp = skills.xp[TEND];
        let before_band = mats.bandages;
        let (done, _) = st.complete_heartwood(Some(&mut mats), Some(&mut skills)).expect("turn in");
        assert_eq!(done.title, "Heartwood Calibration");
        assert_eq!(skills.xp[TEND], before_xp + 30);
        assert_eq!(mats.bandages, before_band + 1);
        assert_eq!(st.heartwood_phase, QuestPhase::AllCompleted);
        assert_eq!(st.phase, QuestPhase::Available, "Sanctuary chain untouched");
        assert_eq!(st.quest_index, 0);
    }

    #[test]
    fn qhw1_heartwood_hud_tracker_reflects_live_quest_state() {
        let mut st = StartingQuestState::default();
        assert_eq!(
            st.hud_tracker_line(PlaceId::Heartwood).as_deref(),
            Some("Talk to Frame Steward (!)")
        );
        st.accept_heartwood(0, 0);
        assert_eq!(
            st.hud_tracker_line(PlaceId::Heartwood).as_deref(),
            Some("Check Heartwood relays (0/1)")
        );
        st.sync_heartwood_progress(true, 1, 0);
        assert_eq!(
            st.hud_tracker_line(PlaceId::Heartwood).as_deref(),
            Some("Return to Frame Steward (?)")
        );
        let mut mats = Materials::default();
        let mut skills = SkillXp::default();
        st.complete_heartwood(Some(&mut mats), Some(&mut skills));
        assert_eq!(st.hud_tracker_line(PlaceId::Heartwood), None);
        assert_eq!(
            st.hud_tracker_line(PlaceId::Sanctuary).as_deref(),
            Some("Talk to Warden Vance (!)")
        );
    }

    #[test]
    fn qhw1_sanctuary_vance_chain_stays_intact_and_old_saves_load() {
        let mut st = StartingQuestState::default();
        st.accept_heartwood(0, 0);
        assert_eq!(st.phase, QuestPhase::Available);
        assert_eq!(
            st.hud_tracker_line(PlaceId::Sanctuary).as_deref(),
            Some("Talk to Warden Vance (!)")
        );
        st.accept_current(0, None, None, None, None, None);
        assert_eq!(st.phase, QuestPhase::Active);
        assert_eq!(st.current_quest().map(|q| q.title), Some("Sanctuary Muster"));
        st.sync_progress(3, None, None, None, None, None);
        assert_eq!(st.phase, QuestPhase::ReadyToTurnIn);
        let mut mats = Materials::default();
        let mut skills = SkillXp::default();
        let mut crafted = CraftedGear::default();
        st.complete_current(Some(&mut mats), Some(&mut crafted), Some(&mut skills));
        assert_eq!(st.current_quest().map(|q| q.title), Some("Ore and Steel"));
        assert_eq!(st.heartwood_phase, QuestPhase::Active, "Heartwood progress stays separate");

        let saved = st.to_save();
        let mut restored = StartingQuestState::from_save(saved, None, None, None);
        restored.restore_heartwood(None, None, None, None);
        assert_eq!(restored.heartwood_phase, QuestPhase::Available, "older save has no Heartwood quest");
        assert_eq!(restored.quest_index, st.quest_index);
        assert_eq!(restored.phase, st.phase);

        let (phase, progress, tends, wards) = st.heartwood_to_save();
        let mut again = StartingQuestState::from_save(st.to_save(), None, None, None);
        again.restore_heartwood(phase, progress, tends, wards);
        assert_eq!(again.heartwood_phase, QuestPhase::Active);
    }

    #[test]
    fn qhw1_sanctuary_tend_does_not_credit_heartwood_on_return() {
        let mut st = StartingQuestState::default();
        st.accept_heartwood(2, 0).expect("accept in Heartwood");
        st.sync_heartwood_progress(true, 2, 0);
        assert_eq!(st.heartwood_progress, 0);

        // Leave to Sanctuary and tend a glow there. Global tends rises.
        st.sync_heartwood_progress(false, 2, 0);
        st.sync_heartwood_progress(false, 3, 0);
        assert_eq!(st.heartwood_progress, 0, "Sanctuary tend is not Heartwood progress");

        // Return to Heartwood. The Sanctuary tend must stay uncredited.
        st.sync_heartwood_progress(true, 3, 0);
        assert_eq!(st.heartwood_progress, 0);
        assert_eq!(st.heartwood_phase, QuestPhase::Active);
        assert_eq!(
            st.hud_tracker_line(PlaceId::Heartwood).as_deref(),
            Some("Check Heartwood relays (0/1)")
        );

        // A glow tend in Heartwood counts.
        st.sync_heartwood_progress(true, 4, 0);
        assert_eq!(st.heartwood_progress, 1);
        assert_eq!(st.heartwood_phase, QuestPhase::ReadyToTurnIn);
        let mut mats = Materials::default();
        let mut skills = SkillXp::default();
        let (done, _) = st.complete_heartwood(Some(&mut mats), Some(&mut skills)).expect("turn in");
        assert_eq!(done.title, "Heartwood Calibration");
        assert_eq!(st.heartwood_phase, QuestPhase::AllCompleted);
    }

    #[test]
    fn qhw1_ward_dress_reset_on_zone_exit_does_not_break_return_progress() {
        let mut st = StartingQuestState::default();
        st.accept_heartwood(0, 1).expect("accept");
        // First sync adopts the live ward count (accept passes wards as 0).
        st.sync_heartwood_progress(true, 0, 1);
        assert_eq!(st.heartwood_progress, 0);

        // Leaving Heartwood resets WardSession.dress tends to 0.
        st.sync_heartwood_progress(false, 0, 0);
        // Sanctuary glow tend while away.
        st.sync_heartwood_progress(false, 1, 0);
        // Return. Stale ward baseline must not swallow the next Heartwood ward,
        // and the Sanctuary tend must not complete the quest.
        st.sync_heartwood_progress(true, 1, 0);
        assert_eq!(st.heartwood_progress, 0);
        assert_eq!(st.heartwood_phase, QuestPhase::Active);

        st.sync_heartwood_progress(true, 1, 1);
        assert_eq!(st.heartwood_progress, 1);
        assert_eq!(st.heartwood_phase, QuestPhase::ReadyToTurnIn);
        let mut mats = Materials::default();
        let mut skills = SkillXp::default();
        st.complete_heartwood(Some(&mut mats), Some(&mut skills)).expect("turn in");
        assert_eq!(st.heartwood_phase, QuestPhase::AllCompleted);
    }

    fn qdp1_app(place: PlaceId) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(HexTravelState { current: place })
            .init_resource::<SoftPresence>()
            .init_resource::<PlayerInput>()
            .init_resource::<Materials>()
            .init_resource::<CraftedGear>()
            .init_resource::<SkillXp>()
            .add_plugins(StartingQuestsPlugin);
        app.update();
        app
    }

    #[test]
    fn qdp1_dominion_commander_spawns_clear_and_despawns_on_leaving() {
        let mut app = qdp1_app(PlaceId::Depths);
        let spots: Vec<Vec2> = {
            let mut q = app.world_mut().query::<(&DepthsQuestGiver, &Transform)>();
            q.iter(app.world()).map(|(_, tf)| tf.translation.xz()).collect()
        };
        assert_eq!(spots.len(), 1, "one Dominion Commander in Depths");
        let at = spots[0];
        assert!((at - Vec2::new(DEPTHS_QUEST_GIVER_SPOT[0], DEPTHS_QUEST_GIVER_SPOT[1])).length() < 1e-4);
        assert!(at.length() >= 3.2, "clear of spawn");
        for [x, z] in crate::depths_landing::VEIN_SPOTS {
            assert!(at.distance(Vec2::new(x, z)) >= crate::depths_landing::VEIN_USE_RADIUS + 0.6, "clear of lantern vein");
        }
        assert!(at.distance(Vec2::new(0.0, -7.4)) >= 2.2, "clear of Deep Lantern");
        for glow in [Vec2::new(3.6, 0.0), Vec2::new(-2.4, 3.1), Vec2::new(1.2, -3.4)] {
            assert!(at.distance(glow) >= 2.2, "clear of glow");
        }
        assert_eq!(app.world_mut().query::<&QuestGiver>().iter(app.world()).count(), 0);
        assert_eq!(app.world_mut().query::<&HeartwoodQuestGiver>().iter(app.world()).count(), 0);
        assert_eq!((depths_zone().giver_name, depths_zone().giver_title), ("Dominion Commander", "Dominion Tactician"));
        assert_eq!(depths_quest().title, "Iron Muster");
        assert_eq!(depths_quest().objective_label, "Claim Dominion relay issue");

        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary;
        app.update();
        assert_eq!(app.world_mut().query::<&DepthsQuestGiver>().iter(app.world()).count(), 0, "Dominion Commander despawns on leaving Depths");
        assert_eq!(app.world_mut().query::<&QuestGiver>().iter(app.world()).count(), 1);
    }

    #[test]
    fn qdp1_iron_muster_accept_progress_turn_in_pays_reward() {
        let mut st = StartingQuestState::default();
        let q = st.accept_depths(0, 0).expect("accept");
        assert_eq!(q.title, "Iron Muster");
        assert_eq!(q.lore, "Weakness is recycled. Report to the Abyssal Depths relay and claim your Dominion issue.");
        st.sync_depths_progress(true, 0, 0);
        assert_eq!(st.depths_progress, 0);
        st.sync_depths_progress(true, 1, 0);
        assert_eq!(st.depths_phase, QuestPhase::ReadyToTurnIn);
        let mut mats = Materials::default();
        let mut skills = SkillXp::default();
        let before_xp = skills.xp[COMBAT];
        let before_ore = mats.ore;
        let before_scrap = mats.scrap;
        let (done, _) = st.complete_depths(Some(&mut mats), Some(&mut skills)).expect("turn in");
        assert_eq!(done.title, "Iron Muster");
        assert_eq!(skills.xp[COMBAT], before_xp + 30);
        assert_eq!(mats.ore, before_ore + 1);
        assert_eq!(mats.scrap, before_scrap + 1);
        assert_eq!(st.depths_phase, QuestPhase::AllCompleted);
        assert_eq!(st.phase, QuestPhase::Available, "Sanctuary chain untouched");
        assert_eq!(st.heartwood_phase, QuestPhase::Available, "Heartwood quest untouched");
    }

    #[test]
    fn qdp1_outside_tend_does_not_credit_depths_on_return() {
        let mut st = StartingQuestState::default();
        st.accept_depths(2, 0).expect("accept in Depths");
        st.sync_depths_progress(true, 2, 0);
        st.sync_depths_progress(false, 2, 0);
        st.sync_depths_progress(false, 3, 0);
        assert_eq!(st.depths_progress, 0, "tend outside Depths is not credited");
        st.sync_depths_progress(true, 3, 0);
        assert_eq!(st.depths_progress, 0);
        assert_eq!(st.depths_phase, QuestPhase::Active);
        assert_eq!(
            st.hud_tracker_line(PlaceId::Depths).as_deref(),
            Some("Claim Dominion relay issue (0/1)")
        );
        st.sync_depths_progress(true, 4, 0);
        assert_eq!(st.depths_progress, 1);
        assert_eq!(st.depths_phase, QuestPhase::ReadyToTurnIn);
        let mut mats = Materials::default();
        let mut skills = SkillXp::default();
        st.complete_depths(Some(&mut mats), Some(&mut skills)).expect("turn in");
        assert_eq!(st.depths_phase, QuestPhase::AllCompleted);
    }

    #[test]
    fn qdp1_ward_dress_reset_on_zone_exit_does_not_break_return_progress() {
        let mut st = StartingQuestState::default();
        st.accept_depths(0, 1).expect("accept");
        st.sync_depths_progress(true, 0, 1);
        assert_eq!(st.depths_progress, 0);
        st.sync_depths_progress(false, 0, 0);
        st.sync_depths_progress(false, 1, 0);
        st.sync_depths_progress(true, 1, 0);
        assert_eq!(st.depths_progress, 0);
        assert_eq!(st.depths_phase, QuestPhase::Active);
        st.sync_depths_progress(true, 1, 1);
        assert_eq!(st.depths_progress, 1);
        assert_eq!(st.depths_phase, QuestPhase::ReadyToTurnIn);
    }

    #[test]
    fn qdp1_hud_tracker_and_other_chains_stay_intact() {
        let mut st = StartingQuestState::default();
        assert_eq!(
            st.hud_tracker_line(PlaceId::Depths).as_deref(),
            Some("Talk to Dominion Commander (!)")
        );
        st.accept_depths(0, 0);
        assert_eq!(
            st.hud_tracker_line(PlaceId::Depths).as_deref(),
            Some("Claim Dominion relay issue (0/1)")
        );
        st.sync_depths_progress(true, 0, 0);
        st.sync_depths_progress(true, 1, 0);
        assert_eq!(
            st.hud_tracker_line(PlaceId::Depths).as_deref(),
            Some("Return to Dominion Commander (?)")
        );
        assert_eq!(
            st.hud_tracker_line(PlaceId::Sanctuary).as_deref(),
            Some("Talk to Warden Vance (!)")
        );
        assert_eq!(
            st.hud_tracker_line(PlaceId::Heartwood).as_deref(),
            Some("Talk to Frame Steward (!)")
        );
        let mut mats = Materials::default();
        let mut skills = SkillXp::default();
        st.complete_depths(Some(&mut mats), Some(&mut skills));
        assert_eq!(st.hud_tracker_line(PlaceId::Depths), None);

        let saved = st.to_save();
        let mut restored = StartingQuestState::from_save(saved, None, None, None);
        restored.restore_depths(None, None, None, None);
        assert_eq!(restored.depths_phase, QuestPhase::Available, "older save has no Depths quest");
        let (phase, progress, tends, wards) = st.depths_to_save();
        let mut again = StartingQuestState::from_save(st.to_save(), None, None, None);
        again.restore_depths(phase, progress, tends, wards);
        assert_eq!(again.depths_phase, QuestPhase::AllCompleted);
        assert_eq!(again.heartwood_phase, QuestPhase::Available);
    }

    fn qdp1_live_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(HexTravelState { current: PlaceId::Depths })
            .init_resource::<SoftPresence>()
            .init_resource::<PlayerInput>()
            .init_resource::<Materials>()
            .init_resource::<CraftedGear>()
            .init_resource::<SkillXp>()
            .init_resource::<FirstHarvestEpiphany>()
            .insert_resource(crate::lived_hour_bind::LivedHourBind {
                hour: shared::climate_node::LivedHour::new_demo(),
                climate: shared::hex_travel::depths_stub_climate(),
                standing: shared::hex_travel::depths_stub_standing(),
                week: shared::week_audit::WeekAudit::default(),
                last_line: String::new(),
                guidance_hidden: false,
                focus_id: None,
                climate_slab: None,
            })
            .add_plugins(crate::depths_landing::DepthsLandingPlugin)
            .add_plugins(StartingQuestsPlugin);
        crate::test_env::single_thread(&mut app);
        app.update();
        app
    }

    fn qdp1_press_use(app: &mut App, x: f32, z: f32) {
        {
            let mut presence = app.world_mut().resource_mut::<SoftPresence>();
            presence.position = Vec3::new(x, 0.9, z);
        }
        app.world_mut().resource_mut::<PlayerInput>().interact = false;
        app.update();
        app.world_mut().resource_mut::<PlayerInput>().interact = true;
        app.update();
        app.world_mut().resource_mut::<PlayerInput>().interact = false;
        app.update();
    }

    #[test]
    fn qdp1_live_peace_node_tend_advances_iron_muster() {
        let dir = std::env::temp_dir().join(format!("powrush-qdp1-peace-{}-{:?}", std::process::id(), std::thread::current().id()));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);
        let _lock = crate::test_env::lock();
        let prev = std::env::var(shared::user_persist::USER_DIR_OVERRIDE_ENV).ok();
        std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, &dir);

        let mut app = qdp1_live_app();
        app.world_mut().resource_mut::<StartingQuestState>().accept_depths(0, 0).expect("accept");
        app.update();
        assert_eq!(app.world().resource::<StartingQuestState>().depths_progress, 0);
        assert_eq!(
            app.world().resource::<StartingQuestState>().hud_tracker_line(PlaceId::Depths).as_deref(),
            Some("Claim Dominion relay issue (0/1)")
        );

        qdp1_press_use(&mut app, 0.0, 1.1);
        assert!(app.world().resource::<crate::depths_landing::DepthsPeaceTend>().tends >= 1, "live Peace-node tend");
        let st = app.world().resource::<StartingQuestState>();
        assert_eq!(st.depths_progress, 1, "Peace-node tend advances Iron Muster");
        assert_eq!(st.depths_phase, QuestPhase::ReadyToTurnIn);
        assert_eq!(
            st.hud_tracker_line(PlaceId::Depths).as_deref(),
            Some("Return to Dominion Commander (?)")
        );
        let mut mats = Materials::default();
        let mut skills = SkillXp::default();
        let before_ore = mats.ore;
        app.world_mut().resource_mut::<StartingQuestState>().complete_depths(Some(&mut mats), Some(&mut skills)).expect("turn in");
        assert_eq!(mats.ore, before_ore + 1);
        assert_eq!(app.world().resource::<StartingQuestState>().depths_phase, QuestPhase::AllCompleted);

        match prev {
            Some(value) => std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, value),
            None => std::env::remove_var(shared::user_persist::USER_DIR_OVERRIDE_ENV),
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn qdp1_live_vein_tend_advances_iron_muster() {
        let dir = std::env::temp_dir().join(format!("powrush-qdp1-vein-{}-{:?}", std::process::id(), std::thread::current().id()));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);
        let _lock = crate::test_env::lock();
        let prev = std::env::var(shared::user_persist::USER_DIR_OVERRIDE_ENV).ok();
        std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, &dir);

        let mut app = qdp1_live_app();
        app.world_mut().resource_mut::<StartingQuestState>().accept_depths(0, 0).expect("accept");
        app.update();
        let [x, z] = crate::depths_landing::VEIN_SPOTS[0];
        qdp1_press_use(&mut app, x, z);
        assert!(app.world().resource::<crate::depths_landing::DepthsVeins>().stage() >= 1, "live vein tend");
        assert_eq!(app.world().resource::<crate::depths_landing::DepthsPeaceTend>().tends, 0, "vein owns the Use");
        let st = app.world().resource::<StartingQuestState>();
        assert_eq!(st.depths_progress, 1, "vein tend advances Iron Muster");
        assert_eq!(st.depths_phase, QuestPhase::ReadyToTurnIn);

        match prev {
            Some(value) => std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, value),
            None => std::env::remove_var(shared::user_persist::USER_DIR_OVERRIDE_ENV),
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn qdp1_live_leave_reset_does_not_credit_on_return() {
        let dir = std::env::temp_dir().join(format!("powrush-qdp1-leave-{}-{:?}", std::process::id(), std::thread::current().id()));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);
        let _lock = crate::test_env::lock();
        let prev = std::env::var(shared::user_persist::USER_DIR_OVERRIDE_ENV).ok();
        std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, &dir);

        let mut app = qdp1_live_app();
        // A Peace tend before accept must not be credited by the accept.
        qdp1_press_use(&mut app, 0.0, 1.1);
        assert!(app.world().resource::<crate::depths_landing::DepthsPeaceTend>().tends >= 1);
        app.world_mut().resource_mut::<StartingQuestState>().accept_depths(0, 0).expect("accept");
        app.update();
        app.update();
        assert_eq!(app.world().resource::<StartingQuestState>().depths_progress, 0, "pre-accept tend is not credited");

        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary;
        app.update();
        assert_eq!(app.world().resource::<crate::depths_landing::DepthsPeaceTend>().tends, 0, "leaving Depths resets Peace tends");
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Heartwood;
        app.update();
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Depths;
        app.update();
        app.update();
        let st = app.world().resource::<StartingQuestState>();
        assert_eq!(st.depths_progress, 0, "reset on exit is not progress on return");
        assert_eq!(st.depths_phase, QuestPhase::Active);

        qdp1_press_use(&mut app, 0.0, 1.1);
        let st = app.world().resource::<StartingQuestState>();
        assert_eq!(st.depths_progress, 1, "a new Depths tend after return completes the objective");
        assert_eq!(st.depths_phase, QuestPhase::ReadyToTurnIn);

        match prev {
            Some(value) => std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, value),
            None => std::env::remove_var(shared::user_persist::USER_DIR_OVERRIDE_ENV),
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn qdp1_depths_peace_flag_does_not_block_talk() {
        let mut app = qdp1_app(PlaceId::Depths);
        app.insert_resource(FirstHarvestEpiphany {
            depths_near: true,
            ..Default::default()
        });
        {
            let mut presence = app.world_mut().resource_mut::<SoftPresence>();
            presence.position = Vec3::new(DEPTHS_QUEST_GIVER_SPOT[0], 0.0, DEPTHS_QUEST_GIVER_SPOT[1] + 0.6);
        }
        app.world_mut().resource_mut::<PlayerInput>().interact = true;
        app.update();
        let st = app.world().resource::<StartingQuestState>();
        assert!(st.dialogue_open, "E opens Dominion Commander dialogue on the Depths Peace hex");
        assert!(st.depths_dialogue);
    }
}
