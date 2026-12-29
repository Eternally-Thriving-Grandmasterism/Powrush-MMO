//! SIM-SHARED-1: engine-free player movement and core combat simulation steps.
//!
//! Pure, deterministic Rust with no Bevy dependency, callable both from the
//! offline 60 Hz client hand cadence (feel unchanged per Core CUT 8190548462)
//! and from the SIM-TICK-1 20 Hz fixed-tick seam (tested for determinism and
//! 5-tick / 250 ms clamp; not wired to offline frames).
//!
//! No randomness is introduced and sim_rng is never used in any outcome.

use serde::{Deserialize, Serialize};

use crate::sim_tick::SimClock;

// --- Movement constants (exact BASE values from client/src/human_presence.rs) ---

pub const STAND_HEIGHT: f32 = 0.90;
pub const WALK_SPEED: f32 = 3.4;
pub const SPRINT_SPEED: f32 = 5.4;
pub const MOUNT_SPEED_MUL: f32 = 1.28;
pub const GRAVITY: f32 = 18.0;
pub const JUMP_SPEED: f32 = 6.62;
pub const JUMP_BUFFER_SECS: f32 = 0.12;
pub const LANDING_RECOVERY_SECS: f32 = 0.15;
pub const MOVE_ACCEL: f32 = 28.0;
pub const MOVE_DECEL: f32 = 48.0;
pub const CLASSIC_TURN_RATE: f32 = 2.5;

// --- Combat constants (exact BASE values from client/src/combat_core.rs & hit_xp.rs) ---

pub const COMBAT_HEALTH: u32 = 200;
pub const BASIC_STRIKE_HIT: u32 = 8;
pub const PREDATOR_LUNGE_HIT: u32 = 15;
pub const PREDATOR_LUNGE_SECS: f32 = 1.5;
pub const PREDATOR_RESPAWN_SECS: f32 = 30.0;
pub const PLATE_SECS: f32 = 3.0;
pub const WALL_SECS: f32 = 4.0;

pub const WORTH_NUM: u32 = 5;
pub const WORTH_DEN: u32 = 4;
pub const CAP_NUM: u32 = 6;
pub const CAP_DEN: u32 = 5;
pub const MINUTE_SOFT_CAP: u32 = 400;
pub const PAST_SOFT_CAP_PCT: u32 = 25;
pub const MINUTE_SECS: f64 = 60.0;
pub const PLAYER_HIT_XP: u32 = 0;
pub const KILL_XP_DEN: u32 = 10;

// --- Pure 2D / planar helpers ---

#[inline]
fn len_sq_2d(v: [f32; 2]) -> f32 {
    v[0] * v[0] + v[1] * v[1]
}

#[inline]
fn len_2d(v: [f32; 2]) -> f32 {
    len_sq_2d(v).sqrt()
}

#[inline]
fn normalize_or_zero_2d(v: [f32; 2]) -> [f32; 2] {
    let len = len_2d(v);
    if len > 0.0 && len.is_finite() {
        let rcp = len.recip();
        [v[0] * rcp, v[1] * rcp]
    } else {
        [0.0, 0.0]
    }
}

/// Approach horizontal velocity. Held wish: opposing motion drops on the tick,
/// sideways motion brakes at `decel`, motion along the wish ramps at `accel`.
/// Release: decel to zero.
pub fn approach_horizontal(
    current: [f32; 2],
    wish: [f32; 2],
    accel: f32,
    decel: f32,
    dt: f32,
) -> [f32; 2] {
    if len_sq_2d(wish) < 1e-8 {
        let speed = len_2d(current);
        let max_step = decel * dt;
        if speed <= max_step {
            return [0.0, 0.0];
        }
        let scale = (speed - max_step) / speed;
        return [current[0] * scale, current[1] * scale];
    }
    let wish_speed = len_2d(wish);
    let dir = [wish[0] / wish_speed, wish[1] / wish_speed];
    let cur_dot = current[0] * dir[0] + current[1] * dir[1];
    let along = cur_dot.max(0.0);
    let along = along + (wish_speed - along).clamp(-accel * dt, accel * dt);
    let side = [current[0] - dir[0] * cur_dot, current[1] - dir[1] * cur_dot];
    let side_speed = len_2d(side);
    let side = if side_speed <= decel * dt {
        [0.0, 0.0]
    } else {
        let scale = (side_speed - decel * dt) / side_speed;
        [side[0] * scale, side[1] * scale]
    };
    let out = [dir[0] * along + side[0], dir[1] * along + side[1]];
    let max_len = len_2d(current).max(wish_speed);
    let out_sq = len_sq_2d(out);
    if out_sq > max_len * max_len {
        let scale = out_sq.sqrt().recip() * max_len;
        [out[0] * scale, out[1] * scale]
    } else {
        out
    }
}

