//! WORKER-DROID-1 — Sanctuary earnable Mining Worker Droid (Coalition / Cydruid utility harvester).
//!
//! Implements Sherif's rulings:
//! - Earned, never free (t3251u 2a): crafted at the Sanctuary Forge for 2 Ore + 2 Scrap (+30 Smithing XP),
//!   open to any player who earns it. Never gifted at spawn.
//! - Better than ARK dinos (t3252u): obstacle-aware steering + bounded stuck-recovery watchdog +
//!   Sanctuary bounds clamp, guaranteeing clean pathing, zero getting stuck or lost, and completed jobs.
//! - Progressive automation (t3280u, t3136u): autonomously mines ready Ore Veins (syncing tired/regrow
//!   with ore_vein.rs), fires a visible gold-cyan mining beam & sparks, flies back to the Forge, and
//!   deposits +1 Ore directly into unified Inventory ("Inventory" / "Inventory full", never "Satchel").
//! - Vivid regal palette: polished steel-cobalt, cool steel-slate, regal gold trim, emissive cyan optic
//!   and gold-amber beam — zero brown/beige/mud and zero green-skin leaks.
//! - Clean input: E at the Forge stays 100% owned by FORGE-1 (Forged Blade). V opens the Sanctuary Forge
//!   Mining Droid craft panel while unowned, and toggles Deploy/Recall directly once owned; Enter crafts on
//!   the open panel (ignored while Warden Vance's quest dialogue is open), Esc closes it. Zero greyed buttons
//!   (UI-DOCTRINE-1).

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::ui::UiTargetCamera;
use bevy::ui_widgets::Button;
use bevy::ui::Pressed;
use shared::hex_travel::PlaceId;

use crate::fight_end::TAKE_REACH;
use crate::first_harvest_epiphany::FirstHarvestEpiphany;
use crate::forge::{ForgeAnvil, FORGE_PULSE_SECS, SANCTUARY_FORGE_SPOT};
use crate::hex_travel::HexTravelState;
use crate::human_presence::SoftPresence;
use crate::hunt_skin::{add_capped, Materials, ADDED_SECS, MATERIAL_CAP};
use crate::living_ecology::{
    YARD_CRYSTAL_R, YARD_CRYSTAL_SPOTS, YARD_ROCK_R, YARD_ROCK_SPOTS, YARD_TREE_SPOTS, YARD_TRUNK_R,
};
use crate::local_settings::MasterMuteGain;
use crate::ore_vein::{OreVein, REGROW_SECS, SANCTUARY_VEINS};
use crate::skill_xp::{SkillXp, SMITHING};
use crate::starting_quests::QUEST_GIVER_SPOT;
use crate::title_screen::{HouseLabel, LaunchDoor};
use crate::ui_above_world::{LivedUiCamera, LivedUiPlate, LIVED_UI_Z_LEDGER};
use crate::ui_kit;

// ---- Plain player-facing names & copy (Sherif veto list; zero "Satchel") ----
pub const DROID_NAME: &str = "Mining Droid";
pub const DROID_ORE_COST: u32 = 2;
pub const DROID_SCRAP_COST: u32 = 2;
pub const DROID_CRAFT_XP: u32 = 30;

pub const DROID_CRAFTED_LINE: &str = "Mining Droid crafted";
pub const DROID_NEED_LINE: &str = "Need 2 Ore, 2 Scrap";
pub const DROID_AT_FORGE_LINE: &str = "Walk to Sanctuary Forge";
pub const DROID_DEPLOYED_LINE: &str = "Mining Droid deployed";
pub const DROID_RECALLED_LINE: &str = "Mining Droid recalled";
pub const DROID_DEPOSIT_LINE: &str = "Mining Droid deposited +1 Ore";
pub const DROID_FULL_LINE: &str = "Mining Droid paused · Inventory full";
pub const DROID_WAITING_LINE: &str = "Mining Droid waiting for Ore Vein";

/// Sanctuary Forge Droid panel width (logical px), matching starting_quests.rs.
pub const PANEL_WIDTH_PX: f32 = 460.0;
/// Overhead status pill dimensions (logical px).
const PILL_W_PX: f32 = 152.0;
const PILL_H_PX: f32 = 40.0;
/// Metres above droid hover centre where the overhead status pill sits.
const PILL_LIFT_M: f32 = 0.95;

// ---- Movement, steering & bounds constants ----
pub const DROID_SPEED: f32 = 4.6;
pub const DROID_HOVER_Y: f32 = 1.05;
pub const DROID_WORK_RANGE: f32 = 1.45;
pub const DROID_FORGE_RANGE: f32 = 1.55;
pub const DROID_MINE_SECS: f32 = 2.6;
pub const DROID_DEPOSIT_SECS: f32 = 0.65;
pub const DROID_BODY_R: f32 = 0.45;
/// Hard Sanctuary bounds clamp. SANCTUARY-ORE-OUTCROPS-1: the mining droid may leave the paved plate
/// to reach starter Ore Veins on the rocky court rim, and stays 1.5 m inside COURT_RADIUS (42 m).
pub const SANCTUARY_BOUNDS: f32 = crate::terrain::COURT_RADIUS - 1.5;

// ---- Vivid regal palette (zero brown/beige/mud, zero foliage-green leaks) ----
pub const DROID_CHASSIS: [f32; 3] = [0.14, 0.28, 0.62];
pub const DROID_ARMOR_SLATE: [f32; 3] = [0.22, 0.34, 0.58];
pub const DROID_GOLD_TRIM: [f32; 3] = [0.98, 0.80, 0.20];
pub const DROID_OPTIC_CYAN: [f32; 3] = [0.16, 0.90, 1.00];
pub const DROID_BEAM_GOLD: [f32; 3] = [1.00, 0.86, 0.24];

pub const DROID_PALETTE: [[f32; 3]; 5] = [
    DROID_CHASSIS,
    DROID_ARMOR_SLATE,
    DROID_GOLD_TRIM,
    DROID_OPTIC_CYAN,
    DROID_BEAM_GOLD,
];

/// True for any WORKER-DROID-1 Pulse toast so Classic & Minimal clean HUD both show it.
pub fn pulse_line_is_worker_droid(line: &str) -> bool {
    matches!(
        line,
        DROID_CRAFTED_LINE
            | DROID_NEED_LINE
            | DROID_AT_FORGE_LINE
            | DROID_DEPLOYED_LINE
            | DROID_RECALLED_LINE
            | DROID_DEPOSIT_LINE
            | DROID_FULL_LINE
            | DROID_WAITING_LINE
    )
}

/// Default dock position just beside the Sanctuary Forge hearth.
pub fn forge_dock_pos() -> Vec2 {
    Vec2::new(SANCTUARY_FORGE_SPOT[0] + 1.45, SANCTUARY_FORGE_SPOT[1] + 0.35)
}

/// Autonomous job state for the Sanctuary Mining Droid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DroidJob {
    IdleAtForge,
    MovingToVein { vein_index: usize },
    MiningVein { vein_index: usize, progress: f32 },
    ReturningToForge,
    Depositing { progress: f32 },
    WaitingForVein,
    InventoryFull,
}

impl DroidJob {
    pub const fn short_label(self) -> &'static str {
        match self {
            Self::IdleAtForge => "Ready",
            Self::MovingToVein { .. } => "Moving",
            Self::MiningVein { .. } => "Mining",
            Self::ReturningToForge => "Returning",
            Self::Depositing { .. } => "Depositing",
            Self::WaitingForVein => "Waiting",
            Self::InventoryFull => "Paused · Full",
        }
    }
}

/// Obstacles the Mining Droid steers around in Sanctuary.
#[derive(Debug, Clone, Copy)]
pub struct SteerObstacle {
    pub center: Vec2,
    pub radius: f32,
}

