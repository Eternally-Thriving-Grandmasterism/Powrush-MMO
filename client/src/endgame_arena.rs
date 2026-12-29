//! ENDGAME-ARENA-1 — Playable 3D Instanced Expeditions & Weekly Guild War Stronghold Skirmishes.
//!
//! Launching an Instanced Expedition or Rally Assault from War & Endgame (=) no longer resolves
//! as instant menu text. Instead, once the player unlocks deployment (completing Warden Vance's
//! Sanctuary Muster or reaching Level 2 in any discipline), pressing Deploy closes the panel,
//! moves the player into the Sanctuary Prime encounter clearing, spawns 3D arena
//! boundary pylons and live targetable enemies/stronghold objectives, and displays a compact
//! Encounter Objective HUD.
//!
//! Victory rewards (+Reserve, +Temper Shard, +Salvage Crate, Cleared count, Stronghold Gate/Pillar
//! damage, War Points, Chronicle entry, and `powrush_endgame_loop.json` persistence) are paid ONLY
//! when all encounter targets are defeated in live combat. Retreating (via Esc or the Withdraw
//! button) despawns all encounter entities cleanly and returns the player to Sanctuary Prime
//! without paying victory rewards.
//!
//! Offline only. Zero network sockets or listeners. Online stays strictly grey.

use bevy::input::gamepad::GamepadRumbleRequest;
use bevy::prelude::*;
use bevy::ui::Pressed;

use crate::combat_core::{play_defeat, play_hit, play_hurt, wall_blocks, CombatState, HEALTH, HIT};
use crate::combat_text::{CombatTextEvent, CombatTextKind, CombatTextQueue};
use crate::endgame_loop::{EndgameState, ExpeditionId, StrongholdId};
use crate::first_harvest_epiphany::FirstHarvestEpiphany;
use crate::foe_body::{prowler_mesh, BODY_SEAT_Y};
use crate::forge::CraftedGear;
use crate::gear_power::active_strike_bonus_with_plus;
use crate::guild_group::GroupState;
use crate::harvest_feel::{rumble_harvest, SoftRbePool};
use crate::human_presence::{yaw_toward, HumanPresence, SoftPresence};
use crate::local_settings::MasterMuteGain;
use crate::loot_drops::FoundFinds;
use crate::loot_plus::LootPlusState;
use crate::skill_xp::{level_for_xp, SkillXp, COMBAT};
use crate::starting_quests::{QuestPhase, StartingQuestState};
use crate::terrain::terrace_height;
use crate::title_screen::LaunchDoor;
use crate::ui_kit;

// --- Constants -----------------------------------------------------------------------------------

/// Encounter clearing on the second terrace shelf (70-110 m) of Sanctuary Prime, south-east
/// past the moat (48-66 m): off the paved Sanctuary court (COURT_RADIUS 42 m) and clear of
/// court cobblestone, courtyard columns, trees and ground rings (Dec 20 t3387u instances /
/// shared areas and biome placement).
pub const ARENA_CENTER: [f32; 2] = [63.7, 51.6];
/// Player deployment spawn inside the south rim of the encounter clearing, facing North (-Z).
pub const ARENA_PLAYER_SPAWN: Vec3 = Vec3::new(63.7, 0.9, 55.1);
/// Default fallback return position in Sanctuary Prime if SoftPresence was absent.
pub const SANCTUARY_FALLBACK_RETURN: Vec3 = Vec3::new(0.0, 0.9, 0.0);
/// Hexagonal boundary pylon ring radius around `ARENA_CENTER`.
pub const ARENA_RADIUS: f32 = 7.5;
/// While an encounter is active the player stays inside the pylon ring, this far in from it.
pub const ARENA_BOUND_INSET: f32 = 0.6;
/// Radius of the dedicated encounter floor pad laid under the pylon ring.
pub const ARENA_FLOOR_RADIUS: f32 = ARENA_RADIUS + 0.9;

// Creature body and accent colours for every encounter archetype (look-card rule: never leaf,
// bark or green skin).
/// ARENA-ART-PASS-1: the Stavehold pack wears the yard Prowler's own tint (the same sRGB
/// value as the yard predator colour in `combat_core`), so arena Prowlers read as the same
/// canon creature instead of the red block builds PLAYTEST-JUDGE-1 flagged.
pub const ALPHA_PROWLER_BODY: Color = Color::srgb(0.22, 0.06, 0.34);
/// Heartwood stalkers: deep royal violet, never the leaf green they wore in r1.
pub const HEARTWOOD_PROWLER_BODY: Color = Color::srgb(0.40, 0.17, 0.64);
pub const SENTRY_HULL: Color = Color::srgb(0.36, 0.40, 0.48);
pub const SENTRY_CORE: Color = Color::srgb(0.98, 0.62, 0.16);
pub const STRONGHOLD_WARDEN_BODY: Color = Color::srgb(0.28, 0.14, 0.22);
pub const STRONGHOLD_PILLAR_CREST: Color = Color::srgb(0.90, 0.24, 0.26);
/// ARENA-ART-PASS-1: boundary standing stones and boulders, weathered terrace rock.
pub const ARENA_STONE: Color = Color::srgb(0.40, 0.41, 0.45);
/// ARENA-ART-PASS-1 r2: the encounter clearing floor is cool slate-indigo terrace stone
/// (was the flat obsidian-purple pad). Cool, never brown, beige, khaki or tan earth
/// (ART_BIBLE: no brown or beige earth). Used when the stone texture is not on disk.
pub const ARENA_FLOOR: Color = Color::srgb(0.30, 0.31, 0.40);
/// Cool slate fringe where the stone clearing meets the shelf grass (flat fallback).
pub const ARENA_FRINGE: Color = Color::srgb(0.27, 0.29, 0.38);
/// ARENA-ART-PASS-1 r2: cool grey stone texture for the clearing (mean sRGB about
/// 0.35, 0.35, 0.34), replacing the olive-khaki Ground037.
pub const ARENA_CLEARING_TEX: &str = "Rock050";
/// Cool tints multiplied over the clearing stone texture: fringe, skirt and spill, floor, worn centre.
pub const ARENA_FRINGE_TINT: Color = Color::srgb(0.70, 0.74, 0.98);
pub const ARENA_SKIRT_TINT: Color = Color::srgb(0.72, 0.76, 1.00);
pub const ARENA_FLOOR_TINT: Color = Color::srgb(0.78, 0.80, 1.00);
pub const ARENA_WORN_TINT: Color = Color::srgb(0.62, 0.64, 0.86);
/// Cool slate flagstones set into the clearing (flat fallback), and the tint over Rock022.
/// Worn stone centre of the clearing (flat fallback).
pub const ARENA_WORN: Color = Color::srgb(0.25, 0.26, 0.34);
pub const ARENA_SLAB: Color = Color::srgb(0.36, 0.37, 0.46);
pub const ARENA_SLAB_TINT: Color = Color::srgb(0.66, 0.70, 0.98);
/// ARENA-ART-PASS-1 r2: fallen logs and stumps in deep plum-wine yard wood
/// (living_ecology LOG_WOOD_SRGB), never bark-brown (ART_BIBLE: a wood prop is never
/// bark-brown). Flat colour, no bark texture.
pub const ARENA_LOG_WOOD: Color = Color::srgb(
    crate::living_ecology::LOG_WOOD_SRGB[0],
    crate::living_ecology::LOG_WOOD_SRGB[1],
    crate::living_ecology::LOG_WOOD_SRGB[2],
);
/// ARENA-ART-PASS-1 r3: outer radius and wobble of the feathered stone skirt.
/// Narrower than r2 (ARENA_FLOOR_RADIUS + 4.6, wobble 1.8) so the lair logs and stumps
/// fit on shelf grass beyond the stone while staying on the second terrace shelf.
pub const ARENA_SKIRT_OUTER: f32 = ARENA_FLOOR_RADIUS + 0.9;
pub const ARENA_SKIRT_WOBBLE: f32 = 0.8;
/// ARENA-ART-PASS-1 r3: Prowler-lair fallen logs (even k) and stumps (odd k) as
/// (angle, radius from ARENA_CENTER, yaw). Moved out from the r2 spots at radius
/// 7.5-7.9 on the stone, onto the shelf grass on the north side of the clearing,
/// between the north rim stones and standing stone. That grass band stays in the
/// default arena view; the east, west and south grass mostly falls into shadow or
/// past the frame edges. Each footprint stays off every stone surface and on the
/// second terrace shelf.
pub const LAIR_COVER_SPOTS: [(f32, f32, f32); 6] = [
    (3.90, 10.5, 0.0),
    (4.25, 10.15, 0.0),
    (4.60, 10.5, 0.0),
    (4.95, 10.15, 0.0),
    (5.28, 10.5, 0.0),
    (5.50, 10.2, 0.0),
];
/// Warm lantern glow on the boundary standing stones (expeditions).
pub const ARENA_LANTERN: Color = Color::srgb(0.98, 0.74, 0.36);
/// Threshold Sentry dark joint / frame tone.
pub const SENTRY_FRAME: Color = Color::srgb(0.20, 0.22, 0.27);
/// Player strike reach against live encounter targets (metres, XZ).
pub const ARENA_STRIKE_REACH: f32 = 4.8;
/// Distance within which alive encounter hostiles retaliate (metres, XZ).
pub const ARENA_RETALIATE_REACH: f32 = 4.4;
/// Seconds between hostile retaliation strikes.
pub const ARENA_RETALIATE_SECS: f32 = 2.6;
/// Base damage dealt by an encounter defender's retaliation strike.
pub const ARENA_RETALIATE_DMG: u32 = 6;
/// Seconds a hit-flash lasts on a struck encounter target.
pub const HIT_FLASH_SECS: f32 = 0.22;
/// Seconds the regal Victory Banner remains visible after returning to Sanctuary Prime.
pub const VICTORY_BANNER_SECS: f32 = 6.0;
/// Base aim-assist target ID for encounter targets (distinct from ID_PREDATOR=1, ID_DROID=2).
pub const ARENA_TARGET_ID_BASE: u64 = 100;

/// Canon progression lock banner shown to brand-new Level-1 recruits before Sanctuary Muster.
pub const DEPLOY_LOCK_BANNER: &str = "Complete Warden Vance's Sanctuary Muster or reach Level 2 to deploy on Expeditions and Stronghold Assaults.";

/// Button label shown while deployment is locked.
pub const LOCKED_BTN_LABEL: &str = "Locked · Muster or Lv 2";

// Palette matching War & Endgame obsidian-purple + regal gold UI.
const HUD_BG: Color = Color::srgba(0.050, 0.038, 0.105, 0.93);
const VICTORY_BG: Color = Color::srgba(0.085, 0.065, 0.030, 0.95);
const GOLD: Color = Color::srgb(0.88, 0.72, 0.34);
const GOLD_SOFT: Color = Color::srgb(0.96, 0.86, 0.56);
const ENEMY_RED: Color = Color::srgb(0.90, 0.30, 0.34);
const ENEMY_BG: Color = Color::srgb(0.28, 0.08, 0.10);
const TEXT_MAIN: Color = Color::srgb(0.95, 0.93, 0.99);
const TEXT_DIM: Color = Color::srgb(0.76, 0.72, 0.88);

// --- Progression Gate ----------------------------------------------------------------------------

/// True once the player has completed Warden Vance's opening Sanctuary Muster
/// (`sanctuary_lights`) OR reached Level 2 in any skill discipline.
pub fn endgame_deployment_unlocked(
    quests: Option<&StartingQuestState>,
    skills: Option<&SkillXp>,
) -> bool {
    let muster_done = quests.is_some_and(|q| {
        q.completed_ids.contains(&"sanctuary_lights")
            || q.quest_index >= 1
            || q.phase == QuestPhase::AllCompleted
    });
    let level_two = skills.is_some_and(|s| s.xp.iter().any(|&x| level_for_xp(x) >= 2));
    muster_done || level_two
}

// --- Encounter Data Model ------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArenaEncounterKind {
    Expedition(ExpeditionId),
    Stronghold(StrongholdId),
}

