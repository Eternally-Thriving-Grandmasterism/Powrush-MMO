//! COMBAT-FEEL-VFX-1 — juicy, unmistakable AAA melee combat feel & hit feedback in the
//! vivid Powrush palette (regal gold, logo orange, royal purple, rare ruby, luminous cyan/white;
//! zero brown or beige):
//! 1. Dual-layered kinetic melee slash crescent (160ms sweep in the player's facing direction).
//! 2. Landed-hit-gated impact starburst flash, shock-ring & 12 radial ballistic sparks.
//! 3. Target hit-recoil & brief local impact hitstop (45ms hit / 55ms kill) + zero-drift
//!    micro camera punch that respects reduced-motion settings.
//! 4. Crisp rising & fading floating combat numbers with distinct vivid gold/orange highlights
//!    for Counter/crit and +XP / kill-XP popups.
//! 5. Luminous royal-purple / gold / ruby / cyan kill dissolve burst on foe defeat.
//!
//! Presentation-only: watches live resources for action edges, never mutates combat rules or
//! gameplay clocks, adds zero extra lights, and uses custom flat-shaded procedural meshes
//! (zero Bevy primitive constructors).

use bevy::asset::RenderAssetUsages;
use bevy::ecs::system::SystemParam;
use bevy::light::NotShadowCaster;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;
use shared::local_settings::{GraphicsPreset, LocalSettings};

use crate::combat_core::{fight_home, CombatState, HitFeel, Predator, HEALTH};
use crate::combat_text::{combat_text_color, combat_text_font_px, CombatFloater};
use crate::droid::{Droid, DroidState, DROID_HOME};
use crate::hex_travel::HexTravelState;
use crate::human_presence::{punch_scale_for_graphics, HumanPresence, SoftPresence};
use crate::local_settings::{LocalFeedbackFeel, LocalMeshLodFeel, LocalSettingsState};

// ---------- timing & tuning constants ----------

/// Kinetic melee slash crescent duration (160ms, squarely in the 140..=180ms target window).
pub const SLASH_ARC_SECS: f32 = 0.16;
/// Impact starburst core duration on a landed hit.
pub const IMPACT_FLASH_SECS: f32 = 0.13;
/// Expanding shockwave ring duration on a landed hit.
pub const IMPACT_RING_SECS: f32 = 0.18;
/// Radial impact spark burst duration & count.
pub const IMPACT_SPARK_SECS: f32 = 0.24;
pub const IMPACT_SPARK_COUNT: usize = 12;

/// Local impact hitstop on normal landed hit (45ms) and killing blow (55ms).
pub const HITSTOP_SECS: f32 = 0.045;
pub const KILL_HITSTOP_SECS: f32 = 0.055;

/// Target hit-recoil spring duration and peak pushback distance (metres).
pub const RECOIL_SECS: f32 = 0.16;
pub const RECOIL_BACK_M: f32 = 0.24;
pub const RECOIL_TILT_RAD: f32 = 0.16;

/// Micro camera punch duration and peak impulse (metres, zero pivot drift).
pub const CAM_PUNCH_SECS: f32 = 0.12;
pub const CAM_PUNCH_HIT_M: f32 = 0.08;
pub const CAM_PUNCH_KILL_M: f32 = 0.13;

/// Kill / defeat dissolve burst motes and ring duration.
pub const KILL_MOTE_COUNT: usize = 22;
pub const KILL_MOTE_SECS: f32 = 0.65;
pub const KILL_RING_SECS: f32 = 0.42;

/// Floating combat text lifetime (matches `combat_text.rs::FLOAT_SECS`), rise & kill-XP window.
pub const FLOATER_LIFETIME_SECS: f32 = 1.2;
pub const FLOATER_RISE_MAX_PX: f32 = 28.0;
pub const KILL_XP_WINDOW_SECS: f32 = 0.45;

// ---------- vivid Powrush palette (zero brown/beige/mud) ----------

pub const PALETTE_GOLD: [f32; 3] = [1.0, 0.78, 0.20];
pub const PALETTE_LOGO_ORANGE: [f32; 3] = [1.0, 0.50, 0.10];
pub const PALETTE_ROYAL_PURPLE: [f32; 3] = [0.68, 0.30, 1.0];
pub const PALETTE_RARE_RUBY: [f32; 3] = [1.0, 0.24, 0.44];
pub const PALETTE_CYAN_WHITE: [f32; 3] = [0.46, 0.95, 1.0];
pub const PALETTE_FLASH_CORE: [f32; 3] = [1.0, 0.96, 0.78];

// ---------- pure deterministic state machines ----------

/// Target struck by a landed melee hit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImpactTarget {
    Predator,
    Droid,
}

/// Phase of the local target hitstop / recoil state machine (no `f32` in `PartialEq`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CombatFeelPhase {
    Idle,
    Hitstop,
    Recoiling,
}

/// Classification of a floating combat text line for color & pop styling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FloaterKind {
    Counter,
    Xp,
    Hit,
    Took,
    Miss,
    Other,
}

/// Pure snapshot of live combat counters for edge detection (all integers/bools, `Eq`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FeelSnapshot {
    pub strikes: u32,
    pub predator_taken: u32,
    pub droid_taken: u32,
    pub counters: u32,
}

/// Pure edges detected between two consecutive frames.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FeelEdges {
    pub slash_arc: bool,
    pub predator_hit: bool,
    pub predator_kill: bool,
    pub droid_hit: bool,
    pub droid_kill: bool,
    pub counter_hit: bool,
}

impl FeelEdges {
    pub fn any_landed_hit(self) -> bool {
        self.predator_hit || self.droid_hit
    }

    pub fn any_kill(self) -> bool {
        self.predator_kill || self.droid_kill
    }
}

/// Detect melee VFX edges between `prev` and `next`.
/// Strictly gates impact flash/sparks/recoil/hitstop/punch on landed hits (`taken` rises),
/// so misses and whiffs only spawn the kinetic slash arc.
pub fn detect_feel_edges(prev: FeelSnapshot, next: FeelSnapshot) -> FeelEdges {
    let predator_hit = next.predator_taken > prev.predator_taken;
    let predator_kill = prev.predator_taken < HEALTH && next.predator_taken >= HEALTH;
    let droid_hit = next.droid_taken > prev.droid_taken;
    let droid_kill = prev.droid_taken < HEALTH && next.droid_taken >= HEALTH;
    FeelEdges {
        slash_arc: next.strikes > prev.strikes,
        predator_hit,
        predator_kill,
        droid_hit,
        droid_kill,
        counter_hit: (predator_hit || droid_hit) && next.counters > prev.counters,
    }
}

/// Pure local hitstop, target recoil, and micro camera punch state machine.
#[derive(Resource, Debug, Default)]
pub struct CombatFeelState {
    pub hitstop_rem: f32,
    pub recoil_target: Option<ImpactTarget>,
    pub recoil_age: f32,
    pub recoil_dir: Vec3,
    pub cam_punch_age: f32,
    pub cam_punch_amp: f32,
    pub cam_punch_dir: Vec3,
    pub kill_xp_window: f32,
    pub applied_cam_offset: Vec3,
    pub applied_predator_recoil: Vec3,
    pub applied_droid_recoil: Vec3,
}

impl CombatFeelState {
    pub fn phase(&self) -> CombatFeelPhase {
        if self.hitstop_rem > 0.0 {
            CombatFeelPhase::Hitstop
        } else if self.recoil_target.is_some() && self.recoil_age < RECOIL_SECS {
            CombatFeelPhase::Recoiling
        } else {
            CombatFeelPhase::Idle
        }
    }

    pub fn trigger_impact(
        &mut self,
        target: ImpactTarget,
        strike_dir: Vec3,
        kill: bool,
        counter: bool,
    ) {
        let dir = Vec3::new(strike_dir.x, 0.0, strike_dir.z).normalize_or(Vec3::NEG_Z);
        self.hitstop_rem = if kill { KILL_HITSTOP_SECS } else { HITSTOP_SECS };
        if !kill {
            self.recoil_target = Some(target);
            self.recoil_age = 0.0;
            self.recoil_dir = dir;
        } else {
            self.recoil_target = None;
            self.recoil_age = RECOIL_SECS;
            self.kill_xp_window = KILL_XP_WINDOW_SECS;
        }
        self.cam_punch_age = 0.0;
        self.cam_punch_amp = if kill || counter {
            CAM_PUNCH_KILL_M
        } else {
            CAM_PUNCH_HIT_M
        };
        self.cam_punch_dir = dir;
    }

