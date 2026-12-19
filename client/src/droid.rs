//! ENEMY-DROID-1 — one hostile droid at Threshold (COMBAT_AND_PVP.md:487): a 0.5 s telegraphed shot for 25.
//! Client-local, never saved. Struck by the existing fire path via `CombatState::strikes`; pays 0 XP.

use {bevy::prelude::*, shared::hex_travel::PlaceId};
use crate::combat_core::{combat_fire, predator_present, respawn_step, rise_tell_transform, set_pulse, CombatState, HEALTH, HIT, REACH};
use crate::combat_core::{flash_strength, hit_pulse_scale, FLASH_COLOR};
use crate::combat_core::{LUNGE_TELL_DOTS, LUNGE_TELL_DOT_HEIGHT, LUNGE_TELL_DOT_RADIUS, LUNGE_TELL_LIFT};
use crate::combat_core::{PREDATOR_HOME, PREDATOR_RESPAWN_SECS, PREDATOR_TELL_SECS, RISE_TELL_HEIGHT, RISE_TELL_RADIUS};
use crate::{first_harvest_epiphany::FirstHarvestEpiphany, hex_travel::HexTravelState};
use crate::{human_presence::SoftPresence, title_screen::LaunchDoor};
use crate::combat_core::{ground_shot_connects, hurt_edge, hurt_pulse, play_defeat, play_hit, play_hurt, play_tell, tell_arm};
use crate::difficulty::{cue_line, enemy_hit, hides_cues, AreaDifficulty, DifficultyTier};

/// North of the Threshold shelf (0,6): clear of the node, lamp, pond, Wards, both enemies and the wake point.
pub const DROID_HOME: [f32; 2] = [0.0, 13.0];
pub const DROID_REACH: f32 = REACH; // R1
/// Shot cycle: 2.0 s quiet, then a 0.5 s tell, then the shot. Playtest-tunable. Sherif may veto.
pub const DROID_SHOT_SECS: f32 = 2.5;
/// COMBAT_AND_PVP.md:487 "Shot, 0.5 s"; meets the 0.35 s telegraph rule (:433).
pub const DROID_SHOT_TELL_SECS: f32 = 0.5;
pub const DROID_HIT: u32 = 25;
pub const DROID_NAME: &str = "Threshold Sentry";
const DROID_CUE_SECS: f64 = 4.2; // same hold as the private `CUE_SECS` at combat_core.rs:66
pub const DROID_TELL_TEXT: &str = "Look out, the droid is about to fire";
/// HIT-FLASH-DROID-1 — the sentry's spawn grey. A flash restores to this exactly.
const DROID_COLOR: Color = Color::srgb(0.42, 0.46, 0.52);

/// The droid's pool and clocks. Client-local, never saved.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct DroidState {
    pub taken: u32,
    pub shot_timer: f32,
    pub down_secs: f32,
}

#[derive(Component)]
pub struct Droid;

#[derive(Component)] // one ground dot of the droid's shot telegraph
pub struct DroidTell;
#[derive(Component)] // BULWARK-WALL-MARK-1: one ground dot of the standing Wall's shelter ring
pub struct WallMark;
#[derive(Component)] // RESPAWN-TELL-DROID-1 — the ground pillar for the last tell of the down clock
pub(crate) struct DroidRiseTell;
#[derive(Component)] // CLEARED-STATE-DROID-1 — steady disc at `DROID_HOME` while the sentry is down, until the rise tell
pub(crate) struct DroidClearedTell;

/// The one reach formula for shot, tell and strike: Heartwood and xz ≤ `DROID_REACH` of `DROID_HOME`, inclusive.
/// HEALTH-GATE-DROID-REACH-1 — and the droid alive, as the predator's `in_reach` needs health left (combat_core.rs:311-313).
pub fn droid_in_reach(place: PlaceId, state: &DroidState, x: f32, z: f32) -> bool {
    predator_present(place) && droid_alive(state) && Vec2::new(x, z).distance(Vec2::from_array(DROID_HOME)) <= DROID_REACH
}

pub fn droid_alive(state: &DroidState) -> bool { state.taken < HEALTH }

/// SENTRY-FIGHT-1 — a foe is in strike reach: the Prowler's (combat_core::in_reach) or the living Sentry's. The care prompt reads this, so it
/// steps aside for the Sentry as TEND-FEEL-2 made it step aside for the Prowler. Strike gating is unchanged (prompts_block reads both already).
pub fn any_foe_in_reach(place: PlaceId, combat: &CombatState, droid: Option<&DroidState>, x: f32, z: f32) -> bool {
    crate::combat_core::in_reach(place, combat, x, z) || droid.is_some_and(|d| droid_in_reach(place, d, x, z))
}

/// SENTRY-VISIBLE-1 — the body shows while it stands, here, and the strike gates pass with the tend-prompt term clear. The prompt term still gates the strike and the shot (`gate`), through `prompts_block`, which counts the sentry's reach.
pub fn sentry_shown(here: bool, terms: Option<(bool, bool, bool, bool)>, state: &DroidState) -> bool {
    here && droid_alive(state) && terms.is_none_or(|t| crate::combat_core::strike_gates(t.0, t.1, t.2, false))
}

/// The tell is up for the last `DROID_SHOT_TELL_SECS` of each cycle, only while armed.
pub fn shot_tell_visible(shot_timer: f32, armed: bool) -> bool {
    armed && shot_timer >= DROID_SHOT_SECS - DROID_SHOT_TELL_SECS
}

/// Armed: gate on, player in reach, droid alive, player not yet defeated.
pub fn shot_armed(state: &DroidState, player_taken: u32, gate: bool, reach: bool) -> bool {
    gate && reach && droid_alive(state) && player_taken < HEALTH
}

/// One frame of the shot clock. Returns whether armed after the step (for the tell).
/// Not armed resets the timer to 0. Defeat is left to `predator_lunge`.
/// The arm, reset, and subtract advance either way; damage is the due wrap only while grounded.
pub fn shot_step(state: &mut DroidState, player_taken: &mut u32, dt: f32, gate: bool, reach: bool, grounded: bool, tier: DifficultyTier) -> bool {
    plated_shot_step(state, player_taken, dt, (gate, reach, grounded), tier, false)
}
/// BULWARK-PLATE-DROID-1 — `shot_step` with Plate: a due shot lands `plate_hit` while `plate` (COMBAT_AND_PVP.md:456), as `predator_tick_plated` does.
pub fn plated_shot_step(state: &mut DroidState, player_taken: &mut u32, dt: f32, (gate, reach, grounded): (bool, bool, bool), tier: DifficultyTier, plate: bool) -> bool {
    let true = shot_armed(state, *player_taken, gate, reach) else { state.shot_timer = 0.0; return false };
    state.shot_timer += dt.max(0.0);
    if state.shot_timer >= DROID_SHOT_SECS {
        state.shot_timer -= DROID_SHOT_SECS;
        if ground_shot_connects(grounded) {
            let hit = enemy_hit(tier, DROID_HIT);
            *player_taken = player_taken.saturating_add(if plate { crate::combat_core::plate_hit(hit) } else { hit }).min(HEALTH);
        }
    }
    shot_armed(state, *player_taken, gate, reach)
}
/// BULWARK-WALL-1 — `shot_step`, except a due shot is blocked while a Wall shelters the player (COMBAT_AND_PVP.md:456).
/// A shot wrap (or reset) re-allows the next Wall; the Wall decays here; the droid's tell is published for `wall_raise`.
pub fn walled_shot_step(state: &mut DroidState, combat: &mut CombatState, at: Option<Vec3>, dt: f32, (gate, reach, grounded): (bool, bool, bool), tier: DifficultyTier) -> bool {
    let (t0, walled, mut taken) = (state.shot_timer, crate::combat_core::wall_blocks(combat, at), combat.player_taken);
    let armed = plated_shot_step(state, &mut taken, dt, (gate, reach, grounded), tier, combat.plate_secs > 0.0); // BULWARK-PLATE-DROID-1
    let armed = if walled { shot_armed(state, combat.player_taken, gate, reach) } else { combat.player_taken = taken; armed };
    if state.shot_timer < t0 { combat.wall_armed = false; }
    combat.wall_secs = (combat.wall_secs - dt.max(0.0)).max(0.0);
    combat.droid_tell = shot_tell_visible(state.shot_timer, armed);
    armed
}

/// One frame of the strike rise. The baseline always refreshes; a line comes back only on a
/// rise with the gate on and the player in reach. Never touches `SkillXp` or `predator_taken`.
pub fn strike_step(state: &mut DroidState, last: &mut u32, strikes: u32, gate: bool, reach: bool) -> Option<String> {
    geared_strike_step(state, last, strikes, (gate, reach), 0)
}
/// GEAR-STRIKE-DROID-1 — `strike_step` plus the equipped find's added strike (`equipped_strike_bonus`), as `land_hit_paid` adds it on the predator.
pub fn geared_strike_step(state: &mut DroidState, last: &mut u32, strikes: u32, (gate, reach): (bool, bool), bonus: u32) -> Option<String> {
    let rise = std::mem::replace(last, strikes) != strikes;
    let true = (rise && gate && reach) else { return None };
    let true = droid_alive(state) else { return Some(format!("Missed {DROID_NAME}")) };
    state.taken = state.taken.saturating_add(HIT + bonus).min(HEALTH);
    let left = HEALTH - state.taken;
    Some(if left > 0 { format!("{DROID_NAME} {left} / {HEALTH}") } else { format!("{DROID_NAME} is down") })
}
/// STRIKE-FACE-DROID-1 — the body yaw that faces `target` from `from`, the turn `combat_fire` makes toward the predator (combat_core.rs:655-658). None within 1 cm.
pub fn face_yaw(from: Vec3, target: [f32; 2]) -> Option<Quat> {
    let to = Vec2::new(target[0] - from.x, target[1] - from.z);
    (to.length_squared() > 1e-4).then(|| Quat::from_rotation_y(to.x.atan2(to.y)))
}

/// One frame of the down clock via `respawn_step`; a respawn restores the full pool.
pub fn down_step(state: &mut DroidState, dt: f32) {
    let (secs, fire) = respawn_step(state.down_secs, dt, !droid_alive(state));
    state.down_secs = secs;
    if fire { (state.taken, state.shot_timer) = (0, 0.0) }
}

/// RESPAWN-TELL-DROID-1 — rise fraction while the tell shows: Heartwood (`predator_present`), sentry down, last `PREDATOR_TELL_SECS`.
pub fn droid_rise_tell(place: PlaceId, taken: u32, down_secs: f32) -> Option<f32> {
    let onset = PREDATOR_RESPAWN_SECS - PREDATOR_TELL_SECS;
    (predator_present(place) && taken >= HEALTH && down_secs >= onset)
        .then(|| ((down_secs - onset) / PREDATOR_TELL_SECS).clamp(0.0, 1.0))
}
/// CLEARED-STATE-DROID-1 — Heartwood reads cleared while the sentry is down, until the rise tell takes over.
pub fn droid_cleared(place: PlaceId, taken: u32, down_secs: f32) -> bool {
    predator_present(place) && taken >= HEALTH && down_secs < PREDATOR_RESPAWN_SECS - PREDATOR_TELL_SECS
}
/// `rise_tell_transform` shifted from `PREDATOR_HOME` to `DROID_HOME`: same height, base on the ground.
fn droid_rise_tell_transform(rise: f32) -> Transform {
    let mut at = rise_tell_transform(rise);
    let ([dx, dz], [px, pz]) = (DROID_HOME, PREDATOR_HOME);
    at.translation += Vec3::new(dx - px, 0.0, dz - pz);
    at
}