/// Computes horizontal movement speed from sprint, carry multiplier, and mount state.
pub fn move_speed(sprint_pressed: bool, can_sprint: bool, carry_mul: f32, mounted: bool) -> f32 {
    let mut speed = if sprint_pressed && can_sprint {
        SPRINT_SPEED
    } else {
        WALK_SPEED
    };
    speed *= carry_mul;
    if mounted {
        speed *= MOUNT_SPEED_MUL;
    }
    speed
}

/// Clamps planar position to the outer play plate (circular shelf or square rail).
/// Returns `(clamped_xz, inward_normal)`, with `[0.0, 0.0]` normal when inside.
pub fn clamp_plate_edge(xz: [f32; 2], bound: f32, circular: bool) -> ([f32; 2], [f32; 2]) {
    if !circular {
        let at = [xz[0].clamp(-bound, bound), xz[1].clamp(-bound, bound)];
        return (at, normalize_or_zero_2d([at[0] - xz[0], at[1] - xz[1]]));
    }
    let r = len_2d(xz);
    if r <= bound {
        return (xz, [0.0, 0.0]);
    }
    let dir = normalize_or_zero_2d(xz);
    let at = [dir[0] * bound, dir[1] * bound];
    (at, normalize_or_zero_2d([at[0] - xz[0], at[1] - xz[1]]))
}

fn default_grounded() -> bool {
    true
}

fn default_position() -> [f32; 3] {
    [0.0, STAND_HEIGHT, 0.0]
}

/// Engine-free player locomotion state. All fields carry #[serde(default)].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MoveBodyState {
    #[serde(default = "default_position")]
    pub position: [f32; 3],
    #[serde(default)]
    pub velocity: [f32; 3],
    #[serde(default = "default_grounded")]
    pub grounded: bool,
    #[serde(default)]
    pub prev_tick: Option<[f32; 3]>,
    #[serde(default)]
    pub curr_tick: Option<[f32; 3]>,
    #[serde(default)]
    pub jump_pending: bool,
    #[serde(default)]
    pub jump_buffer: f32,
    #[serde(default)]
    pub clamp_landed: bool,
    #[serde(default)]
    pub landing_remaining: f32,
}

impl Default for MoveBodyState {
    fn default() -> Self {
        Self {
            position: default_position(),
            velocity: [0.0, 0.0, 0.0],
            grounded: true,
            prev_tick: None,
            curr_tick: None,
            jump_pending: false,
            jump_buffer: 0.0,
            clamp_landed: false,
            landing_remaining: 0.0,
        }
    }
}

/// Per-tick locomotion input supplied by the caller.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MoveStepInput {
    pub wish_dir_xz: [f32; 2],
    pub yard_step: bool,
    pub sprint_pressed: bool,
    pub can_sprint: bool,
    pub carry_mul: f32,
    pub mounted: bool,
}

impl Default for MoveStepInput {
    fn default() -> Self {
        Self {
            wish_dir_xz: [0.0, 0.0],
            yard_step: true,
            sprint_pressed: false,
            can_sprint: true,
            carry_mul: 1.0,
            mounted: false,
        }
    }
}

/// Intermediate values produced by `step_move_integrate` and consumed by
/// `step_move_ground_and_bounds` after realm collision push-outs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MoveStepOut {
    pub pre_y: f32,
    pub seated: bool,
    pub wish_vel: [f32; 2],
}