impl ArenaEncounterKind {
    pub fn title(self) -> &'static str {
        match self {
            Self::Expedition(id) => id.name(),
            Self::Stronghold(id) => id.name(),
        }
    }

    pub fn category_tag(self) -> &'static str {
        match self {
            Self::Expedition(_) => "EXPEDITION",
            Self::Stronghold(_) => "STRONGHOLD ASSAULT",
        }
    }

    pub fn objective_noun(self) -> &'static str {
        match self {
            Self::Expedition(ExpeditionId::StaveholdPackHunt) => "Packs Cleared",
            Self::Expedition(ExpeditionId::HeartwoodCanopyBreach) => "Prowlers Cleared",
            Self::Expedition(ExpeditionId::ThresholdSentryVault) => "Sentries Dismantled",
            Self::Stronghold(_) => "Objectives Breached",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArenaTargetArchetype {
    AlphaProwler,
    HeartwoodProwler,
    ThresholdSentry,
    StrongholdDefender,
    StrongholdPillar,
}

/// POWER-CELL-2: explicit allowlist mapping arena target archetypes to Power Cell roll sources.
/// Beasts (AlphaProwler, HeartwoodProwler) and StrongholdPillar objects are excluded.
pub const fn arena_target_power_cell_source(
    archetype: ArenaTargetArchetype,
) -> Option<shared::economy_intent::PowerCellSource> {
    match archetype {
        ArenaTargetArchetype::ThresholdSentry => {
            Some(shared::economy_intent::PowerCellSource::ArenaThresholdSentry)
        }
        ArenaTargetArchetype::StrongholdDefender => {
            Some(shared::economy_intent::PowerCellSource::ArenaRivalDefender)
        }
        ArenaTargetArchetype::AlphaProwler
        | ArenaTargetArchetype::HeartwoodProwler
        | ArenaTargetArchetype::StrongholdPillar => None,
    }
}

/// POWER-CELL-2: apply one arena target kill through shared economy intents if allowlisted.
/// Non-eligible targets return None and leave roll state and Materials untouched.
pub fn apply_arena_kill_power_cell_roll(
    archetype: ArenaTargetArchetype,
    materials: &mut crate::hunt_skin::Materials,
    rolls: &mut crate::hunt_skin::PowerCellRollState,
    world_seed: u64,
) -> Option<shared::economy_intent::PowerCellRollOutcome> {
    let source = arena_target_power_cell_source(archetype)?;
    Some(crate::hunt_skin::roll_power_cell_drop(
        materials,
        rolls,
        source,
        world_seed,
    ))
}

#[derive(Debug, Clone, PartialEq)]
pub struct ArenaTargetSpec {
    pub id: u64,
    pub name: &'static str,
    pub archetype: ArenaTargetArchetype,
    pub home: [f32; 2],
    pub max_hp: u32,
    pub hp: u32,
    pub scale: f32,
    pub hit_flash: f32,
    pub attack_timer: f32,
    /// HIT-XP-1 per-foe-life paid count for this target.
    pub xp_paid: u32,
}

impl ArenaTargetSpec {
    pub fn alive(&self) -> bool {
        self.hp > 0
    }
}

/// Builds the canonical 3-target live encounter roster for an Instanced Expedition or Stronghold.
pub fn build_encounter_targets(kind: ArenaEncounterKind) -> Vec<ArenaTargetSpec> {
    let [cx, cz] = ARENA_CENTER;
    match kind {
        ArenaEncounterKind::Expedition(ExpeditionId::StaveholdPackHunt) => vec![
            ArenaTargetSpec {
                id: ARENA_TARGET_ID_BASE,
                name: "Alpha Prowler",
                archetype: ArenaTargetArchetype::AlphaProwler,
                home: [cx, cz + 0.8],
                max_hp: 32,
                hp: 32,
                scale: 1.05,
                hit_flash: 0.0,
                attack_timer: 0.8,
                xp_paid: 0,
            },
            ArenaTargetSpec {
                id: ARENA_TARGET_ID_BASE + 1,
                name: "Stavehold Prowler",
                archetype: ArenaTargetArchetype::AlphaProwler,
                home: [cx - 2.3, cz - 0.8],
                max_hp: 32,
                hp: 32,
                scale: 1.0,
                hit_flash: 0.0,
                attack_timer: 1.4,
                xp_paid: 0,
            },
            ArenaTargetSpec {
                id: ARENA_TARGET_ID_BASE + 2,
                name: "Prowler Pack Leader",
                archetype: ArenaTargetArchetype::AlphaProwler,
                home: [cx + 2.3, cz - 0.8],
                max_hp: 40,
                hp: 40,
                scale: 1.24,
                hit_flash: 0.0,
                attack_timer: 0.2,
                xp_paid: 0,
            },
        ],
        ArenaEncounterKind::Expedition(ExpeditionId::HeartwoodCanopyBreach) => vec![
            ArenaTargetSpec {
                id: ARENA_TARGET_ID_BASE,
                name: "Heartwood Prowler",
                archetype: ArenaTargetArchetype::HeartwoodProwler,
                home: [cx, cz + 0.8],
                max_hp: 40,
                hp: 40,
                scale: 1.05,
                hit_flash: 0.0,
                attack_timer: 0.7,
                xp_paid: 0,
            },
            ArenaTargetSpec {
                id: ARENA_TARGET_ID_BASE + 1,
                name: "Heartwood Canopy Prowler",
                archetype: ArenaTargetArchetype::HeartwoodProwler,
                home: [cx - 2.3, cz - 0.8],
                max_hp: 40,
                hp: 40,
                scale: 1.05,
                hit_flash: 0.0,
                attack_timer: 1.3,
                xp_paid: 0,
            },
            ArenaTargetSpec {
                id: ARENA_TARGET_ID_BASE + 2,
                name: "Elder Heartwood Prowler",
                archetype: ArenaTargetArchetype::HeartwoodProwler,
                home: [cx + 2.3, cz - 0.8],
                max_hp: 48,
                hp: 48,
                scale: 1.30,
                hit_flash: 0.0,
                attack_timer: 0.3,
                xp_paid: 0,
            },
        ],
        ArenaEncounterKind::Expedition(ExpeditionId::ThresholdSentryVault) => vec![
            ArenaTargetSpec {
                id: ARENA_TARGET_ID_BASE,
                name: "Threshold Sentry",
                archetype: ArenaTargetArchetype::ThresholdSentry,
                home: [cx, cz + 0.8],
                max_hp: 48,
                hp: 48,
                scale: 1.0,
                hit_flash: 0.0,
                attack_timer: 0.8,
                xp_paid: 0,
            },
            ArenaTargetSpec {
                id: ARENA_TARGET_ID_BASE + 1,
                name: "Threshold Sentry Guard",
                archetype: ArenaTargetArchetype::ThresholdSentry,
                home: [cx - 2.3, cz - 0.8],
                max_hp: 48,
                hp: 48,
                scale: 1.0,
                hit_flash: 0.0,
                attack_timer: 1.5,
                xp_paid: 0,
            },
            ArenaTargetSpec {
                id: ARENA_TARGET_ID_BASE + 2,
                name: "Sentry Command Unit",
                archetype: ArenaTargetArchetype::ThresholdSentry,
                home: [cx + 2.3, cz - 0.8],
                max_hp: 56,
                hp: 56,
                scale: 1.26,
                hit_flash: 0.0,
                attack_timer: 0.2,
                xp_paid: 0,
            },
        ],
        ArenaEncounterKind::Stronghold(id) => {
            let (guard_name, pillar_name) = match id {
                StrongholdId::StaveholdGate => ("Rival Gate Warden", "Stavehold Gate Pillar"),
                StrongholdId::ThresholdRelayShelf => {
                    ("Rival Relay Guard", "Threshold Relay Pillar")
                }
                StrongholdId::CrystalSpiresCitadel => {
                    ("Rival Citadel Warden", "Crystal Spires Pillar")
                }
            };
            vec![
                ArenaTargetSpec {
                    id: ARENA_TARGET_ID_BASE,
                    name: guard_name,
                    archetype: ArenaTargetArchetype::StrongholdDefender,
                    home: [cx - 1.9, cz + 0.7],
                    max_hp: 32,
                    hp: 32,
                    scale: 1.05,
                    hit_flash: 0.0,
                    attack_timer: 0.8,
                    xp_paid: 0,
                },
                ArenaTargetSpec {
                    id: ARENA_TARGET_ID_BASE + 1,
                    name: guard_name,
                    archetype: ArenaTargetArchetype::StrongholdDefender,
                    home: [cx + 1.9, cz + 0.7],
                    max_hp: 32,
                    hp: 32,
                    scale: 1.05,
                    hit_flash: 0.0,
                    attack_timer: 1.5,
                    xp_paid: 0,
                },
                ArenaTargetSpec {
                    id: ARENA_TARGET_ID_BASE + 2,
                    name: pillar_name,
                    archetype: ArenaTargetArchetype::StrongholdPillar,
                    home: [cx, cz - 1.3],
                    max_hp: 48,
                    hp: 48,
                    scale: 1.2,
                    hit_flash: 0.0,
                    attack_timer: 0.0,
                    xp_paid: 0,
                },
            ]
        }
    }
}

#[derive(Debug, Clone)]
pub struct ActiveArenaEncounter {
    pub kind: ArenaEncounterKind,
    pub return_pos: Vec3,
    pub targets: Vec<ArenaTargetSpec>,
    pub elapsed_secs: f32,
}

impl ActiveArenaEncounter {
    pub fn total_targets(&self) -> usize {
        self.targets.len()
    }

    pub fn defeated_count(&self) -> usize {
        self.targets.iter().filter(|t| !t.alive()).count()
    }

    pub fn alive_count(&self) -> usize {
        self.targets.iter().filter(|t| t.alive()).count()
    }

    pub fn is_cleared(&self) -> bool {
        self.alive_count() == 0
    }

    /// Nearest alive target to `player_xz` (returns index and XZ distance).
    pub fn nearest_alive(&self, player_xz: Vec2) -> Option<(usize, f32)> {
        self.targets
            .iter()
            .enumerate()
            .filter(|(_, t)| t.alive())
            .map(|(i, t)| (i, player_xz.distance(Vec2::from_array(t.home))))
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// HUD progress summary line.
    pub fn progress_line(&self, player_xz: Vec2) -> String {
        let done = self.defeated_count();
        let total = self.total_targets();
        let noun = self.kind.objective_noun();
        if let Some((idx, _)) = self.nearest_alive(player_xz) {
            let t = &self.targets[idx];
            format!(
                "{done}/{total} {noun}  ·  Target: {} ({}/{} HP)",
                t.name, t.hp, t.max_hp
            )
        } else {
            format!("{done}/{total} {noun}  ·  Encounter Cleared!")
        }
    }
}

#[derive(Resource, Debug, Default, Clone)]
pub struct EndgameArenaState {
    pub active: Option<ActiveArenaEncounter>,
    pub victory_banner: Option<String>,
    pub victory_banner_secs: f32,
    pub pending_spawn: bool,
    pub pending_despawn: bool,
}

impl EndgameArenaState {
    pub fn is_active(&self) -> bool {
        self.active.is_some()
    }

    /// Starts a live 3D Instanced Expedition encounter without paying rewards yet.
    pub fn deploy_expedition(&mut self, id: ExpeditionId, return_pos: Vec3) -> bool {
        if self.active.is_some() {
            return false;
        }
        self.active = Some(ActiveArenaEncounter {
            kind: ArenaEncounterKind::Expedition(id),
            return_pos,
            targets: build_encounter_targets(ArenaEncounterKind::Expedition(id)),
            elapsed_secs: 0.0,
        });
        self.victory_banner = None;
        self.victory_banner_secs = 0.0;
        self.pending_spawn = true;
        self.pending_despawn = false;
        true
    }

    /// Starts a live 3D Weekly Guild War Stronghold Rally Assault skirmish without lowering
    /// stronghold gate/pillar integrity yet.
    pub fn deploy_stronghold(&mut self, id: StrongholdId, return_pos: Vec3) -> bool {
        if self.active.is_some() {
            return false;
        }
        self.active = Some(ActiveArenaEncounter {
            kind: ArenaEncounterKind::Stronghold(id),
            return_pos,
            targets: build_encounter_targets(ArenaEncounterKind::Stronghold(id)),
            elapsed_secs: 0.0,
        });
        self.victory_banner = None;
        self.victory_banner_secs = 0.0;
        self.pending_spawn = true;
        self.pending_despawn = false;
        true
    }

    /// Cancels the active encounter cleanly, returning the saved Sanctuary return position.
    pub fn cancel_active(&mut self) -> Option<(ArenaEncounterKind, Vec3)> {
        let enc = self.active.take()?;
        self.pending_spawn = false;
        self.pending_despawn = true;
        Some((enc.kind, enc.return_pos))
    }

    /// Alive target positions and IDs for Aim Assist integration.
    /// ENDGAME-ARENA-1: true while an encounter is active and a live target is within strike reach.
    pub fn target_in_strike_reach(&self, player_xz: Vec2) -> bool {
        self.active.as_ref().is_some_and(|enc| {
            enc.nearest_alive(player_xz)
                .is_some_and(|(_, dist)| dist <= ARENA_STRIKE_REACH)
        })
    }

    pub fn alive_aim_targets(&self) -> Vec<(u64, Vec2)> {
        let Some(enc) = self.active.as_ref() else {
            return Vec::new();
        };
        enc.targets
            .iter()
            .filter(|t| t.alive())
            .map(|t| (t.id, Vec2::from_array(t.home)))
            .collect()
    }
}

/// Pure teleport helper for moving `SoftPresence` cleanly without stale locomotion interpolation.
pub fn teleport_presence(presence: &mut SoftPresence, dest: Vec3) {
    presence.position = dest;
    presence.velocity = Vec3::ZERO;
    presence.grounded = true;
    presence.prev_tick = None;
    presence.curr_tick = None;
}

/// Clamps an XZ position inside the arena bound (ARENA_RADIUS - ARENA_BOUND_INSET).
pub fn clamp_to_arena(xz: Vec2) -> Vec2 {
    let center = Vec2::from_array(ARENA_CENTER);
    let limit = ARENA_RADIUS - ARENA_BOUND_INSET;
    let off = xz - center;
    let d = off.length();
    if d > limit && d > 0.0 {
        center + off / d * limit
    } else {
        xz
    }
}

/// Sherif 1b / 3c: one landed arena strike pays Combat hit XP through the shared HIT-XP-1 book
/// (per-foe cap, minute soft cap, daily paying-hit cap), and the blow that downs a target adds the
/// KILL-XP-1 bonus when that blow itself paid hit XP. Returns the Combat XP gained.
pub fn pay_arena_strike_xp(
    combat: &mut CombatState,
    skills: &mut SkillXp,
    foe_paid: &mut u32,
    hit: &ArenaStrikeHit,
    now: f64,
    tier: crate::difficulty::DifficultyTier,
    row: Option<crate::run_ledger::RunRow>,
) -> u32 {
    let ArenaStrikeHit {
        dealt,
        max_hp,
        killed,
        ..
    } = *hit;
    let worth = crate::hit_xp::foe_worth(max_hp);
    let before = skills.xp[COMBAT];
    let day_before = skills.combat_day_hits;
    if skills.combat_day_hits < crate::skill_xp::COMBAT_PAYING_HITS_PER_DAY {
        let hit = crate::hit_xp::FoeHit {
            kind: crate::hit_xp::FoeKind::Hostile,
            dealt,
            max: max_hp,
            worth,
            full_regen: false,
            leashing: false,
        };
        let base = combat.hit_xp.pay_on(foe_paid, hit, now);
        if base > 0 {
            skills.combat_day_hits += 1;
            skills.gain(
                COMBAT,
                crate::run_ledger::premium_paid(
                    tier,
                    base,
                    row,
                    crate::run_ledger::SKILL_PREMIUM_LIVE,
                ),
            );
        }
    }
    let paid_kill = killed && skills.combat_day_hits > day_before;
    crate::combat_core::kill_bonus_paid(skills, paid_kill, worth, tier, row);
    skills.xp[COMBAT].saturating_sub(before)
}

/// Keeps the player inside the pylon ring while an encounter is active.
fn arena_bound_player(
    arena: Res<EndgameArenaState>,
    door: Option<Res<LaunchDoor>>,
    presence: Option<ResMut<SoftPresence>>,
) {
    if !arena.is_active() || door.as_deref().is_some_and(|d| *d != LaunchDoor::InYard) {
        return;
    }
    let Some(mut p) = presence else {
        return;
    };
    let xz = Vec2::new(p.position.x, p.position.z);
    let at = clamp_to_arena(xz);
    if at != xz {
        let n = (xz - at).normalize_or_zero();
        p.position.x = at.x;
        p.position.z = at.y;
        let out = p.velocity.x * n.x + p.velocity.z * n.y;
        if out > 0.0 {
            p.velocity.x -= out * n.x;
            p.velocity.z -= out * n.y;
        }
    }
}

/// Result of one landed player strike inside an active arena encounter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArenaStrikeHit {
    pub name: &'static str,
    pub rem_hp: u32,
    pub max_hp: u32,
    pub home: [f32; 2],
    pub killed: bool,
    pub cleared: bool,
    pub index: usize,
    pub dealt: u32,
}

/// Applies one player combat strike against the active encounter.
pub fn apply_arena_strike(
    enc: &mut ActiveArenaEncounter,
    player_xz: Vec2,
    dmg: u32,
) -> Option<ArenaStrikeHit> {
    let (idx, dist) = enc.nearest_alive(player_xz)?;
    if dist > ARENA_STRIKE_REACH {
        return None;
    }
    let t = &mut enc.targets[idx];
    let dealt = dmg.max(1);
    t.hp = t.hp.saturating_sub(dealt);
    t.hit_flash = HIT_FLASH_SECS;
    let killed = t.hp == 0;
    let out = ArenaStrikeHit {
        name: t.name,
        rem_hp: t.hp,
        max_hp: t.max_hp,
        home: t.home,
        killed,
        cleared: enc.is_cleared(),
        index: idx,
        dealt,
    };
    Some(out)
}

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Retreats cleanly from the active encounter back to Sanctuary Prime without paying rewards.
pub fn perform_retreat(
    arena: &mut EndgameArenaState,
    endgame: &mut EndgameState,
    presence: Option<&mut SoftPresence>,
    combat: Option<&mut CombatState>,
    epi: Option<&mut FirstHarvestEpiphany>,
    now_secs: f64,
    forced: bool,
) -> bool {
    let Some((kind, return_pos)) = arena.cancel_active() else {
        return false;
    };
    if let Some(p) = presence {
        teleport_presence(p, return_pos);
    }
    if let Some(c) = combat {
        c.player_taken = 0;
    }
    let msg = if forced {
        format!(
            "Forced to withdraw from {} — regroup at Sanctuary Prime.",
            kind.title()
        )
    } else {
        format!("Withdrew from {} to Sanctuary Prime.", kind.title())
    };
    endgame.notice = msg.clone();
    if let Some(e) = epi {
        e.pulse_line = msg;
        e.pulse_until = now_secs + 4.0;
    }
    true
}

// --- 3D World & HUD Marker Components ------------------------------------------------------------

/// Every 3D entity spawned for an active encounter carries this marker for atomic despawn.
#[derive(Component)]
pub struct ArenaWorldEntity;

#[derive(Component)]
pub struct ArenaTargetRoot {
    pub id: u64,
    pub base_scale: f32,
}

#[derive(Component)]
pub struct ArenaTargetHpFill {
    pub id: u64,
    pub full_width: f32,
}

#[derive(Component)]
pub struct ArenaHudRoot;

#[derive(Component)]
struct ArenaHudTitle;

#[derive(Component)]
struct ArenaHudProgress;

#[derive(Component)]
struct ArenaHudControls;

#[derive(Component)]
pub struct ArenaWithdrawBtn;

#[derive(Component)]
pub struct ArenaVictoryRoot;

#[derive(Component)]
struct ArenaVictoryText;

// --- HUD Spawning --------------------------------------------------------------------------------

fn spawn_arena_hud(mut commands: Commands) {
    // Active Encounter Objective HUD (top-center, compact, regal obsidian + gold)
    commands
        .spawn((
            ArenaHudRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(14.0),
                left: Val::Percent(40.0),
                margin: UiRect::left(Val::Px(-250.0)),
                width: Val::Px(500.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                row_gap: Val::Px(4.0),
                border: UiRect::all(Val::Px(2.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(HUD_BG),
            BorderColor::all(GOLD),
            GlobalZIndex(75),
            Visibility::Hidden,
        ))
        .with_children(|hud| {
            hud.spawn((Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            },))
                .with_children(|row| {
                    row.spawn((
                        ArenaHudTitle,
                        Text::new("EXPEDITION · Stavehold Pack Hunt"),
                        ui_kit::font(15.0),
                        TextColor(GOLD_SOFT),
                    ));
                    row.spawn((
                        ArenaWithdrawBtn,
                        bevy::ui_widgets::Button,
                        Node {
                            padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(5.0)),
                            ..default()
                        },
                        BackgroundColor(ENEMY_BG),
                        BorderColor::all(ENEMY_RED),
                    ))
                    .with_children(|btn| {
                        btn.spawn((
                            Text::new("Withdraw [Esc]"),
                            ui_kit::font(12.0),
                            TextColor(TEXT_MAIN),
                        ));
                    });
                });

            hud.spawn((
                ArenaHudProgress,
                Text::new("0/3 Packs Cleared"),
                ui_kit::font(13.5),
                TextColor(TEXT_MAIN),
            ));
            hud.spawn((
                ArenaHudControls,
                Text::new("[1 / Click] Strike  ·  [WASD] Move  ·  [Esc] Withdraw to Sanctuary"),
                ui_kit::font(11.5),
                TextColor(TEXT_DIM),
            ));
        });

    // Post-Victory Banner (top-center gold celebration bar)
    commands
        .spawn((
            ArenaVictoryRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(16.0),
                left: Val::Percent(40.0),
                margin: UiRect::left(Val::Px(-250.0)),
                width: Val::Px(500.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::axes(Val::Px(16.0), Val::Px(10.0)),
                border: UiRect::all(Val::Px(2.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(VICTORY_BG),
            BorderColor::all(GOLD),
            GlobalZIndex(76),
            Visibility::Hidden,
        ))
        .with_children(|v| {
            v.spawn((
                ArenaVictoryText,
                Text::new(""),
                ui_kit::font(14.5),
                TextColor(GOLD_SOFT),
            ));
        });
}


/// ARENA-ART-PASS-1 r2: a feathered skirt around the clearing. Inner edge sits inside the
/// stone floor (alpha 1), outer edge fades to alpha 0 out on the shelf grass, with a
/// wobbling outer radius, so the clearing rim dissolves into the terrace instead of a hard
/// disc edge. Vertex colours carry the fade.
pub fn clearing_skirt_mesh(inner: f32, outer: f32, wobble: f32, seed: u32) -> Mesh {
    const SEG: usize = 128;
    let h = |k: u32| -> f32 {
        let mut x = k.wrapping_mul(0x9E37_79B1) ^ seed.wrapping_mul(0x85EB_CA6B);
        x ^= x >> 15;
        x = x.wrapping_mul(0x2C1B_3C6D);
        x ^= x >> 12;
        (x & 0xFFFF) as f32 / 65535.0
    };
    let wob = |a: f32| -> f32 {
        let mut w = 0.0;
        for (k, f) in [(1u32, 2.0f32), (2, 5.0), (3, 9.0), (4, 14.0)] {
            w += (a * f + h(k) * std::f32::consts::TAU).sin() / (k as f32).sqrt();
        }
        (w / 2.2).clamp(-1.0, 1.0)
    };
    let mut pos: Vec<[f32; 3]> = Vec::new();
    let mut uv: Vec<[f32; 2]> = Vec::new();
    let mut nrm: Vec<[f32; 3]> = Vec::new();
    let mut col: Vec<[f32; 4]> = Vec::new();
    for i in 0..=SEG {
        let a = i as f32 / SEG as f32 * std::f32::consts::TAU;
        let ro = outer + wobble * wob(a);
        let ri = inner + 0.25 * wob(a + 1.3);
        for (r, alpha) in [(ri, 1.0f32), (ro, 0.0f32)] {
            let (x, z) = (r * a.cos(), r * a.sin());
            pos.push([x, 0.0, z]);
            uv.push([x, z]);
            nrm.push([0.0, 1.0, 0.0]);
            col.push([1.0, 1.0, 1.0, alpha]);
        }
    }
    let mut idx: Vec<u32> = Vec::new();
    for i in 0..SEG as u32 {
        let (i0, o0, i1, o1) = (2 * i, 2 * i + 1, 2 * i + 2, 2 * i + 3);
        idx.extend_from_slice(&[i0, i1, o0, i1, o1, o0]);
    }
    let mut mesh = Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nrm);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
    mesh.insert_indices(bevy::mesh::Indices::U32(idx));
    mesh
}

/// ARENA-ART-PASS-1: a flat, irregular ground patch (triangle fan) whose rim radius wobbles
/// between `radius - wobble` and `radius`, so the clearing edge never reads as a hard disc.
/// Planar UVs (1 unit = 1 m) so a tiled ground texture shows its grain. Top faces +Y.
pub fn clearing_patch_mesh(radius: f32, wobble: f32, seed: u32) -> Mesh {
    const SEG: usize = 96;
    let h = |i: usize, k: u32| -> f32 {
        let mut x = (i as u32).wrapping_mul(0x9E37_79B1) ^ seed.wrapping_mul(0x85EB_CA6B) ^ k.wrapping_mul(0xC2B2_AE35);
        x ^= x >> 15;
        x = x.wrapping_mul(0x2C1B_3C6D);
        x ^= x >> 12;
        (x & 0xFFFF) as f32 / 65535.0
    };
    // Smooth low-frequency wobble from a few harmonics with seeded phases.
    let rim = |a: f32| -> f32 {
        let mut w = 0.0;
        for (k, f) in [(1u32, 3.0f32), (2, 5.0), (3, 8.0), (4, 13.0)] {
            w += (a * f + h(k as usize, 7) * std::f32::consts::TAU).sin() / (k as f32).sqrt();
        }
        radius - wobble * (0.5 - 0.5 * (w / 2.2).clamp(-1.0, 1.0))
    };
    let mut pos: Vec<[f32; 3]> = vec![[0.0, 0.0, 0.0]];
    let mut uv: Vec<[f32; 2]> = vec![[0.0, 0.0]];
    let mut nrm: Vec<[f32; 3]> = vec![[0.0, 1.0, 0.0]];
    for i in 0..SEG {
        let a = i as f32 / SEG as f32 * std::f32::consts::TAU;
        let r = rim(a);
        let (x, z) = (r * a.cos(), r * a.sin());
        pos.push([x, 0.0, z]);
        uv.push([x, z]);
        nrm.push([0.0, 1.0, 0.0]);
    }
    let mut idx: Vec<u32> = Vec::new();
    for i in 0..SEG {
        let b = 1 + i as u32;
        let c = 1 + ((i + 1) % SEG) as u32;
        // Winding so the face points up.
        idx.extend_from_slice(&[0, c, b]);
    }
    let mut mesh = Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nrm);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    mesh.insert_indices(bevy::mesh::Indices::U32(idx));
    mesh
}

// --- 3D Arena World Spawning & Despawning --------------------------------------------------------

fn spawn_arena_world_entities(
    mut commands: Commands,
    mut arena: ResMut<EndgameArenaState>,
    existing: Query<Entity, With<ArenaWorldEntity>>,
    mut meshes: Option<ResMut<Assets<Mesh>>>,
    mut materials: Option<ResMut<Assets<StandardMaterial>>>,
    assets: Option<Res<AssetServer>>,
    mut tex_cache: Option<ResMut<crate::climate_plane::AmbientcgTexCache>>,
) {
    if arena.pending_despawn {
        for e in &existing {
            commands.entity(e).despawn();
        }
        arena.pending_despawn = false;
    }

    if !arena.pending_spawn {
        return;
    }
    arena.pending_spawn = false;

    // Clear any leftover world entities before spawning fresh ones.
    for e in &existing {
        commands.entity(e).despawn();
    }

    let Some(enc) = arena.active.as_ref() else {
        return;
    };
    let (Some(meshes), Some(materials)) = (meshes.as_deref_mut(), materials.as_deref_mut()) else {
        // Minimal headless test harnesses without Render/AssetPlugin still run logic cleanly.
        return;
    };

    let [cx, cz] = ARENA_CENTER;
    let is_stronghold = matches!(enc.kind, ArenaEncounterKind::Stronghold(_));

    // Materials for arena boundary framing
    let stone_mat = materials.add(StandardMaterial {
        base_color: ARENA_STONE,
        perceptual_roughness: 0.85,
        ..default()
    });
    // ARENA-ART-PASS-1: dressed terrace clearing instead of the flat purple pad.
    // Three irregular, textured ground patches blend the clearing into the shelf: a cool slate
    // fringe, slate-indigo stone floor, and worn stone in the middle. All stay
    // inside ARENA_FLOOR_RADIUS (the hard-surface clearance that keeps grass and foliage
    // off the clearing).
    let floor_y = terrace_height(cx, cz);
    // Feathered skirt: cool slate stone fading out over the shelf grass. r3: the skirt
    // ends sooner, so the Prowler-lair logs and stumps fit on shelf grass beyond it.
    let skirt_mesh = meshes.add(clearing_skirt_mesh(
        ARENA_FLOOR_RADIUS - 2.6,
        ARENA_SKIRT_OUTER,
        ARENA_SKIRT_WOBBLE,
        5,
    ));
    let mut skirt_mat = crate::climate_plane::ambientcg_tiled_pbr(
        ARENA_FRINGE,
        0.95,
        ARENA_CLEARING_TEX,
        Vec2::splat(0.45),
        false,
        assets.as_deref(),
        tex_cache.as_deref_mut(),
    );
    if skirt_mat.base_color_texture.is_some() {
        skirt_mat.base_color = ARENA_SKIRT_TINT;
    }
    skirt_mat.alpha_mode = AlphaMode::Blend;
    let skirt_mat = materials.add(skirt_mat);
    commands.spawn((
        ArenaWorldEntity,
        Mesh3d(skirt_mesh),
        MeshMaterial3d(skirt_mat),
        Transform::from_xyz(cx, floor_y + 0.008, cz),
    ));
    // Worn-stone spill patches: small faded cool stone patches scattered just outside the
    // rim at uneven distances, so the transition reads as worn stone spreading onto the shelf.
    let spill_mesh = meshes.add(clearing_skirt_mesh(0.05, 1.0, 0.35, 9));
    let mut spill_mat = crate::climate_plane::ambientcg_tiled_pbr(
        ARENA_FRINGE,
        0.95,
        ARENA_CLEARING_TEX,
        Vec2::splat(0.45),
        false,
        assets.as_deref(),
        tex_cache.as_deref_mut(),
    );
    if spill_mat.base_color_texture.is_some() {
        spill_mat.base_color = ARENA_SKIRT_TINT;
    }
    spill_mat.alpha_mode = AlphaMode::Blend;
    let spill_mat = materials.add(spill_mat);
    for i in 0..18u32 {
        let f = |k: u32| -> f32 {
            let mut x = (i + 1).wrapping_mul(0x9E37_79B1) ^ k.wrapping_mul(0x85EB_CA6B);
            x ^= x >> 15;
            x = x.wrapping_mul(0x2C1B_3C6D);
            x ^= x >> 12;
            (x & 0xFFFF) as f32 / 65535.0
        };
        let a = (i as f32 + 0.5 * f(1)) / 18.0 * std::f32::consts::TAU;
        let rr = ARENA_FLOOR_RADIUS - 0.6 + 0.6 * f(2);
        let sx = cx + rr * a.cos();
        let sz = cz + rr * a.sin();
        let sy = terrace_height(sx, sz);
        let sc = 0.6 + 0.45 * f(3);
        commands.spawn((
            ArenaWorldEntity,
            Mesh3d(spill_mesh.clone()),
            MeshMaterial3d(spill_mat.clone()),
            Transform::from_xyz(sx, sy + 0.006, sz)
                .with_rotation(Quat::from_rotation_y(f(4) * std::f32::consts::TAU))
                .with_scale(Vec3::new(sc, 1.0, sc * (0.7 + 0.5 * f(5)))),
        ));
    }
    let fringe_mesh = meshes.add(clearing_patch_mesh(ARENA_FLOOR_RADIUS, 1.2, 11));
    let mut fringe_mat = crate::climate_plane::ambientcg_tiled_pbr(
        ARENA_FRINGE,
        0.95,
        ARENA_CLEARING_TEX,
        Vec2::splat(0.45),
        false,
        assets.as_deref(),
        tex_cache.as_deref_mut(),
    );
    if fringe_mat.base_color_texture.is_some() {
        fringe_mat.base_color = ARENA_FRINGE_TINT;
    }
    let fringe_mat = materials.add(fringe_mat);
    commands.spawn((
        ArenaWorldEntity,
        Mesh3d(fringe_mesh),
        MeshMaterial3d(fringe_mat),
        Transform::from_xyz(cx, floor_y + 0.015, cz),
    ));
    let floor_mesh = meshes.add(clearing_patch_mesh(ARENA_FLOOR_RADIUS - 0.9, 1.4, 23));
    let mut floor_mat = crate::climate_plane::ambientcg_tiled_pbr(
        ARENA_FLOOR,
        0.95,
        ARENA_CLEARING_TEX,
        Vec2::splat(0.55),
        false,
        assets.as_deref(),
        tex_cache.as_deref_mut(),
    );
    if floor_mat.base_color_texture.is_some() {
        floor_mat.base_color = ARENA_FLOOR_TINT;
    }
    let floor_mat = materials.add(floor_mat);
    commands.spawn((
        ArenaWorldEntity,
        Mesh3d(floor_mesh),
        MeshMaterial3d(floor_mat),
        Transform::from_xyz(cx, floor_y + 0.03, cz),
    ));
    let worn_mesh = meshes.add(clearing_patch_mesh(ARENA_FLOOR_RADIUS - 3.6, 1.3, 37));
    let mut worn_mat = crate::climate_plane::ambientcg_tiled_pbr(
        ARENA_WORN,
        0.95,
        ARENA_CLEARING_TEX,
        Vec2::splat(0.35),
        false,
        assets.as_deref(),
        tex_cache.as_deref_mut(),
    );
    if worn_mat.base_color_texture.is_some() {
        worn_mat.base_color = ARENA_WORN_TINT;
    }
    let worn_mat = materials.add(worn_mat);
    commands.spawn((
        ArenaWorldEntity,
        Mesh3d(worn_mesh),
        MeshMaterial3d(worn_mat),
        Transform::from_xyz(cx + 0.3, floor_y + 0.042, cz - 0.2),
    ));

    // Scattered worn flagstones set into the cool stone floor (flat, never walk blockers).
    let slab_mesh = meshes.add(crate::prop_shapes::step_stone_mesh(0.62, 0.07));
    // r2: cool slate flagstones (were warm grey-brown in the live stills).
    let mut slab_mat = crate::climate_plane::ambientcg_tiled_pbr(
        ARENA_SLAB,
        0.9,
        "Rock022",
        Vec2::splat(0.8),
        true,
        assets.as_deref(),
        tex_cache.as_deref_mut(),
    );
    if slab_mat.base_color_texture.is_some() {
        slab_mat.base_color = ARENA_SLAB_TINT;
    }
    let slab_mat = materials.add(slab_mat);
    for i in 0..14 {
        let a = (i as f32) * 2.399_963_2;
        let rr = 1.4 + 5.4 * ((i as f32 * 0.37) % 1.0);
        let sx = cx + rr * a.cos();
        let sz = cz + rr * a.sin();
        commands.spawn((
            ArenaWorldEntity,
            Mesh3d(slab_mesh.clone()),
            MeshMaterial3d(slab_mat.clone()),
            Transform::from_xyz(sx, floor_y + 0.046, sz)
                .with_rotation(Quat::from_rotation_y(a * 1.7))
                .with_scale(Vec3::new(
                    1.0 + 0.3 * ((i % 3) as f32),
                    1.0,
                    0.85 + 0.2 * ((i % 2) as f32),
                )),
        ));
    }

    // Rim cover: terrace boulders and flat stones straddling the clearing edge, breaking the
    // disc outline into the surrounding shelf. Stones only, no foliage.
    let rim_rock = meshes.add(crate::prop_shapes::rock_mesh(0.5));
    let rim_flat = meshes.add(crate::prop_shapes::step_stone_mesh(0.55, 0.12));
    let rim_rock_mat = materials.add(crate::climate_plane::ambientcg_tiled_pbr(
        Color::srgb(0.36, 0.36, 0.37),
        0.95,
        "Rock022",
        Vec2::ONE,
        false,
        assets.as_deref(),
        tex_cache.as_deref_mut(),
    ));
    for i in 0..22 {
        let a = (i as f32) * std::f32::consts::TAU / 22.0 + 0.13 * ((i * 7) % 5) as f32;
        // Keep clear of the six standing stones.
        let near_pylon = (0..6).any(|k| {
            let pa = k as f32 * std::f32::consts::TAU / 6.0 + std::f32::consts::FRAC_PI_6;
            let d = (a - pa).rem_euclid(std::f32::consts::TAU);
            d.min(std::f32::consts::TAU - d) < 0.16
        });
        if near_pylon {
            continue;
        }
        let rr = ARENA_FLOOR_RADIUS - 0.35 + 0.9 * ((i * 3) % 4) as f32 / 3.0;
        let rx = cx + rr * a.cos();
        let rz = cz + rr * a.sin();
        let ry = terrace_height(rx, rz);
        let flat = i % 3 == 1;
        let sc = 0.55 + 0.5 * ((i * 5) % 4) as f32 / 3.0;
        commands.spawn((
            ArenaWorldEntity,
            Mesh3d(if flat { rim_flat.clone() } else { rim_rock.clone() }),
            MeshMaterial3d(rim_rock_mat.clone()),
            Transform::from_xyz(rx, ry, rz)
                .with_rotation(Quat::from_rotation_y(a * 2.3))
                .with_scale(if flat {
                    Vec3::new(sc * 1.3, 1.0, sc)
                } else {
                    Vec3::new(sc, sc * 0.55, sc * 0.85)
                }),
        ));
    }

    // Encounter cover, by encounter: weathered fallen logs where the Prowler packs lair,
    // and broken hull plates and scrap where the Threshold Sentry vault was breached.
    // r3 (Core RETURN): the Prowler-lair fallen logs and stumps sit on the shelf grass
    // beyond every stone clearing surface (floor, fringe, skirt, spill, flagstones, rim
    // stones, standing stones and plinths), never on the cool stone clearing
    // (WORLD_BIOMES_INSTANCES_AND_WARS.md section 6, t3543u), and never carry foliage.
    // The Threshold Sentry vault's hull plates and scrap are metal and keep their spots.
    // Visual only: no colliders, so deploy, bounds and reach are unchanged.
    let log_mesh = meshes.add({
        let mut m = crate::vegetation::log_mesh(8);
        m.translate_by(Vec3::new(0.0, -1.1, 0.0));
        m
    });
    // r2: plum-wine yard wood, flat; Bark012 read tan in the live stills.
    let log_mat = materials.add(StandardMaterial {
        base_color: ARENA_LOG_WOOD,
        perceptual_roughness: 0.85,
        ..default()
    });
    let stump_mesh = meshes.add(Cylinder::new(0.34, 0.55));
    let plate_mesh = meshes.add(Cuboid::new(0.9, 0.08, 0.62));
    let scrap_mesh = meshes.add(crate::prop_shapes::rock_mesh(0.32));
    let hull_mat = materials.add(StandardMaterial {
        base_color: SENTRY_HULL,
        metallic: 0.55,
        perceptual_roughness: 0.5,
        ..default()
    });
    let sentry_encounter = matches!(
        enc.kind,
        ArenaEncounterKind::Expedition(ExpeditionId::ThresholdSentryVault)
    );
    let cover_spots: [(f32, f32, f32); 6] = [
        (0.95, 7.6, 0.4),
        (1.95, 7.9, 1.9),
        (2.95, 7.5, 0.9),
        (4.05, 7.8, 2.6),
        (5.05, 7.6, 1.2),
        (6.00, 7.9, 0.2),
    ];
    for (k, (a, rr, yaw)) in cover_spots.into_iter().enumerate() {
        let (a, rr, yaw) = if sentry_encounter {
            (a, rr, yaw)
        } else {
            LAIR_COVER_SPOTS[k]
        };
        let x = cx + rr * a.cos();
        let z = cz + rr * a.sin();
        let y = terrace_height(x, z);
        if sentry_encounter {
            if k % 2 == 0 {
                commands.spawn((
                    ArenaWorldEntity,
                    Mesh3d(plate_mesh.clone()),
                    MeshMaterial3d(hull_mat.clone()),
                    Transform::from_xyz(x, y + 0.06, z)
                        .with_scale(Vec3::splat(1.4))
                        .with_rotation(
                            Quat::from_rotation_y(yaw)
                                * Quat::from_rotation_z(0.10)
                                * Quat::from_rotation_x(0.06),
                        ),
                ));
            } else {
                for (j, (dx, dz, sc)) in
                    [(0.0f32, 0.0f32, 1.0f32), (0.45, 0.25, 0.7), (-0.35, 0.3, 0.55)]
                        .into_iter()
                        .enumerate()
                {
                    commands.spawn((
                        ArenaWorldEntity,
                        Mesh3d(scrap_mesh.clone()),
                        MeshMaterial3d(hull_mat.clone()),
                        Transform::from_xyz(x + dx, y, z + dz)
                            .with_scale(Vec3::new(sc, sc * 0.6, sc))
                            .with_rotation(Quat::from_rotation_y(yaw + j as f32)),
                    ));
                }
            }
        } else if k % 2 == 0 {
            // r3: lay the log along the clearing rim (tangent), so it stays close to
            // the stone edge on shelf grass and reads from the arena camera.
            let log_yaw = std::f32::consts::FRAC_PI_2 - a;
            commands.spawn((
                ArenaWorldEntity,
                Mesh3d(log_mesh.clone()),
                MeshMaterial3d(log_mat.clone()),
                Transform::from_xyz(x, y + 0.36, z)
                    .with_scale(Vec3::new(1.5, 1.25, 1.5))
                    .with_rotation(
                    Quat::from_rotation_y(log_yaw)
                        * Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
                ),
            ));
        } else {
            commands.spawn((
                ArenaWorldEntity,
                Mesh3d(stump_mesh.clone()),
                MeshMaterial3d(log_mat.clone()),
                Transform::from_xyz(x, y + 0.40, z).with_scale(Vec3::new(1.5, 1.45, 1.5)),
            ));
        }
    }

    // 6 boundary standing stones (weathered terrace rock) with a small lantern cap,
    // boulders at their feet, and flat boundary stones between them.
    let plinth_mesh = meshes.add(crate::prop_shapes::octagonal_plinth_mesh(0.62, 0.40, 0.08));
    let shaft_mesh = meshes.add(crate::prop_shapes::octagonal_plinth_mesh(0.36, 2.25, 0.07));
    let lantern_mesh = meshes.add(crate::prop_shapes::faceted_gem_mesh(0.17, 0.30));
    let boulder_mesh = meshes.add(crate::prop_shapes::rock_mesh(0.55));
    let marker_mesh = meshes.add(crate::prop_shapes::step_stone_mesh(0.34, 0.10));
    let lantern_color = if is_stronghold {
        Color::srgb(0.95, 0.62, 0.18)
    } else {
        ARENA_LANTERN
    };
    let beacon_mat = materials.add(StandardMaterial {
        base_color: lantern_color,
        emissive: LinearRgba::from(lantern_color) * 1.6,
        ..default()
    });
    let boulder_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.34, 0.35, 0.38),
        perceptual_roughness: 0.95,
        ..default()
    });

    for i in 0..6 {
        let angle = (i as f32) * std::f32::consts::TAU / 6.0 + std::f32::consts::FRAC_PI_6;
        let px = cx + ARENA_RADIUS * angle.cos();
        let pz = cz + ARENA_RADIUS * angle.sin();
        let py = terrace_height(px, pz);

        commands
            .spawn((
                ArenaWorldEntity,
                Transform::from_xyz(px, py, pz),
                Visibility::Visible,
            ))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(plinth_mesh.clone()),
                    MeshMaterial3d(stone_mat.clone()),
                    Transform::from_xyz(0.0, 0.0, 0.0),
                ));
                p.spawn((
                    Mesh3d(shaft_mesh.clone()),
                    MeshMaterial3d(stone_mat.clone()),
                    Transform::from_xyz(0.0, 0.36, 0.0)
                        .with_rotation(Quat::from_rotation_y(angle + 0.2 * (i as f32))),
                ));
                p.spawn((
                    Mesh3d(lantern_mesh.clone()),
                    MeshMaterial3d(beacon_mat.clone()),
                    Transform::from_xyz(0.0, 2.74, 0.0),
                ));
                for (k, side) in [-1.0_f32, 1.0].into_iter().enumerate() {
                    let t = angle + std::f32::consts::FRAC_PI_2;
                    p.spawn((
                        Mesh3d(boulder_mesh.clone()),
                        MeshMaterial3d(boulder_mat.clone()),
                        Transform::from_xyz(side * 0.85 * t.cos(), 0.0, side * 0.85 * t.sin())
                            .with_scale(Vec3::new(1.0, 0.62 - 0.12 * k as f32, 0.9))
                            .with_rotation(Quat::from_rotation_y(angle * 2.0 + side)),
                    ));
                }
            });
    }

    for i in 0..12 {
        let angle = (i as f32) * std::f32::consts::TAU / 12.0;
        let mx = cx + (ARENA_RADIUS - 0.6) * angle.cos();
        let mz = cz + (ARENA_RADIUS - 0.6) * angle.sin();
        let my = terrace_height(mx, mz);
        commands.spawn((
            ArenaWorldEntity,
            Mesh3d(marker_mesh.clone()),
            MeshMaterial3d(slab_mat.clone()),
            Transform::from_xyz(mx, my + 0.03, mz).with_rotation(Quat::from_rotation_y(angle)),
        ));
    }

    // Shared HP bar meshes/materials
    let hp_bg_mesh = meshes.add(Cuboid::new(1.36, 0.14, 0.06));
    let hp_fill_mesh = meshes.add(Cuboid::new(1.28, 0.10, 0.08));
    let hp_bg_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.08, 0.06, 0.12),
        unlit: true,
        ..default()
    });
    let hp_fill_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.24, 0.28),
        emissive: LinearRgba::new(1.8, 0.32, 0.36, 1.0),
        unlit: true,
        ..default()
    });

    // Spawn each hostile target with its canon 3D silhouette
    let prowler_m = meshes.add(prowler_mesh());
    let alpha_mat = materials.add(StandardMaterial {
        base_color: ALPHA_PROWLER_BODY,
        perceptual_roughness: 0.78,
        ..default()
    });
    let heartwood_mat = materials.add(StandardMaterial {
        base_color: HEARTWOOD_PROWLER_BODY,
        perceptual_roughness: 0.72,
        ..default()
    });
    let sentry_hull_mat = materials.add(StandardMaterial {
        base_color: SENTRY_HULL,
        metallic: 0.55,
        perceptual_roughness: 0.42,
        ..default()
    });
    let sentry_core_mat = materials.add(StandardMaterial {
        base_color: SENTRY_CORE,
        emissive: LinearRgba::new(2.8, 1.3, 0.25, 1.0),
        ..default()
    });
    let warden_mat = materials.add(StandardMaterial {
        base_color: STRONGHOLD_WARDEN_BODY,
        metallic: 0.4,
        perceptual_roughness: 0.5,
        ..default()
    });
    let crest_mat = materials.add(StandardMaterial {
        base_color: STRONGHOLD_PILLAR_CREST,
        emissive: LinearRgba::new(2.4, 0.4, 0.4, 1.0),
        ..default()
    });

    // ARENA-ART-PASS-1: Threshold Sentry body built from the repo's sculpted droid parts
    // (CHARACTER-LOOK-1 Mining Droid chassis family), recoloured to the Sentry hull and core.
    // COUNCIL CHOICE: no dedicated Threshold Sentry model exists (the world Sentry is a plain
    // cuboid), so the nearest canon sibling droid chassis stands in.
    let sentry_body = meshes.add(crate::character_shapes::droid_hull_mesh());
    let sentry_crown = meshes.add(crate::character_shapes::droid_canopy_mesh());
    let sentry_pod = meshes.add(crate::character_shapes::droid_nacelle_mesh());
    let sentry_visor = meshes.add(crate::character_shapes::droid_visor_mesh());
    let sentry_collar = meshes.add(crate::prop_shapes::octagonal_ring_mesh(0.36, 0.46, 0.07));
    let sentry_leg = meshes.add(Cylinder::new(0.11, 0.62));
    let sentry_foot = meshes.add(Cuboid::new(0.30, 0.12, 0.44));
    let sentry_frame_mat = materials.add(StandardMaterial {
        base_color: SENTRY_FRAME,
        metallic: 0.6,
        perceptual_roughness: 0.45,
        ..default()
    });
    let warden_torso = meshes.add(Cuboid::new(0.76, 1.15, 0.48));
    let warden_helm = meshes.add(Cuboid::new(0.46, 0.46, 0.46));
    let warden_shield = meshes.add(Cuboid::new(0.18, 0.96, 0.62));
    let pillar_base = meshes.add(Cuboid::new(1.5, 0.65, 1.5));
    let pillar_col = meshes.add(Cylinder::new(0.52, 3.2));
    let pillar_crest = meshes.add(Cuboid::new(0.88, 0.88, 0.88));

    for target in &enc.targets {
        let [tx, tz] = target.home;
        let ty = terrace_height(tx, tz);
        let facing = yaw_toward(
            Vec3::new(tx, 0.0, tz),
            Vec3::new(ARENA_PLAYER_SPAWN.x, 0.0, ARENA_PLAYER_SPAWN.z),
        )
        .unwrap_or(0.0);

        let bar_y = match target.archetype {
            ArenaTargetArchetype::StrongholdPillar => 4.4,
            ArenaTargetArchetype::ThresholdSentry => 2.55,
            ArenaTargetArchetype::StrongholdDefender => 2.45,
            ArenaTargetArchetype::AlphaProwler | ArenaTargetArchetype::HeartwoodProwler => 2.1,
        };

        commands
            .spawn((
                ArenaWorldEntity,
                ArenaTargetRoot {
                    id: target.id,
                    base_scale: target.scale,
                },
                Transform::from_xyz(tx, ty, tz)
                    .with_rotation(Quat::from_rotation_y(facing))
                    .with_scale(Vec3::splat(target.scale)),
                Visibility::Visible,
            ))
            .with_children(|root| {
                match target.archetype {
                    ArenaTargetArchetype::AlphaProwler => {
                        root.spawn((
                            Mesh3d(prowler_m.clone()),
                            MeshMaterial3d(alpha_mat.clone()),
                            Transform::from_xyz(0.0, BODY_SEAT_Y, 0.0),
                        ));
                    }
                    ArenaTargetArchetype::HeartwoodProwler => {
                        root.spawn((
                            Mesh3d(prowler_m.clone()),
                            MeshMaterial3d(heartwood_mat.clone()),
                            Transform::from_xyz(0.0, BODY_SEAT_Y, 0.0),
                        ));
                    }
                    ArenaTargetArchetype::ThresholdSentry => {
                        root.spawn((
                            Mesh3d(sentry_body.clone()),
                            MeshMaterial3d(sentry_hull_mat.clone()),
                            Transform::from_xyz(0.0, 1.30, 0.0)
                                .with_scale(Vec3::new(1.35, 1.9, 1.25)),
                        ));
                        root.spawn((
                            Mesh3d(sentry_collar.clone()),
                            MeshMaterial3d(sentry_frame_mat.clone()),
                            Transform::from_xyz(0.0, 1.30, 0.0),
                        ));
                        root.spawn((
                            Mesh3d(sentry_crown.clone()),
                            MeshMaterial3d(sentry_hull_mat.clone()),
                            Transform::from_xyz(0.0, 1.78, 0.0)
                                .with_scale(Vec3::new(1.35, 1.5, 1.3)),
                        ));
                        for side in [-1.0_f32, 1.0] {
                            root.spawn((
                                Mesh3d(sentry_pod.clone()),
                                MeshMaterial3d(sentry_hull_mat.clone()),
                                Transform::from_xyz(side * 0.66, 1.36, 0.0)
                                    .with_scale(Vec3::splat(1.35)),
                            ));
                            root.spawn((
                                Mesh3d(sentry_leg.clone()),
                                MeshMaterial3d(sentry_frame_mat.clone()),
                                Transform::from_xyz(side * 0.24, 0.40, 0.0),
                            ));
                            root.spawn((
                                Mesh3d(sentry_foot.clone()),
                                MeshMaterial3d(sentry_hull_mat.clone()),
                                Transform::from_xyz(side * 0.24, 0.06, 0.06),
                            ));
                        }
                        root.spawn((
                            Mesh3d(sentry_visor.clone()),
                            MeshMaterial3d(sentry_core_mat.clone()),
                            Transform::from_xyz(0.0, 1.40, 0.44)
                                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                                .with_scale(Vec3::splat(1.25)),
                        ));
                    }
                    ArenaTargetArchetype::StrongholdDefender => {
                        root.spawn((
                            Mesh3d(warden_torso.clone()),
                            MeshMaterial3d(warden_mat.clone()),
                            Transform::from_xyz(0.0, 0.95, 0.0),
                        ));
                        root.spawn((
                            Mesh3d(warden_helm.clone()),
                            MeshMaterial3d(crest_mat.clone()),
                            Transform::from_xyz(0.0, 1.75, 0.0),
                        ));
                        root.spawn((
                            Mesh3d(warden_shield.clone()),
                            MeshMaterial3d(sentry_hull_mat.clone()),
                            Transform::from_xyz(0.52, 0.95, 0.24),
                        ));
                    }
                    ArenaTargetArchetype::StrongholdPillar => {
                        root.spawn((
                            Mesh3d(pillar_base.clone()),
                            MeshMaterial3d(stone_mat.clone()),
                            Transform::from_xyz(0.0, 0.32, 0.0),
                        ));
                        root.spawn((
                            Mesh3d(pillar_col.clone()),
                            MeshMaterial3d(warden_mat.clone()),
                            Transform::from_xyz(0.0, 2.05, 0.0),
                        ));
                        root.spawn((
                            Mesh3d(pillar_crest.clone()),
                            MeshMaterial3d(crest_mat.clone()),
                            Transform::from_xyz(0.0, 3.9, 0.0)
                                .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_4)),
                        ));
                    }
                }

                // Floating overhead health bar
                root.spawn((
                    Mesh3d(hp_bg_mesh.clone()),
                    MeshMaterial3d(hp_bg_mat.clone()),
                    Transform::from_xyz(0.0, bar_y, 0.0),
                ));
                root.spawn((
                    ArenaTargetHpFill {
                        id: target.id,
                        full_width: 1.28,
                    },
                    Mesh3d(hp_fill_mesh.clone()),
                    MeshMaterial3d(hp_fill_mat.clone()),
                    Transform::from_xyz(0.0, bar_y, 0.02),
                ));
            });
    }
}