    /// Advance the state machine by `dt` seconds. Returns effective local VFX dt
    /// (`0.0` while in impact hitstop, `dt` otherwise).
    pub fn tick(&mut self, dt: f32) -> f32 {
        let dt = dt.max(0.0);
        if self.kill_xp_window > 0.0 {
            self.kill_xp_window = (self.kill_xp_window - dt).max(0.0);
        }
        if self.cam_punch_amp > 0.0 {
            self.cam_punch_age += dt;
            if self.cam_punch_age >= CAM_PUNCH_SECS {
                self.cam_punch_age = CAM_PUNCH_SECS;
                self.cam_punch_amp = 0.0;
            }
        }
        if self.hitstop_rem > 0.0 {
            self.hitstop_rem = (self.hitstop_rem - dt).max(0.0);
            return 0.0;
        }
        if self.recoil_target.is_some() {
            self.recoil_age += dt;
            if self.recoil_age >= RECOIL_SECS {
                self.recoil_age = RECOIL_SECS;
                self.recoil_target = None;
            }
        }
        dt
    }

    /// Current recoil displacement vector (world XZ) for `target`.
    pub fn recoil_offset(&self, target: ImpactTarget) -> Vec3 {
        if self.recoil_target != Some(target) {
            return Vec3::ZERO;
        }
        let mag = recoil_curve(self.recoil_age) * RECOIL_BACK_M;
        self.recoil_dir * mag
    }

    /// Current micro camera punch displacement vector, scaled by `punch_scale` (0 = reduced motion).
    pub fn camera_punch_offset(&self, punch_scale: f32) -> Vec3 {
        if self.cam_punch_amp <= 0.0 || !punch_scale.is_finite() || punch_scale <= 0.0 {
            return Vec3::ZERO;
        }
        let k = camera_punch_curve(self.cam_punch_age);
        let scale = punch_scale.clamp(0.0, 1.0);
        let horiz = self.cam_punch_dir * (self.cam_punch_amp * k * scale);
        let lift = Vec3::Y * (self.cam_punch_amp * 0.25 * k * scale);
        horiz + lift
    }
}

// ---------- pure animation & styling curves ----------

/// Kinetic slash arc alpha over its 160ms lifetime: crisp bright onset, smooth fade to 0.
pub fn slash_arc_alpha(age: f32) -> f32 {
    let t = (age / SLASH_ARC_SECS).clamp(0.0, 1.0);
    let fade = ((1.0 - t) / 0.55).clamp(0.0, 1.0);
    fade * fade * 0.94
}

/// Kinetic slash arc sweep rotation (radians) around Y as it whips across the strike plane.
pub fn slash_arc_sweep_rad(age: f32) -> f32 {
    let t = (age / SLASH_ARC_SECS).clamp(0.0, 1.0);
    let eased = 1.0 - (1.0 - t).powi(3);
    -0.55 + 1.10 * eased
}

/// Kinetic slash arc radial scale over its lifetime.
pub fn slash_arc_scale(age: f32) -> f32 {
    let t = (age / SLASH_ARC_SECS).clamp(0.0, 1.0);
    0.82 + 0.34 * (1.0 - (1.0 - t) * (1.0 - t))
}

/// Impact flash core alpha & scale.
pub fn impact_flash_alpha(age: f32) -> f32 {
    let t = (age / IMPACT_FLASH_SECS).clamp(0.0, 1.0);
    (1.0 - t).powi(2)
}

pub fn impact_flash_scale(age: f32) -> f32 {
    let t = (age / IMPACT_FLASH_SECS).clamp(0.0, 1.0);
    0.55 + 1.05 * (1.0 - (1.0 - t).powi(2))
}

/// Expanding shockwave ring alpha & scale.
pub fn shock_ring_alpha(age: f32, duration: f32) -> f32 {
    let t = (age / duration.max(1e-4)).clamp(0.0, 1.0);
    (1.0 - t) * 0.88
}

pub fn shock_ring_scale(age: f32, duration: f32, max_scale: f32) -> f32 {
    let t = (age / duration.max(1e-4)).clamp(0.0, 1.0);
    0.35 + (max_scale - 0.35) * (1.0 - (1.0 - t).powi(3))
}

/// Target recoil spring curve: fast snap back, smooth elastic return to 0.
pub fn recoil_curve(age: f32) -> f32 {
    let t = (age / RECOIL_SECS).clamp(0.0, 1.0);
    if t >= 1.0 {
        0.0
    } else if t < 0.20 {
        t / 0.20
    } else {
        let u = (t - 0.20) / 0.80;
        (1.0 - u) * (1.0 - u)
    }
}

/// Micro camera punch curve: crisp initial impulse decaying smoothly to 0 with no oscillation drift.
pub fn camera_punch_curve(age: f32) -> f32 {
    let t = (age / CAM_PUNCH_SECS).clamp(0.0, 1.0);
    if t >= 1.0 {
        0.0
    } else {
        let u = 1.0 - t;
        u * u * (1.0 - 0.35 * t)
    }
}

/// Ballistic offset for an impact spark shard at `age`.
pub fn spark_position(origin: Vec3, dir: Vec3, speed: f32, age: f32) -> Vec3 {
    let t = age.clamp(0.0, IMPACT_SPARK_SECS);
    let drag = 1.0 - 0.55 * (t / IMPACT_SPARK_SECS);
    let gravity = Vec3::Y * (-4.2 * t * t);
    origin + dir * (speed * t * drag) + gravity
}

/// Radial outward + upward spark direction & speed for spark `k` of `n`.
pub fn impact_spark_vel(k: usize, n: usize) -> (Vec3, f32) {
    let angle = (k as f32 / n.max(1) as f32) * std::f32::consts::TAU + 0.22;
    let up = 0.28 + 0.62 * (((k * 5 + 1) % 7) as f32 / 6.0);
    let dir = Vec3::new(angle.cos(), up, angle.sin()).normalize_or(Vec3::Y);
    let speed = 3.4 + 1.8 * (((k * 3) % 4) as f32 / 3.0);
    (dir, speed)
}

/// Swirling upward dissolve mote position on foe defeat.
pub fn dissolve_mote_position(origin: Vec3, idx: usize, count: usize, age: f32) -> Vec3 {
    let t = (age / KILL_MOTE_SECS).clamp(0.0, 1.0);
    let base_angle = (idx as f32 / count.max(1) as f32) * std::f32::consts::TAU;
    let swirl = base_angle + t * 2.6;
    let radius = 0.25 + (0.85 + 0.45 * ((idx % 4) as f32 / 3.0)) * (1.0 - (1.0 - t).powi(2));
    let rise = 0.25 + (1.65 + 0.75 * (((idx * 7) % 5) as f32 / 4.0)) * t;
    origin + Vec3::new(swirl.cos() * radius, rise, swirl.sin() * radius)
}

/// Classify a floating combat text line into its `FloaterKind`.
pub fn classify_floater(line: &str) -> FloaterKind {
    if line == crate::combat_core::COUNTER_WORD {
        FloaterKind::Counter
    } else if line.starts_with('+') && line.ends_with(" XP") {
        FloaterKind::Xp
    } else if line.starts_with(crate::combat_text::PLACEHOLDER_DEALT_FLOAT) {
        FloaterKind::Hit
    } else if line.starts_with(crate::combat_text::PLACEHOLDER_TAKEN_FLOAT) {
        FloaterKind::Took
    } else if line == crate::combat_text::PLACEHOLDER_MISSED_FLOAT {
        FloaterKind::Miss
    } else {
        FloaterKind::Other
    }
}

/// Smooth upward rise (pixels) over a floater's normalized progress `0..=1`.
pub fn floater_rise_px(progress: f32) -> f32 {
    let t = progress.clamp(0.0, 1.0);
    let eased = 1.0 - (1.0 - t).powi(2);
    FLOATER_RISE_MAX_PX * eased
}

/// Smooth alpha over a floater's normalized progress `0..=1` (solid first 65%, clean fade-out).
pub fn floater_alpha(progress: f32) -> f32 {
    let t = progress.clamp(0.0, 1.0);
    if t <= 0.65 {
        1.0
    } else {
        let u = ((t - 0.65) / 0.35).clamp(0.0, 1.0);
        1.0 - u * u
    }
}

/// Font scale pop for high-emphasis floaters (Counter / kill-XP) over their normalized progress.
pub fn floater_font_scale(kind: FloaterKind, kill_xp_active: bool, progress: f32) -> f32 {
    let t = progress.clamp(0.0, 1.0);
    let pop = (1.0 - (t / 0.25).clamp(0.0, 1.0)).powi(2);
    match kind {
        FloaterKind::Counter => 1.14 + 0.16 * pop,
        FloaterKind::Xp if kill_xp_active => 1.12 + 0.14 * pop,
        FloaterKind::Xp => 1.04 + 0.08 * pop,
        _ => 1.0,
    }
}