/// Phase 1 of player movement: recovery countdown, horizontal approach,
/// gravity, jump latch/buffer, takeoff snap, and Euler position integration.
pub fn step_move_integrate(
    state: &mut MoveBodyState,
    input: &MoveStepInput,
    dt: f32,
) -> MoveStepOut {
    let seated = state.curr_tick == Some(state.position);
    state.prev_tick = Some(state.position);

    let recovering = state.landing_remaining > 0.0;
    let mut next_remaining = (state.landing_remaining - dt).max(0.0);
    if next_remaining < dt * 1.0e-3 {
        next_remaining = 0.0;
    }
    state.landing_remaining = next_remaining;

    let speed = move_speed(
        input.sprint_pressed,
        input.can_sprint,
        input.carry_mul,
        input.mounted,
    );
    let carried = [state.velocity[0], state.velocity[2]];
    let mut wish_vel = [0.0, 0.0];
    let began_grounded = state.grounded;

    if input.yard_step {
        wish_vel = [input.wish_dir_xz[0] * speed, input.wish_dir_xz[1] * speed];
        if began_grounded {
            let horiz = approach_horizontal(carried, wish_vel, MOVE_ACCEL, MOVE_DECEL, dt);
            state.velocity[0] = horiz[0];
            state.velocity[2] = horiz[1];
        }
    } else {
        state.velocity[0] = 0.0;
        state.velocity[2] = 0.0;
    }

    state.velocity[1] -= GRAVITY * dt;

    let clamp_landed = core::mem::take(&mut state.clamp_landed);
    let buffered = input.yard_step && state.jump_buffer > 0.0 && clamp_landed && seated;
    if recovering {
        state.jump_pending &= input.yard_step && seated;
        state.jump_buffer = 0.0;
    } else if state.grounded && (buffered || (input.yard_step && state.jump_pending)) {
        state.velocity[1] = JUMP_SPEED;
        state.grounded = false;
        state.jump_pending = false;
        state.jump_buffer = 0.0;
    } else if !state.grounded {
        if input.yard_step && state.jump_pending {
            state.jump_buffer = JUMP_BUFFER_SECS;
        }
        state.jump_pending = false;
        state.jump_buffer = if input.yard_step {
            state.jump_buffer - dt
        } else {
            0.0
        };
    } else {
        state.jump_buffer = 0.0;
    }

    if began_grounded && !state.grounded {
        let snap = if len_sq_2d(wish_vel) > 1e-8 {
            wish_vel
        } else {
            carried
        };
        state.velocity[0] = snap[0];
        state.velocity[2] = snap[1];
    }

    let pre_y = state.position[1];
    state.position[0] += state.velocity[0] * dt;
    state.position[1] += state.velocity[1] * dt;
    state.position[2] += state.velocity[2] * dt;

    MoveStepOut {
        pre_y,
        seated,
        wish_vel,
    }
}

/// Phase 2 of player movement: outer plate edge clamp, rim wish projection,
/// tread drop, ground clamp, landing recovery arming, and curr_tick stamp.
pub fn step_move_ground_and_bounds(
    state: &mut MoveBodyState,
    out: &MoveStepOut,
    plate_bound: f32,
    circular_plate: bool,
    ground_offset_at: impl FnOnce(f32, f32) -> f32,
    dt: f32,
) {
    let (plate, n) = clamp_plate_edge([state.position[0], state.position[2]], plate_bound, circular_plate);
    state.position[0] = plate[0];
    state.position[2] = plate[1];
    let into = state.velocity[0] * n[0] + state.velocity[2] * n[1];
    if into < 0.0 {
        state.velocity[0] -= into * n[0];
        state.velocity[2] -= into * n[1];
    }

    let mut wish_vel = out.wish_vel;
    let (_, rim) = clamp_plate_edge(
        [
            state.position[0] + wish_vel[0] * dt,
            state.position[2] + wish_vel[1] * dt,
        ],
        plate_bound,
        circular_plate,
    );
    let rim_dot = (wish_vel[0] * rim[0] + wish_vel[1] * rim[1]).min(0.0);
    wish_vel[0] -= rim_dot * rim[0];
    wish_vel[1] -= rim_dot * rim[1];

    let ground = ground_offset_at(state.position[0], state.position[2]);
    let hip = STAND_HEIGHT + ground;
    let tread_drop = ground < -1e-4;
    if tread_drop
        && state.grounded
        && state.position[1] > hip + 1e-4
        && state.position[1] <= STAND_HEIGHT
    {
        let still = len_sq_2d(wish_vel) < 1e-8
            && len_sq_2d([state.velocity[0], state.velocity[2]]) < 1e-8
            && state.velocity[1] <= 1e-4;
        if still {
            state.position[1] = hip;
            state.velocity[1] = 0.0;
            state.clamp_landed = true;
        } else {
            state.grounded = false;
        }
    }

    if state.position[1] <= hip {
        let landed_from_air = !state.grounded && out.seated;
        state.position[1] = hip;
        state.velocity[1] = 0.0;
        state.grounded = true;
        if landed_from_air {
            state.jump_pending = false;
            state.jump_buffer = 0.0;
            state.clamp_landed = false;
            state.landing_remaining = LANDING_RECOVERY_SECS;
            if len_sq_2d(wish_vel) > 1e-8 {
                state.velocity[0] = wish_vel[0];
                state.velocity[2] = wish_vel[1];
            }
        } else {
            state.clamp_landed = true;
        }
    }

    state.curr_tick = Some(state.position);
}