/// Builds the static Sanctuary obstacle list, omitting the active target (Forge or target Ore Vein).
pub fn sanctuary_obstacles(ignore_forge: bool, ignore_vein: Option<usize>) -> Vec<SteerObstacle> {
    let mut obs = Vec::with_capacity(20);
    if !ignore_forge {
        obs.push(SteerObstacle {
            center: Vec2::from_array(SANCTUARY_FORGE_SPOT),
            radius: 1.25,
        });
    }
    obs.push(SteerObstacle {
        center: Vec2::from_array(QUEST_GIVER_SPOT),
        radius: 0.85,
    });
    for spot in YARD_TREE_SPOTS {
        obs.push(SteerObstacle {
            center: Vec2::new(spot.x, spot.z),
            radius: YARD_TRUNK_R + 0.45,
        });
    }
    for spot in YARD_ROCK_SPOTS {
        obs.push(SteerObstacle {
            center: Vec2::new(spot.x, spot.z),
            radius: YARD_ROCK_R + 0.35,
        });
    }
    for spot in YARD_CRYSTAL_SPOTS {
        obs.push(SteerObstacle {
            center: Vec2::new(spot.x, spot.z),
            radius: YARD_CRYSTAL_R + 0.35,
        });
    }
    for (idx, vein) in SANCTUARY_VEINS.iter().enumerate() {
        if ignore_vein != Some(idx) {
            obs.push(SteerObstacle {
                center: Vec2::from_array(*vein),
                radius: 1.05,
            });
        }
    }
    obs
}

/// Steering watchdog state for bounded anti-stuck recovery.
#[derive(Debug, Clone, Copy)]
pub struct SteerWatchdog {
    pub stuck_timer: f32,
    pub last_goal_dist: f32,
    pub sidestep_sign: f32,
    pub sidestep_timer: f32,
}

impl Default for SteerWatchdog {
    fn default() -> Self {
        Self {
            stuck_timer: 0.0,
            last_goal_dist: f32::MAX,
            sidestep_sign: 1.0,
            sidestep_timer: 0.0,
        }
    }
}

impl SteerWatchdog {
    pub fn reset(&mut self) {
        self.stuck_timer = 0.0;
        self.last_goal_dist = f32::MAX;
        self.sidestep_timer = 0.0;
    }
}

/// Advances the droid one tick toward goal with obstacle-aware tangential steering,
/// bounded stuck-recovery sidestepping, hard obstacle push-out, and Sanctuary bounds clamping.
/// Returns (new_pos, new_yaw).
pub fn steer_step(
    pos: Vec2,
    goal: Vec2,
    dt: f32,
    obstacles: &[SteerObstacle],
    watchdog: &mut SteerWatchdog,
) -> (Vec2, f32) {
    let dt = dt.clamp(0.0, 0.1);
    if dt <= 0.0 {
        let delta = goal - pos;
        let yaw = if delta.length_squared() > 1e-6 {
            delta.x.atan2(delta.y)
        } else {
            0.0
        };
        return (clamp_sanctuary(pos), yaw);
    }

    let to_goal = goal - pos;
    let dist = to_goal.length();
    if dist < 1e-4 {
        return (clamp_sanctuary(pos), 0.0);
    }
    let goal_dir = to_goal / dist;

    // Watchdog progress check: if progress toward goal stalls, trigger a lateral sidestep arc.
    let progress = watchdog.last_goal_dist - dist;
    if watchdog.last_goal_dist < f32::MAX && progress < 0.08 * DROID_SPEED * dt {
        watchdog.stuck_timer += dt;
        if watchdog.stuck_timer >= 0.45 {
            watchdog.stuck_timer = 0.0;
            watchdog.sidestep_timer = 0.80;
            watchdog.sidestep_sign = -watchdog.sidestep_sign;
        }
    } else {
        watchdog.stuck_timer = (watchdog.stuck_timer - dt * 1.5).max(0.0);
    }
    watchdog.last_goal_dist = dist;

    // Combine goal attraction with smooth radial + tangential obstacle avoidance.
    let mut steer = goal_dir;
    for obs in obstacles {
        let diff = pos - obs.center;
        let d = diff.length();
        let clear = obs.radius + DROID_BODY_R;
        let feel = clear + 1.05;
        if d < feel {
            let away = if d > 1e-4 {
                diff / d
            } else {
                Vec2::new(-goal_dir.y, goal_dir.x) * watchdog.sidestep_sign
            };
            let weight = ((feel - d) / (feel - clear).max(0.25)).clamp(0.0, 2.5);
            let tangent = Vec2::new(-away.y, away.x) * watchdog.sidestep_sign;
            steer += away * (1.35 * weight) + tangent * (1.45 * weight);
        }
    }

    if watchdog.sidestep_timer > 0.0 {
        watchdog.sidestep_timer = (watchdog.sidestep_timer - dt).max(0.0);
        let lateral = Vec2::new(-goal_dir.y, goal_dir.x) * watchdog.sidestep_sign;
        steer = (steer + lateral * 2.2).normalize_or_zero();
    }

    let dir = steer.normalize_or_zero();
    let step_len = (DROID_SPEED * dt).min(dist);
    let mut next = pos + dir * step_len;

    // Hard overlap resolution so the droid never clips through any obstacle.
    for obs in obstacles {
        let diff = next - obs.center;
        let d = diff.length();
        let min_d = obs.radius + DROID_BODY_R;
        if d < min_d {
            let push = if d > 1e-4 {
                diff / d
            } else {
                Vec2::new(-goal_dir.y, goal_dir.x) * watchdog.sidestep_sign
            };
            next = obs.center + push * min_d;
        }
    }

    let clamped = clamp_sanctuary(next);
    let move_delta = clamped - pos;
    let yaw = if move_delta.length_squared() > 1e-6 {
        move_delta.x.atan2(move_delta.y)
    } else {
        goal_dir.x.atan2(goal_dir.y)
    };
    (clamped, yaw)
}

/// Clamps any XZ point strictly inside the Sanctuary court rim.
pub fn clamp_sanctuary(p: Vec2) -> Vec2 {
    let r = p.length();
    if r > SANCTUARY_BOUNDS {
        p * (SANCTUARY_BOUNDS / r)
    } else {
        p
    }
}

/// Selects the nearest ready Ore Vein index from pos given each vein tired timer.
pub fn pick_ready_vein(pos: Vec2, tired_timers: &[f32]) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;
    for (idx, spot) in SANCTUARY_VEINS.iter().enumerate() {
        let tired = tired_timers.get(idx).copied().unwrap_or(f32::MAX);
        if tired > 0.0 {
            continue;
        }
        let d = pos.distance(Vec2::from_array(*spot));
        if best.is_none_or(|(_, bd)| d < bd) {
            best = Some((idx, d));
        }
    }
    best.map(|(i, _)| i)
}

/// Outcome of attempting to craft the Mining Droid at the Sanctuary Forge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CraftOutcome {
    Crafted,
    AlreadyOwned,
    TooFarFromForge,
    NotEnoughMaterials,
}

/// Live state for the player's earnable Mining Worker Droid.
#[derive(Resource, Debug, Clone)]
pub struct WorkerDroidState {
    pub owned: bool,
    pub deployed: bool,
    pub panel_open: bool,
    pub job: DroidJob,
    pub pos: Vec2,
    pub yaw: f32,
    pub carrying_ore: u32,
    pub deposited_total: u32,
    pub watchdog: SteerWatchdog,
    pub full_toast_sent: bool,
    pub wait_toast_sent: bool,
}

impl Default for WorkerDroidState {
    fn default() -> Self {
        Self {
            owned: false,
            deployed: false,
            panel_open: false,
            job: DroidJob::IdleAtForge,
            pos: forge_dock_pos(),
            yaw: 0.0,
            carrying_ore: 0,
            deposited_total: 0,
            watchdog: SteerWatchdog::default(),
            full_toast_sent: false,
            wait_toast_sent: false,
        }
    }
}

impl WorkerDroidState {
    /// Attempts to craft the Mining Droid: requires standing within TAKE_REACH of Sanctuary Forge
    /// and having >= 2 Ore and >= 2 Scrap. Deducts exact materials and unlocks ownership.
    pub fn try_craft(
        &mut self,
        player_pos: Option<Vec2>,
        in_sanctuary: bool,
        materials: &mut Materials,
    ) -> CraftOutcome {
        if self.owned {
            return CraftOutcome::AlreadyOwned;
        }
        let near_forge = in_sanctuary
            && player_pos.is_some_and(|p| {
                p.distance(Vec2::from_array(SANCTUARY_FORGE_SPOT)) <= TAKE_REACH + 0.8
            });
        if !near_forge {
            return CraftOutcome::TooFarFromForge;
        }
        if materials.ore < DROID_ORE_COST || materials.scrap < DROID_SCRAP_COST {
            return CraftOutcome::NotEnoughMaterials;
        }
        materials.ore -= DROID_ORE_COST;
        materials.scrap -= DROID_SCRAP_COST;
        self.owned = true;
        self.pos = forge_dock_pos();
        self.job = DroidJob::IdleAtForge;
        self.watchdog.reset();
        CraftOutcome::Crafted
    }