// --- Live Encounter Combat Tick ------------------------------------------------------------------

#[derive(bevy::ecs::system::SystemParam)]
struct ArenaCombatCtx<'w, 's> {
    time: Res<'w, Time>,
    door: Option<Res<'w, LaunchDoor>>,
    presence: Option<ResMut<'w, SoftPresence>>,
    combat: Option<ResMut<'w, CombatState>>,
    epi: Option<ResMut<'w, FirstHarvestEpiphany>>,
    combat_text: Option<ResMut<'w, CombatTextQueue>>,
    finds: Option<Res<'w, FoundFinds>>,
    crafted: Option<Res<'w, CraftedGear>>,
    loot_plus: Option<Res<'w, LootPlusState>>,
    pool: Option<ResMut<'w, SoftRbePool>>,
    rumble: Option<MessageWriter<'w, GamepadRumbleRequest>>,
    pads: Query<'w, 's, Entity, With<Gamepad>>,
    body: Query<'w, 's, &'static mut Transform, With<HumanPresence>>,
    assets: Option<Res<'w, AssetServer>>,
    mute: Option<Res<'w, MasterMuteGain>>,
    skills: Option<ResMut<'w, SkillXp>>,
    diff: Option<Res<'w, crate::difficulty::AreaDifficulty>>,
    travel: Option<Res<'w, crate::hex_travel::HexTravelState>>,
    runs: Option<Res<'w, crate::run_ledger::RunLedger>>,
    materials: Option<ResMut<'w, crate::hunt_skin::Materials>>,
    cell_rolls: Option<ResMut<'w, crate::hunt_skin::PowerCellRollState>>,
}