// --- Combat XP & Hit Book (exact BASE logic from client/src/hit_xp.rs) ---

pub const fn foe_worth(shown_max: u32) -> u32 {
    shown_max * WORTH_NUM / WORTH_DEN
}

pub const fn foe_cap(worth: u32) -> u32 {
    worth * CAP_NUM / CAP_DEN
}

pub const fn kill_bonus_xp(worth: u32) -> u32 {
    worth / KILL_XP_DEN
}

/// What was hit. Only a hostile monster pays XP; hits on players pay 0 (t3236u / PK-RULES-1).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum FoeKind {
    Hostile,
    NonHostile,
    Training,
    Player,
}

/// One landed hit evaluated by `HitXpBook`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FoeHit {
    pub kind: FoeKind,
    pub dealt: u32,
    pub max: u32,
    pub worth: u32,
    pub full_regen: bool,
    pub leashing: bool,
}

/// Running hit-XP book: per-foe-life cap and 60-second soft-cap window.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HitXpBook {
    #[serde(default)]
    pub foe_paid: u32,
    #[serde(default)]
    pub window: Vec<(f64, u32)>,
}

/// Raw share of the foe's worth for `dealt` out of `max`, rounded up, clamped to worth.
pub const fn base_hit_xp(dealt: u32, max: u32, worth: u32) -> u32 {
    if max == 0 || dealt == 0 {
        return 0;
    }
    let d = if dealt < max { dealt } else { max } as u64;
    let n = (d * worth as u64).div_ceil(max as u64);
    n as u32
}

impl HitXpBook {
    pub fn new_foe(&mut self) {
        self.foe_paid = 0;
    }

    pub fn last_minute(&self, now: f64) -> u32 {
        self.window
            .iter()
            .filter(|&&(t, _)| now - t < MINUTE_SECS)
            .map(|&(_, x)| x)
            .sum()
    }

    pub fn pay(&mut self, hit: FoeHit, now: f64) -> u32 {
        let mut paid = self.foe_paid;
        let pay = self.pay_on(&mut paid, hit, now);
        self.foe_paid = paid;
        pay
    }

    pub fn pay_on(&mut self, foe_paid: &mut u32, hit: FoeHit, now: f64) -> u32 {
        if hit.kind != FoeKind::Hostile || hit.full_regen || hit.leashing {
            return 0;
        }
        let base = base_hit_xp(hit.dealt, hit.max, hit.worth)
            .min(foe_cap(hit.worth).saturating_sub(*foe_paid));
        self.window.retain(|&(t, _)| now - t < MINUTE_SECS);
        let recent = self.last_minute(now);
        let under = MINUTE_SOFT_CAP.saturating_sub(recent);
        let pay = if base <= under {
            base
        } else {
            under + (base - under) * PAST_SOFT_CAP_PCT / 100
        };
        if pay > 0 {
            *foe_paid += pay;
            self.window.push((now, pay));
        }
        pay
    }
}

// --- Core Combat Steps (exact BASE logic from client/src/combat_core.rs & class_kits.rs) ---

/// 30% damage reduction while Plate is active.
pub const fn plate_hit(hit: u32) -> u32 {
    (hit * 70 + 50) / 100
}

/// Checks if a target at `home_xz` is within `reach` of `player_xz` while alive.
pub fn in_reach_2d(
    fight_present: bool,
    predator_taken: u32,
    health: u32,
    reach: f32,
    player_xz: [f32; 2],
    home_xz: [f32; 2],
) -> bool {
    let dx = player_xz[0] - home_xz[0];
    let dz = player_xz[1] - home_xz[1];
    let d = (dx * dx + dz * dz).sqrt();
    fight_present && predator_taken < health && d <= reach
}

/// Checks if `target_xz` sits inside +/-60 degrees of `body_fwd` (cos 60 = 0.5).
pub fn facing_ok_2d(body_fwd: Option<[f32; 3]>, player_pos: [f32; 3], target_xz: [f32; 2]) -> bool {
    let to = [target_xz[0] - player_pos[0], target_xz[1] - player_pos[2]];
    match body_fwd {
        None => true,
        Some(f) => {
            let to_len = len_2d(to);
            if to_len <= 0.1 {
                return true;
            }
            let fnz = normalize_or_zero_2d([f[0], f[2]]);
            let tnz = [to[0] / to_len, to[1] / to_len];
            fnz[0] * tnz[0] + fnz[1] * tnz[1] >= 0.5
        }
    }
}