/// Dot i sits at angle TAU*i/N, radius `DROID_REACH`, around `home`, at the ground lift.
pub fn droid_tell_ring(home: [f32; 2]) -> [Vec3; LUNGE_TELL_DOTS] {
    std::array::from_fn(|i| {
        let a = std::f32::consts::TAU * i as f32 / LUNGE_TELL_DOTS as f32;
        Vec3::new(home[0] + DROID_REACH * a.cos(), LUNGE_TELL_LIFT, home[1] + DROID_REACH * a.sin())
    })
}
/// BULWARK-WALL-MARK-1 — `droid_tell_ring`'s layout at radius `WALL_M / 2` around where the Wall stands.
pub fn wall_mark_ring(at: [f32; 2]) -> [Vec3; LUNGE_TELL_DOTS] {
    std::array::from_fn(|i| {
        let a = std::f32::consts::TAU * i as f32 / LUNGE_TELL_DOTS as f32;
        let r = crate::combat_core::WALL_M / 2.0;
        Vec3::new(at[0] + r * a.cos(), LUNGE_TELL_LIFT, at[1] + r * a.sin())
    })
}

pub struct DroidPlugin;

impl Plugin for DroidPlugin {
    fn build(&self, app: &mut App) {
        let app = app.init_resource::<DroidState>().add_systems(Startup, spawn_droid);
        app.add_systems(Update, droid_tick.after(combat_fire));
        app.add_systems(Update, droid_flash.after(droid_tick)); // HIT-FLASH-DROID-1
        app.add_systems(Update, wall_mark.after(droid_tick)); // BULWARK-WALL-MARK-1
        app.add_systems(Update, droid_rise_tell_show.after(droid_tick)); // RESPAWN-TELL-DROID-1
        app.add_systems(Update, droid_cleared_show.after(droid_tick)); // CLEARED-STATE-DROID-1
    }
}

fn spawn_droid(mut cmd: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    cmd.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.7, 0.9, 0.7))),
        MeshMaterial3d(mats.add(DROID_COLOR)),
        Transform::from_xyz(DROID_HOME[0], 0.45, DROID_HOME[1]),
        (Visibility::Hidden, Droid, Name::new(DROID_NAME)),
    ));
    let mesh = meshes.add(Cylinder::new(LUNGE_TELL_DOT_RADIUS, LUNGE_TELL_DOT_HEIGHT));
    let mat = mats.add(StandardMaterial { base_color: crate::combat_core::LUNGE_TELL_COLOR, unlit: true, ..default() });
    for at in droid_tell_ring(DROID_HOME) {
        cmd.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()), Transform::from_translation(at)))
            .insert((Visibility::Hidden, DroidTell));
    }
    let wall = mats.add(StandardMaterial { base_color: crate::player_lineage::PLATE_TINT, unlit: true, ..default() }); // BULWARK-WALL-MARK-1: the Bulwark tint
    for at in wall_mark_ring(DROID_HOME) {
        cmd.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(wall.clone()), Transform::from_translation(at))).insert((Visibility::Hidden, WallMark));
    }
    cmd.spawn((
        Mesh3d::from(meshes.add(Cylinder::new(RISE_TELL_RADIUS, RISE_TELL_HEIGHT))),
        MeshMaterial3d(mats.add(StandardMaterial { base_color: DROID_COLOR, unlit: true, ..default() })),
        droid_rise_tell_transform(0.0),
        (Visibility::Hidden, DroidRiseTell, Name::new("VP-DroidRiseTell")), // VP- is the existing NoCollide name rule
    ));
    cmd.spawn((
        Mesh3d::from(meshes.add(Cylinder::new(RISE_TELL_RADIUS, LUNGE_TELL_DOT_HEIGHT))),
        MeshMaterial3d(mats.add(StandardMaterial { base_color: crate::climate_plane::HEARTWOOD_AMBER_LAMP, unlit: true, ..default() })),
        Transform::from_xyz(DROID_HOME[0], LUNGE_TELL_LIFT, DROID_HOME[1]),
        (Visibility::Hidden, DroidClearedTell, Name::new("VP-DroidClearedTell")), // VP- is the existing NoCollide name rule
    ));
}