/// POWER-CELL-2: a Power Cell line waiting to follow the arena notice: (line, earliest time).
#[derive(Default)]
struct PowerCellFollowUp(Option<(String, f64)>);

fn arena_combat_tick(
    mut commands: Commands,
    mut arena: ResMut<EndgameArenaState>,
    mut endgame: ResMut<EndgameState>,
    mut group: ResMut<GroupState>,
    mut ctx: ArenaCombatCtx,
    mut last_strikes: Local<u32>,
    mut cell_follow_up: Local<PowerCellFollowUp>,
) {
    let dt = ctx.time.delta_secs();
    let now_secs = ctx.time.elapsed_secs_f64();

    // POWER-CELL-2: show a queued "Power Cell added" / "Inventory full" on the existing pulse
    // line once the arena notice on screen has run its time. A newer queued line replaces an
    // older one that has not shown yet.
    if let Some((line, due)) = cell_follow_up.0.clone() {
        if now_secs >= due {
            if let Some(epi) = ctx.epi.as_deref_mut() {
                if now_secs >= epi.pulse_until {
                    epi.pulse_line = line;
                    epi.pulse_until = now_secs + crate::hunt_skin::ADDED_SECS;
                    cell_follow_up.0 = None;
                }
            }
        }
    }

    if arena.victory_banner_secs > 0.0 {
        arena.victory_banner_secs = (arena.victory_banner_secs - dt).max(0.0);
        if arena.victory_banner_secs <= 0.0 {
            arena.victory_banner = None;
        }
    }

    let in_yard = ctx.door.as_deref().is_none_or(|d| *d == LaunchDoor::InYard);
    let current_strikes = ctx.combat.as_deref().map_or(0, |c| c.strikes);

    if !arena.is_active() || !in_yard {
        *last_strikes = current_strikes;
        return;
    }

    let player_pos = ctx
        .presence
        .as_deref()
        .map_or(ARENA_PLAYER_SPAWN, |p| p.position);
    let player_xz = Vec2::new(player_pos.x, player_pos.z);

    // 1. Tick hit flashes & elapsed clock
    if let Some(enc) = arena.active.as_mut() {
        enc.elapsed_secs += dt;
        for t in &mut enc.targets {
            if t.hit_flash > 0.0 {
                t.hit_flash = (t.hit_flash - dt).max(0.0);
            }
        }
    }

    // 2. Process any new player combat strikes against live encounter targets
    let strike_count = current_strikes.wrapping_sub(*last_strikes).min(4);
    *last_strikes = current_strikes;

    let mut victory_payload: Option<(ArenaEncounterKind, Vec3)> = None;

    if strike_count > 0 {
        let strike_dmg = HIT
            + active_strike_bonus_with_plus(
                ctx.finds.as_deref(),
                ctx.crafted.as_deref(),
                ctx.loot_plus.as_deref(),
            );
        for _ in 0..strike_count {
            let Some(enc) = arena.active.as_mut() else {
                break;
            };
            let Some(strike_hit) = apply_arena_strike(enc, player_xz, strike_dmg) else {
                if let Some(epi) = ctx.epi.as_deref_mut() {
                    epi.pulse_line = "Move closer to an encounter target to strike.".to_string();
                    epi.pulse_until = now_secs + 2.5;
                }
                break;
            };
            let ArenaStrikeHit {
                name,
                rem_hp,
                max_hp,
                home,
                killed,
                cleared,
                index,
                ..
            } = strike_hit;

            // Face the struck target
            if let Some(yaw) = yaw_toward(player_pos, Vec3::new(home[0], player_pos.y, home[1])) {
                let q = Quat::from_rotation_y(yaw);
                for mut tr in &mut ctx.body {
                    tr.rotation = q;
                }
            }

            play_hit(
                &mut commands,
                ctx.assets.as_deref(),
                ctx.mute.as_deref(),
                !killed,
            );
            play_defeat(
                &mut commands,
                ctx.assets.as_deref(),
                ctx.mute.as_deref(),
                killed,
            );
            if let Some(pool) = ctx.pool.as_deref_mut() {
                pool.kick = pool.kick.max(crate::combat_core::hit_kick(killed));
            }
            if let Some(rumble) = ctx.rumble.as_mut() {
                rumble_harvest(rumble, ctx.pads.iter(), false);
            }
            if let Some(q) = ctx.combat_text.as_deref_mut() {
                q.events.push(CombatTextEvent {
                    kind: CombatTextKind::Dealt,
                    amount: strike_dmg,
                    at: Vec3::new(home[0], 1.4, home[1]),
                    name,
                });
            }
            // Sherif 1b / 3c: arena hits pay Combat hit XP, and a downed target pays the kill bonus.
            let mut xp_gain = 0;
            if let (Some(combat), Some(skills)) =
                (ctx.combat.as_deref_mut(), ctx.skills.as_deref_mut())
            {
                let tier = match (ctx.diff.as_deref(), ctx.travel.as_deref()) {
                    (Some(d), Some(t)) => d.tier(t.current),
                    _ => crate::difficulty::DifficultyTier::Sheltered,
                };
                let row = ctx
                    .runs
                    .as_deref()
                    .zip(ctx.travel.as_deref())
                    .and_then(|(r, t)| r.row(t.current, tier));
                combat.hit_clock = now_secs;
                if let Some(t) = enc.targets.get_mut(index) {
                    xp_gain = pay_arena_strike_xp(
                        combat,
                        skills,
                        &mut t.xp_paid,
                        &strike_hit,
                        now_secs,
                        tier,
                        row,
                    );
                }
            }
            let xp_suffix = if xp_gain > 0 {
                format!("  ·  +{xp_gain} Combat XP")
            } else {
                String::new()
            };

            let cell_outcome = if killed {
                enc.targets.get(index).and_then(|t| {
                    if let (Some(m), Some(r)) =
                        (ctx.materials.as_deref_mut(), ctx.cell_rolls.as_deref_mut())
                    {
                        apply_arena_kill_power_cell_roll(
                            t.archetype,
                            m,
                            r,
                            shared::sim_tick::DEFAULT_WORLD_SEED,
                        )
                    } else {
                        None
                    }
                })
            } else {
                None
            };

            if let Some(epi) = ctx.epi.as_deref_mut() {
                let line = if killed {
                    format!(
                        "{name} defeated! ({}/{}){xp_suffix}",
                        enc.defeated_count(),
                        enc.total_targets()
                    )
                } else {
                    format!("{name} {rem_hp} / {max_hp}{xp_suffix}")
                };
                epi.pulse_line = line;
                epi.pulse_until = now_secs + 3.8;
            }

            // POWER-CELL-2: the defeat and Combat XP notice above stays exactly as BASE.
            // A dropped cell or a cap refusal is queued and shown on the same pulse line
            // once that notice has run its time, reusing "Power Cell added" / "Inventory full".
            match cell_outcome {
                Some(shared::economy_intent::PowerCellRollOutcome::Dropped) => {
                    cell_follow_up.0 = Some((
                        crate::hunt_skin::added_line(crate::hunt_skin::POWER_CELL),
                        now_secs + 3.8,
                    ));
                }
                Some(shared::economy_intent::PowerCellRollOutcome::CapRefused) => {
                    cell_follow_up.0 = Some((
                        crate::hunt_skin::INVENTORY_FULL.to_string(),
                        now_secs + 3.8,
                    ));
                }
                _ => {}
            }

            if cleared {
                victory_payload = Some((enc.kind, enc.return_pos));
                break;
            }
        }
    }

    // 3. Handle victory — pay rewards, persist, despawn arena, return to Sanctuary Prime!
    if let Some((kind, return_pos)) = victory_payload {
        let now = now_unix();
        match kind {
            ArenaEncounterKind::Expedition(id) => {
                endgame.complete_expedition(id, &mut group, now);
            }
            ArenaEncounterKind::Stronghold(id) => {
                endgame.complete_rally_assault(id, &mut group, now);
            }
        }
        let banner = format!("VICTORY · {}", endgame.notice);
        arena.active = None;
        arena.pending_spawn = false;
        arena.pending_despawn = true;
        arena.victory_banner = Some(banner.clone());
        arena.victory_banner_secs = VICTORY_BANNER_SECS;

        if let Some(p) = ctx.presence.as_deref_mut() {
            teleport_presence(p, return_pos);
        }
        if let Some(c) = ctx.combat.as_deref_mut() {
            c.player_taken = 0;
        }
        if let Some(epi) = ctx.epi.as_deref_mut() {
            epi.pulse_line = banner;
            epi.pulse_until = now_secs + 5.0;
        }
        return;
    }

    // 4. Hostile retaliation while player stays in reach
    let grounded = ctx.presence.as_deref().is_none_or(|p| p.grounded);
    let mut took_dmg = 0u32;
    let mut attacker_name = "";
    if let Some(enc) = arena.active.as_mut() {
        let walled = ctx
            .combat
            .as_deref()
            .is_some_and(|c| wall_blocks(c, Some(player_pos)));
        for t in &mut enc.targets {
            if !t.alive() || t.archetype == ArenaTargetArchetype::StrongholdPillar {
                continue;
            }
            let dist = player_xz.distance(Vec2::from_array(t.home));
            if dist <= ARENA_RETALIATE_REACH {
                t.attack_timer += dt;
                if t.attack_timer >= ARENA_RETALIATE_SECS {
                    t.attack_timer -= ARENA_RETALIATE_SECS;
                    if grounded && !walled {
                        took_dmg = took_dmg.saturating_add(ARENA_RETALIATE_DMG);
                        attacker_name = t.name;
                    }
                }
            }
        }
    }

    if took_dmg > 0 {
        let mut player_down = false;
        if let Some(c) = ctx.combat.as_deref_mut() {
            let reduced = if c.plate_secs > 0.0 {
                (took_dmg / 2).max(1)
            } else {
                took_dmg
            };
            c.player_taken = c.player_taken.saturating_add(reduced).min(HEALTH);
            c.hurt = c.hurt.wrapping_add(1);
            player_down = c.player_taken >= HEALTH;
            play_hurt(&mut commands, ctx.assets.as_deref(), ctx.mute.as_deref());
            if let Some(q) = ctx.combat_text.as_deref_mut() {
                q.events.push(CombatTextEvent {
                    kind: CombatTextKind::Taken,
                    amount: reduced,
                    at: player_pos + Vec3::Y * 1.1,
                    name: attacker_name,
                });
            }
        }
        if player_down {
            perform_retreat(
                &mut arena,
                &mut endgame,
                ctx.presence.as_deref_mut(),
                ctx.combat.as_deref_mut(),
                ctx.epi.as_deref_mut(),
                now_secs,
                true,
            );
        }
    }
}