/// Remaining seconds on a timestamp-based cooldown (0.0 when ready).
pub fn cooldown_remaining(now: f64, ready_at: f64) -> f64 {
    (ready_at - now).max(0.0)
}

/// True when `now` has reached or passed `ready_at`.
pub fn cooldown_ready(now: f64, ready_at: f64) -> bool {
    now >= ready_at
}

/// Arms Plate during an active tell if not already armed and not currently active.
pub fn try_arm_plate(
    plate_secs: &mut f32,
    plate_armed: &mut bool,
    tell_active: bool,
    shell: bool,
) -> bool {
    let arm = shell && tell_active && !*plate_armed && *plate_secs <= 0.0;
    if arm {
        *plate_secs = PLATE_SECS;
        *plate_armed = true;
    }
    arm
}

/// Raises Wall during a droid shot tell if not already armed and not standing.
pub fn try_raise_wall(
    wall_secs: &mut f32,
    wall_armed: &mut bool,
    wall_at: &mut [f32; 2],
    droid_tell: bool,
    at: [f32; 2],
) -> bool {
    let arm = droid_tell && !*wall_armed && *wall_secs <= 0.0;
    if arm {
        *wall_secs = WALL_SECS;
        *wall_armed = true;
        *wall_at = at;
    }
    arm
}

/// Input to one atomic player strike attempt.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StrikeInput {
    pub reach: bool,
    pub target_kind: FoeKind,
    pub strike_bonus: u32,
    pub pool_div: u32,
    pub cooldown_remaining: f32,
    pub day_hits_used: u32,
    pub day_hits_cap: u32,
    pub now: f64,
}

/// Outcome of `step_strike`. Refusals are atomic (state unchanged).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StrikeOutcome {
    pub hit: bool,
    pub refused_cooldown: bool,
    pub damage_dealt: u32,
    pub predator_taken_after: u32,
    pub killed: bool,
    pub hit_xp_base: u32,
    pub paid_hit: bool,
    pub kill_bonus_base: u32,
}

/// Pure, atomic strike step: validates cooldown, reach, and living target,
/// applies swing damage, computes hit XP (0 on FoeKind::Player), and computes
/// the BASE kill-XP bonus when a paid blow downs a hostile foe.
pub fn step_strike(
    predator_taken: &mut u32,
    hit_xp: &mut HitXpBook,
    input: &StrikeInput,
) -> StrikeOutcome {
    if input.cooldown_remaining > 0.0 {
        return StrikeOutcome {
            hit: false,
            refused_cooldown: true,
            damage_dealt: 0,
            predator_taken_after: *predator_taken,
            killed: false,
            hit_xp_base: 0,
            paid_hit: false,
            kill_bonus_base: 0,
        };
    }
    if !input.reach || *predator_taken >= COMBAT_HEALTH {
        return StrikeOutcome {
            hit: false,
            refused_cooldown: false,
            damage_dealt: 0,
            predator_taken_after: *predator_taken,
            killed: false,
            hit_xp_base: 0,
            paid_hit: false,
            kill_bonus_base: 0,
        };
    }

    let before = *predator_taken;
    if before == 0 {
        hit_xp.new_foe();
    }
    let div = input.pool_div.max(1);
    let swing = (BASIC_STRIKE_HIT + input.strike_bonus) * div;
    *predator_taken = predator_taken.saturating_add(swing).min(COMBAT_HEALTH);
    let killed = *predator_taken >= COMBAT_HEALTH;

    let (hit_xp_base, paid_hit, kill_bonus_base) = if input.day_hits_used < input.day_hits_cap {
        let worth = foe_worth(COMBAT_HEALTH / div);
        let hit = FoeHit {
            kind: input.target_kind,
            dealt: swing,
            max: COMBAT_HEALTH,
            worth,
            full_regen: false,
            leashing: false,
        };
        let base = hit_xp.pay(hit, input.now);
        if base == 0 {
            (0, false, 0)
        } else {
            let bonus = if killed { kill_bonus_xp(worth) } else { 0 };
            (base, true, bonus)
        }
    } else {
        (0, false, 0)
    };

    StrikeOutcome {
        hit: true,
        refused_cooldown: false,
        damage_dealt: swing,
        predator_taken_after: *predator_taken,
        killed,
        hit_xp_base,
        paid_hit,
        kill_bonus_base,
    }
}