    /// Deploys the Mining Droid if owned. Returns false when not yet earned.
    pub fn deploy(&mut self) -> bool {
        if !self.owned {
            return false;
        }
        if !self.deployed {
            self.deployed = true;
            self.pos = forge_dock_pos();
            self.job = if self.carrying_ore > 0 {
                DroidJob::Depositing { progress: 0.0 }
            } else {
                DroidJob::IdleAtForge
            };
            self.watchdog.reset();
            self.full_toast_sent = false;
            self.wait_toast_sent = false;
        }
        true
    }

    /// Recalls/stows the Mining Droid cleanly.
    pub fn recall(&mut self) -> bool {
        if !self.deployed {
            return false;
        }
        self.deployed = false;
        self.job = DroidJob::IdleAtForge;
        self.watchdog.reset();
        true
    }
}

/// Outcome flags emitted by one tick of the autonomous job state machine.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct DroidTickEvents {
    pub harvested_vein: Option<usize>,
    pub deposited_ore: bool,
    pub hit_inventory_full: bool,
    pub started_waiting: bool,
}

/// Pure, deterministic autonomous job step (shared by live ECS and unit tests).
pub fn step_worker_droid(
    state: &mut WorkerDroidState,
    dt: f32,
    vein_tired: &[f32],
    materials: &mut Materials,
) -> DroidTickEvents {
    let mut ev = DroidTickEvents::default();
    if !state.owned || !state.deployed {
        return ev;
    }

    match state.job {
        DroidJob::IdleAtForge => {
            if state.carrying_ore > 0 {
                state.job = DroidJob::Depositing { progress: 0.0 };
                return ev;
            }
            if materials.ore >= MATERIAL_CAP {
                state.job = DroidJob::InventoryFull;
                if !state.full_toast_sent {
                    state.full_toast_sent = true;
                    ev.hit_inventory_full = true;
                }
                return ev;
            }
            if let Some(vein_index) = pick_ready_vein(state.pos, vein_tired) {
                state.job = DroidJob::MovingToVein { vein_index };
                state.watchdog.reset();
                state.wait_toast_sent = false;
            } else {
                state.job = DroidJob::WaitingForVein;
                if !state.wait_toast_sent {
                    state.wait_toast_sent = true;
                    ev.started_waiting = true;
                }
            }
        }
        DroidJob::WaitingForVein => {
            if materials.ore >= MATERIAL_CAP {
                state.job = DroidJob::InventoryFull;
                if !state.full_toast_sent {
                    state.full_toast_sent = true;
                    ev.hit_inventory_full = true;
                }
                return ev;
            }
            if let Some(vein_index) = pick_ready_vein(state.pos, vein_tired) {
                state.job = DroidJob::MovingToVein { vein_index };
                state.watchdog.reset();
                state.wait_toast_sent = false;
            }
        }
        DroidJob::MovingToVein { vein_index } => {
            let target_tired = vein_tired.get(vein_index).copied().unwrap_or(f32::MAX);
            if target_tired > 0.0 {
                if let Some(next_vein) = pick_ready_vein(state.pos, vein_tired) {
                    state.job = DroidJob::MovingToVein { vein_index: next_vein };
                    state.watchdog.reset();
                } else {
                    state.job = DroidJob::WaitingForVein;
                    if !state.wait_toast_sent {
                        state.wait_toast_sent = true;
                        ev.started_waiting = true;
                    }
                }
                return ev;
            }

            let target = Vec2::from_array(SANCTUARY_VEINS[vein_index]);
            if state.pos.distance(target) <= DROID_WORK_RANGE {
                let to_vein = target - state.pos;
                if to_vein.length_squared() > 1e-6 {
                    state.yaw = to_vein.x.atan2(to_vein.y);
                }
                state.job = DroidJob::MiningVein {
                    vein_index,
                    progress: 0.0,
                };
                state.watchdog.reset();
                return ev;
            }

            let obs = sanctuary_obstacles(false, Some(vein_index));
            let (new_pos, new_yaw) = steer_step(state.pos, target, dt, &obs, &mut state.watchdog);
            state.pos = new_pos;
            state.yaw = new_yaw;
        }
        DroidJob::MiningVein {
            vein_index,
            progress,
        } => {
            let target_tired = vein_tired.get(vein_index).copied().unwrap_or(f32::MAX);
            if target_tired > 0.0 {
                state.job = DroidJob::IdleAtForge;
                state.watchdog.reset();
                return ev;
            }
            let target = Vec2::from_array(SANCTUARY_VEINS[vein_index]);
            let to_vein = target - state.pos;
            if to_vein.length_squared() > 1e-6 {
                state.yaw = to_vein.x.atan2(to_vein.y);
            }
            let next_p = progress + dt;
            if next_p >= DROID_MINE_SECS {
                state.carrying_ore = 1;
                ev.harvested_vein = Some(vein_index);
                state.job = DroidJob::ReturningToForge;
                state.watchdog.reset();
            } else {
                state.job = DroidJob::MiningVein {
                    vein_index,
                    progress: next_p,
                };
            }
        }
        DroidJob::ReturningToForge => {
            let forge = Vec2::from_array(SANCTUARY_FORGE_SPOT);
            if state.pos.distance(forge) <= DROID_FORGE_RANGE {
                let to_forge = forge - state.pos;
                if to_forge.length_squared() > 1e-6 {
                    state.yaw = to_forge.x.atan2(to_forge.y);
                }
                state.job = DroidJob::Depositing { progress: 0.0 };
                state.watchdog.reset();
                return ev;
            }
            let obs = sanctuary_obstacles(true, None);
            let (new_pos, new_yaw) = steer_step(state.pos, forge, dt, &obs, &mut state.watchdog);
            state.pos = new_pos;
            state.yaw = new_yaw;
        }
        DroidJob::Depositing { progress } => {
            let next_p = progress + dt;
            if next_p < DROID_DEPOSIT_SECS {
                state.job = DroidJob::Depositing { progress: next_p };
                return ev;
            }
            if materials.ore >= MATERIAL_CAP {
                state.job = DroidJob::InventoryFull;
                if !state.full_toast_sent {
                    state.full_toast_sent = true;
                    ev.hit_inventory_full = true;
                }
                return ev;
            }
            if state.carrying_ore > 0 && add_capped(&mut materials.ore, state.carrying_ore) {
                state.deposited_total += state.carrying_ore;
                state.carrying_ore = 0;
                state.full_toast_sent = false;
                ev.deposited_ore = true;
            }
            state.job = DroidJob::IdleAtForge;
            state.watchdog.reset();
        }
        DroidJob::InventoryFull => {
            if materials.ore < MATERIAL_CAP {
                state.full_toast_sent = false;
                if state.carrying_ore > 0 {
                    state.job = DroidJob::Depositing { progress: 0.0 };
                } else {
                    state.job = DroidJob::IdleAtForge;
                }
                state.watchdog.reset();
            }
        }
    }

    ev
}

// ---- 3D Entity & VFX Components ----
#[derive(Component)]
pub struct WorkerDroidEntity;

#[derive(Component)]
struct DroidBeamMesh;

#[derive(Component)]
struct DroidSparkMesh(usize);

#[derive(Resource, Default)]
struct DroidMeshSpawned(bool);

// ---- Forge Panel & Overhead Pill UI Components ----
#[derive(Component)]
struct DroidForgePanelRoot;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum DroidPanelField {
    Stock,
}

#[derive(Component)]
struct DroidPanelPrimaryBtn;

#[derive(Component)]
struct DroidPanelCloseBtn;

#[derive(Component)]
struct DroidPillRoot;

#[derive(Component)]
struct DroidPillStateText;

type Assets3d<'w> = (
    Option<ResMut<'w, Assets<Mesh>>>,
    Option<ResMut<'w, Assets<StandardMaterial>>>,
);

fn color_rgb(rgb: [f32; 3]) -> Color {
    Color::srgb(rgb[0], rgb[1], rgb[2])
}