/// Vivid palette color for a floating combat text line, respecting `combat_high_contrast`.
pub fn floater_color(kind: FloaterKind, settings: &LocalSettings, alpha: f32) -> Color {
    let a = alpha.clamp(0.0, 1.0);
    if settings.combat_high_contrast {
        return combat_text_color(settings).with_alpha(a);
    }
    let rgb = match kind {
        FloaterKind::Counter => PALETTE_LOGO_ORANGE,
        FloaterKind::Xp => PALETTE_GOLD,
        FloaterKind::Hit => [0.88, 0.98, 1.0],
        FloaterKind::Took => PALETTE_RARE_RUBY,
        FloaterKind::Miss => [0.74, 0.78, 0.90],
        FloaterKind::Other => [0.96, 0.97, 1.0],
    };
    Color::srgba(rgb[0], rgb[1], rgb[2], a)
}

// ---------- procedural flat-shaded meshes (zero Bevy primitives) ----------

struct FlatMeshBuilder {
    pos: Vec<[f32; 3]>,
    norm: Vec<[f32; 3]>,
}

impl FlatMeshBuilder {
    fn new() -> Self {
        Self { pos: Vec::new(), norm: Vec::new() }
    }

    fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3) {
        let n = (b - a).cross(c - a).normalize_or(Vec3::Y).to_array();
        self.pos.extend_from_slice(&[a.to_array(), b.to_array(), c.to_array()]);
        self.norm.extend_from_slice(&[n, n, n]);
    }

    fn quad_double_sided(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3) {
        self.tri(a, b, c);
        self.tri(a, c, d);
        self.tri(a, c, b);
        self.tri(a, d, c);
    }

    fn finish(self) -> Mesh {
        let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.pos);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.norm);
        mesh
    }
}

/// Tapered 150-degree kinetic slash crescent (double-sided ribbon with sharp leading tip).
pub fn kinetic_crescent_mesh(inner_r: f32, outer_r: f32, span_rad: f32) -> Mesh {
    let mut b = FlatMeshBuilder::new();
    let segs = 14usize;
    let half = span_rad * 0.5;
    for i in 0..segs {
        let f0 = i as f32 / segs as f32;
        let f1 = (i + 1) as f32 / segs as f32;
        let a0 = -half + f0 * span_rad;
        let a1 = -half + f1 * span_rad;
        // Taper thickness cleanly at both ends, thickest near the leading edge (f ~ 0.65).
        let w0 = ((f0 * std::f32::consts::PI).sin() * (0.55 + 0.45 * f0)).max(0.06);
        let w1 = ((f1 * std::f32::consts::PI).sin() * (0.55 + 0.45 * f1)).max(0.06);
        let r_in0 = outer_r - (outer_r - inner_r) * w0;
        let r_in1 = outer_r - (outer_r - inner_r) * w1;
        let y0 = 0.05 * (f0 - 0.5);
        let y1 = 0.05 * (f1 - 0.5);
        let p0_in = Vec3::new(a0.sin() * r_in0, y0, a0.cos() * r_in0);
        let p0_out = Vec3::new(a0.sin() * outer_r, y0, a0.cos() * outer_r);
        let p1_out = Vec3::new(a1.sin() * outer_r, y1, a1.cos() * outer_r);
        let p1_in = Vec3::new(a1.sin() * r_in1, y1, a1.cos() * r_in1);
        b.quad_double_sided(p0_in, p0_out, p1_out, p1_in);
    }
    b.finish()
}

/// 6-pointed 3D emissive starburst core for landed-hit impact flashes.
pub fn impact_star_mesh() -> Mesh {
    let mut b = FlatMeshBuilder::new();
    let axes = [
        (Vec3::X, Vec3::Y, Vec3::Z),
        (Vec3::Y, Vec3::Z, Vec3::X),
        (Vec3::Z, Vec3::X, Vec3::Y),
    ];
    let tip = 0.46;
    let waist = 0.11;
    for (axis, u, v) in axes {
        for sign in [-1.0f32, 1.0] {
            let p = axis * (tip * sign);
            let ring = [u * waist, v * waist, -u * waist, -v * waist];
            for k in 0..4 {
                let r0 = ring[k];
                let r1 = ring[(k + 1) % 4];
                if sign > 0.0 {
                    b.tri(p, r0, r1);
                } else {
                    b.tri(p, r1, r0);
                }
            }
        }
    }
    b.finish()
}

/// Flat-shaded expanding shockwave ring (16 segments, double-sided).
pub fn shock_ring_mesh(inner_r: f32, outer_r: f32) -> Mesh {
    let mut b = FlatMeshBuilder::new();
    let segs = 16usize;
    for i in 0..segs {
        let a0 = (i as f32 / segs as f32) * std::f32::consts::TAU;
        let a1 = ((i + 1) as f32 / segs as f32) * std::f32::consts::TAU;
        let p0_in = Vec3::new(a0.cos() * inner_r, 0.0, a0.sin() * inner_r);
        let p0_out = Vec3::new(a0.cos() * outer_r, 0.0, a0.sin() * outer_r);
        let p1_out = Vec3::new(a1.cos() * outer_r, 0.0, a1.sin() * outer_r);
        let p1_in = Vec3::new(a1.cos() * inner_r, 0.0, a1.sin() * inner_r);
        b.quad_double_sided(p0_in, p0_out, p1_out, p1_in);
    }
    b.finish()
}

/// Elongated faceted diamond shard for radial impact sparks.
pub fn spark_shard_mesh() -> Mesh {
    let mut b = FlatMeshBuilder::new();
    let front = Vec3::new(0.0, 0.0, 0.28);
    let back = Vec3::new(0.0, 0.0, -0.14);
    let r = 0.045;
    let ring = [
        Vec3::new(r, 0.0, 0.0),
        Vec3::new(0.0, r, 0.0),
        Vec3::new(-r, 0.0, 0.0),
        Vec3::new(0.0, -r, 0.0),
    ];
    for k in 0..4 {
        let r0 = ring[k];
        let r1 = ring[(k + 1) % 4];
        b.tri(front, r0, r1);
        b.tri(back, r1, r0);
    }
    b.finish()
}

/// Faceted octahedral luminous mote for kill dissolve bursts.
pub fn dissolve_mote_mesh() -> Mesh {
    let mut b = FlatMeshBuilder::new();
    let top = Vec3::Y * 0.13;
    let bot = -Vec3::Y * 0.13;
    let r = 0.085;
    let ring = [
        Vec3::new(r, 0.0, 0.0),
        Vec3::new(0.0, 0.0, r),
        Vec3::new(-r, 0.0, 0.0),
        Vec3::new(0.0, 0.0, -r),
    ];
    for k in 0..4 {
        let r0 = ring[k];
        let r1 = ring[(k + 1) % 4];
        b.tri(top, r0, r1);
        b.tri(bot, r1, r0);
    }
    b.finish()
}

// ---------- ECS components & resources ----------

#[derive(Component)]
pub struct KineticSlashArc {
    pub age: f32,
    pub base_yaw: f32,
    pub is_core: bool,
}

#[derive(Component)]
pub struct ImpactFlash {
    pub age: f32,
}

#[derive(Component)]
pub struct ImpactShockRing {
    pub age: f32,
    pub duration: f32,
    pub max_scale: f32,
}

#[derive(Component)]
pub struct ImpactSpark {
    pub age: f32,
    pub origin: Vec3,
    pub dir: Vec3,
    pub speed: f32,
}

#[derive(Component)]
pub struct KillDissolveMote {
    pub age: f32,
    pub origin: Vec3,
    pub idx: usize,
    pub count: usize,
}

#[derive(Resource, Default)]
pub struct CombatFeelWatch {
    pub last: Option<FeelSnapshot>,
}

#[derive(Resource, Default)]
pub struct CombatFeelAssets {
    ready: bool,
    outer_crescent: Handle<Mesh>,
    inner_crescent: Handle<Mesh>,
    impact_star: Handle<Mesh>,
    shock_ring: Handle<Mesh>,
    spark_shard: Handle<Mesh>,
    dissolve_mote: Handle<Mesh>,
    slash_outer_mat: Handle<StandardMaterial>,
    slash_core_mat: Handle<StandardMaterial>,
    flash_core_mat: Handle<StandardMaterial>,
    ring_hit_mat: Handle<StandardMaterial>,
    ring_gold_mat: Handle<StandardMaterial>,
    ring_kill_mat: Handle<StandardMaterial>,
    spark_mats: [Handle<StandardMaterial>; 3],
    mote_mats: [Handle<StandardMaterial>; 4],
}

fn unlit_emissive(rgb: [f32; 3], emissive: f32, alpha: f32, blend: bool) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgba(rgb[0], rgb[1], rgb[2], alpha),
        emissive: LinearRgba::rgb(rgb[0] * emissive, rgb[1] * emissive, rgb[2] * emissive),
        unlit: true,
        alpha_mode: if blend { AlphaMode::Blend } else { AlphaMode::Opaque },
        cull_mode: None,
        ..default()
    }
}