// --- Visual Sync for Targets & HUD ---------------------------------------------------------------

fn sync_arena_target_visuals(
    arena: Res<EndgameArenaState>,
    mut roots: Query<(&ArenaTargetRoot, &mut Visibility, &mut Transform)>,
    mut bars: Query<(&ArenaTargetHpFill, &mut Transform), Without<ArenaTargetRoot>>,
) {
    let Some(enc) = arena.active.as_ref() else {
        return;
    };

    for (root, mut vis, mut tr) in &mut roots {
        if let Some(t) = enc.targets.iter().find(|spec| spec.id == root.id) {
            if t.alive() {
                *vis = Visibility::Visible;
                let pulse = if t.hit_flash > 0.0 {
                    1.0 + 0.14 * (t.hit_flash / HIT_FLASH_SECS)
                } else {
                    1.0
                };
                tr.scale = Vec3::splat(root.base_scale * pulse);
            } else {
                *vis = Visibility::Hidden;
            }
        }
    }

    for (bar, mut tr) in &mut bars {
        if let Some(t) = enc.targets.iter().find(|spec| spec.id == bar.id) {
            let frac = (t.hp as f32 / t.max_hp.max(1) as f32).clamp(0.0, 1.0);
            tr.scale.x = frac.max(0.001);
            tr.translation.x = -0.5 * bar.full_width * (1.0 - frac);
        }
    }
}

type ArenaHudVisQ<'w, 's> =
    Query<'w, 's, &'static mut Visibility, (With<ArenaHudRoot>, Without<ArenaVictoryRoot>)>;
type ArenaVictoryVisQ<'w, 's> =
    Query<'w, 's, &'static mut Visibility, (With<ArenaVictoryRoot>, Without<ArenaHudRoot>)>;
type ArenaTitleQ<'w, 's> = Query<
    'w,
    's,
    &'static mut Text,
    (
        With<ArenaHudTitle>,
        Without<ArenaHudProgress>,
        Without<ArenaVictoryText>,
    ),
>;
type ArenaProgressQ<'w, 's> = Query<
    'w,
    's,
    &'static mut Text,
    (
        With<ArenaHudProgress>,
        Without<ArenaHudTitle>,
        Without<ArenaVictoryText>,
    ),
>;
type ArenaVictoryTextQ<'w, 's> = Query<
    'w,
    's,
    &'static mut Text,
    (
        With<ArenaVictoryText>,
        Without<ArenaHudTitle>,
        Without<ArenaHudProgress>,
    ),
>;

#[derive(bevy::ecs::system::SystemParam)]
struct ArenaHudViews<'w, 's> {
    hud_root: ArenaHudVisQ<'w, 's>,
    victory_root: ArenaVictoryVisQ<'w, 's>,
    title: ArenaTitleQ<'w, 's>,
    progress: ArenaProgressQ<'w, 's>,
    victory_text: ArenaVictoryTextQ<'w, 's>,
}