/// Spawns the stylized 3D Coalition/Cydruid Mining Droid chassis + mining beam/sparks (hidden until deployed).
fn ensure_worker_droid_mesh(
    mut cmd: Commands,
    mut spawned: ResMut<DroidMeshSpawned>,
    (meshes, mats): Assets3d,
) {
    if spawned.0 {
        return;
    }
    let (Some(mut meshes), Some(mut mats)) = (meshes, mats) else {
        return;
    };
    spawned.0 = true;

    let chassis_mat = mats.add(StandardMaterial {
        base_color: color_rgb(DROID_CHASSIS),
        metallic: 0.65,
        perceptual_roughness: 0.30,
        ..default()
    });
    let slate_mat = mats.add(StandardMaterial {
        base_color: color_rgb(DROID_ARMOR_SLATE),
        metallic: 0.55,
        perceptual_roughness: 0.35,
        ..default()
    });
    let gold_mat = mats.add(StandardMaterial {
        base_color: color_rgb(DROID_GOLD_TRIM),
        metallic: 0.85,
        perceptual_roughness: 0.22,
        ..default()
    });
    let cyan_mat = mats.add(StandardMaterial {
        base_color: color_rgb(DROID_OPTIC_CYAN),
        emissive: LinearRgba::new(0.25, 1.80, 2.20, 1.0),
        perceptual_roughness: 0.15,
        ..default()
    });
    let beam_mat = mats.add(StandardMaterial {
        base_color: color_rgb(DROID_BEAM_GOLD),
        emissive: LinearRgba::new(2.40, 1.90, 0.35, 1.0),
        unlit: true,
        ..default()
    });

    let hull_mesh = meshes.add(crate::character_shapes::droid_hull_mesh());
    let canopy_mesh = meshes.add(crate::character_shapes::droid_canopy_mesh());
    let trim_mesh = meshes.add(crate::prop_shapes::octagonal_ring_mesh(0.35, 0.43, 0.06));
    let nacelle_mesh = meshes.add(crate::character_shapes::droid_nacelle_mesh());
    let visor_mesh = meshes.add(crate::character_shapes::droid_visor_mesh());
    let bezel_mesh = meshes.add(crate::prop_shapes::octagonal_ring_mesh(0.12, 0.17, 0.05));
    let arm_mesh = meshes.add(crate::character_shapes::droid_arm_mesh());
    let nozzle_mesh = meshes.add(crate::character_shapes::droid_drill_nozzle_mesh());
    let hover_mesh = meshes.add(crate::prop_shapes::octagonal_ring_mesh(0.20, 0.28, 0.05));
    let core_glow_mesh = meshes.add(crate::prop_shapes::faceted_gem_mesh(0.12, 0.18));
    let beam_mesh = meshes.add(crate::character_shapes::droid_beam_mesh());
    let spark_mesh = meshes.add(crate::prop_shapes::faceted_gem_mesh(0.07, 0.14));

    let dock = forge_dock_pos();
    cmd.spawn((
        WorkerDroidEntity,
        crate::human_presence::CamSeeThrough,
        Name::new("MiningWorkerDroid"),
        Transform::from_xyz(dock.x, DROID_HOVER_Y, dock.y),
        Visibility::Hidden,
    ))
    .with_children(|c| {
        c.spawn((
            Name::new("MiningDroidHull"),
            Mesh3d(hull_mesh),
            MeshMaterial3d(chassis_mat.clone()),
        ));
        c.spawn((
            Name::new("MiningDroidCanopy"),
            Mesh3d(canopy_mesh),
            MeshMaterial3d(slate_mat.clone()),
            Transform::from_xyz(0.0, 0.24, 0.0),
        ));
        c.spawn((
            Name::new("MiningDroidTrimRing"),
            Mesh3d(trim_mesh),
            MeshMaterial3d(gold_mat.clone()),
            Transform::from_xyz(0.0, 0.01, 0.0),
        ));
        for side in [-1.0_f32, 1.0] {
            c.spawn((
                Name::new("MiningDroidNacelle"),
                Mesh3d(nacelle_mesh.clone()),
                MeshMaterial3d(slate_mat.clone()),
                Transform::from_xyz(side * 0.42, -0.02, -0.02),
            ));
        }
        c.spawn((
            Name::new("MiningDroidVisor"),
            Mesh3d(visor_mesh),
            MeshMaterial3d(cyan_mat.clone()),
            Transform::from_xyz(0.0, 0.07, 0.34)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
        ));
        c.spawn((
            Name::new("MiningDroidVisorBezel"),
            Mesh3d(bezel_mesh),
            MeshMaterial3d(gold_mat.clone()),
            Transform::from_xyz(0.0, 0.07, 0.33)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
        ));
        c.spawn((
            Name::new("MiningDroidArm"),
            Mesh3d(arm_mesh),
            MeshMaterial3d(slate_mat),
            Transform::from_xyz(0.28, -0.07, 0.14),
        ));
        c.spawn((
            Name::new("MiningDroidNozzle"),
            Mesh3d(nozzle_mesh),
            MeshMaterial3d(gold_mat),
            Transform::from_xyz(0.28, -0.07, 0.46)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
        ));
        c.spawn((
            Name::new("MiningDroidHoverRing"),
            Mesh3d(hover_mesh),
            MeshMaterial3d(cyan_mat.clone()),
            Transform::from_xyz(0.0, -0.34, 0.0),
        ));
        c.spawn((
            Name::new("MiningDroidThrusterCore"),
            Mesh3d(core_glow_mesh),
            MeshMaterial3d(cyan_mat),
            Transform::from_xyz(0.0, -0.32, 0.0),
        ));
        c.spawn((
            DroidBeamMesh,
            Mesh3d(beam_mesh),
            MeshMaterial3d(beam_mat.clone()),
            Transform::from_xyz(0.0, -0.15, 0.95)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            Visibility::Hidden,
        ));
        for i in 0..3 {
            c.spawn((
                DroidSparkMesh(i),
                Mesh3d(spark_mesh.clone()),
                MeshMaterial3d(beam_mat.clone()),
                Transform::from_xyz(0.0, -0.35, 1.35),
                Visibility::Hidden,
            ));
        }
    });
}