fn setup_feel_assets(
    mut assets: ResMut<CombatFeelAssets>,
    meshes: Option<ResMut<Assets<Mesh>>>,
    mats: Option<ResMut<Assets<StandardMaterial>>>,
) {
    let (Some(mut meshes), Some(mut mats)) = (meshes, mats) else {
        return;
    };
    assets.outer_crescent = meshes.add(kinetic_crescent_mesh(0.72, 1.52, 2.60));
    assets.inner_crescent = meshes.add(kinetic_crescent_mesh(0.98, 1.38, 2.35));
    assets.impact_star = meshes.add(impact_star_mesh());
    assets.shock_ring = meshes.add(shock_ring_mesh(0.32, 0.56));
    assets.spark_shard = meshes.add(spark_shard_mesh());
    assets.dissolve_mote = meshes.add(dissolve_mote_mesh());

    assets.slash_outer_mat = mats.add(unlit_emissive(PALETTE_LOGO_ORANGE, 4.2, 0.92, true));
    assets.slash_core_mat = mats.add(unlit_emissive(PALETTE_CYAN_WHITE, 5.2, 0.95, true));
    assets.flash_core_mat = mats.add(unlit_emissive(PALETTE_FLASH_CORE, 6.8, 0.96, true));
    assets.ring_hit_mat = mats.add(unlit_emissive(PALETTE_CYAN_WHITE, 4.6, 0.88, true));
    assets.ring_gold_mat = mats.add(unlit_emissive(PALETTE_GOLD, 5.2, 0.92, true));
    assets.ring_kill_mat = mats.add(unlit_emissive(PALETTE_ROYAL_PURPLE, 5.0, 0.90, true));
    assets.spark_mats = [
        mats.add(unlit_emissive(PALETTE_GOLD, 5.4, 1.0, false)),
        mats.add(unlit_emissive(PALETTE_LOGO_ORANGE, 5.0, 1.0, false)),
        mats.add(unlit_emissive(PALETTE_CYAN_WHITE, 5.6, 1.0, false)),
    ];
    assets.mote_mats = [
        mats.add(unlit_emissive(PALETTE_ROYAL_PURPLE, 4.8, 1.0, false)),
        mats.add(unlit_emissive(PALETTE_GOLD, 5.2, 1.0, false)),
        mats.add(unlit_emissive(PALETTE_RARE_RUBY, 4.8, 1.0, false)),
        mats.add(unlit_emissive(PALETTE_CYAN_WHITE, 5.0, 1.0, false)),
    ];
    assets.ready = true;
}

// ---------- ECS systems ----------

#[derive(SystemParam)]
struct FeelRead<'w, 's> {
    combat: Option<Res<'w, CombatState>>,
    hit_feel: Option<Res<'w, HitFeel>>,
    droid: Option<Res<'w, DroidState>>,
    presence: Option<Res<'w, SoftPresence>>,
    travel: Option<Res<'w, HexTravelState>>,
    body: Query<'w, 's, &'static Transform, With<HumanPresence>>,
    predators: Query<'w, 's, &'static GlobalTransform, With<Predator>>,
    droids: Query<'w, 's, &'static GlobalTransform, With<Droid>>,
}

fn player_facing_xz(body: &Query<&Transform, With<HumanPresence>>) -> Vec3 {
    body.iter().next().map_or(Vec3::NEG_Z, |t| {
        let f = t.rotation * Vec3::Z;
        Vec3::new(f.x, 0.0, f.z).normalize_or(Vec3::NEG_Z)
    })
}

fn current_snapshot(read: &FeelRead) -> FeelSnapshot {
    FeelSnapshot {
        strikes: read.combat.as_deref().map_or(0, |c| c.strikes),
        predator_taken: read.combat.as_deref().map_or(0, |c| c.predator_taken),
        droid_taken: read.droid.as_deref().map_or(0, |d| d.taken),
        counters: read.hit_feel.as_deref().map_or(0, |f| f.counters),
    }
}

fn spawn_impact_burst(
    commands: &mut Commands,
    assets: &CombatFeelAssets,
    origin: Vec3,
    golden: bool,
) {
    commands.spawn((
        ImpactFlash { age: 0.0 },
        Mesh3d(assets.impact_star.clone()),
        MeshMaterial3d(assets.flash_core_mat.clone()),
        Transform::from_translation(origin).with_scale(Vec3::splat(0.55)),
        NotShadowCaster,
        Name::new("ImpactFlash"),
    ));
    let ring_mat = if golden {
        assets.ring_gold_mat.clone()
    } else {
        assets.ring_hit_mat.clone()
    };
    commands.spawn((
        ImpactShockRing {
            age: 0.0,
            duration: IMPACT_RING_SECS,
            max_scale: if golden { 2.35 } else { 1.85 },
        },
        Mesh3d(assets.shock_ring.clone()),
        MeshMaterial3d(ring_mat),
        Transform::from_translation(origin)
            .with_rotation(Quat::from_rotation_x(0.45))
            .with_scale(Vec3::splat(0.35)),
        NotShadowCaster,
        Name::new("ImpactShockRing"),
    ));
    for k in 0..IMPACT_SPARK_COUNT {
        let (dir, speed) = impact_spark_vel(k, IMPACT_SPARK_COUNT);
        let mat = assets.spark_mats[k % assets.spark_mats.len()].clone();
        commands.spawn((
            ImpactSpark { age: 0.0, origin, dir, speed },
            Mesh3d(assets.spark_shard.clone()),
            MeshMaterial3d(mat),
            Transform::from_translation(origin)
                .with_rotation(Quat::from_rotation_arc(Vec3::Z, dir)),
            NotShadowCaster,
            Name::new("ImpactSpark"),
        ));
    }
}

fn spawn_kill_dissolve(commands: &mut Commands, assets: &CombatFeelAssets, origin: Vec3) {
    commands.spawn((
        ImpactShockRing {
            age: 0.0,
            duration: KILL_RING_SECS,
            max_scale: 3.1,
        },
        Mesh3d(assets.shock_ring.clone()),
        MeshMaterial3d(assets.ring_kill_mat.clone()),
        Transform::from_translation(origin + Vec3::Y * 0.25).with_scale(Vec3::splat(0.40)),
        NotShadowCaster,
        Name::new("KillDissolveRing"),
    ));
    for idx in 0..KILL_MOTE_COUNT {
        let mat = assets.mote_mats[idx % assets.mote_mats.len()].clone();
        let pos = dissolve_mote_position(origin, idx, KILL_MOTE_COUNT, 0.0);
        commands.spawn((
            KillDissolveMote {
                age: 0.0,
                origin,
                idx,
                count: KILL_MOTE_COUNT,
            },
            Mesh3d(assets.dissolve_mote.clone()),
            MeshMaterial3d(mat),
            Transform::from_translation(pos),
            NotShadowCaster,
            Name::new("KillDissolveMote"),
        ));
    }
}

