//! ENDGAME-ARENA-1 — Playable 3D Instanced Expeditions & Weekly Guild War Stronghold Skirmishes.
//!
//! Launching an Instanced Expedition or Rally Assault from War & Endgame (=) no longer resolves
//! as instant menu text. Instead, once the player unlocks deployment (completing Warden Vance's
//! Sanctuary Muster or reaching Level 2 in any discipline), pressing Deploy closes the panel,
//! moves the player into the Sanctuary Prime Encounter Staging Clearing, spawns 3D arena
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
use crate::skill_xp::{level_for_xp, SkillXp};
use crate::starting_quests::{QuestPhase, StartingQuestState};
use crate::terrain::terrace_height;
use crate::title_screen::LaunchDoor;
use crate::ui_kit;

// --- Constants -----------------------------------------------------------------------------------

/// Sanctuary Prime open East/Southeast staging clearing (completely clear of inner courtyard
/// props, Forge, Ore Veins, Warden Vance, Stavehold Gate, Prowler, and Threshold Sentry).
pub const ARENA_CENTER: [f32; 2] = [17.0, 14.0];
/// Player deployment spawn inside the south rim of the staging clearing, facing North (-Z).
pub const ARENA_PLAYER_SPAWN: Vec3 = Vec3::new(17.0, 0.9, 17.5);
/// Default fallback return position in Sanctuary Prime if SoftPresence was absent.
pub const SANCTUARY_FALLBACK_RETURN: Vec3 = Vec3::new(0.0, 0.9, 0.0);
/// Hexagonal boundary pylon ring radius around `ARENA_CENTER`.
pub const ARENA_RADIUS: f32 = 7.5;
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
            Self::Expedition(ExpeditionId::HeartwoodCanopyBreach) => "Stalkers Cleared",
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
            },
            ArenaTargetSpec {
                id: ARENA_TARGET_ID_BASE + 1,
                name: "Stavehold Flanker",
                archetype: ArenaTargetArchetype::AlphaProwler,
                home: [cx - 2.3, cz - 0.8],
                max_hp: 32,
                hp: 32,
                scale: 1.0,
                hit_flash: 0.0,
                attack_timer: 1.4,
            },
            ArenaTargetSpec {
                id: ARENA_TARGET_ID_BASE + 2,
                name: "Alpha Pack Leader",
                archetype: ArenaTargetArchetype::AlphaProwler,
                home: [cx + 2.3, cz - 0.8],
                max_hp: 40,
                hp: 40,
                scale: 1.24,
                hit_flash: 0.0,
                attack_timer: 0.2,
            },
        ],
        ArenaEncounterKind::Expedition(ExpeditionId::HeartwoodCanopyBreach) => vec![
            ArenaTargetSpec {
                id: ARENA_TARGET_ID_BASE,
                name: "Heartwood Stalker",
                archetype: ArenaTargetArchetype::HeartwoodProwler,
                home: [cx, cz + 0.8],
                max_hp: 40,
                hp: 40,
                scale: 1.05,
                hit_flash: 0.0,
                attack_timer: 0.7,
            },
            ArenaTargetSpec {
                id: ARENA_TARGET_ID_BASE + 1,
                name: "Canopy Lurker",
                archetype: ArenaTargetArchetype::HeartwoodProwler,
                home: [cx - 2.3, cz - 0.8],
                max_hp: 40,
                hp: 40,
                scale: 1.05,
                hit_flash: 0.0,
                attack_timer: 1.3,
            },
            ArenaTargetSpec {
                id: ARENA_TARGET_ID_BASE + 2,
                name: "Heartwood Matriarch",
                archetype: ArenaTargetArchetype::HeartwoodProwler,
                home: [cx + 2.3, cz - 0.8],
                max_hp: 48,
                hp: 48,
                scale: 1.30,
                hit_flash: 0.0,
                attack_timer: 0.3,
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
            },
            ArenaTargetSpec {
                id: ARENA_TARGET_ID_BASE + 1,
                name: "Vault Sentinel",
                archetype: ArenaTargetArchetype::ThresholdSentry,
                home: [cx - 2.3, cz - 0.8],
                max_hp: 48,
                hp: 48,
                scale: 1.0,
                hit_flash: 0.0,
                attack_timer: 1.5,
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

/// Result of one landed player strike inside an active arena encounter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArenaStrikeHit {
    pub name: &'static str,
    pub rem_hp: u32,
    pub max_hp: u32,
    pub home: [f32; 2],
    pub killed: bool,
    pub cleared: bool,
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
                left: Val::Percent(50.0),
                margin: UiRect::left(Val::Px(-270.0)),
                width: Val::Px(540.0),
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
                left: Val::Percent(50.0),
                margin: UiRect::left(Val::Px(-310.0)),
                width: Val::Px(620.0),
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

// --- 3D Arena World Spawning & Despawning --------------------------------------------------------

fn spawn_arena_world_entities(
    mut commands: Commands,
    mut arena: ResMut<EndgameArenaState>,
    existing: Query<Entity, With<ArenaWorldEntity>>,
    mut meshes: Option<ResMut<Assets<Mesh>>>,
    mut materials: Option<ResMut<Assets<StandardMaterial>>>,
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
        base_color: Color::srgb(0.24, 0.22, 0.28),
        perceptual_roughness: 0.85,
        ..default()
    });
    let beacon_color = if is_stronghold {
        Color::srgb(0.95, 0.62, 0.18)
    } else {
        Color::srgb(0.68, 0.44, 0.96)
    };
    let beacon_mat = materials.add(StandardMaterial {
        base_color: beacon_color,
        emissive: LinearRgba::from(beacon_color) * 2.4,
        ..default()
    });

    // 6 hexagonal arena boundary pylons + 12 perimeter glow stones
    let plinth_mesh = meshes.add(Cuboid::new(0.95, 0.45, 0.95));
    let shaft_mesh = meshes.add(Cylinder::new(0.26, 2.7));
    let crystal_mesh = meshes.add(Cuboid::new(0.42, 0.72, 0.42));
    let marker_mesh = meshes.add(Cylinder::new(0.22, 0.14));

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
                    Transform::from_xyz(0.0, 0.22, 0.0),
                ));
                p.spawn((
                    Mesh3d(shaft_mesh.clone()),
                    MeshMaterial3d(stone_mat.clone()),
                    Transform::from_xyz(0.0, 1.6, 0.0),
                ));
                p.spawn((
                    Mesh3d(crystal_mesh.clone()),
                    MeshMaterial3d(beacon_mat.clone()),
                    Transform::from_xyz(0.0, 3.3, 0.0)
                        .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_4)),
                ));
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
            MeshMaterial3d(beacon_mat.clone()),
            Transform::from_xyz(mx, my + 0.08, mz),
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
        base_color: Color::srgb(0.46, 0.20, 0.18),
        perceptual_roughness: 0.78,
        ..default()
    });
    let heartwood_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.42, 0.28),
        perceptual_roughness: 0.72,
        ..default()
    });
    let sentry_hull_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.36, 0.40, 0.48),
        metallic: 0.55,
        perceptual_roughness: 0.42,
        ..default()
    });
    let sentry_core_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.98, 0.62, 0.16),
        emissive: LinearRgba::new(2.8, 1.3, 0.25, 1.0),
        ..default()
    });
    let warden_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.28, 0.14, 0.22),
        metallic: 0.4,
        perceptual_roughness: 0.5,
        ..default()
    });
    let crest_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.90, 0.24, 0.26),
        emissive: LinearRgba::new(2.4, 0.4, 0.4, 1.0),
        ..default()
    });

    let sentry_body = meshes.add(Cuboid::new(0.92, 1.25, 0.78));
    let sentry_pod = meshes.add(Cuboid::new(0.36, 0.52, 0.48));
    let sentry_visor = meshes.add(Cuboid::new(0.62, 0.22, 0.14));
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
                            Transform::from_xyz(0.0, 1.05, 0.0),
                        ));
                        root.spawn((
                            Mesh3d(sentry_pod.clone()),
                            MeshMaterial3d(sentry_hull_mat.clone()),
                            Transform::from_xyz(-0.66, 1.35, 0.0),
                        ));
                        root.spawn((
                            Mesh3d(sentry_pod.clone()),
                            MeshMaterial3d(sentry_hull_mat.clone()),
                            Transform::from_xyz(0.66, 1.35, 0.0),
                        ));
                        root.spawn((
                            Mesh3d(sentry_visor.clone()),
                            MeshMaterial3d(sentry_core_mat.clone()),
                            Transform::from_xyz(0.0, 1.32, 0.42),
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
}

fn arena_combat_tick(
    mut commands: Commands,
    mut arena: ResMut<EndgameArenaState>,
    mut endgame: ResMut<EndgameState>,
    mut group: ResMut<GroupState>,
    mut ctx: ArenaCombatCtx,
    mut last_strikes: Local<u32>,
) {
    let dt = ctx.time.delta_secs();
    let now_secs = ctx.time.elapsed_secs_f64();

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
            let Some(ArenaStrikeHit {
                name,
                rem_hp,
                max_hp,
                home,
                killed,
                cleared,
            }) = apply_arena_strike(enc, player_xz, strike_dmg)
            else {
                if let Some(epi) = ctx.epi.as_deref_mut() {
                    epi.pulse_line = "Move closer to an encounter target to strike.".to_string();
                    epi.pulse_until = now_secs + 2.5;
                }
                break;
            };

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
            if let Some(epi) = ctx.epi.as_deref_mut() {
                let line = if killed {
                    format!(
                        "{name} defeated! ({}/{})",
                        enc.defeated_count(),
                        enc.total_targets()
                    )
                } else {
                    format!("{name} {rem_hp} / {max_hp}")
                };
                epi.pulse_line = line;
                epi.pulse_until = now_secs + 3.8;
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

        // Player moved to arena staging clearing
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
}