/// Pure predator lunge tick: advances timer in reach, applies due grounded hits
/// (with Plate reduction when `plate` is true), and returns true on player death.
#[allow(clippy::too_many_arguments)]
pub fn step_predator_tick(
    player_taken: &mut u32,
    lunge_timer: &mut f32,
    plate_armed: &mut bool,
    dt: f32,
    reach: bool,
    grounded: bool,
    scaled_lunge_hit: u32,
    plate: bool,
) -> bool {
    *lunge_timer = if reach {
        *lunge_timer + dt.max(0.0)
    } else {
        0.0
    };
    *plate_armed &= reach && *lunge_timer < PREDATOR_LUNGE_SECS;
    while *lunge_timer >= PREDATOR_LUNGE_SECS {
        *lunge_timer -= PREDATOR_LUNGE_SECS;
        if grounded {
            let dmg = if plate {
                plate_hit(scaled_lunge_hit)
            } else {
                scaled_lunge_hit
            };
            *player_taken = player_taken.saturating_add(dmg).min(COMBAT_HEALTH);
        }
    }
    *player_taken >= COMBAT_HEALTH
}

/// Pure predator down-timer step: returns `(next_elapsed, respawn_fired)`.
pub fn step_respawn(elapsed: f32, dt: f32, down: bool) -> (f32, bool) {
    if !down {
        return (0.0, false);
    }
    if dt <= 0.0 {
        return (elapsed, false);
    }
    let next = elapsed + dt;
    if next >= PREDATOR_RESPAWN_SECS {
        (0.0, true)
    } else {
        (next, false)
    }
}

/// Resets player combat timers and damage on defeat.
pub fn step_reseat_combat(
    player_taken: &mut u32,
    lunge_timer: &mut f32,
    plate_secs: &mut f32,
    plate_armed: &mut bool,
    wall_secs: &mut f32,
    wall_armed: &mut bool,
) {
    *player_taken = 0;
    *lunge_timer = 0.0;
    *plate_secs = 0.0;
    *plate_armed = false;
    *wall_secs = 0.0;
    *wall_armed = false;
}

// --- 20 Hz Fixed-Tick Seam (SIM-TICK-1; tested only, not wired to offline frames) ---

/// Serializable combat state for the 20 Hz shared simulation seam.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SimCombatState {
    #[serde(default)]
    pub player_taken: u32,
    #[serde(default)]
    pub predator_taken: u32,
    #[serde(default)]
    pub lunge_timer: f32,
    #[serde(default)]
    pub plate_secs: f32,
    #[serde(default)]
    pub plate_armed: bool,
    #[serde(default)]
    pub wall_secs: f32,
    #[serde(default)]
    pub wall_armed: bool,
    #[serde(default)]
    pub down_secs: f32,
    #[serde(default)]
    pub attack_cooldown: f32,
    #[serde(default)]
    pub day_hits_used: u32,
    #[serde(default)]
    pub combat_xp: u32,
    #[serde(default)]
    pub hit_xp: HitXpBook,
}

/// Combined movement + combat state stepped by `step_sim_20hz`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SimWorldState {
    #[serde(default)]
    pub body: MoveBodyState,
    #[serde(default)]
    pub combat: SimCombatState,
}

/// Inputs for one 20 Hz fixed-tick simulation frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SimTickInput {
    pub move_input: MoveStepInput,
    pub plate_bound: f32,
    pub circular_plate: bool,
    pub ground_offset: f32,
    pub strike_pressed: bool,
    pub strike_cooldown_secs: f32,
    pub target_kind: FoeKind,
    pub strike_bonus: u32,
    pub pool_div: u32,
    pub foe_home_xz: [f32; 2],
    pub fight_present: bool,
    pub reach_m: f32,
    pub scaled_lunge_hit: u32,
    pub day_hits_cap: u32,
    pub respawn_xz: [f32; 2],
}

