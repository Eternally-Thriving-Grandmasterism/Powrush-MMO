//! CAM-MOVE-POLISH-1 — camera & movement feel polish for the play camera.
//!
//! 1. Smooth look-ahead: while the hero moves, the follow pivot leads gently along the
//!    horizontal velocity (capped), eased with frame-rate-independent exponential damping.
//!    It is folded into `follow_camera`'s desired position and look point in `Update`, so it is
//!    part of the unpunched follow path; COMBAT-FEEL-VFX-1 still removes last frame's punch in
//!    `PreUpdate` and re-applies this frame's punch in `PostUpdate`.
//! 2. Smooth zoom: the scroll wheel still writes the orbit distance (the target); the camera
//!    eases toward it exponentially, with a subtle pitch coupling (closer = slightly lower,
//!    more heroic/intimate angle; farther = slightly higher, wider tactical Conquer Online view).
//! 3. Footing: smooth shortest-arc facing turns with a subtle bank into the turn, a subtle
//!    stride bob and forward lean while moving, and small pooled footstep dust puffs in soft
//!    stone / grass motes (never muddy brown).
//!
//! Reduced motion (camera punch scale 0) turns look-ahead, bob, lean, bank and dust off, and
//! makes zoom and facing follow their targets directly.
//!
//! Contact: info@Rathor.ai | Yoi ⚡