fn sync_arena_hud(
    arena: Res<EndgameArenaState>,
    door: Option<Res<LaunchDoor>>,
    presence: Option<Res<SoftPresence>>,
    mut views: ArenaHudViews,
) {
    let in_yard = door.as_deref().is_none_or(|d| *d == LaunchDoor::InYard);
    let show_hud = in_yard && arena.is_active();
    for mut v in &mut views.hud_root {
        *v = if show_hud {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    if let Some(enc) = arena.active.as_ref() {
        let player_xz = presence
            .as_deref()
            .map_or(Vec2::new(ARENA_PLAYER_SPAWN.x, ARENA_PLAYER_SPAWN.z), |p| {
                Vec2::new(p.position.x, p.position.z)
            });
        let title_str = format!("{}  ·  {}", enc.kind.category_tag(), enc.kind.title());
        let prog_str = enc.progress_line(player_xz);
        for mut t in &mut views.title {
            if t.as_str() != title_str {
                **t = title_str.clone();
            }
        }
        for mut t in &mut views.progress {
            if t.as_str() != prog_str {
                **t = prog_str.clone();
            }
        }
    }

    let show_victory = in_yard && !arena.is_active() && arena.victory_banner.is_some();
    for mut v in &mut views.victory_root {
        *v = if show_victory {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if let Some(banner) = arena.victory_banner.as_deref() {
        for mut t in &mut views.victory_text {
            if t.as_str() != banner {
                **t = banner.to_string();
            }
        }
    }
}

// --- Retreat Inputs (Esc + Withdraw Button) ------------------------------------------------------

#[derive(bevy::ecs::system::SystemParam)]
struct ArenaRetreatCtx<'w, 's> {
    time: Res<'w, Time>,
    door: Option<Res<'w, LaunchDoor>>,
    kb: Option<ResMut<'w, ButtonInput<KeyCode>>>,
    withdraw_btn: Query<'w, 's, (), (Added<Pressed>, With<ArenaWithdrawBtn>)>,
    presence: Option<ResMut<'w, SoftPresence>>,
    combat: Option<ResMut<'w, CombatState>>,
    epi: Option<ResMut<'w, FirstHarvestEpiphany>>,
}

/// Runs in Update right after `modal_escape` and before `esc_yard_pause`.
/// When no modal is open and an encounter is active, pressing Esc or clicking Withdraw
/// retreats cleanly to Sanctuary Prime without popping the Pause menu.
fn arena_escape_retreat(
    mut arena: ResMut<EndgameArenaState>,
    mut endgame: ResMut<EndgameState>,
    mut ctx: ArenaRetreatCtx,
) {
    if !arena.is_active() {
        return;
    }
    if ctx
        .door
        .as_deref()
        .is_some_and(|d| *d != LaunchDoor::InYard)
    {
        return;
    }
    let clicked = !ctx.withdraw_btn.is_empty();
    let esc = ctx
        .kb
        .as_deref()
        .is_some_and(|k| k.just_pressed(KeyCode::Escape));
    if !clicked && !esc {
        return;
    }
    if esc {
        if let Some(kb) = ctx.kb.as_deref_mut() {
            kb.reset(KeyCode::Escape);
        }
    }
    perform_retreat(
        &mut arena,
        &mut endgame,
        ctx.presence.as_deref_mut(),
        ctx.combat.as_deref_mut(),
        ctx.epi.as_deref_mut(),
        ctx.time.elapsed_secs_f64(),
        false,
    );
}

// --- Plugin --------------------------------------------------------------------------------------

pub struct EndgameArenaPlugin;

impl Plugin for EndgameArenaPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EndgameArenaState>()
            .add_systems(Startup, spawn_arena_hud)
            .add_systems(
                Update,
                arena_escape_retreat
                    .after(crate::ui_modal_esc::modal_escape)
                    .before(crate::title_screen::esc_yard_pause),
            )
            .add_systems(
                Update,
                (
                    spawn_arena_world_entities,
                    arena_combat_tick,
                    arena_bound_player,
                    sync_arena_target_visuals,
                    sync_arena_hud,
                )
                    .chain(),
            );
    }
}

// --- Unit Tests ----------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::endgame_loop::Sovereign;
    use crate::endgame_loop::{
        EndgameLoopPlugin, EndgameStore, EndgameStoreTarget, ENDGAME_FILE, ENDGAME_KEY,
        FORBIDDEN_COPY,
    };
    use crate::guild_group::GuildGroupPlugin;
    use crate::human_inventory::HumanInventory;
    use crate::player_lineage::PlayerLineage;
    use crate::skill_xp::{SkillXp, COMBAT};
    use crate::starting_quests::PeoplesId;
    use crate::title_screen::HouseLabel;
    use bevy::input::keyboard::{Key, KeyboardInput};
    use bevy::input::ButtonState;

    fn arena_harness() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins((bevy::input::InputPlugin, crate::input::InputPlugin))
            .add_plugins((
                crate::keybind_remap::KeybindRemapPlugin,
                crate::map_minimap::MapMinimapPlugin,
                crate::codex_bestiary::CodexBestiaryPlugin,
                GuildGroupPlugin,
                crate::guild_command_deck::GuildCommandDeckPlugin,
                EndgameLoopPlugin,
                EndgameArenaPlugin,
                crate::ui_modal_esc::UiModalEscPlugin,
            ))
            .insert_resource(crate::local_settings::LocalSettingsState {
                inner: shared::local_settings::LocalSettings::peace_defaults(),
                dirty: false,
            })
            .init_resource::<PlayerLineage>()
            .init_resource::<StartingQuestState>()
            .init_resource::<SkillXp>()
            .init_resource::<SoftPresence>()
            .init_resource::<CombatState>()
            .init_resource::<FirstHarvestEpiphany>()
            .init_resource::<CombatTextQueue>()
            .init_resource::<HouseLabel>()
            .init_resource::<HumanInventory>()
            .insert_resource(LaunchDoor::InYard)
            .add_message::<bevy::window::WindowCloseRequested>()
            .add_message::<AppExit>();
        app.world_mut().resource_mut::<GroupState>().found(
            PeoplesId::Human,
            "Sherif",
            1_700_000_000,
        );
        app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(1.5, 0.9, -1.5);
        app.update();
        app.update();
        app
    }

    fn tap(app: &mut App, key: KeyCode) {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            app.world_mut().write_message(KeyboardInput {
                key_code: key,
                logical_key: Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
                state,
                repeat: false,
                text: None,
                window: Entity::PLACEHOLDER,
            });
            app.update();
        }
    }

    fn unlock_via_muster(app: &mut App) {
        let mut q = app.world_mut().resource_mut::<StartingQuestState>();
        q.completed_ids.push("sanctuary_lights");
        q.quest_index = 1;
    }

    #[test]
    fn ea1_progression_gate_blocks_fresh_lv1_and_unlocks_on_muster_or_lv2() {
        let fresh_q = StartingQuestState::default();
        let fresh_s = SkillXp::default();
        assert!(
            !endgame_deployment_unlocked(Some(&fresh_q), Some(&fresh_s)),
            "fresh Lv1 before Sanctuary Muster must be locked"
        );
        assert!(!endgame_deployment_unlocked(None, None));

        // Unlock via Sanctuary Muster completion
        let mut muster_q = StartingQuestState::default();
        muster_q.completed_ids.push("sanctuary_lights");
        assert!(endgame_deployment_unlocked(Some(&muster_q), Some(&fresh_s)));

        // Unlock via Level 2 in any discipline
        let mut lv2_s = SkillXp::default();
        lv2_s.xp[COMBAT] = 100;
        assert!(endgame_deployment_unlocked(Some(&fresh_q), Some(&lv2_s)));

        // Live panel check: pressing Space on fresh Lv1 blocks launch and rally
        let mut app = arena_harness();
        tap(&mut app, ENDGAME_KEY);
        assert!(app.world().resource::<EndgameState>().open);

        // Guild War Rally Assault blocked
        tap(&mut app, KeyCode::Space);
        assert!(!app.world().resource::<EndgameArenaState>().is_active());
        assert_eq!(
            app.world().resource::<EndgameState>().notice,
            DEPLOY_LOCK_BANNER
        );

        // Switch to Expeditions tab -> Launch blocked
        tap(&mut app, KeyCode::Tab);
        tap(&mut app, KeyCode::Space);
        assert!(!app.world().resource::<EndgameArenaState>().is_active());
        assert!(!app.world().resource::<EndgameState>().expeditions[0].weekly_cleared);
        assert_eq!(
            app.world().resource::<EndgameState>().expeditions[0].total_clears,
            0
        );
    }

    #[test]
    fn ea1_launching_expedition_closes_panel_spawns_targets_without_instant_credit() {
        let mut app = arena_harness();
        unlock_via_muster(&mut app);

        let start_treasury = app.world().resource::<GroupState>().treasury;
        tap(&mut app, ENDGAME_KEY);
        tap(&mut app, KeyCode::Tab); // Expeditions tab
        assert!(app.world().resource::<EndgameState>().open);

        tap(&mut app, KeyCode::Space); // Deploy Stavehold Pack Hunt
        app.update();

        assert!(
            !app.world().resource::<EndgameState>().open,
            "deploying an expedition must close the War & Endgame panel"
        );
        let arena = app.world().resource::<EndgameArenaState>();
        assert!(arena.is_active(), "live 3D encounter must be active");
        let enc = arena.active.as_ref().unwrap();
        assert_eq!(
            enc.kind,
            ArenaEncounterKind::Expedition(ExpeditionId::StaveholdPackHunt)
        );
        assert_eq!(enc.total_targets(), 3);
        assert_eq!(enc.alive_count(), 3);

        // Player moved to the arena encounter clearing
        assert_eq!(
            app.world().resource::<SoftPresence>().position,
            ARENA_PLAYER_SPAWN
        );

        // CRITICAL: ZERO instant completion or rewards on launch!
        let eg = app.world().resource::<EndgameState>();
        assert!(!eg.expeditions[ExpeditionId::StaveholdPackHunt.index()].weekly_cleared);
        assert_eq!(
            eg.expeditions[ExpeditionId::StaveholdPackHunt.index()].total_clears,
            0
        );
        assert_eq!(eg.temper_shards, 0);
        assert_eq!(eg.salvage_crates, 0);
        assert_eq!(
            app.world().resource::<GroupState>().treasury,
            start_treasury
        );
    }

    #[test]
    fn ea1_defeating_expedition_targets_in_combat_pays_rewards_persists_and_returns() {
        let dir = std::env::temp_dir().join(format!(
            "powrush_ea1_persist_{}_{}",
            std::process::id(),
            now_unix()
        ));
        let path = dir.join(ENDGAME_FILE);

        let mut app = arena_harness();
        app.insert_resource(EndgameStore(EndgameStoreTarget::File(path.clone())));
        unlock_via_muster(&mut app);

        let return_pos = app.world().resource::<SoftPresence>().position;
        let start_treasury = app.world().resource::<GroupState>().treasury;

        tap(&mut app, ENDGAME_KEY);
        tap(&mut app, KeyCode::Tab);
        tap(&mut app, KeyCode::Space);
        app.update();
        assert!(app.world().resource::<EndgameArenaState>().is_active());

        // Fight through all 3 targets by stepping within reach and issuing live strikes
        for _ in 0..30 {
            let next_home = {
                let arena = app.world().resource::<EndgameArenaState>();
                let Some(enc) = arena.active.as_ref() else {
                    break;
                };
                enc.targets.iter().find(|t| t.alive()).map(|t| t.home)
            };
            let Some([tx, tz]) = next_home else {
                break;
            };
            app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(tx, 0.9, tz + 1.8);
            app.world_mut().resource_mut::<CombatState>().strikes += 1;
            app.update();
        }
        // One extra update so endgame_persist writes powrush_endgame_loop.json
        app.update();

        let arena = app.world().resource::<EndgameArenaState>();
        assert!(
            !arena.is_active(),
            "encounter must end after all targets fall"
        );
        assert!(
            arena
                .victory_banner
                .as_deref()
                .is_some_and(|b| b.contains("VICTORY") && b.contains("Stavehold Pack Hunt")),
            "victory banner must appear after live combat clear"
        );
        assert_eq!(
            app.world().resource::<SoftPresence>().position,
            return_pos,
            "player must return cleanly to Sanctuary Prime"
        );

        let eg = app.world().resource::<EndgameState>();
        let exp = ExpeditionId::StaveholdPackHunt;
        assert!(eg.expeditions[exp.index()].weekly_cleared);
        assert_eq!(eg.expeditions[exp.index()].total_clears, 1);
        assert_eq!(eg.temper_shards, exp.temper_shards());
        assert_eq!(eg.salvage_crates, exp.salvage_crates());
        assert_eq!(
            app.world().resource::<GroupState>().treasury,
            start_treasury + exp.reserve_reward()
        );
        assert!(
            !eg.chronicle.is_empty() && eg.chronicle[0].line.contains("Stavehold Pack Hunt"),
            "chronicle must record victory"
        );

        // Verify persisted powrush_endgame_loop.json on disk
        let loaded = EndgameStore(EndgameStoreTarget::File(path.clone()))
            .load()
            .expect("powrush_endgame_loop.json must be written on victory");
        assert_eq!(loaded.temper_shards, exp.temper_shards());
        assert_eq!(loaded.salvage_crates, exp.salvage_crates());
        assert!(loaded
            .expeditions
            .iter()
            .any(|e| e.id == exp.id_str() && e.weekly_cleared && e.total_clears == 1));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ea1_rally_assault_skirmish_lowers_stronghold_only_on_combat_victory() {
        let mut app = arena_harness();
        unlock_via_muster(&mut app);

        let target_sh = StrongholdId::StaveholdGate;
        let before_integrity =
            app.world().resource::<EndgameState>().strongholds[target_sh.index()].integrity;
        let before_pts = app.world().resource::<EndgameState>().your_war_points;

        tap(&mut app, ENDGAME_KEY);
        // Default tab is Guild War, selected stronghold is StaveholdGate (index 0)
        tap(&mut app, KeyCode::Space);
        app.update();

        assert!(!app.world().resource::<EndgameState>().open);
        assert!(app.world().resource::<EndgameArenaState>().is_active());
        // Integrity MUST NOT drop on launch!
        assert_eq!(
            app.world().resource::<EndgameState>().strongholds[target_sh.index()].integrity,
            before_integrity,
            "stronghold gate/pillar integrity must not drop before combat victory"
        );
        assert_eq!(
            app.world().resource::<EndgameState>().your_war_points,
            before_pts
        );

        // Complete the live stronghold skirmish
        for _ in 0..30 {
            let next_home = {
                let arena = app.world().resource::<EndgameArenaState>();
                let Some(enc) = arena.active.as_ref() else {
                    break;
                };
                enc.targets.iter().find(|t| t.alive()).map(|t| t.home)
            };
            let Some([tx, tz]) = next_home else {
                break;
            };
            app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(tx, 0.9, tz + 1.8);
            app.world_mut().resource_mut::<CombatState>().strikes += 1;
            app.update();
        }

        let eg = app.world().resource::<EndgameState>();
        assert!(!app.world().resource::<EndgameArenaState>().is_active());
        assert!(
            eg.strongholds[target_sh.index()].integrity < before_integrity
                || eg.strongholds[target_sh.index()].holder == Sovereign::YourGroup,
            "stronghold integrity must drop once the skirmish objective is completed"
        );
        assert!(eg.your_war_points > before_pts);
        assert!(!eg.chronicle.is_empty());
    }

    #[test]
    fn ea1_retreating_via_esc_cancels_cleanly_without_rewards_or_pause_bleed() {
        let mut app = arena_harness();
        unlock_via_muster(&mut app);

        let return_pos = app.world().resource::<SoftPresence>().position;
        let start_treasury = app.world().resource::<GroupState>().treasury;

        tap(&mut app, ENDGAME_KEY);
        tap(&mut app, KeyCode::Tab);
        tap(&mut app, KeyCode::Space);
        app.update();
        assert!(app.world().resource::<EndgameArenaState>().is_active());

        // Deal one partial strike, then retreat via Esc
        app.world_mut().resource_mut::<CombatState>().strikes += 1;
        app.update();
        tap(&mut app, KeyCode::Escape);
        app.update();

        let arena = app.world().resource::<EndgameArenaState>();
        assert!(!arena.is_active(), "Esc must cancel active encounter");
        assert!(arena.victory_banner.is_none());
        assert_eq!(
            app.world().resource::<SoftPresence>().position,
            return_pos,
            "retreat must restore Sanctuary return position"
        );
        assert!(
            !app.world().resource::<HouseLabel>().settings_open,
            "Esc retreat must not pop Pause menu on the same press"
        );

        let eg = app.world().resource::<EndgameState>();
        assert!(!eg.expeditions[0].weekly_cleared);
        assert_eq!(eg.expeditions[0].total_clears, 0);
        assert_eq!(
            app.world().resource::<GroupState>().treasury,
            start_treasury
        );
        assert!(eg.notice.contains("Withdrew from Stavehold Pack Hunt"));

        // Zero stray ArenaWorldEntity entities left behind
        let leftover = app
            .world_mut()
            .query_filtered::<Entity, With<ArenaWorldEntity>>()
            .iter(app.world())
            .count();
        assert_eq!(leftover, 0);
    }

    #[test]
    fn ea1_modal_esc_closes_panel_before_retreating_encounter() {
        let mut app = arena_harness();
        unlock_via_muster(&mut app);

        tap(&mut app, ENDGAME_KEY);
        tap(&mut app, KeyCode::Tab);
        tap(&mut app, KeyCode::Space);
        app.update();
        assert!(app.world().resource::<EndgameArenaState>().is_active());

        // Re-open War & Endgame while deployed -> Esc closes panel first, encounter stays active
        tap(&mut app, ENDGAME_KEY);
        assert!(app.world().resource::<EndgameState>().open);
        tap(&mut app, KeyCode::Escape);
        assert!(!app.world().resource::<EndgameState>().open);
        assert!(
            app.world().resource::<EndgameArenaState>().is_active(),
            "first Esc must close the open modal, not immediately cancel the encounter"
        );
        assert!(!app.world().resource::<HouseLabel>().settings_open);

        // Second Esc retreats cleanly from the encounter without popping Pause
        tap(&mut app, KeyCode::Escape);
        assert!(!app.world().resource::<EndgameArenaState>().is_active());
        assert!(!app.world().resource::<HouseLabel>().settings_open);
    }

    #[test]
    fn ea1_player_defeat_withdraws_safely_without_rewards() {
        let mut app = arena_harness();
        unlock_via_muster(&mut app);
        let return_pos = app.world().resource::<SoftPresence>().position;
        let start_treasury = app.world().resource::<GroupState>().treasury;

        tap(&mut app, ENDGAME_KEY);
        tap(&mut app, KeyCode::Tab);
        tap(&mut app, KeyCode::Space);
        app.update();
        assert!(app.world().resource::<EndgameArenaState>().is_active());

        let mut ar = app
            .world_mut()
            .remove_resource::<EndgameArenaState>()
            .unwrap();
        let mut eg = app.world_mut().remove_resource::<EndgameState>().unwrap();
        let mut pr = app.world_mut().remove_resource::<SoftPresence>().unwrap();
        let mut cb = app.world_mut().remove_resource::<CombatState>().unwrap();
        let mut ep = app
            .world_mut()
            .remove_resource::<FirstHarvestEpiphany>()
            .unwrap();
        let withdrew = perform_retreat(
            &mut ar,
            &mut eg,
            Some(&mut pr),
            Some(&mut cb),
            Some(&mut ep),
            10.0,
            true,
        );
        app.insert_resource(ar);
        app.insert_resource(eg);
        app.insert_resource(pr);
        app.insert_resource(cb);
        app.insert_resource(ep);
        assert!(withdrew);
        assert!(!app.world().resource::<EndgameArenaState>().is_active());
        assert_eq!(app.world().resource::<SoftPresence>().position, return_pos);
        assert_eq!(app.world().resource::<CombatState>().player_taken, 0);
        assert_eq!(
            app.world().resource::<GroupState>().treasury,
            start_treasury
        );
        assert!(app
            .world()
            .resource::<EndgameState>()
            .notice
            .contains("Forced to withdraw"));
    }

    #[test]
    fn ea1_copy_is_canon_and_free_of_jargon() {
        let mut lines = vec![DEPLOY_LOCK_BANNER.to_string(), LOCKED_BTN_LABEL.to_string()];
        for exp in ExpeditionId::ALL {
            let kind = ArenaEncounterKind::Expedition(exp);
            lines.push(kind.title().to_string());
            lines.push(kind.category_tag().to_string());
            lines.push(kind.objective_noun().to_string());
            for t in build_encounter_targets(kind) {
                lines.push(t.name.to_string());
            }
        }
        for sh in StrongholdId::ALL {
            let kind = ArenaEncounterKind::Stronghold(sh);
            lines.push(kind.title().to_string());
            lines.push(kind.category_tag().to_string());
            lines.push(kind.objective_noun().to_string());
            for t in build_encounter_targets(kind) {
                lines.push(t.name.to_string());
            }
        }
        for line in lines {
            let low = line.to_lowercase();
            for bad in FORBIDDEN_COPY {
                assert!(
                    !low.contains(bad),
                    "forbidden copy {bad:?} found in {line:?}"
                );
            }
        }
    }

    /// Look-card helpers, the repo's own definitions (player_lineage pb1 / living_ecology ss1).
    /// WAH1-7: EXPEDITION & VICTORY banners stay left of the JOURNEY panel on 1280x800.
    #[test]
    fn wah1_banners_clear_journey_panel_on_1280x800() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_systems(Startup, spawn_arena_hud);
        crate::test_env::single_thread(&mut app);
        app.update();

        let screen_w = 1280.0_f32;
        let journey_left_x = 840.0_f32;
        for (label, node) in [
            (
                "ArenaHudRoot",
                app.world_mut()
                    .query_filtered::<&Node, With<ArenaHudRoot>>()
                    .single(app.world())
                    .unwrap()
                    .clone(),
            ),
            (
                "ArenaVictoryRoot",
                app.world_mut()
                    .query_filtered::<&Node, With<ArenaVictoryRoot>>()
                    .single(app.world())
                    .unwrap()
                    .clone(),
            ),
        ] {
            let left_px = match node.left {
                Val::Percent(p) => screen_w * (p / 100.0),
                Val::Px(px) => px,
                other => panic!("{label}: unexpected left {other:?}"),
            };
            let margin_px = match node.margin.left {
                Val::Px(px) => px,
                _ => 0.0,
            };
            let width_px = match node.width {
                Val::Px(px) => px,
                other => panic!("{label}: unexpected width {other:?}"),
            };
            let right_edge = left_px + margin_px + width_px;
            assert!(
                right_edge <= journey_left_x,
                "{label} right edge {right_edge}px must clear JOURNEY ({journey_left_x}px) on 1280x800"
            );
        }
    }

    fn is_leaf_or_green_skin(c: Color) -> bool {
        let c = c.to_srgba();
        c.green > c.red + 0.08 && c.green > c.blue + 0.08
    }
    fn is_bark(c: Color) -> bool {
        let c = c.to_srgba();
        c.red > c.green && c.green > c.blue && c.red - c.blue >= 0.12 && c.red <= 0.34
    }
    fn is_brown_or_beige(c: Color) -> bool {
        let c = c.to_srgba();
        c.red >= c.green && c.green >= c.blue && c.red - c.blue >= 0.03
    }

    /// Body and accent colours the spawn path paints for one archetype.
    fn archetype_colours(a: ArenaTargetArchetype) -> Vec<(&'static str, Color)> {
        match a {
            ArenaTargetArchetype::AlphaProwler => vec![("AlphaProwler body", ALPHA_PROWLER_BODY)],
            ArenaTargetArchetype::HeartwoodProwler => {
                vec![("HeartwoodProwler body", HEARTWOOD_PROWLER_BODY)]
            }
            ArenaTargetArchetype::ThresholdSentry => {
                vec![("Sentry hull", SENTRY_HULL), ("Sentry core", SENTRY_CORE)]
            }
            ArenaTargetArchetype::StrongholdDefender => vec![
                ("Defender body", STRONGHOLD_WARDEN_BODY),
                ("Defender shield", SENTRY_HULL),
            ],
            ArenaTargetArchetype::StrongholdPillar => vec![
                ("Pillar base", ARENA_STONE),
                ("Pillar column", STRONGHOLD_WARDEN_BODY),
                ("Pillar crest", STRONGHOLD_PILLAR_CREST),
            ],
        }
    }

    #[test]
    fn ea1_arena_sits_off_the_paved_sanctuary_court_past_the_moat() {
        use crate::terrain::{terrace_height, COURT_RADIUS, SHELF_OUTER};
        let center = Vec2::from_array(ARENA_CENTER);
        let r = center.length();
        assert!(
            r > COURT_RADIUS + ARENA_RADIUS,
            "arena ring must be wholly outside the court: {r}"
        );
        assert!(r > COURT_RADIUS + ARENA_RADIUS + 4.0);
        // Past the moat (48-66 m) and wholly on the second terrace shelf (70-110 m).
        assert!(r - ARENA_FLOOR_RADIUS > crate::water::BATH_OUTER);
        assert!(r - ARENA_FLOOR_RADIUS > COURT_RADIUS + 4.0);
        assert!(
            r - ARENA_FLOOR_RADIUS > SHELF_OUTER[1],
            "floor pad inner edge clears the 70 m riser"
        );
        assert!(r + ARENA_FLOOR_RADIUS < SHELF_OUTER[2]);
        let h = terrace_height(center.x, center.y);
        for i in 0..24 {
            let a = i as f32 * std::f32::consts::TAU / 24.0;
            let p = center + Vec2::new(a.cos(), a.sin()) * ARENA_FLOOR_RADIUS;
            assert_eq!(terrace_height(p.x, p.y), h, "floor pad is flat at {p}");
        }
        // The spawn and every target home sit inside the bound.
        let spawn = Vec2::new(ARENA_PLAYER_SPAWN.x, ARENA_PLAYER_SPAWN.z);
        assert!(spawn.distance(center) <= ARENA_RADIUS - ARENA_BOUND_INSET);
        let mut kinds: Vec<ArenaEncounterKind> = ExpeditionId::ALL
            .into_iter()
            .map(ArenaEncounterKind::Expedition)
            .collect();
        kinds.extend(
            StrongholdId::ALL
                .into_iter()
                .map(ArenaEncounterKind::Stronghold),
        );
        for k in kinds {
            for t in build_encounter_targets(k) {
                assert!(
                    Vec2::from_array(t.home).distance(center) < ARENA_RADIUS - ARENA_BOUND_INSET
                );
            }
        }
        // Clear of every tree, conifer, shrub and wild cluster around the clearing.
        let mut solids: Vec<(Vec2, f32)> = Vec::new();
        for (p, s) in crate::sky_backdrop::conifer_spots(
            crate::sky_backdrop::CONIFER_SEED,
            crate::sky_backdrop::CONIFER_COUNT,
        ) {
            solids.push((Vec2::new(p.x, p.z), 1.1 * s));
        }
        for preset in [
            shared::local_settings::GraphicsPreset::Mobile,
            shared::local_settings::GraphicsPreset::Low,
            shared::local_settings::GraphicsPreset::Medium,
            shared::local_settings::GraphicsPreset::High,
            shared::local_settings::GraphicsPreset::Ultra,
        ] {
            for p in crate::vegetation::vegetation_plants(preset) {
                if p.kind != crate::vegetation::VegKind::Tuft {
                    solids.push((Vec2::new(p.x, p.z), p.scale));
                }
            }
        }
        for c in crate::world_stream_lod::CLUSTER_CATALOG {
            solids.push((Vec2::new(c.x, c.z), 3.0 * c.scale));
        }
        assert!(solids.len() > 100, "non-vacuous: {} solids", solids.len());
        for (p, rad) in solids {
            assert!(
                p.distance(center) - rad > ARENA_FLOOR_RADIUS + 1.5,
                "solid at {p} crowds the encounter clearing"
            );
        }
    }

    #[test]
    fn ea1_every_encounter_target_colour_is_never_leaf_bark_or_green_skin() {
        assert!(
            is_leaf_or_green_skin(Color::srgb(0.18, 0.42, 0.28)),
            "the r1 Heartwood green trips the check"
        );
        let mut kinds: Vec<ArenaEncounterKind> = ExpeditionId::ALL
            .into_iter()
            .map(ArenaEncounterKind::Expedition)
            .collect();
        kinds.extend(
            StrongholdId::ALL
                .into_iter()
                .map(ArenaEncounterKind::Stronghold),
        );
        assert_eq!(kinds.len(), 6);
        let mut checked = 0;
        let mut heartwood = 0;
        for k in kinds {
            let targets = build_encounter_targets(k);
            assert_eq!(targets.len(), 3);
            for t in targets {
                if t.archetype == ArenaTargetArchetype::HeartwoodProwler {
                    heartwood += 1;
                }
                for (what, c) in archetype_colours(t.archetype) {
                    let s = c.to_srgba();
                    assert!(
                        !is_leaf_or_green_skin(c),
                        "{} {what} is leaf/green skin: {s:?}",
                        t.name
                    );
                    assert!(!is_bark(c), "{} {what} is bark: {s:?}", t.name);
                    checked += 1;
                }
            }
        }
        assert_eq!(heartwood, 3, "all three Heartwood targets checked");
        assert!(checked >= 18, "non-vacuous colour sweep: {checked}");
        // Creature bodies are also never brown, beige or mud.
        for c in [
            ALPHA_PROWLER_BODY,
            HEARTWOOD_PROWLER_BODY,
            STRONGHOLD_WARDEN_BODY,
        ] {
            assert!(
                !is_brown_or_beige(c) || c == ALPHA_PROWLER_BODY,
                "{:?}",
                c.to_srgba()
            );
        }
        assert!(!is_brown_or_beige(HEARTWOOD_PROWLER_BODY));
        // The spawn path paints the Heartwood body with the tested constant, not a literal.
        let src = include_str!("endgame_arena.rs");
        let prod = &src[..src.find("mod tests {").unwrap()];
        assert!(prod.contains("base_color: HEARTWOOD_PROWLER_BODY,"));
        assert!(!prod.contains("0.18, 0.42, 0.28"));
        // ARENA-ART-PASS-1 r2: the Threshold Sentry frame / joint tone is checked too.
        assert!(!is_leaf_or_green_skin(SENTRY_FRAME) && !is_bark(SENTRY_FRAME));
        assert!(prod.contains("base_color: SENTRY_FRAME,"));
        // Floor pad and stone are not green either.
        for c in [ARENA_FLOOR, ARENA_STONE] {
            assert!(!is_leaf_or_green_skin(c) && !is_bark(c));
        }
    }

    #[test]
    fn ea1_arena_hits_and_kills_pay_combat_skill_xp() {
        use crate::difficulty::DifficultyTier;
        let mut enc_state = EndgameArenaState::default();
        assert!(enc_state.deploy_expedition(ExpeditionId::StaveholdPackHunt, Vec3::ZERO));
        let enc = enc_state.active.as_mut().unwrap();
        let home = enc.targets[0].home;
        let at = Vec2::new(home[0], home[1] + 1.0);
        let (mut combat, mut skills) = (CombatState::default(), SkillXp::default());
        let start = skills.xp[COMBAT];
        let hit = apply_arena_strike(enc, at, 8).expect("strike lands");
        assert!(!hit.killed);
        let paid = enc.targets[hit.index].xp_paid;
        let mut foe_paid = paid;
        let g = pay_arena_strike_xp(
            &mut combat,
            &mut skills,
            &mut foe_paid,
            &hit,
            1.0,
            DifficultyTier::Sheltered,
            None,
        );
        enc.targets[hit.index].xp_paid = foe_paid;
        assert!(
            g > 0 && skills.xp[COMBAT] > start,
            "arena hit pays Combat XP"
        );
        let after_hit = skills.xp[COMBAT];
        // Fight the same target down; the killing blow adds the kill bonus on top of its hit XP.
        let mut kills = 0;
        for i in 0..20 {
            let Some(h) = apply_arena_strike(enc, at, 8) else {
                break;
            };
            let mut fp = enc.targets[h.index].xp_paid;
            let before = skills.xp[COMBAT];
            let gained = pay_arena_strike_xp(
                &mut combat,
                &mut skills,
                &mut fp,
                &h,
                2.0 + i as f64,
                DifficultyTier::Sheltered,
                None,
            );
            enc.targets[h.index].xp_paid = fp;
            if h.killed {
                kills += 1;
                assert!(
                    gained
                        > crate::combat_core::kill_bonus_xp(crate::hit_xp::foe_worth(h.max_hp)) - 1,
                    "kill pays the kill bonus"
                );
                assert!(skills.xp[COMBAT] > before);
                break;
            }
        }
        assert_eq!(kills, 1);
        assert!(skills.xp[COMBAT] > after_hit);

        // Live system path: a deployed encounter struck through CombatState.strikes raises SkillXp.
        let mut app = arena_harness();
        unlock_via_muster(&mut app);
        tap(&mut app, ENDGAME_KEY);
        tap(&mut app, KeyCode::Tab);
        tap(&mut app, KeyCode::Space);
        app.update();
        let live_home = app
            .world()
            .resource::<EndgameArenaState>()
            .active
            .as_ref()
            .unwrap()
            .targets[0]
            .home;
        app.world_mut().resource_mut::<SoftPresence>().position =
            Vec3::new(live_home[0], 0.9, live_home[1] + 1.8);
        let before = app.world().resource::<SkillXp>().xp[COMBAT];
        app.world_mut().resource_mut::<CombatState>().strikes += 1;
        app.update();
        assert!(
            app.world().resource::<SkillXp>().xp[COMBAT] > before,
            "live arena strike pays Combat XP"
        );
    }

    #[test]
    fn ea1_arena_radius_bounds_the_player_while_active() {
        let c = Vec2::from_array(ARENA_CENTER);
        let limit = ARENA_RADIUS - ARENA_BOUND_INSET;
        assert_eq!(clamp_to_arena(c), c);
        for i in 0..16 {
            let a = i as f32 * std::f32::consts::TAU / 16.0;
            let dir = Vec2::new(a.cos(), a.sin());
            let inside = c + dir * (limit - 0.5);
            assert_eq!(clamp_to_arena(inside), inside);
            let outside = c + dir * (limit + 5.0);
            let at = clamp_to_arena(outside);
            assert!((at.distance(c) - limit).abs() < 1e-4, "{at}");
            assert!((at - c).normalize().distance(dir) < 1e-4);
        }
        // Live: walking out of the ring is held at the bound while the encounter is active.
        let mut app = arena_harness();
        unlock_via_muster(&mut app);
        tap(&mut app, ENDGAME_KEY);
        tap(&mut app, KeyCode::Tab);
        tap(&mut app, KeyCode::Space);
        app.update();
        assert!(app.world().resource::<EndgameArenaState>().is_active());
        app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(c.x + 20.0, 0.9, c.y);
        app.update();
        let p = app.world().resource::<SoftPresence>().position;
        assert!(
            (Vec2::new(p.x, p.z).distance(c) - limit).abs() < 1e-3,
            "{p}"
        );
        // After retreat the bound no longer applies.
        tap(&mut app, KeyCode::Escape);
        app.update();
        assert!(!app.world().resource::<EndgameArenaState>().is_active());
        app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(c.x + 20.0, 0.9, c.y);
        app.update();
        let p = app.world().resource::<SoftPresence>().position;
        assert!((p.x - (c.x + 20.0)).abs() < 1e-3, "{p}");
    }

    /// HUD-FIRST-RUN-POLISH-1: every Merge 99 roster target name and Expeditions
    /// boss label is a row of the canon "Endgame expedition & stronghold foes" table.
    #[test]
    fn hfr1_every_endgame_roster_name_matches_canon_table() {
        let doc = include_str!("../../docs/design/STARTING_AREAS_GDD.md");
        let start = doc
            .find("## 9. Endgame expedition & stronghold foes")
            .expect("canon table heading");
        let table = &doc[start..];
        let rows: Vec<&str> = table
            .lines()
            .filter(|l| l.starts_with("| ") && !l.starts_with("| Target name"))
            .filter_map(|l| l.split('|').nth(1).map(str::trim))
            .collect();
        assert!(rows.len() >= 14, "canon table rows: {rows:?}");
        let mut names: Vec<&'static str> = Vec::new();
        for id in crate::endgame_loop::ExpeditionId::ALL {
            for t in build_encounter_targets(ArenaEncounterKind::Expedition(id)) {
                if !t.name.ends_with("Pillar") {
                    names.push(t.name);
                }
            }
            names.push(id.boss_name());
        }
        for sh in StrongholdId::ALL {
            for t in build_encounter_targets(ArenaEncounterKind::Stronghold(sh)) {
                if !t.name.ends_with("Pillar") {
                    names.push(t.name);
                }
            }
        }
        assert!(names.len() >= 15, "{names:?}");
        for n in &names {
            assert!(
                rows.contains(n),
                "roster name {n:?} missing from the canon table"
            );
            for bad in ["Flanker", "Stalker", "Lurker", "Matriarch", "Sentinel"] {
                assert!(
                    !n.contains(bad),
                    "undocumented creature word {bad} in {n:?}"
                );
            }
        }
        let canopy = ArenaEncounterKind::Expedition(
            crate::endgame_loop::ExpeditionId::HeartwoodCanopyBreach,
        );
        assert!(!canopy.objective_noun().contains("Stalker"));
    }

    #[test]
    fn arena_art_pass_1_clearing_meshes_blend_the_rim() {
        use bevy::mesh::VertexAttributeValues;
        // Patch rim wobbles inward only, never past its radius.
        let patch = clearing_patch_mesh(8.4, 1.2, 11);
        let Some(VertexAttributeValues::Float32x3(pos)) = patch.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("patch positions");
        };
        let radii: Vec<f32> = pos[1..].iter().map(|p| (p[0] * p[0] + p[2] * p[2]).sqrt()).collect();
        assert!(radii.iter().all(|r| *r <= 8.4 + 1e-3 && *r >= 8.4 - 1.2 - 1e-3));
        let (lo, hi) = radii.iter().fold((f32::MAX, 0.0f32), |(l, h), r| (l.min(*r), h.max(*r)));
        assert!(hi - lo > 0.3, "rim should be irregular: {lo}..{hi}");
        // Skirt fades from opaque inside to transparent outside.
        let skirt = clearing_skirt_mesh(6.0, 13.0, 1.8, 5);
        let Some(VertexAttributeValues::Float32x4(col)) = skirt.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("skirt colours");
        };
        for (i, c) in col.iter().enumerate() {
            assert_eq!(c[3], if i % 2 == 0 { 1.0 } else { 0.0 });
        }
        let Some(VertexAttributeValues::Float32x3(sp)) = skirt.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("skirt positions");
        };
        for p in sp.iter().skip(1).step_by(2) {
            let r = (p[0] * p[0] + p[2] * p[2]).sqrt();
            assert!((13.0 - 1.8 - 1e-3..=13.0 + 1.8 + 1e-3).contains(&r), "{r}");
        }
    }

    /// ARENA-ART-PASS-1 r3 (Core RETURN): Prowler-lair fallen logs and stumps never rest on
    /// any stone clearing surface (WORLD_BIOMES_INSTANCES_AND_WARS.md section 6, t3543u).
    /// Walks the spawned arena meshes, takes each one's XZ footprint triangles, and checks
    /// every log / stump footprint against every other arena mesh footprint (floor, fringe,
    /// worn centre, skirt, spill, flagstones, rim stones, standing stones and plinths).
    /// Also checks the footprints stay on the second terrace shelf (70-110 m).
    #[test]
    fn arena_art_pass_1_r3_lair_logs_and_stumps_rest_off_every_stone_surface() {
        use bevy::mesh::VertexAttributeValues;
        type Tri = [[f32; 2]; 3];
        fn cross(o: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
            (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
        }
        fn in_tri(p: [f32; 2], t: &Tri) -> bool {
            let (d1, d2, d3) = (cross(t[0], t[1], p), cross(t[1], t[2], p), cross(t[2], t[0], p));
            let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
            let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
            !(neg && pos)
        }
        fn seg_hit(a: [f32; 2], b: [f32; 2], c: [f32; 2], d: [f32; 2]) -> bool {
            let (d1, d2) = (cross(c, d, a), cross(c, d, b));
            let (d3, d4) = (cross(a, b, c), cross(a, b, d));
            ((d1 > 0.0) != (d2 > 0.0)) && ((d3 > 0.0) != (d4 > 0.0))
        }
        fn tri_hit(a: &Tri, b: &Tri) -> bool {
            // Skip degenerate (vertical) faces.
            if cross(a[0], a[1], a[2]).abs() < 1e-7 || cross(b[0], b[1], b[2]).abs() < 1e-7 {
                return false;
            }
            if a.iter().any(|p| in_tri(*p, b)) || b.iter().any(|p| in_tri(*p, a)) {
                return true;
            }
            (0..3).any(|i| (0..3).any(|j| seg_hit(a[i], a[(i + 1) % 3], b[j], b[(j + 1) % 3])))
        }
        fn footprint_tris(mesh: &Mesh, tf: &Transform) -> Vec<Tri> {
            let Some(VertexAttributeValues::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                return Vec::new();
            };
            let world: Vec<[f32; 2]> = pos
                .iter()
                .map(|p| {
                    let w = tf.transform_point(Vec3::from_array(*p));
                    [w.x, w.z]
                })
                .collect();
            let idx: Vec<usize> = match mesh.indices() {
                Some(bevy::mesh::Indices::U32(v)) => v.iter().map(|&i| i as usize).collect(),
                Some(bevy::mesh::Indices::U16(v)) => v.iter().map(|&i| i as usize).collect(),
                None => (0..world.len()).collect(),
            };
            idx.as_chunks::<3>()
                .0
                .iter()
                .map(|c| [world[c[0]], world[c[1]], world[c[2]]])
                .collect()
        }
        fn hits_stone(fp: &[Tri], stone: &[(String, Vec<Tri>)]) -> Option<String> {
            for (name, st) in stone {
                if fp.iter().any(|a| st.iter().any(|b| tri_hit(a, b))) {
                    return Some(name.clone());
                }
            }
            None
        }
        fn on_shelf(fp: &[Tri]) -> bool {
            fp.iter().flatten().all(|p| {
                let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
                r > 70.0 && r < 110.0
            })
        }

        let kinds: Vec<(&str, ArenaEncounterKind)> = vec![
            ("Stavehold", ArenaEncounterKind::Expedition(ExpeditionId::StaveholdPackHunt)),
            ("Heartwood", ArenaEncounterKind::Expedition(ExpeditionId::HeartwoodCanopyBreach)),
            ("SentryVault", ArenaEncounterKind::Expedition(ExpeditionId::ThresholdSentryVault)),
            ("StaveholdGate", ArenaEncounterKind::Stronghold(StrongholdId::StaveholdGate)),
            ("RelayShelf", ArenaEncounterKind::Stronghold(StrongholdId::ThresholdRelayShelf)),
            ("Citadel", ArenaEncounterKind::Stronghold(StrongholdId::CrystalSpiresCitadel)),
        ];
        for (label, kind) in kinds {
            let mut app = arena_harness();
            app.add_plugins(AssetPlugin::default())
                .init_asset::<Mesh>()
                .init_asset::<StandardMaterial>();
            unlock_via_muster(&mut app);
            {
                let mut st = app.world_mut().resource_mut::<EndgameArenaState>();
                let ok = match kind {
                    ArenaEncounterKind::Expedition(id) => st.deploy_expedition(id, Vec3::ZERO),
                    ArenaEncounterKind::Stronghold(id) => st.deploy_stronghold(id, Vec3::ZERO),
                };
                assert!(ok, "{label}: deploy");
            }
            for _ in 0..3 {
                app.update();
            }
            let world = app.world_mut();
            // Every arena mesh, including child meshes of the standing stones.
            let mut q = world.query::<(Entity, &Mesh3d, Option<&MeshMaterial3d<StandardMaterial>>, &Transform, Option<&ChildOf>)>();
            let rows: Vec<_> = q
                .iter(world)
                .map(|(e, m, mt, t, c)| (e, m.0.clone(), mt.map(|m| m.0.clone()), *t, c.map(|c| c.0)))
                .collect();
            let mut wood: Vec<(Transform, Handle<Mesh>, bool)> = Vec::new();
            let mut stone: Vec<(String, Vec<Tri>)> = Vec::new();
            let mut wood_meshes: Vec<(Handle<Mesh>, bool)> = Vec::new();
            for (e, mh, mth, t, parent) in &rows {
                let arena_owned = world.get::<ArenaWorldEntity>(*e).is_some()
                    || parent.is_some_and(|p| world.get::<ArenaWorldEntity>(p).is_some());
                if !arena_owned {
                    continue;
                }
                let tf = match parent {
                    Some(p) => world.get::<Transform>(*p).map(|pt| pt.mul_transform(*t)).unwrap_or(*t),
                    None => *t,
                };
                let is_wood = mth
                    .as_ref()
                    .and_then(|h| world.resource::<Assets<StandardMaterial>>().get(h))
                    .is_some_and(|m| m.base_color == ARENA_LOG_WOOD);
                let Some(mesh) = world.resource::<Assets<Mesh>>().get(mh) else { continue };
                let verts = mesh.count_vertices();
                if is_wood {
                    wood.push((tf, mh.clone(), verts == 130));
                    wood_meshes.push((mh.clone(), verts == 130));
                } else {
                    let tris = footprint_tris(mesh, &tf);
                    stone.push((format!("{e:?} ({verts} verts)"), tris));
                }
            }
            let stone_tris: usize = stone.iter().map(|(_, t)| t.len()).sum();
            assert!(stone.len() >= 40 && stone_tris > 500, "{label}: stone surfaces {}", stone.len());
            let sentry = label == "SentryVault";
            if sentry {
                assert_eq!(wood.len(), 0, "{label}: sentry vault uses metal debris");
                continue;
            }
            assert_eq!(wood.len(), 6, "{label}: three logs and three stumps");
            assert_eq!(wood.iter().filter(|w| w.2).count(), 3, "{label}: three stumps");
            let meshes = world.resource::<Assets<Mesh>>();
            for (tf, mh, stump) in &wood {
                let fp = footprint_tris(meshes.get(mh).unwrap(), tf);
                assert!(!fp.is_empty());
                let what = if *stump { "stump" } else { "log" };
                if let Some(hit) = hits_stone(&fp, &stone) {
                    panic!("{label}: lair {what} at {:?} rests on stone {hit}", tf.translation);
                }
                assert!(on_shelf(&fp), "{label}: lair {what} at {:?} leaves the second shelf", tf.translation);
                let d = Vec2::new(tf.translation.x, tf.translation.z)
                    .distance(Vec2::from_array(ARENA_CENTER));
                assert!(d > ARENA_FLOOR_RADIUS, "{label}: lair {what} inside the clearing");
            }

            // The r2 placement (cover spots at radius 7.5-7.9 on the stone, old skirt and
            // spill) must fail this check: put the same log and stump meshes back there.
            let r2_spots: [(f32, f32, f32); 6] = [
                (0.95, 7.6, 0.4),
                (1.95, 7.9, 1.9),
                (2.95, 7.5, 0.9),
                (4.05, 7.8, 2.6),
                (5.05, 7.6, 1.2),
                (6.00, 7.9, 0.2),
            ];
            let [cx, cz] = ARENA_CENTER;
            let mut r2_fail = 0;
            for (k, (a, rr, yaw)) in r2_spots.into_iter().enumerate() {
                let (x, z) = (cx + rr * a.cos(), cz + rr * a.sin());
                let y = crate::terrain::terrace_height(x, z);
                let stump = k % 2 == 1;
                let (_, mh, _) = wood.iter().find(|w| w.2 == stump).expect("mesh");
                let tf = if stump {
                    Transform::from_xyz(x, y + 0.40, z).with_scale(Vec3::new(1.5, 1.45, 1.5))
                } else {
                    Transform::from_xyz(x, y + 0.36, z)
                        .with_scale(Vec3::new(1.5, 1.25, 1.5))
                        .with_rotation(
                            Quat::from_rotation_y(yaw)
                                * Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
                        )
                };
                let fp = footprint_tris(meshes.get(mh).unwrap(), &tf);
                if hits_stone(&fp, &stone).is_some() {
                    r2_fail += 1;
                }
            }
            assert_eq!(r2_fail, 6, "{label}: r2 placement must fail the off-stone check");
        }
    }

    /// ARENA-ART-PASS-1 r2 (Clerk RETURN): the spawned clearing surfaces and the logs /
    /// stumps are never in the banned brown / beige family. When a material carries a
    /// texture, the check uses the texture's mean colour multiplied by the tint, so a cool
    /// tint over an olive-khaki texture cannot pass falsely.
    #[test]
    fn arena_art_pass_1_r2_spawned_clearing_and_logs_are_never_brown_beige() {
        use bevy::mesh::VertexAttributeValues;
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../assets");
        for id in [ExpeditionId::StaveholdPackHunt, ExpeditionId::ThresholdSentryVault] {
            let mut app = arena_harness();
            app.add_plugins((
                AssetPlugin {
                    file_path: root.to_string_lossy().into_owned(),
                    watch_for_changes_override: Some(false),
                    use_asset_processor_override: Some(false),
                    ..AssetPlugin::default()
                },
                bevy::image::ImagePlugin::default(),
            ))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_resource::<crate::climate_plane::AmbientcgTexCache>();
            unlock_via_muster(&mut app);
            app.world_mut()
                .resource_mut::<EndgameArenaState>()
                .deploy_expedition(id, Vec3::ZERO);
            for _ in 0..3 {
                app.update();
            }
            let world = app.world_mut();
            let mut q = world.query_filtered::<(&Mesh3d, &MeshMaterial3d<StandardMaterial>), With<ArenaWorldEntity>>();
            let rows: Vec<(Handle<Mesh>, Handle<StandardMaterial>)> =
                q.iter(world).map(|(m, mat)| (m.0.clone(), mat.0.clone())).collect();
            let meshes = world.resource::<Assets<Mesh>>();
            let mats = world.resource::<Assets<StandardMaterial>>();
            let mut clearing = 0;
            let mut logs = 0;
            for (mh, math) in rows {
                let Some(mat) = mats.get(&math) else { continue };
                let mesh = meshes.get(&mh);
                let is_skirt = mesh
                    .and_then(|m| m.attribute(Mesh::ATTRIBUTE_COLOR))
                    .is_some_and(|a| matches!(a, VertexAttributeValues::Float32x4(_)));
                let is_log = mat.base_color == ARENA_LOG_WOOD;
                // Flat ground patches: clearing patch meshes carry planar UVs in metres.
                let is_patch = mesh.is_some_and(|m| {
                    matches!(m.attribute(Mesh::ATTRIBUTE_UV_0), Some(VertexAttributeValues::Float32x2(uv)) if uv.len() == 97)
                });
                let is_slab = mat.base_color == ARENA_SLAB
                    || (mat.base_color_texture.is_some() && mat.base_color == ARENA_SLAB_TINT);
                if !(is_skirt || is_log || is_patch || is_slab) {
                    continue;
                }
                if is_log {
                    logs += 1;
                } else {
                    clearing += 1;
                }
                let mut c = mat.base_color.to_srgba();
                if mat.base_color_texture.is_some() {
                    // Mean sRGB of the texture's colour map, read from disk.
                    let path = root.join(format!(
                        "textures/ambientcg/{}/color.png",
                        if is_slab { "Rock022" } else { ARENA_CLEARING_TEX }
                    ));
                    let img = bevy::image::Image::from_buffer(
                        &std::fs::read(&path).expect("texture colour map on disk"),
                        bevy::image::ImageType::Extension("png"),
                        bevy::image::CompressedImageFormats::NONE,
                        true,
                        bevy::image::ImageSampler::Default,
                        bevy::asset::RenderAssetUsages::default(),
                    )
                    .expect("decode texture")
                    .convert(bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb)
                    .expect("rgba8");
                    let data = img.data.as_ref().expect("texture pixels");
                    let n = (data.len() / 4) as f32;
                    let mut mean = [0.0f32; 3];
                    for px in data.as_chunks::<4>().0 {
                        for (m, v) in mean.iter_mut().zip(px.iter()) {
                            *m += *v as f32 / 255.0;
                        }
                    }
                    for m in mean.iter_mut() {
                        *m /= n;
                    }
                    c.red *= mean[0];
                    c.green *= mean[1];
                    c.blue *= mean[2];
                }
                let eff = Color::srgb(c.red, c.green, c.blue);
                assert!(
                    !crate::climate_plane::is_brown_beige_family(eff),
                    "{id:?}: spawned {} material is brown/beige: {eff:?} (tint {:?}, textured {})",
                    if is_log { "log/stump" } else { "clearing" },
                    mat.base_color.to_srgba(),
                    mat.base_color_texture.is_some()
                );
                if !is_log {
                    assert!(
                        c.blue >= c.red,
                        "{id:?}: spawned clearing material must read cool (blue >= red): {eff:?}"
                    );
                }
            }
            assert!(clearing >= 5, "{id:?}: clearing surfaces checked: {clearing}");
            if id == ExpeditionId::StaveholdPackHunt {
                assert!(logs >= 1, "stavehold logs/stumps checked: {logs}");
            }
        }
        // Textured path, checked from the constants so it holds even when the texture
        // maps are not found from the test's asset root: each cool tint times its
        // texture's mean colour must be cool and outside the banned family.
        let mean_of = |id: &str| -> [f32; 3] {
            let path = root.join(format!("textures/ambientcg/{id}/color.png"));
            let img = bevy::image::Image::from_buffer(
                &std::fs::read(&path).expect("texture colour map on disk"),
                bevy::image::ImageType::Extension("png"),
                bevy::image::CompressedImageFormats::NONE,
                true,
                bevy::image::ImageSampler::Default,
                bevy::asset::RenderAssetUsages::default(),
            )
            .expect("decode texture")
            .convert(bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb)
            .expect("rgba8");
            let data = img.data.expect("texture pixels");
            let n = (data.len() / 4) as f32;
            let mut mean = [0.0f32; 3];
            for px in data.as_chunks::<4>().0 {
                for (m, v) in mean.iter_mut().zip(px.iter()) {
                    *m += *v as f32 / 255.0;
                }
            }
            for m in mean.iter_mut() {
                *m /= n;
            }
            mean
        };
        let stone = mean_of(ARENA_CLEARING_TEX);
        let rock = mean_of("Rock022");
        for (what, tint, mean) in [
            ("fringe", ARENA_FRINGE_TINT, stone),
            ("skirt/spill", ARENA_SKIRT_TINT, stone),
            ("floor", ARENA_FLOOR_TINT, stone),
            ("worn centre", ARENA_WORN_TINT, stone),
            ("flagstones", ARENA_SLAB_TINT, rock),
        ] {
            let t = tint.to_srgba();
            let eff = Color::srgb(t.red * mean[0], t.green * mean[1], t.blue * mean[2]);
            assert!(
                !crate::climate_plane::is_brown_beige_family(eff),
                "{what}: tint over texture mean is brown/beige: {eff:?}"
            );
            assert!(eff.to_srgba().blue >= eff.to_srgba().red, "{what} must read cool: {eff:?}");
        }
        for (what, c) in [
            ("floor fallback", ARENA_FLOOR),
            ("fringe fallback", ARENA_FRINGE),
            ("worn fallback", ARENA_WORN),
            ("slab fallback", ARENA_SLAB),
            ("logs/stumps", ARENA_LOG_WOOD),
        ] {
            assert!(
                !crate::climate_plane::is_brown_beige_family(c),
                "{what} is brown/beige: {:?}",
                c.to_srgba()
            );
        }
        // The olive-khaki Ground037 mean under the r1 warm tint would trip the check.
        assert!(crate::climate_plane::is_brown_beige_family(Color::srgb(
            0.598 * 0.86,
            0.576 * 0.80,
            0.343 * 0.66
        )));
    }

    /// Verbatim BASE copy of the arena strike notice (main 5de325ec,
    /// client/src/endgame_arena.rs:1786-1804). BASE arena kills dropped no Power Cell,
    /// so this notice is the pre-side of the rerouted arena kill path.
    struct BaseArenaNoticeCtx<'a> {
        epi: Option<&'a mut FirstHarvestEpiphany>,
    }
    struct BaseArenaNoticeEnc {
        defeated: usize,
        total: usize,
    }
    impl BaseArenaNoticeEnc {
        fn defeated_count(&self) -> usize {
            self.defeated
        }
        fn total_targets(&self) -> usize {
            self.total
        }
    }
    fn base_arena_strike_notice(
        epi: &mut FirstHarvestEpiphany,
        killed: bool,
        name: &str,
        rem_hp: u32,
        max_hp: u32,
        xp_gain: u32,
        defeated: usize,
        total: usize,
        now_secs: f64,
    ) {
        let mut ctx = BaseArenaNoticeCtx { epi: Some(epi) };
        let enc = BaseArenaNoticeEnc { defeated, total };
            let xp_suffix = if xp_gain > 0 {
                format!("  ·  +{xp_gain} Combat XP")
            } else {
                String::new()
            };

            if let Some(epi) = ctx.epi.as_deref_mut() {
                let line = if killed {
                    format!(
                        "{name} defeated! ({}/{}){xp_suffix}",
                        enc.defeated_count(),
                        enc.total_targets()
                    )
                } else {
                    format!("{name} {rem_hp} / {max_hp}{xp_suffix}")
                };
                epi.pulse_line = line;
                epi.pulse_until = now_secs + 3.8;
            }
    }

    fn pc2_outcome_char(o: Option<shared::economy_intent::PowerCellRollOutcome>) -> char {
        use shared::economy_intent::PowerCellRollOutcome as O;
        match o {
            Some(O::Dropped) => 'D',
            Some(O::Missed) => '.',
            Some(O::CapRefused) => 'C',
            None => '-',
        }
    }

    #[test]
    fn pc2_arena_allowlist_and_pre_post_kill_roll_golden() {
        use shared::economy_intent::{PowerCellRollOutcome, PowerCellSource, MATERIAL_CAP};
        let seed = shared::sim_tick::DEFAULT_WORLD_SEED;

        // Allowlist proof: only ArenaThresholdSentry and ArenaRivalDefender are eligible.
        assert_eq!(
            arena_target_power_cell_source(ArenaTargetArchetype::ThresholdSentry),
            Some(PowerCellSource::ArenaThresholdSentry)
        );
        assert_eq!(
            arena_target_power_cell_source(ArenaTargetArchetype::StrongholdDefender),
            Some(PowerCellSource::ArenaRivalDefender)
        );
        assert_eq!(arena_target_power_cell_source(ArenaTargetArchetype::AlphaProwler), None);
        assert_eq!(arena_target_power_cell_source(ArenaTargetArchetype::HeartwoodProwler), None);
        assert_eq!(arena_target_power_cell_source(ArenaTargetArchetype::StrongholdPillar), None);

        // BASE pre-side: arena kills never rolled, so cells stay 0 and no roll state exists.
        // The verbatim BASE notice for a kill is the defeat line with its Combat XP suffix.
        let mut epi = FirstHarvestEpiphany::default();
        base_arena_strike_notice(&mut epi, true, "Threshold Sentry", 0, 48, 12, 1, 3, 10.0);
        assert_eq!(epi.pulse_line, "Threshold Sentry defeated! (1/3)  ·  +12 Combat XP");
        assert_eq!(epi.pulse_until, 13.8);

        // Non-eligible kills leave ordinal, dry_kills and cells unchanged (outcome None).
        let mut mats = crate::hunt_skin::Materials::default();
        let mut rolls = crate::hunt_skin::PowerCellRollState::default();
        for arch in [
            ArenaTargetArchetype::AlphaProwler,
            ArenaTargetArchetype::HeartwoodProwler,
            ArenaTargetArchetype::StrongholdPillar,
        ] {
            assert_eq!(apply_arena_kill_power_cell_roll(arch, &mut mats, &mut rolls, seed), None);
        }
        assert_eq!((rolls.ordinal, rolls.dry_kills, mats.cells), (0, 0, 0));

        // POST arena sentries (foe id 2), DEFAULT_WORLD_SEED, 12 kills from ordinal 0:
        // exact (ordinal, dry_kills, cells, outcome) after each kill.
        let mut mats = crate::hunt_skin::Materials::default();
        let mut rolls = crate::hunt_skin::PowerCellRollState::default();
        let mut rows = Vec::new();
        let mut seq = String::new();
        for _ in 0..12 {
            let out = apply_arena_kill_power_cell_roll(
                ArenaTargetArchetype::ThresholdSentry,
                &mut mats,
                &mut rolls,
                seed,
            );
            seq.push(pc2_outcome_char(out));
            rows.push((rolls.ordinal, rolls.dry_kills, mats.cells));
        }
        assert_eq!(seq, ".....D....D.");
        assert_eq!(
            rows,
            vec![
                (1, 1, 0),
                (2, 2, 0),
                (3, 3, 0),
                (4, 4, 0),
                (5, 5, 0),
                (6, 0, 1),
                (7, 1, 1),
                (8, 2, 1),
                (9, 3, 1),
                (10, 4, 1),
                (11, 0, 2),
                (12, 1, 2),
            ]
        );

        // POST arena Rival defenders (foe id 3), DEFAULT_WORLD_SEED, 12 kills from ordinal 0,
        // including the hidden pity drop on kill 11 after 8 dry kills (outcome Dropped).
        let mut mats = crate::hunt_skin::Materials::default();
        let mut rolls = crate::hunt_skin::PowerCellRollState::default();
        let mut rows = Vec::new();
        let mut seq = String::new();
        for _ in 0..12 {
            let out = apply_arena_kill_power_cell_roll(
                ArenaTargetArchetype::StrongholdDefender,
                &mut mats,
                &mut rolls,
                seed,
            );
            seq.push(pc2_outcome_char(out));
            rows.push((rolls.ordinal, rolls.dry_kills, mats.cells));
        }
        assert_eq!(seq, ".D........D.");
        assert_eq!(
            rows,
            vec![
                (1, 1, 0),
                (2, 0, 1),
                (3, 1, 1),
                (4, 2, 1),
                (5, 3, 1),
                (6, 4, 1),
                (7, 5, 1),
                (8, 6, 1),
                (9, 7, 1),
                (10, 8, 1),
                (11, 0, 2),
                (12, 1, 2),
            ]
        );

        // POST cap at 50 on the Rival pity kill (ordinal 10, dry 8): CapRefused, cells 50,
        // ordinal advances to 11, pity kept at 8.
        let mut mats = crate::hunt_skin::Materials { cells: MATERIAL_CAP, ..Default::default() };
        let mut rolls = crate::hunt_skin::PowerCellRollState { ordinal: 10, dry_kills: 8 };
        let cap_out = apply_arena_kill_power_cell_roll(
            ArenaTargetArchetype::StrongholdDefender,
            &mut mats,
            &mut rolls,
            seed,
        );
        assert_eq!(cap_out, Some(PowerCellRollOutcome::CapRefused));
        assert_eq!((rolls.ordinal, rolls.dry_kills, mats.cells), (11, 8, MATERIAL_CAP));

        // POST cap at 50 on the arena sentry natural drop at ordinal 5: CapRefused, ordinal 6.
        let mut mats = crate::hunt_skin::Materials { cells: MATERIAL_CAP, ..Default::default() };
        let mut rolls = crate::hunt_skin::PowerCellRollState { ordinal: 5, dry_kills: 5 };
        let cap_out = apply_arena_kill_power_cell_roll(
            ArenaTargetArchetype::ThresholdSentry,
            &mut mats,
            &mut rolls,
            seed,
        );
        assert_eq!(cap_out, Some(PowerCellRollOutcome::CapRefused));
        assert_eq!((rolls.ordinal, rolls.dry_kills, mats.cells), (6, 5, MATERIAL_CAP));
    }

    fn pc2_step(app: &mut App, secs: f32) {
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f32(secs),
        ));
        app.update();
    }

    /// Fights the current encounter until one target is down, returning the pulse line shown.
    fn pc2_kill_one(app: &mut App) -> String {
        let before = app
            .world()
            .resource::<EndgameArenaState>()
            .active
            .as_ref()
            .map_or(0, |e| e.defeated_count());
        for _ in 0..80 {
            let next_home = {
                let arena = app.world().resource::<EndgameArenaState>();
                let Some(enc) = arena.active.as_ref() else { break };
                if enc.defeated_count() > before {
                    break;
                }
                enc.targets.iter().find(|t| t.alive()).map(|t| t.home)
            };
            let Some([tx, tz]) = next_home else { break };
            app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(tx, 0.9, tz + 1.8);
            app.world_mut().resource_mut::<CombatState>().strikes += 1;
            pc2_step(app, 0.05);
        }
        app.world().resource::<FirstHarvestEpiphany>().pulse_line.clone()
    }

    #[test]
    fn pc2_arena_drop_kill_keeps_defeat_and_combat_xp_notice_then_shows_cell_line() {
        use crate::hunt_skin::{PowerCellRollState, Materials};
        for (stronghold, pity_ordinal) in [(false, false), (true, false), (true, true)] {
            let mut app = arena_harness();
            app.init_resource::<Materials>().init_resource::<PowerCellRollState>();
            unlock_via_muster(&mut app);
            if stronghold {
                assert!(app
                    .world_mut()
                    .resource_mut::<EndgameArenaState>()
                    .deploy_stronghold(StrongholdId::StaveholdGate, Vec3::ZERO));
            } else {
                assert!(app
                    .world_mut()
                    .resource_mut::<EndgameArenaState>()
                    .deploy_expedition(ExpeditionId::ThresholdSentryVault, Vec3::ZERO));
            }
            pc2_step(&mut app, 0.05);
            // Ordinal 5 on an arena sentry and ordinal 1 on a Rival are natural drops;
            // ordinal 10 / dry 8 on a Rival is the hidden pity drop.
            *app.world_mut().resource_mut::<PowerCellRollState>() = if pity_ordinal {
                PowerCellRollState { ordinal: 10, dry_kills: 8 }
            } else if stronghold {
                PowerCellRollState { ordinal: 1, dry_kills: 1 }
            } else {
                PowerCellRollState { ordinal: 5, dry_kills: 5 }
            };
            let line = pc2_kill_one(&mut app);
            let cells = app.world().resource::<Materials>().cells;
            assert_eq!(cells, 1, "drop kill grants one cell (stronghold={stronghold})");
            let name = if stronghold { "Rival Gate Warden" } else { "Threshold Sentry" };
            let want_prefix = format!("{name} defeated! (1/3)");
            assert!(line.starts_with(&want_prefix), "defeat notice kept, got {line:?}");
            assert_ne!(line, crate::hunt_skin::added_line(crate::hunt_skin::POWER_CELL));

            // Verbatim BASE notice for the same kill, with the XP the live strike paid.
            let xp: u32 = line
                .rsplit_once("  ·  +")
                .and_then(|(_, r)| r.strip_suffix(" Combat XP"))
                .and_then(|n| n.parse().ok())
                .unwrap_or(0);
            let mut epi = FirstHarvestEpiphany::default();
            base_arena_strike_notice(&mut epi, true, name, 0, 48, xp, 1, 3, 0.0);
            assert_eq!(line, epi.pulse_line, "notice text identical to BASE");

            // After the defeat notice runs its time, the existing pulse line shows the cell line.
            for _ in 0..50 {
                pc2_step(&mut app, 0.1);
            }
            assert_eq!(
                app.world().resource::<FirstHarvestEpiphany>().pulse_line,
                crate::hunt_skin::added_line(crate::hunt_skin::POWER_CELL)
            );
        }
    }
}