/// Steps `SimWorldState` on the SIM-TICK-1 20 Hz clock (50,000 us ticks, 5-tick / 250 ms clamp).
/// Pure and deterministic; uses no randomness and drives no offline client frame.
pub fn step_sim_20hz(
    clock: &mut SimClock,
    world: &mut SimWorldState,
    input: &SimTickInput,
    frame_dt_micros: u64,
) -> u32 {
    let ticks = clock.step_micros(frame_dt_micros);
    let dt = clock.fixed_dt_secs();
    for _ in 0..ticks {
        let out = step_move_integrate(&mut world.body, &input.move_input, dt);
        step_move_ground_and_bounds(
            &mut world.body,
            &out,
            input.plate_bound,
            input.circular_plate,
            |_, _| input.ground_offset,
            dt,
        );

        world.combat.attack_cooldown = (world.combat.attack_cooldown - dt).max(0.0);
        world.combat.plate_secs = (world.combat.plate_secs - dt).max(0.0);

        let reach = in_reach_2d(
            input.fight_present,
            world.combat.predator_taken,
            COMBAT_HEALTH,
            input.reach_m,
            [world.body.position[0], world.body.position[2]],
            input.foe_home_xz,
        );

        if input.strike_pressed {
            let strike_out = step_strike(
                &mut world.combat.predator_taken,
                &mut world.combat.hit_xp,
                &StrikeInput {
                    reach,
                    target_kind: input.target_kind,
                    strike_bonus: input.strike_bonus,
                    pool_div: input.pool_div,
                    cooldown_remaining: world.combat.attack_cooldown,
                    day_hits_used: world.combat.day_hits_used,
                    day_hits_cap: input.day_hits_cap,
                    now: clock.elapsed_secs_f64(),
                },
            );
            if strike_out.hit {
                world.combat.attack_cooldown = input.strike_cooldown_secs.max(0.0);
                if strike_out.paid_hit {
                    world.combat.day_hits_used = world.combat.day_hits_used.saturating_add(1);
                    world.combat.combat_xp = world
                        .combat
                        .combat_xp
                        .saturating_add(strike_out.hit_xp_base)
                        .saturating_add(strike_out.kill_bonus_base);
                }
            }
        }

        let plate_up = world.combat.plate_secs > 0.0;
        let defeated = step_predator_tick(
            &mut world.combat.player_taken,
            &mut world.combat.lunge_timer,
            &mut world.combat.plate_armed,
            dt,
            reach,
            world.body.grounded,
            input.scaled_lunge_hit,
            plate_up,
        );
        if defeated {
            step_reseat_combat(
                &mut world.combat.player_taken,
                &mut world.combat.lunge_timer,
                &mut world.combat.plate_secs,
                &mut world.combat.plate_armed,
                &mut world.combat.wall_secs,
                &mut world.combat.wall_armed,
            );
            world.body.position = [input.respawn_xz[0], STAND_HEIGHT, input.respawn_xz[1]];
            world.body.velocity = [0.0, 0.0, 0.0];
            world.body.grounded = true;
            world.body.curr_tick = Some(world.body.position);
        }

        let down = world.combat.predator_taken >= COMBAT_HEALTH;
        let (next_down, respawned) = step_respawn(world.combat.down_secs, dt, down);
        world.combat.down_secs = next_down;
        if respawned {
            world.combat.predator_taken = 0;
        }
    }
    ticks
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim_tick::{DEFAULT_WORLD_SEED, SIM_FIXED_DT_MICROS, SIM_MAX_TICKS_PER_STEP};

    fn sample_input(wish_z: f32, sprint: bool, strike: bool) -> SimTickInput {
        SimTickInput {
            move_input: MoveStepInput {
                wish_dir_xz: [0.0, wish_z],
                yard_step: true,
                sprint_pressed: sprint,
                can_sprint: true,
                carry_mul: 1.0,
                mounted: false,
            },
            plate_bound: 27.6,
            circular_plate: false,
            ground_offset: 0.0,
            strike_pressed: strike,
            strike_cooldown_secs: 0.5,
            target_kind: FoeKind::Hostile,
            strike_bonus: 0,
            pool_div: 2,
            foe_home_xz: [0.0, -2.0],
            fight_present: true,
            reach_m: 3.5,
            scaled_lunge_hit: 15,
            day_hits_cap: 38,
            respawn_xz: [0.0, 0.0],
        }
    }

    #[test]
    fn sim_shared_1_20hz_step_is_deterministic_with_same_seed_and_inputs() {
        let run = |seed: u64| -> (u64, SimWorldState) {
            let mut clock = SimClock::default();
            let mut world = SimWorldState::default();
            let frames: [(u64, SimTickInput); 6] = [
                (50_000, sample_input(-1.0, false, false)),
                (100_000, sample_input(-1.0, true, true)),
                (50_000, sample_input(0.0, false, true)),
                (250_000, sample_input(0.0, false, false)),
                (500_000, sample_input(0.0, false, true)),
                (50_000, sample_input(1.0, false, false)),
            ];
            for (dt_us, input) in frames {
                step_sim_20hz(&mut clock, &mut world, &input, dt_us);
            }
            (seed ^ clock.tick(), world)
        };

        let (tag_a, state_a) = run(DEFAULT_WORLD_SEED);
        let (tag_b, state_b) = run(DEFAULT_WORLD_SEED);
        assert_eq!(tag_a, tag_b);
        assert_eq!(state_a, state_b);
        assert_eq!(tag_a ^ DEFAULT_WORLD_SEED, 15);
        assert_eq!(state_a.combat.predator_taken, 32);
        assert_eq!(state_a.combat.combat_xp, 20);
        assert!((state_a.body.position[2] - (-0.44)).abs() < 1e-3, "pinned 20 Hz z: {}", state_a.body.position[2]);
    }

    #[test]
    fn sim_shared_1_20hz_clamp_caps_spike_at_5_ticks_250ms() {
        let input = sample_input(-1.0, true, false);

        let mut clock_spike = SimClock::default();
        let mut world_spike = SimWorldState::default();
        let stepped = step_sim_20hz(&mut clock_spike, &mut world_spike, &input, 1_000_000);
        assert_eq!(stepped, SIM_MAX_TICKS_PER_STEP);
        assert_eq!(clock_spike.tick(), 5);

        let mut clock_five = SimClock::default();
        let mut world_five = SimWorldState::default();
        for _ in 0..5 {
            let t = step_sim_20hz(&mut clock_five, &mut world_five, &input, SIM_FIXED_DT_MICROS);
            assert_eq!(t, 1);
        }

        assert_eq!(world_spike, world_five);
        assert_eq!(world_spike.body.position[2], world_five.body.position[2]);
        assert!(
            (world_spike.body.position[2] - (-0.96)).abs() < 1e-4,
            "pinned 5-tick 20 Hz sprint z: {}",
            world_spike.body.position[2]
        );
    }

    #[test]
    fn sim_shared_1_strike_refusals_are_atomic_and_player_target_pays_zero_xp() {
        let mut taken = 16u32;
        let mut book = HitXpBook::default();
        let before_book = book.clone();

        // On-cooldown refusal is atomic.
        let cd = step_strike(
            &mut taken,
            &mut book,
            &StrikeInput {
                reach: true,
                target_kind: FoeKind::Hostile,
                strike_bonus: 0,
                pool_div: 2,
                cooldown_remaining: 0.25,
                day_hits_used: 0,
                day_hits_cap: 38,
                now: 1.0,
            },
        );
        assert!(!cd.hit && cd.refused_cooldown);
        assert_eq!(taken, 16);
        assert_eq!(book, before_book);

        // Out-of-range refusal is atomic.
        let oor = step_strike(
            &mut taken,
            &mut book,
            &StrikeInput {
                reach: false,
                target_kind: FoeKind::Hostile,
                strike_bonus: 0,
                pool_div: 2,
                cooldown_remaining: 0.0,
                day_hits_used: 0,
                day_hits_cap: 38,
                now: 1.0,
            },
        );
        assert!(!oor.hit && !oor.refused_cooldown);
        assert_eq!(taken, 16);
        assert_eq!(book, before_book);

        // Hit on a player deals damage but pays 0 hit XP and 0 kill bonus (t3236u).
        let mut pvp_taken = 192u32;
        let mut pvp_book = HitXpBook::default();
        let pvp = step_strike(
            &mut pvp_taken,
            &mut pvp_book,
            &StrikeInput {
                reach: true,
                target_kind: FoeKind::Player,
                strike_bonus: 0,
                pool_div: 1,
                cooldown_remaining: 0.0,
                day_hits_used: 0,
                day_hits_cap: 38,
                now: 2.0,
            },
        );
        assert!(pvp.hit && pvp.killed);
        assert_eq!(pvp.damage_dealt, 8);
        assert_eq!(pvp_taken, 200);
        assert_eq!(pvp.hit_xp_base, 0);
        assert!(!pvp.paid_hit);
        assert_eq!(pvp.kill_bonus_base, 0);
        assert_eq!(pvp_book.foe_paid, 0);
        assert!(pvp_book.window.is_empty());
    }
}