/// Watches live combat state and spawns slash arcs, landed-hit impacts, and kill dissolves.
fn watch_combat_feel_edges(
    mut commands: Commands,
    assets: Res<CombatFeelAssets>,
    mut watch: ResMut<CombatFeelWatch>,
    mut state: ResMut<CombatFeelState>,
    read: FeelRead,
) {
    let snap = current_snapshot(&read);
    let Some(prev) = watch.last.replace(snap) else {
        return;
    };
    if !assets.ready {
        return;
    }
    let edges = detect_feel_edges(prev, snap);
    let player_pos = read.presence.as_deref().map_or(Vec3::ZERO, |p| p.position);
    let fwd = player_facing_xz(&read.body);

    if edges.slash_arc {
        let yaw = fwd.x.atan2(fwd.z);
        let center = player_pos + fwd * 0.30 + Vec3::Y * 0.95;
        let base_rot = Quat::from_rotation_y(yaw + slash_arc_sweep_rad(0.0))
            * Quat::from_rotation_x(-0.22);
        commands.spawn((
            KineticSlashArc { age: 0.0, base_yaw: yaw, is_core: false },
            Mesh3d(assets.outer_crescent.clone()),
            MeshMaterial3d(assets.slash_outer_mat.clone()),
            Transform::from_translation(center).with_rotation(base_rot),
            NotShadowCaster,
            Name::new("KineticSlashArc"),
        ));
        commands.spawn((
            KineticSlashArc { age: 0.0, base_yaw: yaw, is_core: true },
            Mesh3d(assets.inner_crescent.clone()),
            MeshMaterial3d(assets.slash_core_mat.clone()),
            Transform::from_translation(center + Vec3::Y * 0.02).with_rotation(base_rot),
            NotShadowCaster,
            Name::new("KineticSlashCore"),
        ));
    }

    if edges.predator_hit {
        let foe_base = read
            .predators
            .iter()
            .next()
            .map(|g| g.translation())
            .unwrap_or_else(|| {
                let h = read
                    .travel
                    .as_deref()
                    .map_or(crate::combat_core::STAVEHOLD_FIGHT_HOME, |t| fight_home(t.current));
                Vec3::new(h[0], 0.0, h[1])
            });
        let strike_dir = (foe_base - player_pos).normalize_or(fwd);
        state.trigger_impact(
            ImpactTarget::Predator,
            strike_dir,
            edges.predator_kill,
            edges.counter_hit,
        );
        spawn_impact_burst(
            &mut commands,
            &assets,
            foe_base + Vec3::Y * 0.95,
            edges.predator_kill || edges.counter_hit,
        );
        if edges.predator_kill {
            spawn_kill_dissolve(&mut commands, &assets, foe_base);
        }
    }

    if edges.droid_hit {
        let droid_base = read
            .droids
            .iter()
            .next()
            .map(|g| g.translation())
            .unwrap_or(Vec3::new(DROID_HOME[0], 0.0, DROID_HOME[1]));
        let strike_dir = (droid_base - player_pos).normalize_or(fwd);
        state.trigger_impact(
            ImpactTarget::Droid,
            strike_dir,
            edges.droid_kill,
            edges.counter_hit,
        );
        spawn_impact_burst(
            &mut commands,
            &assets,
            droid_base + Vec3::Y * 0.95,
            edges.droid_kill || edges.counter_hit,
        );
        if edges.droid_kill {
            spawn_kill_dissolve(&mut commands, &assets, droid_base);
        }
    }
}

type SlashArcItem<'a> = (
    Entity,
    &'a mut KineticSlashArc,
    &'a mut Transform,
    &'a MeshMaterial3d<StandardMaterial>,
);
type ImpactFlashItem<'a> = (
    Entity,
    &'a mut ImpactFlash,
    &'a mut Transform,
    &'a MeshMaterial3d<StandardMaterial>,
);
type ImpactRingItem<'a> = (
    Entity,
    &'a mut ImpactShockRing,
    &'a mut Transform,
    &'a MeshMaterial3d<StandardMaterial>,
);
type ImpactSparkItem<'a> = (Entity, &'a mut ImpactSpark, &'a mut Transform);
type KillMoteItem<'a> = (Entity, &'a mut KillDissolveMote, &'a mut Transform);

type OnlySlashArc = (
    Without<ImpactFlash>,
    Without<ImpactShockRing>,
    Without<ImpactSpark>,
    Without<KillDissolveMote>,
);
type OnlyImpactFlash = (
    Without<KineticSlashArc>,
    Without<ImpactShockRing>,
    Without<ImpactSpark>,
    Without<KillDissolveMote>,
);
type OnlyImpactRing = (
    Without<KineticSlashArc>,
    Without<ImpactFlash>,
    Without<ImpactSpark>,
    Without<KillDissolveMote>,
);
type OnlyImpactSpark = (
    Without<KineticSlashArc>,
    Without<ImpactFlash>,
    Without<ImpactShockRing>,
    Without<KillDissolveMote>,
);
type OnlyKillMote = (
    Without<KineticSlashArc>,
    Without<ImpactFlash>,
    Without<ImpactShockRing>,
    Without<ImpactSpark>,
);

#[derive(SystemParam)]
struct VfxQueries<'w, 's> {
    arcs: Query<'w, 's, SlashArcItem<'static>, OnlySlashArc>,
    flashes: Query<'w, 's, ImpactFlashItem<'static>, OnlyImpactFlash>,
    rings: Query<'w, 's, ImpactRingItem<'static>, OnlyImpactRing>,
    sparks: Query<'w, 's, ImpactSparkItem<'static>, OnlyImpactSpark>,
    motes: Query<'w, 's, KillMoteItem<'static>, OnlyKillMote>,
}

/// Steps all active combat VFX entities, pausing impact sparks/flashes cleanly during local hitstop.
fn animate_combat_feel_vfx(
    time: Res<Time>,
    mut commands: Commands,
    mut state: ResMut<CombatFeelState>,
    mut mats: Option<ResMut<Assets<StandardMaterial>>>,
    mut q: VfxQueries,
) {
    let raw_dt = time.delta_secs();
    let vfx_dt = state.tick(raw_dt);

    for (e, mut arc, mut tf, mat_h) in &mut q.arcs {
        arc.age += raw_dt;
        if arc.age >= SLASH_ARC_SECS {
            commands.entity(e).despawn();
            continue;
        }
        let sweep = slash_arc_sweep_rad(arc.age);
        let scale = slash_arc_scale(arc.age);
        tf.rotation = Quat::from_rotation_y(arc.base_yaw + sweep) * Quat::from_rotation_x(-0.22);
        tf.scale = Vec3::splat(if arc.is_core { scale * 1.02 } else { scale });
        if let Some(mut m) = mats.as_mut().and_then(|a| a.get_mut(&mat_h.0)) {
            m.base_color = m.base_color.with_alpha(slash_arc_alpha(arc.age));
        }
    }

    for (e, mut flash, mut tf, mat_h) in &mut q.flashes {
        flash.age += vfx_dt;
        if flash.age >= IMPACT_FLASH_SECS {
            commands.entity(e).despawn();
            continue;
        }
        tf.scale = Vec3::splat(impact_flash_scale(flash.age));
        tf.rotation = Quat::from_rotation_y(flash.age * 16.0);
        if let Some(mut m) = mats.as_mut().and_then(|a| a.get_mut(&mat_h.0)) {
            m.base_color = m.base_color.with_alpha(impact_flash_alpha(flash.age));
        }
    }

    for (e, mut ring, mut tf, mat_h) in &mut q.rings {
        ring.age += vfx_dt;
        if ring.age >= ring.duration {
            commands.entity(e).despawn();
            continue;
        }
        tf.scale = Vec3::splat(shock_ring_scale(ring.age, ring.duration, ring.max_scale));
        if let Some(mut m) = mats.as_mut().and_then(|a| a.get_mut(&mat_h.0)) {
            m.base_color = m
                .base_color
                .with_alpha(shock_ring_alpha(ring.age, ring.duration));
        }
    }

    for (e, mut spark, mut tf) in &mut q.sparks {
        spark.age += vfx_dt;
        if spark.age >= IMPACT_SPARK_SECS {
            commands.entity(e).despawn();
            continue;
        }
        tf.translation = spark_position(spark.origin, spark.dir, spark.speed, spark.age);
        let s = (1.0 - (spark.age / IMPACT_SPARK_SECS)).clamp(0.15, 1.0);
        tf.scale = Vec3::new(s, s, s * 1.25);
    }

    for (e, mut mote, mut tf) in &mut q.motes {
        mote.age += raw_dt;
        if mote.age >= KILL_MOTE_SECS {
            commands.entity(e).despawn();
            continue;
        }
        tf.translation = dissolve_mote_position(mote.origin, mote.idx, mote.count, mote.age);
        let t = (mote.age / KILL_MOTE_SECS).clamp(0.0, 1.0);
        let scale = (1.0 - t * t).max(0.05);
        tf.scale = Vec3::splat(scale);
        tf.rotation = Quat::from_rotation_y(mote.age * 5.0 + mote.idx as f32);
    }
}

type PredatorOnly = (With<Predator>, Without<Droid>, Without<Camera3d>);
type DroidOnly = (With<Droid>, Without<Predator>, Without<Camera3d>);
type CameraOnly = (With<Camera3d>, Without<Predator>, Without<Droid>);

#[derive(SystemParam)]
pub(crate) struct RecoilPunchParams<'w, 's> {
    feedback: Option<Res<'w, LocalFeedbackFeel>>,
    mesh_lod: Option<Res<'w, LocalMeshLodFeel>>,
    predators: Query<'w, 's, &'static mut Transform, PredatorOnly>,
    droids: Query<'w, 's, &'static mut Transform, DroidOnly>,
    cameras: Query<'w, 's, &'static mut Transform, CameraOnly>,
}

/// Removes last frame's applied micro camera punch in `PreUpdate`, before `follow_camera`
/// eases from the camera's current position in `Update`, so the punch never feeds the
/// follow lerp. `apply_recoil_and_camera_punch` re-applies this frame's punch later.
pub(crate) fn undo_previous_camera_punch(
    mut state: ResMut<CombatFeelState>,
    mut cameras: Query<&mut Transform, With<Camera3d>>,
) {
    let applied = state.applied_cam_offset;
    if applied == Vec3::ZERO {
        return;
    }
    for mut cam in &mut cameras {
        cam.translation -= applied;
    }
    // The camera no longer carries the punch, so the `PostUpdate` pass adds this frame's full offset.
    state.applied_cam_offset = Vec3::ZERO;
}