/// Spawns the Sanctuary Forge · Mining Droid panel (hidden until V is pressed while unowned).
fn spawn_droid_forge_panel(mut cmd: Commands) {
    cmd.spawn((
        (
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(110.0),
                left: Val::Percent(50.0),
                margin: UiRect::left(Val::Px(-185.0)),
                width: Val::Px(PANEL_WIDTH_PX),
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
        DroidForgePanelRoot,
        LivedUiPlate,
    ))
    .with_children(|p| {
        p.spawn((
            Text::new("Sanctuary Forge · Worker Droids"),
            ui_kit::font(ui_kit::TYPE_HINT),
            TextColor(ui_kit::TITLE_TEXT_SECONDARY),
        ));
        p.spawn((
            Text::new(DROID_NAME),
            ui_kit::font(ui_kit::TYPE_CUE),
            TextColor(ui_kit::TITLE_BORDER),
        ));
        p.spawn((
            Text::new("Coalition-forged autonomous harvester. Steers cleanly around obstacles, mines ready Ore Veins, and deposits Ore into Inventory."),
            ui_kit::font(ui_kit::TYPE_READ),
            TextColor(ui_kit::TITLE_TEXT_PRIMARY),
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
                Text::new("Recipe: 2 Ore · 2 Scrap · +30 Smithing XP"),
                ui_kit::font(ui_kit::TYPE_SMALL),
                TextColor(ui_kit::TITLE_BORDER),
            ));
            box_node.spawn((
                Text::new("Inventory: 0 Ore · 0 Scrap · Stand at Sanctuary Forge"),
                ui_kit::font(ui_kit::TYPE_SMALL),
                TextColor(ui_kit::TITLE_TEXT_PRIMARY),
                DroidPanelField::Stock,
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
                DroidPanelPrimaryBtn,
            ))
            .with_children(|b| {
                b.spawn((
                    Text::new("Craft Mining Droid (Enter)"),
                    ui_kit::font(ui_kit::TYPE_SMALL),
                    TextColor(ui_kit::TITLE_BORDER),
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
                DroidPanelCloseBtn,
            ))
            .with_children(|b| {
                b.spawn((
                    Text::new("Close (Esc)"),
                    ui_kit::font(ui_kit::TYPE_SMALL),
                    TextColor(ui_kit::TITLE_TEXT_SECONDARY),
                ));
            });
        });
    });
}

#[derive(SystemParam)]
struct DroidUiCtx<'w, 's> {
    time: Res<'w, Time>,
    travel: Option<Res<'w, HexTravelState>>,
    presence: Option<Res<'w, SoftPresence>>,
    materials: Option<ResMut<'w, Materials>>,
    skills: Option<ResMut<'w, SkillXp>>,
    epi: Option<ResMut<'w, FirstHarvestEpiphany>>,
    keyboard: Option<ResMut<'w, ButtonInput<KeyCode>>>,
    launch: Option<Res<'w, LaunchDoor>>,
    house: Option<Res<'w, HouseLabel>>,
    assets: Option<Res<'w, AssetServer>>,
    mute: Option<Res<'w, MasterMuteGain>>,
    forges: Query<'w, 's, &'static mut ForgeAnvil>,
}

#[derive(SystemParam)]
struct DroidPanelUi<'w, 's> {
    roots: Query<'w, 's, &'static mut Visibility, With<DroidForgePanelRoot>>,
    fields: Query<'w, 's, (&'static DroidPanelField, &'static mut Text)>,
    primary_clicks: Query<'w, 's, (), (Added<Pressed>, With<DroidPanelPrimaryBtn>)>,
    close_clicks: Query<'w, 's, (), (Added<Pressed>, With<DroidPanelCloseBtn>)>,
}

/// Handles V hotkey (open/close the Forge Droid craft panel when unowned; toggle Deploy/Recall when owned),
/// Enter/button craft action on the open craft panel, Esc close, and panel text updates.
fn update_droid_panel_and_input(
    mut state: ResMut<WorkerDroidState>,
    mut ctx: DroidUiCtx,
    mut ui: DroidPanelUi,
    mut cmd: Commands,
    quests: Option<Res<crate::starting_quests::StartingQuestState>>,
) {
    let in_yard = ctx.launch.as_deref().copied().unwrap_or(LaunchDoor::InYard) == LaunchDoor::InYard;
    let blocked = !in_yard || ctx.house.as_deref().is_some_and(|h| h.settings_open);
    let in_sanctuary = ctx
        .travel
        .as_deref()
        .is_none_or(|t| t.current == PlaceId::Sanctuary);
    let now = ctx.time.elapsed_secs_f64();

    if !blocked && in_sanctuary {
        let v_pressed = ctx
            .keyboard
            .as_deref()
            .is_some_and(|k| k.just_pressed(KeyCode::KeyV));
        let esc_pressed = state.panel_open
            && ctx
                .keyboard
                .as_deref()
                .is_some_and(|k| k.just_pressed(KeyCode::Escape));
        // Enter is shared with Warden Vance's Quest Dialogue card: while that card is open, the droid panel
        // ignores Enter so one press never both crafts the droid and accepts/completes a quest.
        let quest_dialogue_open = quests.as_deref().is_some_and(|q| q.dialogue_open);
        let enter_pressed = state.panel_open
            && !quest_dialogue_open
            && ctx
                .keyboard
                .as_deref()
                .is_some_and(|k| k.just_pressed(KeyCode::Enter));

        if esc_pressed {
            state.panel_open = false;
            if let Some(k) = ctx.keyboard.as_deref_mut() {
                k.clear_just_pressed(KeyCode::Escape);
            }
        } else if v_pressed {
            if !state.owned {
                state.panel_open = !state.panel_open;
            } else if state.deployed {
                state.recall();
                if let Some(epi) = ctx.epi.as_mut() {
                    crate::combat_core::set_pulse(epi, DROID_RECALLED_LINE.to_string(), now + ADDED_SECS);
                }
            } else if state.deploy() {
                if let Some(epi) = ctx.epi.as_mut() {
                    crate::combat_core::set_pulse(epi, DROID_DEPLOYED_LINE.to_string(), now + ADDED_SECS);
                }
            }
        }

        let close_clicked = !ui.close_clicks.is_empty();
        if close_clicked {
            state.panel_open = false;
        }

        let primary_clicked =
            state.panel_open && (enter_pressed || !ui.primary_clicks.is_empty());
        if primary_clicked && !state.owned {
            let player_pos = ctx.presence.as_deref().map(|p| p.position.xz());
            let outcome = if let Some(m) = ctx.materials.as_deref_mut() {
                state.try_craft(player_pos, in_sanctuary, m)
            } else {
                CraftOutcome::NotEnoughMaterials
            };
            match outcome {
                CraftOutcome::Crafted => {
                    let lvl = ctx
                        .skills
                        .as_deref_mut()
                        .and_then(|s| s.gain(SMITHING, DROID_CRAFT_XP));
                    for mut anvil in &mut ctx.forges {
                        anvil.pulse = FORGE_PULSE_SECS;
                    }
                    if let Some(epi) = ctx.epi.as_mut() {
                        crate::combat_core::set_pulse(
                            epi,
                            DROID_CRAFTED_LINE.to_string(),
                            now + ADDED_SECS,
                        );
                    }
                    crate::combat_core::play_find(
                        &mut cmd,
                        ctx.assets.as_deref(),
                        ctx.mute.as_deref(),
                    );
                    if let Some(l) = lvl {
                        crate::level_up::push_level_up(&mut cmd, SMITHING, l);
                    }
                    state.panel_open = false;
                }
                CraftOutcome::TooFarFromForge => {
                    if let Some(epi) = ctx.epi.as_mut() {
                        crate::combat_core::set_pulse(
                            epi,
                            DROID_AT_FORGE_LINE.to_string(),
                            now + ADDED_SECS,
                        );
                    }
                }
                CraftOutcome::NotEnoughMaterials => {
                    if let Some(epi) = ctx.epi.as_mut() {
                        crate::combat_core::set_pulse(
                            epi,
                            DROID_NEED_LINE.to_string(),
                            now + ADDED_SECS,
                        );
                    }
                }
                CraftOutcome::AlreadyOwned => {}
            }
        }
    } else if !in_sanctuary {
        state.panel_open = false;
    }

    let show = state.panel_open && in_sanctuary && !blocked;
    for mut vis in &mut ui.roots {
        *vis = if show {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    if show {
        let ore = ctx.materials.as_deref().map_or(0, |m| m.ore);
        let scrap = ctx.materials.as_deref().map_or(0, |m| m.scrap);
        let near_forge = ctx.presence.as_deref().is_some_and(|p| {
            p.position
                .xz()
                .distance(Vec2::from_array(SANCTUARY_FORGE_SPOT))
                <= TAKE_REACH + 0.8
        });
        let status = if !near_forge {
            "Walk to Sanctuary Forge"
        } else if ore < DROID_ORE_COST || scrap < DROID_SCRAP_COST {
            "Need 2 Ore, 2 Scrap"
        } else {
            "Ready to craft"
        };
        for (field, mut text) in &mut ui.fields {
            if *field == DroidPanelField::Stock {
                text.0 = format!("Inventory: {ore} Ore · {scrap} Scrap · {status}");
            }
        }
    }
}

#[derive(SystemParam)]
struct DroidWorldCtx<'w, 's> {
    time: Res<'w, Time>,
    travel: Option<Res<'w, HexTravelState>>,
    materials: Option<ResMut<'w, Materials>>,
    epi: Option<ResMut<'w, FirstHarvestEpiphany>>,
    veins: Query<'w, 's, (&'static mut OreVein, &'static Transform), Without<WorkerDroidEntity>>,
    forges: Query<'w, 's, &'static mut ForgeAnvil>,
}

type BeamQuery<'w, 's> = Query<
    'w,
    's,
    (&'static mut Transform, &'static mut Visibility),
    (With<DroidBeamMesh>, Without<WorkerDroidEntity>, Without<OreVein>, Without<DroidSparkMesh>),
>;
type SparkQuery<'w, 's> = Query<
    'w,
    's,
    (&'static DroidSparkMesh, &'static mut Transform, &'static mut Visibility),
    (Without<WorkerDroidEntity>, Without<OreVein>, Without<DroidBeamMesh>),
>;

#[derive(SystemParam)]
struct DroidVfxQueries<'w, 's> {
    droid: Query<'w, 's, (&'static mut Transform, &'static mut Visibility), With<WorkerDroidEntity>>,
    beam: BeamQuery<'w, 's>,
    sparks: SparkQuery<'w, 's>,
}

/// Runs the autonomous Mining Droid job loop, syncs Ore Vein tired timers, and updates 3D transform & VFX.
fn tick_worker_droid_world(
    mut state: ResMut<WorkerDroidState>,
    mut ctx: DroidWorldCtx,
    mut vfx: DroidVfxQueries,
) {
    let in_sanctuary = ctx
        .travel
        .as_deref()
        .is_none_or(|t| t.current == PlaceId::Sanctuary);
    let visible = in_sanctuary && state.owned && state.deployed;

    if visible {
        let mut tired_timers = [f32::MAX; SANCTUARY_VEINS.len()];
        for (vein, tf) in &ctx.veins {
            let p = tf.translation.xz();
            for (idx, spot) in SANCTUARY_VEINS.iter().enumerate() {
                if p.distance(Vec2::from_array(*spot)) < 0.75 {
                    tired_timers[idx] = vein.tired;
                }
            }
        }

        let dt = ctx.time.delta_secs();
        let now = ctx.time.elapsed_secs_f64();
        if let Some(m) = ctx.materials.as_deref_mut() {
            let ev = step_worker_droid(&mut state, dt, &tired_timers, m);
            if let Some(v_idx) = ev.harvested_vein {
                let target = Vec2::from_array(SANCTUARY_VEINS[v_idx]);
                for (mut vein, tf) in &mut ctx.veins {
                    if tf.translation.xz().distance(target) < 0.75 {
                        vein.tired = REGROW_SECS;
                        vein.mine = 0.0;
                    }
                }
            }
            if ev.deposited_ore {
                for mut anvil in &mut ctx.forges {
                    anvil.pulse = FORGE_PULSE_SECS * 0.75;
                }
                if let Some(epi) = ctx.epi.as_mut() {
                    crate::combat_core::set_pulse(epi, DROID_DEPOSIT_LINE.to_string(), now + ADDED_SECS);
                }
            } else if ev.hit_inventory_full {
                if let Some(epi) = ctx.epi.as_mut() {
                    crate::combat_core::set_pulse(epi, DROID_FULL_LINE.to_string(), now + ADDED_SECS);
                }
            } else if ev.started_waiting {
                if let Some(epi) = ctx.epi.as_mut() {
                    crate::combat_core::set_pulse(epi, DROID_WAITING_LINE.to_string(), now + ADDED_SECS);
                }
            }
        }
    }

    let elapsed = ctx.time.elapsed_secs();
    let bob = (elapsed * 3.2).sin() * 0.07;
    for (mut tf, mut vis) in &mut vfx.droid {
        *vis = if visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if visible {
            tf.translation = Vec3::new(state.pos.x, DROID_HOVER_Y + bob, state.pos.y);
            tf.rotation = Quat::from_rotation_y(state.yaw);
        }
    }

    let mining_target = match state.job {
        DroidJob::MiningVein { vein_index, .. } if visible => {
            Some(Vec2::from_array(SANCTUARY_VEINS[vein_index]))
        }
        _ => None,
    };

    for (mut btf, mut bvis) in &mut vfx.beam {
        if let Some(target) = mining_target {
            *bvis = Visibility::Visible;
            let dist = state.pos.distance(target).clamp(0.4, 2.6);
            btf.translation = Vec3::new(0.12, -0.28, 0.42 + dist * 0.45);
            btf.scale = Vec3::new(1.0 + (elapsed * 24.0).sin() * 0.25, dist, 1.0);
        } else {
            *bvis = Visibility::Hidden;
        }
    }

    for (spark, mut stf, mut svis) in &mut vfx.sparks {
        if let Some(target) = mining_target {
            *svis = Visibility::Visible;
            let dist = state.pos.distance(target).clamp(0.4, 2.6);
            let angle = elapsed * 8.5 + (spark.0 as f32) * 2.094;
            stf.translation = Vec3::new(
                angle.cos() * 0.24,
                -0.48 + (angle * 1.7).sin().abs() * 0.34,
                dist * 0.92 + angle.sin() * 0.16,
            );
        } else {
            *svis = Visibility::Hidden;
        }
    }
}

type WorldCam<'w, 's> = Query<
    'w,
    's,
    (&'static Camera, &'static GlobalTransform),
    (With<Camera3d>, Without<LivedUiCamera>),
>;

/// Projects the subtle overhead status pill above the deployed Mining Droid.
/// HUD-SCALE-1: the world camera plus the effective UiScale, as one system parameter.
#[derive(SystemParam)]
struct DroidPillView<'w, 's> {
    world_cam: WorldCam<'w, 's>,
    ui_scale: Option<Res<'w, UiScale>>,
}

fn droid_pill_ui_pos(screen_win: Vec2, size_win: Vec2, ui_scale: f32) -> Vec2 {
    let screen = crate::hud_scale::window_vec2_to_ui(screen_win, ui_scale);
    let size = crate::hud_scale::window_vec2_to_ui(size_win, ui_scale);
    Vec2::new(
        (screen.x - PILL_W_PX * 0.5).clamp(8.0, (size.x - PILL_W_PX - 8.0).max(8.0)),
        (screen.y - PILL_H_PX).clamp(64.0, (size.y - PILL_H_PX - 8.0).max(64.0)),
    )
}

fn update_droid_status_pill(
    mut cmd: Commands,
    state: Res<WorkerDroidState>,
    travel: Option<Res<HexTravelState>>,
    ui_cam: Query<Entity, With<LivedUiCamera>>,
    view: DroidPillView,
    mut pill_root: Query<(&mut Node, &mut Visibility), With<DroidPillRoot>>,
    mut pill_text: Query<&mut Text, With<DroidPillStateText>>,
) {
    if pill_root.is_empty() {
        let Ok(cam_entity) = ui_cam.single() else {
            return;
        };
        cmd.spawn((
            DroidPillRoot,
            UiTargetCamera(cam_entity),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Px(PILL_W_PX),
                min_height: Val::Px(PILL_H_PX),
                padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.06, 0.05, 0.12, 0.84)),
            BorderColor::all(ui_kit::TITLE_BORDER_MUTED),
            Visibility::Hidden,
        ))
        .with_children(|p| {
            p.spawn((
                Text::new(DROID_NAME),
                ui_kit::font(13.0),
                TextColor(ui_kit::TITLE_BORDER),
            ));
            p.spawn((
                Text::new("Ready"),
                ui_kit::font(12.0),
                TextColor(color_rgb(DROID_OPTIC_CYAN)),
                DroidPillStateText,
            ));
        });
        return;
    }

    let in_sanctuary = travel
        .as_deref()
        .is_none_or(|t| t.current == PlaceId::Sanctuary);
    let show = in_sanctuary && state.owned && state.deployed && !state.panel_open;

    let Ok((mut node, mut vis)) = pill_root.single_mut() else {
        return;
    };
    if !show {
        *vis = Visibility::Hidden;
        return;
    }
    let Ok((cam, cam_tf)) = view.world_cam.single() else {
        *vis = Visibility::Hidden;
        return;
    };
    let world_pos = Vec3::new(state.pos.x, DROID_HOVER_Y + PILL_LIFT_M, state.pos.y);
    let Ok(screen) = cam.world_to_viewport(cam_tf, world_pos) else {
        *vis = Visibility::Hidden;
        return;
    };
    let Some(size) = cam.logical_viewport_size() else {
        *vis = Visibility::Hidden;
        return;
    };
    if screen.x < 0.0 || screen.x > size.x || screen.y < 0.0 || screen.y > size.y {
        *vis = Visibility::Hidden;
        return;
    }

    let eff = crate::hud_scale::sanitized_ui_scale(view.ui_scale.as_deref());
    let pos = droid_pill_ui_pos(screen, size, eff);
    node.left = Val::Px(pos.x);
    node.top = Val::Px(pos.y);
    *vis = Visibility::Visible;

    if let Ok(mut txt) = pill_text.single_mut() {
        let want = state.job.short_label();
        if txt.0 != want {
            txt.0 = want.to_string();
        }
    }
}

pub struct WorkerDroidPlugin;

impl Plugin for WorkerDroidPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WorkerDroidState>()
            .init_resource::<DroidMeshSpawned>()
            .add_systems(Startup, spawn_droid_forge_panel)
            .add_systems(
                Update,
                (
                    ensure_worker_droid_mesh,
                    update_droid_panel_and_input,
                    tick_worker_droid_world,
                    update_droid_status_pill,
                )
                    .chain()
                    .after(crate::ore_vein::tend_veins)
                    // Core HOLD 7886434949: run the panel input after Warden Vance's dialogue has
                    // acted on (and consumed) Enter; the dialogue_open guard covers any other order.
                    .after(crate::starting_quests::drive_quest_dialogue),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WD1-1: Earned gating — never gifted free at spawn; cannot deploy before crafting at Forge;
    /// crafting consumes exact 2 Ore + 2 Scrap and unlocks deploy.
    #[test]
    fn wd1_earned_gating_and_forge_craft() {
        let mut state = WorkerDroidState::default();
        let mut mats = Materials::default();
        assert!(!state.owned && !state.deployed, "droid is earned, never free");
        assert!(!state.deploy(), "cannot deploy before crafting");

        let forge_pos = Vec2::from_array(SANCTUARY_FORGE_SPOT);
        mats.ore = 5;
        mats.scrap = 5;
        assert_eq!(
            state.try_craft(Some(Vec2::ZERO), true, &mut mats),
            CraftOutcome::TooFarFromForge
        );
        assert_eq!((mats.ore, mats.scrap), (5, 5), "materials untouched on refusal");

        mats.ore = 2;
        mats.scrap = 1;
        assert_eq!(
            state.try_craft(Some(forge_pos + Vec2::new(1.0, 0.0)), true, &mut mats),
            CraftOutcome::NotEnoughMaterials
        );
        assert_eq!((mats.ore, mats.scrap), (2, 1));

        mats.scrap = 2;
        assert_eq!(
            state.try_craft(Some(forge_pos + Vec2::new(1.0, 0.0)), true, &mut mats),
            CraftOutcome::Crafted
        );
        assert!(state.owned);
        assert_eq!((mats.ore, mats.scrap), (0, 0), "exact recipe cost consumed");
        assert!(state.deploy(), "deploy succeeds once earned");
        assert!(state.deployed);
    }

    /// WD1-2: Full autonomous job loop proof:
    /// IdleAtForge -> MovingToVein -> MiningVein -> ReturningToForge -> Depositing -> IdleAtForge
    /// increments Inventory Ore cleanly and marks vein tired.
    #[test]
    fn wd1_full_autonomous_mining_and_deposit_loop() {
        let mut state = WorkerDroidState { owned: true, ..Default::default() };
        assert!(state.deploy());
        let mut mats = Materials::default();
        let mut tired = [0.0_f32; SANCTUARY_VEINS.len()];

        let mut saw_moving = false;
        let mut saw_mining = false;
        let mut saw_returning = false;
        let mut saw_depositing = false;
        let mut harvested = None;
        let mut deposited = false;

        for _ in 0..800 {
            let ev = step_worker_droid(&mut state, 0.05, &tired, &mut mats);
            match state.job {
                DroidJob::MovingToVein { .. } => saw_moving = true,
                DroidJob::MiningVein { .. } => saw_mining = true,
                DroidJob::ReturningToForge => saw_returning = true,
                DroidJob::Depositing { .. } => saw_depositing = true,
                _ => {}
            }
            if let Some(v) = ev.harvested_vein {
                harvested = Some(v);
                tired[v] = REGROW_SECS;
            }
            if ev.deposited_ore {
                deposited = true;
                break;
            }
            assert!(
                state.pos.length() <= SANCTUARY_BOUNDS + 1e-3,
                "droid stayed within Sanctuary bounds"
            );
        }

        assert!(saw_moving, "entered MovingToVein");
        assert!(saw_mining, "entered MiningVein");
        assert!(saw_returning, "entered ReturningToForge");
        assert!(saw_depositing, "entered Depositing");
        assert!(harvested.is_some(), "harvested target Ore Vein");
        assert!(deposited, "deposited Ore at Forge");
        assert_eq!(mats.ore, 1, "Inventory Ore incremented by +1");
        assert_eq!(state.deposited_total, 1);
        assert_eq!(state.carrying_ore, 0);
    }

    /// WD1-3: Anti-stuck & never-lost proof (better than ARK dinos, t3252u):
    /// places a large blocking obstacle directly on the straight line between start and goal;
    /// verifies droid sidesteps cleanly, reaches goal in bounded ticks, never overlaps obstacle,
    /// and never leaves Sanctuary bounds.
    #[test]
    fn wd1_anti_stuck_sidesteps_direct_obstacle_within_bounds() {
        let start = Vec2::new(-8.0, -1.5);
        let goal = Vec2::new(4.5, -4.0);
        let mid = (start + goal) * 0.5;
        let obstacles = vec![
            SteerObstacle {
                center: mid,
                radius: 2.2,
            },
            SteerObstacle {
                center: mid + Vec2::new(0.0, 2.8),
                radius: 1.2,
            },
        ];

        let mut pos = start;
        let mut watchdog = SteerWatchdog::default();
        let mut reached = false;

        for _ in 0..400 {
            let (next, _) = steer_step(pos, goal, 0.05, &obstacles, &mut watchdog);
            pos = next;
            assert!(
                pos.length() <= SANCTUARY_BOUNDS + 1e-3,
                "never leaves Sanctuary bounds: {pos:?}"
            );
            for obs in &obstacles {
                let d = pos.distance(obs.center);
                assert!(
                    d + 1e-3 >= obs.radius + DROID_BODY_R,
                    "never clips into obstacle: dist {d} < {}",
                    obs.radius + DROID_BODY_R
                );
            }
            if pos.distance(goal) <= DROID_WORK_RANGE {
                reached = true;
                break;
            }
        }
        assert!(reached, "droid bypassed blocking obstacle and reached goal; ended at {pos:?}");
    }

    /// WD1-4: Inventory-full & all-veins-tired pause/resume proof — zero lost ore, clean resume.
    #[test]
    fn wd1_inventory_full_and_all_veins_tired_pause_resume() {
        let mut state = WorkerDroidState { owned: true, ..Default::default() };
        assert!(state.deploy());
        state.carrying_ore = 1;
        state.job = DroidJob::Depositing { progress: DROID_DEPOSIT_SECS };

        let mut mats = Materials { ore: MATERIAL_CAP, ..Default::default() };
        let tired_none = [0.0_f32; SANCTUARY_VEINS.len()];

        let ev1 = step_worker_droid(&mut state, 0.05, &tired_none, &mut mats);
        assert!(ev1.hit_inventory_full);
        assert_eq!(state.job, DroidJob::InventoryFull);
        assert_eq!(state.carrying_ore, 1, "carried ore is never lost at cap");
        assert_eq!(mats.ore, MATERIAL_CAP);

        mats.ore = MATERIAL_CAP - 1;
        step_worker_droid(&mut state, 0.05, &tired_none, &mut mats);
        assert!(matches!(state.job, DroidJob::Depositing { .. }));
        let mut deposited = false;
        for _ in 0..30 {
            let ev = step_worker_droid(&mut state, 0.05, &tired_none, &mut mats);
            if ev.deposited_ore {
                deposited = true;
                break;
            }
        }
        assert!(deposited, "resumed and deposited carried ore once space opened");
        assert_eq!(mats.ore, MATERIAL_CAP);
        assert_eq!(state.carrying_ore, 0);

        mats.ore = 0;
        let all_tired = [15.0_f32; SANCTUARY_VEINS.len()];
        let ev_wait = step_worker_droid(&mut state, 0.05, &all_tired, &mut mats);
        assert!(ev_wait.started_waiting);
        assert_eq!(state.job, DroidJob::WaitingForVein);

        let mut one_ready = [15.0_f32; SANCTUARY_VEINS.len()];
        one_ready[1] = 0.0;
        step_worker_droid(&mut state, 0.05, &one_ready, &mut mats);
        assert_eq!(state.job, DroidJob::MovingToVein { vein_index: 1 });
    }

    /// WD1-5: Pulse toast visibility on Classic + Minimal (zero dead Pulse copy) and zero "Satchel".
    #[test]
    fn wd1_pulse_toasts_pass_clean_hide_and_no_satchel_wording() {
        let lines = [
            DROID_CRAFTED_LINE,
            DROID_NEED_LINE,
            DROID_AT_FORGE_LINE,
            DROID_DEPLOYED_LINE,
            DROID_RECALLED_LINE,
            DROID_DEPOSIT_LINE,
            DROID_FULL_LINE,
            DROID_WAITING_LINE,
        ];
        for line in lines {
            assert!(
                crate::hud_presets::pulse_passes_clean_hide(line),
                "toast must pass Classic + Minimal clean hide: {line}"
            );
            assert!(
                !line.to_lowercase().contains("satchel"),
                "never use Satchel wording: {line}"
            );
            assert!(
                line.chars().count() <= 44,
                "toast within UI-DOCTRINE-1 width: {line}"
            );
        }
    }

    /// WD1-6: Vivid regal palette — zero brown/beige/mud and zero foliage-green leaks.
    #[test]
    fn wd1_palette_is_vivid_regal_no_brown_beige_or_green_leak() {
        for [r, g, b] in DROID_PALETTE {
            let max_c = r.max(g).max(b);
            let min_c = r.min(g).min(b);
            let sat = if max_c > 1e-4 { (max_c - min_c) / max_c } else { 0.0 };
            let is_mud = r > b && g > b && sat < 0.55;
            assert!(!is_mud, "no brown/beige/mud in droid palette: [{r}, {g}, {b}]");
            let is_foliage_green = g > r + 0.12 && g > b + 0.12;
            assert!(
                !is_foliage_green,
                "no green-skin/foliage leak in droid palette: [{r}, {g}, {b}]"
            );
        }
    }
    /// WD1-7: Enter in the Worker Droid craft panel is ignored while Warden Vance's quest dialogue is open,
    /// so one Enter never both crafts the droid and accepts/completes a quest; with the dialogue closed, Enter crafts.
    #[test]
    fn wd1_enter_ignored_while_quest_dialogue_open() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<bevy::audio::AudioSource>()
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(HexTravelState { current: PlaceId::Sanctuary })
            .insert_resource(SoftPresence {
                position: Vec3::new(SANCTUARY_FORGE_SPOT[0] + 1.0, 0.9, SANCTUARY_FORGE_SPOT[1]),
                ..Default::default()
            })
            .init_resource::<FirstHarvestEpiphany>()
            .init_resource::<SkillXp>()
            .init_resource::<crate::starting_quests::StartingQuestState>()
            .add_plugins((crate::hunt_skin::HuntSkinPlugin, WorkerDroidPlugin));
        crate::test_env::single_thread(&mut app);
        app.update();

        {
            let mut m = app.world_mut().resource_mut::<Materials>();
            m.ore = 4;
            m.scrap = 4;
        }
        // V opens the craft panel while unowned.
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyV);
        app.update();
        {
            let mut k = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            k.release(KeyCode::KeyV);
            k.clear();
        }
        app.update();
        assert!(app.world().resource::<WorkerDroidState>().panel_open, "V opens the craft panel");

        // Warden Vance's dialogue is open: Enter must not craft.
        app.world_mut().resource_mut::<crate::starting_quests::StartingQuestState>().dialogue_open = true;
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Enter);
        app.update();
        {
            let mut k = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            k.release(KeyCode::Enter);
            k.clear();
        }
        app.update();
        let st = app.world().resource::<WorkerDroidState>();
        assert!(!st.owned, "Enter ignored while quest dialogue is open");
        assert!(st.panel_open, "craft panel stays open while Enter is ignored");
        let m = app.world().resource::<Materials>();
        assert_eq!((m.ore, m.scrap), (4, 4), "no materials spent while dialogue is open");

        // Dialogue closed: Enter crafts the droid for exactly 2 Ore + 2 Scrap.
        app.world_mut().resource_mut::<crate::starting_quests::StartingQuestState>().dialogue_open = false;
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Enter);
        app.update();
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
        assert!(app.world().resource::<WorkerDroidState>().owned, "Enter crafts once dialogue is closed");
        let m = app.world().resource::<Materials>();
        assert_eq!((m.ore, m.scrap), (2, 2), "exact recipe cost consumed");
    }
    /// WD1-8 (Core HOLD 7886434949): with BOTH StartingQuestsPlugin and WorkerDroidPlugin registered,
    /// Warden Vance's dialogue open and the Worker Droids craft panel open at the Forge, one Enter press
    /// accepts the quest only: the droid is not crafted, Ore/Scrap are unchanged, the craft panel stays
    /// open, and the "Quest accepted: " toast is not overwritten. The next frame's Enter crafts the droid.
    #[test]
    fn wd1_joint_enter_accepts_quest_without_crafting_droid() {
        use crate::starting_quests::{QuestPhase, StartingQuestState, StartingQuestsPlugin};
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<bevy::audio::AudioSource>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<crate::input::PlayerInput>()
            .insert_resource(HexTravelState { current: PlaceId::Sanctuary })
            .insert_resource(SoftPresence {
                position: Vec3::new(SANCTUARY_FORGE_SPOT[0] + 1.0, 0.9, SANCTUARY_FORGE_SPOT[1]),
                ..Default::default()
            })
            .init_resource::<FirstHarvestEpiphany>()
            .init_resource::<SkillXp>()
            .init_resource::<crate::forge::CraftedGear>()
            .init_resource::<StartingQuestState>()
            .add_plugins((crate::hunt_skin::HuntSkinPlugin, StartingQuestsPlugin, WorkerDroidPlugin));
        crate::test_env::single_thread(&mut app);
        app.update();
        {
            let mut m = app.world_mut().resource_mut::<Materials>();
            m.ore = 2;
            m.scrap = 2;
        }
        let release = |app: &mut App, key: KeyCode| {
            {
                let mut k = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
                k.release(key);
                k.clear();
            }
            app.update();
        };

        // V opens the craft panel while unowned.
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyV);
        app.update();
        release(&mut app, KeyCode::KeyV);
        assert!(app.world().resource::<WorkerDroidState>().panel_open, "V opens the craft panel");

        // Warden Vance's dialogue is open (settled past its opening frame).
        app.world_mut().resource_mut::<StartingQuestState>().dialogue_open = true;
        app.update();
        app.update();
        assert!(app.world().resource::<StartingQuestState>().dialogue_open);
        assert_eq!(app.world().resource::<StartingQuestState>().phase, QuestPhase::Available);

        // ONE Enter press while both cards are open.
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Enter);
        app.update();
        let q = app.world().resource::<StartingQuestState>();
        assert!(!q.dialogue_open, "Enter accepts: dialogue closes");
        assert_eq!(q.phase, QuestPhase::Active, "Enter accepts: quest started");
        let st = app.world().resource::<WorkerDroidState>();
        assert!(!st.owned, "the same Enter must not craft the droid");
        assert!(st.panel_open, "craft panel stays open");
        let m = app.world().resource::<Materials>();
        assert_eq!((m.ore, m.scrap), (2, 2), "Ore and Scrap unchanged");
        let pulse = app.world().resource::<FirstHarvestEpiphany>().pulse_line.clone();
        assert!(pulse.starts_with("Quest accepted: "), "quest toast shown, got {pulse:?}");
        release(&mut app, KeyCode::Enter);

        // Next frame: dialogue closed, a new Enter crafts the droid for 2 Ore + 2 Scrap.
        assert!(!app.world().resource::<StartingQuestState>().dialogue_open);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Enter);
        app.update();
        assert!(app.world().resource::<WorkerDroidState>().owned, "next-frame Enter crafts the droid");
        let m = app.world().resource::<Materials>();
        assert_eq!((m.ore, m.scrap), (0, 0), "exact recipe cost consumed");
    }

    /// CL1-D1: Mining Worker Droid spawns with its sculpted armored mechanical hull,
    /// sensor canopy, twin stabilizer nacelles, hexagonal visor, emitter arm/nozzle,
    /// hover repulsor ring, beam and diamond sparks.
    #[test]
    fn cl1_mining_droid_sculpted_mechanical_chassis_spawns_cleanly() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Materials>()
            .init_resource::<SoftPresence>()
            .init_resource::<FirstHarvestEpiphany>()
            .init_resource::<SkillXp>()
            .add_plugins(WorkerDroidPlugin);
        crate::test_env::single_thread(&mut app);
        app.update();

        let world = app.world();
        let names: Vec<String> = world
            .iter_entities()
            .filter_map(|e| e.get::<Name>().map(|n| n.as_str().to_string()))
            .collect();
        for want in [
            "MiningWorkerDroid",
            "MiningDroidHull",
            "MiningDroidCanopy",
            "MiningDroidTrimRing",
            "MiningDroidNacelle",
            "MiningDroidVisor",
            "MiningDroidVisorBezel",
            "MiningDroidArm",
            "MiningDroidNozzle",
            "MiningDroidHoverRing",
            "MiningDroidThrusterCore",
        ] {
            assert!(names.iter().any(|n| n == want), "missing Mining Droid part: {want}");
        }
        let nacelle_count = names.iter().filter(|n| n.as_str() == "MiningDroidNacelle").count();
        assert_eq!(nacelle_count, 2, "twin stabilizer nacelles");
    }

    #[test]
    fn droid_pill_stays_anchored_on_target_under_ui_scale() {
        let screen_win = Vec2::new(960.0, 540.0);
        let size_win = Vec2::new(1920.0, 1080.0);
        for scale in [0.7_f32, 2.0] {
            let pos = droid_pill_ui_pos(screen_win, size_win, scale);
            let center_x_win = (pos.x + PILL_W_PX * 0.5) * scale;
            let bottom_y_win = (pos.y + PILL_H_PX) * scale;
            assert!((center_x_win - screen_win.x).abs() < 1e-3, "x drift at {scale}");
            assert!((bottom_y_win - screen_win.y).abs() < 1e-3, "y drift at {scale}");
        }
    }
}