use std::f32::consts::{PI, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use crate::human_presence::{CamSeeThrough, HumanPresence, SoftPresence};
use crate::local_settings::LocalFeedbackFeel;

/// Look-ahead lead in seconds of horizontal velocity.
pub const LOOK_AHEAD_SECS: f32 = 0.24;
/// Maximum look-ahead lead (m).
pub const LOOK_AHEAD_MAX_M: f32 = 1.30;
/// Look-ahead exponential damping rate (1/s).
pub const LOOK_AHEAD_RATE: f32 = 4.5;
/// Below this horizontal speed (m/s) the hero counts as stopped.
pub const MOVE_EPS_SPEED: f32 = 0.05;
/// Lead closer than this to zero while stopped snaps to exact zero (m).
const LEAD_SNAP_M: f32 = 1.0e-4;

/// Zoom easing rate (1/s).
pub const ZOOM_RATE: f32 = 9.0;
/// Zoom closer than this to its target snaps exactly (m).
const ZOOM_SNAP_M: f32 = 2.0e-3;
/// CAMERA-CO-1 default distance (kept in sync with `human_presence`).
pub const CO_DIST: f32 = 11.0;
pub const CAM_DIST_MIN: f32 = 2.2;
pub const CAM_DIST_MAX: f32 = 16.0;
/// Pitch drop at the closest zoom (radians, ~7 degrees): more heroic / intimate.
pub const ZOOM_PITCH_CLOSE: f32 = 7.0 * PI / 180.0;
/// Pitch rise at the farthest zoom (radians, ~5 degrees): wider tactical framing.
pub const ZOOM_PITCH_FAR: f32 = 5.0 * PI / 180.0;
/// Above horizontal (matches `human_presence`).
const PITCH_MIN: f32 = 0.05;
/// Short of vertical (matches `human_presence`).
const PITCH_MAX: f32 = PI / 2.0 - 0.08;

/// Facing turn exponential rate (1/s).
pub const TURN_RATE: f32 = 14.0;
/// Facing closer than this to its target snaps exactly (radians).
const TURN_SNAP_RAD: f32 = 1.0e-4;
/// Bank per rad/s of yaw rate.
const BANK_PER_YAW_RATE: f32 = 0.030;
/// Maximum bank (radians, ~4.5 degrees).
pub const BANK_MAX: f32 = 4.5 * PI / 180.0;
/// Bank easing rate (1/s).
const BANK_RATE: f32 = 10.0;

/// Horizontal speed (m/s) above which the stance reads as a stride (matches `human_presence`).
pub const STRIDE_SPEED: f32 = 0.35;
/// Walk speed (m/s, matches `human_presence`).
const WALK_SPEED: f32 = 3.4;
const BOB_WALK_M: f32 = 0.030;
const BOB_SPRINT_M: f32 = 0.050;
/// Stride phase advance per metre travelled (matches the `pose_person` stride rate).
const STRIDE_PER_M: f32 = 2.2;
/// Forward lean at full stride (radians, ~3.5 degrees).
const LEAN_MAX: f32 = 3.5 * PI / 180.0;

const DUST_STEP_WALK_M: f32 = 1.15;
const DUST_STEP_SPRINT_M: f32 = 0.85;
/// Minimum seconds between puffs.
pub const DUST_MIN_INTERVAL_SECS: f32 = 0.09;
/// Puff lifetime (s).
pub const DUST_LIFE_SECS: f32 = 0.70;
/// Hard cap on live dust puffs (pooled bound).
pub const DUST_CAP: usize = 12;

/// Frame-rate-independent exponential approach weight for `rate` (1/s) over `dt`.
pub fn exp_weight(rate: f32, dt: f32) -> f32 {
    if !dt.is_finite() || dt <= 0.0 || !rate.is_finite() || rate <= 0.0 {
        return 0.0;
    }
    (1.0 - (-rate * dt).exp()).clamp(0.0, 1.0)
}

fn wrap_pi(a: f32) -> f32 {
    let mut y = (a + PI) % TAU;
    if y < 0.0 {
        y += TAU;
    }
    y - PI
}

/// Target look-ahead lead for a horizontal velocity.
pub fn look_ahead_target(velocity_xz: Vec2, reduced_motion: bool) -> Vec2 {
    if reduced_motion || !velocity_xz.is_finite() {
        return Vec2::ZERO;
    }
    let speed = velocity_xz.length();
    if speed <= MOVE_EPS_SPEED {
        return Vec2::ZERO;
    }
    velocity_xz / speed * (speed * LOOK_AHEAD_SECS).min(LOOK_AHEAD_MAX_M)
}

/// One damping step of the look-ahead lead toward its target. Never overshoots; while stopped
/// it decays and snaps to exact zero.
pub fn step_look_ahead(lead: Vec2, velocity_xz: Vec2, dt: f32, reduced_motion: bool) -> Vec2 {
    if reduced_motion {
        return Vec2::ZERO;
    }
    let target = look_ahead_target(velocity_xz, false);
    let mut next = lead + (target - lead) * exp_weight(LOOK_AHEAD_RATE, dt);
    if !next.is_finite() {
        return Vec2::ZERO;
    }
    let len = next.length();
    if len > LOOK_AHEAD_MAX_M {
        next *= LOOK_AHEAD_MAX_M / len;
    }
    if target == Vec2::ZERO && next.length() < LEAD_SNAP_M {
        return Vec2::ZERO;
    }
    next
}

/// One easing step of the displayed zoom distance toward the wheel's target distance.
pub fn step_zoom(current: f32, target: f32, dt: f32, reduced_motion: bool) -> f32 {
    let target = if target.is_finite() {
        target.clamp(CAM_DIST_MIN, CAM_DIST_MAX)
    } else {
        CO_DIST
    };
    if reduced_motion || !current.is_finite() {
        return target;
    }
    let next = current + (target - current) * exp_weight(ZOOM_RATE, dt);
    if (target - next).abs() < ZOOM_SNAP_M {
        target
    } else {
        next.clamp(CAM_DIST_MIN, CAM_DIST_MAX)
    }
}

fn smooth01(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Pitch coupling offset for a displayed zoom distance: 0 at the CO default, negative
/// (lower, more heroic) closer in, positive (higher, wider tactical) farther out. Monotonic.
pub fn zoom_pitch_offset(distance: f32, reduced_motion: bool) -> f32 {
    if reduced_motion || !distance.is_finite() {
        return 0.0;
    }
    let d = distance.clamp(CAM_DIST_MIN, CAM_DIST_MAX);
    if d < CO_DIST {
        -ZOOM_PITCH_CLOSE * smooth01((CO_DIST - d) / (CO_DIST - CAM_DIST_MIN))
    } else {
        ZOOM_PITCH_FAR * smooth01((d - CO_DIST) / (CAM_DIST_MAX - CO_DIST))
    }
}

/// Shortest-arc yaw step from `current` toward `target`.
pub fn step_facing(current: f32, target: f32, dt: f32, reduced_motion: bool) -> f32 {
    let delta = wrap_pi(target - current);
    if reduced_motion || delta.abs() < TURN_SNAP_RAD {
        return wrap_pi(target);
    }
    let next = current + delta * exp_weight(TURN_RATE, dt);
    if wrap_pi(target - next).abs() < TURN_SNAP_RAD {
        wrap_pi(target)
    } else {
        wrap_pi(next)
    }
}

/// Target bank for a yaw rate (rad/s): leans into the turn, capped.
pub fn bank_target(yaw_rate: f32, reduced_motion: bool) -> f32 {
    if reduced_motion || !yaw_rate.is_finite() {
        return 0.0;
    }
    (-yaw_rate * BANK_PER_YAW_RATE).clamp(-BANK_MAX, BANK_MAX)
}

/// Stride amount 0..1 from horizontal speed.
fn stride_amount(speed: f32, grounded: bool) -> f32 {
    if !grounded || !speed.is_finite() || speed <= STRIDE_SPEED {
        return 0.0;
    }
    ((speed - STRIDE_SPEED) / (WALK_SPEED - STRIDE_SPEED)).clamp(0.0, 1.0)
}

/// Vertical stride bob (m), never negative (feet never sink), exactly 0 at rest.
pub fn stride_bob(phase: f32, speed: f32, grounded: bool, reduced_motion: bool) -> f32 {
    let a = stride_amount(speed, grounded);
    if reduced_motion || a <= 0.0 {
        return 0.0;
    }
    let sprint = ((speed - WALK_SPEED) / 2.0).clamp(0.0, 1.0);
    phase.sin().abs() * (BOB_WALK_M + (BOB_SPRINT_M - BOB_WALK_M) * sprint) * a
}

/// Forward stride lean (radians), exactly 0 at rest.
pub fn stride_lean(speed: f32, grounded: bool, reduced_motion: bool) -> f32 {
    if reduced_motion {
        return 0.0;
    }
    LEAN_MAX * stride_amount(speed, grounded) * (speed / WALK_SPEED).clamp(0.0, 1.25) / 1.25
}

fn dust_step_m(speed: f32) -> f32 {
    let sprint = ((speed - WALK_SPEED) / 2.0).clamp(0.0, 1.0);
    DUST_STEP_WALK_M + (DUST_STEP_SPRINT_M - DUST_STEP_WALK_M) * sprint
}

/// Dust throttle: true when a puff may spawn now; advances the travelled counter.
pub fn dust_should_spawn(
    travelled: &mut f32,
    since_last: f32,
    live: usize,
    speed: f32,
    grounded: bool,
    reduced_motion: bool,
    dt: f32,
) -> bool {
    if reduced_motion || !grounded || !speed.is_finite() || speed <= STRIDE_SPEED {
        *travelled = 0.0;
        return false;
    }
    *travelled += speed * dt.max(0.0);
    let step = dust_step_m(speed);
    if live >= DUST_CAP || since_last < DUST_MIN_INTERVAL_SECS {
        // Bounded, so a full pool never releases a burst later.
        *travelled = travelled.min(step);
        return false;
    }
    if *travelled >= step {
        *travelled -= step;
        return true;
    }
    false
}

/// Polish state shared between the camera, body and dust systems.
#[derive(Resource, Debug)]
pub struct CamMovePolish {
    inner: std::sync::Mutex<CamMovePolishState>,
}

impl CamMovePolish {
    /// Locks the state (a poisoned lock is recovered, never panics).
    pub fn lock(&self) -> std::sync::MutexGuard<'_, CamMovePolishState> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl Default for CamMovePolish {
    fn default() -> Self {
        Self {
            inner: std::sync::Mutex::new(CamMovePolishState::default()),
        }
    }
}

/// Polish state shared between the camera, body and dust systems.
#[derive(Debug, Clone)]
pub struct CamMovePolishState {
    /// Current horizontal look-ahead lead (world XZ).
    pub lead: Vec2,
    /// Displayed (eased) orbit distance; `None` until the first frame seeds it.
    pub zoom: Option<f32>,
    /// Pitch coupling offset applied this frame.
    pub pitch_offset: f32,
    /// Facing target `sync_body` last asked for.
    pub target_yaw: Option<f32>,
    /// Smoothed body yaw shown this frame.
    pub shown_yaw: Option<f32>,
    /// Current bank roll (radians).
    pub bank: f32,
    /// Stride phase (radians).
    pub stride: f32,
    /// Bob applied to the body root last frame.
    pub applied_bob: f32,
    /// Tilt (lean + bank) applied to the body root last frame.
    pub applied_tilt: Quat,
    pub dust_travelled: f32,
    pub dust_since: f32,
    pub dust_side: f32,
    pub dust_count: u32,
    pub reduced_motion: bool,
}

impl Default for CamMovePolishState {
    fn default() -> Self {
        Self {
            lead: Vec2::ZERO,
            zoom: None,
            pitch_offset: 0.0,
            target_yaw: None,
            shown_yaw: None,
            bank: 0.0,
            stride: 0.0,
            applied_bob: 0.0,
            applied_tilt: Quat::IDENTITY,
            dust_travelled: 0.0,
            dust_since: 10.0,
            dust_side: 1.0,
            dust_count: 0,
            reduced_motion: false,
        }
    }
}

#[derive(Resource, Default)]
struct DustAssets {
    mesh: Handle<Mesh>,
    mats: Vec<Handle<StandardMaterial>>,
    ready: bool,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct FootstepDust {
    pub age: f32,
    pub life: f32,
    pub origin: Vec3,
    pub drift: Vec3,
    pub base_scale: f32,
}

/// Reduced motion reads as a zero camera punch scale (Comfort Low or the player's own choice).
fn reduced_from_feel(feel: Option<&LocalFeedbackFeel>) -> bool {
    feel.is_some_and(|f| f.camera_punch_scale == 0.0)
}

/// Advances look-ahead and zoom easing and returns `(lead_world, orbit_offset)` for this frame.
/// Called inside `follow_camera` (Update), before any PostUpdate camera punch.
pub(crate) fn camera_frame(
    state: &mut CamMovePolishState,
    feedback: Option<&LocalFeedbackFeel>,
    velocity: Vec3,
    orbit_pitch: f32,
    orbit_distance: f32,
    dt: f32,
    orbit_offset: impl Fn(f32, f32) -> Vec3,
) -> (Vec3, Vec3) {
    let reduced = reduced_from_feel(feedback);
    state.reduced_motion = reduced;
    let vel = Vec2::new(velocity.x, velocity.z);
    state.lead = step_look_ahead(state.lead, vel, dt, reduced);
    let zoom = match state.zoom {
        Some(z) => step_zoom(z, orbit_distance, dt, reduced),
        None => orbit_distance,
    };
    state.zoom = Some(zoom);
    state.pitch_offset = zoom_pitch_offset(zoom, reduced);
    let pitch = (orbit_pitch + state.pitch_offset).clamp(PITCH_MIN, PITCH_MAX);
    (Vec3::new(state.lead.x, 0.0, state.lead.y), orbit_offset(pitch, zoom))
}

/// Removes last frame's bob and tilt before `sync_body` writes the root.
pub(crate) fn undo_body_footing(
    state: Res<CamMovePolish>,
    mut bodies: Query<&mut Transform, With<HumanPresence>>,
) {
    let mut state = state.lock();
    let bob = state.applied_bob;
    let tilt = state.applied_tilt;
    if bob == 0.0 && tilt == Quat::IDENTITY {
        return;
    }
    for mut tf in &mut bodies {
        tf.translation.y -= bob;
        tf.rotation *= tilt.inverse();
    }
    state.applied_bob = 0.0;
    state.applied_tilt = Quat::IDENTITY;
}

fn yaw_of(q: Quat) -> f32 {
    let f = q * Vec3::Z;
    f.x.atan2(f.z)
}

/// Smooth facing, bank, stride bob and lean on the body root, after `sync_body`.
///
/// `pub(crate)` so ANIM-PIPELINE-1 can order its live pose accents strictly after it.
pub(crate) fn apply_body_footing(
    time: Res<Time>,
    presence: Res<SoftPresence>,
    state: Res<CamMovePolish>,
    mut bodies: Query<&mut Transform, With<HumanPresence>>,
) {
    let mut state = state.lock();
    let dt = time.delta_secs();
    let reduced = state.reduced_motion;
    let speed = Vec2::new(presence.velocity.x, presence.velocity.z).length();
    let moving = presence.grounded && speed > STRIDE_SPEED;
    if moving {
        state.stride = (state.stride + dt * speed * STRIDE_PER_M) % TAU;
    }
    let bob = if moving { stride_bob(state.stride, speed, true, reduced) } else { 0.0 };
    let lean = if moving { stride_lean(speed, true, reduced) } else { 0.0 };

    for mut tf in &mut bodies {
        let written = yaw_of(tf.rotation);
        // After the undo, an untouched root still shows last frame's smoothed yaw; any other yaw
        // is a fresh target from `sync_body` (or another writer).
        let untouched = state
            .shown_yaw
            .is_some_and(|prev| wrap_pi(written - prev).abs() <= 1.0e-4);
        if !untouched || state.target_yaw.is_none() {
            state.target_yaw = Some(written);
        }
        let target = state.target_yaw.unwrap_or(written);
        let shown = match state.shown_yaw {
            Some(prev_shown) => step_facing(prev_shown, target, dt, reduced),
            None => written,
        };
        let rate = match state.shown_yaw {
            Some(prev_shown) if dt > 0.0 => wrap_pi(shown - prev_shown) / dt,
            _ => 0.0,
        };
        state.shown_yaw = Some(shown);
        let want_bank = if moving { bank_target(rate, reduced) } else { 0.0 };
        state.bank += (want_bank - state.bank) * exp_weight(BANK_RATE, dt);
        if state.bank.abs() < 1.0e-5 {
            state.bank = 0.0;
        }
        let tilt = Quat::from_rotation_x(lean) * Quat::from_rotation_z(state.bank);
        let base = tf.rotation * Quat::from_rotation_y(-written);
        tf.rotation = base * Quat::from_rotation_y(shown) * tilt;
        tf.translation.y += bob;
    }
    state.applied_bob = bob;
    state.applied_tilt = Quat::from_rotation_x(lean) * Quat::from_rotation_z(state.bank);
}

/// Soft low faceted puff: a squashed flat-shaded dome, no Bevy primitives.
pub fn dust_puff_mesh() -> Mesh {
    let n = 7;
    let r = 0.32;
    let h = 0.22;
    let mut pos: Vec<[f32; 3]> = Vec::new();
    let mut nrm: Vec<[f32; 3]> = Vec::new();
    let ring: Vec<Vec3> = (0..n)
        .map(|k| {
            let a = k as f32 / n as f32 * TAU;
            Vec3::new(a.cos() * r, 0.0, a.sin() * r)
        })
        .collect();
    let top = Vec3::Y * h;
    let bot = -Vec3::Y * h * 0.35;
    let mut tri = |a: Vec3, b: Vec3, c: Vec3| {
        let nn = (b - a).cross(c - a).normalize_or_zero();
        for p in [a, b, c] {
            pos.push(p.to_array());
            nrm.push(nn.to_array());
        }
    };
    for k in 0..n {
        let a = ring[k];
        let b = ring[(k + 1) % n];
        tri(top, a, b);
        tri(bot, b, a);
    }
    let count = pos.len() as u32;
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nrm);
    mesh.insert_indices(Indices::U32((0..count).collect()));
    mesh
}

/// Soft stylized stone / grass mote colours (never muddy brown).
const DUST_COLORS: [[f32; 3]; 3] = [
    [0.80, 0.97, 1.00], // luminous cyan-white
    [1.00, 0.86, 0.48], // soft regal gold
    [0.66, 0.95, 0.62], // fresh grass green
];

fn setup_dust_assets(
    mut assets: ResMut<DustAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    assets.mesh = meshes.add(dust_puff_mesh());
    assets.mats = DUST_COLORS
        .iter()
        .map(|c| {
            mats.add(StandardMaterial {
                base_color: Color::srgba(c[0], c[1], c[2], 0.78),
                emissive: LinearRgba::rgb(c[0] * 1.6, c[1] * 1.6, c[2] * 1.6),
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                cull_mode: None,
                ..default()
            })
        })
        .collect();
    assets.ready = true;
}

fn spawn_footstep_dust(
    time: Res<Time>,
    presence: Res<SoftPresence>,
    state: Res<CamMovePolish>,
    assets: Res<DustAssets>,
    live: Query<&FootstepDust>,
    mut commands: Commands,
) {
    let mut state = state.lock();
    let dt = time.delta_secs();
    state.dust_since += dt;
    if !assets.ready {
        return;
    }
    let speed = Vec2::new(presence.velocity.x, presence.velocity.z).length();
    let count = live.iter().count();
    let mut travelled = state.dust_travelled;
    let spawn = dust_should_spawn(
        &mut travelled,
        state.dust_since,
        count,
        speed,
        presence.grounded,
        state.reduced_motion,
        dt,
    );
    state.dust_travelled = travelled;
    if !spawn {
        return;
    }
    state.dust_since = 0.0;
    state.dust_side = -state.dust_side;
    state.dust_count = state.dust_count.wrapping_add(1);
    let vel = Vec3::new(presence.velocity.x, 0.0, presence.velocity.z);
    let dir = vel.normalize_or_zero();
    let side = Vec3::new(dir.z, 0.0, -dir.x) * state.dust_side * 0.16;
    let feet_y = presence.position.y - crate::human_presence::STAND_HEIGHT;
    let origin =
        Vec3::new(presence.position.x, feet_y + 0.05, presence.position.z) + side - dir * 0.18;
    let k = state.dust_count;
    let mat = assets.mats[(k % assets.mats.len() as u32) as usize].clone();
    let sprint = speed > WALK_SPEED + 0.3;
    commands.spawn((
        FootstepDust {
            age: 0.0,
            life: DUST_LIFE_SECS,
            origin,
            drift: -dir * (0.35 + if sprint { 0.25 } else { 0.0 }) + side * 0.8 + Vec3::Y * 0.28,
            base_scale: if sprint { 1.8 } else { 1.45 },
        },
        Mesh3d(assets.mesh.clone()),
        MeshMaterial3d(mat),
        Transform::from_translation(origin).with_scale(Vec3::splat(0.6)),
        NotShadowCaster,
        CamSeeThrough,
        Name::new("FootstepDust"),
    ));
}

fn animate_footstep_dust(
    time: Res<Time>,
    mut commands: Commands,
    mut puffs: Query<(Entity, &mut FootstepDust, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (e, mut puff, mut tf) in &mut puffs {
        puff.age += dt;
        if puff.age >= puff.life {
            commands.entity(e).despawn();
            continue;
        }
        let t = (puff.age / puff.life).clamp(0.0, 1.0);
        let ease = 1.0 - (1.0 - t) * (1.0 - t);
        tf.translation = puff.origin + puff.drift * puff.life * ease;
        let s = puff.base_scale * (0.55 + 0.85 * ease) * (1.0 - 0.6 * t * t);
        tf.scale = Vec3::new(s, s * 0.75, s);
    }
}

pub struct CamMovePolishPlugin;

impl Plugin for CamMovePolishPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CamMovePolish>()
            .init_resource::<DustAssets>()
            .add_systems(Startup, setup_dust_assets)
            .add_systems(
                PostUpdate,
                (
                    apply_body_footing,
                    spawn_footstep_dust.after(apply_body_footing),
                    animate_footstep_dust,
                )
                    .before(TransformSystems::Propagate),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat_feel_vfx::{
        apply_recoil_and_camera_punch, undo_previous_camera_punch, CombatFeelState,
        ImpactTarget,
    };

    fn simulate(dt: f32, secs: f32, vel: Vec2, reduced: bool, mut lead: Vec2) -> Vec2 {
        let steps = (secs / dt).round() as usize;
        for _ in 0..steps {
            lead = step_look_ahead(lead, vel, dt, reduced);
        }
        lead
    }

    #[test]
    fn cmp1_look_ahead_damping_is_frame_rate_independent_and_settles_to_exact_zero() {
        let v = Vec2::new(0.0, -WALK_SPEED);
        let target = look_ahead_target(v, false);
        assert!(target.length() > 0.5 && target.length() <= LOOK_AHEAD_MAX_M);
        assert!(target.y < 0.0, "lead points along the velocity");
        // Same elapsed time at 30, 60 and 144 fps lands on the same lead.
        let a = simulate(1.0 / 30.0, 0.5, v, false, Vec2::ZERO);
        let b = simulate(1.0 / 60.0, 0.5, v, false, Vec2::ZERO);
        let c = simulate(1.0 / 144.0, 0.5, v, false, Vec2::ZERO);
        assert!((a - b).length() < 1e-4 && (b - c).length() < 1e-4, "{a} {b} {c}");
        assert!(b.length() > 0.3 * target.length() && b.length() < target.length(), "converging, no overshoot");
        let settled = simulate(1.0 / 60.0, 3.0, v, false, Vec2::ZERO);
        assert!((settled - target).length() < 1e-3, "settles on the target lead");
        // Sprint lead is capped.
        let fast = look_ahead_target(Vec2::new(40.0, 0.0), false);
        assert!((fast.length() - LOOK_AHEAD_MAX_M).abs() < 1e-6);
        // Direction reversal eases through, never snaps.
        let rev = step_look_ahead(settled, -v, 1.0 / 60.0, false);
        assert!(rev.y < 0.0 && (rev - settled).length() < 0.2, "no snap on reversal: {rev}");
        let turned = simulate(1.0 / 60.0, 3.0, -v, false, settled);
        assert!((turned + target).length() < 1e-3);
        // Stopping decays back to exact zero, with no drift afterwards.
        let mut lead = settled;
        let mut prev = lead.length();
        for _ in 0..400 {
            lead = step_look_ahead(lead, Vec2::ZERO, 1.0 / 60.0, false);
            assert!(lead.length() <= prev + 1e-7);
            prev = lead.length();
        }
        assert_eq!(lead, Vec2::ZERO, "stopped lead is exact zero");
        // Reduced motion: zero lead.
        assert_eq!(simulate(1.0 / 60.0, 2.0, v, true, Vec2::ZERO), Vec2::ZERO);
        assert_eq!(step_look_ahead(settled, v, 1.0 / 60.0, true), Vec2::ZERO);
    }

    #[test]
    fn cmp1_zoom_easing_and_pitch_coupling_are_monotonic_clamped_and_never_overshoot() {
        // Ease from the default out to max: monotonic, no overshoot, exact settle.
        let mut z = CO_DIST;
        let mut frames = 0;
        while z != CAM_DIST_MAX && frames < 600 {
            let next = step_zoom(z, CAM_DIST_MAX, 1.0 / 60.0, false);
            assert!(next >= z && next <= CAM_DIST_MAX, "monotonic, clamped: {z} -> {next}");
            z = next;
            frames += 1;
        }
        assert_eq!(z, CAM_DIST_MAX);
        assert!(frames > 5, "zoom eases over several frames, not a snap ({frames})");
        // Frame-rate independence.
        let run = |dt: f32| {
            let mut z = CAM_DIST_MIN;
            for _ in 0..(0.4 / dt).round() as usize {
                z = step_zoom(z, 14.0, dt, false);
            }
            z
        };
        assert!((run(1.0 / 30.0) - run(1.0 / 120.0)).abs() < 1e-3);
        // Reduced motion follows the wheel directly; out-of-range targets clamp.
        assert_eq!(step_zoom(CO_DIST, CAM_DIST_MIN, 1.0 / 60.0, true), CAM_DIST_MIN);
        assert_eq!(step_zoom(CO_DIST, 99.0, 1.0 / 60.0, true), CAM_DIST_MAX);
        assert_eq!(step_zoom(CO_DIST, -5.0, 1.0, false), CAM_DIST_MIN);

        // Pitch coupling: zero at the CO default, monotonic rising with distance, bounded.
        assert_eq!(zoom_pitch_offset(CO_DIST, false), 0.0);
        let mut prev = f32::NEG_INFINITY;
        let mut d = CAM_DIST_MIN - 1.0;
        while d <= CAM_DIST_MAX + 1.0 {
            let p = zoom_pitch_offset(d, false);
            assert!(p >= prev - 1e-7, "monotonic at {d}");
            assert!((-ZOOM_PITCH_CLOSE - 1e-6..=ZOOM_PITCH_FAR + 1e-6).contains(&p));
            prev = p;
            d += 0.1;
        }
        assert!(zoom_pitch_offset(CAM_DIST_MIN, false) < -0.1, "closer = lower heroic angle");
        assert!(zoom_pitch_offset(CAM_DIST_MAX, false) > 0.07, "farther = higher tactical angle");
        assert_eq!(zoom_pitch_offset(CAM_DIST_MIN, true), 0.0);
    }

    #[test]
    fn cmp1_facing_turns_shortest_arc_and_stride_bob_is_zero_at_rest_and_reduced_motion_safe() {
        // From 170 deg to -170 deg is a +20 deg turn across the wrap, not -340.
        let start = 170.0_f32.to_radians();
        let target = -170.0_f32.to_radians();
        let one = step_facing(start, target, 1.0 / 60.0, false);
        let moved = wrap_pi(one - start);
        assert!(moved > 0.0 && moved < 20.0_f32.to_radians(), "shortest arc, partial step: {moved}");
        let mut y = start;
        for _ in 0..240 {
            y = step_facing(y, target, 1.0 / 60.0, false);
        }
        assert!(wrap_pi(y - target).abs() < 1e-5, "settles on target");
        assert_eq!(step_facing(start, target, 1.0 / 60.0, true), wrap_pi(target), "reduced motion snaps");
        // Bank leans into the turn and is capped; reduced motion is flat.
        assert!(bank_target(2.0, false) < 0.0 && bank_target(-2.0, false) > 0.0);
        assert!((bank_target(100.0, false).abs() - BANK_MAX).abs() < 1e-6);
        assert_eq!(bank_target(2.0, true), 0.0);
        // Bob and lean: exactly zero at rest, positive while striding, zero under reduced motion.
        for phase in [0.0, 0.7, 1.9, 3.3] {
            assert_eq!(stride_bob(phase, 0.0, true, false), 0.0);
            assert_eq!(stride_bob(phase, WALK_SPEED, false, false), 0.0, "airborne: no stride bob");
            assert_eq!(stride_bob(phase, WALK_SPEED, true, true), 0.0);
            assert!(stride_bob(phase, WALK_SPEED, true, false) >= 0.0);
        }
        assert!(stride_bob(PI / 2.0, WALK_SPEED, true, false) > 0.02);
        assert!(stride_bob(PI / 2.0, 5.4, true, false) > stride_bob(PI / 2.0, WALK_SPEED, true, false));
        assert_eq!(stride_lean(0.0, true, false), 0.0);
        assert!(stride_lean(WALK_SPEED, true, false) > 0.0);
        assert_eq!(stride_lean(WALK_SPEED, true, true), 0.0);
    }

    #[test]
    fn cmp1_dust_puffs_are_throttled_bounded_and_despawn_after_their_lifetime() {
        let dt = 1.0 / 60.0;
        let mut travelled = 0.0;
        let mut since = 10.0;
        let mut spawned = 0;
        let mut live: Vec<f32> = Vec::new();
        let mut max_live = 0;
        for _ in 0..600 {
            for age in &mut live {
                *age += dt;
            }
            live.retain(|a| *a < DUST_LIFE_SECS);
            since += dt;
            if dust_should_spawn(&mut travelled, since, live.len(), 5.4, true, false, dt) {
                spawned += 1;
                since = 0.0;
                live.push(0.0);
            }
            max_live = max_live.max(live.len());
        }
        assert!(spawned >= 10, "sprinting spawns dust, got {spawned}");
        assert!(max_live <= DUST_CAP, "live puffs bounded by the cap, got {max_live}");
        // Standing still, airborne, or reduced motion: never spawns.
        for (speed, grounded, reduced) in [(0.0, true, false), (5.4, false, false), (5.4, true, true)] {
            let mut t = 5.0;
            for _ in 0..120 {
                assert!(!dust_should_spawn(&mut t, 10.0, 0, speed, grounded, reduced, dt));
            }
        }
        // Min interval throttle.
        let mut t = 10.0;
        assert!(!dust_should_spawn(&mut t, 0.0, 0, 5.4, true, false, dt));

        // ECS: puffs spawned into an App despawn once past their lifetime.
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_millis(50),
            ))
            .add_systems(Update, animate_footstep_dust);
        for _ in 0..3 {
            app.world_mut().spawn((
                FootstepDust { age: 0.0, life: DUST_LIFE_SECS, origin: Vec3::ZERO, drift: Vec3::Y, base_scale: 1.0 },
                Transform::default(),
            ));
        }
        let count = |app: &mut App| app.world_mut().query::<&FootstepDust>().iter(app.world()).count();
        app.update();
        assert_eq!(count(&mut app), 3);
        for _ in 0..20 {
            app.update();
        }
        assert_eq!(count(&mut app), 0, "dust despawns after its lifetime");
        let mesh = dust_puff_mesh();
        assert!(mesh.count_vertices() >= 12 && mesh.count_vertices().is_multiple_of(3));
        for c in DUST_COLORS {
            assert!(c[2] > 0.45 && c[1] >= c[0] * 0.6, "vivid stylized motes, never muddy brown");
        }
    }

    /// Look-ahead lives inside the follow target, so COMBAT-FEEL-VFX-1's punch undo keeps the
    /// unpunched path (with look-ahead) exact: zero pivot drift.
    #[test]
    fn cmp1_look_ahead_coexists_with_combat_camera_punch_zero_pivot_drift() {
        const FOLLOW_T: f32 = 0.12;
        #[derive(Resource, Default)]
        struct Drive {
            home: Vec3,
            vel: Vec3,
        }
        fn follow_with_look_ahead(
            polish: Res<CamMovePolish>,
            drive: Res<Drive>,
            time: Res<Time>,
            mut cams: Query<&mut Transform, With<Camera3d>>,
        ) {
            let mut guard = polish.lock();
            let (lead, _) = camera_frame(
                &mut guard,
                None,
                drive.vel,
                50.0_f32.to_radians(),
                CO_DIST,
                time.delta_secs(),
                |_, d| Vec3::new(0.0, d, 0.0),
            );
            for mut cam in &mut cams {
                cam.translation = cam.translation.lerp(drive.home + lead, FOLLOW_T);
            }
        }
        let build = || {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .init_resource::<CombatFeelState>()
                .init_resource::<CamMovePolish>()
                .insert_resource(Drive::default())
                .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                    std::time::Duration::from_millis(16),
                ))
                .add_systems(PreUpdate, undo_previous_camera_punch)
                .add_systems(Update, follow_with_look_ahead)
                .add_systems(PostUpdate, apply_recoil_and_camera_punch);
            app.world_mut()
                .spawn((Camera3d::default(), Transform::from_translation(Vec3::new(0.0, 6.0, 8.0))));
            app
        };
        let cam_of = |app: &mut App| {
            app.world_mut()
                .query_filtered::<&Transform, With<Camera3d>>()
                .single(app.world())
                .unwrap()
                .translation
        };
        let mut base = build();
        let mut punched = build();
        punched
            .world_mut()
            .resource_mut::<CombatFeelState>()
            .trigger_impact(ImpactTarget::Predator, Vec3::NEG_Z, false, false);
        let mut max_err = 0.0_f32;
        let mut punched_frames = 0;
        let mut max_lead = 0.0_f32;
        for frame in 0..240 {
            let moving = frame < 60;
            for app in [&mut base, &mut punched] {
                let mut d = app.world_mut().resource_mut::<Drive>();
                d.vel = if moving { Vec3::new(WALK_SPEED, 0.0, 0.0) } else { Vec3::ZERO };
                if moving {
                    d.home += Vec3::new(WALK_SPEED * 0.016, 0.0, 0.0);
                }
                app.update();
            }
            let applied = punched.world().resource::<CombatFeelState>().applied_cam_offset;
            if applied.length() > 1e-4 {
                punched_frames += 1;
            }
            max_lead = max_lead.max(base.world().resource::<CamMovePolish>().lock().lead.length());
            max_err = max_err.max((cam_of(&mut punched) - applied - cam_of(&mut base)).length());
            for app in [&mut base, &mut punched] {
                app.world_mut().resource_mut::<CombatFeelState>().tick(0.016);
            }
        }
        assert!(punched_frames >= 3, "punch live for several frames");
        assert!(max_lead > 0.5, "look-ahead was active ({max_lead})");
        assert!(max_err < 1e-5, "unpunched look-ahead path exact, drift {max_err}");
        assert_eq!(base.world().resource::<CamMovePolish>().lock().lead, Vec2::ZERO, "lead returns to exact zero");
    }
}