/// Applies zero-drift target recoil and reduced-motion-safe micro camera punch in `PostUpdate`.
pub(crate) fn apply_recoil_and_camera_punch(
    mut state: ResMut<CombatFeelState>,
    mut p: RecoilPunchParams,
) {
    let want_pred = state.recoil_offset(ImpactTarget::Predator);
    if want_pred != state.applied_predator_recoil {
        let delta = want_pred - state.applied_predator_recoil;
        for mut tf in &mut p.predators {
            tf.translation += delta;
        }
        state.applied_predator_recoil = want_pred;
    }

    let want_droid = state.recoil_offset(ImpactTarget::Droid);
    if want_droid != state.applied_droid_recoil {
        let delta = want_droid - state.applied_droid_recoil;
        for mut tf in &mut p.droids {
            tf.translation += delta;
        }
        state.applied_droid_recoil = want_droid;
    }

    let raw_scale = p.feedback.as_deref().map_or(1.0, |f| f.camera_punch_scale);
    let preset = p.mesh_lod.as_deref().map_or(GraphicsPreset::Medium, |l| l.preset);
    let punch_scale = punch_scale_for_graphics(raw_scale, preset);
    let want_cam = state.camera_punch_offset(punch_scale);
    if want_cam != state.applied_cam_offset {
        let delta = want_cam - state.applied_cam_offset;
        for mut cam in &mut p.cameras {
            cam.translation += delta;
        }
        state.applied_cam_offset = want_cam;
    }
}

/// Styles live `CombatFloater` popups with smooth upward rise, fade-out alpha, and vivid
/// gold/orange highlights for Counter/crit and +XP / kill-XP popups.
///
/// Runs in `PostUpdate` after `combat_text_post`, which rewrites every live floater's
/// `node.top = Val::Px(y)` from a fresh screen projection each frame. Subtracting
/// `floater_rise_px(progress)` once from that fresh `y` gives the exact rise on screen
/// with no accumulation across frames.
fn style_combat_floaters(
    time: Res<Time>,
    state: Res<CombatFeelState>,
    settings: Option<Res<LocalSettingsState>>,
    mut floaters: Query<(&CombatFloater, &Text, &mut Node, &mut TextColor, &mut TextFont)>,
) {
    let Some(settings) = settings else { return };
    let now = time.elapsed_secs_f64();
    let base_px = combat_text_font_px(&settings.inner);
    let kill_xp_active = state.kill_xp_window > 0.0;

    for (f, text, mut node, mut color, mut font) in &mut floaters {
        let rem = (f.until - now).max(0.0) as f32;
        let progress = (1.0 - rem / FLOATER_LIFETIME_SECS).clamp(0.0, 1.0);
        let kind = classify_floater(&text.0);
        let alpha = floater_alpha(progress);
        color.0 = floater_color(kind, &settings.inner, alpha);
        let scale = floater_font_scale(kind, kill_xp_active, progress);
        font.font_size = FontSize::Px(base_px * scale);
        if let Val::Px(top_px) = node.top {
            node.top = Val::Px(top_px - floater_rise_px(progress));
        }
    }
}

pub struct CombatFeelVfxPlugin;