fn show(on: bool) -> Visibility { if on { Visibility::Visible } else { Visibility::Hidden } }
/// BULWARK-WALL-MARK-1 — the ring shows while a Wall stands, seated where it was raised.
fn wall_mark(combat: Res<CombatState>, mut marks: Query<(&mut Transform, &mut Visibility), With<WallMark>>) {
    let up = combat.wall_secs > 0.0;
    for ((mut t, mut v), at) in marks.iter_mut().zip(wall_mark_ring(combat.wall_at)) {
        if up && t.translation != at { t.translation = at; }
        _ = v.set_if_neq(show(up));
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn droid_tick(
    time: Res<Time>,
    mut last: Local<u32>,
    (door, travel, presence): (Option<Res<LaunchDoor>>, Option<Res<HexTravelState>>, Option<Res<SoftPresence>>),
    mut combat: ResMut<CombatState>,
    mut state: ResMut<DroidState>,
    mut epi: Option<ResMut<FirstHarvestEpiphany>>,
    mut body: Query<&mut Visibility, (With<Droid>, Without<DroidTell>)>,
    mut dots: Query<&mut Visibility, (With<DroidTell>, Without<Droid>)>,
    (mut cmd, assets, diff, mut was): (Commands, Option<Res<AssetServer>>, Option<Res<AreaDifficulty>>, Local<bool>),
    mute: Option<Res<crate::local_settings::MasterMuteGain>>,
    mut settings: Option<ResMut<crate::local_settings::LocalSettingsState>>,
    (finds, crafted, loot_plus): (Option<Res<crate::loot_drops::FoundFinds>>, Option<Res<crate::forge::CraftedGear>>, Option<Res<crate::loot_plus::LootPlusState>>), // GEAR-STRIKE-DROID-1 + GEAR-FELT-1 + LOOT-PLUS-1
    mut turn: Query<&mut Transform, With<crate::human_presence::HumanPresence>>, // STRIKE-FACE-DROID-1
    (mut rumble, pads, mut pool): (Option<MessageWriter<bevy::input::gamepad::GamepadRumbleRequest>>, Query<Entity, With<Gamepad>>, Option<ResMut<crate::harvest_feel::SoftRbePool>>), // HIT-KICK-DROID-1
) {
    let place = travel.as_deref().map(|t| t.current);
    let tier = place.zip(diff.as_deref()).map_or(DifficultyTier::Sheltered, |(pl, d)| d.tier(pl));
    let here = place.is_some_and(predator_present) && door.as_deref().copied() == Some(LaunchDoor::InYard);
    let gate = here && combat.strike_terms.is_none_or(|t| crate::combat_core::strike_gates(t.0, t.1, t.2, t.3));
    let at = presence.as_deref().map(|p| p.position);
    let reach = gate && place.zip(at).is_some_and(|(pl, p)| droid_in_reach(pl, &state, p.x, p.z));
    let strike_b = state.taken;
    let line = geared_strike_step(&mut state, &mut last, combat.strikes, (gate, reach), crate::gear_power::active_strike_bonus_with_plus(finds.as_deref(), crafted.as_deref(), loot_plus.as_deref())); // GEAR-STRIKE-DROID-1 + GEAR-FELT-1 + LOOT-PLUS-1
    let down = state.taken > strike_b && !droid_alive(&state);
    if line.as_ref().is_some_and(|l| !l.starts_with("Missed")) {
        play_hit(&mut cmd, assets.as_deref(), mute.as_deref(), !down);
    }
    play_defeat(&mut cmd, assets.as_deref(), mute.as_deref(), down);
    if state.taken > strike_b { // HIT-KICK-DROID-1: a landed strike kicks and rumbles as a predator hit does (combat_core.rs:966-969); no flash
        if let Some(p) = pool.as_mut() { p.kick = p.kick.max(crate::combat_core::hit_kick(!droid_alive(&state))); }
        if let Some(r) = rumble.as_mut() { crate::harvest_feel::rumble_harvest(r, pads.iter(), false); }
    }
    if let (true, Some(q)) = (line.is_some(), at.and_then(|p| face_yaw(p, DROID_HOME))) { turn.iter_mut().for_each(|mut t| t.rotation = q); } // STRIKE-FACE-DROID-1: a strike on the droid faces it (COMBAT_AND_PVP.md:435)
    let strike_miss = line.as_ref().is_some_and(|l| l.starts_with("Missed"));
    let line = line.map(|l| cue_line(tier, l, HEALTH - state.taken, HEALTH));
    if let (Some(line), Some(epi)) = (line, epi.as_mut()) {
        set_pulse(epi, line, time.elapsed_secs_f64() + DROID_CUE_SECS);
    }
    let dt = time.delta_secs();
    down_step(&mut state, dt);
    let before = combat.player_taken;
    let grounded = presence.as_deref().is_some_and(|p| p.grounded);
    let (shot_t0, armed_b) = (state.shot_timer, shot_armed(&state, combat.player_taken, gate, reach));
    let walled = crate::combat_core::wall_blocks(&combat, at); // BULWARK-WALL-MISS-1: read before the step decays the Wall
    let armed = walled_shot_step(&mut state, &mut combat, at, dt, (gate, reach, grounded), tier); // BULWARK-WALL-1
    if hurt_edge(before, combat.player_taken) { // DROID-HURT-READOUT-1: the predator's hurt path, combat_core.rs:723-734
        combat.hurt = combat.hurt.wrapping_add(1);
        play_hurt(&mut cmd, assets.as_deref(), mute.as_deref());
        if let (Some(epi), now) = (epi.as_mut(), time.elapsed_secs_f64()) {
            if let Some(line) = hurt_pulse(tier, &epi.pulse_line, epi.pulse_until, now, combat.player_taken) { set_pulse(epi, line, now + DROID_CUE_SECS); }
        }
    }
    let alive = gate && droid_alive(&state);
    let seen = sentry_shown(here, combat.strike_terms, &state); // SENTRY-VISIBLE-1: a tend prompt no longer hides the body
    body.iter_mut().for_each(|mut v| _ = v.set_if_neq(show(seen)));
    let tell = alive && shot_tell_visible(state.shot_timer, armed);
    let tip_edge = !*was && armed && tell;
    if tell_arm(&mut was, armed, tell) {
        play_tell(&mut cmd, assets.as_deref(), mute.as_deref());
        if let (true, Some(epi)) = (hides_cues(tier), epi.as_mut()) {
            set_pulse(epi, DROID_TELL_TEXT.to_string(), time.elapsed_secs_f64() + f64::from(DROID_SHOT_TELL_SECS));
        }
    }
    if let Some(p) = at {
        crate::combat_text::hook_droid_frame(
            &mut cmd, settings.as_deref_mut(), strike_b, state.taken, strike_miss, shot_t0, before,
            combat.player_taken, dt, armed_b, grounded && !walled, tip_edge, p, // BULWARK-WALL-MISS-1: a walled shot reads as a miss
        );
    }
    let tell = tell && !hides_cues(tier); // tiers 3-4: the ring stays hidden
    dots.iter_mut().for_each(|mut v| _ = v.set_if_neq(show(tell)));
}

/// The sentry colour at flash `strength`; 0 is `DROID_COLOR` exactly. Same mix as `flash_color`.
fn droid_flash_color(strength: f32) -> Color {
    if strength <= 0.0 { DROID_COLOR } else { DROID_COLOR.mix(&FLASH_COLOR, strength.min(1.0)) }
}

/// HIT-FLASH-DROID-1 — after `droid_tick`. A rise in `taken` while the sentry is still up tints and
/// pulses for `FLASH_SECS`, then restores once. A kill never tints. Kick and rumble stay in `droid_tick`.
fn droid_flash(
    time: Res<Time>,
    (mut last, mut since): (Local<u32>, Local<Option<f64>>),
    state: Option<Res<DroidState>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
    mut body: Query<(&MeshMaterial3d<StandardMaterial>, Option<&mut Transform>), With<Droid>>,
) {
    let (Some(state), Some(mut materials)) = (state, materials) else { return };
    let (taken, now, live) = (state.taken, time.elapsed_secs_f64(), since.is_some());
    let rise = taken > std::mem::replace(&mut *last, taken);
    if rise { *since = (taken < HEALTH).then_some(now); }
    let strength = since.map_or(0.0, |at| flash_strength((now - at) as f32));
    if strength <= 0.0 {
        *since = None;
        if !live { return; }
    }
    for (handle, transform) in &mut body {
        if let Some(mut mat) = materials.get_mut(&handle.0) { mat.base_color = droid_flash_color(strength); }
        if let Some(mut transform) = transform { transform.scale = Vec3::splat(hit_pulse_scale(strength)); }
    }
}

/// RESPAWN-TELL-DROID-1 — after `droid_tick`, so the frame the sentry returns already reads hidden.
fn droid_rise_tell_show(
    travel: Option<Res<HexTravelState>>,
    state: Option<Res<DroidState>>,
    mut pillar: Query<(&mut Visibility, &mut Transform), With<DroidRiseTell>>,
) {
    let rise = match (travel, state) {
        (Some(t), Some(s)) => droid_rise_tell(t.current, s.taken, s.down_secs),
        _ => None,
    };
    for (mut vis, mut at) in &mut pillar {
        _ = vis.set_if_neq(show(rise.is_some()));
        if let Some(r) = rise {
            _ = at.set_if_neq(droid_rise_tell_transform(r));
        }
    }
}

/// CLEARED-STATE-DROID-1 — after `droid_tick`, like `droid_rise_tell_show`; toggles Visibility only.
fn droid_cleared_show(travel: Option<Res<HexTravelState>>, state: Option<Res<DroidState>>, mut disc: Query<&mut Visibility, With<DroidClearedTell>>) {
    let on = matches!((travel, state), (Some(t), Some(s)) if droid_cleared(t.current, s.taken, s.down_secs));
    disc.iter_mut().for_each(|mut vis| { _ = vis.set_if_neq(show(on)); });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat_core::{HEARTWOOD_ENTRANCE, PREDATOR_HOME, PREDATOR_RESPAWN_SECS, PREDATOR_TELL_SECS, RISE_TELL_HEIGHT};
    use crate::difficulty::tell_onset;
    use crate::grazer::{FLEE_RADIUS, GRAZER_HOME};
    use crate::{skill_xp::SkillXp, terrain::PLAY_HALF};
    use shared::heartwood_lamp::{LAMP_DISK_CENTER, LAMP_DISK_RADIUS, WATER_POND_CENTER, WATER_POND_RADIUS};
    use shared::heartwood_wards::{WARD_POST_CENTERS, WARD_USE_RADIUS};
    use shared::threshold_shelf::{THRESHOLD_NODE_CENTER, THRESHOLD_SHELF_USE_RADIUS};

    fn run_for(s: &mut DroidState, t: &mut u32, secs: f32, reach: bool) -> bool { shot_step(s, t, secs, true, reach, true, DifficultyTier::Sheltered) }

    #[test]
    fn names_interim_player_facing_strings() {
        use crate::skill_xp::{COMBAT, GATHER, SKILL_NAMES, SPRINT, TEND, WALK};
        let got = [
            SKILL_NAMES[GATHER],
            SKILL_NAMES[TEND],
            SKILL_NAMES[WALK],
            SKILL_NAMES[SPRINT],
            SKILL_NAMES[COMBAT],
            crate::combat_core::PREDATOR_NAME,
            DROID_NAME,
        ];
        assert_eq!(
            got,
            [
                "Gathering",
                "Tending",
                "Walking",
                "Sprinting",
                "Combat",
                "Heartwood Prowler",
                "Threshold Sentry",
            ]
        );
        let production = include_str!("main.rs").split("#[cfg(test)]").next().expect("main");
        assert!(production.contains("title: \"Powrush\".into()"));
    }

    #[test]
    fn tell_shows_from_three_quarters() {
        let (mut s, mut t) = (DroidState::default(), 0);
        let armed = run_for(&mut s, &mut t, DROID_SHOT_SECS - DROID_SHOT_TELL_SECS - 1e-3, true);
        assert!(armed && !shot_tell_visible(s.shot_timer, armed));
        let armed = run_for(&mut s, &mut t, 2e-3, true);
        assert!(shot_tell_visible(s.shot_timer, armed) && t == 0);
    }

    #[test]
    fn shot_lands_at_period() {
        let (mut s, mut t) = (DroidState::default(), 0);
        assert!(run_for(&mut s, &mut t, DROID_SHOT_SECS - 1e-3, true) && t == 0);
        let armed = run_for(&mut s, &mut t, 2e-3, true);
        assert_eq!(t, DROID_HIT);
        assert!(s.shot_timer < 1e-2 && !shot_tell_visible(s.shot_timer, armed));
    }

    #[test]
    fn reach_is_inclusive_at_edge() {
        let s = DroidState::default();
        let [hx, hz] = DROID_HOME;
        assert!(droid_in_reach(PlaceId::Heartwood, &s, hx + DROID_REACH, hz));
        assert!(!droid_in_reach(PlaceId::Heartwood, &s, hx + DROID_REACH + 1e-3, hz));
        let (mut st, mut t) = (DroidState::default(), 0);
        let edge = droid_in_reach(PlaceId::Heartwood, &s, hx - DROID_REACH, hz);
        run_for(&mut st, &mut t, DROID_SHOT_SECS, edge);
        let out = droid_in_reach(PlaceId::Heartwood, &s, hx - DROID_REACH - 1e-3, hz);
        run_for(&mut st, &mut t, DROID_SHOT_SECS, out);
        assert_eq!(t, DROID_HIT, "hit at the edge, none just outside");
    }

    #[test]
    fn timer_resets_on_leaving_reach() {
        let (mut s, mut t) = (DroidState::default(), 0);
        run_for(&mut s, &mut t, 1.0, true);
        run_for(&mut s, &mut t, 0.016, false);
        assert_eq!(s.shot_timer, 0.0);
        assert!(run_for(&mut s, &mut t, 1.0, true) && t == 0);
        assert!(!shot_step(&mut s, &mut t, 0.1, false, true, true, DifficultyTier::Sheltered) && s.shot_timer == 0.0, "gate off resets");
    }

    #[test]
    fn no_shot_while_down_or_defeated() {
        let (mut s, mut t) = (DroidState { taken: HEALTH, ..default() }, 0);
        assert!(!run_for(&mut s, &mut t, 5.0, true) && t == 0 && s.shot_timer == 0.0);
        let (mut s, mut t) = (DroidState::default(), HEALTH);
        assert!(!run_for(&mut s, &mut t, 5.0, true) && s.shot_timer == 0.0);
    }

    #[test]
    fn respawns_after_predator_delay() {
        let mut s = DroidState { taken: HEALTH, ..default() };
        down_step(&mut s, PREDATOR_RESPAWN_SECS - 0.1);
        assert!(!droid_alive(&s) && !run_for(&mut s.clone(), &mut 0, 1.0, true));
        down_step(&mut s, 0.1);
        assert!(droid_alive(&s) && s.taken == 0 && s.down_secs == 0.0);
    }

    #[test]
    fn strike_rise_lands_hit_with_zero_xp() {
        let (combat, skills) = (CombatState::default(), SkillXp::default());
        let (mut s, mut last) = (DroidState::default(), 0);
        let line = strike_step(&mut s, &mut last, 1, true, true);
        assert_eq!((s.taken, line), (HIT, Some(format!("{DROID_NAME} {} / {HEALTH}", HEALTH - HIT))));
        assert_eq!((skills.xp, skills.combat_day_hits, combat.predator_taken), (SkillXp::default().xp, 0, 0));
        assert_eq!(strike_step(&mut s, &mut last, 1, true, true), None, "no rise, no line");
        let mut k = DroidState { taken: HEALTH - HIT, ..default() };
        assert_eq!(strike_step(&mut k, &mut last, 2, true, true), Some(format!("{DROID_NAME} is down")));
        assert_eq!(strike_step(&mut k, &mut last, 3, true, true), Some(format!("Missed {DROID_NAME}")));
    }

    #[test]
    fn stale_rise_never_lands_later() {
        let (mut s, mut last) = (DroidState::default(), 0);
        assert_eq!(strike_step(&mut s, &mut last, 1, true, false), None);
        assert_eq!(strike_step(&mut s, &mut last, 1, false, true), None);
        assert_eq!(strike_step(&mut s, &mut last, 1, true, true), None);
        assert_eq!((s.taken, last), (0, 1));
        assert!(strike_step(&mut s, &mut last, 1u32.wrapping_add(1), true, true).is_some());
    }

    #[test]
    fn home_clear_of_teaching_ground_enemies_and_wake() {
        let home = Vec2::from_array(DROID_HOME);
        let clear = |c: Vec2, r: f32| home.distance(c) > r + DROID_REACH;
        assert!(clear(Vec2::from_array(LAMP_DISK_CENTER), LAMP_DISK_RADIUS));
        assert!(clear(Vec2::from_array(WATER_POND_CENTER), WATER_POND_RADIUS));
        assert!(WARD_POST_CENTERS.iter().all(|w| clear(Vec2::new(w[0], w[2]), WARD_USE_RADIUS)));
        let node = Vec2::new(THRESHOLD_NODE_CENTER[0], THRESHOLD_NODE_CENTER[2]);
        assert!(clear(node, THRESHOLD_SHELF_USE_RADIUS));
        assert!(home.x.abs() + DROID_REACH < PLAY_HALF && home.y.abs() + DROID_REACH < PLAY_HALF);
        assert!(clear(Vec2::from_array(PREDATOR_HOME), REACH));
        assert!(home.distance(Vec2::from_array(GRAZER_HOME)) > REACH + FLEE_RADIUS);
        assert!(clear(Vec2::from_array(HEARTWOOD_ENTRANCE), THRESHOLD_SHELF_USE_RADIUS), "wake point");
        assert!(droid_tell_ring(DROID_HOME).iter().all(|d| (d.xz().distance(home) - DROID_REACH).abs() < 1e-4));
    }
    #[test]
    fn shot_cues_per_tier() {
        for t in crate::difficulty::TIERS {
            let (mut s, mut p, mut was) = (DroidState::default(), 0, false);
            let armed = shot_step(&mut s, &mut p, DROID_SHOT_SECS - DROID_SHOT_TELL_SECS - 1e-3, true, true, true, t);
            assert!(!tell_onset(&mut was, shot_tell_visible(s.shot_timer, armed)), "timer unchanged on {t:?}");
            let armed = shot_step(&mut s, &mut p, 2e-3, true, true, true, t);
            let tell = shot_tell_visible(s.shot_timer, armed);
            assert!(tell_onset(&mut was, tell) && !tell_onset(&mut was, tell), "tell fires once on {t:?}");
            assert_eq!(tell && !hides_cues(t), t <= DifficultyTier::Steady, "ring shows on tiers 1-2 only");
            shot_step(&mut s, &mut p, DROID_SHOT_TELL_SECS, true, true, true, t);
            assert_eq!(p, if t == DifficultyTier::Unbroken { 29 } else { DROID_HIT });
            let line = strike_step(&mut DroidState::default(), &mut 0, 1, true, true).unwrap();
            let want = if hides_cues(t) { DROID_NAME.to_string() } else { format!("{DROID_NAME} {} / {HEALTH}", HEALTH - HIT) };
            assert_eq!(cue_line(t, line, HEALTH - HIT, HEALTH), want);
        }
        let low = DROID_TELL_TEXT.to_lowercase();
        assert!(["loot", "instance", "heroic", "mythic", "rebirth", "outrider", "online"].iter().all(|w| !low.contains(w)));
    }
    /// DROID-TELL-CADENCE-1 — one `droid_tick` frame of the shot clock: (sting, ring).
    fn droid_cadence(s: &mut DroidState, p: &mut u32, was: &mut bool, reach: bool, dt: f32, t: DifficultyTier) -> (bool, bool) {
        let armed = shot_step(s, p, dt, true, reach, true, t);
        let tell = droid_alive(s) && shot_tell_visible(s.shot_timer, armed);
        (tell_arm(was, armed, tell), tell && !hides_cues(t))
    }
    fn stings(s: &mut DroidState, p: &mut u32, was: &mut bool, n: usize, t: DifficultyTier) -> usize {
        (0..n).filter(|_| droid_cadence(s, p, was, true, 0.25, t).0).count()
    }
    #[test]
    fn droid_cadence_sting_once_per_entry_and_hit_every_shot() {
        let (mut s, mut p, mut was, t) = (DroidState::default(), 0, false, DifficultyTier::Sheltered);
        assert!(stings(&mut s, &mut p, &mut was, 30, t) == 1 && p == 3 * DROID_HIT, "3 cycles, one sting, 3 shots");
        assert_eq!(stings(&mut DroidState::default(), &mut 0, &mut false, 30, DifficultyTier::Sworn), 1, "Sworn: one onset, so one text pulse per entry");
    }
    #[test]
    fn droid_cadence_rearms_on_exit_droid_down_and_defeat() {
        let (mut s, mut p, mut was, t) = (DroidState::default(), 0, false, DifficultyTier::Sheltered);
        stings(&mut s, &mut p, &mut was, 8, t);
        assert!(!droid_cadence(&mut s, &mut p, &mut was, false, 0.25, t).0 && !was && stings(&mut s, &mut p, &mut was, 8, t) == 1, "exit");
        s.taken = HEALTH; assert!(!droid_cadence(&mut s, &mut p, &mut was, true, 0.25, t).0 && !was, "droid down");
        (0..60).for_each(|_| down_step(&mut s, 0.5));
        assert!(PREDATOR_RESPAWN_SECS == 30.0 && s.taken == 0 && stings(&mut s, &mut p, &mut was, 8, t) == 1, "respawn");
        p = HEALTH; assert!(!droid_cadence(&mut s, &mut p, &mut was, true, 0.25, t).0 && !was, "player defeated");
        p = 0; assert_eq!(stings(&mut s, &mut p, &mut was, 8, t), 1, "re-arms after the defeat");
    }
    #[test]
    fn droid_cadence_ring_per_shot_unchanged() {
        let (mut s, mut p, mut was) = (DroidState::default(), 0, false);
        let ring: Vec<bool> = (0..10).map(|_| droid_cadence(&mut s, &mut p, &mut was, true, 0.25, DifficultyTier::Sheltered).1).collect();
        assert!(ring.iter().filter(|r| **r).count() == 2 && ring.chunks(10).all(|c| c == [false, false, false, false, false, false, false, true, true, false]), "{ring:?}");
        let (mut s, mut p, mut was) = (DroidState::default(), 0, false);
        assert!((0..15).all(|_| !droid_cadence(&mut s, &mut p, &mut was, true, 0.25, DifficultyTier::Sworn).1));
    }
    #[test]
    fn bulwark_wall_1_blocks_the_due_shot_then_rearms_on_the_wrap() {
        let (at, spot) = (Some(Vec3::new(DROID_HOME[0], 0.9, DROID_HOME[1] - 1.0)), [DROID_HOME[0], DROID_HOME[1] - 1.0]);
        let (mut s, mut c) = (DroidState::default(), CombatState::default());
        walled_shot_step(&mut s, &mut c, at, DROID_SHOT_SECS - 0.1, (true, true, true), DifficultyTier::Sheltered);
        assert!(c.droid_tell && crate::combat_core::wall_raise(&mut c, spot), "raised inside the tell");
        walled_shot_step(&mut s, &mut c, at, 0.2, (true, true, true), DifficultyTier::Sheltered);
        assert_eq!(c.player_taken, 0, "the Wall blocks the shot");
        assert!(!c.wall_armed && c.wall_secs > 0.0 && c.wall_secs < crate::combat_core::WALL_SECS, "wrap re-allows; Wall decays");
        let (mut s2, mut c2, mut t) = (DroidState::default(), CombatState::default(), 0u32);
        walled_shot_step(&mut s2, &mut c2, at, DROID_SHOT_SECS + 0.1, (true, true, true), DifficultyTier::Sheltered);
        shot_step(&mut DroidState::default(), &mut t, DROID_SHOT_SECS + 0.1, true, true, true, DifficultyTier::Sheltered);
        assert!(t > 0 && c2.player_taken == t, "no Wall: same as shot_step");
    }
    #[test]
    fn droid_sting_bytes_and_gain_unchanged() {
        let src = include_str!("droid.rs");
        let branch = &src[src.find(concat!("if tell_arm", "(&mut was, armed, tell) {")).unwrap()..][..260];
        assert!(branch.contains(concat!("play_tell", "(&mut cmd, assets.as_deref(), mute.as_deref());")) && branch.contains(concat!("hides_cues(tier), epi", ".as_mut())")) && src.matches(concat!("play_tell", "(&mut cmd")).count() == 1);
    }
    /// DROID-HURT-READOUT-1 — one frame: (hurt edge, tell onset), `before` read around the shot step as `droid_tick` does.
    fn droid_hurt(s: &mut DroidState, p: &mut u32, was: &mut bool, r: bool) -> (bool, bool) { let b = *p; let st = droid_cadence(s, p, was, r, 0.25, DifficultyTier::Sheltered).0; (crate::combat_core::hurt_edge(b, *p), st) }
    fn entries() -> impl Iterator<Item = bool> { (0..15).map(|_| true).chain([false]).chain((0..5).map(|_| true)) }
    #[test]
    fn droid_hurt_edge_once_per_shot_and_tell_onsets_unchanged() {
        let ((mut s, mut p, mut w), (mut s2, mut p2, mut w2)) = ((DroidState::default(), 0, false), (DroidState::default(), 0, false));
        let run: Vec<(bool, bool)> = entries().map(|r| droid_hurt(&mut s, &mut p, &mut w, r)).collect();
        let bare: Vec<bool> = entries().map(|r| droid_cadence(&mut s2, &mut p2, &mut w2, r, 0.25, DifficultyTier::Sheltered).0).collect();
        assert!(run.iter().enumerate().filter(|(_, f)| f.0).map(|(i, _)| i).eq([9]) && run.iter().map(|f| f.1).eq(bare), "one edge per landed shot, none on quiet or tell frames; P4 onsets identical");
    }
    #[test]
    fn droid_hurt_line_tiers_clamp_replace_and_wake() {
        use crate::combat_core::{hurt_line, hurt_pulse, wake_cue_at};
        let sh = DifficultyTier::Sheltered;
        assert!(hurt_pulse(sh, "", 0.0, 0.25, DROID_HIT) == Some(format!("You {} / {HEALTH}", HEALTH - DROID_HIT)) && [DifficultyTier::Sworn, DifficultyTier::Unbroken].iter().all(|t| hurt_pulse(*t, "", 0.0, 0.25, DROID_HIT).is_none()));
        assert!(hurt_line(HEALTH + DROID_HIT) == format!("You 0 / {HEALTH}") && hurt_pulse(sh, &hurt_line(DROID_HIT), 0.5, 0.25, DROID_HIT + DROID_HIT) == Some(hurt_line(DROID_HIT + DROID_HIT)), "clamp; a hurt line replaces a hurt line");
        assert!(hurt_pulse(sh, &wake_cue_at(PlaceId::Heartwood), 0.5, 0.25, HEALTH).is_none(), "a held wake line wins on a droid-caused defeat");
    }
    #[test]
    fn droid_hurt_branch_sits_after_shot_step() {
        let src = include_str!("droid.rs");
        let next = src[src.find(concat!("let armed = walled_shot_step", "(&mut state, &mut combat")).unwrap()..].split_once('\n').unwrap().1;
        let branch = &next[..next.find("\n    }\n").unwrap()];
        assert!(next.starts_with(concat!("    if hurt_edge", "(before, combat.player_taken) {")) && ["was", "armed =", "tell", "play_tell"].iter().all(|w| !branch.contains(w)) && src.matches(concat!("hurt_edge", "(before, combat.player_taken)")).count() == 1);
    }

    #[test]
    fn jump_dodge_airborne_shot_clock_tell_and_no_backpay() {
        assert!(ground_shot_connects(true) && !ground_shot_connects(false));
        let tier = DifficultyTier::Sheltered;
        let mut air_s = DroidState::default();
        let mut ground_s = DroidState::default();
        let (mut air_p, mut ground_p) = (0u32, 0u32);
        let (mut was_air, mut was_ground) = (false, false);
        let grounded = false;
        for dt in [DROID_SHOT_SECS - DROID_SHOT_TELL_SECS - 1e-3, 2e-3] {
            let air_armed = shot_step(&mut air_s, &mut air_p, dt, true, true, grounded, tier);
            let ground_armed = shot_step(&mut ground_s, &mut ground_p, dt, true, true, true, tier);
            assert_eq!(air_s.shot_timer, ground_s.shot_timer);
            assert_eq!(air_armed, ground_armed);
            let tell = shot_tell_visible(air_s.shot_timer, air_armed);
            assert_eq!(tell, shot_tell_visible(ground_s.shot_timer, ground_armed));
            assert_eq!(tell_onset(&mut was_air, tell), tell_onset(&mut was_ground, tell));
            assert_eq!((air_p, ground_p), (0, 0));
        }
        assert!(shot_tell_visible(air_s.shot_timer, true));
        let air_armed = shot_step(&mut air_s, &mut air_p, DROID_SHOT_TELL_SECS, true, true, false, tier);
        let ground_armed = shot_step(&mut ground_s, &mut ground_p, DROID_SHOT_TELL_SECS, true, true, true, tier);
        assert!(air_armed && ground_armed);
        assert_eq!(air_s.shot_timer, ground_s.shot_timer);
        assert!(!shot_tell_visible(air_s.shot_timer, air_armed));
        assert_eq!(air_p, 0);
        assert_eq!(ground_p, DROID_HIT);
        let (mut s, mut p) = (DroidState::default(), 0u32);
        let armed = shot_step(&mut s, &mut p, DROID_SHOT_SECS, true, true, false, tier);
        assert!(armed && p == 0 && s.shot_timer == 0.0 && !shot_tell_visible(s.shot_timer, armed));
        let before = p;
        let armed = shot_step(&mut s, &mut p, 0.016, true, true, true, tier);
        assert!(armed && p == before && s.shot_timer == 0.016);
        assert!(!hurt_edge(before, p));
        let armed = shot_step(&mut s, &mut p, DROID_SHOT_SECS - 0.016, true, true, true, tier);
        assert!(armed && p == DROID_HIT && s.shot_timer == 0.0);
        assert!(hurt_edge(before, p));
        let (mut s, mut p) = (DroidState::default(), 0u32);
        shot_step(&mut s, &mut p, DROID_SHOT_SECS * 2.0, true, true, false, tier);
        assert_eq!((p, s.shot_timer), (0, DROID_SHOT_SECS));
        shot_step(&mut s, &mut p, 0.0, true, true, true, tier);
        assert_eq!((p, s.shot_timer), (DROID_HIT, 0.0));
        for grounded in [false, true] {
            let reach = false;
            let mut s = DroidState { shot_timer: 1.3, ..Default::default() };
            let mut p = 12;
            assert!(!shot_step(&mut s, &mut p, 1.0, true, reach, grounded, tier));
            assert_eq!((s.shot_timer, p), (0.0, 12));
            let mut s = DroidState { shot_timer: 0.4, ..Default::default() };
            let mut p = HEALTH;
            assert!(!shot_step(&mut s, &mut p, DROID_SHOT_SECS, true, true, grounded, tier) && s.shot_timer == 0.0 && p == HEALTH);
            let mut s = DroidState { taken: HEALTH, shot_timer: 0.4, ..Default::default() };
            let mut p = 0;
            assert!(!shot_step(&mut s, &mut p, 5.0, true, true, grounded, tier) && s.shot_timer == 0.0 && p == 0);
            let mut s = DroidState { shot_timer: 0.4, ..Default::default() };
            let mut p = 0;
            assert!(!shot_step(&mut s, &mut p, 0.2, false, true, grounded, tier) && s.shot_timer == 0.0 && p == 0);
        }
    }

    #[test]
    fn jump_dodge_grounded_shot_tier_scaling_includes_unbroken_29() {
        for t in crate::difficulty::TIERS {
            let mut p = 0;
            let mut s = DroidState::default();
            let armed = shot_step(&mut s, &mut p, DROID_SHOT_SECS, true, true, true, t);
            let want = enemy_hit(t, DROID_HIT);
            assert_eq!(p, want, "{t:?}");
            assert_eq!(want, if t == DifficultyTier::Unbroken { 29 } else { DROID_HIT }, "{t:?}");
            assert!(armed && s.shot_timer == 0.0);
            let mut missed = 0;
            let armed = shot_step(&mut DroidState::default(), &mut missed, DROID_SHOT_SECS, true, true, false, t);
            assert!(armed && missed == 0, "{t:?}");
        }
        assert_eq!(enemy_hit(DifficultyTier::Steady, DROID_HIT), DROID_HIT);
        let mut p = 0;
        let mut s = DroidState::default();
        shot_step(&mut s, &mut p, DROID_SHOT_SECS * 2.0, true, true, true, DifficultyTier::Sheltered);
        assert_eq!((p, s.shot_timer), (DROID_HIT, DROID_SHOT_SECS));
        shot_step(&mut s, &mut p, 0.0, true, true, true, DifficultyTier::Sheltered);
        assert_eq!((p, s.shot_timer), (2 * DROID_HIT, 0.0));
        let (mut s, mut p, mut was) = (DroidState::default(), 0, false);
        assert_eq!(stings(&mut s, &mut p, &mut was, 30, DifficultyTier::Sheltered), 1);
        assert_eq!(p, 3 * DROID_HIT);
    }

    fn run_droid_tick(presence: Option<SoftPresence>, shot_timer: f32, secs: f32) -> World {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(secs));
        world.insert_resource(time);
        world.insert_resource(HexTravelState { current: PlaceId::Heartwood });
        world.insert_resource(LaunchDoor::InYard);
        if let Some(presence) = presence { world.insert_resource(presence); }
        world.insert_resource(CombatState::default());
        world.insert_resource(DroidState { shot_timer, ..Default::default() });
        world.insert_resource(FirstHarvestEpiphany::default());
        world.clear_trackers();
        world.run_system_once(droid_tick).unwrap();
        world
    }
    fn droid_presence(y: f32, grounded: bool, at_home: bool) -> SoftPresence {
        let [x, z] = if at_home { DROID_HOME } else { [80.0, 80.0] };
        SoftPresence { position: Vec3::new(x, y, z), velocity: Vec3::ZERO, grounded, prev_tick: None, curr_tick: None }
    }

    #[test]
    fn jump_dodge_droid_tick_reads_presence_grounded() {
        use bevy::ecs::system::RunSystemOnce;
        let mut air = run_droid_tick(Some(droid_presence(0.2, false, true)), 0.0, DROID_SHOT_SECS);
        let c = air.resource::<CombatState>();
        assert_eq!((c.player_taken, c.hurt, c.predator_taken, c.strikes), (0, 0, 0, 0));
        assert_eq!(air.resource::<DroidState>().shot_timer, 0.0);
        assert_eq!(air.resource::<DroidState>().taken, 0);
        let p = air.resource::<SoftPresence>();
        assert!(!p.grounded && p.position == Vec3::new(DROID_HOME[0], 0.2, DROID_HOME[1]) && p.velocity == Vec3::ZERO);
        assert!(air.resource::<FirstHarvestEpiphany>().pulse_line.is_empty());
        assert_eq!(air.query::<&AudioPlayer>().iter(&air).count(), 0, "hurt edge sound not on a miss");
        assert!(!air.is_resource_changed::<SoftPresence>() && !air.is_resource_changed::<FirstHarvestEpiphany>());
        let mut world = air;
        world.resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f32(0.016));
        world.resource_mut::<SoftPresence>().grounded = true;
        world.run_system_once(droid_tick).unwrap();
        assert_eq!((world.resource::<CombatState>().player_taken, world.resource::<CombatState>().hurt, world.resource::<DroidState>().shot_timer), (0, 0, 0.016));
        let rest = DROID_SHOT_SECS - world.resource::<DroidState>().shot_timer;
        world.resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f32(rest));
        world.run_system_once(droid_tick).unwrap();
        let c = world.resource::<CombatState>();
        assert_eq!((c.player_taken, c.hurt), (DROID_HIT, 1));
        assert_eq!(world.resource::<DroidState>().shot_timer, 0.0);
        assert_eq!(world.resource::<FirstHarvestEpiphany>().pulse_line, crate::combat_core::hurt_line(DROID_HIT));
        assert!(world.resource::<SoftPresence>().grounded && world.resource::<SoftPresence>().position.y == 0.2);
        let high = run_droid_tick(Some(droid_presence(8.0, true, true)), 0.0, DROID_SHOT_SECS);
        assert_eq!((high.resource::<CombatState>().player_taken, high.resource::<CombatState>().hurt), (DROID_HIT, 1));
        assert_eq!(high.resource::<SoftPresence>().position, Vec3::new(DROID_HOME[0], 8.0, DROID_HOME[1]));
        let far = run_droid_tick(Some(droid_presence(0.0, false, false)), 0.8, DROID_SHOT_SECS);
        assert_eq!((far.resource::<CombatState>().player_taken, far.resource::<DroidState>().shot_timer), (0, 0.0));
        assert_eq!(far.resource::<SoftPresence>().position, Vec3::new(80.0, 0.0, 80.0));
        let absent = run_droid_tick(None, 0.4, DROID_SHOT_SECS);
        assert_eq!((absent.resource::<CombatState>().player_taken, absent.resource::<CombatState>().hurt, absent.resource::<DroidState>().shot_timer), (0, 0, 0.0));
        assert!(absent.get_resource::<SoftPresence>().is_none());
    }

    #[test]
    fn sfx_wire_droid_landed_hit_once() {
        let n = shared::peace_audio::audio_output_safe() as usize;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()));
        app.init_asset::<bevy::audio::AudioSource>();
        app.insert_resource(Time::<()>::default());
        app.insert_resource(HexTravelState { current: PlaceId::Heartwood });
        app.insert_resource(LaunchDoor::InYard);
        app.insert_resource(SoftPresence { position: Vec3::new(DROID_HOME[0], 0.0, DROID_HOME[1]), grounded: true, ..Default::default() });
        app.insert_resource(CombatState { strikes: 1, ..Default::default() });
        app.insert_resource(DroidState::default());
        app.insert_resource(FirstHarvestEpiphany::default());
        app.insert_resource(crate::local_settings::MasterMuteGain { gain: 1.0, muted: false });
        app.insert_resource(AreaDifficulty::default());
        app.add_systems(Update, droid_tick);
        app.update();
        assert_eq!(app.world_mut().query::<&AudioPlayer>().iter(app.world_mut()).count(), n);
    }

    /// DROID-DEFEAT-SFX-1 — `droid_tick` plays the slow thud in place of the hit on the downing blow.
    #[test]
    fn droid_sfx_defeat_pins() {
        let src = include_str!("droid.rs");
        let tick = &src[src.find("fn droid_tick(").unwrap()..];
        let tick = &tick[..tick.find("\n}\n").unwrap()];
        assert_eq!(tick.matches(concat!("play_defeat", "(&mut cmd, assets.as_deref(), mute.as_deref(), down)")).count(), 1);
        assert_eq!(tick.matches(concat!("play_hit", "(&mut cmd, assets.as_deref(), mute.as_deref(), !down)")).count(), 1);
        assert!(tick.contains("let down = state.taken > strike_b && !droid_alive(&state);"));
    }

    /// DROID-DEFEAT-SFX-1 — one slow thud on the blow that downs the sentry; an ordinary hit and an already-down miss spawn none at `DEFEAT_SPEED`.
    #[test]
    fn droid_final_blow_spawns_one_slow_thud() {
        let n = shared::peace_audio::audio_output_safe() as usize;
        let frame = |taken: u32| {
            let mut app = App::new();
            // `assets.load` panics unless AudioSource is initialized; same as combat_core.rs:2399.
            app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default())).init_asset::<AudioSource>();
            app.insert_resource(Time::<()>::default());
            app.insert_resource(HexTravelState { current: PlaceId::Heartwood });
            app.insert_resource(LaunchDoor::InYard);
            app.insert_resource(SoftPresence { position: Vec3::new(DROID_HOME[0], 0.0, DROID_HOME[1]), grounded: true, ..Default::default() });
            app.insert_resource(CombatState { strikes: 1, ..Default::default() });
            app.insert_resource(DroidState { taken, ..Default::default() });
            app.insert_resource(FirstHarvestEpiphany::default());
            app.insert_resource(crate::local_settings::MasterMuteGain { gain: 1.0, muted: false });
            app.insert_resource(AreaDifficulty::default());
            app.add_systems(Update, droid_tick);
            app.update();
            app
        };
        let speeds = |app: &mut App| {
            let (mut slow, mut hit_full) = (0usize, 0usize);
            for play in app.world_mut().query::<&PlaybackSettings>().iter(app.world()) {
                if play.speed == crate::combat_core::DEFEAT_SPEED { slow += 1; }
                if play.volume.to_linear() == crate::combat_core::HIT_GAIN && play.speed == 1.0 { hit_full += 1; }
            }
            (slow, hit_full)
        };
        let mut blow = frame(HEALTH - HIT);
        assert_eq!(blow.world().resource::<DroidState>().taken, HEALTH);
        assert_eq!(speeds(&mut blow), (n, 0));
        let mut ordinary = frame(0);
        assert_eq!(speeds(&mut ordinary).0, 0);
        let mut downed = frame(HEALTH);
        assert_eq!(speeds(&mut downed), (0, 0));
    }

    #[test]
    fn sfx_wire_muted_or_zero_gain_silent_droid() {
        let full = crate::local_settings::MasterMuteGain { gain: 1.0, muted: false };
        assert_eq!(crate::combat_core::hit_volume(true, Some(&full)), Some(crate::combat_core::HIT_GAIN));
        assert_eq!(crate::combat_core::hit_volume(true, Some(&crate::local_settings::MasterMuteGain { gain: 1.0, muted: true })), None);
    }

    #[test]
    fn combat_text_hook_strike_delta_matches_hit() {
        use crate::combat_text::{hook_droid_strike, CombatTextQueue};
        let mut state = DroidState::default();
        let mut last = 0u32;
        let before = state.taken;
        let _ = strike_step(&mut state, &mut last, 1, true, true);
        let mut q = CombatTextQueue::default();
        hook_droid_strike(&mut q, before, state.taken, false, Vec3::ZERO);
        assert_eq!(q.events[0].amount, state.taken.saturating_sub(before));
    }

    fn thread(app: &mut App) { fn set(app: &mut App, label: impl bevy::ecs::schedule::ScheduleLabel) { app.edit_schedule(label, |s| { s.set_executor(bevy::ecs::schedule::SingleThreadedExecutor::new()); }); } set(app, Startup); set(app, First); set(app, PreUpdate); set(app, Update); set(app, PostUpdate); set(app, Last); crate::test_env::single_thread(app); }
    fn tick(app: &mut App, dt: f32) { app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f32(dt))); app.update(); }
    fn rings<C: Component>(app: &mut App) -> Vec<Visibility> { app.world_mut().query_filtered::<&Visibility, With<C>>().iter(app.world()).copied().collect() }
    fn pulse_of(app: &mut App) -> (String, Visibility) {
        let text = app.world_mut().query_filtered::<&Text, With<crate::first_harvest_epiphany::HarvestPulseText>>().single(app.world()).unwrap().as_str().to_string();
        (text, *app.world_mut().query_filtered::<&Visibility, With<crate::first_harvest_epiphany::HarvestPulseRoot>>().single(app.world()).unwrap())
    }
    fn yard<R>(tag: &str, preset: crate::hud_presets::HudPresetId, tier: DifficultyTier, body: impl FnOnce(&mut App) -> R) -> R {
        crate::loot_drops::tests::in_user_dir(tag, |_| {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default(), crate::input::InputPlugin, crate::first_session_guidance::FirstSessionGuidancePlugin, crate::first_harvest_epiphany::FirstHarvestEpiphanyPlugin, crate::hud_presets::HudLayoutPlugin, crate::ui_font::UiFontPlugin, crate::combat_core::CombatCorePlugin, DroidPlugin)).init_asset::<bevy::audio::AudioSource>().init_asset::<Mesh>().init_asset::<StandardMaterial>().insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::ZERO)).insert_resource(crate::hud_presets::ActiveHudPreset { id: Some(preset) }).insert_resource(LaunchDoor::InYard).insert_resource(crate::title_screen::HouseLabel::default()).insert_resource(crate::hex_travel::PlacesPlate::default()).insert_resource(crate::first_harvest_epiphany::CalmQueue::default()).insert_resource(HexTravelState { current: PlaceId::Heartwood }).insert_resource(ButtonInput::<KeyCode>::default()).insert_resource(SoftPresence { position: Vec3::new(DROID_HOME[0], 0.9, DROID_HOME[1]), grounded: true, ..default() }).insert_resource(AreaDifficulty { default: tier, ..Default::default() }).insert_resource(crate::local_settings::LocalSettingsState { inner: shared::local_settings::LocalSettings::default(), dirty: false }).init_resource::<crate::hour_sacred::HourSacred>().init_resource::<crate::thriving_moments::ThrivingMoments>().init_resource::<crate::abundance_journey_echo::AbundanceJourneyEcho>().init_resource::<crate::mercy_harvest_nodes::NearbyMercyNode>().init_resource::<crate::harvest_feel::SoftRbePool>().init_resource::<crate::world_answer::WorldAnswer>().add_message::<bevy::input::keyboard::KeyboardInput>().add_message::<bevy::input::mouse::MouseButtonInput>().add_message::<bevy::input::touch::TouchInput>().add_message::<bevy::input::gamepad::GamepadRumbleRequest>();
            thread(&mut app);
            app.world_mut().resource_mut::<bevy::time::Time<bevy::time::Virtual>>().set_max_delta(std::time::Duration::from_secs(5));
            app.world_mut().spawn((Window { focused: true, ..default() }, bevy::window::PrimaryWindow));
            app.update();
            body(&mut app)
        })
    }
    fn open_droid(app: &mut App) -> (String, Vec<Visibility>, String, Visibility) {
        app.insert_resource(DroidState { shot_timer: DROID_SHOT_SECS - DROID_SHOT_TELL_SECS - 0.02, ..default() });
        tick(app, 0.04);
        let wrote = app.world().resource::<FirstHarvestEpiphany>().pulse_line.clone();
        let dots = rings::<DroidTell>(app);
        tick(app, 0.0);
        let (text, vis) = pulse_of(app);
        (wrote, dots, text, vis)
    }
    fn shown_droid(tag: &str, preset: crate::hud_presets::HudPresetId, tier: DifficultyTier) {
        yard(tag, preset, tier, |app| {
            let (wrote, dots, text, vis) = open_droid(app);
            assert_eq!((wrote.as_str(), text.as_str(), vis, app.world().resource::<CombatState>().player_taken), (DROID_TELL_TEXT, DROID_TELL_TEXT, Visibility::Visible, 0), "{tag}");
            assert!(dots.iter().all(|d| *d == Visibility::Hidden) && !dots.is_empty(), "{tag}");
        });
    }
    #[test]
    fn tv2_sworn_droid_tell_visible_ring_hidden() { for (tag, tier) in [("tv2s", DifficultyTier::Sworn), ("tv2u", DifficultyTier::Unbroken)] { shown_droid(tag, crate::hud_presets::HudPresetId::Classic, tier); } }
    #[test]
    fn tv3_minimal_droid_tell_visible() { shown_droid("tv3d", crate::hud_presets::HudPresetId::Minimal, DifficultyTier::Sworn); }
    #[test]
    fn tv5_sheltered_and_steady_write_no_droid_tell() {
        for (tag, tier) in [("tv5ds", DifficultyTier::Sheltered), ("tv5dy", DifficultyTier::Steady)] {
            yard(tag, crate::hud_presets::HudPresetId::Classic, tier, |app| {
                let (wrote, dots, _, _) = open_droid(app);
                assert!(wrote.is_empty() && dots.iter().all(|d| *d == Visibility::Visible) && !dots.is_empty(), "{tag} {wrote}");
            });
        }
    }
    #[test]
    fn ex1_droid_tell_hides_after_shot_tell() {
        yard("ex1d", crate::hud_presets::HudPresetId::Classic, DifficultyTier::Sworn, |app| {
            let (_, _, text, vis) = open_droid(app);
            assert_eq!((text.as_str(), vis), (DROID_TELL_TEXT, Visibility::Visible));
            app.world_mut().resource_mut::<SoftPresence>().grounded = false;
            tick(app, DROID_SHOT_TELL_SECS + 0.05);
            assert_eq!((pulse_of(app).1, app.world().resource::<FirstHarvestEpiphany>().pulse_line.as_str()), (Visibility::Hidden, DROID_TELL_TEXT));
        });
    }
    #[test]
    fn ground_snap_1_grazer_and_droid_base_on_yard_idle_tell_shot() {
        let mut a = App::new();
        a.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default(), bevy::mesh::MeshPlugin)).init_asset::<StandardMaterial>().init_asset::<bevy::audio::AudioSource>().add_plugins((crate::grazer::GrazerPlugin, DroidPlugin)).insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(250))).insert_resource(HexTravelState { current: PlaceId::Heartwood }).insert_resource(LaunchDoor::InYard).insert_resource(CombatState::default()).insert_resource(SoftPresence { position: Vec3::new(DROID_HOME[0], 0.9, DROID_HOME[1]), grounded: true, ..default() });
        crate::test_env::single_thread(&mut a);
        let sit = |a: &mut App, tag: &str| { let base = |a: &mut App, grazer: bool| -> f32 { let (y, h) = { let w = a.world_mut(); let mut qg = w.query_filtered::<(&Transform, &Mesh3d), With<crate::grazer::Grazer>>(); let mut qd = w.query_filtered::<(&Transform, &Mesh3d), With<Droid>>(); if grazer { let (t, m) = qg.single(w).unwrap(); (t.translation.y, m.0.clone()) } else { let (t, m) = qd.single(w).unwrap(); (t.translation.y, m.0.clone()) } }; let min = a.world().resource::<Assets<Mesh>>().get(&h).unwrap().attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap().iter().map(|p| p[1]).fold(f32::INFINITY, f32::min); y + min }; let (g, d) = (base(a, true), base(a, false)); assert!(g.abs() <= 0.01 && d.abs() <= 0.01, "{tag} grazer base {g} droid base {d}"); };
        let (mut idle, mut tell, mut shot) = (false, false, false);
        for _ in 0..16 { a.update(); let (st, hit) = (a.world().resource::<DroidState>().shot_timer, a.world().resource::<CombatState>().player_taken); let tag = if hit >= DROID_HIT { shot = true; "shot" } else if shot_tell_visible(st, true) { tell = true; "tell" } else { idle = true; "idle" }; sit(&mut a, tag); if shot { break; } }
        assert!(idle && tell && shot, "phases idle {idle} tell {tell} shot {shot}"); a.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(crate::grazer::GRAZER_HOME[0], 0.9, crate::grazer::GRAZER_HOME[1]); for _ in 0..8 { a.update(); sit(&mut a, "flee"); }
    }
    #[test]
    fn bulwark_wall_mark_1_ring_shows_where_the_wall_stands_and_drops_with_it() {
        yard("wm1", crate::hud_presets::HudPresetId::Classic, DifficultyTier::Sheltered, |app| {
            let spot = [DROID_HOME[0], DROID_HOME[1] - 1.0];
            let hidden = |app: &mut App| rings::<WallMark>(app).iter().all(|v| *v == Visibility::Hidden);
            assert!(rings::<WallMark>(app).len() == LUNGE_TELL_DOTS && hidden(app), "spawned hidden, one dot per tell slot");
            { let mut c = app.world_mut().resource_mut::<CombatState>(); (c.wall_secs, c.wall_at) = (crate::combat_core::WALL_SECS, spot); }
            tick(app, 0.0);
            assert!(rings::<WallMark>(app).iter().all(|v| *v == Visibility::Visible), "a standing Wall shows its ring");
            let want = wall_mark_ring(spot);
            let seats: Vec<Vec3> = app.world_mut().query_filtered::<&Transform, With<WallMark>>().iter(app.world()).map(|t| t.translation).collect();
            assert!(seats.iter().all(|s| want.contains(s)), "seated at wall_at");
            assert!(((want[0] - Vec3::new(spot[0], LUNGE_TELL_LIFT, spot[1])).length() - crate::combat_core::WALL_M / 2.0).abs() < 1e-4, "radius WALL_M / 2");
            app.world_mut().resource_mut::<CombatState>().wall_secs = 0.0;
            tick(app, 0.0);
            assert!(hidden(app), "no Wall, no ring");
        });
    }
    #[test]
    fn bulwark_wall_miss_1_a_walled_shot_reads_as_a_miss() {
        use crate::combat_text::{CombatTextKind, CombatTextQueue};
        yard("wms1", crate::hud_presets::HudPresetId::Classic, DifficultyTier::Sworn, |app| {
            app.init_resource::<CombatTextQueue>();
            { let mut c = app.world_mut().resource_mut::<CombatState>(); (c.wall_secs, c.wall_at) = (crate::combat_core::WALL_SECS, DROID_HOME); }
            app.insert_resource(DroidState { shot_timer: DROID_SHOT_SECS - 0.01, ..default() });
            tick(app, 0.02);
            let kinds: Vec<CombatTextKind> = app.world().resource::<CombatTextQueue>().events.iter().map(|e| e.kind).collect();
            assert!(app.world().resource::<CombatState>().player_taken == 0 && kinds.contains(&CombatTextKind::EnemyMissed), "{kinds:?}");
        });
    }
    #[test]
    fn bulwark_plate_droid_1_the_droid_tell_arms_plate_and_plate_softens_the_shot() {
        use crate::combat_core::{plate_arm, plate_hit, PLATE_SECS, WALL_SECS};
        let mut c = CombatState::default();
        assert!(!plate_arm(&mut c, false, true) && c.plate_secs == 0.0, "no tell, no Plate");
        c.droid_tell = true;
        assert!(plate_arm(&mut c, false, true) && c.plate_secs == PLATE_SECS && !plate_arm(&mut c, false, true), "the droid's tell arms it, never while it is up");
        let at = Some(Vec3::new(DROID_HOME[0], 0.9, DROID_HOME[1]));
        let shot = |plate: f32, wall: f32, grounded: bool, tier: DifficultyTier| {
            let mut c = CombatState { plate_secs: plate, wall_secs: wall, wall_at: DROID_HOME, ..Default::default() };
            walled_shot_step(&mut DroidState::default(), &mut c, at, DROID_SHOT_SECS + 0.01, (true, true, grounded), tier);
            c.player_taken
        };
        for tier in crate::difficulty::TIERS {
            let hit = enemy_hit(tier, DROID_HIT);
            assert!(plate_hit(hit) < hit, "{tier:?}");
            assert_eq!([shot(PLATE_SECS, 0.0, true, tier), shot(0.0, 0.0, true, tier), shot(PLATE_SECS, 0.0, false, tier), shot(PLATE_SECS, WALL_SECS, true, tier)], [plate_hit(hit), hit, 0, 0], "{tier:?}: Plate x0.7; bare; a jump; the Wall");
        }
    }
    #[test]
    fn bulwark_plate_droid_1_key_2_in_the_droid_tell_softens_the_next_shot() {
        use crate::combat_core::{plate_hit, PLATE_SECS};
        yard("bpd1", crate::hud_presets::HudPresetId::Classic, DifficultyTier::Sworn, |app| {
            app.world_mut().resource_mut::<crate::first_session_guidance::FirstSessionGuidance>().dismiss();
            app.init_resource::<crate::skill_xp::SkillXp>(); // combat_fire reads it, as the combat_core yard has
            app.insert_resource(DroidState { shot_timer: DROID_SHOT_SECS - DROID_SHOT_TELL_SECS + 0.05, ..default() });
            tick(app, 0.01);
            assert!(app.world().resource::<CombatState>().droid_tell, "inside the droid's tell");
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Digit2);
            tick(app, 0.0);
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset(KeyCode::Digit2);
            assert_eq!(app.world().resource::<CombatState>().plate_secs, PLATE_SECS, "key 2 raised Plate at the droid");
            tick(app, DROID_SHOT_TELL_SECS);
            assert_eq!(app.world().resource::<CombatState>().player_taken, plate_hit(enemy_hit(DifficultyTier::Sworn, DROID_HIT)), "the shot lands under Plate");
        });
    }
    #[test]
    fn gear_strike_droid_1_the_equipped_find_adds_to_a_droid_strike_as_to_the_predator() {
        use crate::{combat_core::{equipped_strike_bonus, land_hit_paid}, loot_drops::FoundFinds};
        use shared::temper::NAMED_FINDS;
        let owned = FoundFinds { names: NAMED_FINDS.iter().map(|f| f.name).collect(), ..Default::default() };
        let gear = std::iter::once(None).chain(NAMED_FINDS.iter().map(|f| Some(f.name)));
        let got: Vec<u32> = gear.map(|eq| {
            let finds = FoundFinds { equipped: eq, ..owned.clone() };
            let bonus = equipped_strike_bonus(Some(&finds));
            let (mut s, mut c) = (DroidState::default(), CombatState::default());
            let line = geared_strike_step(&mut s, &mut 0, 1, (true, true), bonus);
            land_hit_paid(&mut c, &mut SkillXp::default(), true, DifficultyTier::Sheltered, None, Some(&finds));
            assert_eq!((s.taken, line), (c.predator_taken, Some(format!("{DROID_NAME} {} / {HEALTH}", HEALTH - HIT - bonus))), "{eq:?}: same strike on both enemies");
            s.taken
        }).collect();
        assert_eq!(got, [HIT, HIT + 1, HIT + 1, HIT + 2, HIT + 2, HIT + 3, HIT + 3], "none, then NAMED_FINDS in table order");
        let mut k = DroidState { taken: HEALTH - HIT, ..Default::default() };
        assert_eq!((geared_strike_step(&mut k, &mut 0, 1, (true, true), 3), k.taken), (Some(format!("{DROID_NAME} is down")), HEALTH), "clamped at the pool");
        assert_eq!(geared_strike_step(&mut k, &mut 1, 2, (true, true), 3), Some(format!("Missed {DROID_NAME}")), "a down droid still reads Missed");
    }
    #[test]
    fn gear_strike_droid_1_key_1_with_a_find_equipped_lands_the_bonus_on_the_droid() {
        use crate::{combat_core::equipped_strike_bonus, loot_drops::FoundFinds};
        use shared::temper::NAMED_FINDS;
        yard("gsd1", crate::hud_presets::HudPresetId::Classic, DifficultyTier::Sheltered, |app| {
            app.world_mut().resource_mut::<crate::first_session_guidance::FirstSessionGuidance>().dismiss();
            app.init_resource::<SkillXp>(); // combat_fire reads it, as the combat_core yard has
            let finds = FoundFinds { names: NAMED_FINDS.iter().map(|f| f.name).collect(), equipped: Some(NAMED_FINDS[5].name), ..Default::default() };
            let bonus = equipped_strike_bonus(Some(&finds));
            app.insert_resource(finds);
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Digit1);
            tick(app, 0.0);
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset(KeyCode::Digit1);
            assert_eq!((bonus, app.world().resource::<DroidState>().taken), (3, HIT + 3), "a Storied find adds +3 at the droid");
        });
    }
    #[test]
    fn strike_face_droid_1_face_yaw_points_the_body_at_the_target() {
        let from = Vec3::new(0.0, 0.9, 0.0);
        for (target, fwd) in [([0.0, 5.0], Vec3::Z), ([5.0, 0.0], Vec3::X), ([0.0, -5.0], -Vec3::Z), ([-3.0, -3.0], Vec3::new(-1.0, 0.0, -1.0).normalize())] {
            let q = face_yaw(from, target).expect("away from the target");
            assert!((q * Vec3::Z - fwd).length() < 1e-5 && crate::combat_core::facing_ok(Some(q * Vec3::Z), from, target), "{target:?}");
        }
        assert_eq!(face_yaw(from, [0.005, 0.0]), None, "within 1 cm keeps the body as it is");
    }
    #[test]
    fn strike_face_droid_1_a_droid_strike_turns_the_body_to_the_droid_and_out_of_reach_does_not() {
        use crate::{combat_core::facing_ok, human_presence::HumanPresence};
        for (tag, back, turned) in [("sfd1", 2.0, true), ("sfd2", 2.0 * DROID_REACH, false)] {
            yard(tag, crate::hud_presets::HudPresetId::Classic, DifficultyTier::Sheltered, |app| {
                app.world_mut().resource_mut::<crate::first_session_guidance::FirstSessionGuidance>().dismiss();
                app.init_resource::<SkillXp>(); // combat_fire reads it, as the combat_core yard has
                let at = Vec3::new(DROID_HOME[0], 0.9, DROID_HOME[1] - back);
                app.world_mut().resource_mut::<SoftPresence>().position = at;
                let away = Quat::from_rotation_y(std::f32::consts::PI);
                app.world_mut().spawn((HumanPresence, Transform::from_rotation(away)));
                let fwd = |app: &mut App| app.world_mut().query_filtered::<&Transform, With<HumanPresence>>().single(app.world()).unwrap().rotation * Vec3::Z;
                tick(app, 0.0);
                assert!(!facing_ok(Some(fwd(app)), at, DROID_HOME), "{tag}: no strike, no turn");
                app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Digit1);
                tick(app, 0.0);
                app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset(KeyCode::Digit1);
                let (taken, facing) = (app.world().resource::<DroidState>().taken, facing_ok(Some(fwd(app)), at, DROID_HOME));
                assert_eq!((taken, facing), if turned { (HIT, true) } else { (0, false) }, "{tag}: the strike lands and the body faces the droid only in reach");
            });
        }
    }
    #[test]
    fn health_gate_droid_reach_1_a_down_droid_is_out_of_reach_as_a_down_predator_is() {
        let ([hx, hz], [px, pz]) = (DROID_HOME, PREDATOR_HOME);
        let droid = |taken| DroidState { taken, ..Default::default() };
        let pred = |predator_taken| CombatState { predator_taken, ..Default::default() };
        assert!(droid_in_reach(PlaceId::Heartwood, &droid(HEALTH - 1), hx, hz) && !droid_in_reach(PlaceId::Heartwood, &droid(HEALTH), hx, hz), "the droid");
        assert!(crate::combat_core::in_reach(PlaceId::Heartwood, &pred(HEALTH - 1), px, pz) && !crate::combat_core::in_reach(PlaceId::Heartwood, &pred(HEALTH), px, pz), "the predator, combat_core.rs:311-313");
        let from = Vec3::new(0.0, 0.9, 0.0);
        assert!(face_yaw(from, [0.02, 0.0]).is_some() && face_yaw(from, [0.0, -0.011]).is_some() && face_yaw(from, [0.0, 0.009]).is_none(), "the 1 cm guard, tight");
    }
    #[test]
    fn health_gate_droid_reach_1_key_1_on_a_down_droid_reads_no_droid_line_and_keeps_the_body() {
        use crate::{combat_core::facing_ok, combat_text::{CombatTextKind, CombatTextQueue}, human_presence::HumanPresence};
        yard("hgd1", crate::hud_presets::HudPresetId::Classic, DifficultyTier::Sheltered, |app| {
            app.world_mut().resource_mut::<crate::first_session_guidance::FirstSessionGuidance>().dismiss();
            app.init_resource::<SkillXp>(); // combat_fire reads it, as the combat_core yard has
            app.init_resource::<CombatTextQueue>();
            let at = Vec3::new(DROID_HOME[0], 0.9, DROID_HOME[1] - 2.0);
            app.world_mut().resource_mut::<SoftPresence>().position = at;
            app.insert_resource(DroidState { taken: HEALTH, ..default() });
            app.world_mut().spawn((HumanPresence, Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::PI))));
            tick(app, 0.0);
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Digit1);
            tick(app, 0.0);
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset(KeyCode::Digit1);
            let fwd = app.world_mut().query_filtered::<&Transform, With<HumanPresence>>().single(app.world()).unwrap().rotation * Vec3::Z;
            let floats = app.world().resource::<CombatTextQueue>().events.iter().any(|e| e.kind == CombatTextKind::Missed && e.name == DROID_NAME);
            let pulse = app.world().resource::<FirstHarvestEpiphany>().pulse_line.clone();
            assert_eq!((facing_ok(Some(fwd), at, DROID_HOME), floats, pulse.contains(DROID_NAME), app.world().resource::<DroidState>().taken), (false, false, false, HEALTH), "{pulse}");
        });
    }
    #[test]
    fn hit_kick_droid_1_a_landed_droid_strike_kicks_and_rumbles_as_a_predator_hit_does() {
        use crate::{combat_core::{HIT_KICK, KILL_KICK}, harvest_feel::SoftRbePool};
        use bevy::input::gamepad::GamepadRumbleRequest;
        let hit: &[u128] = &[90]; // rumble_harvest(_, _, false), the predator hit's own (combat_core.rs:969, harvest_feel.rs:129)
        for (tag, taken, back, kick0, want) in [("hkd1", 0, 2.0, 0.0, (HIT_KICK, hit)), ("hkd2", HEALTH - HIT, 2.0, 0.0, (KILL_KICK, hit)), ("hkd3", 0, 2.0 * DROID_REACH, 0.0, (0.0, &[][..])), ("hkd4", 0, 2.0, KILL_KICK, (KILL_KICK, hit))] {
            yard(tag, crate::hud_presets::HudPresetId::Classic, DifficultyTier::Sheltered, |app| {
                app.world_mut().resource_mut::<crate::first_session_guidance::FirstSessionGuidance>().dismiss();
                app.init_resource::<SkillXp>(); // combat_fire reads it, as the combat_core yard has
                app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(DROID_HOME[0], 0.9, DROID_HOME[1] - back);
                app.insert_resource(DroidState { taken, ..default() });
                app.world_mut().spawn(Gamepad::default());
                tick(app, 0.0);
                app.world_mut().resource_mut::<SoftRbePool>().kick = kick0;
                app.world_mut().resource_mut::<Messages<GamepadRumbleRequest>>().clear();
                app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Digit1);
                tick(app, 0.0);
                app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset(KeyCode::Digit1);
                let rumbles: Vec<u128> = app.world_mut().resource_mut::<Messages<GamepadRumbleRequest>>().drain().map(|m| if let GamepadRumbleRequest::Add { duration, .. } = m { duration.as_millis() } else { 0 }).collect();
                let got = (app.world().resource::<SoftRbePool>().kick, rumbles, app.world().resource::<DroidState>().taken > taken);
                assert_eq!((got.0, got.1.as_slice(), got.2), (want.0, want.1, !want.1.is_empty()), "{tag}: kick, rumble ms, landed");
            });
        }
    }

    /// Bare App: no plugins, one sentry body. Same shape as combat_core's `flash_app`.
    fn flash_app() -> (App, Handle<StandardMaterial>, Entity) {
        use bevy::input::gamepad::GamepadRumbleRequest;
        let mut app = App::new();
        app.add_message::<GamepadRumbleRequest>()
            .insert_resource(Time::<()>::default())
            .init_resource::<DroidState>()
            .init_resource::<crate::harvest_feel::SoftRbePool>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_systems(Update, droid_flash);
        let handle = app.world_mut().resource_mut::<Assets<StandardMaterial>>().add(DROID_COLOR);
        let body = app.world_mut().spawn((MeshMaterial3d(handle.clone()), Transform::from_xyz(DROID_HOME[0], 0.45, DROID_HOME[1]), Droid)).id();
        app.world_mut().spawn(Gamepad::default());
        (app, handle, body)
    }
    fn flash_step(app: &mut App, dt: f32) {
        app.world_mut().resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f32(dt));
        app.update();
    }
    fn seen(app: &App, handle: &Handle<StandardMaterial>, body: Entity) -> (Color, Vec3) {
        (app.world().resource::<Assets<StandardMaterial>>().get(handle).unwrap().base_color, app.world().get::<Transform>(body).unwrap().scale)
    }
    #[test]
    fn hit_flash_droid_1_a_landed_hit_flashes_and_restores_a_kill_and_a_miss_do_not() {
        use crate::combat_core::FLASH_SECS;
        use crate::harvest_feel::SoftRbePool;
        use bevy::input::gamepad::GamepadRumbleRequest;
        assert_eq!(droid_flash_color(0.0), DROID_COLOR);
        assert_eq!(droid_flash_color(1.0), DROID_COLOR.mix(&FLASH_COLOR, 1.0));
        let (mut app, handle, body) = flash_app();
        app.world_mut().resource_mut::<SoftRbePool>().kick = 0.2;
        flash_step(&mut app, 0.0);
        flash_step(&mut app, 0.0);
        assert_eq!(seen(&app, &handle, body), (DROID_COLOR, Vec3::ONE), "no rise leaves colour and scale unchanged");
        app.world_mut().resource_mut::<DroidState>().taken += HIT;
        flash_step(&mut app, 0.0);
        let rumbles = app.world_mut().resource_mut::<Messages<GamepadRumbleRequest>>().drain().count();
        assert_eq!((seen(&app, &handle, body), app.world().resource::<SoftRbePool>().kick, rumbles), ((droid_flash_color(1.0), Vec3::splat(hit_pulse_scale(1.0))), 0.2, 0), "t = 0; kick is not written by this system");
        flash_step(&mut app, FLASH_SECS);
        assert_eq!(seen(&app, &handle, body), (DROID_COLOR, Vec3::splat(1.0)), "restored after FLASH_SECS");
        flash_step(&mut app, 0.05);
        assert_eq!(seen(&app, &handle, body), (DROID_COLOR, Vec3::ONE), "a miss");
        let (mut dead, handle, body) = flash_app();
        dead.world_mut().resource_mut::<DroidState>().taken = HEALTH;
        dead.world_mut().resource_mut::<SoftRbePool>().kick = 0.2;
        flash_step(&mut dead, 0.0);
        let rumbles = dead.world_mut().resource_mut::<Messages<GamepadRumbleRequest>>().drain().count();
        assert_eq!((seen(&dead, &handle, body), dead.world().resource::<SoftRbePool>().kick, rumbles), ((DROID_COLOR, Vec3::ONE), 0.2, 0), "a rise to HEALTH never tints");
    }

    #[test]
    fn respawn_tell_droid_1_pillar_rises_in_the_last_tell_secs_and_hides_on_respawn() {
        let (hw, onset) = (PlaceId::Heartwood, PREDATOR_RESPAWN_SECS - PREDATOR_TELL_SECS);
        assert_eq!(droid_rise_tell(hw, HEALTH, onset), Some(0.0), "onset at 28.5 s");
        assert_eq!(droid_rise_tell(hw, HEALTH, onset - 0.1), None, "hidden at 28.4 s");
        assert_eq!(droid_rise_tell(hw, HEALTH - HIT, onset + 1.0), None, "hidden while alive");
        assert_eq!(droid_rise_tell(PlaceId::Depths, HEALTH, onset + 1.0), None, "never in Depths");
        assert_eq!(droid_rise_tell(PlaceId::Sanctuary, HEALTH, onset + 1.0), None, "never in Sanctuary");
        let (low, high) = (droid_rise_tell_transform(0.2), droid_rise_tell_transform(0.8));
        assert!(high.scale.y > low.scale.y && high.translation.y > low.translation.y, "it rises");
        let base = |t: Transform| t.translation.y - RISE_TELL_HEIGHT * t.scale.y * 0.5;
        assert!(base(low).abs() < 1e-5 && base(high).abs() < 1e-5, "grows from the ground");
        assert_eq!((high.translation.x, high.translation.z), (DROID_HOME[0], DROID_HOME[1]));

        fn step_down(time: Res<Time>, mut state: ResMut<DroidState>) { down_step(&mut state, time.delta_secs()); }
        let mut app = App::new();
        app.insert_resource(Time::<()>::default())
            .insert_resource(HexTravelState { current: PlaceId::Heartwood })
            .init_resource::<DroidState>()
            .add_systems(Update, (step_down, droid_rise_tell_show).chain());
        let pillar = app.world_mut().spawn((Transform::default(), Visibility::Hidden, DroidRiseTell)).id();
        let mut tick = |app: &mut App, secs: f32| {
            app.world_mut().resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f32(secs));
            app.update();
            *app.world().get::<Visibility>(pillar).unwrap()
        };
        assert_eq!(tick(&mut app, 40.0), Visibility::Hidden, "hidden while up");
        app.world_mut().resource_mut::<DroidState>().taken = HEALTH;
        assert_eq!(tick(&mut app, PREDATOR_RESPAWN_SECS - PREDATOR_TELL_SECS - 0.1), Visibility::Hidden, "hidden mid-down");
        assert_eq!(tick(&mut app, 0.5), Visibility::Visible, "visible in Heartwood after onset");
        let at = *app.world().get::<Transform>(pillar).unwrap();
        let rise = { let s = app.world().resource::<DroidState>(); droid_rise_tell(hw, s.taken, s.down_secs).unwrap() };
        let want = droid_rise_tell_transform(rise);
        assert!((at.translation.x - DROID_HOME[0]).abs() < 1e-4 && (at.translation.z - DROID_HOME[1]).abs() < 1e-4, "xz is DROID_HOME");
        assert!((at.scale.y - want.scale.y).abs() < 1e-4 && (at.translation.y - want.translation.y).abs() < 1e-4, "scale and height follow the rise");
        assert!((at.translation.y - RISE_TELL_HEIGHT * at.scale.y * 0.5).abs() < 1e-4, "grows from the ground");
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Depths;
        assert_eq!(tick(&mut app, 0.1), Visibility::Hidden, "hidden in Depths");
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Heartwood;
        assert_eq!(tick(&mut app, 0.1), Visibility::Visible);
        assert_eq!(tick(&mut app, 1.0), Visibility::Hidden, "hidden on the fire frame");
        let s = app.world().resource::<DroidState>();
        assert!(s.taken == 0 && s.down_secs == 0.0);
    }

    #[test]
    fn cleared_state_droid_1_disc_shows_while_down_and_hands_off_to_the_rise_tell() {
        use bevy::ecs::system::RunSystemOnce;
        let (hw, onset) = (PlaceId::Heartwood, PREDATOR_RESPAWN_SECS - PREDATOR_TELL_SECS);
        assert!(!droid_cleared(hw, 0, 5.0) && !droid_cleared(hw, HEALTH - HIT, 5.0), "false while the sentry is alive");
        assert!(droid_cleared(hw, HEALTH, 0.0) && droid_cleared(hw, HEALTH, 10.0) && droid_cleared(hw, HEALTH, onset - 0.01), "true mid-down in Heartwood");
        assert!(!droid_cleared(hw, HEALTH, onset) && droid_rise_tell(hw, HEALTH, onset).is_some(), "at onset the rise tell takes over");
        for place in [hw, PlaceId::Depths, PlaceId::Sanctuary] {
            for (d, taken) in (0..=640).flat_map(|i| [(i as f32 * 0.05, HEALTH - HIT), (i as f32 * 0.05, HEALTH)]) {
                assert!(!(droid_cleared(place, taken, d) && droid_rise_tell(place, taken, d).is_some()), "{place:?} overlap at {d} s");
            }
        }
        assert!(!droid_cleared(PlaceId::Depths, HEALTH, 1.0) && !droid_cleared(PlaceId::Sanctuary, HEALTH, 1.0), "never in Depths or Sanctuary");
        assert!(!droid_cleared(hw, 0, 0.0), "false on the fire frame");

        fn step_down(time: Res<Time>, mut state: ResMut<DroidState>) { down_step(&mut state, time.delta_secs()); }
        let mut app = App::new();
        app.insert_resource(Time::<()>::default())
            .insert_resource(HexTravelState { current: PlaceId::Heartwood })
            .init_resource::<DroidState>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_systems(Update, (step_down, droid_cleared_show).chain());
        app.world_mut().run_system_once(spawn_droid).unwrap();
        let disc = app.world_mut().query_filtered::<Entity, With<DroidClearedTell>>().iter(app.world()).next().unwrap();
        let at = *app.world().get::<Transform>(disc).unwrap();
        assert!((at.translation.x - DROID_HOME[0]).abs() < 1e-4 && (at.translation.z - DROID_HOME[1]).abs() < 1e-4, "xz is DROID_HOME");
        let mut tick = |app: &mut App, secs: f32| {
            app.world_mut().resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f32(secs));
            app.update();
            *app.world().get::<Visibility>(disc).unwrap()
        };
        assert_eq!(tick(&mut app, 40.0), Visibility::Hidden, "hidden while up");
        app.world_mut().resource_mut::<DroidState>().taken = HEALTH;
        assert_eq!(tick(&mut app, 10.0), Visibility::Visible, "visible mid-down");
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary;
        assert_eq!(tick(&mut app, 0.0), Visibility::Hidden, "hidden in Sanctuary");
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Depths;
        assert_eq!(tick(&mut app, 0.0), Visibility::Hidden, "hidden in Depths");
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Heartwood;
        assert_eq!(tick(&mut app, 0.0), Visibility::Visible, "visible again in Heartwood");
        assert_eq!(tick(&mut app, onset - 10.0), Visibility::Hidden, "hidden at onset");
        assert_eq!(tick(&mut app, PREDATOR_TELL_SECS), Visibility::Hidden, "hidden after respawn");
        let s = app.world().resource::<DroidState>();
        assert!(s.taken == 0 && s.down_secs == 0.0);
    }
    /// SENTRY-FIGHT-1 SF1-R1 — the one reach the care prompt reads: the Prowler's or the living Sentry's, nothing elsewhere or once the Sentry is down.
    #[test]
    fn sf1_r1_any_foe_in_reach_counts_the_sentry_and_the_prowler() {
        use crate::combat_core::{CombatState, PREDATOR_HOME, REACH};
        let (up, down, c) = (DroidState::default(), DroidState { taken: HEALTH, ..Default::default() }, CombatState::default());
        let at = |place, d: Option<&DroidState>, x: f32, z: f32| any_foe_in_reach(place, &c, d, x, z);
        assert!(at(PlaceId::Heartwood, Some(&up), DROID_HOME[0], DROID_HOME[1]), "the Sentry's reach");
        assert!(at(PlaceId::Heartwood, Some(&up), PREDATOR_HOME[0], PREDATOR_HOME[1]), "the Prowler's reach still counts");
        assert!(!at(PlaceId::Heartwood, Some(&up), DROID_HOME[0] + DROID_REACH + 1e-3, DROID_HOME[1]), "just outside both");
        assert!(!at(PlaceId::Heartwood, Some(&down), DROID_HOME[0], DROID_HOME[1]), "a down Sentry has no reach");
        assert!(!at(PlaceId::Heartwood, None, DROID_HOME[0], DROID_HOME[1]), "no droid state: only the Prowler counts");
        assert!(!at(PlaceId::Sanctuary, Some(&up), DROID_HOME[0], DROID_HOME[1]), "not in the yard");
        assert_eq!(DROID_REACH, REACH, "the same reach as the Prowler");
    }
}