impl Plugin for CombatFeelVfxPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CombatFeelWatch>()
            .init_resource::<CombatFeelState>()
            .init_resource::<CombatFeelAssets>()
            .add_systems(Startup, setup_feel_assets)
            .add_systems(
                Update,
                (watch_combat_feel_edges, animate_combat_feel_vfx).chain(),
            )
            // After `combat_text_post` rewrites `node.top` each frame, so the rise is drawn.
            .add_systems(
                PostUpdate,
                style_combat_floaters.after(crate::combat_text::combat_text_post),
            )
            .add_systems(PreUpdate, undo_previous_camera_punch)
            .add_systems(
                PostUpdate,
                apply_recoil_and_camera_punch
                    .after(crate::first_hour_camera::glance_toward_nearest_node)
                    .before(TransformSystems::Propagate),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::peace_audio::title_online_stays_grey;

    fn assert_mesh_valid(mesh: &Mesh, label: &str) {
        assert!(mesh.indices().is_none(), "{label}: must be flat-shaded non-indexed");
        let n = mesh.count_vertices();
        assert!(n >= 12 && n.is_multiple_of(3), "{label}: bad vertex count {n}");
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(pos)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("{label}: missing positions");
        };
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(norm)) =
            mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
        else {
            panic!("{label}: missing normals");
        };
        assert_eq!(pos.len(), norm.len());
        for (p, nm) in pos.iter().zip(norm.iter()) {
            assert!(p.iter().all(|v| v.is_finite()), "{label}: non-finite pos");
            let len = Vec3::from_array(*nm).length();
            assert!((len - 1.0).abs() < 1e-3, "{label}: non-unit normal {len}");
        }
    }

    #[test]
    fn cfv1_slash_arc_timing_and_alpha_envelope() {
        assert!((0.14..=0.18).contains(&SLASH_ARC_SECS));
        assert!(slash_arc_alpha(0.0) > 0.9);
        assert!(slash_arc_alpha(SLASH_ARC_SECS * 0.5) > 0.5);
        assert_eq!(slash_arc_alpha(SLASH_ARC_SECS), 0.0);
        assert!(slash_arc_sweep_rad(SLASH_ARC_SECS) > slash_arc_sweep_rad(0.0));
        assert!(slash_arc_scale(SLASH_ARC_SECS) > slash_arc_scale(0.0));
    }

    #[test]
    fn cfv1_landed_hit_gating_ignores_whiffs_and_detects_kills() {
        let base = FeelSnapshot::default();
        // Whiff: strikes increments, neither predator_taken nor droid_taken rises.
        let whiff = FeelSnapshot { strikes: 1, ..base };
        let e = detect_feel_edges(base, whiff);
        assert!(e.slash_arc);
        assert!(!e.any_landed_hit());
        assert!(!e.any_kill());
        assert!(!e.counter_hit);

        // Landed hit on Prowler with counter.
        let hit = FeelSnapshot { strikes: 2, predator_taken: 8, counters: 1, ..whiff };
        let e2 = detect_feel_edges(whiff, hit);
        assert!(e2.slash_arc && e2.predator_hit && e2.counter_hit && !e2.predator_kill);

        // Killing blow on Prowler.
        let pre_kill = FeelSnapshot { strikes: 10, predator_taken: HEALTH - 8, ..base };
        let kill = FeelSnapshot { strikes: 11, predator_taken: HEALTH, ..base };
        let ek = detect_feel_edges(pre_kill, kill);
        assert!(ek.predator_hit && ek.predator_kill && ek.any_kill());

        // Respawn reset (HEALTH -> 0) must not trigger impact or kill dissolve.
        let respawn = FeelSnapshot { strikes: 11, predator_taken: 0, ..base };
        let er = detect_feel_edges(kill, respawn);
        assert!(!er.any_landed_hit() && !er.any_kill());

        // Landed hit & kill on Threshold Sentry (Droid).
        let dh = detect_feel_edges(base, FeelSnapshot { strikes: 1, droid_taken: 8, ..base });
        assert!(dh.droid_hit && !dh.droid_kill);
        let dk = detect_feel_edges(
            FeelSnapshot { strikes: 5, droid_taken: HEALTH - 8, ..base },
            FeelSnapshot { strikes: 6, droid_taken: HEALTH, ..base },
        );
        assert!(dk.droid_hit && dk.droid_kill);
    }

    #[test]
    fn cfv1_hitstop_and_recoil_state_machine_deterministic() {
        assert!((0.035..=0.055).contains(&HITSTOP_SECS));
        assert!((0.035..=0.055).contains(&KILL_HITSTOP_SECS));
        let mut st = CombatFeelState::default();
        assert_eq!(st.phase(), CombatFeelPhase::Idle);

        st.trigger_impact(ImpactTarget::Predator, Vec3::NEG_Z, false, false);
        assert_eq!(st.phase(), CombatFeelPhase::Hitstop);
        // During hitstop, local vfx dt is 0.0.
        assert_eq!(st.tick(0.02), 0.0);
        assert_eq!(st.phase(), CombatFeelPhase::Hitstop);
        // Hitstop completes -> enters Recoiling.
        assert_eq!(st.tick(0.03), 0.0);
        assert_eq!(st.phase(), CombatFeelPhase::Recoiling);

        let vfx_dt = st.tick(0.032);
        assert!((vfx_dt - 0.032).abs() < 1e-6);
        let peak = st.recoil_offset(ImpactTarget::Predator).length();
        assert!(peak > 0.15 && peak <= RECOIL_BACK_M + 1e-5);
        assert_eq!(st.recoil_offset(ImpactTarget::Droid), Vec3::ZERO);

        // Decays cleanly back to Idle and zero recoil.
        for _ in 0..10 {
            st.tick(0.025);
        }
        assert_eq!(st.phase(), CombatFeelPhase::Idle);
        assert_eq!(st.recoil_offset(ImpactTarget::Predator), Vec3::ZERO);
    }

    #[test]
    fn cfv1_camera_punch_decays_to_zero_and_respects_reduced_motion() {
        let mut st = CombatFeelState::default();
        st.trigger_impact(ImpactTarget::Predator, Vec3::new(1.0, 0.0, 0.0), false, true);
        let initial = st.camera_punch_offset(1.0);
        assert!(initial.length() > 0.05);
        // Reduced motion (scale 0.0) always yields exact zero offset.
        assert_eq!(st.camera_punch_offset(0.0), Vec3::ZERO);
        let mut settings = LocalSettings::peace_defaults();
        settings.toggle_reduced_motion();
        let feel = LocalFeedbackFeel::from_settings(&settings);
        let scaled = punch_scale_for_graphics(feel.camera_punch_scale, GraphicsPreset::High);
        assert_eq!(st.camera_punch_offset(scaled), Vec3::ZERO);

        // After CAM_PUNCH_SECS, punch returns to exact zero (zero drift).
        for _ in 0..8 {
            st.tick(0.02);
        }
        assert_eq!(st.camera_punch_offset(1.0), Vec3::ZERO);
    }

    #[test]
    fn cfv1_floater_classification_colors_rise_and_fade() {
        assert_eq!(classify_floater(crate::combat_core::COUNTER_WORD), FloaterKind::Counter);
        assert_eq!(classify_floater("+10 XP"), FloaterKind::Xp);
        assert_eq!(classify_floater("Hit 8"), FloaterKind::Hit);
        assert_eq!(classify_floater("Took 15"), FloaterKind::Took);
        assert_eq!(classify_floater("Miss"), FloaterKind::Miss);

        let normal = LocalSettings::peace_defaults();
        let c_counter = floater_color(FloaterKind::Counter, &normal, 1.0);
        let c_xp = floater_color(FloaterKind::Xp, &normal, 1.0);
        let c_hit = floater_color(FloaterKind::Hit, &normal, 1.0);
        assert_ne!(c_counter, c_hit);
        assert_ne!(c_xp, c_hit);
        assert_ne!(c_counter, c_xp);

        // High-contrast accessibility mode keeps contrast color with alpha.
        let mut hc = LocalSettings::peace_defaults();
        hc.combat_high_contrast = true;
        assert_eq!(
            floater_color(FloaterKind::Counter, &hc, 0.5),
            combat_text_color(&hc).with_alpha(0.5)
        );

        assert_eq!(floater_rise_px(0.0), 0.0);
        assert!((floater_rise_px(1.0) - FLOATER_RISE_MAX_PX).abs() < 1e-4);
        assert_eq!(floater_alpha(0.0), 1.0);
        assert_eq!(floater_alpha(0.65), 1.0);
        assert!(floater_alpha(0.85) < 0.8);
        assert_eq!(floater_alpha(1.0), 0.0);
        assert!(floater_font_scale(FloaterKind::Xp, true, 0.0) > 1.2);
    }

    #[test]
    fn cfv1_procedural_meshes_valid_flat_shaded_unit_normals() {
        assert_mesh_valid(&kinetic_crescent_mesh(0.72, 1.52, 2.60), "outer_crescent");
        assert_mesh_valid(&kinetic_crescent_mesh(0.98, 1.38, 2.35), "inner_crescent");
        assert_mesh_valid(&impact_star_mesh(), "impact_star");
        assert_mesh_valid(&shock_ring_mesh(0.32, 0.56), "shock_ring");
        assert_mesh_valid(&spark_shard_mesh(), "spark_shard");
        assert_mesh_valid(&dissolve_mote_mesh(), "dissolve_mote");
    }

    #[test]
    fn cfv1_plugin_spawns_slash_impact_and_kill_dissolve_in_bevy_app() {
        assert!(title_online_stays_grey(), "Online must stay grey");
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<CombatState>()
            .init_resource::<SoftPresence>()
            .add_plugins(CombatFeelVfxPlugin);

        // First update only snapshots — no burst on boot.
        app.update();
        assert_eq!(app.world_mut().query::<&KineticSlashArc>().iter(app.world()).count(), 0);
        assert_eq!(app.world_mut().query::<&ImpactFlash>().iter(app.world()).count(), 0);

        // Whiff: spawns dual-layer KineticSlashArc (2), zero ImpactFlash / ImpactSpark.
        app.world_mut().resource_mut::<CombatState>().strikes += 1;
        app.update();
        assert_eq!(app.world_mut().query::<&KineticSlashArc>().iter(app.world()).count(), 2);
        assert_eq!(app.world_mut().query::<&ImpactFlash>().iter(app.world()).count(), 0);
        assert_eq!(app.world_mut().query::<&ImpactSpark>().iter(app.world()).count(), 0);

        // Landed hit: spawns ImpactFlash (1), ImpactShockRing (1), ImpactSpark (12).
        {
            let mut c = app.world_mut().resource_mut::<CombatState>();
            c.strikes += 1;
            c.predator_taken += 8;
        }
        app.update();
        assert_eq!(app.world_mut().query::<&ImpactFlash>().iter(app.world()).count(), 1);
        assert_eq!(app.world_mut().query::<&ImpactShockRing>().iter(app.world()).count(), 1);
        assert_eq!(app.world_mut().query::<&ImpactSpark>().iter(app.world()).count(), IMPACT_SPARK_COUNT);
        assert_eq!(app.world_mut().query::<&KillDissolveMote>().iter(app.world()).count(), 0);

        // Killing blow: spawns KillDissolveMote (22) + dissolve ring.
        {
            let mut c = app.world_mut().resource_mut::<CombatState>();
            c.strikes += 1;
            c.predator_taken = HEALTH;
        }
        app.update();
        assert_eq!(
            app.world_mut().query::<&KillDissolveMote>().iter(app.world()).count(),
            KILL_MOTE_COUNT
        );
    }

    #[test]
    fn cfv1_recoil_and_camera_punch_zero_net_drift_in_bevy_app() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<CombatFeelState>()
            .add_systems(PostUpdate, apply_recoil_and_camera_punch);

        let pred_home = Vec3::new(0.0, 0.8, -17.0);
        let cam_home = Vec3::new(0.0, 6.0, 8.0);
        let pred_e = app.world_mut().spawn((Predator, Transform::from_translation(pred_home))).id();
        let cam_e = app.world_mut().spawn((Camera3d::default(), Transform::from_translation(cam_home))).id();

        app.world_mut()
            .resource_mut::<CombatFeelState>()
            .trigger_impact(ImpactTarget::Predator, Vec3::NEG_Z, false, false);

        // Peak camera punch immediately on impact.
        app.update();
        let cam_peak = app.world().get::<Transform>(cam_e).unwrap().translation;
        assert!((cam_peak - cam_home).length() > 0.05, "camera must punch on impact");

        // Step past hitstop into peak target recoil.
        app.world_mut().resource_mut::<CombatFeelState>().tick(HITSTOP_SECS + 0.01);
        app.world_mut().resource_mut::<CombatFeelState>().tick(0.032);
        app.update();
        let pred_mid = app.world().get::<Transform>(pred_e).unwrap().translation;
        assert!((pred_mid - pred_home).length() > 0.10, "predator must recoil");

        // Step past both recoil and camera punch decay -> exact restoration, zero drift.
        for _ in 0..12 {
            app.world_mut().resource_mut::<CombatFeelState>().tick(0.025);
            app.update();
        }
        let pred_end = app.world().get::<Transform>(pred_e).unwrap().translation;
        let cam_end = app.world().get::<Transform>(cam_e).unwrap().translation;
        assert!((pred_end - pred_home).length() < 1e-5, "predator must return with zero drift");
        assert!((cam_end - cam_home).length() < 1e-5, "camera must return with zero drift");
    }

    /// Clerk RETURN `7902969593`: the rise must survive `combat_text_post`, which rewrites
    /// `node.top` in `PostUpdate`. Runs the real plugin schedule plus `combat_text_post`
    /// and checks the floater's final `Node.top` every frame.
    #[test]
    fn cfv1_floater_rise_reaches_final_node_top_after_combat_text_post() {
        use bevy::camera::{ComputedCameraValues, RenderTargetInfo};
        use crate::combat_text::{CombatFloater, FloatSide};
        use crate::ui_above_world::LivedUiCamera;
        use bevy::window::PrimaryWindow;

        let inner = LocalSettings {
            combat_floating_on: true,
            combat_show_dealt: true,
            combat_show_taken: true,
            combat_log_on: false,
            ..LocalSettings::peace_defaults()
        };
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<CombatState>()
            .init_resource::<SoftPresence>()
            .init_resource::<crate::combat_text::CombatTextQueue>()
            .init_resource::<crate::combat_text::CombatTextLog>()
            .init_resource::<crate::combat_text::CombatTextFloaters>()
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_millis(100),
            ))
            .add_plugins(crate::combat_text::CombatTextPlugin)
            .add_plugins(CombatFeelVfxPlugin);
        crate::test_env::single_thread(&mut app);
        app.insert_resource(LocalSettingsState { inner, dirty: false });
        app.world_mut().spawn(LivedUiCamera);
        app.world_mut().spawn((Window::default(), PrimaryWindow));
        let cam = Camera {
            computed: ComputedCameraValues {
                target_info: Some(RenderTargetInfo {
                    physical_size: UVec2::new(1280, 720),
                    scale_factor: 1.0,
                }),
                clip_from_view: bevy::math::proj::perspective_infinite_reverse(1.0, 1280.0 / 720.0, 0.1),
                ..default()
            },
            ..default()
        };
        app.world_mut().spawn((Camera3d::default(), GlobalTransform::default(), cam));
        app.update();

        let anchor = Vec3::new(0.0, -0.6, -6.0);
        let now = app.world().resource::<Time>().elapsed_secs_f64();
        let until = now + f64::from(FLOATER_LIFETIME_SECS);
        let floater = app
            .world_mut()
            .spawn((
                CombatFloater { anchor, until, lift_px: 0.0, lane: 0, side: FloatSide::Foe },
                Visibility::Hidden,
                Node { position_type: PositionType::Absolute, ..default() },
                Text::new("Hit 8"),
                TextFont::default(),
                TextColor(Color::WHITE),
            ))
            .id();

        // Reference: the same scene with `combat_text_post` only, so its fresh `y` is the base.
        let mut reference = App::new();
        reference
            .add_plugins(MinimalPlugins)
            .init_resource::<crate::combat_text::CombatTextQueue>()
            .init_resource::<crate::combat_text::CombatTextLog>()
            .init_resource::<crate::combat_text::CombatTextFloaters>()
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_millis(100),
            ))
            .add_plugins(crate::combat_text::CombatTextPlugin);
        crate::test_env::single_thread(&mut reference);
        reference.insert_resource(LocalSettingsState {
            inner: LocalSettings {
                combat_floating_on: true,
                combat_show_dealt: true,
                combat_show_taken: true,
                combat_log_on: false,
                ..LocalSettings::peace_defaults()
            },
            dirty: false,
        });
        reference.world_mut().spawn(LivedUiCamera);
        reference.world_mut().spawn((Window::default(), PrimaryWindow));
        let cam2 = Camera {
            computed: ComputedCameraValues {
                target_info: Some(RenderTargetInfo {
                    physical_size: UVec2::new(1280, 720),
                    scale_factor: 1.0,
                }),
                clip_from_view: bevy::math::proj::perspective_infinite_reverse(1.0, 1280.0 / 720.0, 0.1),
                ..default()
            },
            ..default()
        };
        reference.world_mut().spawn((Camera3d::default(), GlobalTransform::default(), cam2));
        reference.update();
        let ref_now = reference.world().resource::<Time>().elapsed_secs_f64();
        let ref_floater = reference
            .world_mut()
            .spawn((
                CombatFloater {
                    anchor,
                    until: ref_now + f64::from(FLOATER_LIFETIME_SECS),
                    lift_px: 0.0,
                    lane: 0,
                    side: FloatSide::Foe,
                },
                Visibility::Hidden,
                Node { position_type: PositionType::Absolute, ..default() },
                Text::new("Hit 8"),
                TextFont::default(),
                TextColor(Color::WHITE),
            ))
            .id();

        let mut rose_frames = 0;
        for _ in 0..8 {
            app.update();
            reference.update();
            let Some(node) = app.world().get::<Node>(floater) else { break };
            let Some(base_node) = reference.world().get::<Node>(ref_floater) else { break };
            let (Val::Px(top), Val::Px(base_y)) = (node.top, base_node.top) else {
                panic!("floater must be placed: {:?} / {:?}", node.top, base_node.top);
            };
            let t = app.world().resource::<Time>().elapsed_secs_f64();
            let progress = (1.0 - ((until - t).max(0.0) as f32) / FLOATER_LIFETIME_SECS).clamp(0.0, 1.0);
            let rise = floater_rise_px(progress);
            assert!(
                (top - (base_y - rise)).abs() < 1e-3,
                "final top {top} must equal base {base_y} - rise {rise} (progress {progress})"
            );
            if progress > 0.0 {
                assert!(rise > 0.0);
                assert!(top < base_y, "risen floater {top} must sit above base {base_y}");
                rose_frames += 1;
            }
        }
        assert!(rose_frames >= 5, "rise must be observed on several frames, got {rose_frames}");
    }

    /// Clerk nit `7902969593`: with a follow lerp easing from the current camera position,
    /// undoing last frame's punch before the lerp keeps the unpunched follow path exact.
    #[test]
    fn cfv1_camera_punch_never_feeds_follow_lerp_zero_pivot_drift() {
        const FOLLOW_T: f32 = 0.12;
        fn lerp_follow(mut cams: Query<&mut Transform, With<Camera3d>>, home: Res<FollowHome>) {
            for mut cam in &mut cams {
                cam.translation = cam.translation.lerp(home.0, FOLLOW_T);
            }
        }
        #[derive(Resource)]
        struct FollowHome(Vec3);

        let home = Vec3::new(0.0, 6.0, 8.0);
        let build = |undo: bool| {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .init_resource::<CombatFeelState>()
                .insert_resource(FollowHome(home))
                .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                    std::time::Duration::from_millis(16),
                ))
                .add_systems(Update, lerp_follow)
                .add_systems(
                    PostUpdate,
                    apply_recoil_and_camera_punch.before(TransformSystems::Propagate),
                );
            if undo {
                app.add_systems(PreUpdate, undo_previous_camera_punch);
            }
            app.world_mut().spawn((Camera3d::default(), Transform::from_translation(home)));
            app
        };
        let cam_of = |app: &mut App| {
            app.world_mut()
                .query_filtered::<&Transform, With<Camera3d>>()
                .single(app.world())
                .unwrap()
                .translation
        };

        // Baseline: follow lerp with no punch at all, while the followed point drifts.
        let mut base = build(true);
        // Punched run with the undo pass (the shipped schedule).
        let mut fixed = build(true);
        // Punched run without the undo pass (the old behaviour Clerk flagged).
        let mut leaky = build(false);
        for app in [&mut fixed, &mut leaky] {
            app.world_mut()
                .resource_mut::<CombatFeelState>()
                .trigger_impact(ImpactTarget::Predator, Vec3::NEG_Z, false, false);
        }

        let mut max_fixed_err = 0.0_f32;
        let mut max_leaky_err = 0.0_f32;
        let mut punched_frames = 0;
        for frame in 0..40 {
            // Move the follow target so the lerp is actively easing every frame.
            let target = home + Vec3::X * (frame as f32 * 0.05);
            for app in [&mut base, &mut fixed, &mut leaky] {
                app.world_mut().resource_mut::<FollowHome>().0 = target;
                app.update();
            }
            let b = cam_of(&mut base);
            let fixed_applied = fixed.world().resource::<CombatFeelState>().applied_cam_offset;
            let leaky_applied = leaky.world().resource::<CombatFeelState>().applied_cam_offset;
            if fixed_applied.length() > 1e-4 {
                punched_frames += 1;
            }
            max_fixed_err = max_fixed_err.max((cam_of(&mut fixed) - fixed_applied - b).length());
            max_leaky_err = max_leaky_err.max((cam_of(&mut leaky) - leaky_applied - b).length());
            for app in [&mut fixed, &mut leaky] {
                app.world_mut().resource_mut::<CombatFeelState>().tick(0.016);
            }
        }
        assert!(punched_frames >= 3, "punch must be live for several frames");
        assert!(
            max_fixed_err < 1e-5,
            "unpunched follow path must be exact, got drift {max_fixed_err}"
        );
        assert!(
            max_leaky_err > 1e-3,
            "without the undo pass the punch leaks into the follow lerp ({max_leaky_err})"
        );
        let end_applied = fixed.world().resource::<CombatFeelState>().applied_cam_offset;
        assert_eq!(end_applied, Vec3::ZERO, "punch ends at exact zero");
        assert!((cam_of(&mut fixed) - cam_of(&mut base)).length() < 1e-5);
    }
}
