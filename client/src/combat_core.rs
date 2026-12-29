//! COMBAT-CORE-1 — offline PvE: `predator_present` gates the Heartwood Teeth run;
//! Sanctuary practice goes through `fight_present`. Health is client-local.
//! No PvP, no kill XP. Named finds are the loot. Online stays grey.

use bevy::input::gamepad::GamepadRumbleRequest;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use shared::heartwood_lamp::HEARTWOOD_BATH_RETURN;
use shared::hex_travel::PlaceId;
use shared::temper::Standing;

use crate::coop_voice::VoiceYard;
use crate::feel_move::{buffer_alive, USE_BUFFER_SECS};
use crate::first_harvest_epiphany::{CalmQueue, FirstHarvestEpiphany};
use crate::loot_drops::{find_ready, load_finds, save_finds, FoundFinds};
use crate::first_session_guidance::FirstSessionGuidance;
use crate::harvest_feel::{rumble_harvest, SoftRbePool};
use crate::hex_travel::{places_plate_open, HexTravelState, PlacesPlate};
use crate::hud_anchor_registry::action_bar_prompts_showing;
use crate::hud_edit_mode::HudEditMode;
use crate::human_inventory::HumanInventory;
use crate::human_presence::SoftPresence;
use crate::human_soft_panels::HumanSoftPanels;
use crate::input::{InputMapSet, PlayerInput};
use crate::ledger_bind::LedgerYard;
use crate::lived_hour_bind::LivedHourBind;
use crate::mercy_harvest_nodes::{CareCycleOffer, NearbyMercyNode, HARVEST_REACH};
use crate::rbe_allocate_choice::RbeAllocateChoice;
use crate::skill_xp::{level_up_line, SkillXp, COMBAT};
use crate::soft_play_bindings::{FIRE, FIRE_PAD};
use crate::title_screen::{HouseLabel, LaunchDoor};
use crate::difficulty::{cue_line, enemy_hit, hides_cues, tell_onset, AreaDifficulty, DifficultyTier};
use crate::run_ledger::{premium_paid, RunLedger, RunRow, SKILL_PREMIUM_LIVE};
use crate::wellsworn::STAVEHOLD_GATE_SPOT;
use shared::peace_audio::{audio_output_safe, STING_ASSET};
/// COMBAT-FEEL-SFX-1 — the landed-hit thud (Kenney Impact Sounds, CC0), distinct from the sting.
pub const HIT_ASSET: &str = "audio/combat_hit.ogg";
/// The hit file peaks at -4.0 dBFS; x0.05 (-26 dB) keeps it under the sting's -27.7 dBFS.
pub const HIT_GAIN: f32 = 0.05;
pub const FIND_ASSET: &str = "audio/find_pickup.ogg";
pub const FIND_GAIN: f32 = 0.05; // peak −14.6 dBFS; same ceiling as hit
pub const SWING_ASSET: &str = "audio/combat_swing.ogg";
pub const SWING_GAIN: f32 = 0.8; // file peak −28.5 dBFS; x0.8 stays under −27.7

pub const PREDATOR_NAME: &str = "Heartwood Prowler";
/// FIRST-FIGHT-SIGNPOST-1 [VETO] — the yard (Sanctuary) foe's short name: the canon creature (WORLD_BIBLE.md:91) without "Heartwood".
pub const YARD_FOE_NAME: &str = "Prowler";
/// The foe's player-facing name at a place: the short name in the yard, the full canon name elsewhere.
pub fn foe_name(place: PlaceId) -> &'static str {
    if place == PlaceId::Sanctuary { YARD_FOE_NAME } else { PREDATOR_NAME }
}
pub const HEALTH: u32 = 200; // player and predator pools, per CUT A1
/// COMBAT_AND_PVP.md:435/:676 — the basic player strike lands 8 (predator and droid alike). Gear adds on top; no tier scaling.
pub const HIT: u32 = 8;
/// COMBAT_AND_PVP.md:486/:678 — Predator lunge hits 15, before `enemy_hit` tier scaling and Plate. Period is now 1.5 s per COMBAT-FAIR-1.
pub const LUNGE_HIT: u32 = 15;
pub const LUNGE_SECS: f32 = 1.5;
pub const REACH: f32 = HARVEST_REACH; // both sides reuse the harvest reach
/// HIT-XP-1 — what one plain strike pays on the full 200 pool: its share of the Prowler's worth (hit_xp.rs), 10 as before.
pub const XP_PER_LANDED_HIT: u32 = crate::hit_xp::base_hit_xp(HIT, HEALTH, crate::hit_xp::foe_worth(HEALTH));
/// Teeth band: past the lamp, pond, Wards and threshold node, inside PLAY_HALF.
pub const PREDATOR_HOME: [f32; 2] = [-18.0, -18.0];
/// COMBAT-REACH-1 — the Sanctuary practice fight, south of the Stavehold gate on the Contested side.
pub const STAVEHOLD_FIGHT_HOME: [f32; 2] = [0.0, -17.0];
// CL-R1: clear of the gate by REACH + SPOT_REACH (2.0, wellsworn.rs:27), and the ring plus margins fit the yard.
const _: () = assert!(STAVEHOLD_GATE_SPOT[1] - STAVEHOLD_FIGHT_HOME[1] > REACH + 2.0);
const _: () = assert!(-STAVEHOLD_FIGHT_HOME[1] + REACH + crate::grazer::RING_MARGIN + crate::grazer::EDGE_MARGIN < crate::terrain::PLAY_HALF);
/// Defeat wakes here: the dry-Lip return of heartwood_lip.rs:213, rebuilt locally.
pub const HEARTWOOD_ENTRANCE: [f32; 2] = HEARTWOOD_BATH_RETURN;
const STAND_HEIGHT: f32 = 0.90; // copy of private heartwood_lip.rs:31
/// FEEL-PASS-1 — how long a combat cue holds the pulse strip (skill_xp level-up uses 4.2 s).
const CUE_SECS: f64 = 4.2;
/// PREDATOR-RESPAWN-1 — council-set, playtest-tunable delay after a kill. Sherif may veto.
pub const PREDATOR_RESPAWN_SECS: f32 = 30.0;

/// Damage taken so far; health is `HEALTH - taken`. Client-local.
#[derive(Resource, Debug, Default)]
pub struct CombatState {
    pub player_taken: u32,
    pub predator_taken: u32,
    pub lunge_timer: f32,
    /// Set by `predator_respawn`; pays like a first life now that the COMBAT-XP-PACE-1 daily cap governs XP.
    pub respawned: bool,
    /// ENEMY-DROID-1 — allowed strikes run so far (wrapping); droid.rs reads a rise.
    pub strikes: u32,
    /// Seconds the predator has been down; reset to 0 while alive. Only writer: `predator_respawn`.
    pub down_secs: f32,
    /// COMBAT-FEEL-LOOK-1 — landed lunges so far (wrapping); `hit_flash` kicks on a rise.
    pub hurt: u32,
    /// COMBAT-CORE-2a — seconds of Plate left; up while > 0. Armed by key 2, decays in `predator_lunge`.
    pub plate_secs: f32,
    /// COMBAT-CORE-2a — Plate already armed this lunge; clears on the timer wrap or reset and in `reseat_at`.
    pub plate_armed: bool,
    /// BULWARK-WALL-1 — seconds of Wall left; up while > 0. Raised by key 3, decays in `droid::walled_shot_step`.
    pub wall_secs: f32,
    /// BULWARK-WALL-1 — a Wall was raised this droid shot; clears on the shot wrap and in `reseat_at`.
    pub wall_armed: bool,
    /// BULWARK-WALL-1 — where the Wall stands (x, z).
    pub wall_at: [f32; 2],
    /// BULWARK-WALL-1 — the droid's shot tell is up this frame. Only writer: `droid::walled_shot_step`.
    pub droid_tell: bool,
    /// HIT-XP-1 — the hit XP book (per-foe cap, minute soft cap) and the clock combat_fire stamps before a hit (0 in the pure helpers).
    pub hit_xp: crate::hit_xp::HitXpBook,
    pub hit_clock: f64,
    pub strike_terms: Option<(bool, bool, bool, bool)>, // COMBAT-FAIR-1: grab, plate, ui, prompts; None stays open
    /// CLASS-KIT-1 - an allocate, voice, ledger, satchel or realm panel is open, so the digit keys belong to it. Written by combat_fire (not gate), read by class_kits::kit_keys.
    pub digits_blocked: bool,
    /// COMBAT-PACE-1 — how many internal points of `predator_taken` make one shown point of the Prowler's toughness.
    /// 0 reads as 1 (the full 200 pool). Written only by `combat_fire`, from the tier.
    pub pool_div: u32,
}

/// COMBAT-PACE-1 — Sheltered and Steady Prowler toughness is HEALTH / 2 = 100 (13 plain hits instead of 25). Sworn and Unbroken keep 200.
/// `predator_taken` stays in the 200 space, so every "down" test still reads HEALTH; only damage and the shown numbers divide.
/// Council default, playtest-tunable; Sherif may veto.
pub const PREDATOR_LIGHT_DIV: u32 = 2;
pub const fn pool_div_for(tier: DifficultyTier) -> u32 { if hides_cues(tier) { 1 } else { PREDATOR_LIGHT_DIV } }
impl CombatState {
    pub fn div(&self) -> u32 { self.pool_div.max(1) }
    /// The Prowler's toughness as shown: left and total, e.g. (92, 100).
    pub fn shown_pool(&self) -> (u32, u32) { (HEALTH.saturating_sub(self.predator_taken).div_ceil(self.div()), HEALTH / self.div()) }
}

/// COMBAT-CORE-2a — COMBAT_AND_PVP.md:456 "Plate, 3 s, incoming damage reduced by 30%".
pub const PLATE_SECS: f32 = 3.0;
/// COMBAT-CORE-2a — a lunge under Plate: ×0.7, integer half-up like `enemy_hit` (15→11, 17→12).
pub fn plate_hit(hit: u32) -> u32 { shared::sim_step::plate_hit(hit) }
/// COMBAT-CORE-2a — the equipped owned find carries the Shell ward.
pub fn shell_equipped(finds: Option<&FoundFinds>) -> bool { finds.and_then(FoundFinds::equipped_find).is_some_and(|f| f.ward == Some(shared::temper::WardKind::Shell)) }
/// CLASS-KIT-1 (Sherif Q4 c) — the class decides the kit; a find never grants one (the Shell once granted Bulwark, CLASS-KIT-EQUIP-1).
/// The Shell now adds power inside a kit that has Plate (class_kits::shell_plate_bonus).
pub fn equipped_kit(class: shared::persona::ClassChoice) -> Option<shared::persona::ClassKit> { crate::class_kits::live_kit(class) }
/// COMBAT-CORE-2a — key 2 raises Plate only inside the visible tell, once per lunge, never while it is up. True when it armed.
/// BULWARK-PLATE-DROID-1 — the droid's visible shot tell (`droid_tell`) arms it too, like `wall_raise`; the 3 s Plate outlasts the 0.5 s tell.
pub fn plate_arm(combat: &mut CombatState, reach: bool, shell: bool) -> bool {
    let tell = tell_visible(combat.lunge_timer, reach) || combat.droid_tell;
    shared::sim_step::try_arm_plate(&mut combat.plate_secs, &mut combat.plate_armed, tell, shell)
}
/// BULWARK-WALL-1 — COMBAT_AND_PVP.md:456 "Wall, 4 m, 4 s, blocks shots".
pub const WALL_SECS: f32 = 4.0;
/// BULWARK-WALL-1 — the Wall's width; it shelters within half of it. COUNCIL CHOICE (t2570u).
pub const WALL_M: f32 = 4.0;
/// BULWARK-WALL-1 — key 3 raises a Wall where the player stands, only inside the droid's visible tell, once per shot, never while one stands. True when raised.
pub fn wall_raise(combat: &mut CombatState, at: [f32; 2]) -> bool {
    shared::sim_step::try_raise_wall(&mut combat.wall_secs, &mut combat.wall_armed, &mut combat.wall_at, combat.droid_tell, at)
}
/// BULWARK-WALL-1 — a standing Wall blocks a shot on a player within `WALL_M / 2` of it.
pub fn wall_blocks(combat: &CombatState, at: Option<Vec3>) -> bool {
    combat.wall_secs > 0.0 && at.is_some_and(|p| Vec2::new(p.x, p.z).distance(Vec2::from_array(combat.wall_at)) <= WALL_M / 2.0)
}

#[derive(Component)]
pub struct Predator;

/// COMBAT_AND_PVP.md:433: every damaging ability telegraphs for at least 0.35 s.
pub const LUNGE_TELL_SECS: f32 = 0.35;
/// LUNGE-TELL-1 — ground ring of dots at the lunge reach (stripes or dots, colour is an extra).
pub const LUNGE_TELL_DOTS: usize = 20;
/// Radius and height of one ground disc.
pub const LUNGE_TELL_DOT_RADIUS: f32 = 0.12;
pub const LUNGE_TELL_DOT_HEIGHT: f32 = 0.02;
/// Ground y: the capsule foot is y 0 (Capsule3d::new(0.35, 0.9) at y 0.8, :492/:494),
/// plus the heartwood_lip.rs:203 lift.
pub const LUNGE_TELL_LIFT: f32 = 0.01;
/// RING-COLOR-CONST-1 — neutral colour of the lunge-tell ground ring (combat dots and droid).
pub const LUNGE_TELL_COLOR: Color = Color::srgb(0.86, 0.85, 0.82);

/// LUNGE-TELL-1 — one ground dot of the lunge telegraph.
#[derive(Component)]
pub struct LungeTell;

/// The tell is up for the last `LUNGE_TELL_SECS` before each lunge, only while in reach.
pub fn tell_visible(lunge_timer: f32, reach: bool) -> bool {
    reach && lunge_timer >= LUNGE_SECS - LUNGE_TELL_SECS
}

/// TELL-CADENCE-1 — armed from the first tell onset after entering reach until reach is lost; true once per entry.
pub fn tell_arm(armed: &mut bool, reach: bool, tell: bool) -> bool {
    tell_onset(armed, reach && (*armed || tell))
}

/// Dot i sits at angle TAU*i/N, radius `REACH`, around `PREDATOR_HOME`, at the ground lift; `home_shift` moves it to the live `fight_home(place)` (STAVEHOLD_FIGHT_HOME in Sanctuary).
pub fn lunge_tell_ring() -> [Vec3; LUNGE_TELL_DOTS] {
    std::array::from_fn(|i| {
        let a = std::f32::consts::TAU * i as f32 / LUNGE_TELL_DOTS as f32;
        let [hx, hz] = PREDATOR_HOME;
        Vec3::new(hx + REACH * a.cos(), LUNGE_TELL_LIFT, hz + REACH * a.sin())
    })
}

/// RESPAWN-TELL-1 — the last stretch of the down clock, when the creature rises from the Place.
pub const PREDATOR_TELL_SECS: f32 = 1.5;
/// A ground pillar at `PREDATOR_HOME`: full height when the predator returns; `home_shift` moves it to the live `fight_home(place)` (STAVEHOLD_FIGHT_HOME in Sanctuary).
pub const RISE_TELL_RADIUS: f32 = 0.45;
pub const RISE_TELL_HEIGHT: f32 = 1.7;

/// The rising pillar at `PREDATOR_HOME`; `home_shift` moves it to the live `fight_home(place)` (STAVEHOLD_FIGHT_HOME in Sanctuary).
#[derive(Component)]
pub struct RiseTell;

/// Rise fraction (0..=1) while the tell shows: where `fight_present` (Heartwood, Sanctuary), predator down, last `PREDATOR_TELL_SECS`.
pub fn rise_tell(place: PlaceId, predator_taken: u32, down_secs: f32) -> Option<f32> {
    let onset = PREDATOR_RESPAWN_SECS - PREDATOR_TELL_SECS;
    (fight_present(place) && predator_taken >= HEALTH && down_secs >= onset)
        .then(|| ((down_secs - onset) / PREDATOR_TELL_SECS).clamp(0.0, 1.0))
}
/// CLEARED-STATE-1 — Heartwood reads cleared while the predator is down, until the rise tell takes over.
pub fn cleared(place: PlaceId, predator_taken: u32, down_secs: f32) -> bool {
    fight_present(place) && predator_taken >= HEALTH && down_secs < PREDATOR_RESPAWN_SECS - PREDATOR_TELL_SECS
}
#[derive(Component)]
pub struct ClearedTell;

/// The pillar grows up out of the ground: base pinned at y 0, height scales with the rise.
pub fn rise_tell_transform(rise: f32) -> Transform {
    let h = rise.clamp(0.01, 1.0);
    let [x, z] = PREDATOR_HOME;
    Transform::from_xyz(x, RISE_TELL_HEIGHT * h * 0.5, z).with_scale(Vec3::new(1.0, h, 1.0))
}

/// HIT-JUICE-1 — the Predator's base colour (spawn_predator); a flash always restores to it exactly.
pub const PREDATOR_COLOR: Color = Color::srgb(0.81, 0.62, 0.55);
/// HIT-JUICE-1 — neutral warm white the Predator tints toward on a landed hit.
pub const FLASH_COLOR: Color = Color::srgb(1.0, 0.96, 0.9);
/// READ-FIX-SANCTUARY-TELLS-1 — Sanctuary-only body, flash and ring: same hue, lower value, to clear the 3.0 floor on the light Sanctuary fog and sky (council default; a veto reverts to the globals above).
/// FIRST-FIGHT-SIGNPOST-1 — the body is a deep royal purple, not the old near-black brown (ART_BIBLE: no brown in the yard). On the
/// Sanctuary fog and sky it reads 9.08 and 7.39 (floor 3.0); the hit flash reads 2.31 against it (floor 2.179).
pub const SANCTUARY_PREDATOR_COLOR: Color = Color::srgb(0.22, 0.06, 0.34);
pub const SANCTUARY_FLASH_COLOR: Color = Color::srgb(0.38, 0.36, 0.33);
pub const SANCTUARY_LUNGE_TELL_COLOR: Color = Color::srgb(0.36, 0.35, 0.32);
/// The flash is over by this many seconds after the hit.
pub const FLASH_SECS: f32 = 0.10;
/// Camera kick on a landed hit and on the kill. Both stay under the contest win's 1.0.
pub const HIT_KICK: f32 = 0.35;
pub const KILL_KICK: f32 = 0.6;

/// 1.0 at the hit, easing out to 0.0 at `FLASH_SECS`; never rises with `t`.
pub fn flash_strength(t: f32) -> f32 {
    let left = (1.0 - t.max(0.0) / FLASH_SECS).max(0.0);
    left * left
}

/// The kill kicks harder than a plain hit.
pub fn hit_kick(kill: bool) -> f32 {
    [HIT_KICK, KILL_KICK][usize::from(kill)]
}

/// The Predator colour at flash `strength`; 0 is `PREDATOR_COLOR` exactly.
pub fn flash_color(strength: f32) -> Color {
    if strength <= 0.0 {
        PREDATOR_COLOR
    } else {
        PREDATOR_COLOR.mix(&FLASH_COLOR, strength.min(1.0))
    }
}

/// READ-FIX-SANCTUARY-TELLS-1 — (body, flash, ring) for `place`: the Sanctuary tints there, the globals elsewhere.
pub fn tell_colors(place: PlaceId) -> (Color, Color, Color) {
    if place == PlaceId::Sanctuary { (SANCTUARY_PREDATOR_COLOR, SANCTUARY_FLASH_COLOR, SANCTUARY_LUNGE_TELL_COLOR) } else { (PREDATOR_COLOR, FLASH_COLOR, LUNGE_TELL_COLOR) }
}

/// READ-FIX-SANCTUARY-TELLS-1 — `flash_color` on the place's base; identical to it off Sanctuary.
pub fn flash_color_at(place: PlaceId, strength: f32) -> Color {
    let (body, flash, _) = tell_colors(place);
    if strength <= 0.0 { body } else { body.mix(&flash, strength.min(1.0)) }
}

/// HIT-FLASH-SHAPE-1 — peak extra Predator scale at flash strength 1 (visual only).
pub const HIT_PULSE_PEAK: f32 = 0.12;
/// HIT-FLASH-SHAPE-1 — Predator scale at flash `strength`; exactly 1.0 at 0, below 0 or NaN.
pub fn hit_pulse_scale(strength: f32) -> f32 {
    if strength > 0.0 {
        1.0 + HIT_PULSE_PEAK * strength.min(1.0)
    } else {
        1.0
    }
}

/// COMBAT-FEEL-1 — one held strike, the feel_move.rs:38-123 shape. Times are `Time<Fixed>` elapsed.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct StrikeBuffer {
    /// Fixed-clock seconds the held strike stays live until (inclusive, `buffer_alive`).
    pub until: Option<f64>,
    /// Sticky: set on a fixed tick when the held strike comes into reach; consumed once in Update.
    pub fire: bool,
}

/// `mouse_look_grab_eligible` terms (human_presence.rs:1972) without `mouse_look`.
pub fn fire_grab_terms(in_yard: bool, settings_open: bool, hud_edit: bool, focused: bool) -> bool {
    in_yard && !settings_open && !hud_edit && focused
}

/// `prompts` = CareStrip or CarePrompt showing (COMBAT_AND_PVP.md:534).
pub fn fire_allowed(grab: bool, plate_open: bool, ui_busy: bool, prompts: bool) -> bool {
    grab && !plate_open && !ui_busy && !prompts
}
/// FIRST-FIGHT-SIGNPOST-1 — councils' default (a), pending Sherif: with the foe in reach, the strike works even while a tend prompt shows.
/// This flips COMBAT_AND_PVP.md:534 ("While they show, the fire key does nothing") for that case only. Set false to restore the old rule.
pub const STRIKE_OVER_PROMPT: bool = true;
/// The prompts term the strike gates read: a showing tend prompt stops the strike unless the foe is in reach and STRIKE_OVER_PROMPT is on.
pub fn prompts_block(prompts: bool, foe_in_reach: bool) -> bool {
    prompts && !(STRIKE_OVER_PROMPT && foe_in_reach)
}
/// COMBAT-FAIR-1 — one formula for the six gates. The lunge and the shot read the same sample.
pub fn strike_gates(grab: bool, plate_open: bool, ui_busy: bool, prompts: bool) -> bool {
    fire_allowed(grab, plate_open, ui_busy, prompts)
}

/// SKILL-KEYS-1 — the digit path only: true when no digit-reading panel is open (INPUT_CANON K1).
pub fn skill_gate_allows(allocate: bool, voice: bool, ledger: bool, satchel: bool, realm: bool) -> bool {
    !(allocate || voice || ledger || satchel || realm)
}

/// SKILL-KEYS-1 — only slot 0 (key 1) is the strike. Slot 1 (key 2) is Plate, slot 2 (key 3) is Wall; slot 3 does nothing yet.
pub fn slot_strikes(slot: Option<u32>) -> bool {
    slot == Some(0)
}

/// ABILITY-TOOLTIP-1 — tooltip text for an ability slot. STRIKE-HINT-1: slot 0 is council wording (Sherif may veto), shown first on the AbilityTip slab.
/// ABILITY-TOOLTIP-SHOW-1 A1 — slot 1 (Plate) and slot 2 (Wall, BULWARK-WALL-TIP-1) are COMBAT_AND_PVP.md:456 verbatim, shown on the AbilityTip slab. Slot 3 gets none.
pub fn slot_tooltip(slot: u32) -> Option<String> {
    if slot == 1 { return Some("Plate, 3 s, incoming damage reduced by 30%.".into()); }
    if slot == 2 { return Some("Wall, 4 m, 4 s, blocks shots.".into()); }
    slot_strikes(Some(slot)).then(|| "Strike: click, trigger or 1".into())
}

/// One strike decision per frame: LMB/pad as before, or key 1 while no panel is open.
pub fn strike_pressed(fire: bool, slot: Option<u32>, gate: bool) -> bool {
    fire || (slot_strikes(slot) && gate)
}

/// Heartwood-run gate only; Sanctuary practice uses `fight_present`, not this.
pub fn predator_present(place: PlaceId) -> bool {
    place == PlaceId::Heartwood
}

/// COMBAT-REACH-1 — the fight lives in Heartwood plus the Sanctuary practice fight (no book); homes, shift and clears.
pub fn fight_present(place: PlaceId) -> bool { place == PlaceId::Heartwood || place == PlaceId::Sanctuary }
pub fn fight_home(place: PlaceId) -> [f32; 2] { if place == PlaceId::Sanctuary { STAVEHOLD_FIGHT_HOME } else { PREDATOR_HOME } }
pub fn home_shift(place: PlaceId) -> Vec3 { let ([hx, hz], [px, pz]) = (fight_home(place), PREDATOR_HOME); Vec3::new(hx - px, 0.0, hz - pz) }
pub fn clears_area(place: PlaceId) -> bool { place != PlaceId::Sanctuary } // Sanctuary clears on entry

pub fn in_reach(place: PlaceId, combat: &CombatState, x: f32, z: f32) -> bool {
    shared::sim_step::in_reach_2d(fight_present(place), combat.predator_taken, HEALTH, REACH, [x, z], fight_home(place))
}
/// STRIKE-FACING-1 — "aimed at a body in front of you" (COMBAT_AND_PVP.md:435): the target sits inside ±60° of the body's +Z
/// (cos 60° = 0.5). No body yaw, or within 0.1 m of the target, fails open. Only the strike reads it: never in_reach, Plate or the lunge.
pub fn facing_ok(body_fwd: Option<Vec3>, player: Vec3, target: [f32; 2]) -> bool {
    shared::sim_step::facing_ok_2d(body_fwd.map(|f| [f.x, f.y, f.z]), [player.x, player.y, player.z], target)
}
/// COMBAT-SIGNPOST-1 — arrival at the fight home, predator up or down (not `in_reach`).
pub fn at_fight_home(place: PlaceId, x: f32, z: f32) -> bool { fight_present(place) && Vec2::new(x, z).distance(Vec2::from_array(fight_home(place))) <= REACH }

/// COMBAT-FEEL-1 — fixed tick: only expires the held strike or, in reach, sets the sticky pulse.
pub fn strike_buffer_tick(buf: &mut StrikeBuffer, now: f64, reach: bool) {
    match buf.until.map(|until| buffer_alive(until, now)) {
        Some(false) => buf.until = None,
        Some(true) if reach => (buf.fire, buf.until) = (true, None),
        _ => {}
    }
}

/// COMBAT-FEEL-1 — one frame: the fixed `ticks` (time, reach) that ran, then the Update step at fixed `now`.
/// True means run the existing hit path once; an edge and a pulse on one frame are one strike.
pub fn strike_buffer_step(
    buf: &mut StrikeBuffer,
    ticks: &[(f64, bool)],
    (press, allowed, gate, reach): (bool, bool, bool, bool),
    now: f64,
) -> bool {
    for &(at, near) in ticks {
        strike_buffer_tick(buf, at, near);
    }
    let pulse = std::mem::take(&mut buf.fire);
    let run = allowed && (press || (pulse && gate && reach));
    if pulse || (press && allowed && reach) {
        buf.until = None; // feel_move.rs:81: an in-reach edge (or a consume) leaves nothing held
    }
    if press && allowed && gate && !reach {
        buf.until = Some(now + USE_BUFFER_SECS);
    }
    run
}

/// A landed hit pays XP by the share of the Prowler it took (HIT-XP-1). The kill itself pays nothing extra.
pub fn land_hit(combat: &mut CombatState, skills: &mut SkillXp, reach: bool) -> bool {
    land_hit_crossing(combat, skills, reach).0
}

/// TOTAL-LEVEL-2 — `land_hit` plus the COMBAT level crossing from `gain`.
pub fn land_hit_crossing(combat: &mut CombatState, skills: &mut SkillXp, reach: bool) -> (bool, Option<u32>) {
    land_hit_on(combat, skills, reach, DifficultyTier::Sheltered)
}

/// DIFFICULTY-REWARDS-1 — `land_hit_crossing` on a tier: only the paid XP scales, the cap still counts hits.
pub fn land_hit_on(combat: &mut CombatState, skills: &mut SkillXp, reach: bool, tier: DifficultyTier) -> (bool, Option<u32>) {
    land_hit_paid(combat, skills, reach, tier, None, None)
}
/// GEAR-SLOT-1 — the equipped owned find's added strike from its standing: Worn +0, Kept +1, Proven +2, Storied +3 (ceiling +3).
/// No slot, no `FoundFinds`, an unowned or unknown name all add 0. Reads `temper`/`seated` and the saved `lift` (LOOT-FIND-TEMPER-1) through `standing_of`; Ward adds 0.
pub fn equipped_strike_bonus(finds: Option<&FoundFinds>) -> u32 {
    match finds.and_then(|ff| ff.equipped_find().map(|f| ff.standing_of(f))) {
        Some(Standing::Kept) => 1,
        Some(Standing::Proven) => 2,
        Some(Standing::Storied) => 3,
        _ => 0,
    }
}
/// RUN-LEDGER-LIVE-1 — `land_hit_on` with the stored best row; pays through `premium_paid` (off: unchanged). GEAR-SLOT-1 adds the slot bonus.
pub fn land_hit_paid(combat: &mut CombatState, skills: &mut SkillXp, reach: bool, tier: DifficultyTier, row: Option<RunRow>, finds: Option<&FoundFinds>) -> (bool, Option<u32>) {
    land_hit_geared(combat, skills, reach, tier, row, (finds, None, None))
}
/// GEAR-FELT-1 + LOOT-PLUS-1 — `land_hit_paid` plus crafted gear and Temper +N fight power.
pub fn land_hit_geared(
    combat: &mut CombatState,
    skills: &mut SkillXp,
    reach: bool,
    tier: DifficultyTier,
    row: Option<RunRow>,
    gear: (Option<&FoundFinds>, Option<&crate::forge::CraftedGear>, Option<&crate::loot_plus::LootPlusState>),
) -> (bool, Option<u32>) {
    let strike_bonus = crate::gear_power::active_strike_bonus_with_plus(gear.0, gear.1, gear.2);
    let pool_div = combat.div();
    let hit_clock = combat.hit_clock;
    let out = shared::sim_step::step_strike(
        &mut combat.predator_taken,
        &mut combat.hit_xp,
        &shared::sim_step::StrikeInput {
            reach,
            target_kind: crate::hit_xp::FoeKind::Hostile,
            strike_bonus,
            pool_div,
            cooldown_remaining: 0.0,
            day_hits_used: skills.combat_day_hits,
            day_hits_cap: crate::skill_xp::COMBAT_PAYING_HITS_PER_DAY,
            now: hit_clock,
        },
    );
    if !out.hit {
        return (false, None);
    }
    if out.paid_hit {
        skills.combat_day_hits += 1;
        (true, skills.gain(COMBAT, premium_paid(tier, out.hit_xp_base, row, SKILL_PREMIUM_LIVE)))
    } else {
        (true, None)
    }
}

/// HIT-XP-1 (Core RETURN 7677214222) — one foe a kit line (the Vaultlance Line lance) hit: its kind, its own foe-life paid count, the
/// line's whole damage on it, and that foe's max and worth. Players, non-hostile creatures and training targets pay 0 through the book.
pub struct LineFoe<'a> { pub kind: crate::hit_xp::FoeKind, pub paid: &'a mut u32, pub dealt: u32, pub max: u32, pub worth: u32 }

/// HIT-XP-1 — a line pays every foe it hit its own share, exactly like a strike: that foe's per-foe cap, the player's minute soft cap,
/// one daily paying hit per foe that pays, and the tier premium. Returns the XP gained and the last level crossed.
pub fn line_hits_paid(book: &mut crate::hit_xp::HitXpBook, skills: &mut SkillXp, foes: &mut [LineFoe], now: f64, tier: DifficultyTier, row: Option<RunRow>) -> (u32, Option<u32>) {
    let (mut gained, mut level) = (0, None);
    for f in foes.iter_mut() {
        if skills.combat_day_hits >= crate::skill_xp::COMBAT_PAYING_HITS_PER_DAY { break; } // COMBAT-XP-PACE-1
        let hit = crate::hit_xp::FoeHit { kind: f.kind, dealt: f.dealt, max: f.max, worth: f.worth, full_regen: false, leashing: false };
        let base = book.pay_on(f.paid, hit, now);
        if base == 0 { continue; }
        skills.combat_day_hits += 1;
        let before = skills.xp[COMBAT];
        if let Some(l) = skills.gain(COMBAT, premium_paid(tier, base, row, SKILL_PREMIUM_LIVE)) { level = Some(l); }
        gained += skills.xp[COMBAT].saturating_sub(before);
    }
    (gained, level)
}

/// KILL-XP-1 — Sherif t3236u ("1b"): a monster kill pays a small bonus on top of its capped hit XP, a tenth of the foe's worth
/// (the Prowler: 12 on the 100 pool, 25 on the 200 pool), through the same tier premium as a hit. Council placeholder for playtest.
pub const KILL_XP_DEN: u32 = 10;
pub const fn kill_bonus_xp(worth: u32) -> u32 { shared::sim_step::kill_bonus_xp(worth) }
/// KILL-XP-1 — the kill bonus, paid once on the blow that downs the foe and only when that blow itself paid hit XP (paid_kill), so the
/// daily cap, the per-foe cap and the 0 for player hits hold for it too. It stays outside the hit book, so the hit caps do not move.
/// Returns the XP gained and the level crossed.
pub fn kill_bonus_paid(skills: &mut SkillXp, paid_kill: bool, worth: u32, tier: DifficultyTier, row: Option<RunRow>) -> (u32, Option<u32>) {
    if !paid_kill { return (0, None); }
    let before = skills.xp[COMBAT];
    let level = skills.gain(COMBAT, premium_paid(tier, kill_bonus_xp(worth), row, SKILL_PREMIUM_LIVE));
    (skills.xp[COMBAT].saturating_sub(before), level)
}
/// KILL-XP-1 — the kill beat with its bonus on the Pulse, e.g. "Prowler is down · +12 kill XP". PROPOSAL for Sherif's veto.
pub fn kill_line(place: PlaceId, bonus: u32) -> String { format!("{} is down · +{bonus} kill XP", foe_name(place)) }
/// KILL-XP-1 — true only for kill_line output, so the kill beat with its bonus passes the clean-yard Pulse hide, as the level line does.
pub fn is_kill_line(line: &str) -> bool {
    line.strip_suffix(" kill XP").and_then(|r| r.rsplit_once(" is down · +")).is_some_and(|(name, n)| !name.is_empty() && n.parse::<u32>().is_ok_and(|n| n > 0))
}

/// COMBAT-JUMP-DODGE-1 — a due shot connects only when the player is grounded.
pub fn ground_shot_connects(grounded: bool) -> bool {
    grounded
}

/// One lunge per 1.5 s in reach (COMBAT-FAIR-1). True when the player is defeated.
/// The clock, tell, and defeat return advance either way; damage is the due wrap only while grounded.
pub fn predator_tick(combat: &mut CombatState, dt: f32, reach: bool, grounded: bool, tier: DifficultyTier) -> bool {
    let plate = combat.plate_secs > 0.0; // COMBAT-CORE-2a: Plate-off (every existing caller) is unchanged
    predator_tick_plated(combat, dt, reach, grounded, tier, plate)
}
/// COMBAT-CORE-2a — `predator_tick` with Plate: a due wrap lands `plate_hit` while `plate`. A wrap or reset ends the lunge's arm.
pub fn predator_tick_plated(combat: &mut CombatState, dt: f32, reach: bool, grounded: bool, tier: DifficultyTier, plate: bool) -> bool {
    shared::sim_step::step_predator_tick(
        &mut combat.player_taken,
        &mut combat.lunge_timer,
        &mut combat.plate_armed,
        dt,
        reach,
        ground_shot_connects(grounded),
        enemy_hit(tier, LUNGE_HIT),
        plate,
    )
}

/// PREDATOR-RESPAWN-1 — one step of the down timer: `(elapsed, fire)`.
/// Fires when `elapsed + dt >= PREDATOR_RESPAWN_SECS`; zero while alive, inert at `dt <= 0`.
pub fn respawn_step(elapsed: f32, dt: f32, down: bool) -> (f32, bool) {
    shared::sim_step::step_respawn(elapsed, dt, down)
}

/// Wake at the entrance at full health. Only presence and health move.
pub fn reseat_on_defeat(combat: &mut CombatState, presence: &mut SoftPresence) {
    reseat_at(PlaceId::Heartwood, combat, presence);
}

/// COMBAT-REACH-1 — a Sanctuary defeat wakes at the Stavehold gate; Heartwood is unchanged.
pub fn reseat_at(place: PlaceId, combat: &mut CombatState, presence: &mut SoftPresence) {
    let [x, z] = if place == PlaceId::Sanctuary { STAVEHOLD_GATE_SPOT } else { HEARTWOOD_ENTRANCE };
    (presence.position, presence.velocity) = (Vec3::new(x, STAND_HEIGHT, z), Vec3::ZERO);
    presence.grounded = true;
    shared::sim_step::step_reseat_combat(
        &mut combat.player_taken,
        &mut combat.lunge_timer,
        &mut combat.plate_secs,
        &mut combat.plate_armed,
        &mut combat.wall_secs,
        &mut combat.wall_armed,
    );
}

/// FEEL-PASS-1 — the line for one FIRE that passed `fire_allowed`. `gained` is the real XP change.
pub fn fire_cue(place: PlaceId, combat: &CombatState, hit: bool, gained: u32) -> Option<String> {
    let ((remaining, total), kill, name) = (combat.shown_pool(), combat.predator_taken >= HEALTH, foe_name(place));
    if hit && kill {
        return Some(format!("{name} is down"));
    }
    if hit {
        let xp = if gained > 0 { format!(" · +{gained} combat XP") } else { String::new() };
        return Some(format!("{name} {remaining} / {total}{xp}"));
    }
    (predator_present(place) && !kill).then(|| format!("Missed {name}"))
}

/// TOTAL-LEVEL-2 — a crossing hit shows the level line; a crossing kill joins it to "is down".
pub fn fire_line(place: PlaceId, combat: &CombatState, hit: bool, gained: u32, level: Option<u32>) -> Option<String> {
    match (hit, level) {
        (true, Some(lvl)) if combat.predator_taken >= HEALTH => {
            Some(format!("{} is down · {}", foe_name(place), level_up_line(COMBAT, lvl)))
        }
        (true, Some(lvl)) => Some(level_up_line(COMBAT, lvl)),
        _ => fire_cue(place, combat, hit, gained),
    }
}

pub fn wake_cue() -> String {
    "You wake at the Heartwood entrance".to_string()
}

/// COMBAT-REACH-1 — the wake line for the place of the defeat.
pub fn wake_cue_at(place: PlaceId) -> String { if place == PlaceId::Sanctuary { "You wake at the Stavehold gate".to_string() } else { wake_cue() } }
/// HURT-READOUT-1 — the player's health on the shared Pulse line, e.g. "You 185 / 200". Council default copy; Sherif may veto.
pub fn hurt_line(player_taken: u32) -> String { format!("You {} / {HEALTH}", HEALTH.saturating_sub(player_taken)) }
/// True only for `hurt_line` output; the wake line ("You wake at …") never matches.
pub fn is_hurt_line(line: &str) -> bool { line.strip_prefix("You ").and_then(|r| r.split_once(" / ")).and_then(|(n, _)| n.parse::<u32>().ok()).is_some_and(|n| n <= HEALTH && hurt_line(HEALTH - n) == line) }
/// The hurt line, only when the Pulse slot is free (idle, or already a hurt line) and never on `hides_cues` tiers.
pub fn hurt_pulse(tier: DifficultyTier, line: &str, until: f64, now: f64, player_taken: u32) -> Option<String> { (!hides_cues(tier) && (until <= now || is_hurt_line(line))).then(|| hurt_line(player_taken)) }

/// Compare before write: an unchanged cue leaves the resource untouched.
pub fn set_pulse(epi: &mut impl std::ops::DerefMut<Target = FirstHarvestEpiphany>, line: String, until: f64) {
    if epi.pulse_line != line || epi.pulse_until != until {
        (epi.pulse_line, epi.pulse_until) = (line, until);
    }
}

/// COMBAT-FEEL-1 — hit-stop seconds by Comfort preset: the Prowler freezes on the hit frame (pose held, flash held at full),
/// then the shove plays out. Reduced motion halves it (a pause is not camera motion). The lunge clock never pauses,
/// so no damage or timing number changes. Council defaults, playtest-tunable; Sherif may veto.
pub fn hit_stop_secs(preset: shared::local_settings::GraphicsPreset, reduced_motion: bool) -> f32 {
    use shared::local_settings::GraphicsPreset as P;
    let base = match preset { P::Mobile => 0.04, P::Low => 0.05, P::Medium => 0.06, P::High | P::Ultra => HIT_STOP_MAX };
    if reduced_motion { base * 0.5 } else { base }
}
/// COMBAT-FEEL-1 — the longest hit-stop on any preset.
pub const HIT_STOP_MAX: f32 = 0.07;
/// COMBAT-FEEL-1 — knock-back metres by Comfort preset; zero under reduced motion. Visual only: reach reads the fight home.
pub fn knock_m(preset: shared::local_settings::GraphicsPreset, reduced_motion: bool) -> f32 {
    use shared::local_settings::GraphicsPreset as P;
    if reduced_motion { return 0.0; }
    match preset { P::Mobile => 0.15, P::Low => 0.20, P::Medium => 0.30, P::High | P::Ultra => 0.35 }
}
/// COMBAT-FEEL-1 — seconds the shove takes to ease back home after the stop.
pub const KNOCK_SECS: f32 = 0.22;
/// COMBAT-FEEL-1 — a counter hit shoves this much further (visual only).
pub const COUNTER_KNOCK_MUL: f32 = 1.6;
/// COMBAT-FEEL-1 — the shove t seconds after the hit: full while stopped, then easing out to 0 at stop + KNOCK_SECS.
pub fn knock_offset(t: f32, stop: f32, knock: f32) -> f32 {
    if !(0.0..stop + KNOCK_SECS).contains(&t) || knock <= 0.0 { return 0.0; }
    if t < stop { return knock; }
    let u = ((t - stop) / KNOCK_SECS).clamp(0.0, 1.0);
    knock * (1.0 - u) * (1.0 - u)
}
/// COMBAT-FEEL-1 — the wind-up pose: over the tell the Prowler crouches (shorter, wider), so the lunge reads before it lands.
pub const WINDUP_SQUASH: f32 = 0.18;
pub fn windup_scale(lunge_timer: f32, reach: bool) -> Vec3 {
    if !tell_visible(lunge_timer, reach) { return Vec3::ONE; }
    let s = ((lunge_timer - (LUNGE_SECS - LUNGE_TELL_SECS)) / LUNGE_TELL_SECS).clamp(0.0, 1.0) * WINDUP_SQUASH;
    Vec3::new(1.0 + 0.5 * s, 1.0 - s, 1.0 + 0.5 * s)
}
/// COMBAT-FEEL-1 — seconds after a dodge in which the next landed strike is a clean counter.
pub const COUNTER_WINDOW_SECS: f32 = 0.9;
/// COMBAT-FEEL-1 — the counter's float word. A new on-screen word: Sherif may veto it (then the effect ships wordless).
pub const COUNTER_WORD: &str = "Counter";
/// COMBAT-FEEL-1 — a dodge: the tell was up last frame and the player either stepped out of reach, or the lunge came due while airborne.
pub fn lunge_dodged(t0: f32, dt: f32, reach_before: bool, reach: bool, grounded: bool) -> bool {
    tell_visible(t0, reach_before) && (!reach || (t0 + dt.max(0.0) >= LUNGE_SECS && !ground_shot_connects(grounded)))
}
/// COMBAT-FEEL-1 — the whiff: a missed swing plays the swing file faster and quieter, so a miss never sounds like a landed swing.
pub const WHIFF_SPEED: f32 = 1.6;
pub const WHIFF_GAIN_MUL: f32 = 0.5;
/// (speed, gain multiplier) for a strike: the full swing on a hit, the whiff on a miss.
pub fn swing_sound(hit: bool) -> (f32, f32) { if hit { (1.0, 1.0) } else { (WHIFF_SPEED, WHIFF_GAIN_MUL) } }
/// COMBAT-FEEL-1 — the hit-stop, shove and counter clock. Written by combat_fire (a hit) and predator_lunge (a dodge).
#[derive(Resource, Default, Debug, Clone, Copy)]
pub struct HitFeel {
    pub at: f64,
    pub stop: f32,
    pub knock: f32,
    pub dir: Vec2,
    pub lean_held: f32,
    pub counter_until: f64,
    pub last_reach: bool,
    pub counters: u32,
}
/// COMBAT-FEEL-1 — (stop, knock) from the Comfort preset and reduced motion; no settings reads as no stop and no shove.
pub fn feel_terms(settings: Option<&crate::local_settings::LocalSettingsState>) -> (f32, f32) {
    settings.map_or((0.0, 0.0), |s| (hit_stop_secs(s.inner.graphics_preset, s.inner.reduced_motion), knock_m(s.inner.graphics_preset, s.inner.reduced_motion)))
}

pub struct CombatCorePlugin;

impl Plugin for CombatCorePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CombatState>()
            .init_resource::<StrikeBuffer>()
            .init_resource::<HitFeel>()
            .init_resource::<FoundFinds>()
            .add_systems(Startup, (load_finds, check_music))
            .add_systems(Update, (show_find, music_bed).after(predator_lunge))
            .add_systems(Startup, spawn_predator)
            .add_systems(Startup, spawn_lunge_tell)
            .add_systems(Startup, (spawn_rise_tell, spawn_cleared_tell, spawn_ability_tip))
            .add_systems(Update, ability_tip_show.after(combat_fire))
            .add_systems(Update, (rise_tell_show, cleared_show).after(predator_respawn))
            .add_systems(Update, (combat_fire, predator_lunge, lunge_tell).chain().after(InputMapSet))
            .add_systems(Update, hit_flash.after(combat_fire).after(predator_lunge))
            .add_systems(Update, predator_respawn.after(combat_fire).before(predator_lunge).before(hit_flash))
            .add_systems(FixedUpdate, hold_strike_buffer);
    }
}

fn spawn_predator(
    mut commands: Commands,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
) {
    commands.spawn((
        Mesh3d(meshes.add(crate::foe_body::prowler_mesh())), // FIRST-FIGHT-SIGNPOST-1: a low-poly prowler, not a capsule
        MeshMaterial3d(materials.add(PREDATOR_COLOR)),
        Transform::from_xyz(PREDATOR_HOME[0], 0.8, PREDATOR_HOME[1]),
        Visibility::Hidden,
        Predator,
        Name::new(PREDATOR_NAME),
    ));
}

/// LUNGE-TELL-1 — 20 hidden discs sharing one mesh and one neutral material.
fn spawn_lunge_tell(
    mut commands: Commands,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
) {
    let mesh = meshes.add(Cylinder::new(LUNGE_TELL_DOT_RADIUS, LUNGE_TELL_DOT_HEIGHT));
    let material = materials.add(StandardMaterial {
        base_color: LUNGE_TELL_COLOR,
        unlit: true,
        ..default()
    });
    for at in lunge_tell_ring() {
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(at),
            Visibility::Hidden,
            LungeTell,
        ));
    }
}

/// RESPAWN-TELL-1 — one hidden pillar at `PREDATOR_HOME`, primitive mesh and colour only; `home_shift` moves it to the live `fight_home(place)` (STAVEHOLD_FIGHT_HOME in Sanctuary).
fn spawn_rise_tell(
    mut commands: Commands,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
) {
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(RISE_TELL_RADIUS, RISE_TELL_HEIGHT))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: PREDATOR_COLOR,
            unlit: true,
            ..default()
        })),
        rise_tell_transform(0.0),
        Visibility::Hidden,
        RiseTell,
    ));
}

/// CLEARED-STATE-1 — one hidden steady disc at `PREDATOR_HOME`, unlit Heartwood amber, no animation; `home_shift` moves it to the live `fight_home(place)` (STAVEHOLD_FIGHT_HOME in Sanctuary).
fn spawn_cleared_tell(mut commands: Commands, (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>)) {
    commands.spawn((
        (Mesh3d(meshes.add(Cylinder::new(RISE_TELL_RADIUS, LUNGE_TELL_DOT_HEIGHT))), MeshMaterial3d(materials.add(StandardMaterial { base_color: crate::climate_plane::HEARTWOOD_AMBER_LAMP, unlit: true, ..default() }))),
        (Transform::from_xyz(PREDATOR_HOME[0], LUNGE_TELL_LIFT, PREDATOR_HOME[1]), Visibility::Hidden, ClearedTell),
    ));
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn combat_fire(
    time: Res<Time>,
    buttons: Option<Res<ButtonInput<MouseButton>>>,
    gamepads: Query<&Gamepad>,
    (door, house): (Option<Res<LaunchDoor>>, Option<Res<HouseLabel>>),
    (edit, plate): (Option<Res<HudEditMode>>, Option<Res<PlacesPlate>>),
    windows: Query<&Window, With<PrimaryWindow>>,
    ui: Query<&Interaction>,
    (care, mut epi): (Option<Res<CareCycleOffer>>, Option<ResMut<FirstHarvestEpiphany>>),
    (nearby, guidance): (Option<Res<NearbyMercyNode>>, Option<Res<FirstSessionGuidance>>),
    (bind, feel, settings): (Option<Res<LivedHourBind>>, Option<ResMut<HitFeel>>, Option<Res<crate::local_settings::LocalSettingsState>>),
    (travel, presence, kitst, arena): (
        Option<Res<HexTravelState>>,
        Option<Res<SoftPresence>>,
        Option<Res<crate::class_kits::KitState>>,
        Option<Res<crate::endgame_arena::EndgameArenaState>>, // ENDGAME-ARENA-1
    ),
    mut combat: ResMut<CombatState>,
    skills: Option<ResMut<SkillXp>>,
    input: Option<Res<PlayerInput>>,
    (allocate, voice, ledger, satchel, realm, loot_plus, broker, bladehold): (
        Option<Res<RbeAllocateChoice>>,
        Option<Res<VoiceYard>>,
        Option<Res<LedgerYard>>,
        Option<Res<HumanInventory>>,
        Option<Res<HumanSoftPanels>>,
        Option<Res<crate::loot_plus::LootPlusState>>,
        Option<Res<crate::salvage_compact::SalvageBrokerState>>,
        Option<Res<crate::bladehold::BladeholdState>>,
    ),
    (buffer, fixed, diff, runs, mut cmd, assets, mute, mut finds, crafted, mut body, droid): (
        Option<ResMut<StrikeBuffer>>,
        Option<Res<Time<Fixed>>>,
        Option<ResMut<crate::difficulty::AreaDifficulty>>,
        Option<Res<RunLedger>>,
        Commands,
        Option<Res<AssetServer>>,
        Option<Res<crate::local_settings::MasterMuteGain>>,
        Option<ResMut<FoundFinds>>,
        Option<Res<crate::forge::CraftedGear>>,
        Query<&mut Transform, With<crate::human_presence::HumanPresence>>,
        Option<Res<crate::droid::DroidState>>,
    ),
) {
    let fire = buttons.is_some_and(|b| b.just_pressed(FIRE))
        || gamepads.iter().any(|g| g.just_pressed(FIRE_PAD));
    let gate = skill_gate_allows(
        allocate.is_some_and(|a| a.panel_open),
        voice.is_some_and(|v| v.sash_open),
        ledger.is_some_and(|l| l.sash_open),
        satchel.is_some_and(|i| i.open),
        realm.is_some_and(|r| r.realm_open),
    ) && !broker.is_some_and(|b| b.open) && !bladehold.as_deref().is_some_and(|b| b.blocks_combat_digits()); // SALVAGE-COMPACT-1 + BLADEHOLD-1: open NPC card owns digits (INPUT_CANON K1)
    let plate_key = gate && input.as_deref().and_then(|i| i.ability_slot) == Some(1); // COMBAT-CORE-2a: key 2, digit path only
    let wall_key = gate && input.as_deref().and_then(|i| i.ability_slot) == Some(2); // BULWARK-WALL-1: key 3, digit path only
    // CLASS-KIT-1: the class's kit decides keys 2 and 3; a kit without Plate or Wall (Vaultlance) leaves them to class_kits.
    let kit_keys = kitst.as_deref().map_or(crate::class_kits::key_actions(None), |k| k.keys());
    let (plate_key, wall_key) = (plate_key && kit_keys[1] == crate::class_kits::KeyAction::Plate, wall_key && kit_keys[2] == crate::class_kits::KeyAction::Wall);
    let pressed = strike_pressed(fire, input.and_then(|i| i.ability_slot), gate);
    let pulse = buffer.as_ref().is_some_and(|b| b.fire);
    let pulse = pulse || plate_key; // key 2 also wakes the fire path; the strike below re-reads the buffer
    let pulse = pulse || wall_key; // key 3 also wakes the fire path
    {
        let grab = fire_grab_terms(door.as_deref().copied() == Some(LaunchDoor::InYard), house.as_deref().is_some_and(|l| l.settings_open), edit.as_deref().is_some_and(|m| m.active), windows.iter().any(|w| w.focused));
        let hidden = bind.as_ref().is_some_and(|b| b.guidance_hidden);
        let foe_near = travel.as_deref().zip(presence.as_deref()).is_some_and(|(t, p)| in_reach(t.current, &combat, p.position.x, p.position.z));
        let prompts = guidance.as_deref().is_some_and(|g| { let (strip, prompt) = action_bar_prompts_showing(care.as_deref(), epi.as_deref(), nearby.as_deref(), g, time.elapsed_secs_f64(), hidden, foe_near); strip || prompt });
        let droid_near = droid.as_deref().zip(travel.as_deref()).zip(presence.as_deref()).is_some_and(|((d, t), p)| crate::droid::droid_in_reach(t.current, d, p.position.x, p.position.z)); // SENTRY-VISIBLE-1
        let arena_near = arena.as_deref().zip(presence.as_ref()).is_some_and(|(a, p)| a.target_in_strike_reach(Vec2::new(p.position.x, p.position.z))); // ENDGAME-ARENA-1
        let bladehold_near = bladehold.as_deref().zip(travel.as_deref()).zip(presence.as_deref()).is_some_and(|((b, t), p)| crate::bladehold::bladehold_in_reach(t.current, b, p.position.x, p.position.z)); // BLADEHOLD-1
        let prompts = prompts_block(prompts, foe_near || droid_near || arena_near || bladehold_near); // FIRST-FIGHT-SIGNPOST-1; SENTRY-VISIBLE-1; BLADEHOLD-1
        let plate_open = plate.as_deref().is_some_and(places_plate_open);
        #[allow(deprecated)]
        let ui_busy = ui.iter().any(|i| *i != Interaction::None);
        combat.strike_terms = Some((grab, plate_open, ui_busy, prompts));
        combat.digits_blocked = !gate; // CLASS-KIT-1: the same panel gate Plate and Wall already obey
    }
    if bladehold.as_deref().is_some_and(|b| b.digits_held_this_frame()) {
        if let Some(mut buf) = buffer {
            buf.fire = false;
            buf.until = None;
        }
        return;
    }
    let (true, Some(travel), Some(presence), Some(mut skills)) = (pressed || pulse, travel, presence, skills) else {
        return;
    };
    let grab = fire_grab_terms(
        door.as_deref().copied() == Some(LaunchDoor::InYard),
        house.as_deref().is_some_and(|label| label.settings_open),
        edit.as_deref().is_some_and(|mode| mode.active),
        windows.iter().any(|w| w.focused),
    );
    let (now, hidden) = (time.elapsed_secs_f64(), bind.is_some_and(|b| b.guidance_hidden));
    let reach = in_reach(travel.current, &combat, presence.position.x, presence.position.z);
    let prompts = guidance.as_deref().is_some_and(|g| {
        let (care, epi, nearby) = (care.as_deref(), epi.as_deref(), nearby.as_deref());
        let (strip, prompt) = action_bar_prompts_showing(care, epi, nearby, g, now, hidden, reach);
        strip || prompt
    });
    let droid_reach = droid.as_deref().is_some_and(|s| crate::droid::droid_in_reach(travel.current, s, presence.position.x, presence.position.z)); // SENTRY-VISIBLE-1: read before the prompt rule
    let arena_near = arena.as_deref().zip(Some(&*presence)).is_some_and(|(a, p)| a.target_in_strike_reach(Vec2::new(p.position.x, p.position.z))); // ENDGAME-ARENA-1
    let bladehold_reach = bladehold.as_deref().is_some_and(|b| crate::bladehold::bladehold_in_reach(travel.current, b, presence.position.x, presence.position.z)); // BLADEHOLD-1
    let prompts = prompts_block(prompts, reach || droid_reach || arena_near || bladehold_reach); // FIRST-FIGHT-SIGNPOST-1; SENTRY-VISIBLE-1; BLADEHOLD-1
    let plate_open = plate.as_deref().is_some_and(places_plate_open);
    let allowed = fire_allowed(grab, plate_open, ui.iter().any(|i| *i != Interaction::None), prompts);
    let plate_before = combat.plate_secs;
    // BLADEHOLD-1: the Champion's cleave telegraph opens the existing Plate and Wall window.
    // Restore the droid's own telegraph afterwards so its next tick is unaffected.
    let bladehold_tell = bladehold.as_deref().is_some_and(|b| crate::bladehold::cleave_telling(travel.current, b, presence.position.x, presence.position.z));
    let droid_tell_before = combat.droid_tell;
    if bladehold_tell {
        combat.droid_tell = true;
    }
    if plate_key && allowed { plate_arm(&mut combat, reach, true); }
    if combat.plate_secs > plate_before { // CLASS-KIT-1: a Shell adds inside the Bulwark kit only
        combat.plate_secs += crate::class_kits::shell_plate_bonus(shell_equipped(finds.as_deref()), kitst.as_deref().and_then(|k| crate::class_kits::live_kit(k.class)));
    }
    if wall_key && allowed { wall_raise(&mut combat, [presence.position.x, presence.position.z]); }
    combat.droid_tell = droid_tell_before;
    if (pressed || buffer.as_ref().is_some_and(|b| b.fire)) && reach {
        let home = fight_home(travel.current);
        let to = Vec2::new(home[0] - presence.position.x, home[1] - presence.position.z);
        if to.length_squared() > 1e-4 { let yaw = to.x.atan2(to.y); for mut t in &mut body { t.rotation = Quat::from_rotation_y(yaw); } }
    }
    let reach = reach && facing_ok(body.iter().next().map(|t| t.rotation * Vec3::Z), presence.position, fight_home(travel.current)); // STRIKE-FACING-1 A1
    if !(pressed || buffer.as_ref().is_some_and(|b| b.fire)) { return; }
    // COMBAT-FEEL-1: the hit lands here in Update; only expiry and reach run on the fixed tick.
    let now_fixed = fixed.map_or(0.0, |t| t.elapsed_secs_f64());
    // DROID-STRIKE-BUFFER-1: the buffer accepts the sentry's reach. `land_hit_paid` below stays on predator `reach`.
    let run = match buffer {
        Some(mut buf) => strike_buffer_step(&mut buf, &[], (pressed, allowed, gate, reach || droid_reach || bladehold_reach), now_fixed),
        None => pressed && allowed,
    };
    let tier = diff.as_deref().map_or(DifficultyTier::Sheltered, |d| d.tier(travel.current));
    if run {
        combat.strikes = combat.strikes.wrapping_add(1);
        let before = skills.xp[COMBAT];
        let row = runs.as_deref().and_then(|r| r.row(travel.current, tier));
        let pred_before = combat.predator_taken;
        let day_before = skills.combat_day_hits; // KILL-XP-1: a blow that paid hit XP used one daily paying hit
        combat.pool_div = pool_div_for(tier); // COMBAT-PACE-1: the live strike path only; the pure helpers stay on the full pool
        combat.hit_clock = now; // HIT-XP-1: the minute soft cap reads this
        let (hit, level) = land_hit_geared(&mut combat, &mut skills, reach, tier, row, (finds.as_deref(), crafted.as_deref(), loot_plus.as_deref()));
        crate::combat_text::hook_after_fire(&mut cmd, travel.current, pred_before / combat.div(), combat.predator_taken / combat.div(), hit, presence.position);
        let down = hit && combat.predator_taken >= HEALTH;
        let hit_xp_after = skills.xp[COMBAT]; // KILL-XP-1: the +XP float keeps the hit's own pay
        let paid_kill = down && skills.combat_day_hits > day_before;
        let (bonus, kill_level) = kill_bonus_paid(&mut skills, paid_kill, crate::hit_xp::foe_worth(HEALTH / combat.div()), tier, row);
        let level = kill_level.or(level);
        play_hit(&mut cmd, assets.as_deref(), mute.as_deref(), hit && !down); // COMBAT-FEEL-SFX-1: a landed hit only
        play_swing_as(&mut cmd, assets.as_deref(), mute.as_deref(), hit); // COMBAT-FEEL-1: a miss plays the whiff
        if let (true, Some(mut feel)) = (hit, feel) {
            // COMBAT-FEEL-1: hit-stop and shove by Comfort preset; a hit inside the dodge window is a clean counter (no number changes).
            let counter = now < feel.counter_until;
            let (stop, knock) = feel_terms(settings.as_deref());
            let home = fight_home(travel.current);
            feel.at = now;
            feel.stop = stop;
            feel.knock = if counter { knock * COUNTER_KNOCK_MUL } else { knock };
            feel.dir = Vec2::new(home[0] - presence.position.x, home[1] - presence.position.z).normalize_or_zero();
            feel.lean_held = lean_at(combat.lunge_timer, reach);
            if counter {
                feel.counter_until = 0.0;
                feel.counters = feel.counters.wrapping_add(1);
                crate::combat_text::hook_counter(&mut cmd, presence.position);
            }
        }
        play_defeat(&mut cmd, assets.as_deref(), mute.as_deref(), down);
        let defeat = down && clears_area(travel.current);
        if let (true, Some(mut diff)) = (defeat, diff) {
            diff.record_clear(travel.current); // DIFFICULTY-TIERS-1: the predator defeat clears this area
        }
        if let (true, Some(f)) = (defeat, finds.as_mut()) {
            f.drop_once_saved(tier, combat.strikes, travel.current as u32); // LOOT-DROPS-WIRE-1 + LOOT-PITY-1: saved when a find lands or the dry count moves
        }
        if let (true, false, Some(f)) = (down, clears_area(travel.current), finds.as_mut()) { if f.first_find(combat.strikes, travel.current as u32) { save_finds(f); } }
        let gained = hit_xp_after.saturating_sub(before);
        if gained > 0 { crate::combat_text::hook_xp(&mut cmd, gained, presence.position); } // HIT-XP-1: the small +XP float
        if let Some(l) = level { crate::level_up::push_level_up(&mut cmd, COMBAT, l); } // HIT-XP-1: the level-up moment
        let cue = if bonus > 0 && level.is_none() { Some(kill_line(travel.current, bonus)) } else { fire_line(travel.current, &combat, hit, gained, level) }; // KILL-XP-1
        if let (Some(line), Some(epi)) = (cue, epi.as_mut()) {
            let (left, total) = combat.shown_pool();
            let line = cue_line(tier, line, left, total);
            set_pulse(epi, line, now + CUE_SECS);
        }
    }
}

/// LOOT-DROPS-WIRE-1 — a waiting find line shows once the calm queue is done and the current pulse has expired (and no find gem lies).
fn show_find(time: Res<Time>, finds: Option<ResMut<FoundFinds>>, mut epi: Option<ResMut<FirstHarvestEpiphany>>, (calm, gems): (Option<Res<CalmQueue>>, Query<(), With<crate::fight_end::LootDrop>>), mut cmd: Commands, assets: Option<Res<AssetServer>>, mute: Option<Res<crate::local_settings::MasterMuteGain>>) {
    let (Some(mut finds), Some(epi), now) = (finds, epi.as_mut(), time.elapsed_secs_f64()) else { return };
    // FIGHT-END-1: while the find gem lies on the ground the line waits; picking it up (or the glow ending) lets it show.
    if finds.pending.is_some() && gems.is_empty() && find_ready(calm.is_some_and(|c| c.done(now)), epi.pulse_until, now) {
        if let Some(line) = finds.pending.take() { set_pulse(epi, line, now + CUE_SECS); play_find(&mut cmd, assets.as_deref(), mute.as_deref()); }
    }
}

/// COMBAT-FEEL-1 — FixedUpdate hold: expiry and reach only. Never writes CombatState, SkillXp or the pulse line.
fn hold_strike_buffer(
    time: Option<Res<Time>>,
    buffer: Option<ResMut<StrikeBuffer>>,
    (travel, presence, combat, droid): (
        Option<Res<HexTravelState>>,
        Option<Res<SoftPresence>>,
        Option<Res<CombatState>>,
        Option<Res<crate::droid::DroidState>>,
    ),
    body: Query<&Transform, With<crate::human_presence::HumanPresence>>,
) {
    let (Some(time), Some(mut buf)) = (time, buffer.filter(|b| b.until.is_some())) else {
        return;
    };
    let reach = match (travel, presence, combat) {
        (Some(t), Some(p), Some(c)) => {
            let predator_reach = in_reach(t.current, &c, p.position.x, p.position.z) && facing_ok(body.iter().next().map(|b| b.rotation * Vec3::Z), p.position, fight_home(t.current));
            // DROID-STRIKE-BUFFER-1: same args as `droid_tick` (`droid_in_reach` already requires the sentry alive).
            predator_reach || droid.as_deref().is_some_and(|s| crate::droid::droid_in_reach(t.current, s, p.position.x, p.position.z))
        }
        _ => false,
    };
    strike_buffer_tick(&mut buf, time.elapsed_secs_f64(), reach);
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn predator_lunge(
    time: Res<Time>,
    door: Option<Res<LaunchDoor>>,
    travel: Option<Res<HexTravelState>>,
    presence: Option<ResMut<SoftPresence>>,
    mut combat: ResMut<CombatState>,
    mut epi: Option<ResMut<FirstHarvestEpiphany>>,
    mut shown: Query<&mut Visibility, With<Predator>>,
    mut diff: Option<ResMut<AreaDifficulty>>,
    (mut seated, mut homed): (Local<Vec3>, Query<(&mut Transform, Has<Predator>), Or<(With<Predator>, With<LungeTell>, With<ClearedTell>)>>),
    (mut cmd, assets, mute, mut mats, tinted): (Commands, Option<Res<AssetServer>>, Option<Res<crate::local_settings::MasterMuteGain>>, Option<ResMut<Assets<StandardMaterial>>>, Query<(&MeshMaterial3d<StandardMaterial>, Has<Predator>, Has<RiseTell>), Or<(With<Predator>, With<LungeTell>, With<RiseTell>)>>),
    mut feel: Option<ResMut<HitFeel>>,
) {
    let (Some(travel), Some(mut presence)) = (travel, presence) else {
        return;
    };
    let tier = diff.as_deref().map_or(DifficultyTier::Sheltered, |d| d.tier(travel.current));
    let show = combat.predator_taken < HEALTH && fight_present(travel.current);
    for mut vis in &mut shown {
        vis.set_if_neq(if show { Visibility::Visible } else { Visibility::Hidden });
    }
    // COMBAT-REACH-1 D4: re-seat the predator, ring and disc once per home change (Heartwood: zero shift).
    let shift = home_shift(travel.current);
    if shift != *seated {
        let delta = shift - *seated;
        homed.iter_mut().for_each(|(mut t, _)| t.translation += delta);
        *seated = shift;
        let (body, _, ring) = tell_colors(travel.current); // READ-FIX-SANCTUARY-TELLS-1 (CL-R2): tint only; never gates the re-seat
        for (m, pred, rise) in &tinted { if let Some(mut mat) = mats.as_mut().and_then(|a| a.get_mut(&m.0)) { let want = if pred || rise { body } else { ring }; if mat.base_color != want { mat.base_color = want; } } }
    }
    let (in_yard, p) = (door.as_deref().copied() == Some(LaunchDoor::InYard), presence.position);
    let reach = in_yard && in_reach(travel.current, &combat, p.x, p.z) && combat.strike_terms.map_or(true, |t| strike_gates(t.0, t.1, t.2, t.3));
    let grounded = presence.grounded;
    let before = combat.player_taken; // CL-C1: one edge per frame, read before the reseat
    let t0 = combat.lunge_timer;
    let defeated = predator_tick(&mut combat, time.delta_secs(), reach, grounded, tier);
    let now = time.elapsed_secs_f64();
    if let Some(feel) = feel.as_mut() {
        // COMBAT-FEEL-1: jumping the lunge or stepping out of reach during the wind-up opens the counter window.
        if lunge_dodged(t0, time.delta_secs(), feel.last_reach, reach, grounded) { feel.counter_until = now + f64::from(COUNTER_WINDOW_SECS); }
        feel.last_reach = reach;
    }
    combat.plate_secs = (combat.plate_secs - time.delta_secs()).max(0.0);
    crate::combat_text::hook_after_lunge(&mut cmd, t0, time.delta_secs(), reach, grounded, (before, combat.player_taken), (presence.position, foe_name(travel.current)));
    if hurt_edge(before, combat.player_taken) {
        combat.hurt = combat.hurt.wrapping_add(1);
        if !tell_visible(combat.lunge_timer, reach) { play_hurt(&mut cmd, assets.as_deref(), mute.as_deref()); } // P4: never on a tell frame
        if let (Some(epi), now) = (epi.as_mut(), time.elapsed_secs_f64()) {
            if let Some(line) = hurt_pulse(tier, &epi.pulse_line, epi.pulse_until, now, combat.player_taken) { set_pulse(epi, line, now + CUE_SECS); }
        }
    }
    let ([hx, hz], lean) = (fight_home(travel.current), lean_at(combat.lunge_timer, reach));
    // COMBAT-FEEL-1: during the hit-stop the lean is held; after it the shove eases out along the strike direction.
    let (lean, shove) = feel.as_deref().map_or((lean, Vec2::ZERO), |f| {
        let since = (now - f.at) as f32;
        let held = if (0.0..f.stop).contains(&since) { f.lean_held } else { lean };
        (held, f.dir * knock_offset(since, f.stop, f.knock))
    });
    let to = Vec2::new(p.x - hx, p.z - hz).normalize_or_zero() * lean + Vec2::new(hx, hz) + shove;
    let to = crate::foe_body::standoff(to, Vec2::new(p.x, p.z), Vec2::new(hx, hz)); // FIRST-FIGHT-SIGNPOST-1: never on top of the player
    let face = crate::foe_body::face_player(to, Vec2::new(p.x, p.z));
    let pose = windup_scale(combat.lunge_timer, reach);
    for (mut t, _) in homed.iter_mut().filter(|(_, predator)| *predator) {
        if (t.translation.x, t.translation.z) != (to.x, to.y) { (t.translation.x, t.translation.z) = (to.x, to.y); } // CL-C3: x/z only, absolute
        if let Some(q) = face.filter(|q| *q != t.rotation) { t.rotation = q; } // FIRST-FIGHT-SIGNPOST-1: the prowler looks at the player
        if t.scale != pose { t.scale = pose; } // COMBAT-FEEL-1: the wind-up crouch; hit_flash runs after and wins during a flash
    }
    if defeated {
        reseat_at(travel.current, &mut combat, &mut presence);
        if let Some(d) = diff.as_mut() { d.new_life(); } // DIFFICULTY-REWARDS-1: the defeat ends this life
        if let Some(epi) = epi.as_mut() {
            set_pulse(epi, wake_cue_at(travel.current), time.elapsed_secs_f64() + CUE_SECS);
        }
    }
}

/// DIFFICULTY-CUES-1 — the wind-up sound, the same sting spawn as peace_audio.rs, behind `audio_output_safe`.
/// Silent while the shared Mute flag is on or the gain is 0, like peace_audio.rs:144.
pub fn play_tell(cmd: &mut Commands, assets: Option<&AssetServer>, mute: Option<&crate::local_settings::MasterMuteGain>) {
    let gain = mute.map_or(1.0, |m| if m.muted { 0.0 } else { m.gain });
    if let (true, true, Some(assets)) = (audio_output_safe(), gain > 0.0, assets) {
        let play = PlaybackSettings::DESPAWN.with_volume(bevy::audio::Volume::Linear(gain));
        cmd.spawn((AudioPlayer::<AudioSource>(assets.load(STING_ASSET)), play));
    }
}

/// COMBAT-FEEL-SFX-1 — the hit volume: None on a miss, muted or zero gain; else the tell's gain x `HIT_GAIN`.
pub fn hit_volume(hit: bool, mute: Option<&crate::local_settings::MasterMuteGain>) -> Option<f32> {
    let gain = mute.map_or(1.0, |m| if m.muted { 0.0 } else { m.gain }) * HIT_GAIN;
    (hit && gain > 0.0).then_some(gain)
}

/// COMBAT-FEEL-SFX-1 — the same spawn as `play_tell`, behind `audio_output_safe`, for a landed hit only.
pub fn play_hit(cmd: &mut Commands, assets: Option<&AssetServer>, mute: Option<&crate::local_settings::MasterMuteGain>, hit: bool) {
    if let (true, Some(gain), Some(assets)) = (audio_output_safe(), hit_volume(hit, mute), assets) {
        let play = PlaybackSettings::DESPAWN.with_volume(bevy::audio::Volume::Linear(gain));
        cmd.spawn((AudioPlayer::<AudioSource>(assets.load(HIT_ASSET)), play));
    }
}

pub fn find_volume(mute: Option<&crate::local_settings::MasterMuteGain>) -> Option<f32> {
    let gain = mute.map_or(1.0, |m| if m.muted { 0.0 } else { m.gain }) * FIND_GAIN;
    (gain > 0.0).then_some(gain)
}

pub fn play_find(cmd: &mut Commands, assets: Option<&AssetServer>, mute: Option<&crate::local_settings::MasterMuteGain>) {
    if let (true, Some(gain), Some(assets)) = (audio_output_safe(), find_volume(mute), assets) {
        cmd.spawn((AudioPlayer::<AudioSource>(assets.load(FIND_ASSET)), PlaybackSettings::DESPAWN.with_volume(bevy::audio::Volume::Linear(gain))));
    }
}

pub fn swing_volume(mute: Option<&crate::local_settings::MasterMuteGain>) -> Option<f32> {
    let gain = mute.map_or(1.0, |m| if m.muted { 0.0 } else { m.gain }) * SWING_GAIN;
    (gain > 0.0).then_some(gain)
}

pub fn play_swing(cmd: &mut Commands, assets: Option<&AssetServer>, mute: Option<&crate::local_settings::MasterMuteGain>) {
    play_swing_as(cmd, assets, mute, true);
}
/// COMBAT-FEEL-1 — the swing on a hit, the whiff (faster, quieter) on a miss.
pub fn play_swing_as(cmd: &mut Commands, assets: Option<&AssetServer>, mute: Option<&crate::local_settings::MasterMuteGain>, hit: bool) {
    if let (true, Some(gain), Some(assets)) = (audio_output_safe(), swing_volume(mute), assets) {
        let (speed, mul) = swing_sound(hit);
        cmd.spawn((AudioPlayer::<AudioSource>(assets.load(SWING_ASSET)), PlaybackSettings::DESPAWN.with_volume(bevy::audio::Volume::Linear(gain * mul)).with_speed(speed)));
    }
}

/// COMBAT-FEEL-LOOK-1 — the player's hurt thud: `combat_hit.ogg` played lower, so being hit and hitting differ.
pub const HURT_SPEED: f32 = 0.8;
const _: () = assert!(HURT_SPEED < 1.0);
/// One hurt per frame with a `player_taken` rise.
pub fn hurt_edge(before: u32, after: u32) -> bool { after > before }
/// The same guard and gain path as `play_hit` (gain from `hit_volume`, so at most `HIT_GAIN`), slower playback.
pub fn play_hurt(cmd: &mut Commands, assets: Option<&AssetServer>, mute: Option<&crate::local_settings::MasterMuteGain>) {
    if let (true, Some(gain), Some(assets)) = (audio_output_safe(), hit_volume(true, mute), assets) {
        let play = PlaybackSettings::DESPAWN.with_volume(bevy::audio::Volume::Linear(gain)).with_speed(HURT_SPEED);
        cmd.spawn((AudioPlayer::<AudioSource>(assets.load(HIT_ASSET)), play));
    }
}
/// COMBAT-SFX-3 — the killing blow: the same thud, slower than a hit and a hurt, in place of the hit.
pub const DEFEAT_SPEED: f32 = 0.6;
const _: () = assert!(DEFEAT_SPEED < HURT_SPEED);
pub fn play_defeat(cmd: &mut Commands, assets: Option<&AssetServer>, mute: Option<&crate::local_settings::MasterMuteGain>, down: bool) {
    if let (true, Some(gain), Some(assets)) = (audio_output_safe(), hit_volume(down, mute), assets) {
        let play = PlaybackSettings::DESPAWN.with_volume(bevy::audio::Volume::Linear(gain)).with_speed(DEFEAT_SPEED);
        cmd.spawn((AudioPlayer::<AudioSource>(assets.load(HIT_ASSET)), play));
    }
}
/// The creature leans toward the player over the existing wind-up; 0 outside the tell, back to 0 on the wrap.
pub const LUNGE_LEAN: f32 = 0.4;
const _: () = assert!(LUNGE_LEAN <= 0.45);
pub fn lean_at(lunge_timer: f32, reach: bool) -> f32 {
    if !tell_visible(lunge_timer, reach) { return 0.0; }
    let s = ((lunge_timer - (LUNGE_SECS - LUNGE_TELL_SECS)) / LUNGE_TELL_SECS).clamp(0.0, 1.0);
    LUNGE_LEAN * s * s * (3.0 - 2.0 * s)
}

/// MUSIC-WIRE-1 — White Bat Audio "After The War" (MUSIC_CREDITS[12]); the file lives in Powrush-Assets-Private (client/assets/private/), never committed.
pub const MUSIC_ASSET: &str = "private/audio/music/after-the-war.ogg";
/// Ducked bed: x MasterMuteGain like the tell, and below `HIT_GAIN` (CL-M2).
pub const MUSIC_GAIN: f32 = 0.04;
const _: () = assert!(MUSIC_GAIN < HIT_GAIN);
/// CL-S2 — the fade-out starts at 27.0 s, so the level is 0 when the rise tell starts at 28.5 s.
pub const MUSIC_FADE_AT: f32 = PREDATOR_RESPAWN_SECS - 2.0 * PREDATOR_TELL_SECS;
/// Set once at Startup from `music_file_present`; false means `load` is never called (CL-M1).
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct MusicPresent(pub bool);
#[derive(Component)]
pub struct MusicBed;
/// D3 — checked under Bevy's asset root, the same root the loader reads.
pub fn music_file_present() -> bool { bevy::asset::io::file::FileAssetReader::get_base_path().join("assets").join(MUSIC_ASSET).is_file() }
fn check_music(mut cmd: Commands) { cmd.insert_resource(MusicPresent(music_file_present())); }
/// CL-S1 — armed only on a Sanctuary defeat edge; a place change drops it and hushes for `HOLD_SECS` (D1, mirrors climate_visible.rs:370-373).
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct MusicLatch { pub armed: bool, pub was_down: bool, pub place: Option<PlaceId>, pub hush_until: f64, pub level: f32 }
pub fn music_latch(l: &mut MusicLatch, place: PlaceId, down: bool, now: f64) {
    if l.place != Some(place) { (l.place, l.armed, l.hush_until) = (Some(place), false, now + crate::first_whisper::HOLD_SECS); }
    l.armed = down && (l.armed || (!l.was_down && place == PlaceId::Sanctuary));
    l.was_down = down;
}
pub fn music_target(present: bool, l: &MusicLatch, combat: &CombatState, now: f64, gain: f32) -> f32 {
    let calm = l.armed && l.place == Some(PlaceId::Sanctuary) && cleared(PlaceId::Sanctuary, combat.predator_taken, combat.down_secs);
    if present && calm && now >= l.hush_until && combat.down_secs < MUSIC_FADE_AT { MUSIC_GAIN * gain } else { 0.0 }
}
/// D5 — fades only: the level moves toward the target by `MUSIC_GAIN` per `PREDATOR_TELL_SECS`.
pub fn music_ramp(level: f32, target: f32, dt: f32) -> f32 {
    let step = MUSIC_GAIN * dt / PREDATOR_TELL_SECS;
    if level < target { (level + step).min(target) } else { (level - step).max(target) }
}
/// CL-S3 — the same `audio_output_safe` and gain guards as `play_tell`; one looping bed, despawned at 0.
fn music_bed(
    (mut cmd, assets, time, mut latch): (Commands, Option<Res<AssetServer>>, Res<Time>, Local<MusicLatch>),
    (present, combat, travel, mute): (Option<Res<MusicPresent>>, Res<CombatState>, Option<Res<HexTravelState>>, Option<Res<crate::local_settings::MasterMuteGain>>),
    mut beds: Query<(Entity, Option<&mut bevy::audio::AudioSink>), With<MusicBed>>,
) {
    let (Some(travel), now) = (travel, time.elapsed_secs_f64()) else { return };
    music_latch(&mut latch, travel.current, combat.predator_taken >= HEALTH, now);
    let gain = mute.map_or(1.0, |m| if m.muted { 0.0 } else { m.gain });
    let present = present.is_some_and(|p| p.0) && audio_output_safe();
    latch.level = music_ramp(latch.level, music_target(present, &latch, &combat, now, gain), time.delta_secs());
    if latch.level <= 0.0 { return beds.iter().for_each(|(e, _)| { cmd.entity(e).despawn(); }); }
    let mut any = false;
    for (_, sink) in &mut beds { any = true; if let Some(mut s) = sink { s.set_volume(bevy::audio::Volume::Linear(latch.level)); } }
    if let (false, Some(assets)) = (any, assets) {
        let play = PlaybackSettings::LOOP.with_volume(bevy::audio::Volume::Linear(latch.level));
        cmd.spawn((AudioPlayer::<AudioSource>(assets.load(MUSIC_ASSET)), play, MusicBed));
    }
}

pub const LUNGE_TELL_TEXT: &str = "Brace, it is about to lunge";

/// LUNGE-TELL-1 — chained after `predator_lunge`, so the timer and reach are post-tick.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn lunge_tell(
    (mut cmd, assets, time, mut armed): (Commands, Option<Res<AssetServer>>, Res<Time>, Local<bool>),
    (diff, mut epi, mute): (Option<Res<AreaDifficulty>>, Option<ResMut<FirstHarvestEpiphany>>, Option<Res<crate::local_settings::MasterMuteGain>>),
    door: Option<Res<LaunchDoor>>,
    travel: Option<Res<HexTravelState>>,
    presence: Option<Res<SoftPresence>>,
    combat: Option<Res<CombatState>>,
    mut dots: Query<&mut Visibility, With<LungeTell>>,
    mut settings: Option<ResMut<crate::local_settings::LocalSettingsState>>,
) {
    let (Some(travel), Some(presence), Some(combat)) = (travel, presence, combat) else {
        for mut vis in &mut dots {
            vis.set_if_neq(Visibility::Hidden);
        }
        *armed = false;
        return;
    };
    // The exact reach term of predator_lunge, combat_core.rs:720-721. No second formula.
    let (in_yard, p) = (door.as_deref().copied() == Some(LaunchDoor::InYard), presence.position);
    let reach = in_yard && in_reach(travel.current, &combat, p.x, p.z);
    let reach = reach && combat.strike_terms.map_or(true, |t| strike_gates(t.0, t.1, t.2, t.3));
    let (tell, tier) = (tell_visible(combat.lunge_timer, reach), diff.map_or(DifficultyTier::Sheltered, |d| d.tier(travel.current)));
    let tip_edge = !*armed && reach && tell;
    if tell_arm(&mut armed, reach, tell) {
        play_tell(&mut cmd, assets.as_deref(), mute.as_deref());
        if let (true, Some(epi)) = (hides_cues(tier), epi.as_mut()) {
            set_pulse(epi, LUNGE_TELL_TEXT.to_string(), time.elapsed_secs_f64() + f64::from(LUNGE_TELL_SECS));
        }
    }
    if tip_edge { crate::combat_text::hook_tip_edge(&mut cmd, settings.as_deref_mut(), presence.position, foe_name(travel.current)); }
    for mut vis in &mut dots {
        vis.set_if_neq(if *armed && !hides_cues(tier) {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
}

/// HIT-JUICE-1 — after `combat_fire`: a rise in `predator_taken` is one landed hit (Update clock).
/// Writes the material only while a flash is live, plus one restore. A kill never tints.
#[allow(clippy::too_many_arguments)]
fn hit_flash(
    time: Res<Time>,
    (mut last, mut since, mut hurt_seen): (Local<u32>, Local<Option<f64>>, Local<u32>),
    combat: Option<Res<CombatState>>,
    pool: Option<ResMut<SoftRbePool>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
    mut predator: Query<
        (&MeshMaterial3d<StandardMaterial>, Option<&mut Transform>),
        With<Predator>,
    >,
    gamepads: Query<Entity, With<Gamepad>>,
    mut rumble: MessageWriter<GamepadRumbleRequest>,
    travel: Option<Res<HexTravelState>>,
    (feel, mut counters_seen): (Option<Res<HitFeel>>, Local<u32>),
) {
    let (Some(combat), Some(mut pool), Some(mut materials)) = (combat, pool, materials) else {
        return;
    };
    if combat.hurt != std::mem::replace(&mut *hurt_seen, combat.hurt) { // COMBAT-FEEL-LOOK-1 (CL-C2): the player was hit
        pool.kick = pool.kick.max(HIT_KICK);
        rumble_harvest(&mut rumble, gamepads.iter(), false);
    }
    let (taken, now, live) = (combat.predator_taken, time.elapsed_secs_f64(), since.is_some());
    let (rise, kill) = (taken > std::mem::replace(&mut *last, taken), taken >= HEALTH);
    if rise {
        pool.kick = pool.kick.max(hit_kick(kill));
        rumble_harvest(&mut rumble, gamepads.iter(), false);
        *since = (!kill).then_some(now);
    }
    let stop = feel.as_deref().map_or(0.0, |f| f.stop);
    if let Some(f) = feel.as_deref() {
        if f.counters != std::mem::replace(&mut *counters_seen, f.counters) { pool.kick = pool.kick.max(KILL_KICK); } // COMBAT-FEEL-1: a counter kicks like a kill
    }
    let strength = since.map_or(0.0, |at| flash_strength(((now - at) as f32 - stop).max(0.0))); // COMBAT-FEEL-1: full flash through the stop
    if strength <= 0.0 {
        *since = None;
        if !live {
            return;
        }
    }
    for (handle, transform) in &mut predator {
        if let Some(mut mat) = materials.get_mut(&handle.0) {
            mat.base_color = flash_color_at(travel.as_deref().map_or(PlaceId::Heartwood, |t| t.current), strength);
        }
        if let Some(mut transform) = transform {
            transform.scale = Vec3::splat(hit_pulse_scale(strength));
        }
    }
}

/// PREDATOR-RESPAWN-1 — counts on `Res<Time>` everywhere; writes only `predator_taken`, `respawned`
/// and `down_secs`, the down clock's only writer.
fn predator_respawn(time: Res<Time>, combat: Option<ResMut<CombatState>>) {
    let Some(mut combat) = combat else {
        return;
    };
    let (down_secs, fire) = respawn_step(combat.down_secs, time.delta_secs(), combat.predator_taken >= HEALTH);
    if combat.down_secs != down_secs {
        combat.down_secs = down_secs;
    }
    if fire {
        (combat.predator_taken, combat.respawned) = (0, true);
    }
}

/// RESPAWN-TELL-1 — after `predator_respawn`, so the frame it fires already reads hidden.
fn rise_tell_show(
    travel: Option<Res<HexTravelState>>,
    combat: Option<Res<CombatState>>,
    mut pillar: Query<(&mut Visibility, &mut Transform), With<RiseTell>>,
) {
    let shift = travel.as_deref().map_or(Vec3::ZERO, |t| home_shift(t.current));
    let rise = match (travel, combat) {
        (Some(t), Some(c)) => rise_tell(t.current, c.predator_taken, c.down_secs),
        _ => None,
    };
    for (mut vis, mut at) in &mut pillar {
        vis.set_if_neq(if rise.is_some() { Visibility::Visible } else { Visibility::Hidden });
        if let Some(r) = rise {
            let mut t = rise_tell_transform(r);
            t.translation += shift;
            at.set_if_neq(t);
        }
    }
}

/// CLEARED-STATE-1 — after `predator_respawn`, like `rise_tell_show`; toggles Visibility only.
fn cleared_show(travel: Option<Res<HexTravelState>>, combat: Option<Res<CombatState>>, mut disc: Query<&mut Visibility, With<ClearedTell>>) {
    let on = matches!((travel, combat), (Some(t), Some(c)) if cleared(t.current, c.predator_taken, c.down_secs));
    disc.iter_mut().for_each(|mut vis| { vis.set_if_neq(if on { Visibility::Visible } else { Visibility::Hidden }); });
}

/// ABILITY-TOOLTIP-SHOW-1 — the AbilityTip slab (registry ACTION_BAR occupant, rank 3 per STRIKE-HINT-1, class 3, 240 px) holding slot 0's strike line, then slot 1's and slot 2's text,
/// in the Practice strip's existing plate style. Spawns Hidden; the active preset places it and applies R5/R2/§6.3.
fn spawn_ability_tip(mut commands: Commands) {
    use crate::{hud_anchor_registry::{HudSlab, ACTION_BAR, ID_ABILITY_TIP}, ui_kit::{TITLE_BORDER, TITLE_PLATE_BG, TITLE_TEXT_PRIMARY}};
    let node = Node { position_type: PositionType::Absolute, bottom: ACTION_BAR.bottom(), right: ACTION_BAR.right(), width: Val::Px(240.0), padding: UiRect::axes(Val::Px(18.0), Val::Px(12.0)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(1.5)), ..default() };
    commands.spawn((node, BackgroundColor(TITLE_PLATE_BG), crate::ui_frame::plate_frame(), BorderColor::all(TITLE_BORDER), Visibility::Hidden, HudSlab(ID_ABILITY_TIP))).with_children(|tip| {
        // CLASS-KIT-1: key 1's line is the root; keys 2 and 3 are spans that class_kits rewrites per kit and dims when not ready.
        // FIGHT-HUD-1: two short lines, the strike line then the kit keys by number ("2 Plate · 3 Wall").
        let font = TextFont { font_size: FontSize::Px(15.5 / 1.2), ..default() };
        tip.spawn((Text::new(slot_tooltip(0).unwrap_or_default()), font.clone(), TextColor(TITLE_TEXT_PRIMARY))).with_children(|t| {
            t.spawn((TextSpan::new(crate::class_kits::tip_span(1, crate::class_kits::KeyAction::Plate)), font.clone(), TextColor(TITLE_TEXT_PRIMARY), crate::class_kits::KitTipLine(1)));
            t.spawn((TextSpan::new(crate::class_kits::tip_span(2, crate::class_kits::KeyAction::Wall)), font.clone(), TextColor(TITLE_TEXT_PRIMARY), crate::class_kits::KitTipLine(2)));
        });
    });
}
/// ABILITY-TOOLTIP-SHOW-1 A2 — the tip's own Visibility, set each frame after `combat_fire` (`set_if_neq`, TIP-NEQ-1):
/// Visible in predator reach at this place, or in a living droid's reach (ABILITY-TIP-DROID-1), Shell or not. The lines are unchanged.
fn ability_tip_show(combat: Res<CombatState>, (travel, presence, droid): (Option<Res<HexTravelState>>, Option<Res<SoftPresence>>, Option<Res<crate::droid::DroidState>>), mut slabs: Query<(&crate::hud_anchor_registry::HudSlab, &mut Visibility)>) {
    let show = travel.zip(presence).is_some_and(|(t, p)| in_reach(t.current, &combat, p.position.x, p.position.z) || droid.as_deref().is_some_and(|d| crate::droid::droid_alive(d) && crate::droid::droid_in_reach(t.current, d, p.position.x, p.position.z)));
    for (_, mut vis) in slabs.iter_mut().filter(|(s, _)| s.0 == crate::hud_anchor_registry::ID_ABILITY_TIP) { vis.set_if_neq(if show { Visibility::Visible } else { Visibility::Hidden }); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::heartwood_lamp::WATER_POND_CENTER;
    use crate::human_inventory::HumanInventory;
    use crate::terrain::PLAY_HALF;
    use shared::heartwood_lamp::{LAMP_DISK_CENTER, LAMP_DISK_RADIUS, WATER_POND_RADIUS};
    use shared::heartwood_wards::{WARD_POST_CENTERS, WARD_USE_RADIUS};
    use shared::threshold_shelf::{THRESHOLD_NODE_CENTER, THRESHOLD_SHELF_USE_RADIUS};

    #[test]
    fn fire_inert_under_each_guard() {
        assert!(fire_allowed(fire_grab_terms(true, false, false, true), false, false, false));
        assert!(!fire_grab_terms(false, false, false, true), "not in yard");
        assert!(!fire_grab_terms(true, true, false, true), "settings open");
        assert!(!fire_grab_terms(true, false, true, true), "hud edit");
        assert!(!fire_grab_terms(true, false, false, false), "unfocused");
        assert!(!fire_allowed(true, true, false, false), "places plate");
        assert!(!fire_allowed(true, false, true, false), "ui hover or press");
        assert!(!fire_allowed(true, false, false, true), "care prompts own ACTION_BAR");
    }

    #[test]
    fn slot_zero_inert_under_each_panel_and_guard() {
        assert!(skill_gate_allows(false, false, false, false, false));
        for i in 0..5 {
            let open: [bool; 5] = std::array::from_fn(|j| j == i);
            let gate = skill_gate_allows(open[0], open[1], open[2], open[3], open[4]);
            assert!(!gate && !strike_pressed(false, Some(0), gate), "panel {i} open");
            assert!(strike_pressed(true, None, gate), "panels never gate LMB/pad");
        }
        assert!(strike_pressed(false, Some(0), true));
        let guards = [
            fire_grab_terms(false, false, false, true),
            fire_grab_terms(true, true, false, true),
            fire_grab_terms(true, false, true, true),
            fire_grab_terms(true, false, false, false),
        ];
        for grab in guards {
            assert!(!(strike_pressed(false, Some(0), true) && fire_allowed(grab, false, false, false)));
        }
        let ok = fire_grab_terms(true, false, false, true);
        for (plate, ui, prompts) in [(true, false, false), (false, true, false), (false, false, true)] {
            assert!(!(strike_pressed(false, Some(0), true) && fire_allowed(ok, plate, ui, prompts)));
        }
    }

    #[test]
    fn slot_tooltip_tracks_hit_reach_and_strike_slots() {
        let text = slot_tooltip(0).expect("slot 0 strikes");
        assert_eq!(text, SH_STRIKE); // STRIKE-HINT-1: the pinned bytes
        assert!(["click", "trigger", " 1"].iter().all(|w| text.contains(w)), "{text}");
        for s in 0..=4 {
            assert_eq!(slot_tooltip(s).is_some(), s <= 2, "slot {s}"); // BULWARK-WALL-TIP-1: slot 1 Plate, slot 2 Wall
        }
        let lower = text.to_lowercase();
        for banned in ["class", "soon", "coming", "unlock", "cooldown"] {
            assert!(!lower.contains(banned), "{banned}");
        }
    }

    #[test]
    fn slots_one_to_three_never_write() {
        for slot in [Some(1), Some(2), Some(3)] {
            assert!(!slot_strikes(slot) && !strike_pressed(false, slot, true));
        }
        assert!(!slot_strikes(None) && slot_strikes(Some(0)));
        let (c, s, epi) = (CombatState::default(), SkillXp::default(), FirstHarvestEpiphany::default());
        let (mut c2, mut s2, epi2) = (CombatState::default(), SkillXp::default(), FirstHarvestEpiphany::default());
        if strike_pressed(false, Some(2), true) {
            land_hit_crossing(&mut c2, &mut s2, true);
        }
        assert_eq!((c2.predator_taken, c2.player_taken), (c.predator_taken, c.player_taken));
        assert_eq!(s2.xp, s.xp);
        assert_eq!((epi2.pulse_line, epi2.pulse_until), (epi.pulse_line, epi.pulse_until));
    }

    #[test]
    fn lmb_and_key_one_same_frame_is_one_hit() {
        let (mut c, mut s) = (CombatState::default(), SkillXp::default());
        if strike_pressed(true, Some(0), true) {
            assert!(land_hit_crossing(&mut c, &mut s, true).0);
        }
        assert_eq!((c.predator_taken, s.xp[COMBAT]), (HIT, XP_PER_LANDED_HIT));
    }

    #[test]
    fn slot_zero_off_heartwood_hits_nothing() {
        let (mut c, mut s, [x, z]) = (CombatState::default(), SkillXp::default(), PREDATOR_HOME);
        for place in [PlaceId::Sanctuary, PlaceId::Depths] {
            assert!(strike_pressed(false, Some(0), true) && !predator_present(place));
            let reach = in_reach(place, &c, x, z);
            assert_eq!(land_hit_crossing(&mut c, &mut s, reach), (false, None));
        }
        assert!(c.predator_taken == 0 && s.xp[COMBAT] == 0);
    }

    #[test]
    fn loot_drops_wire_drop_seam_once_per_defeat() {
        let (mut c, mut s) = (CombatState::default(), SkillXp::default());
        let defeat = |c: &mut CombatState, s: &mut SkillXp| land_hit(c, s, true) && c.predator_taken >= HEALTH && clears_area(PlaceId::Heartwood);
        assert!(!defeat(&mut c, &mut s), "a plain hit is no defeat");
        c.predator_taken = HEALTH - HIT;
        assert!(defeat(&mut c, &mut s) && !defeat(&mut c, &mut s), "once per kill, never after");
        assert!(!clears_area(PlaceId::Sanctuary));
    }

    #[test]
    fn music_wire_slot_latch_hush_and_fade() {
        let (mut l, mut c) = (MusicLatch::default(), CombatState { predator_taken: HEALTH, ..default() });
        (music_latch(&mut l, PlaceId::Heartwood, true, 0.0), music_latch(&mut l, PlaceId::Sanctuary, true, 1.0));
        assert!(!l.armed && music_target(true, &l, &c, 10.0, 1.0) == 0.0, "a Heartwood defeat never arms Sanctuary");
        let mut l = MusicLatch::default();
        (music_latch(&mut l, PlaceId::Sanctuary, false, 0.0), music_latch(&mut l, PlaceId::Sanctuary, true, 1.0));
        assert!(l.armed && music_target(true, &l, &c, 3.0, 1.0) == 0.0, "hush for HOLD_SECS after entry");
        assert!(music_target(true, &l, &c, 6.0, 1.0) == MUSIC_GAIN && music_target(true, &l, &c, 6.0, 0.5) == MUSIC_GAIN * 0.5);
        assert!(music_target(false, &l, &c, 6.0, 1.0) == 0.0 && music_target(true, &l, &c, 6.0, 0.0) == 0.0, "absent or muted");
        c.down_secs = MUSIC_FADE_AT;
        assert!(music_target(true, &l, &c, 6.0, 1.0) == 0.0 && rise_tell(PlaceId::Sanctuary, HEALTH, MUSIC_FADE_AT).is_none());
        let mut level = MUSIC_GAIN;
        for _ in 0..90 { level = music_ramp(level, 0.0, PREDATOR_TELL_SECS / 90.0); }
        assert!(level <= 1e-6 && MUSIC_FADE_AT + PREDATOR_TELL_SECS <= PREDATOR_RESPAWN_SECS - PREDATOR_TELL_SECS, "0 at rise onset");
        (c.down_secs, c.predator_taken) = (1.0, 0);
        assert_eq!(music_target(true, &l, &c, 6.0, 1.0), 0.0, "never while the predator stands");
        (music_latch(&mut l, PlaceId::Heartwood, true, 7.0), music_latch(&mut l, PlaceId::Sanctuary, true, 8.0));
        assert!(!l.armed, "a place change drops the latch");
    }

    #[test]
    fn music_wire_absent_file_spawns_nothing_and_stings_stay_apart() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.insert_resource(Time::<()>::default());
        world.insert_resource(HexTravelState { current: PlaceId::Sanctuary });
        world.insert_resource(CombatState { predator_taken: HEALTH, ..default() });
        world.insert_resource(MusicPresent(false));
        for _ in 0..3 { world.run_system_once(music_bed).unwrap(); }
        assert_eq!(world.query::<&AudioPlayer>().iter(&world).count() + world.query::<&MusicBed>().iter(&world).count(), 0);
        let body = include_str!("combat_core.rs").split("fn music_bed(").nth(1).and_then(|s| s.split("\n}\n").next()).expect("music_bed");
        assert!(body.contains(concat!("assets.load(", "MUSIC_ASSET)")) && !body.contains(concat!("STING", "_ASSET")) && !body.contains(concat!("HIT", "_ASSET")));
        assert_eq!(MUSIC_ASSET, "private/audio/music/after-the-war.ogg");
    }

    #[test]
    fn combat_feel_look_kick_decays_to_zero() {
        let mut pool = SoftRbePool::default();
        pool.kick = pool.kick.max(HIT_KICK);
        let k: Vec<f32> = (0..4).map(|_| { pool.tick_juice(0.125); pool.kick }).collect();
        assert!(k.windows(2).all(|w| w[1] <= w[0]) && pool.kick == 0.0, "the kick decays to 0");
    }

    #[test]
    fn combat_feel_look_damage_and_timing_unchanged() {
        assert!(HEALTH == 200 && HIT == 8 && LUNGE_HIT == 15 && LUNGE_SECS == 1.5 && LUNGE_TELL_SECS == 0.35 && REACH == HARVEST_REACH && HIT_KICK == 0.35);
        assert!(HURT_SPEED != 1.0 && hit_volume(true, None) == Some(HIT_GAIN));
    }

    /// TELL-CADENCE-1 — one Sheltered frame at an exact dt: (sting this frame, lean).
    fn cadence(c: &mut CombatState, armed: &mut bool, reach: bool, dt: f32) -> (bool, f32) {
        predator_tick(c, dt, reach, true, DifficultyTier::Sheltered);
        (tell_arm(armed, reach, tell_visible(c.lunge_timer, reach)), lean_at(c.lunge_timer, reach))
    }
    #[test]
    fn tell_cadence_sting_once_per_entry() {
        let (mut c, mut armed) = (CombatState::default(), false);
        assert!((0..36).filter(|_| cadence(&mut c, &mut armed, true, 0.125).0).count() == 1 && !cadence(&mut c, &mut armed, true, 0.0).0 && c.player_taken == 3 * LUNGE_HIT, "3 wraps, one sting");
    }
    #[test]
    fn tell_cadence_rearms_on_exit() {
        let (mut c, mut armed) = (CombatState::default(), false);
        (0..15).for_each(|_| { cadence(&mut c, &mut armed, true, 0.125); });
        assert!(!cadence(&mut c, &mut armed, false, 0.125).0 && !armed, "leaving reach hides the ring and re-arms");
        assert_eq!((0..12).filter(|_| cadence(&mut c, &mut armed, true, 0.125).0).count(), 1, "one sting on re-entry");
    }
    #[test]
    fn tell_cadence_lean_every_lunge() {
        let (mut c, mut armed, mut per) = (CombatState::default(), false, vec![0.0f32]);
        for _ in 0..36 {
            let (before, lean) = (c.lunge_timer, cadence(&mut c, &mut armed, true, 0.125).1);
            if c.lunge_timer < before { per.push(0.0); }
            if let Some(last) = per.last_mut() { *last = last.max(lean); }
        }
        assert!(per[..3].iter().all(|l| *l > 0.0 && *l <= LUNGE_LEAN), "{per:?}");
    }
    #[test]
    fn tell_cadence_ring_steady_no_blink() {
        let (mut c, mut armed) = (CombatState::default(), false);
        while !cadence(&mut c, &mut armed, true, 0.125).0 {}
        assert!((0..12).all(|_| { cadence(&mut c, &mut armed, true, 0.125); armed }), "steady across the wraps");
        assert!(!(armed && !hides_cues(DifficultyTier::Sworn)) && tell_visible(1.25, true) && !tell_visible(0.125, true));
    }

    #[test]
    fn combat_feel_look_lean_only_inside_the_wind_up() {
        assert!(lean_at(0.125, true) == 0.0 && lean_at(1.0, true) == 0.0 && lean_at(0.5, false) == 0.0 && lean_at(0.0, true) == 0.0);
        let (a, b) = (lean_at(1.2, true), lean_at(1.4, true));
        assert!(0.0 < a && a < b && b <= LUNGE_LEAN && lean_at(1.45, true) <= LUNGE_LEAN);
        assert!(tell_visible(1.2, true) && !tell_visible(1.0, true), "the tell window");
    }

    #[test]
    fn combat_feel_look_hurt_edge_once_per_rise() {
        let mut c = CombatState::default();
        let step = |c: &mut CombatState, dt: f32| { let before = c.player_taken; predator_tick(c, dt, true, true, DifficultyTier::Sheltered); hurt_edge(before, c.player_taken) };
        assert!((0..11).all(|_| !step(&mut c, 0.125)), "no edge before the strike");
        assert!(step(&mut c, 0.125) && !step(&mut c, 0.0), "once on the wrap, not on an unchanged frame");
        assert!(step(&mut c, 3.0) && c.player_taken == 3 * enemy_hit(DifficultyTier::Sheltered, LUNGE_HIT), "two wraps, one edge");
    }

    fn clock_after(start: f32, dt: f32, reach: bool) -> (f32, u32) {
        let mut timer = if reach { start + dt.max(0.0) } else { 0.0 };
        let mut wraps = 0u32;
        while timer >= LUNGE_SECS {
            timer -= LUNGE_SECS;
            wraps += 1;
        }
        (timer, wraps)
    }
    fn due_taken(start: u32, wraps: u32, tier: DifficultyTier) -> u32 {
        let mut taken = start;
        for _ in 0..wraps {
            taken = taken.saturating_add(enemy_hit(tier, LUNGE_HIT)).min(HEALTH);
        }
        taken
    }

    #[test]
    fn jump_dodge_ground_shot_connects_true_and_false() {
        assert!(ground_shot_connects(true));
        assert!(!ground_shot_connects(false));
    }

    #[test]
    fn jump_dodge_airborne_lunge_wraps_clock_tells_and_lean_without_health() {
        let tier = DifficultyTier::Sheltered;
        let mut air = CombatState::default();
        let mut ground = CombatState::default();
        let (mut was_air, mut was_ground) = (false, false);
        for dt in [LUNGE_SECS - LUNGE_TELL_SECS - 1e-3, 2e-3] {
            predator_tick(&mut air, dt, true, false, tier);
            predator_tick(&mut ground, dt, true, true, tier);
            assert_eq!(air.lunge_timer, ground.lunge_timer);
            let tell = tell_visible(air.lunge_timer, true);
            assert_eq!(tell, tell_visible(ground.lunge_timer, true));
            assert_eq!(lean_at(air.lunge_timer, true), lean_at(ground.lunge_timer, true));
            assert_eq!(tell_onset(&mut was_air, tell), tell_onset(&mut was_ground, tell_visible(ground.lunge_timer, true)));
            assert_eq!((air.player_taken, ground.player_taken, air.hurt, ground.hurt), (0, 0, 0, 0));
        }
        assert!(tell_visible(air.lunge_timer, true) && lean_at(air.lunge_timer, true) > 0.0 && lean_at(air.lunge_timer, true) <= LUNGE_LEAN);
        predator_tick(&mut air, LUNGE_TELL_SECS, true, false, tier);
        predator_tick(&mut ground, LUNGE_TELL_SECS, true, true, tier);
        assert_eq!(air.lunge_timer, ground.lunge_timer);
        assert_eq!(lean_at(air.lunge_timer, true), lean_at(ground.lunge_timer, true));
        assert_eq!(tell_visible(air.lunge_timer, true), tell_visible(ground.lunge_timer, true));
        assert_eq!(air.player_taken, 0);
        assert_eq!(ground.player_taken, LUNGE_HIT);
        let mut one = CombatState { player_taken: 11, hurt: 2, ..Default::default() };
        assert!(!predator_tick(&mut one, LUNGE_SECS, true, false, tier));
        assert_eq!((one.player_taken, one.lunge_timer, one.hurt), (11, 0.0, 2));
        assert!(!tell_visible(one.lunge_timer, true) && lean_at(one.lunge_timer, true) == 0.0);
        assert!(!hurt_edge(11, one.player_taken));
        let mut multi = CombatState::default();
        for _ in 0..5 {
            assert!(!predator_tick(&mut multi, LUNGE_SECS, true, false, tier));
        }
        assert_eq!((multi.player_taken, multi.lunge_timer), (0, 0.0));
        let (start, dt) = (0.0f32, LUNGE_SECS * 4.0);
        let (timer, wraps) = clock_after(start, dt, true);
        assert_eq!((timer, wraps), (0.0, 4));
        let mut mega = CombatState::default();
        assert!(!predator_tick(&mut mega, dt, true, false, tier));
        assert_eq!((mega.player_taken, mega.lunge_timer), (0, timer));
        let (start, dt) = (0.05f32, 3.7f32);
        let (timer, wraps) = clock_after(start, dt, true);
        assert_eq!(wraps, 2);
        let mut messy = CombatState { lunge_timer: start, ..Default::default() };
        let before = messy.player_taken;
        predator_tick(&mut messy, dt, true, false, tier);
        assert_eq!(messy.lunge_timer, timer);
        assert_eq!(messy.player_taken, before);
        assert!(!hurt_edge(before, messy.player_taken));
        assert_eq!(lean_at(messy.lunge_timer, true), lean_at(timer, true));
        assert_eq!(tell_visible(messy.lunge_timer, true), tell_visible(timer, true));
    }

    #[test]
    fn jump_dodge_grounded_lunge_keeps_tier_saturation_and_clock() {
        assert_eq!((enemy_hit(DifficultyTier::Sheltered, LUNGE_HIT), enemy_hit(DifficultyTier::Steady, LUNGE_HIT), enemy_hit(DifficultyTier::Sworn, LUNGE_HIT), enemy_hit(DifficultyTier::Unbroken, LUNGE_HIT)), (LUNGE_HIT, LUNGE_HIT, LUNGE_HIT, 17));
        let mut shel = CombatState::default();
        assert!(!predator_tick(&mut shel, LUNGE_SECS, true, true, DifficultyTier::Sheltered) && shel.player_taken == LUNGE_HIT && shel.lunge_timer == 0.0);
        let mut steady = CombatState::default();
        predator_tick(&mut steady, LUNGE_SECS, true, true, DifficultyTier::Steady);
        assert_eq!((steady.player_taken, steady.lunge_timer), (LUNGE_HIT, 0.0));
        let mut unbroken = CombatState::default();
        predator_tick(&mut unbroken, LUNGE_SECS, true, true, DifficultyTier::Unbroken);
        assert_eq!(unbroken.player_taken, 17);
        let mut sat = CombatState::default();
        for _ in 0..13 {
            assert!(!predator_tick(&mut sat, LUNGE_SECS, true, true, DifficultyTier::Sheltered));
        }
        assert_eq!(sat.player_taken, 13 * LUNGE_HIT);
        assert!(predator_tick(&mut sat, LUNGE_SECS, true, true, DifficultyTier::Sheltered));
        assert_eq!(sat.player_taken, HEALTH);
        let (start, dt) = (0.05f32, 3.7f32);
        let (timer, wraps) = clock_after(start, dt, true);
        let mut air = CombatState { lunge_timer: start, ..Default::default() };
        let mut ground = CombatState { lunge_timer: start, ..Default::default() };
        predator_tick(&mut air, dt, true, false, DifficultyTier::Sheltered);
        predator_tick(&mut ground, dt, true, true, DifficultyTier::Sheltered);
        assert_eq!(air.lunge_timer, timer);
        assert_eq!(ground.lunge_timer, timer);
        assert_eq!(air.player_taken, 0);
        assert_eq!(ground.player_taken, due_taken(0, wraps, DifficultyTier::Sheltered));
        let mut neg = CombatState { lunge_timer: 0.2, player_taken: 5, ..Default::default() };
        predator_tick(&mut neg, -0.5, true, true, DifficultyTier::Sheltered);
        assert_eq!((neg.lunge_timer, neg.player_taken), (0.2, 5), "dt.max(0.0)");
    }

    #[test]
    fn jump_dodge_out_of_reach_resets_either_ground_bool() {
        for grounded in [false, true] {
            let mut c = CombatState { lunge_timer: 0.7, player_taken: 40, hurt: 3, ..Default::default() };
            assert!(!predator_tick(&mut c, 3.0, false, grounded, DifficultyTier::Sheltered));
            assert_eq!((c.lunge_timer, c.player_taken, c.hurt), (0.0, 40, 3));
            assert_eq!(clock_after(0.7, 3.0, false), (0.0, 0));
            let mut held = CombatState { lunge_timer: 0.2, ..Default::default() };
            predator_tick(&mut held, -1.0, true, grounded, DifficultyTier::Sheltered);
            assert_eq!((held.lunge_timer, held.player_taken), (0.2, 0));
        }
    }

    #[test]
    fn jump_dodge_crossing_pays_only_the_grounded_due_not_stored_air() {
        let mut c = CombatState::default();
        for _ in 0..3 {
            assert!(!predator_tick(&mut c, LUNGE_SECS, true, false, DifficultyTier::Sheltered));
        }
        assert_eq!((c.player_taken, c.lunge_timer), (0, 0.0));
        assert!(!predator_tick(&mut c, 0.0, true, true, DifficultyTier::Sheltered));
        assert_eq!(c.player_taken, 0);
        let half = LUNGE_SECS * 0.5;
        assert!(!predator_tick(&mut c, half, true, true, DifficultyTier::Sheltered));
        assert_eq!((c.player_taken, c.lunge_timer), (0, half));
        assert!(!predator_tick(&mut c, LUNGE_SECS - half, true, true, DifficultyTier::Sheltered));
        assert_eq!((c.player_taken, c.lunge_timer), (LUNGE_HIT, 0.0), "jump avoids due damage but no future immune");
        let mut mid = CombatState { lunge_timer: 1.3, player_taken: 10, ..Default::default() };
        predator_tick(&mut mid, 0.1, true, false, DifficultyTier::Sheltered);
        assert_eq!((mid.player_taken, mid.lunge_timer), (10, 1.4));
        assert!(!hurt_edge(10, mid.player_taken));
        predator_tick(&mut mid, 0.1, true, true, DifficultyTier::Sheltered);
        assert_eq!((mid.player_taken, mid.lunge_timer), (10 + LUNGE_HIT, 0.0));
        assert!(hurt_edge(10, mid.player_taken));
    }

    #[test]
    fn jump_dodge_already_dead_stays_defeated_and_near_dead_airborne_does_not() {
        let mut near = CombatState { player_taken: HEALTH - LUNGE_HIT, hurt: 4, ..Default::default() };
        assert!(!predator_tick(&mut near, LUNGE_SECS * 4.0, true, false, DifficultyTier::Sheltered));
        assert_eq!((near.player_taken, near.lunge_timer, near.hurt), (HEALTH - LUNGE_HIT, 0.0, 4));
        let mut grounded_near = CombatState { player_taken: HEALTH - LUNGE_HIT, ..Default::default() };
        assert!(predator_tick(&mut grounded_near, LUNGE_SECS, true, true, DifficultyTier::Sheltered));
        assert_eq!(grounded_near.player_taken, HEALTH);
        let mut dead = CombatState { player_taken: HEALTH, hurt: 1, lunge_timer: 0.2, ..Default::default() };
        let (timer, _) = clock_after(0.2, LUNGE_SECS * 3.0, true);
        assert!(predator_tick(&mut dead, LUNGE_SECS * 3.0, true, false, DifficultyTier::Unbroken));
        assert_eq!((dead.player_taken, dead.hurt, dead.lunge_timer), (HEALTH, 1, timer));
        let mut dead_ground = CombatState { player_taken: HEALTH, ..Default::default() };
        assert!(predator_tick(&mut dead_ground, 0.0, true, true, DifficultyTier::Sheltered));
        assert_eq!(dead_ground.player_taken, HEALTH);
    }

    #[test]
    fn jump_dodge_hurt_edge_only_on_real_damage() {
        let mut c = CombatState::default();
        let before = c.player_taken;
        predator_tick(&mut c, LUNGE_SECS, true, false, DifficultyTier::Sheltered);
        assert!(!hurt_edge(before, c.player_taken));
        let before = c.player_taken;
        predator_tick(&mut c, LUNGE_SECS, true, true, DifficultyTier::Sheltered);
        assert!(hurt_edge(before, c.player_taken) && c.player_taken == LUNGE_HIT);
        let before = c.player_taken;
        predator_tick(&mut c, 0.0, true, true, DifficultyTier::Sheltered);
        assert!(!hurt_edge(before, c.player_taken));
    }

    fn run_predator_lunge(y: f32, grounded: bool, taken: u32, timer: f32, secs: f32, hurt: u32) -> World {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(secs));
        world.insert_resource(time);
        world.insert_resource(HexTravelState { current: PlaceId::Heartwood });
        world.insert_resource(LaunchDoor::InYard);
        let [x, z] = PREDATOR_HOME;
        world.insert_resource(SoftPresence { position: Vec3::new(x, y, z), velocity: Vec3::ZERO, grounded, prev_tick: None, curr_tick: None });
        world.insert_resource(CombatState { player_taken: taken, lunge_timer: timer, hurt, ..Default::default() });
        world.insert_resource(FirstHarvestEpiphany::default());
        world.clear_trackers();
        world.run_system_once(predator_lunge).unwrap();
        world
    }

    /// COMBAT-FEEL-1 — Comfort Low turns reduced_motion on as part of its preset bundle, and the saved settings hold ONE bool, so a Low
    /// default cannot be told from a player's own choice. This pins that fact and the resulting feel; telling them apart needs a new
    /// persisted field (a wider settings change), which this card does not make.
    #[test]
    fn cf1_low_default_reduced_motion_is_the_same_flag_as_the_players_own_choice() {
        use shared::local_settings::{GraphicsPreset, LocalSettings};
        let mut low = LocalSettings::peace_defaults();
        low.set_graphics_preset(GraphicsPreset::Low);
        assert!(low.reduced_motion, "Low's preset bundle sets reduced motion");
        let default_feel = (hit_stop_secs(low.graphics_preset, low.reduced_motion), knock_m(low.graphics_preset, low.reduced_motion));
        assert_eq!(default_feel, (0.025, 0.0), "Low default: half the 0.05 s stop, no shove");
        let mut chosen = LocalSettings::peace_defaults();
        chosen.set_graphics_preset(GraphicsPreset::Low);
        chosen.reduced_motion = true; // a player who "turned it on" on Low writes the very same state
        assert_eq!(chosen.reduced_motion, low.reduced_motion);
        low.toggle_reduced_motion(); // a Low player who turns it OFF gets the full Low feel
        assert_eq!((hit_stop_secs(low.graphics_preset, low.reduced_motion), knock_m(low.graphics_preset, low.reduced_motion)), (0.05, 0.20));
        let mut med = LocalSettings::peace_defaults();
        assert!(!med.reduced_motion);
        med.toggle_reduced_motion(); // Medium and High never set the flag themselves, so on there it is the player's own choice
        assert_eq!((hit_stop_secs(med.graphics_preset, med.reduced_motion), knock_m(med.graphics_preset, med.reduced_motion)), (0.03, 0.0));
    }

    #[test]
    fn cf1_predator_lunge_opens_the_counter_on_a_jumped_lunge_only() {
        use bevy::ecs::system::RunSystemOnce;
        for (grounded, want) in [(false, true), (true, false)] {
            let mut world = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_secs_f32(0.02));
            world.insert_resource(time);
            world.insert_resource(HexTravelState { current: PlaceId::Heartwood });
            world.insert_resource(LaunchDoor::InYard);
            let [x, z] = PREDATOR_HOME;
            world.insert_resource(SoftPresence { position: Vec3::new(x, if grounded { 0.0 } else { 0.8 }, z), velocity: Vec3::ZERO, grounded, prev_tick: None, curr_tick: None });
            world.insert_resource(CombatState { lunge_timer: LUNGE_SECS - 0.01, ..Default::default() });
            world.insert_resource(FirstHarvestEpiphany::default());
            world.insert_resource(HitFeel { last_reach: true, ..Default::default() });
            world.run_system_once(predator_lunge).unwrap();
            let f = *world.resource::<HitFeel>();
            assert_eq!(f.counter_until > 0.0, want, "grounded {grounded}: {f:?}");
            assert!(f.last_reach);
            assert_eq!(world.resource::<CombatState>().player_taken > 0, grounded, "a grounded lunge still lands, the jumped one misses");
        }
    }
    #[test]
    fn jump_dodge_predator_lunge_reads_presence_grounded() {
        let mut air = run_predator_lunge(0.0, false, 30, 0.0, LUNGE_SECS, 7);
        let c = air.resource::<CombatState>();
        assert_eq!((c.player_taken, c.hurt, c.lunge_timer, c.predator_taken, c.strikes, c.respawned, c.down_secs), (30, 7, 0.0, 0, 0, false, 0.0));
        let p = air.resource::<SoftPresence>();
        assert!(!p.grounded && p.position == Vec3::new(PREDATOR_HOME[0], 0.0, PREDATOR_HOME[1]) && p.velocity == Vec3::ZERO && p.prev_tick.is_none() && p.curr_tick.is_none());
        let epi = air.resource::<FirstHarvestEpiphany>();
        assert!(epi.pulse_line.is_empty() && epi.pulse_until == 0.0);
        assert_eq!(air.query::<&AudioPlayer>().iter(&air).count(), 0, "hurt edge sound not on a miss");
        assert!(!air.is_resource_changed::<SoftPresence>() && !air.is_resource_changed::<FirstHarvestEpiphany>());
        let high = run_predator_lunge(6.0, true, 0, 0.0, LUNGE_SECS, 0);
        let c = high.resource::<CombatState>();
        assert_eq!((c.player_taken, c.hurt), (LUNGE_HIT, 1));
        let p = high.resource::<SoftPresence>();
        assert!(p.grounded && p.position == Vec3::new(PREDATOR_HOME[0], 6.0, PREDATOR_HOME[1]) && p.velocity == Vec3::ZERO);
        let epi = high.resource::<FirstHarvestEpiphany>();
        assert_eq!(epi.pulse_line, hurt_line(LUNGE_HIT));
        assert_eq!(epi.pulse_until, high.resource::<Time>().elapsed_secs_f64() + CUE_SECS);
        let mut near = run_predator_lunge(1.5, false, HEALTH - LUNGE_HIT, 0.0, LUNGE_SECS * 4.0, 0);
        let c = near.resource::<CombatState>();
        assert_eq!((c.player_taken, c.hurt, c.lunge_timer), (HEALTH - LUNGE_HIT, 0, 0.0));
        let p = near.resource::<SoftPresence>();
        assert!(!p.grounded && p.position == Vec3::new(PREDATOR_HOME[0], 1.5, PREDATOR_HOME[1]));
        assert!(near.resource::<FirstHarvestEpiphany>().pulse_line.is_empty());
        assert_eq!(near.query::<&AudioPlayer>().iter(&near).count(), 0);
        let dead = run_predator_lunge(3.0, false, HEALTH, 0.0, LUNGE_SECS, 0);
        assert_eq!(dead.resource::<CombatState>().player_taken, 0);
        let p = dead.resource::<SoftPresence>();
        assert!(p.grounded && p.velocity == Vec3::ZERO);
        assert_eq!((p.position.x, p.position.z), (HEARTWOOD_ENTRANCE[0], HEARTWOOD_ENTRANCE[1]));
        assert_eq!(dead.resource::<FirstHarvestEpiphany>().pulse_line, wake_cue());
    }

    #[test]
    fn hit_grants_xp_kill_does_not() {
        let (mut c, mut s) = (CombatState::default(), SkillXp::default());
        assert!(!land_hit(&mut c, &mut s, false) && s.xp[COMBAT] == 0, "a miss pays nothing");
        assert!(land_hit(&mut c, &mut s, true) && s.xp[COMBAT] == XP_PER_LANDED_HIT);
        c.predator_taken = HEALTH - HIT;
        assert!(land_hit(&mut c, &mut s, true) && c.predator_taken >= HEALTH);
        assert_eq!(s.xp[COMBAT], 2 * XP_PER_LANDED_HIT, "the kill adds no bonus");
        assert!(!land_hit(&mut c, &mut s, true) && s.xp[COMBAT] == 2 * XP_PER_LANDED_HIT);
    }

    #[test]
    fn predator_never_in_sanctuary_or_depths_and_clear_of_teaching_ground() {
        let (c, [x, z]) = (CombatState::default(), PREDATOR_HOME);
        assert!(in_reach(PlaceId::Heartwood, &c, x, z));
        for place in [PlaceId::Sanctuary, PlaceId::Depths] {
            assert!(!predator_present(place) && !in_reach(place, &c, x, z));
        }
        let home = Vec2::new(x, z);
        let clear = |c: Vec2, r: f32| home.distance(c) > r + REACH;
        assert!(clear(Vec2::from_array(LAMP_DISK_CENTER), LAMP_DISK_RADIUS));
        assert!(clear(Vec2::from_array(WATER_POND_CENTER), WATER_POND_RADIUS));
        assert!(WARD_POST_CENTERS.iter().all(|w| clear(Vec2::new(w[0], w[2]), WARD_USE_RADIUS)));
        let node = Vec2::new(THRESHOLD_NODE_CENTER[0], THRESHOLD_NODE_CENTER[2]);
        assert!(clear(node, THRESHOLD_SHELF_USE_RADIUS));
        assert!(x.abs() + REACH < PLAY_HALF && z.abs() + REACH < PLAY_HALF);
    }

    // VIS-GUARD-1a: the Predator is the one walking body with no feet pin (GROUND-SNAP-1 pinned the grazer, droid, deer and travelers).
    #[test]
    fn vis_guard_1_predator_base_sits_on_the_yard_at_spawn() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<StandardMaterial>>();
        world.run_system_once(spawn_predator).unwrap();
        let (y, h) = { let mut q = world.query_filtered::<(&Transform, &Mesh3d), With<Predator>>(); let (t, m) = q.single(&world).unwrap(); (t.translation.y, m.0.clone()) };
        let min = world.resource::<Assets<Mesh>>().get(&h).unwrap().attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap().iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
        assert!((y + min).abs() <= 0.01, "predator base {} off the yard", y + min);
    }

    // VIS-GUARD-1a: the re-seat and the lunge write x/z only, so the drawn ground under every spot the Predator can stand on must be the flat plate.
    #[test]
    fn vis_guard_1_predator_ground_is_flat_under_every_home_lean_preset_and_realm() {
        use crate::terrain::{ground_offset, play_footprint, terrain_plan};
        use shared::{hex_travel::LOCAL_HEXES, local_settings::GraphicsPreset};
        for place in LOCAL_HEXES { assert_eq!(home_shift(place).y, 0.0, "{place:?} re-seat moves y"); }
        for place in LOCAL_HEXES.into_iter().filter(|p| fight_present(*p)) {
            let [hx, hz] = fight_home(place);
            for k in 0..16 {
                let a = std::f32::consts::TAU * k as f32 / 16.0;
                for lean in [0.0, LUNGE_LEAN] {
                    let (x, z) = (hx + lean * a.cos(), hz + lean * a.sin());
                    assert!(play_footprint(x, z), "{place:?} ({x},{z}) off the plate");
                    for preset in GraphicsPreset::ALL {
                        for realm in [None, Some(0), Some(1), Some(2), Some(3), Some(4)] {
                            let off = ground_offset(x, z, terrain_plan(preset), realm);
                            assert!(off.abs() <= 1e-4, "{place:?} {preset:?} {realm:?} ({x},{z}) ground offset {off}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn defeat_reseats_with_inventory_unchanged() {
        let inv = HumanInventory::default();
        let (slot, seen) = (inv.selected, inv.last_seen_harvests);
        let mut c = CombatState::default();
        assert!(!predator_tick(&mut c, LUNGE_SECS, true, true, DifficultyTier::Sheltered) && c.player_taken == LUNGE_HIT);
        assert!(predator_tick(&mut c, LUNGE_SECS * 14.0, true, true, DifficultyTier::Sheltered), "200 health, 15 per lunge");
        let (position, velocity) = (Vec3::new(-18.0, STAND_HEIGHT, -18.0), Vec3::X);
        let (prev_tick, curr_tick) = (None, None);
        let mut p = SoftPresence { position, velocity, grounded: false, prev_tick, curr_tick };
        reseat_on_defeat(&mut c, &mut p);
        assert_eq!((p.position.x, p.position.z), (HEARTWOOD_ENTRANCE[0], HEARTWOOD_ENTRANCE[1]));
        assert!(c.player_taken == 0 && p.grounded && p.velocity == Vec3::ZERO);
        assert!(inv.selected == slot && inv.last_seen_harvests == seen);
    }

    #[test]
    fn hit_prints_remaining_and_real_xp() {
        let (mut c, mut s) = (CombatState::default(), SkillXp::default());
        assert!(land_hit(&mut c, &mut s, true));
        let line = fire_cue(PlaceId::Heartwood, &c, true, s.xp[COMBAT]).unwrap();
        let want = format!("{PREDATOR_NAME} {} / {HEALTH} · +{XP_PER_LANDED_HIT} combat XP", HEALTH - HIT);
        assert_eq!(line, want);
        c.predator_taken = HEALTH;
        assert_eq!(fire_cue(PlaceId::Heartwood, &c, true, 0).unwrap(), format!("{PREDATOR_NAME} is down"));
    }

    #[test]
    fn at_xp_cap_no_unpaid_xp_printed() {
        let (mut c, mut s) = (CombatState::default(), SkillXp::default());
        s.xp[COMBAT] = crate::skill_xp::XP_CAP;
        let before = s.xp[COMBAT];
        assert!(land_hit(&mut c, &mut s, true));
        let line = fire_cue(PlaceId::Heartwood, &c, true, s.xp[COMBAT] - before).unwrap();
        assert_eq!(line, format!("{PREDATOR_NAME} {} / {HEALTH}", HEALTH - HIT));
        assert!(!line.contains("XP"));
    }

    #[test]
    fn combat_text_acceptance_t4_t5_hooks() {
        use crate::combat_text::{hook_lunge_after, hook_player_strike, CombatTextKind, CombatTextQueue};
        let (mut q, mut c) = (CombatTextQueue::default(), CombatState::default());
        hook_player_strike(&mut q, PlaceId::Sanctuary, 0, 0, false, Vec3::ZERO);
        assert!(q.events.len() == 1 && fire_cue(PlaceId::Sanctuary, &c, false, 0).is_none());
        c.lunge_timer = LUNGE_SECS;
        let b = c.player_taken;
        predator_tick(&mut c, 0.0, true, true, DifficultyTier::Unbroken);
        hook_lunge_after(&mut q, b, c.player_taken, 1, true, Vec3::ZERO, PREDATOR_NAME);
        assert_eq!(q.events.last().unwrap().amount, c.player_taken - b);
        c.lunge_timer = LUNGE_SECS;
        let b2 = c.player_taken;
        predator_tick(&mut c, 0.0, true, false, DifficultyTier::Sheltered);
        hook_lunge_after(&mut q, b2, c.player_taken, 1, false, Vec3::ZERO, PREDATOR_NAME);
        assert_eq!(q.events.last().unwrap().kind, CombatTextKind::EnemyMissed);
    }

    #[test]
    fn miss_only_in_heartwood_with_predator_up() {
        let mut c = CombatState::default();
        assert_eq!(fire_cue(PlaceId::Heartwood, &c, false, 0), Some(format!("Missed {PREDATOR_NAME}")));
        assert_eq!(fire_cue(PlaceId::Sanctuary, &c, false, 0), None);
        c.predator_taken = HEALTH;
        assert_eq!(fire_cue(PlaceId::Heartwood, &c, false, 0), None, "predator down");
    }

    #[test]
    fn defeat_writes_wake_line() {
        let _env = crate::test_env::lock();
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(LUNGE_SECS));
        world.insert_resource(time);
        let mut travel = HexTravelState::default();
        travel.current = PlaceId::Heartwood;
        world.insert_resource(travel);
        world.insert_resource(LaunchDoor::InYard);
        let [x, z] = PREDATOR_HOME;
        world.insert_resource(SoftPresence { position: Vec3::new(x, STAND_HEIGHT, z), ..Default::default() });
        world.insert_resource(CombatState { player_taken: HEALTH - LUNGE_HIT, ..Default::default() });
        world.insert_resource(FirstHarvestEpiphany::default());
        world.run_system_once(predator_lunge).unwrap();
        assert_eq!(world.resource::<FirstHarvestEpiphany>().pulse_line, wake_cue());
        assert_eq!(world.resource::<CombatState>().player_taken, 0);
    }

    #[test]
    fn sanctuary_tints_only_in_sanctuary_and_globals_unchanged() {
        assert_eq!((PREDATOR_COLOR, FLASH_COLOR, LUNGE_TELL_COLOR), (Color::srgb(0.81, 0.62, 0.55), Color::srgb(1.0, 0.96, 0.9), Color::srgb(0.86, 0.85, 0.82)), "P1 globals unchanged");
        for p in [PlaceId::Heartwood, PlaceId::Depths] { assert!([0.0, 0.5, 1.0].iter().all(|s| flash_color_at(p, *s) == flash_color(*s)) && tell_colors(p) == (PREDATOR_COLOR, FLASH_COLOR, LUNGE_TELL_COLOR)); }
        assert_eq!((flash_color_at(PlaceId::Sanctuary, 0.0), tell_colors(PlaceId::Sanctuary)), (SANCTUARY_PREDATOR_COLOR, (SANCTUARY_PREDATOR_COLOR, SANCTUARY_FLASH_COLOR, SANCTUARY_LUNGE_TELL_COLOR)));
    }
    #[test]
    fn sanctuary_tint_on_entry_and_restore_on_leaving() {
        let _env = crate::test_env::lock();
        let mut world = World::new();
        world.insert_resource(Time::<()>::default());
        world.insert_resource(SoftPresence::default());
        world.init_resource::<CombatState>();
        world.init_resource::<Assets<StandardMaterial>>();
        let (body, ring) = { let mut a = world.resource_mut::<Assets<StandardMaterial>>(); (a.add(PREDATOR_COLOR), a.add(LUNGE_TELL_COLOR)) };
        world.spawn((MeshMaterial3d(body.clone()), Predator));
        world.spawn((MeshMaterial3d(ring.clone()), LungeTell));
        let (id, mut travel) = (world.register_system(predator_lunge), HexTravelState::default());
        let base = |w: &World, h: &Handle<StandardMaterial>| w.resource::<Assets<StandardMaterial>>().get(h).unwrap().base_color;
        for (place, want) in [(PlaceId::Sanctuary, (SANCTUARY_PREDATOR_COLOR, SANCTUARY_LUNGE_TELL_COLOR)), (PlaceId::Heartwood, (PREDATOR_COLOR, LUNGE_TELL_COLOR))] {
            travel.current = place;
            world.insert_resource(travel.clone());
            world.run_system(id).unwrap();
            assert_eq!((base(&world, &body), base(&world, &ring)), want, "{place:?}");
        }
    }
    #[test]
    fn sanctuary_pillar_takes_the_body_tint_and_restores() {
        let _env = crate::test_env::lock();
        let mut world = World::new();
        world.insert_resource(Time::<()>::default()); world.insert_resource(SoftPresence::default()); world.init_resource::<CombatState>(); world.init_resource::<Assets<StandardMaterial>>();
        let (pillar, ring) = { let mut a = world.resource_mut::<Assets<StandardMaterial>>(); (a.add(PREDATOR_COLOR), a.add(LUNGE_TELL_COLOR)) };
        world.spawn((MeshMaterial3d(pillar.clone()), RiseTell)); world.spawn((MeshMaterial3d(ring.clone()), LungeTell));
        let (id, mut travel) = (world.register_system(predator_lunge), HexTravelState::default());
        for (place, want) in [(PlaceId::Sanctuary, (SANCTUARY_PREDATOR_COLOR, SANCTUARY_LUNGE_TELL_COLOR)), (PlaceId::Heartwood, (PREDATOR_COLOR, LUNGE_TELL_COLOR))] { travel.current = place; world.insert_resource(travel.clone()); world.run_system(id).unwrap(); let m = world.resource::<Assets<StandardMaterial>>(); assert_eq!((m.get(&pillar).unwrap().base_color, m.get(&ring).unwrap().base_color), want, "{place:?}"); }
    }
    #[test]
    fn hurt_readout_line_and_matcher() {
        assert!(hurt_line(LUNGE_HIT) == "You 185 / 200" && hurt_line(enemy_hit(DifficultyTier::Unbroken, LUNGE_HIT)) == "You 183 / 200" && hurt_line(HEALTH + 5) == "You 0 / 200");
        assert!([hurt_line(LUNGE_HIT), hurt_line(HEALTH + 5)].iter().all(|l| is_hurt_line(l) && ["loot", "instance", "heroic", "mythic", "rebirth", "outrider", "online"].iter().all(|w| !l.to_lowercase().contains(w))));
        assert!([wake_cue(), wake_cue_at(PlaceId::Sanctuary), fire_cue(PlaceId::Heartwood, &CombatState::default(), true, 0).unwrap(), LUNGE_TELL_TEXT.into(), "You +5 / 200".into(), "You 1x / 200".into(), String::new()].iter().all(|l| !is_hurt_line(l)));
    }
    #[test]
    fn hurt_readout_only_on_a_free_slot() {
        let (s, fire) = (DifficultyTier::Sheltered, format!("{PREDATOR_NAME} 185 / 200"));
        assert!(hurt_pulse(s, "", 0.25, 0.25, LUNGE_HIT).as_deref() == Some("You 185 / 200") && hurt_pulse(s, &fire, 0.5, 0.25, LUNGE_HIT).is_none() && hurt_pulse(s, &wake_cue(), 0.5, 0.25, LUNGE_HIT).is_none() && hurt_pulse(s, &fire, 0.5, 0.5, LUNGE_HIT).is_some(), "a live wake line is kept");
        assert_eq!(hurt_pulse(s, &hurt_line(LUNGE_HIT), 0.5, 0.25, 2 * LUNGE_HIT).as_deref(), Some("You 170 / 200"), "a hurt line replaces a hurt line");
    }
    #[test]
    fn hurt_readout_hidden_on_sworn_and_unbroken() { assert!(crate::difficulty::TIERS.iter().all(|t| hurt_pulse(*t, "", 0.0, 0.25, LUNGE_HIT).is_some() != hides_cues(*t))); }
    #[test]
    fn hurt_frame_writes_the_readout() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f64(0.125));
        world.insert_resource(time);
        world.insert_resource(HexTravelState { current: PlaceId::Heartwood });
        world.insert_resource(LaunchDoor::InYard);
        world.insert_resource(SoftPresence { position: Vec3::new(PREDATOR_HOME[0], STAND_HEIGHT, PREDATOR_HOME[1]), ..Default::default() });
        world.insert_resource(CombatState { lunge_timer: 1.4, ..Default::default() });
        world.insert_resource(FirstHarvestEpiphany::default());
        world.run_system_once(predator_lunge).unwrap();
        let (epi, c) = (world.resource::<FirstHarvestEpiphany>(), world.resource::<CombatState>()); assert!(c.player_taken == LUNGE_HIT && epi.pulse_line == "You 185 / 200" && epi.pulse_until == 0.125 + CUE_SECS);
    }

    #[test]
    fn no_write_on_a_frame_without_an_event() {
        let _env = crate::test_env::lock();
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.insert_resource(Time::<()>::default());
        world.insert_resource(HexTravelState::default());
        world.insert_resource(SoftPresence::default());
        world.insert_resource(CombatState::default());
        world.insert_resource(SkillXp::default());
        world.insert_resource(FirstHarvestEpiphany::default());
        world.clear_trackers();
        world.run_system_once(combat_fire).unwrap();
        world.run_system_once(predator_lunge).unwrap();
        assert!(!world.is_resource_changed::<FirstHarvestEpiphany>());
    }

    #[test]
    fn combat_lines_never_read_as_tend_breathe() {
        let (up, down) = (CombatState::default(), CombatState { predator_taken: HEALTH, ..Default::default() });
        let hits = [(&up, true, XP_PER_LANDED_HIT), (&up, true, 0), (&up, false, 0), (&down, true, 0)];
        let cues = hits.map(|(c, hit, xp)| fire_cue(PlaceId::Heartwood, c, hit, xp).unwrap());
        for line in cues.into_iter().chain([wake_cue()]) {
            assert!(!crate::mercy_harvest_nodes::pulse_line_is_tend_breathe(&line), "{line}");
        }
    }

    #[test]
    fn crossing_hit_prints_level_line_and_kill_joins_it() {
        let step = crate::skill_xp::XP_CURVE_STEP;
        for (taken, want) in [(0, String::new()), (HEALTH - HIT, format!("{PREDATOR_NAME} is down · "))] {
            let (mut c, mut s) = (CombatState { predator_taken: taken, ..Default::default() }, SkillXp::default());
            s.xp[COMBAT] = step - XP_PER_LANDED_HIT;
            let (hit, level) = land_hit_crossing(&mut c, &mut s, true);
            let line = fire_line(PlaceId::Heartwood, &c, hit, XP_PER_LANDED_HIT, level).unwrap();
            assert_eq!(line, format!("{want}{} · level {}", crate::skill_xp::SKILL_NAMES[COMBAT], level.expect("crossing")));
        }
    }

    #[test]
    fn no_crossing_keeps_feel_pass_cues() {
        let (mut c, mut s) = (CombatState::default(), SkillXp::default());
        let (hit, level) = land_hit_crossing(&mut c, &mut s, true);
        assert_eq!(level, None);
        assert_eq!(fire_line(PlaceId::Heartwood, &c, hit, 10, level), fire_cue(PlaceId::Heartwood, &c, hit, 10));
        assert_eq!(fire_line(PlaceId::Heartwood, &c, false, 0, Some(2)), Some(format!("Missed {PREDATOR_NAME}")));
        let down = CombatState { predator_taken: HEALTH, ..Default::default() };
        assert_eq!(fire_line(PlaceId::Heartwood, &down, true, 0, None), Some(format!("{PREDATOR_NAME} is down")));
    }

    #[test]
    fn restored_combat_xp_prints_nothing() {
        let _env = crate::test_env::lock();
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.insert_resource(Time::<()>::default());
        world.insert_resource(HexTravelState::default());
        world.insert_resource(SoftPresence::default());
        world.insert_resource(CombatState::default());
        let mut s = SkillXp::default();
        s.xp = crate::skill_xp::with_smithing(crate::skill_xp::with_mining(crate::skill_xp::with_skinning(crate::skill_xp::skills_with_combat_on_load(None, Some(5 * crate::skill_xp::XP_CURVE_STEP), 0, 0), None), None), None);
        assert!(s.xp[COMBAT] > 0);
        world.insert_resource(s);
        world.insert_resource(FirstHarvestEpiphany::default());
        world.clear_trackers();
        world.run_system_once(combat_fire).unwrap();
        assert!(!world.is_resource_changed::<FirstHarvestEpiphany>());
        assert!(world.resource::<FirstHarvestEpiphany>().pulse_line.is_empty());
    }

    /// Helper-level replay (not an App test): press out of reach, reach arrives at `reach_at`.
    fn replay(fps: f64, reach_at: f64) -> (u32, u32, Option<String>) {
        let (mut buf, mut c, mut s) = (StrikeBuffer::default(), CombatState::default(), SkillXp::default());
        let (step, tick, mut hits, mut line) = (1.0 / fps, 1.0 / crate::feel_move::SIM_HZ, 0, None);
        let (mut vt, mut ft) = (0.0, 0.0);
        for frame in 0..(fps as u32) {
            let mut ticks = Vec::new();
            while ft + tick <= vt {
                ft += tick;
                ticks.push((ft, ft >= reach_at));
            }
            let (before, reach) = (s.xp[COMBAT], vt >= reach_at);
            if strike_buffer_step(&mut buf, &ticks, (frame == 0, true, true, reach), ft) {
                let (hit, level) = land_hit_crossing(&mut c, &mut s, reach);
                hits += u32::from(hit);
                line = fire_line(PlaceId::Heartwood, &c, hit, s.xp[COMBAT] - before, level).or(line);
            }
            vt += step;
        }
        (hits, s.xp[COMBAT], line)
    }

    #[test]
    fn buffered_strike_same_at_30_and_144_fps() {
        let slow = replay(30.0, 0.06);
        assert_eq!(slow, replay(144.0, 0.06));
        assert_eq!((slow.0, slow.1), (1, XP_PER_LANDED_HIT));
        let want = CombatState { predator_taken: HIT, ..Default::default() };
        assert_eq!(slow.2, fire_cue(PlaceId::Heartwood, &want, true, XP_PER_LANDED_HIT));
    }

    #[test]
    fn buffered_strike_expires_past_window() {
        assert!([30.0, 144.0].into_iter().all(|fps| replay(fps, USE_BUFFER_SECS + 0.05).0 == 0));
    }

    #[test]
    fn zero_or_many_ticks_in_a_frame_is_one_hit() {
        let open = (false, true, true, true);
        let mut buf = StrikeBuffer { until: None, fire: true };
        assert!(strike_buffer_step(&mut buf, &[], open, 0.0) && !strike_buffer_step(&mut buf, &[], open, 0.0));
        let mut buf = StrikeBuffer { until: Some(USE_BUFFER_SECS), fire: false };
        let many = [(0.01, true), (0.02, true), (0.03, true)];
        assert!(strike_buffer_step(&mut buf, &many, open, 0.03) && !strike_buffer_step(&mut buf, &many, open, 0.04));
        let mut buf = StrikeBuffer { until: None, fire: true };
        assert!(strike_buffer_step(&mut buf, &[], (true, true, true, true), 0.0), "edge + pulse is one strike");
        assert_eq!(buf, StrikeBuffer::default());
    }

    #[test]
    fn closed_gate_on_consume_writes_nothing() {
        for terms in [(false, false, true, true), (false, true, false, true), (false, true, true, false)] {
            let mut buf = StrikeBuffer { until: Some(USE_BUFFER_SECS), fire: true };
            assert!(!strike_buffer_step(&mut buf, &[], terms, 0.0));
            assert_eq!(buf, StrikeBuffer::default());
        }
    }

    #[test]
    fn slots_one_to_three_never_arm() {
        for slot in [Some(1), Some(2), Some(3)] {
            let mut buf = StrikeBuffer::default();
            let press = strike_pressed(false, slot, true);
            assert!(!strike_buffer_step(&mut buf, &[], (press, true, true, false), 0.0) && buf.until.is_none());
        }
    }

    #[test]
    fn level_lines_never_read_as_tend_breathe() {
        let down = CombatState { predator_taken: HEALTH, ..Default::default() };
        let joined = fire_line(PlaceId::Heartwood, &down, true, XP_PER_LANDED_HIT, Some(2)).unwrap();
        for line in [level_up_line(COMBAT, 2), joined] {
            assert!(!crate::mercy_harvest_nodes::pulse_line_is_tend_breathe(&line), "{line}");
        }
    }

    #[test]
    fn lunge_tell_opens_at_the_window_edge() {
        assert!(tell_visible(LUNGE_SECS - LUNGE_TELL_SECS, true));
    }

    #[test]
    fn lunge_tell_closed_just_below_the_window() {
        assert!(!tell_visible(LUNGE_SECS - LUNGE_TELL_SECS - 1e-3, true));
    }

    #[test]
    fn lunge_tell_closed_after_the_wrap() {
        let mut c = CombatState { lunge_timer: 0.59, ..Default::default() };
        predator_tick(&mut c, 0.02, true, true, DifficultyTier::Sheltered);
        assert!(c.lunge_timer < LUNGE_SECS - LUNGE_TELL_SECS, "{}", c.lunge_timer);
        assert!(!tell_visible(c.lunge_timer, true));
    }

    #[test]
    fn lunge_tell_closed_when_reach_is_lost() {
        assert!(!tell_visible(LUNGE_SECS - 1e-3, false));
    }

    #[test]
    fn lunge_tell_ring_matches_reach() {
        let ring = lunge_tell_ring();
        assert_eq!(ring.len(), 20);
        let home = Vec2::from_array(PREDATOR_HOME);
        for at in ring {
            assert!((Vec2::new(at.x, at.z).distance(home) - REACH).abs() < 1e-4, "{at}");
            assert_eq!(at.y, LUNGE_TELL_LIFT);
        }
    }

    #[test]
    fn flash_strength_edges_and_monotone() {
        assert_eq!((flash_strength(0.0), flash_strength(FLASH_SECS), flash_strength(1.0)), (1.0, 0.0, 0.0));
        let steps: Vec<f32> = (0..=150).map(|ms| flash_strength(ms as f32 * 0.001)).collect();
        assert!(steps.windows(2).all(|w| w[1] <= w[0]), "{steps:?}");
        assert_eq!(flash_color(0.0), PREDATOR_COLOR);
    }

    #[test]
    fn hit_kick_order() {
        assert_eq!((hit_kick(false), hit_kick(true)), (HIT_KICK, KILL_KICK));
        assert!(0.0 < hit_kick(false) && hit_kick(false) < hit_kick(true) && hit_kick(true) < 1.0);
    }

    // COMBAT-FEEL-1 — hit-stop, shove, wind-up, dodge-counter and whiff.
    #[test]
    fn cf1_hit_stop_is_bounded_per_comfort_preset_and_halved_under_reduced_motion() {
        use shared::local_settings::GraphicsPreset as P;
        let order = [P::Mobile, P::Low, P::Medium, P::High, P::Ultra].map(|p| hit_stop_secs(p, false));
        assert!(order.iter().all(|s| *s > 0.0 && *s <= HIT_STOP_MAX), "{order:?}");
        assert!(order.windows(2).all(|w| w[0] <= w[1]), "lighter presets stop shorter: {order:?}");
        for p in P::ALL { assert!((hit_stop_secs(p, true) - 0.5 * hit_stop_secs(p, false)).abs() < 1e-6, "{p:?} halved"); }
        assert_eq!(feel_terms(None), (0.0, 0.0), "no settings, no stop and no shove");
    }
    #[test]
    fn cf1_knock_back_eases_out_and_is_off_under_reduced_motion() {
        use shared::local_settings::GraphicsPreset as P;
        for p in P::ALL { assert_eq!(knock_m(p, true), 0.0, "{p:?}"); assert!(knock_m(p, false) > 0.0 && knock_m(p, false) <= 0.35); }
        let (stop, k) = (0.06, 0.3);
        assert_eq!((knock_offset(-0.01, stop, k), knock_offset(0.0, stop, k), knock_offset(0.05, stop, k)), (0.0, k, k));
        assert_eq!(knock_offset(stop + KNOCK_SECS, stop, k), 0.0);
        let tail: Vec<f32> = (0..=10).map(|i| knock_offset(stop + KNOCK_SECS * i as f32 / 10.0, stop, k)).collect();
        assert!(tail.windows(2).all(|w| w[1] <= w[0]) && tail[0] == k, "{tail:?}");
        assert!(tail[5] > 0.0 && tail[5] < 0.5 * k, "it eases out, not a snap: {tail:?}");
        assert_eq!(knock_offset(0.01, stop, 0.0), 0.0);
    }
    #[test]
    fn cf1_windup_crouch_shows_only_during_the_tell() {
        assert_eq!(windup_scale(0.0, true), Vec3::ONE);
        assert_eq!(windup_scale(LUNGE_SECS - LUNGE_TELL_SECS - 1e-3, true), Vec3::ONE);
        assert_eq!(windup_scale(LUNGE_SECS - 1e-4, false), Vec3::ONE, "out of reach, no pose");
        let deep = windup_scale(LUNGE_SECS - 1e-4, true);
        assert!((deep.y - (1.0 - WINDUP_SQUASH)).abs() < 1e-3 && deep.x > 1.0 && deep.z > 1.0, "{deep:?}");
        let mid = windup_scale(LUNGE_SECS - 0.5 * LUNGE_TELL_SECS, true);
        assert!(mid.y < 1.0 && mid.y > deep.y, "the crouch deepens over the tell: {mid:?}");
    }
    #[test]
    fn cf1_dodge_opens_the_counter_only_from_the_wind_up() {
        let late = LUNGE_SECS - 0.01;
        assert!(lunge_dodged(late, 0.02, true, true, false), "jumped the lunge");
        assert!(!lunge_dodged(late, 0.02, true, true, true), "grounded: the lunge lands, no dodge");
        assert!(lunge_dodged(late, 0.02, true, false, true), "stepped out during the tell");
        assert!(!lunge_dodged(0.2, 0.02, true, false, true), "stepped out with no tell up");
        assert!(!lunge_dodged(late, 0.0, true, true, false), "airborne but nothing came due");
        assert!(!lunge_dodged(late, 0.02, false, true, false), "was not in reach last frame");
    }
    #[test]
    fn cf1_counter_changes_no_damage_and_no_xp_and_shows_the_word_only() {
        assert_eq!((HIT, LUNGE_HIT, XP_PER_LANDED_HIT), (8, 15, 10), "COMBAT-FEEL-1 changes no number");
        let prod = include_str!("combat_core.rs").split("\n#[cfg(test)]\nmod tests {").next().unwrap();
        let fire = &prod[prod.find("pub fn combat_fire(").unwrap()..];
        let block = &fire[fire.find("if let (true, Some(mut feel)) = (hit, feel)").unwrap()..];
        let block = &block[..block.find("\n        }\n").unwrap()];
        assert!(["predator_taken", "player_taken", "xp", "skills", "land_hit"].iter().all(|w| !block.contains(w)), "the feel block touches no damage or XP");
        assert!(fire.find("land_hit_geared(").unwrap() < fire.find("if let (true, Some(mut feel))").unwrap(), "the hit is decided before the feel runs");
        let s = shared::local_settings::LocalSettings::peace_defaults();
        let (mut log, mut float) = (crate::combat_text::CombatTextLog::default(), crate::combat_text::CombatTextFloaters::default());
        let ev = crate::combat_text::CombatTextEvent { kind: crate::combat_text::CombatTextKind::Counter, amount: 0, at: Vec3::ZERO, name: PREDATOR_NAME };
        crate::combat_text::apply_event(ev, &s, &mut log, &mut float);
        let lines: Vec<&String> = log.rows.iter().chain(float.active.iter().map(|(l, _, _)| l)).collect();
        assert!(!lines.is_empty() && lines.iter().all(|l| l.as_str() == COUNTER_WORD), "{lines:?}");
        assert!(!COUNTER_WORD.chars().any(|c| c.is_ascii_digit()) && !COUNTER_WORD.to_lowercase().contains("cooldown"));
    }
    #[test]
    fn cf1_a_miss_plays_the_whiff_not_the_swing() {
        assert_eq!(swing_sound(true), (1.0, 1.0));
        let (speed, mul) = swing_sound(false);
        assert!(speed > 1.2 && mul < 1.0 && mul > 0.0, "the whiff is faster and quieter");
        let prod = include_str!("combat_core.rs").split("\n#[cfg(test)]\nmod tests {").next().unwrap();
        let fire = &prod[prod.find("pub fn combat_fire(").unwrap()..];
        assert!(fire.contains("play_swing_as(&mut cmd, assets.as_deref(), mute.as_deref(), hit);"), "the swing call reads the hit");
        assert!(fire.contains(concat!("play_hit", "(&mut cmd, assets.as_deref(), mute.as_deref(), hit && !down);")), "the thud stays on a landed hit only");
    }
    #[test]
    fn cf1_flash_holds_through_the_hit_stop_and_a_counter_kicks_like_a_kill() {
        let (mut app, handle) = flash_app();
        app.insert_resource(HitFeel { stop: 0.06, ..Default::default() });
        step(&mut app, 0.0);
        app.world_mut().resource_mut::<CombatState>().predator_taken = HIT;
        step(&mut app, 0.01);
        step(&mut app, 0.05);
        let full = flash_color_at(PlaceId::Heartwood, 1.0);
        assert_eq!(app.world().resource::<Assets<StandardMaterial>>().get(&handle).unwrap().base_color, full, "still full flash inside the stop");
        step(&mut app, FLASH_SECS + 0.07);
        assert_ne!(app.world().resource::<Assets<StandardMaterial>>().get(&handle).unwrap().base_color, full, "the flash ends after stop + FLASH_SECS");
        app.world_mut().resource_mut::<HitFeel>().counters = 1;
        assert_eq!(step(&mut app, 0.01).0, KILL_KICK, "a counter kicks like a kill");
    }

    /// Bare App: no plugins, one Predator material, one pad. `step` returns (kick, rumbles) per update.
    fn flash_app() -> (App, Handle<StandardMaterial>) {
        let mut app = App::new();
        app.add_message::<GamepadRumbleRequest>()
            .insert_resource(Time::<()>::default())
            .init_resource::<CombatState>()
            .init_resource::<SoftRbePool>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_systems(Update, hit_flash);
        let handle = app.world_mut().resource_mut::<Assets<StandardMaterial>>().add(PREDATOR_COLOR);
        app.world_mut().spawn((MeshMaterial3d(handle.clone()), Predator));
        app.world_mut().spawn(Gamepad::default());
        (app, handle)
    }

    fn step(app: &mut App, secs: f32) -> (f32, usize) {
        app.world_mut().resource_mut::<SoftRbePool>().kick = 0.0;
        app.world_mut().resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f32(secs));
        app.update();
        let rumbles = app.world_mut().resource_mut::<Messages<GamepadRumbleRequest>>().drain().count();
        (app.world().resource::<SoftRbePool>().kick, rumbles)
    }

    fn colour(app: &App, handle: &Handle<StandardMaterial>) -> Color {
        app.world().resource::<Assets<StandardMaterial>>().get(handle).unwrap().base_color
    }

    #[test]
    fn one_rise_is_one_hit_across_zero_one_or_many_updates() {
        let (mut app, handle) = flash_app();
        assert_eq!(step(&mut app, 0.0), (0.0, 0), "no land, no feel");
        app.world_mut().resource_mut::<CombatState>().predator_taken = HIT;
        assert_eq!(step(&mut app, 0.0), (HIT_KICK, 1));
        assert_eq!(colour(&app, &handle), flash_color(1.0), "flash is live");
        for updates in [0, 1, 6] {
            (0..updates).for_each(|_| assert_eq!(step(&mut app, 0.03), (0.0, 0), "no new land"));
        }
        assert_eq!(colour(&app, &handle), PREDATOR_COLOR, "restored exactly");
    }

    #[test]
    fn kill_restores_and_never_tints() {
        let (mut app, handle) = flash_app();
        app.world_mut().resource_mut::<CombatState>().predator_taken = HEALTH - HIT;
        assert_eq!(step(&mut app, 0.0), (HIT_KICK, 1));
        assert_ne!(colour(&app, &handle), PREDATOR_COLOR, "the hit flash is live");
        app.world_mut().resource_mut::<CombatState>().predator_taken = HEALTH;
        assert_eq!(step(&mut app, 0.02), (KILL_KICK, 1));
        assert_eq!(colour(&app, &handle), PREDATOR_COLOR, "kill restores a live flash");
        assert_eq!(step(&mut app, 0.02), (0.0, 0));
        assert_eq!(colour(&app, &handle), PREDATOR_COLOR, "kill never tints");
    }

    #[test]
    fn hit_pulse_scale_rests_at_one_and_peaks_small() {
        assert_eq!([0.0, -0.5, -1.0, f32::NAN].map(hit_pulse_scale), [1.0; 4]);
        let sweep: Vec<f32> = (0..=40).map(|i| hit_pulse_scale(i as f32 / 20.0)).collect();
        assert!(sweep.windows(2).all(|w| w[0] <= w[1]) && sweep[20] <= 1.12 && sweep[40] <= 1.12);
    }

    fn pulse_app() -> (App, Entity, Transform) {
        let (mut app, _) = flash_app();
        let at = Transform::from_xyz(PREDATOR_HOME[0], 0.8, PREDATOR_HOME[1]);
        let mut q = app.world_mut().query_filtered::<Entity, With<Predator>>();
        let e = q.single(app.world()).unwrap();
        app.world_mut().entity_mut(e).insert(at);
        (app, e, at)
    }
    #[test]
    fn hit_pulse_scales_restores_one_never_moves_or_changes_reach() {
        let (mut app, e, at) = pulse_app();
        app.world_mut().resource_mut::<CombatState>().predator_taken = HIT;
        step(&mut app, 0.0);
        let t = *app.world().get::<Transform>(e).unwrap();
        assert!(t.scale.x > 1.0 && (t.translation, t.rotation) == (at.translation, at.rotation));
        // in_reach takes no Transform (PREDATOR_HOME plus REACH): same answer at pulse peak and at rest.
        let ([x, z], ds) = (PREDATOR_HOME, [0.0, REACH, 2.0 * REACH]);
        let reach = |c: &CombatState| ds.map(|d| in_reach(PlaceId::Heartwood, c, x + d, z));
        let at_peak = reach(app.world().resource());
        step(&mut app, FLASH_SECS + 0.01);
        assert_eq!(reach(app.world().resource()), at_peak);
        assert_eq!(*app.world().get::<Transform>(e).unwrap(), at);
    }

    #[test]
    fn two_quick_hits_never_exceed_pulse_peak() {
        let (mut app, e, _) = pulse_app();
        for (taken, dt) in [(HIT, 0.0), (HIT, 0.02), (2 * HIT, 0.0), (2 * HIT, 0.03)] {
            app.world_mut().resource_mut::<CombatState>().predator_taken = taken;
            step(&mut app, dt);
            assert!(app.world().get::<Transform>(e).unwrap().scale.max_element() <= 1.12);
        }
    }

    #[test]
    fn respawn_step_edges() {
        let down = |at: f32| respawn_step(0.0, at, true);
        assert_eq!(down(PREDATOR_RESPAWN_SECS - 0.01), (PREDATOR_RESPAWN_SECS - 0.01, false));
        assert_eq!(down(PREDATOR_RESPAWN_SECS), (0.0, true), "fires at 30 s");
        assert_eq!(respawn_step(29.0, 1.0, true), (0.0, true));
        assert_eq!(respawn_step(12.0, 5.0, false), (0.0, false), "no tick while alive");
        assert_eq!(respawn_step(12.0, 0.0, true), (12.0, false), "dt 0 inert");
        assert_eq!(respawn_step(12.0, -1.0, true), (12.0, false));
    }

    #[test]
    fn one_reset_per_kill_and_re_down_starts_fresh() {
        let mut app = App::new();
        app.insert_resource(Time::<()>::default())
            .init_resource::<CombatState>()
            .add_systems(Update, predator_respawn);
        let mut tick = |app: &mut App, secs: f32| {
            app.world_mut().resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f32(secs));
            app.update();
            app.world().resource::<CombatState>().predator_taken
        };
        assert_eq!(tick(&mut app, 40.0), 0, "alive: nothing to reset");
        assert!(!app.world().resource::<CombatState>().respawned);
        app.world_mut().resource_mut::<CombatState>().predator_taken = HEALTH;
        assert_eq!(tick(&mut app, 20.0), HEALTH);
        assert_eq!(tick(&mut app, 10.0), 0, "one reset at 30 s");
        assert!(app.world().resource::<CombatState>().respawned);
        assert_eq!(tick(&mut app, 25.0), 0, "alive again: timer zeroed");
        app.world_mut().resource_mut::<CombatState>().predator_taken = HEALTH;
        assert_eq!(tick(&mut app, 20.0), HEALTH, "re-down starts fresh, not at 25 s");
        assert_eq!(tick(&mut app, 10.0), 0);
    }

    #[test]
    fn paying_hit_edges_19_20_21() {
        let cap = crate::skill_xp::COMBAT_PAYING_HITS_PER_DAY;
        for (count, pays) in [(cap - 1, true), (cap, false), (cap + 1, false)] {
            let (mut c, mut s) = (CombatState::default(), SkillXp::default());
            s.combat_day_hits = count;
            let hit = land_hit_crossing(&mut c, &mut s, true);
            assert_eq!(c.predator_taken, HIT, "damage unchanged at {count}");
            assert_eq!(s.xp[COMBAT], if pays { XP_PER_LANDED_HIT } else { 0 }, "at {count}");
            assert_eq!(s.combat_day_hits, if pays { count + 1 } else { count });
            assert_eq!(hit, (true, None));
        }
    }

    #[test]
    fn respawned_life_pays_until_the_cap() {
        let (mut c, mut s) = (CombatState { respawned: true, ..Default::default() }, SkillXp::default());
        let xp = s.xp[COMBAT];
        let place = PlaceId::Heartwood;
        let (mut paid, mut lives, cap) = (0, 3, crate::skill_xp::COMBAT_PAYING_HITS_PER_DAY); // 25 hits a life: 3 lives cross the cap
        while c.predator_taken < HEALTH {
            let before = c.predator_taken;
            let paid_before = s.xp[COMBAT];
            assert!(land_hit_crossing(&mut c, &mut s, true).0);
            let gained = s.xp[COMBAT] - paid_before;
            assert_eq!(c.predator_taken, (before + HIT).min(HEALTH), "HIT damage lands");
            assert_eq!(gained, if paid < cap { XP_PER_LANDED_HIT } else { 0 }, "pays until the cap");
            paid += u32::from(gained > 0);
            let line = fire_line(place, &c, true, gained, None).unwrap();
            assert_eq!(line.contains('+'), gained > 0 && c.predator_taken < HEALTH, "{line}");
            if c.predator_taken >= HEALTH && lives > 1 {
                (c.predator_taken, lives) = (0, lives - 1);
            }
        }
        assert_eq!((paid, s.xp[COMBAT], s.combat_day_hits), (cap, xp + cap * XP_PER_LANDED_HIT, cap));
        assert_eq!(fire_cue(place, &c, true, 0).unwrap(), format!("{PREDATOR_NAME} is down"));
    }

    #[test]
    fn defeat_leaves_respawned_set() {
        let mut c = CombatState { respawned: true, player_taken: HEALTH, ..Default::default() };
        reseat_on_defeat(&mut c, &mut SoftPresence::default());
        assert!(c.respawned && c.player_taken == 0);
    }

    /// Stand-in for `combat_fire`: one strike lands `HIT` past the same kill guard.
    #[derive(Resource, Default)]
    struct Strike(bool);

    fn stand_in_fire(mut strike: ResMut<Strike>, mut combat: ResMut<CombatState>) {
        if std::mem::take(&mut strike.0) && combat.predator_taken < HEALTH {
            combat.predator_taken = combat.predator_taken.saturating_add(HIT).min(HEALTH);
        }
    }

    #[test]
    fn reset_then_hit_on_adjacent_frames_is_one_flash_rise() {
        let (mut app, _) = flash_app();
        app.init_resource::<Strike>()
            .add_systems(Update, stand_in_fire.before(predator_respawn).before(hit_flash))
            .add_systems(Update, predator_respawn.after(combat_fire).before(predator_lunge).before(hit_flash));
        app.world_mut().resource_mut::<CombatState>().predator_taken = HEALTH;
        assert_eq!(step(&mut app, 0.0), (KILL_KICK, 1), "the kill");
        assert_eq!(step(&mut app, PREDATOR_RESPAWN_SECS - 0.5), (0.0, 0));
        assert_eq!(app.world().resource::<CombatState>().predator_taken, HEALTH);
        app.world_mut().resource_mut::<Strike>().0 = true;
        assert_eq!(step(&mut app, 0.5), (0.0, 0), "reset frame: blocked strike, no rise");
        assert_eq!(app.world().resource::<CombatState>().predator_taken, 0);
        app.world_mut().resource_mut::<Strike>().0 = true;
        assert_eq!(step(&mut app, 0.02), (HIT_KICK, 1), "next frame: exactly one rise");
        assert_eq!(step(&mut app, 0.02), (0.0, 0));
    }

    #[test]
    fn rise_tell_onset_and_gates() {
        let (hw, onset) = (PlaceId::Heartwood, PREDATOR_RESPAWN_SECS - PREDATOR_TELL_SECS);
        assert_eq!(rise_tell(hw, HEALTH, onset), Some(0.0), "onset at 28.5 s");
        assert_eq!(rise_tell(hw, HEALTH, onset - 0.1), None, "hidden at 28.4 s");
        assert_eq!(rise_tell(hw, HEALTH, PREDATOR_RESPAWN_SECS), Some(1.0));
        assert_eq!(rise_tell(hw, HEALTH - HIT, onset + 1.0), None, "hidden while alive");
        assert_eq!(rise_tell(PlaceId::Depths, HEALTH, onset + 1.0), None, "never in Depths");
        let (low, high) = (rise_tell_transform(0.2), rise_tell_transform(0.8));
        assert!(high.scale.y > low.scale.y && high.translation.y > low.translation.y, "it rises");
        let base = |t: Transform| t.translation.y - RISE_TELL_HEIGHT * t.scale.y * 0.5;
        assert!(base(low).abs() < 1e-5 && base(high).abs() < 1e-5, "grows from the ground");
        assert_eq!((high.translation.x, high.translation.z), (PREDATOR_HOME[0], PREDATOR_HOME[1]));
    }

    #[test]
    fn cleared_edges_hand_off_to_rise_tell() {
        let (hw, onset) = (PlaceId::Heartwood, PREDATOR_RESPAWN_SECS - PREDATOR_TELL_SECS);
        assert!(!cleared(hw, HEALTH - HIT, 5.0), "alive reads uncleared");
        assert!(cleared(hw, HEALTH, 0.0) && cleared(hw, HEALTH, 10.0) && cleared(hw, HEALTH, onset - 0.01), "kill or re-kill, mid-down, onset - eps");
        assert!(!cleared(hw, HEALTH, onset) && rise_tell(hw, HEALTH, onset).is_some(), "the pillar takes over at onset");
        assert!(!cleared(hw, 0, PREDATOR_RESPAWN_SECS) && !cleared(hw, 0, 0.0), "fire frame and respawned read uncleared");
        assert!(!cleared(PlaceId::Depths, HEALTH, 1.0), "never in Depths");
    }
    #[test]
    fn cleared_never_overlaps_rise_tell() {
        for (d, taken) in (0..=640).flat_map(|i| [(i as f32 * 0.05, HEALTH - HIT), (i as f32 * 0.05, HEALTH)]) {
            assert!(!(cleared(PlaceId::Heartwood, taken, d) && rise_tell(PlaceId::Heartwood, taken, d).is_some()), "overlap at {d} s");
        }
    }

    #[test]
    fn rise_tell_shows_then_clears_on_respawn() {
        let mut app = App::new();
        app.insert_resource(Time::<()>::default())
            .insert_resource(HexTravelState { current: PlaceId::Heartwood })
            .init_resource::<CombatState>()
            .add_systems(Update, (predator_respawn, rise_tell_show).chain());
        let pillar = app.world_mut().spawn((Transform::default(), Visibility::Hidden, RiseTell)).id();
        let mut tick = |app: &mut App, secs: f32| {
            app.world_mut().resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f32(secs));
            app.update();
            *app.world().get::<Visibility>(pillar).unwrap()
        };
        assert_eq!(tick(&mut app, 40.0), Visibility::Hidden, "hidden while alive");
        app.world_mut().resource_mut::<CombatState>().predator_taken = HEALTH;
        assert_eq!(tick(&mut app, PREDATOR_RESPAWN_SECS - PREDATOR_TELL_SECS - 0.1), Visibility::Hidden);
        assert_eq!(tick(&mut app, 0.5), Visibility::Visible, "the creature rises");
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Depths;
        assert_eq!(tick(&mut app, 0.1), Visibility::Hidden, "hidden in Depths");
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Heartwood;
        assert_eq!(tick(&mut app, 0.1), Visibility::Visible);
        assert_eq!(tick(&mut app, 1.0), Visibility::Hidden, "hidden after respawn");
        let c = app.world().resource::<CombatState>();
        assert!(c.respawned && c.predator_taken == 0 && c.down_secs == 0.0);
    }
    #[test]
    fn lunge_cues_per_tier() {
        for t in crate::difficulty::TIERS {
            let (mut c, mut was) = (CombatState::default(), false);
            predator_tick(&mut c, LUNGE_SECS - LUNGE_TELL_SECS - 1e-3, true, true, t);
            assert!(!tell_onset(&mut was, tell_visible(c.lunge_timer, true)), "timer unchanged on {t:?}");
            predator_tick(&mut c, 2e-3, true, true, t);
            let tell = tell_visible(c.lunge_timer, true);
            assert!(tell_onset(&mut was, tell) && !tell_onset(&mut was, tell), "tell fires once on {t:?}");
            assert_eq!(tell && !hides_cues(t), t <= DifficultyTier::Steady, "ring shows on tiers 1-2 only");
            predator_tick(&mut c, LUNGE_TELL_SECS, true, true, t);
            assert_eq!(c.player_taken, if t == DifficultyTier::Unbroken { 17 } else { LUNGE_HIT });
        }
        let low = LUNGE_TELL_TEXT.to_lowercase();
        assert!(["loot", "instance", "heroic", "mythic", "rebirth", "outrider", "online"].iter().all(|w| !low.contains(w)));
    }

    #[test]
    fn rewards_unbroken_day_pays_to_the_cap_and_the_next_hit_nothing() {
        let (mut c, mut s) = (CombatState::default(), SkillXp::default());
        let cap = crate::skill_xp::COMBAT_PAYING_HITS_PER_DAY;
        assert_eq!(cap, 38); // COMBAT-PACE-1: was 20
        for _ in 0..cap {
            c.predator_taken = 0;
            assert!(land_hit_on(&mut c, &mut s, true, DifficultyTier::Unbroken).0);
        }
        assert_eq!(s.xp[COMBAT], 15 * cap);
        c.predator_taken = 0;
        assert!(land_hit_on(&mut c, &mut s, true, DifficultyTier::Unbroken).0 && s.xp[COMBAT] == 15 * cap, "the hit past the cap pays nothing");
        let (mut c, mut s) = (CombatState::default(), SkillXp::default());
        land_hit_on(&mut c, &mut s, true, DifficultyTier::Sheltered);
        assert_eq!(s.xp[COMBAT], 10, "Sheltered is exactly x1.00");
        let (mut c, mut s) = (CombatState::default(), SkillXp::default());
        s.xp[COMBAT] = crate::skill_xp::XP_CAP - 5;
        land_hit_on(&mut c, &mut s, true, DifficultyTier::Unbroken);
        assert_eq!(s.xp[COMBAT], crate::skill_xp::XP_CAP, "XP_CAP still clamps");
    }
    #[test]
    fn muted_lunge_tell_text_shows_only_on_hidden_cue_tiers() {
        let _env = crate::test_env::lock();
        use bevy::ecs::system::RunSystemOnce;
        for t in crate::difficulty::TIERS {
            let mut world = World::new();
            world.insert_resource(Time::<()>::default());
            let mut travel = HexTravelState::default();
            travel.current = PlaceId::Heartwood;
            world.insert_resource(travel);
            world.insert_resource(LaunchDoor::InYard);
            let [x, z] = PREDATOR_HOME;
            world.insert_resource(SoftPresence { position: Vec3::new(x, STAND_HEIGHT, z), ..Default::default() });
            world.insert_resource(CombatState { lunge_timer: LUNGE_SECS - LUNGE_TELL_SECS, ..Default::default() });
            world.insert_resource(AreaDifficulty { default: t, ..Default::default() });
            world.insert_resource(FirstHarvestEpiphany::default());
            world.insert_resource(crate::local_settings::MasterMuteGain { gain: 1.0, muted: true });
            let ring = world.spawn((LungeTell, Visibility::Hidden)).id();
            world.run_system_once(lunge_tell).unwrap();
            let (line, vis) = (world.resource::<FirstHarvestEpiphany>().pulse_line.clone(), *world.get::<Visibility>(ring).unwrap());
            if hides_cues(t) {
                assert_eq!((line.as_str(), vis), (LUNGE_TELL_TEXT, Visibility::Hidden), "{t:?} muted keeps the text tell");
            } else {
                assert_eq!((line, vis), (FirstHarvestEpiphany::default().pulse_line, Visibility::Visible), "{t:?} muted writes no text tell");
            }
        }
    }

    /// COMBAT-REACH-1 (a) — the Sanctuary fight is reachable with no book and no settle.
    #[test]
    fn sanctuary_fight_reachable_without_the_book() {
        let c = CombatState::default();
        let [x, z] = STAVEHOLD_FIGHT_HOME;
        assert!(fight_present(PlaceId::Sanctuary) && in_reach(PlaceId::Sanctuary, &c, x, z));
        assert!(!shared::hex_travel::places_eligible(false, false));
        assert!(!fight_present(PlaceId::Depths) && !in_reach(PlaceId::Depths, &c, x, z));
    }

    /// COMBAT-REACH-1 (b) + CL-R3 — `predator_present` unchanged, and the Heartwood home is byte-identical.
    #[test]
    fn predator_present_and_heartwood_home_unchanged() {
        assert!(predator_present(PlaceId::Heartwood) && !predator_present(PlaceId::Sanctuary));
        assert_eq!((fight_home(PlaceId::Heartwood), home_shift(PlaceId::Heartwood)), ([-18.0, -18.0], Vec3::ZERO));
    }

    /// COMBAT-REACH-1 (c) + CL-R5 — Heartwood still needs the book, and only a Heartwood win records a clear.
    #[test]
    fn heartwood_still_needs_the_book_and_only_it_clears() {
        assert!(!shared::hex_travel::places_eligible(true, false) && shared::hex_travel::places_eligible(true, true));
        assert!(clears_area(PlaceId::Heartwood) && !clears_area(PlaceId::Sanctuary));
    }

    /// COMBAT-REACH-1 (d) + CL-R2/R4 + A1 — a Sanctuary defeat wakes at the gate, out of reach, so no tell stacks.
    #[test]
    fn sanctuary_defeat_wakes_at_the_gate_out_of_reach() {
        let (mut c, mut p) = (CombatState { player_taken: HEALTH, ..default() }, SoftPresence::default());
        reseat_at(PlaceId::Sanctuary, &mut c, &mut p);
        assert_eq!((p.position.x, p.position.z, c.player_taken), (STAVEHOLD_GATE_SPOT[0], STAVEHOLD_GATE_SPOT[1], 0));
        assert!(!in_reach(PlaceId::Sanctuary, &c, p.position.x, p.position.z) && !tell_visible(LUNGE_SECS, false));
        assert_eq!(wake_cue_at(PlaceId::Sanctuary), "You wake at the Stavehold gate");
        assert_eq!(wake_cue_at(PlaceId::Heartwood), wake_cue());
        assert_eq!(fire_cue(PlaceId::Sanctuary, &c, false, 0), None, "A1: no miss line out of reach");
        assert!(fire_cue(PlaceId::Sanctuary, &c, true, 0).is_some(), "A1: in reach a strike lands and speaks");
    }

    /// COMBAT-FEEL-SFX-1 (a) — the hit is its own file, never the sting.
    #[test]
    fn hit_asset_is_not_the_sting() {
        assert_ne!(HIT_ASSET, STING_ASSET);
        assert_eq!(HIT_ASSET, "audio/combat_hit.ogg");
    }

    /// COMBAT-FEEL-SFX-1 (b) — source pin: the tell still loads the sting, and the hit call sits after the landed strike.
    #[test]
    fn tell_still_loads_the_sting() {
        let src = include_str!("combat_core.rs");
        let start = src.find(concat!("pub fn play", "_tell(")).unwrap();
        let body = &src[start..start + src[start..].find("\n}\n").unwrap()];
        assert!(body.contains(concat!("assets.load(", "STING_ASSET)")) && !body.contains(concat!("HIT", "_ASSET")));
        assert_eq!(src.matches(concat!("play_hit", "(&mut cmd")).count(), 1, "one call site");
    }

    /// COMBAT-FEEL-SFX-1 (c) — never louder than the sting: -4.0 dBFS file peak x HIT_GAIN <= -27.7 dBFS.
    #[test]
    fn hit_gain_stays_under_the_sting() {
        assert!(HIT_GAIN <= 0.05 && HIT_GAIN > 0.0);
        assert!(-4.0 + 20.0 * HIT_GAIN.log10() <= -27.7);
        assert!(FIND_GAIN > 0.0 && FIND_GAIN <= HIT_GAIN && -14.6 + 20.0 * FIND_GAIN.log10() <= -27.7);
        let full = crate::local_settings::MasterMuteGain { gain: 1.0, muted: false };
        assert_eq!(hit_volume(true, Some(&full)), Some(HIT_GAIN));
        assert_eq!(find_volume(Some(&full)), Some(FIND_GAIN));
        assert_eq!(hit_volume(true, None), Some(HIT_GAIN));
        assert!(include_str!("../../assets/asset-licenses.csv").contains("find_pickup.ogg"));
    }

    /// COMBAT-FEEL-SFX-1 (d) — a miss, mute or zero gain gives no hit sound.
    #[test]
    fn miss_or_mute_gives_no_hit_sound() {
        let (full, muted) = (crate::local_settings::MasterMuteGain { gain: 1.0, muted: false }, crate::local_settings::MasterMuteGain { gain: 1.0, muted: true });
        assert_eq!(hit_volume(false, Some(&full)), None);
        assert_eq!(hit_volume(false, None), None);
        assert_eq!(hit_volume(true, Some(&muted)), None);
        assert_eq!(hit_volume(true, Some(&crate::local_settings::MasterMuteGain { gain: 0.0, muted: false })), None);
        assert_eq!(find_volume(Some(&muted)), None);
    }

    fn sfx_find_app(pending: &str) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<bevy::audio::AudioSource>()
            .insert_resource(Time::<()>::default())
            .insert_resource(FirstHarvestEpiphany::default())
            .insert_resource(CalmQueue::default())
            .insert_resource(FoundFinds { pending: Some(pending.into()), ..Default::default() });
        app
    }

    /// FIGHT-END-1 C1 — the find line waits while the find gem lies on the ground and shows once it is gone.
    #[test]
    fn fe1_c1_the_find_line_waits_while_the_gem_lies() {
        use bevy::ecs::system::RunSystemOnce;
        let mut app = sfx_find_app("Found Yard-Worn Tend Hook");
        let gem = app.world_mut().spawn(crate::fight_end::LootDrop { place: PlaceId::Sanctuary, age: 0.0, name: "" }).id();
        app.world_mut().run_system_once(show_find).unwrap();
        assert!(app.world().resource::<FoundFinds>().pending.is_some(), "waits while the gem lies");
        app.world_mut().despawn(gem);
        app.world_mut().run_system_once(show_find).unwrap();
        assert!(app.world().resource::<FoundFinds>().pending.is_none(), "shows once it is gone");
        assert_eq!(app.world().resource::<FirstHarvestEpiphany>().pulse_line, "Found Yard-Worn Tend Hook");
    }

    #[test]
    fn sfx_wire_find_reveal_once() {
        use bevy::ecs::system::RunSystemOnce;
        let n = audio_output_safe() as usize;
        let mut app = sfx_find_app("hook");
        for _ in 0..2 {
            app.world_mut().run_system_once(show_find).unwrap();
            assert_eq!(app.world_mut().query::<&AudioPlayer>().iter(app.world_mut()).count(), n);
        }
        app.world_mut().resource_mut::<FoundFinds>().pending = None;
        app.world_mut().run_system_once(show_find).unwrap();
        assert_eq!(app.world_mut().query::<&AudioPlayer>().iter(app.world_mut()).count(), n);
    }

    #[test]
    fn sfx_wire_one_thud_per_strike() {
        let (n, [px, pz], st) = (audio_output_safe() as usize, PREDATOR_HOME, CombatState::default());
        assert!(!(in_reach(PlaceId::Heartwood, &st, px, pz) && crate::droid::droid_in_reach(PlaceId::Heartwood, &Default::default(), px, pz)));
        let mut w = home_frame(combat_fire, None, st, DifficultyTier::Sheltered);
        assert!(w.resource::<CombatState>().strikes > 0 && w.query::<&AudioPlayer>().iter(&mut w).count() <= n);
    }

    /// COMBAT-SFX-2 — one `play_swing` in `combat_fire`; mute and zero gain are silent; the licence row; one spawn per attempt.
    #[test]
    fn combat_sfx_2_one_swing_per_strike() {
        let src = include_str!("combat_core.rs");
        let fire = &src[src.find("pub fn combat_fire(").unwrap()..];
        let fire = &fire[..fire.find("\n}\n").unwrap()];
        assert_eq!((fire.matches("play_swing(").count(), fire.matches("play_swing_as(").count()), (0, 1)); // COMBAT-FEEL-1: one swing call, the whiff on a miss
        let (muted, zero) = (crate::local_settings::MasterMuteGain { gain: 1.0, muted: true }, crate::local_settings::MasterMuteGain { gain: 0.0, muted: false });
        assert_eq!((swing_volume(Some(&muted)), swing_volume(Some(&zero))), (None, None));
        assert!(include_str!("../../assets/asset-licenses.csv").contains("assets/audio/combat_swing.ogg"));
        use bevy::ecs::system::RunSystemOnce;
        let n = audio_output_safe() as usize;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default())).init_asset::<AudioSource>();
        let mut lmb = ButtonInput::<MouseButton>::default();
        lmb.press(FIRE);
        app.insert_resource(lmb).insert_resource(LaunchDoor::InYard).insert_resource(HexTravelState { current: PlaceId::Heartwood }).insert_resource(SoftPresence { position: Vec3::new(80.0, STAND_HEIGHT, 80.0), ..Default::default() }).insert_resource(CombatState::default()).insert_resource(SkillXp::default()).insert_resource(crate::local_settings::MasterMuteGain { gain: 1.0, muted: false });
        app.world_mut().spawn((Window { focused: true, ..default() }, PrimaryWindow));
        app.world_mut().run_system_once(combat_fire).unwrap();
        let (strikes, taken) = { let c = app.world().resource::<CombatState>(); (c.strikes, c.predator_taken) };
        assert_eq!((strikes, taken, app.world_mut().query::<&AudioPlayer>().iter(app.world_mut()).count()), (1, 0, n));
    }

    /// COMBAT-SFX-3 — the killing blow is the hit file at `DEFEAT_SPEED`, once, and the call site says so on every host.
    #[test]
    fn combat_sfx_3_defeat_is_the_slow_hit_once() {
        assert!(0.0 < DEFEAT_SPEED && DEFEAT_SPEED < HURT_SPEED);
        let (full, muted, zero) = (
            crate::local_settings::MasterMuteGain { gain: 1.0, muted: false },
            crate::local_settings::MasterMuteGain { gain: 1.0, muted: true },
            crate::local_settings::MasterMuteGain { gain: 0.0, muted: false },
        );
        assert_eq!((hit_volume(false, None), hit_volume(false, Some(&full)), hit_volume(false, Some(&muted)), hit_volume(false, Some(&zero))), (None, None, None, None));
        let src = include_str!("combat_core.rs");
        let fire = &src[src.find("pub fn combat_fire(").unwrap()..];
        let fire = &fire[..fire.find("\n}\n").unwrap()];
        assert_eq!(fire.matches(concat!("play_defeat", "(&mut cmd, assets.as_deref(), mute.as_deref(), down)")).count(), 1);
        assert_eq!(fire.matches(concat!("play_hit", "(&mut cmd, assets.as_deref(), mute.as_deref(), hit && !down)")).count(), 1);
        let start = src.find(concat!("pub fn play", "_defeat(")).unwrap();
        let body = &src[start..start + src[start..].find("\n}\n").unwrap()];
        assert!(body.contains("HIT_ASSET") && body.contains("with_speed(DEFEAT_SPEED)") && !body.contains("STING_ASSET"));
        assert!(include_str!("../../assets/asset-licenses.csv").contains("combat_hit.ogg"));
    }

    /// COMBAT-SFX-3 — one slow thud on the blow that downs the Prowler; an ordinary hit spawns none at `DEFEAT_SPEED`.
    /// The swing on that same press stays speed 1.0, so the speed-1.0 count is the hit-asset players only.
    #[test]
    fn combat_sfx_3_final_blow_spawns_one_slow_thud() {
        use bevy::ecs::system::RunSystemOnce;
        let n = audio_output_safe() as usize;
        let strike = |taken: u32| {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default())).init_asset::<AudioSource>();
            let mut lmb = ButtonInput::<MouseButton>::default();
            lmb.press(FIRE);
            let [x, z] = fight_home(PlaceId::Heartwood);
            app.insert_resource(lmb).insert_resource(LaunchDoor::InYard).insert_resource(HexTravelState { current: PlaceId::Heartwood }).insert_resource(SoftPresence { position: Vec3::new(x, STAND_HEIGHT, z), ..Default::default() }).insert_resource(CombatState { predator_taken: taken, ..Default::default() }).insert_resource(SkillXp::default()).insert_resource(crate::local_settings::MasterMuteGain { gain: 1.0, muted: false });
            app.world_mut().spawn((Window { focused: true, ..default() }, PrimaryWindow));
            app.world_mut().run_system_once(combat_fire).unwrap();
            app
        };
        let speeds = |app: &mut App| {
            let (mut slow, mut hit_full) = (0usize, 0usize);
            for play in app.world_mut().query::<&PlaybackSettings>().iter(app.world()) {
                if play.speed == DEFEAT_SPEED { slow += 1; }
                if play.volume.to_linear() == HIT_GAIN && play.speed == 1.0 { hit_full += 1; }
            }
            (slow, hit_full)
        };
        let mut blow = strike(HEALTH - HIT);
        assert_eq!(blow.world().resource::<CombatState>().predator_taken, HEALTH);
        assert_eq!(speeds(&mut blow), (n, 0));
        let mut ordinary = strike(0);
        let o = ordinary.world().resource::<CombatState>();
        assert_eq!(o.predator_taken / o.div(), HIT, "COMBAT-PACE-1: the shown hit is still 8");
        assert_eq!(speeds(&mut ordinary).0, 0);
    }

    #[test]
    fn sfx_wire_missing_asset_no_panic_find() { use bevy::ecs::system::RunSystemOnce; sfx_find_app("x").world_mut().run_system_once(show_find).unwrap(); }

    /// GEAR-SLOT-1 — one frame of `sys` at the Heartwood home in the yard: LMB just pressed, a focused window, a due lunge.
    fn home_frame<M>(sys: impl IntoSystem<(), (), M>, finds: Option<FoundFinds>, combat: CombatState, tier: DifficultyTier) -> World {
        use bevy::ecs::system::RunSystemOnce;
        let (mut world, mut time, mut lmb, [x, z]) = (World::new(), Time::<()>::default(), ButtonInput::<MouseButton>::default(), PREDATOR_HOME);
        time.advance_by(std::time::Duration::from_secs_f32(LUNGE_SECS));
        lmb.press(FIRE);
        world.insert_resource(time);
        world.insert_resource(lmb);
        world.insert_resource(LaunchDoor::InYard);
        world.insert_resource(HexTravelState { current: PlaceId::Heartwood });
        world.insert_resource(SoftPresence { position: Vec3::new(x, STAND_HEIGHT, z), ..Default::default() });
        world.insert_resource(combat);
        world.insert_resource(SkillXp::default());
        world.insert_resource(AreaDifficulty { default: tier, ..Default::default() });
        world.spawn((Window { focused: true, ..default() }, PrimaryWindow));
        if let Some(f) = finds { world.insert_resource(f); }
        world.run_system_once(sys).unwrap();
        world
    }

    /// GS2 — CUT table: one landed strike with each owned find equipped is HIT plus its standing step, never past 18, clamped at
    /// HEALTH. No slot, no FoundFinds, an unowned or unknown name and a cleared slot land exactly HIT; the lunge ignores the slot.
    #[test]
    fn gs2_equipped_standing_adds_to_one_outgoing_strike_only() {
        use shared::temper::{Standing, NAMED_FINDS};
        let table = [("Yard-Worn Tend Hook", Standing::Kept, 1), ("Steady Climate Pick", Standing::Kept, 1), ("Dawn-Fair Lane Crate", Standing::Proven, 2),
            ("Neighbour's Mend Spindle", Standing::Proven, 2), ("Quiet Harmony Loom", Standing::Storied, 3), ("Bookkeeper's Hook", Standing::Storied, 3)];
        let all = FoundFinds { names: NAMED_FINDS.iter().map(|f| f.name).collect(), ..Default::default() };
        let strike = |finds: Option<&FoundFinds>, taken: u32| {
            let (mut c, mut s) = (CombatState { predator_taken: taken, ..Default::default() }, SkillXp::default());
            (land_hit_paid(&mut c, &mut s, true, DifficultyTier::Sheltered, None, finds), c.predator_taken, s.xp[COMBAT])
        };
        for ((name, standing, bonus), f) in table.into_iter().zip(NAMED_FINDS.iter()) {
            let geared = FoundFinds { equipped: Some(name), ..all.clone() };
            assert_eq!((f.name, f.standing()), (name, standing));
            // HIT-XP-1: hit XP follows the damage, so a geared strike pays its larger share (and the Prowler falls in fewer hits).
            assert_eq!(strike(Some(&geared), 0), ((true, None), HIT + bonus, crate::hit_xp::base_hit_xp(HIT + bonus, HEALTH, crate::hit_xp::foe_worth(HEALTH))), "{name}");
            assert!(HIT + bonus <= 18 && strike(Some(&geared), HEALTH - HIT).1 == HEALTH, "{name} clamps at HEALTH");
        }
        let unowned = FoundFinds { names: vec![NAMED_FINDS[0].name], equipped: Some(NAMED_FINDS[5].name), ..Default::default() };
        let (unknown, mut cleared) = (FoundFinds { equipped: Some("no such find"), ..all.clone() }, FoundFinds { equipped: Some(NAMED_FINDS[5].name), ..all.clone() });
        cleared.clear_equipped();
        for finds in [None, Some(&all), Some(&unowned), Some(&unknown), Some(&cleared)] {
            assert_eq!(strike(finds, 0), ((true, None), HIT, XP_PER_LANDED_HIT));
        }
        let storied = FoundFinds { equipped: Some(NAMED_FINDS[5].name), ..all.clone() };
        let fire = |f| { let w = home_frame(combat_fire, f, CombatState::default(), DifficultyTier::Sheltered); (w.resource::<CombatState>().predator_taken / w.resource::<CombatState>().div(), w.resource::<SkillXp>().xp[COMBAT]) };
        assert_eq!([fire(None), fire(Some(all.clone())), fire(Some(storied.clone()))], [(HIT, XP_PER_LANDED_HIT), (HIT, XP_PER_LANDED_HIT), (HIT + 3, crate::hit_xp::base_hit_xp((HIT + 3) * PREDATOR_LIGHT_DIV, HEALTH, crate::hit_xp::foe_worth(HEALTH / PREDATOR_LIGHT_DIV)))]); // HIT-XP-1: the bigger swing pays its share
        for t in crate::difficulty::TIERS {
            let hurt = |f| home_frame(predator_lunge, f, CombatState::default(), t).resource::<CombatState>().player_taken;
            assert_eq!([hurt(None), hurt(Some(storied.clone()))], [enemy_hit(t, LUNGE_HIT); 2], "{t:?} lunge ignores the slot");
        }
    }
    use bevy::ecs::system::RunSystemOnce;
    use crate::loot_drops::{find_line, loot_hash, tests::in_user_dir, FINDS_SAVE, LOOT_BASE_CHANCE, LOOT_BPS}; use shared::temper::NAMED_FINDS;
    fn fight_frame(place: PlaceId, taken: u32, finds: FoundFinds) -> World { // FIGHT-PROGRESS-1; home_frame stays byte-identical
        let (mut w, mut lmb, [x, z]) = (World::new(), ButtonInput::<MouseButton>::default(), fight_home(place));
        lmb.press(FIRE);
        w.insert_resource(Time::<()>::default()); w.insert_resource(lmb); w.insert_resource(LaunchDoor::InYard);
        w.insert_resource(HexTravelState { current: place }); w.insert_resource(SoftPresence { position: Vec3::new(x, STAND_HEIGHT, z), ..default() });
        w.insert_resource(CombatState { predator_taken: taken, ..default() }); w.insert_resource(SkillXp::default()); w.insert_resource(FirstHarvestEpiphany::default());
        w.insert_resource(AreaDifficulty::default()); w.insert_resource(finds); w.spawn((Window { focused: true, ..default() }, PrimaryWindow));
        w.run_system_once(combat_fire).unwrap(); w
    }
    fn refire(w: &mut World, taken: u32) {
        w.resource_mut::<CombatState>().predator_taken = taken;
        let mut lmb = ButtonInput::<MouseButton>::default(); lmb.press(FIRE); w.insert_resource(lmb);
        w.run_system_once(combat_fire).unwrap();
    }
    #[test]
    fn fp1_first_sanctuary_win_drops_one_find() {
        in_user_dir("fp1", |dir| {
            let w = fight_frame(PlaceId::Sanctuary, HEALTH - HIT, FoundFinds::default());
            assert_eq!(w.resource::<CombatState>().predator_taken, HEALTH);
            assert_eq!(w.resource::<SkillXp>().xp[COMBAT], XP_PER_LANDED_HIT + 12); // KILL-XP-1: the hit, then the 12 kill bonus
            assert_eq!(w.resource::<FirstHarvestEpiphany>().pulse_line, "Prowler is down · +12 kill XP"); // FIRST-FIGHT-SIGNPOST-1: the yard name; KILL-XP-1
            let f = w.resource::<FoundFinds>().clone();
            assert_eq!(f.names.len(), 1);
            let named = NAMED_FINDS.iter().find(|n| n.name == f.names[0]).expect("named");
            assert_eq!(f.pending.as_deref(), Some(crate::loot_drops::find_toast(named).as_str()));
            assert_eq!(FoundFinds::decode(Some(&std::fs::read_to_string(dir.join(FINDS_SAVE)).unwrap())).names, f.names);
        });
    }
    #[test]
    fn fp2_once_per_save_no_farm() {
        in_user_dir("fp2", |dir| {
            let mut w = fight_frame(PlaceId::Sanctuary, HEALTH - HIT, FoundFinds::default());
            let (names, bytes) = (w.resource::<FoundFinds>().names.clone(), std::fs::read(dir.join(FINDS_SAVE)).unwrap());
            w.resource_mut::<FoundFinds>().pending = None; refire(&mut w, HEALTH - HIT);
            let after = w.resource::<FoundFinds>().clone();
            assert!(after.names == names && after.pending.is_none() && std::fs::read(dir.join(FINDS_SAVE)).unwrap() == bytes);
            let owned = FoundFinds { names: vec![NAMED_FINDS[0].name], ..FoundFinds::default() };
            assert_eq!(fight_frame(PlaceId::Sanctuary, HEALTH - HIT, owned.clone()).resource::<FoundFinds>().clone(), owned);
            w.resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f32(PREDATOR_RESPAWN_SECS)); w.run_system_once(predator_respawn).unwrap();
            assert_eq!(w.resource::<CombatState>().predator_taken, 0);
            refire(&mut w, HEALTH - HIT); assert_eq!(w.resource::<FoundFinds>().names, names);
        });
    }
    #[test]
    fn fp3_find_persists_and_a_later_win_adds_nothing() {
        in_user_dir("fp3", |dir| {
            let names = fight_frame(PlaceId::Sanctuary, HEALTH - HIT, FoundFinds::default()).resource::<FoundFinds>().names.clone();
            assert_eq!(names.len(), 1);
            let mut fresh = World::new(); fresh.insert_resource(FoundFinds::default()); fresh.run_system_once(load_finds).unwrap();
            assert_eq!(fresh.resource::<FoundFinds>().names, names);
            assert_eq!(fight_frame(PlaceId::Sanctuary, HEALTH - HIT, fresh.resource::<FoundFinds>().clone()).resource::<FoundFinds>().names, names);
            let (live, bak) = (dir.join(FINDS_SAVE), dir.join(format!("{FINDS_SAVE}.bak")));
            std::fs::copy(&live, &bak).unwrap(); std::fs::write(&live, b"{{{").unwrap();
            fresh.run_system_once(load_finds).unwrap();
            assert_eq!(fresh.resource::<FoundFinds>().names, names);
        });
    }
    #[test]
    fn fp4_find_line_shows_and_equips() {
        in_user_dir("fp4", |_| {
            let mut w = fight_frame(PlaceId::Sanctuary, HEALTH - HIT, FoundFinds::default());
            w.insert_resource(CalmQueue::default()); w.resource_mut::<FirstHarvestEpiphany>().pulse_until = 0.0;
            let line = w.resource::<FoundFinds>().pending.clone().unwrap();
            w.run_system_once(show_find).unwrap();
            assert_eq!(w.resource::<FirstHarvestEpiphany>().pulse_line, line);
            assert!(w.resource_mut::<FoundFinds>().cycle_equipped());
            let f = w.resource::<FoundFinds>();
            assert!(f.equipped == Some(f.names[0]) && f.encode().contains("equipped"));
            let (mut c, mut s, bonus) = (CombatState::default(), SkillXp::default(), equipped_strike_bonus(Some(f)));
            land_hit_paid(&mut c, &mut s, true, DifficultyTier::Sheltered, None, Some(f));
            assert!(c.predator_taken == HIT + bonus && (1..=3).contains(&bonus));
        });
    }
    #[test]
    fn fp5_heartwood_miss_and_sanctuary_skips_clear() {
        in_user_dir("fp5", |_| {
            let h = loot_hash(1, PlaceId::Heartwood as u32, 0);
            let bar = (crate::difficulty::drop_chance(DifficultyTier::Sheltered, LOOT_BASE_CHANCE) * LOOT_BPS as f32) as u32;
            assert!((h % LOOT_BPS) >= bar);
            let wood = fight_frame(PlaceId::Heartwood, HEALTH - HIT, FoundFinds::default());
            let missed = wood.resource::<FoundFinds>().clone();
            assert!(missed.names.is_empty() && missed.pending.is_none());
            assert_eq!(wood.resource::<AreaDifficulty>().clears, [0, 1, 0]);
            let yard = fight_frame(PlaceId::Sanctuary, HEALTH - HIT, FoundFinds::default());
            assert_eq!(yard.resource::<AreaDifficulty>().clears, [0; 3]);
            assert_eq!(yard.resource::<FoundFinds>().names.len(), 1);
        });
    }
    use crate::first_harvest_epiphany::{tend_harmony_pulse_line, HarvestPulseRoot, HarvestPulseText};
    use crate::first_session_guidance::FirstSessionGuidanceText;
    use crate::hud_anchor_registry::{HudSlab, ID_PICKUP, ID_PULSE, ID_SOVEREIGN, ID_THRIVING, ID_WELCOME, ID_WHISPER};
    use crate::hud_presets::{ActiveHudPreset, HudLayoutPlugin, HudPresetId, HudYielded};
    fn yard_find(place: PlaceId) -> FoundFinds { let mut f = FoundFinds::default(); assert!(f.first_find(1, place as u32) && f.names.len() == 1); f }
    fn wood_drop() -> FoundFinds {
        let place = PlaceId::Heartwood as u32;
        (0..4096).find_map(|s| { let mut f = FoundFinds::default(); f.drop_once(DifficultyTier::Sworn, s, place).then_some(f) }).expect("drop_once")
    }
    fn flv<R>(tag: &str, preset: HudPresetId, place: PlaceId, finds: FoundFinds, body: impl FnOnce(&mut App, &str) -> R) -> R {
        in_user_dir(tag, |_| {
            let expected = finds.pending.clone().unwrap_or_default();
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default(), crate::input::InputPlugin, crate::first_session_guidance::FirstSessionGuidancePlugin, crate::first_harvest_epiphany::FirstHarvestEpiphanyPlugin, HudLayoutPlugin)).insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::ZERO)).insert_resource(ActiveHudPreset { id: Some(preset) }).insert_resource(LaunchDoor::InYard).insert_resource(HouseLabel::default()).insert_resource(PlacesPlate::default()).insert_resource(CalmQueue::default()).insert_resource(HexTravelState { current: place }).insert_resource(ButtonInput::<KeyCode>::default()).insert_resource(finds).insert_resource(crate::local_settings::LocalSettingsState { inner: shared::local_settings::LocalSettings::default(), dirty: false }).init_resource::<crate::hour_sacred::HourSacred>().init_resource::<crate::thriving_moments::ThrivingMoments>().init_resource::<crate::abundance_journey_echo::AbundanceJourneyEcho>().init_resource::<crate::mercy_harvest_nodes::NearbyMercyNode>().init_resource::<crate::harvest_feel::SoftRbePool>().init_resource::<crate::world_answer::WorldAnswer>().add_message::<bevy::input::keyboard::KeyboardInput>().add_message::<bevy::input::mouse::MouseButtonInput>().add_message::<bevy::input::touch::TouchInput>().add_message::<GamepadRumbleRequest>().add_systems(Update, show_find);
            app.init_asset::<bevy::audio::AudioSource>();
            crate::test_env::single_thread(&mut app);
            body(&mut app, &expected)
        })
    }
    fn show2(app: &mut App) { app.world_mut().resource_mut::<FirstHarvestEpiphany>().pulse_until = 0.0; app.update(); app.update(); }
    fn pulse_of(app: &mut App) -> (String, Visibility) {
        let text = app.world_mut().query_filtered::<&Text, With<HarvestPulseText>>().single(app.world()).unwrap().as_str().to_string();
        (text, *app.world_mut().query_filtered::<&Visibility, With<HarvestPulseRoot>>().single(app.world()).unwrap())
    }
    fn visible(tag: &str, preset: HudPresetId, place: PlaceId, finds: FoundFinds) {
        flv(tag, preset, place, finds, |app, expected| { show2(app); assert_eq!(pulse_of(app), (expected.to_string(), Visibility::Visible), "{tag}"); });
    }
    #[test]
    fn flv1_classic_yard_find_line_visible() { visible("flv1", HudPresetId::Classic, PlaceId::Sanctuary, yard_find(PlaceId::Sanctuary)); }
    #[test]
    fn flv2_minimal_find_line_visible() { visible("flv2", HudPresetId::Minimal, PlaceId::Sanctuary, yard_find(PlaceId::Sanctuary)); }
    #[test]
    fn flv3_heartwood_drop_once_find_line_visible() { visible("flv3", HudPresetId::Classic, PlaceId::Heartwood, wood_drop()); }
    #[test]
    fn flv4_management_find_line_visible() { visible("flv4", HudPresetId::Management, PlaceId::Sanctuary, yard_find(PlaceId::Sanctuary)); }
    #[test]
    fn flv5_non_find_pulses_stay_hidden() {
        let rows = [(level_up_line(COMBAT, 2), Visibility::Visible), (tend_harmony_pulse_line("Sanctuary ember", 0.4), Visibility::Visible), (LUNGE_TELL_TEXT.to_string(), Visibility::Visible)];
        flv("flv5", HudPresetId::Classic, PlaceId::Sanctuary, FoundFinds::default(), |app, _| {
            for (line, want) in rows {
                { let mut epi = app.world_mut().resource_mut::<FirstHarvestEpiphany>(); (epi.pulse_line, epi.pulse_until) = (line.clone(), CUE_SECS); }
                app.update();
                assert_eq!((pulse_of(app).1, app.world().resource::<FirstHarvestEpiphany>().pulse_line.as_str()), (want, line.as_str()), "{line}");
            }
        });
    }
    #[test]
    fn flv6_find_line_hides_after_cue() {
        flv("flv6", HudPresetId::Classic, PlaceId::Sanctuary, yard_find(PlaceId::Sanctuary), |app, expected| {
            show2(app);
            let (text, vis) = pulse_of(app);
            assert_eq!((text.as_str(), vis, app.world().resource::<FirstHarvestEpiphany>().pulse_until), (expected, Visibility::Visible, CUE_SECS));
            app.world_mut().resource_mut::<bevy::time::Time<bevy::time::Virtual>>().set_max_delta(std::time::Duration::from_secs(5));
            app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f64(CUE_SECS + 0.05)));
            app.update();
            let (text, vis) = pulse_of(app);
            assert_eq!((text.as_str(), vis, app.world().resource::<FirstHarvestEpiphany>().pulse_until), (expected, Visibility::Hidden, CUE_SECS));
        });
    }
    #[test]
    fn flv7_pause_or_places_hides_the_find_line() {
        for (tag, pause, places) in [("flv7p", true, false), ("flv7d", false, true)] {
            flv(tag, HudPresetId::Classic, PlaceId::Sanctuary, yard_find(PlaceId::Sanctuary), |app, expected| {
                app.world_mut().resource_mut::<HouseLabel>().settings_open = pause;
                app.world_mut().resource_mut::<PlacesPlate>().open = places;
                show2(app);
                assert_eq!(pulse_of(app), (expected.to_string(), Visibility::Hidden), "{tag}");
            });
        }
    }
    #[test]
    fn flv8_other_top_toast_occupants_stay_hidden() {
        let ids = [ID_PICKUP, ID_THRIVING, ID_SOVEREIGN, ID_WHISPER, ID_WELCOME];
        flv("flv8", HudPresetId::Classic, PlaceId::Sanctuary, yard_find(PlaceId::Sanctuary), |app, expected| {
            let spawned: Vec<_> = ids.into_iter().map(|id| (id, app.world_mut().spawn((Node::default(), Visibility::Visible, HudSlab(id))).id())).collect();
            show2(app);
            assert_eq!(pulse_of(app), (expected.to_string(), Visibility::Visible));
            for (id, entity) in spawned { assert_eq!(*app.world().get::<Visibility>(entity).unwrap(), Visibility::Hidden, "{id}"); }
            let yielded = &app.world().resource::<HudYielded>().0;
            assert!(ids.into_iter().all(|id| yielded.contains(&id)) && !yielded.contains(&ID_PULSE));
        });
    }
    #[test]
    fn flv10_find_line_stays_off_the_guidance_strip() {
        flv("flv10", HudPresetId::Classic, PlaceId::Sanctuary, yard_find(PlaceId::Sanctuary), |app, expected| {
            show2(app);
            let guide = app.world_mut().query_filtered::<&Text, With<FirstSessionGuidanceText>>().single(app.world()).unwrap().as_str().to_string();
            assert!(guide != expected && !guide.contains(expected), "{guide}");
            assert_eq!(pulse_of(app), (expected.to_string(), Visibility::Visible));
        });
    }
    use crate::first_harvest_epiphany::{pulse_line_is_take_or_tend, take_pulse_line, take_tired_line, tend_pulse_at_place};
    use crate::harvest_feel::SoftRbePool;
    fn take_and_tend_lines() -> Vec<String> {
        let pool = SoftRbePool::default().line();
        vec![
            take_pulse_line(true, "North Well", 0.4, "E", &pool),
            take_pulse_line(true, "North Well", 0.4, "A", &pool),
            take_tired_line("North Well"),
            tend_harmony_pulse_line("Sanctuary ember", 0.4),
            tend_pulse_at_place("Sanctuary ember", 0.4, Some("Sanctuary")),
            tend_pulse_at_place("the node", 1.2, Some("Threshold-near")),
        ]
    }
    fn lines_that_are_not_take_or_tend() -> Vec<String> {
        let mut v = vec![
            "Not your charter / Peace visitor".to_string(), "Step closer to North Well · then E".to_string(),
            "Step closer to North Well · tap E take · hold E tend".to_string(), "Step closer to North Well · tap A take · hold A tend".to_string(),
            hurt_line(HIT), hurt_line(LUNGE_HIT), wake_cue(), wake_cue_at(PlaceId::Sanctuary), wake_cue_at(PlaceId::Heartwood),
            format!("{PREDATOR_NAME} is down"), format!("Missed {PREDATOR_NAME}"), LUNGE_TELL_TEXT.to_string(), crate::droid::DROID_TELL_TEXT.to_string(),
            tend_breathe_answer().to_string(), "taken with mercy".to_string(), String::new(),
        ];
        v.extend((0..crate::skill_xp::SKILL_NAMES.len()).map(|k| level_up_line(k, 2)));
        v.extend(shared::temper::NAMED_FINDS.iter().map(crate::loot_drops::find_toast));
        v.push(fire_cue(PlaceId::Heartwood, &CombatState { predator_taken: HIT, ..default() }, true, XP_PER_LANDED_HIT).unwrap());
        v.push(take_pulse_line(false, "North Well", 0.4, "E", &SoftRbePool::default().line()));
        v
    }
    use crate::first_harvest_epiphany::tend_breathe_answer;
    fn ttv_pulse_visible(tag: &str, preset: HudPresetId, lines: Vec<String>, want: Visibility) {
        flv(tag, preset, PlaceId::Sanctuary, FoundFinds::default(), |app, _| {
            for line in lines {
                { let mut epi = app.world_mut().resource_mut::<FirstHarvestEpiphany>(); (epi.pulse_line, epi.pulse_until) = (line.clone(), CUE_SECS); }
                app.update();
                assert_eq!((pulse_of(app).1, app.world().resource::<FirstHarvestEpiphany>().pulse_line.as_str()), (want, line.as_str()), "{tag} {line}");
            }
        });
    }
    #[test]
    fn ttv1_classic_yard_take_and_tend_lines_visible() { ttv_pulse_visible("ttv1", HudPresetId::Classic, take_and_tend_lines(), Visibility::Visible); }
    #[test]
    fn ttv2_minimal_yard_take_and_tend_lines_visible() { ttv_pulse_visible("ttv2", HudPresetId::Minimal, take_and_tend_lines(), Visibility::Visible); }
    #[test]
    fn ttv3_management_take_and_tend_lines_stay_visible() { ttv_pulse_visible("ttv3", HudPresetId::Management, take_and_tend_lines(), Visibility::Visible); }
    #[test]
    fn ttv4_other_pulses_stay_hidden_in_the_clean_yard() {
        let hidden: Vec<String> = lines_that_are_not_take_or_tend().into_iter().filter(|l| !crate::hud_presets::pulse_passes_clean_hide(l)).collect();
        assert!(hidden.len() >= 14, "{}", hidden.len());
        ttv_pulse_visible("ttv4c", HudPresetId::Classic, hidden.clone(), Visibility::Hidden);
        ttv_pulse_visible("ttv4m", HudPresetId::Minimal, hidden, Visibility::Hidden);
    }
    #[test]
    fn ttv5_the_shape_matches_the_real_builders_and_nothing_else() {
        assert!(take_and_tend_lines().iter().all(|l| pulse_line_is_take_or_tend(l)));
        for line in lines_that_are_not_take_or_tend() { assert!(!pulse_line_is_take_or_tend(&line), "{line}"); }
        for part in ["Take at ", "Taken · +", "Tended ", " vitality · hold ", " · +0.4 harmony", " is tired · tend it for more", "is tired · tend it"] { assert!(!pulse_line_is_take_or_tend(part), "{part}"); }
        let pool = SoftRbePool::default().line();
        assert!(!pulse_line_is_take_or_tend(&format!("Take at North Well · +0.4 · {}", &pool[..4])));
        assert!(pulse_line_is_take_or_tend("Tended North Well · +0.4 harmony"), "TEND-FEEL-1: this is now the whole tend line");
        assert!(!pulse_line_is_take_or_tend("Tended North Well · +0.4"));
        assert!(!pulse_line_is_take_or_tend("Taken · +0.4 vitality · hold E"));
        assert!(!pulse_line_is_take_or_tend("Tended North Well harmony"), "TEND-FEEL-1: the credit is part of the shape");
        assert!(!pulse_line_is_take_or_tend("North Well still glows · +0.4 vitality · hold E"));
        assert!(!pulse_line_is_take_or_tend(&format!("Bait at North Well · +0.4 · {pool}")));
        assert!(!pulse_line_is_take_or_tend("North Well · +0.4 vitality · hold E to tend"));
    }
    #[test]
    fn ttv6_first_tired_and_tend_pass_ordinary_later_takes_do_not() {
        let pool = SoftRbePool::default().line();
        for n in 0..1000u32 {
            let c = n as f32 * 0.1;
            for line in [take_pulse_line(true, "North Well", c, "E", &pool), take_tired_line("North Well"), tend_pulse_at_place("North Well", c, (n % 2 == 0).then_some("Heartwood"))] {
                assert!(crate::hud_presets::pulse_passes_clean_hide(&line), "{n} {line}");
            }
            assert!(!crate::hud_presets::pulse_passes_clean_hide(&take_pulse_line(false, "North Well", c, "E", &pool)), "{n}");
            assert!(!crate::hud_presets::pulse_passes_clean_hide(&take_pulse_line(false, "the node", c, "A", &pool)), "{n}");
        }
    }
    /// CARD TAKE-TEND-SENSE-1 — an ordinary later take stays off the clean yard and on in Management.
    /// "Take at …" is still written.
    #[test]
    fn ttv10_ordinary_later_take_hidden_in_the_clean_yard_shown_in_management() {
        let line = take_pulse_line(false, "North Well", 0.4, "E", &SoftRbePool::default().line());
        assert!(line.starts_with("Take at ") && !pulse_line_is_take_or_tend(&line), "{line}");
        ttv_pulse_visible("ttv10c", HudPresetId::Classic, vec![line.clone()], Visibility::Hidden);
        ttv_pulse_visible("ttv10m", HudPresetId::Minimal, vec![line.clone()], Visibility::Hidden);
        ttv_pulse_visible("ttv10g", HudPresetId::Management, vec![line], Visibility::Visible);
    }
    /// CARD YARD-REGROWTH-1 AMEND 2 — the three sapling lines on the real Pulse slab.
    fn sapling_lines() -> Vec<String> {
        use crate::yard_regrowth::{GROWN_LINE, HINT_LINE, TENDED_LINE};
        vec![HINT_LINE.to_string(), TENDED_LINE.to_string(), GROWN_LINE.to_string()]
    }
    /// Near misses of the three lines. None of them passes the older rules either, so none is filtered out below.
    fn sapling_near_misses() -> Vec<String> {
        [
            "E tend the sapling", "Tended the sapling", "Your tree has grown back.", "Tended the sapling · it grows faster!", "your tree has grown back",
            "E tend the sapling · it grows back sooner ", " Your tree has grown back", "e tend the sapling · it grows back sooner", "TENDED THE SAPLING · IT GROWS FASTER",
            "Your tree has grown", "Your tree is a sapling", "E tend the sapling · it grows back sooner · Take at North Well",
        ].map(String::from).to_vec()
    }
    fn not_on_the_sapling_list() -> Vec<String> {
        let mut v = lines_that_are_not_take_or_tend();
        v.extend(sapling_near_misses());
        v
    }
    #[test]
    fn yr2_classic_yard_sapling_lines_visible() { ttv_pulse_visible("yr2a", HudPresetId::Classic, sapling_lines(), Visibility::Visible); }
    #[test]
    fn yr2_minimal_yard_sapling_lines_visible() { ttv_pulse_visible("yr2b", HudPresetId::Minimal, sapling_lines(), Visibility::Visible); }
    #[test]
    fn yr2_management_sapling_lines_stay_visible() { ttv_pulse_visible("yr2c", HudPresetId::Management, sapling_lines(), Visibility::Visible); }
    #[test]
    fn yr2_lines_not_on_the_list_stay_hidden_in_classic_and_minimal() {
        // the older allowed lines (finds, tells, level-ups) are skipped here; every other line must be hidden
        // The near misses are never filtered, so a rule that is too broad cannot hide itself by passing them.
        let near = sapling_near_misses();
        let older = |l: &String| !(pulse_line_is_take_or_tend(l) || l == LUNGE_TELL_TEXT || l == crate::droid::DROID_TELL_TEXT || shared::temper::NAMED_FINDS.iter().any(|f| crate::loot_drops::find_toast(f) == *l));
        let mut hidden: Vec<String> = not_on_the_sapling_list().into_iter().filter(|l| older(l) && !l.ends_with(&level_up_line(crate::skill_xp::COMBAT, 2))).collect();
        hidden.retain(|l| !crate::hud_presets::pulse_passes_clean_hide(l) || near.contains(l));
        assert!(hidden.len() >= 20 && near.iter().all(|l| hidden.contains(l)), "{}", hidden.len());
        assert!(hidden.iter().all(|l| !crate::yard_regrowth::pulse_line_is_sapling(l)));
        ttv_pulse_visible("yr2d", HudPresetId::Classic, hidden.clone(), Visibility::Hidden);
        ttv_pulse_visible("yr2e", HudPresetId::Minimal, hidden, Visibility::Hidden);
    }
    #[test]
    fn yr2_a_sapling_line_hides_after_the_cue_and_with_pause_or_places() {
        let line = sapling_lines()[0].clone();
        flv("yr2f", HudPresetId::Classic, PlaceId::Sanctuary, FoundFinds::default(), |app, _| {
            { let mut epi = app.world_mut().resource_mut::<FirstHarvestEpiphany>(); (epi.pulse_line, epi.pulse_until) = (line.clone(), CUE_SECS); }
            app.update();
            assert_eq!(pulse_of(app), (line.clone(), Visibility::Visible));
            app.world_mut().resource_mut::<bevy::time::Time<bevy::time::Virtual>>().set_max_delta(std::time::Duration::from_secs(5));
            app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f64(CUE_SECS + 0.05)));
            app.update();
            assert_eq!(pulse_of(app), (line.clone(), Visibility::Hidden));
        });
        for (tag, pause, places) in [("yr2g", true, false), ("yr2h", false, true)] {
            flv(tag, HudPresetId::Classic, PlaceId::Sanctuary, FoundFinds::default(), |app, _| {
                app.world_mut().resource_mut::<HouseLabel>().settings_open = pause;
                app.world_mut().resource_mut::<PlacesPlate>().open = places;
                { let mut epi = app.world_mut().resource_mut::<FirstHarvestEpiphany>(); (epi.pulse_line, epi.pulse_until) = (line.clone(), CUE_SECS); }
                app.update(); app.update();
                assert_eq!(pulse_of(app), (line.clone(), Visibility::Hidden), "{tag}");
            });
        }
    }
    /// COMBAT-FEEL-1 (Core's dead-copy law) — the real systems, end to end: a jumped lunge opens the counter window
    /// (predator_lunge), the next strike lands through combat_fire, and the real combat_text_post spawns the float.
    /// Returns the visible-float facts: (Counter floats, other floats, Counter float visible and on the UI camera, counters).
    /// FIRST-FIGHT-SIGNPOST-1 — floats spawn Hidden and show once a world camera places them; this test app has no Camera3d,
    /// so "shown" here means spawned for the UI camera (foe_plate_and_float_tests covers the placed path).
    const NO_WORLD_CAMERA: bool = true;
    fn counter_float_run(tag: &str, preset: HudPresetId, dodge: bool) -> (usize, usize, bool, u32) {
        use crate::ui_above_world::LivedUiCamera;
        flv(tag, preset, PlaceId::Heartwood, FoundFinds::default(), |app, _| {
            let [x, z] = fight_home(PlaceId::Heartwood);
            app.add_plugins(crate::combat_text::CombatTextPlugin);
            app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(20)));
            app.insert_resource(SkillXp::default());
            app.insert_resource(HitFeel { last_reach: true, ..Default::default() });
            app.insert_resource(CombatState { lunge_timer: if dodge { LUNGE_SECS - 0.01 } else { 0.0 }, ..Default::default() });
            app.insert_resource(SoftPresence { position: Vec3::new(x, if dodge { 0.8 } else { 0.0 }, z), velocity: Vec3::ZERO, grounded: !dodge, prev_tick: None, curr_tick: None });
            app.insert_resource(ButtonInput::<MouseButton>::default());
            app.world_mut().spawn((Window { focused: true, ..default() }, PrimaryWindow));
            let ui_cam = app.world_mut().spawn(LivedUiCamera).id();
            app.update(); // prime the clock: Bevy's first frame has a zero delta
            app.add_systems(Update, (predator_lunge, combat_fire).chain());
            assert_eq!(app.world().resource::<ActiveHudPreset>().id, Some(preset));
            assert_eq!(*app.world().resource::<LaunchDoor>(), LaunchDoor::InYard);
            app.update(); // the jumped lunge comes due: the dodge opens the window
            assert_eq!(app.world().resource::<HitFeel>().counter_until > 0.0, dodge, "{tag}: the dodge opens the counter window");
            app.world_mut().resource_mut::<SoftPresence>().grounded = true;
            app.world_mut().resource_mut::<SoftPresence>().position.y = 0.0;
            let mut lmb = ButtonInput::<MouseButton>::default();
            lmb.press(FIRE);
            app.insert_resource(lmb);
            app.update(); // the strike lands in combat_fire; combat_text_post spawns the floats
            assert_eq!(app.world().resource::<CombatState>().strikes, 1, "{tag}: one strike");
            let counters = app.world().resource::<HitFeel>().counters;
            let mut floats = app.world_mut().query::<(&Text, &Visibility, &bevy::ui::UiTargetCamera)>();
            let rows: Vec<(String, bool)> = floats.iter(app.world()).map(|(t, v, cam)| (t.as_str().to_string(), cam.0 == ui_cam && (*v != Visibility::Hidden || NO_WORLD_CAMERA))).filter(|(t, _)| !t.ends_with(" XP")).collect(); // HIT-XP-1: the +XP float has its own test (hx6)
            let word: Vec<&(String, bool)> = rows.iter().filter(|(t, _)| t == COUNTER_WORD).collect();
            (word.len(), rows.len() - word.len(), !word.is_empty() && word.iter().all(|(_, shown)| *shown), counters)
        })
    }
    /// COMBAT-FEEL-1 (councils: no garbled Counter) — the same real path as counter_float_run, read down to the spawned
    /// floaters: the Counter float and the Hit float from the same strike must not land on the same screen line.
    /// Returns (Counter lift, Hit lift, other lifts, same anchor, Hit y minus Counter y on screen, font px).
    fn counter_lift_run(tag: &str, preset: HudPresetId) -> (f32, f32, Vec<f32>, bool, f32, f32) {
        use crate::ui_above_world::LivedUiCamera;
        use crate::combat_text::{float_screen_y, CombatFloater};
        flv(tag, preset, PlaceId::Heartwood, FoundFinds::default(), |app, _| {
            let [x, z] = fight_home(PlaceId::Heartwood);
            app.add_plugins(crate::combat_text::CombatTextPlugin);
            app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(20)));
            app.insert_resource(SkillXp::default());
            app.insert_resource(HitFeel { last_reach: true, ..Default::default() });
            app.insert_resource(CombatState { lunge_timer: LUNGE_SECS - 0.01, ..Default::default() });
            app.insert_resource(SoftPresence { position: Vec3::new(x, 0.8, z), velocity: Vec3::ZERO, grounded: false, prev_tick: None, curr_tick: None });
            app.insert_resource(ButtonInput::<MouseButton>::default());
            app.world_mut().spawn((Window { focused: true, ..default() }, PrimaryWindow));
            app.world_mut().spawn(LivedUiCamera);
            app.update(); // prime the clock: Bevy's first frame has a zero delta
            app.add_systems(Update, (predator_lunge, combat_fire).chain());
            app.update(); // the jumped lunge: the dodge opens the window
            app.world_mut().resource_mut::<SoftPresence>().grounded = true;
            app.world_mut().resource_mut::<SoftPresence>().position.y = 0.0;
            let mut lmb = ButtonInput::<MouseButton>::default();
            lmb.press(FIRE);
            app.insert_resource(lmb);
            app.update(); // the counter strike: Counter and Hit floats from the same strike
            let font = crate::combat_text::combat_text_font_px(&app.world().resource::<crate::local_settings::LocalSettingsState>().inner);
            let mut q = app.world_mut().query::<(&Text, &CombatFloater)>();
            let rows: Vec<(String, f32, Vec3)> = q.iter(app.world()).map(|(t, f)| (t.as_str().to_string(), f.lift_px, f.anchor)).collect();
            let counter: Vec<&(String, f32, Vec3)> = rows.iter().filter(|r| r.0 == COUNTER_WORD).collect();
            let hit: Vec<&(String, f32, Vec3)> = rows.iter().filter(|r| r.0.starts_with("Hit ")).collect();
            assert_eq!((counter.len(), hit.len()), (1, 1), "{tag}: one Counter and one Hit float from the strike: {rows:?}");
            let others: Vec<f32> = rows.iter().filter(|r| r.0 != COUNTER_WORD && !r.0.ends_with(" XP")).map(|r| r.1).collect(); // HIT-XP-1: the +XP float sits one font up (hx6)
            let (c, h) = (counter[0], hit[0]);
            let gap = float_screen_y(300.0, h.1) - float_screen_y(300.0, c.1);
            (c.1, h.1, others, c.2 == h.2, gap, font)
        })
    }
    #[test]
    fn cf1_the_counter_float_sits_above_the_hit_float_in_classic_and_minimal() {
        for (tag, preset) in [("cf1la", HudPresetId::Classic), ("cf1lb", HudPresetId::Minimal)] {
            let (counter, hit, others, same_anchor, gap, font) = counter_lift_run(tag, preset);
            let lift = font * crate::combat_text::COUNTER_LIFT_FONTS;
            assert!(lift >= font, "{tag}: at least one font height");
            assert!(same_anchor, "{tag}: both floats come from the same strike at the same anchor");
            assert_eq!(hit, 0.0, "{tag}: the Hit float does not move");
            assert!(others.iter().all(|l| *l == 0.0), "{tag}: no other float moves: {others:?}");
            assert!((counter - lift).abs() < 1e-4, "{tag}: the Counter float is lifted by the chosen lift: {counter} vs {lift}");
            assert!(gap >= lift - 1e-4, "{tag}: on screen the Counter line sits at least the lift above the Hit line, so they never overprint: {gap}");
        }
    }
    #[test]
    fn cf1_only_the_counter_word_is_lifted_and_other_floats_keep_their_place() {
        use crate::combat_text::{float_lift_px, float_screen_y, COUNTER_LIFT_FONTS};
        assert_eq!(float_lift_px(COUNTER_WORD, 12.0), 12.0 * COUNTER_LIFT_FONTS);
        for line in ["Hit Heartwood Prowler 8", "Took 15", "Missed Heartwood Prowler", "Jump to dodge Heartwood Prowler", "Counter ", "counter", "Counter 8", ""] {
            assert_eq!(float_lift_px(line, 12.0), 0.0, "{line:?}");
        }
        for (h, vy) in [(800.0f32, 300.0f32), (720.0, 10.0), (1080.0, 900.0)] {
            assert_eq!(float_screen_y(vy, 0.0), vy, "an unlifted float sits at its viewport y (FIRST-FIGHT-SIGNPOST-1: top-left, no mirror, no age drift); h {h}");
        }
    }
    #[test]
    fn cf1_a_dodged_lunge_then_a_strike_shows_the_counter_float_in_classic() {
        assert_eq!(counter_float_run("cf1ca", HudPresetId::Classic, true), (1, 2, true, 1), "Classic: one visible Counter float beside the Hit float and the dodged lunge's Missed float");
    }
    #[test]
    fn cf1_a_dodged_lunge_then_a_strike_shows_the_counter_float_in_minimal() {
        assert_eq!(counter_float_run("cf1cb", HudPresetId::Minimal, true), (1, 2, true, 1), "Minimal: one visible Counter float beside the Hit float and the dodged lunge's Missed float");
    }
    #[test]
    fn cf1_a_plain_strike_shows_no_counter_float_in_classic_or_minimal() {
        for (tag, preset) in [("cf1cc", HudPresetId::Classic), ("cf1cd", HudPresetId::Minimal)] {
            let (counter, other, shown, counters) = counter_float_run(tag, preset, false);
            assert_eq!((counter, shown, counters), (0, false, 0), "{tag}: no dodge, no Counter word");
            assert_eq!(other, 1, "{tag}: the ordinary Hit float is still there");
        }
    }
    #[test]
    fn cf1_the_counter_word_route_to_the_post_system_is_pinned_in_source() {
        // The word must come out of line_for through the real post system, not just apply_event: pin the route in source.
        let prod = include_str!("combat_text.rs").split("#[cfg(test)]\nmod tests {").next().unwrap();
        assert!(prod.contains("CombatTextKind::Counter => crate::combat_core::COUNTER_WORD.to_string()"));
        assert!(prod.contains("for ev in queue.events.drain(..) { apply_event(ev, &s, &mut log, &mut float); }"), "the post system applies every queued event");
        let fire = include_str!("combat_core.rs").split("\n#[cfg(test)]\nmod tests {").next().unwrap();
        assert_eq!(fire.matches("crate::combat_text::hook_counter(&mut cmd, presence.position);").count(), 1, "one counter push, in combat_fire");
    }
    #[test]
    fn ttv7_other_top_toast_occupants_stay_hidden_with_a_take_line() {
        let ids = [ID_PICKUP, ID_THRIVING, ID_SOVEREIGN, ID_WHISPER, ID_WELCOME];
        for (tag, line) in [("ttv7a", take_and_tend_lines()[2].clone()), ("ttv7b", take_and_tend_lines()[4].clone())] {
            flv(tag, HudPresetId::Classic, PlaceId::Sanctuary, FoundFinds::default(), |app, _| {
                let spawned: Vec<_> = ids.into_iter().map(|id| (id, app.world_mut().spawn((Node::default(), Visibility::Visible, HudSlab(id))).id())).collect();
                { let mut epi = app.world_mut().resource_mut::<FirstHarvestEpiphany>(); (epi.pulse_line, epi.pulse_until) = (line.clone(), CUE_SECS); }
                app.update(); app.update();
                assert_eq!(pulse_of(app), (line.clone(), Visibility::Visible));
                for (id, entity) in spawned { assert_eq!(*app.world().get::<Visibility>(entity).unwrap(), Visibility::Hidden, "{id}"); }
                let yielded = &app.world().resource::<HudYielded>().0;
                assert!(ids.into_iter().all(|id| yielded.contains(&id)) && !yielded.contains(&ID_PULSE));
            });
        }
    }
    #[test]
    fn ttv8_take_line_hides_after_the_cue_and_with_pause_or_places() {
        let line = take_and_tend_lines()[2].clone();
        flv("ttv8a", HudPresetId::Classic, PlaceId::Sanctuary, FoundFinds::default(), |app, _| {
            { let mut epi = app.world_mut().resource_mut::<FirstHarvestEpiphany>(); (epi.pulse_line, epi.pulse_until) = (line.clone(), CUE_SECS); }
            app.update();
            assert_eq!(pulse_of(app), (line.clone(), Visibility::Visible));
            app.world_mut().resource_mut::<bevy::time::Time<bevy::time::Virtual>>().set_max_delta(std::time::Duration::from_secs(5));
            app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f64(CUE_SECS + 0.05)));
            app.update();
            assert_eq!(pulse_of(app), (line.clone(), Visibility::Hidden));
        });
        for (tag, pause, places) in [("ttv8p", true, false), ("ttv8d", false, true)] {
            flv(tag, HudPresetId::Classic, PlaceId::Sanctuary, FoundFinds::default(), |app, _| {
                app.world_mut().resource_mut::<HouseLabel>().settings_open = pause;
                app.world_mut().resource_mut::<PlacesPlate>().open = places;
                { let mut epi = app.world_mut().resource_mut::<FirstHarvestEpiphany>(); (epi.pulse_line, epi.pulse_until) = (line.clone(), CUE_SECS); }
                app.update(); app.update();
                assert_eq!(pulse_of(app), (line.clone(), Visibility::Hidden), "{tag}");
            });
        }
    }
    #[test]
    fn ttv9_resolve_take_and_resolve_tend_write_through_the_shared_builders() {
        let src = include_str!("first_harvest_epiphany.rs");
        let prod = &src[..src.find("#[cfg(test)]").expect("test mod")];
        assert_eq!(prod.matches("take_pulse_line(first, node_name, credited, use_label, &pool.line())").count(), 1);
        assert_eq!(prod.matches("state.pulse_line = tend_pulse_at_place(node_name, credited, place);").count(), 1);
        assert_eq!((prod.matches("format!(\"Take at ").count(), prod.matches("format!(\"Taken · +").count()), (1, 1), "the take words live in one builder");
        let hud = include_str!("hud_presets.rs");
        let hud_prod = &hud[..hud.find("#[cfg(test)]").expect("test mod")];
        assert_eq!(hud_prod.matches("crate::first_harvest_epiphany::pulse_line_is_take_or_tend(pulse_line)").count(), 1);
        assert_eq!(crate::hud_presets::LIVED_HUD_CLEAN_SUPPRESSED.len(), 15);
        assert_eq!(prod.matches("take_tires_node(before, node.vitality)").count(), 1, "crossing");
        assert_eq!(prod.matches("!first && tired").count(), 1, "tired branch");
        assert_eq!(prod.matches("tend_restores(node_vitality)").count(), 1, "restore");
        assert_eq!(prod.matches("if restored {").count(), 1, "guarded write");
        assert_eq!(prod.matches("format!(\"{} is tired · tend it for more\", spoken_node_cap(node_name))").count(), 1, "one tired builder");
    }

    fn thread(app: &mut App) { fn set(app: &mut App, label: impl bevy::ecs::schedule::ScheduleLabel) { app.edit_schedule(label, |s| { s.set_executor(bevy::ecs::schedule::SingleThreadedExecutor::new()); }); } set(app, Startup); set(app, First); set(app, PreUpdate); set(app, Update); set(app, PostUpdate); set(app, Last); crate::test_env::single_thread(app); }
    fn tick(app: &mut App, dt: f32) { app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f32(dt))); app.update(); }
    fn rings<C: Component>(app: &mut App) -> Vec<Visibility> { app.world_mut().query_filtered::<&Visibility, With<C>>().iter(app.world()).copied().collect() }
    fn yard<R>(tag: &str, preset: HudPresetId, place: PlaceId, tier: DifficultyTier, at: [f32; 2], body: impl FnOnce(&mut App) -> R) -> R {
        in_user_dir(tag, |_| { let mut app = App::new(); app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default(), crate::input::InputPlugin, crate::first_session_guidance::FirstSessionGuidancePlugin, crate::first_harvest_epiphany::FirstHarvestEpiphanyPlugin, HudLayoutPlugin, crate::ui_font::UiFontPlugin, CombatCorePlugin)).init_asset::<bevy::audio::AudioSource>().init_asset::<Mesh>().init_asset::<StandardMaterial>().insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::ZERO)).insert_resource(ActiveHudPreset { id: Some(preset) }).insert_resource(LaunchDoor::InYard).insert_resource(HouseLabel::default()).insert_resource(PlacesPlate::default()).insert_resource(CalmQueue::default()).insert_resource(HexTravelState { current: place }).insert_resource(ButtonInput::<KeyCode>::default()).insert_resource(SoftPresence { position: Vec3::new(at[0], 0.9, at[1]), grounded: true, ..default() }).insert_resource(AreaDifficulty { default: tier, ..Default::default() }).init_resource::<SkillXp>().insert_resource(crate::local_settings::LocalSettingsState { inner: shared::local_settings::LocalSettings::default(), dirty: false }).init_resource::<crate::hour_sacred::HourSacred>().init_resource::<crate::thriving_moments::ThrivingMoments>().init_resource::<crate::abundance_journey_echo::AbundanceJourneyEcho>().init_resource::<crate::mercy_harvest_nodes::NearbyMercyNode>().init_resource::<crate::harvest_feel::SoftRbePool>().init_resource::<crate::world_answer::WorldAnswer>().add_message::<bevy::input::keyboard::KeyboardInput>().add_message::<bevy::input::mouse::MouseButtonInput>().add_message::<bevy::input::touch::TouchInput>().add_message::<GamepadRumbleRequest>(); thread(&mut app); app.world_mut().resource_mut::<bevy::time::Time<bevy::time::Virtual>>().set_max_delta(std::time::Duration::from_secs(5)); app.world_mut().spawn((Window { focused: true, ..default() }, PrimaryWindow)); app.update(); body(&mut app) })
    }
    fn open_lunge(app: &mut App) -> (String, Vec<Visibility>, String, Visibility) { tick(app, LUNGE_SECS - LUNGE_TELL_SECS + 0.02); let wrote = app.world().resource::<FirstHarvestEpiphany>().pulse_line.clone(); let dots = rings::<LungeTell>(app); tick(app, 0.0); let (text, vis) = pulse_of(app); (wrote, dots, text, vis) }
    fn shown_lunge(tag: &str, preset: HudPresetId, tier: DifficultyTier) { yard(tag, preset, PlaceId::Heartwood, tier, PREDATOR_HOME, |app| { let (wrote, dots, text, vis) = open_lunge(app); assert_eq!((wrote.as_str(), text.as_str(), vis, app.world().resource::<CombatState>().player_taken), (LUNGE_TELL_TEXT, LUNGE_TELL_TEXT, Visibility::Visible, 0), "{tag}"); assert!(!dots.is_empty() && dots.iter().all(|d| *d == Visibility::Hidden), "{tag}"); }); }
    #[test]
    fn tv1_sworn_lunge_tell_visible_ring_hidden() { for (tag, tier) in [("tv1s", DifficultyTier::Sworn), ("tv1u", DifficultyTier::Unbroken)] { shown_lunge(tag, HudPresetId::Classic, tier); } }
    #[test]
    fn tv3_minimal_lunge_tell_visible() { shown_lunge("tv3l", HudPresetId::Minimal, DifficultyTier::Sworn); }
    #[test]
    fn tv4_management_lunge_tell_visible() { shown_lunge("tv4", HudPresetId::Management, DifficultyTier::Sworn); }
    #[test]
    fn tv5_sheltered_and_steady_write_no_lunge_tell() { for (tag, tier) in [("tv5s", DifficultyTier::Sheltered), ("tv5y", DifficultyTier::Steady)] { yard(tag, HudPresetId::Classic, PlaceId::Heartwood, tier, PREDATOR_HOME, |app| { let (wrote, dots, _, _) = open_lunge(app); assert!(wrote.is_empty() && !dots.is_empty() && dots.iter().all(|d| *d == Visibility::Visible), "{tag} {wrote}"); }); } }
    fn cross(app: &mut App, taken: u32) { app.world_mut().resource_mut::<SkillXp>().xp[COMBAT] = crate::skill_xp::xp_for_level(2) - XP_PER_LANDED_HIT; app.world_mut().resource_mut::<CombatState>().predator_taken = taken; app.world_mut().resource_mut::<StrikeBuffer>().fire = true; tick(app, 0.0); tick(app, 0.0); }
    #[test]
    fn lv2_combat_level_and_joined_kill_visible() {
        yard("lv2a", HudPresetId::Classic, PlaceId::Sanctuary, DifficultyTier::Sheltered, STAVEHOLD_FIGHT_HOME, |app| { cross(app, 0); assert_eq!(pulse_of(app), (level_up_line(COMBAT, 2), Visibility::Visible)); assert!(app.world().resource::<CombatState>().predator_taken < HEALTH); });
        yard("lv2b", HudPresetId::Classic, PlaceId::Heartwood, DifficultyTier::Sheltered, PREDATOR_HOME, |app| { cross(app, HEALTH - HIT); let want = { let combat = app.world().resource::<CombatState>(); assert!(combat.predator_taken >= HEALTH); fire_line(PlaceId::Heartwood, combat, true, XP_PER_LANDED_HIT, Some(2)).unwrap() }; assert!(want.ends_with(&level_up_line(COMBAT, 2))); assert_eq!(pulse_of(app), (want, Visibility::Visible)); });
    }
    #[test]
    fn lv3_combat_level_visible_on_the_next_frame() { yard("lv3", HudPresetId::Classic, PlaceId::Sanctuary, DifficultyTier::Sheltered, STAVEHOLD_FIGHT_HOME, |app| { let find = crate::loot_drops::find_toast(&shared::temper::NAMED_FINDS[0]); { let mut epi = app.world_mut().resource_mut::<FirstHarvestEpiphany>(); (epi.pulse_line, epi.pulse_until) = (find.clone(), CUE_SECS); } tick(app, 0.0); tick(app, 0.0); assert_eq!(pulse_of(app), (find, Visibility::Visible)); cross(app, 0); assert_eq!(pulse_of(app), (level_up_line(COMBAT, 2), Visibility::Visible)); }); }
    #[test]
    fn nr1_charter_fire_and_wake_stay_hidden() { yard("nr1", HudPresetId::Classic, PlaceId::Sanctuary, DifficultyTier::Sheltered, STAVEHOLD_FIGHT_HOME, |app| { let lines = ["Not your charter / Peace visitor".to_string(), fire_cue(PlaceId::Heartwood, &CombatState { predator_taken: HIT, ..default() }, true, XP_PER_LANDED_HIT).unwrap(), wake_cue_at(PlaceId::Heartwood), wake_cue_at(PlaceId::Sanctuary)]; for line in lines { { let mut epi = app.world_mut().resource_mut::<FirstHarvestEpiphany>(); (epi.pulse_line, epi.pulse_until) = (line.clone(), CUE_SECS); } tick(app, 0.0); assert_eq!((pulse_of(app).1, app.world().resource::<FirstHarvestEpiphany>().pulse_line.as_str()), (Visibility::Hidden, line.as_str()), "{line}"); } }); }
    #[test]
    fn ex1_lunge_tell_and_combat_level_hide_after_cue() {
        yard("ex1t", HudPresetId::Classic, PlaceId::Heartwood, DifficultyTier::Sworn, PREDATOR_HOME, |app| { let (_, _, text, vis) = open_lunge(app); assert_eq!((text.as_str(), vis), (LUNGE_TELL_TEXT, Visibility::Visible)); app.world_mut().resource_mut::<SoftPresence>().grounded = false; tick(app, LUNGE_TELL_SECS + 0.05); assert_eq!((pulse_of(app).1, app.world().resource::<FirstHarvestEpiphany>().pulse_line.as_str()), (Visibility::Hidden, LUNGE_TELL_TEXT)); });
        yard("ex1l", HudPresetId::Classic, PlaceId::Sanctuary, DifficultyTier::Sheltered, STAVEHOLD_FIGHT_HOME, |app| { cross(app, 0); assert_eq!(pulse_of(app).1, Visibility::Visible); app.world_mut().resource_mut::<SoftPresence>().grounded = false; tick(app, CUE_SECS as f32 + 0.05); assert_eq!((pulse_of(app).1, app.world().resource::<FirstHarvestEpiphany>().pulse_line.as_str()), (Visibility::Hidden, level_up_line(COMBAT, 2).as_str())); });
    }
    #[test]
    fn r5_pause_or_places_hides_tell_and_level() { for (tag, pause, places) in [("r5p", true, false), ("r5d", false, true)] { yard(tag, HudPresetId::Classic, PlaceId::Heartwood, DifficultyTier::Sworn, PREDATOR_HOME, |app| { let (_, _, text, vis) = open_lunge(app); assert_eq!((text.as_str(), vis), (LUNGE_TELL_TEXT, Visibility::Visible)); app.world_mut().resource_mut::<HouseLabel>().settings_open = pause; app.world_mut().resource_mut::<PlacesPlate>().open = places; tick(app, 0.0); assert_eq!(pulse_of(app).1, Visibility::Hidden, "{tag}"); { let mut epi = app.world_mut().resource_mut::<FirstHarvestEpiphany>(); (epi.pulse_line, epi.pulse_until) = (level_up_line(COMBAT, 2), CUE_SECS); } tick(app, 0.0); assert_eq!(pulse_of(app).1, Visibility::Hidden, "{tag} level"); }); } }
    #[test]
    fn r2_tell_leaves_other_top_toast_occupants_hidden() {
        let ids = [ID_PICKUP, ID_THRIVING, ID_SOVEREIGN, ID_WHISPER, ID_WELCOME];
        yard("r2", HudPresetId::Classic, PlaceId::Heartwood, DifficultyTier::Sworn, PREDATOR_HOME, |app| { let spawned: Vec<_> = ids.into_iter().map(|id| (id, app.world_mut().spawn((Node::default(), Visibility::Visible, HudSlab(id))).id())).collect(); let (_, _, text, vis) = open_lunge(app); assert_eq!((text.as_str(), vis), (LUNGE_TELL_TEXT, Visibility::Visible)); for (id, entity) in spawned { assert_eq!(*app.world().get::<Visibility>(entity).unwrap(), Visibility::Hidden, "{id}"); } let yielded = &app.world().resource::<HudYielded>().0; assert!(ids.into_iter().all(|id| yielded.contains(&id)) && !yielded.contains(&ID_PULSE)); });
    }

    // CARD COMBAT-CORE-2a SHELL-PLATE — key 2 raises Plate (×0.7 lunge, 3 s) inside the visible tell with a Shell find.
    const CC2A_PLATE_TINT: Color = Color::srgb(0.86, 0.60, 0.22);
    fn cc2a<R>(tag: &str, tier: DifficultyTier, shell: Option<usize>, body: impl FnOnce(&mut App) -> R) -> R {
        yard(tag, HudPresetId::Classic, PlaceId::Heartwood, tier, PREDATOR_HOME, |app| {
            let mut f = app.world_mut().resource_mut::<FoundFinds>();
            f.names = shared::temper::NAMED_FINDS.iter().map(|n| n.name).collect();
            if let Some(i) = shell { for _ in 0..=i { assert!(f.cycle_equipped()); } } // GEAR-EQUIP-1: what satchel + 4 runs
            drop(f);
            app.add_plugins(crate::player_lineage::PlayerLineagePlugin);
            let mat = app.world_mut().resource_mut::<Assets<StandardMaterial>>().add(Color::WHITE);
            let (prim, leaf) = (mat.clone(), app.world_mut().resource_mut::<Assets<StandardMaterial>>().add(Color::WHITE));
            app.world_mut().spawn((crate::human_presence::HumanPresence, Mesh3d::default(), MeshMaterial3d(prim)));
            app.world_mut().spawn(crate::human_presence::HumanPresence).with_child(MeshMaterial3d(leaf));
            tick(app, 0.0);
            body(app)
        })
    }
    /// The primitive root's material and the authored leaf's material, in that order.
    fn cc2a_lanes(app: &App) -> Vec<Color> {
        let (w, mats) = (app.world(), app.world().resource::<Assets<StandardMaterial>>());
        let mut q = w.try_query::<(&MeshMaterial3d<StandardMaterial>, Option<&ChildOf>, Has<crate::human_presence::HumanPresence>)>().unwrap();
        q.iter(w).filter(|(_, up, own)| *own || up.is_some_and(|c| w.get::<crate::human_presence::HumanPresence>(c.parent()).is_some())).map(|(m, _, own)| (!own, mats.get(&m.0).unwrap().base_color)).collect::<std::collections::BTreeMap<_, _>>().into_values().collect()
    }
    fn cc2a_tints(app: &App) -> Vec<Color> { let mut v = cc2a_lanes(app); v.dedup(); v }
    fn cc2a_keys(app: &mut App, keys: &[KeyCode]) {
        keys.iter().for_each(|k| app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(*k));
        tick(app, 0.0);
        keys.iter().for_each(|k| app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset(*k));
    }
    fn cc2a_press_at(app: &mut App, timer: f32) {
        app.world_mut().resource_mut::<CombatState>().lunge_timer = timer;
        cc2a_keys(app, &[KeyCode::Digit2]);
    }
    /// Steps 1/60 s for `secs`; returns each landed lunge's damage in order.
    fn cc2a_hits(app: &mut App, secs: f32) -> Vec<u32> {
        (0..(secs * 60.0).round() as usize).filter_map(|_| { let b = app.world().resource::<CombatState>().player_taken; tick(app, 1.0 / 60.0); Some(app.world().resource::<CombatState>().player_taken.saturating_sub(b)).filter(|d| *d > 0) }).collect()
    }
    const CC2A_TELL: f32 = LUNGE_SECS - LUNGE_TELL_SECS;


    // CLASS-KIT-1 wiring — the class decides keys 2 and 3 in the live yard.
    fn ck1<R>(tag: &str, class: shared::persona::ClassChoice, shell: Option<usize>, body: impl FnOnce(&mut App) -> R) -> R {
        cc2a(tag, DifficultyTier::Sheltered, shell, |app| {
            app.add_plugins(crate::class_kits::ClassKitsPlugin);
            app.world_mut().resource_mut::<crate::class_kits::KitState>().class = class;
            app.world_mut().resource_mut::<SkillXp>().xp[COMBAT] = crate::skill_xp::xp_for_level(crate::class_kits::KIT_KEYS_LEVEL); // LEVEL-3-GOAL-1: the kit tests run with keys 2 and 3 open
            tick(app, 0.0);
            body(app)
        })
    }
    #[test]
    fn ck1_w1_vaultlance_key2_lances_after_its_tell_never_plates_and_pays_its_hit_xp() {
        ck1("ck1w1", shared::persona::ClassChoice::Vaultlance, Some(0), |app| {
            let xp = app.world().resource::<SkillXp>().xp;
            cc2a_press_at(app, CC2A_TELL);
            let (c, k) = (app.world().resource::<CombatState>().clone(), *app.world().resource::<crate::class_kits::KitState>());
            assert_eq!((c.plate_secs, c.plate_armed), (0.0, false), "no Plate in the Striker kit");
            assert!(k.lance_fire_at.is_some() && c.predator_taken == 0, "the lance waits out its tell");
            let div = c.div();
            for _ in 0..30 { tick(app, 1.0 / 60.0); }
            let (c, k) = (app.world().resource::<CombatState>().clone(), *app.world().resource::<crate::class_kits::KitState>());
            assert_eq!((c.predator_taken, k.lances_landed, k.lance_fire_at), (crate::class_kits::LANCE_HIT * div, 1, None));
            // HIT-XP-1 (Core RETURN 7677214222): the lance pays its share of the Prowler like a strike, after the premium.
            let base = crate::hit_xp::base_hit_xp(crate::class_kits::LANCE_HIT * div, HEALTH, crate::hit_xp::foe_worth(HEALTH / div));
            let row = app.world().get_resource::<RunLedger>().and_then(|r| r.row(app.world().resource::<HexTravelState>().current, DifficultyTier::Sheltered));
            let now = app.world().resource::<SkillXp>().xp;
            assert!(base > 0 && now[COMBAT] - xp[COMBAT] == premium_paid(DifficultyTier::Sheltered, base, row, SKILL_PREMIUM_LIVE), "{base} -> {:?}", now);
            assert!((0..now.len()).all(|i| i == COMBAT || now[i] == xp[i]), "only Combat moves");
            assert_eq!(app.world().resource::<SkillXp>().combat_day_hits, 1, "one daily paying hit");
        });
    }
    /// LEVEL-3-GOAL-1 L3G-W1 — the live yard: below Level 3, key 2 inside the Prowler's tell does nothing and the tip holds the strike
    /// line alone; at Level 3 it raises Plate and the tip's second line reads "2 Plate · 3 Wall".
    #[test]
    fn l3g_w1_key_two_waits_for_level_three_in_the_live_yard() {
        for (lvl, open) in [(1u32, false), (2, false), (3, true)] {
            cc2a("l3gw1", DifficultyTier::Sheltered, None, |app| {
                app.add_plugins(crate::class_kits::ClassKitsPlugin);
                app.world_mut().resource_mut::<SkillXp>().xp[COMBAT] = crate::skill_xp::xp_for_level(lvl);
                tick(app, 0.0);
                cc2a_press_at(app, CC2A_TELL);
                assert_eq!(app.world().resource::<CombatState>().plate_secs > 0.0, open, "Level {lvl}: Plate");
                let spans: Vec<String> = app.world_mut().query::<(&crate::class_kits::KitTipLine, &TextSpan)>().iter(app.world()).map(|(_, t)| t.0.clone()).collect();
                assert_eq!(spans.len(), 2, "the two key spans exist");
                assert_eq!(spans.concat(), if open { "
2 Plate · 3 Wall" } else { "" }, "Level {lvl}: tip");
            });
        }
    }
    #[test]
    fn ck1_w2_legionnaire_shell_holds_plate_half_a_second_longer_and_unset_is_unchanged() {
        for (class, want) in [(shared::persona::ClassChoice::Legionnaire, PLATE_SECS + crate::class_kits::SHELL_PLATE_BONUS_SECS), (shared::persona::ClassChoice::Unset, PLATE_SECS), (shared::persona::ClassChoice::Harrier, PLATE_SECS)] {
            ck1("ck1w2", class, Some(0), |app| {
                cc2a_press_at(app, CC2A_TELL);
                assert!((app.world().resource::<CombatState>().plate_secs - want).abs() < 1e-4, "{class:?}");
            });
        }
        ck1("ck1w2b", shared::persona::ClassChoice::Legionnaire, None, |app| {
            cc2a_press_at(app, CC2A_TELL);
            assert!((app.world().resource::<CombatState>().plate_secs - PLATE_SECS).abs() < 1e-4, "Legionnaire has Plate without any find");
        });
    }
    #[test]
    fn ck1_w3_vaultlance_key3_steps_6_m_and_never_raises_a_wall() {
        ck1("ck1w3", shared::persona::ClassChoice::Vaultlance, None, |app| {
            app.world_mut().resource_mut::<CombatState>().droid_tell = true;
            let p0 = app.world().resource::<SoftPresence>().position;
            cc2a_keys(app, &[KeyCode::Digit3]);
            let (c, p1) = (app.world().resource::<CombatState>().clone(), app.world().resource::<SoftPresence>().position);
            assert_eq!((c.wall_secs, c.wall_armed), (0.0, false));
            assert!((Vec2::new(p1.x - p0.x, p1.z - p0.z).length() - crate::class_kits::STEP_M).abs() < 0.05, "{p0} -> {p1}");
            assert_eq!(app.world().resource::<crate::class_kits::KitState>().steps, 1);
            cc2a_keys(app, &[KeyCode::Digit3]);
            assert_eq!(app.world().resource::<crate::class_kits::KitState>().steps, 1, "dim until it rests");
        });
    }
    #[test]
    fn ck1_w5_an_open_panel_owns_the_digits_so_lance_and_step_do_not_fire() {
        for panel in 0..5 {
            ck1("ck1w5", shared::persona::ClassChoice::Vaultlance, None, |app| {
                app.init_resource::<crate::human_inventory::HumanInventory>();
                app.init_resource::<crate::rbe_allocate_choice::RbeAllocateChoice>();
                app.init_resource::<crate::coop_voice::VoiceYard>();
                app.init_resource::<crate::ledger_bind::LedgerYard>();
                app.init_resource::<crate::human_soft_panels::HumanSoftPanels>();
                let open = |app: &mut App, on: bool| match panel {
                    0 => app.world_mut().resource_mut::<crate::human_inventory::HumanInventory>().open = on,
                    1 => app.world_mut().resource_mut::<crate::rbe_allocate_choice::RbeAllocateChoice>().panel_open = on,
                    2 => app.world_mut().resource_mut::<crate::coop_voice::VoiceYard>().sash_open = on,
                    3 => app.world_mut().resource_mut::<crate::ledger_bind::LedgerYard>().sash_open = on,
                    _ => app.world_mut().resource_mut::<crate::human_soft_panels::HumanSoftPanels>().realm_open = on,
                };
                open(app, true);
                let p0 = app.world().resource::<SoftPresence>().position;
                cc2a_keys(app, &[KeyCode::Digit2]);
                cc2a_keys(app, &[KeyCode::Digit3]);
                let (k, p1) = (*app.world().resource::<crate::class_kits::KitState>(), app.world().resource::<SoftPresence>().position);
                assert!(k.lance_fire_at.is_none() && k.steps == 0 && p1 == p0, "panel {panel}: nothing arms or moves while it is open");
                open(app, false);
                tick(app, 0.0);
                cc2a_keys(app, &[KeyCode::Digit2]);
                assert!(app.world().resource::<crate::class_kits::KitState>().lance_fire_at.is_some(), "panel {panel}: closed, the lance arms");
                cc2a_keys(app, &[KeyCode::Digit3]);
                let (k, p2) = (*app.world().resource::<crate::class_kits::KitState>(), app.world().resource::<SoftPresence>().position);
                assert!(k.steps == 1 && p2 != p0, "panel {panel}: closed, the Step moves");
            });
        }
    }
    #[test]
    fn sc1_broker_card_owns_digits_and_closed_card_restores_combat() {
        use crate::hunt_skin::Materials;
        use crate::salvage_compact::SalvageBrokerState;
        ck1("sc1digits", shared::persona::ClassChoice::Vaultlance, Some(0), |app| {
            let home = PREDATOR_HOME;
            app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(home[0], 0.9, home[1] - 2.0);
            app.init_resource::<SalvageBrokerState>();
            app.world_mut().resource_mut::<SalvageBrokerState>().open = true;
            app.insert_resource(Materials { hide: 0, scrap: 30, ore: 0, bandages: 0, cells: 0 })
                .init_resource::<crate::loot_plus::LootPlusState>()
                .init_resource::<crate::human_inventory::HumanInventory>()
                .init_resource::<crate::rbe_allocate_choice::RbeAllocateChoice>()
                .init_resource::<crate::human_soft_panels::HumanSoftPanels>()
                .add_systems(Update, crate::salvage_compact::salvage_broker_barter.after(crate::input::InputMapSet));
            tick(app, 0.0);
            let before = {
                let c = app.world().resource::<CombatState>();
                (c.strikes, c.predator_taken)
            };

            cc2a_keys(app, &[KeyCode::Digit1]);
            cc2a_keys(app, &[KeyCode::Digit2]);
            let m = *app.world().resource::<Materials>();
            assert_eq!((m.scrap, m.ore), (23, 1), "open card: 1 and 2 run both barter deals");
            let c = app.world().resource::<CombatState>();
            assert_eq!((c.strikes, c.predator_taken), before, "open card: no strike");
            assert!(c.digits_blocked);
            assert!(app.world().resource::<crate::class_kits::KitState>().lance_fire_at.is_none(), "open card: no lance");
            assert!(app.world().get_resource::<StrikeBuffer>().is_none_or(|b| b.until.is_none() && !b.fire), "open card: no buffered strike");

            for panel in 0..3 {
                let open = |app: &mut App, on: bool| match panel {
                    0 => app.world_mut().resource_mut::<crate::human_inventory::HumanInventory>().open = on,
                    1 => app.world_mut().resource_mut::<crate::rbe_allocate_choice::RbeAllocateChoice>().panel_open = on,
                    _ => app.world_mut().resource_mut::<crate::human_soft_panels::HumanSoftPanels>().realm_open = on,
                };
                open(app, true);
                cc2a_keys(app, &[KeyCode::Digit1]);
                cc2a_keys(app, &[KeyCode::Digit2]);
                assert_eq!(*app.world().resource::<Materials>(), m, "overlay {panel}: no Scrap spent");
                assert!(app.world().resource::<crate::class_kits::KitState>().lance_fire_at.is_none());
                assert_eq!(app.world().resource::<CombatState>().strikes, before.0);
                open(app, false);
            }

            app.world_mut().resource_mut::<SalvageBrokerState>().open = false;
            tick(app, 0.0);
            cc2a_keys(app, &[KeyCode::Digit2]);
            assert!(app.world().resource::<crate::class_kits::KitState>().lance_fire_at.is_some(), "closed card: 2 arms the lance");
            cc2a_keys(app, &[KeyCode::Digit1]);
            let c = app.world().resource::<CombatState>();
            assert!(!c.digits_blocked);
            assert_eq!(c.strikes, before.0 + 1, "closed card: 1 strikes");
            assert_eq!(*app.world().resource::<Materials>(), m, "closed card: combat keys do not barter");
        });
    }

    #[test]
    fn sc1_broker_card_blocks_plate_and_closed_card_restores_it() {
        cc2a("sc1plate", DifficultyTier::Sheltered, Some(0), |app| {
            app.init_resource::<crate::salvage_compact::SalvageBrokerState>();
            app.world_mut().resource_mut::<crate::salvage_compact::SalvageBrokerState>().open = true;
            cc2a_press_at(app, CC2A_TELL);
            let c = app.world().resource::<CombatState>();
            assert!(!c.plate_armed && c.plate_secs == 0.0, "open card: 2 does not raise Plate");
            app.world_mut().resource_mut::<crate::salvage_compact::SalvageBrokerState>().open = false;
            cc2a_press_at(app, CC2A_TELL);
            let c = app.world().resource::<CombatState>();
            assert!(c.plate_armed && c.plate_secs > 0.0, "closed card: 2 raises Plate");
        });
    }

    #[test]
    fn ck1_w4_the_tip_shows_the_class_keys() {
        ck1("ck1w4", shared::persona::ClassChoice::Vaultlance, None, |app| {
            app.world_mut().resource_mut::<FirstSessionGuidance>().dismiss(); tick(app, 0.0);
            let tips = ats_tips(app);
            assert_eq!(tips[0].1, vec![format!("{SH_STRIKE}\n2 Lance · 3 Step")]);
        });
        ck1("ck1w4b", shared::persona::ClassChoice::Legionnaire, None, |app| {
            tick(app, 0.0);
            assert_eq!(ats_tips(app)[0].1, vec![format!("{SH_STRIKE}\n2 Plate · 3 Wall")]);
        });
        // FIGHT-HUD-1: the tip names the keys only, so a Shell leaves it as it is (the 3.5 s Plate is pinned in class_kits).
        ck1("ck1w4c", shared::persona::ClassChoice::Legionnaire, Some(0), |app| {
            tick(app, 0.0); tick(app, 0.0);
            assert_eq!(ats_tips(app)[0].1, vec![format!("{SH_STRIKE}\n2 Plate · 3 Wall")]);
        });
    }
    #[test]
    fn cc2a_s1_shell_key2_in_tell_plates_lunges_for_three_seconds() {
        cc2a("cc2a1", DifficultyTier::Sheltered, Some(0), |app| {
            cc2a_press_at(app, CC2A_TELL);
            assert_eq!(cc2a_hits(app, 3.4), [11, 11, 15], "plated wraps, then a plain 15");
        });
    }

    #[test]
    fn cc2a_s2_unbroken_17_to_12_and_sworn_to_11() {
        for (tier, want) in [(DifficultyTier::Unbroken, [12, 17]), (DifficultyTier::Sworn, [11, 15]), (DifficultyTier::Steady, [11, 15])] {
            cc2a("cc2a2", tier, Some(0), |app| {
                assert_eq!(enemy_hit(tier, LUNGE_HIT), want[1]);
                cc2a_press_at(app, CC2A_TELL);
                assert_eq!(cc2a_hits(app, 0.4), [want[0]], "{tier:?}");
            });
        }
    }

    #[test]
    fn cc2a_s3_outside_the_visible_tell_no_plate() {
        for (tag, timer, at, down) in [("cc2a3a", 0.24, PREDATOR_HOME, false), ("cc2a3b", CC2A_TELL - 1e-3, PREDATOR_HOME, false), ("cc2a3c", 0.0, PREDATOR_HOME, false), ("cc2a3d", 0.4, [PREDATOR_HOME[0] + REACH + 1.0, PREDATOR_HOME[1]], false), ("cc2a3e", 0.4, PREDATOR_HOME, true)] {
            cc2a(tag, DifficultyTier::Sheltered, Some(0), |app| {
                app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(at[0], 0.9, at[1]);
                if down { app.world_mut().resource_mut::<CombatState>().predator_taken = HEALTH; }
                cc2a_press_at(app, timer);
                let c = app.world().resource::<CombatState>();
                assert_eq!((c.player_taken, c.strikes, c.predator_taken == HEALTH, cc2a_tints(app)), (0, 0, down, vec![crate::player_lineage::Lineage::Human.tint()]), "{tag}");
                if !down && at == PREDATOR_HOME { assert_eq!(cc2a_hits(app, 1.6), [15], "{tag}"); }
            });
        }
    }

    #[test]
    fn cc2a_s4_no_shell_find_no_plate() {
        let rows: Vec<(String, Option<usize>)> = std::iter::once(("none".to_string(), None)).chain((1..shared::temper::NAMED_FINDS.len()).map(|i| (format!("find{i}"), Some(i)))).collect();
        for (tag, eq) in rows {
            cc2a(&format!("cc2a4{tag}"), DifficultyTier::Sheltered, eq, |app| {
                if let Some(i) = eq { assert_ne!(app.world().resource::<FoundFinds>().equipped_find().unwrap().ward, Some(shared::temper::WardKind::Shell), "{i}"); }
                cc2a_press_at(app, CC2A_TELL);
                assert_eq!(cc2a_hits(app, 0.4), [11], "{tag}");
            });
        }
        cc2a("cc2a4owned", DifficultyTier::Sheltered, None, |app| {
            app.world_mut().resource_mut::<FoundFinds>().names = vec![shared::temper::NAMED_FINDS[0].name];
            cc2a_press_at(app, CC2A_TELL);
            assert_eq!(cc2a_hits(app, 0.4), [11], "owned but not equipped");
        });
    }

    #[test]
    fn cc2a_s5_once_per_lunge_then_next_lunge_after_expiry_arms_again() {
        cc2a("cc2a5", DifficultyTier::Sheltered, Some(0), |app| {
            cc2a_press_at(app, CC2A_TELL);
            cc2a_keys(app, &[KeyCode::Digit2]);
            assert_eq!(cc2a_hits(app, 3.4), [11, 11, 15], "the same-lunge press changes nothing");
            let t = app.world().resource::<CombatState>().lunge_timer;
            assert!(t < CC2A_TELL, "{t}");
            tick(app, CC2A_TELL + 0.01 - t);
            cc2a_keys(app, &[KeyCode::Digit2]);
            assert_eq!(cc2a_hits(app, 0.4), [11], "a later lunge arms again");
        });
    }

    #[test]
    fn cc2a_s6_repress_while_up_is_ignored_no_refresh() {
        cc2a("cc2a6", DifficultyTier::Sheltered, Some(0), |app| {
            cc2a_press_at(app, CC2A_TELL);
            assert_eq!(cc2a_hits(app, 1.8), [11]);
            assert!(app.world().resource::<CombatState>().lunge_timer >= CC2A_TELL);
            cc2a_keys(app, &[KeyCode::Digit2]);
            assert_eq!(cc2a_hits(app, 1.9), [11, 15], "Plate still ends 3 s after the first arm");
        });
    }

    #[test]
    fn cc2a_s7_jump_dodge_under_plate_takes_nothing_and_plate_decays() {
        cc2a("cc2a7", DifficultyTier::Sheltered, Some(0), |app| {
            cc2a_press_at(app, CC2A_TELL);
            app.world_mut().resource_mut::<SoftPresence>().grounded = false;
            assert_eq!(cc2a_hits(app, 3.1), Vec::<u32>::new());
            app.world_mut().resource_mut::<SoftPresence>().grounded = true;
            assert_eq!(cc2a_hits(app, 0.6), [15]);
        });
    }

    #[test]
    fn cc2a_s8_defeat_clears_plate_and_tint_reverts_at_three_seconds() {
        cc2a("cc2a8a", DifficultyTier::Sheltered, Some(0), |app| {
            let human = crate::player_lineage::Lineage::Human.tint();
            app.world_mut().resource_mut::<CombatState>().player_taken = HEALTH - 1;
            cc2a_press_at(app, CC2A_TELL);
            assert_eq!(cc2a_tints(app), [CC2A_PLATE_TINT]);
            assert_eq!(cc2a_hits(app, 0.4), Vec::<u32>::new(), "defeat reseats");
            assert_eq!((app.world().resource::<CombatState>().player_taken, cc2a_tints(app)), (0, vec![human]));
            app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(PREDATOR_HOME[0], 0.9, PREDATOR_HOME[1]);
            assert_eq!(cc2a_hits(app, 1.6), [15], "no Plate after the wake");
        });
        cc2a("cc2a8b", DifficultyTier::Sheltered, Some(0), |app| {
            cc2a_press_at(app, CC2A_TELL);
            app.insert_resource(HexTravelState { current: PlaceId::Sanctuary });
            let _ = cc2a_hits(app, 178.0 / 60.0);
            assert_eq!(cc2a_tints(app), [CC2A_PLATE_TINT], "up after 178 ticks");
            let _ = cc2a_hits(app, 3.0 / 60.0);
            assert_eq!(cc2a_tints(app), [crate::player_lineage::Lineage::Human.tint()], "down by 181 ticks");
        });
    }

    #[test]
    fn cc2a_s9_gates_block_arming() {
        for tag in ["settings", "places", "satchel", "title"] {
            cc2a(&format!("cc2a9{tag}"), DifficultyTier::Sheltered, Some(0), |app| {
                match tag { "settings" => app.world_mut().resource_mut::<HouseLabel>().settings_open = true, "places" => app.world_mut().resource_mut::<PlacesPlate>().open = true, "satchel" => { app.insert_resource(HumanInventory { open: true, ..default() }); } _ => { app.insert_resource(LaunchDoor::Title); } }
                cc2a_press_at(app, CC2A_TELL);
                assert_eq!(cc2a_tints(app), [crate::player_lineage::Lineage::Human.tint()], "{tag}");
                if tag == "settings" || tag == "places" { assert!(cc2a_hits(app, 1.6).is_empty(), "{tag} paused"); }
                match tag { "settings" => app.world_mut().resource_mut::<HouseLabel>().settings_open = false, "places" => app.world_mut().resource_mut::<PlacesPlate>().open = false, _ => {} }
                app.insert_resource(LaunchDoor::InYard);
                assert_eq!(cc2a_hits(app, 1.6), [15], "{tag}");
            });
        }
    }

    #[test]
    fn cc2a_s10_lunge_only_droid_shot_unchanged_and_reaches_apart() {
        cc2a("cc2a10", DifficultyTier::Sheltered, Some(0), |app| {
            cc2a_press_at(app, CC2A_TELL);
            let (mut state, mut taken) = (crate::droid::DroidState { shot_timer: crate::droid::DROID_SHOT_SECS - 1e-3, ..default() }, 0u32);
            crate::droid::shot_step(&mut state, &mut taken, 0.01, true, true, true, DifficultyTier::Sheltered);
            assert_eq!(taken, enemy_hit(DifficultyTier::Sheltered, crate::droid::DROID_HIT));
        });
        let gap = Vec2::from(PREDATOR_HOME).distance(Vec2::from(crate::droid::DROID_HOME)) - REACH - crate::droid::DROID_REACH;
        assert!(gap > 5.4 * 3.0, "SPRINT (human_presence.rs:141) for 3 s can't bridge {gap}");
    }

    #[test]
    fn cc2a_s11_slot_zero_untouched_and_key1_wins_the_frame() {
        cc2a("cc2a11", DifficultyTier::Sheltered, Some(0), |app| {
            app.world_mut().resource_mut::<CombatState>().lunge_timer = CC2A_TELL;
            cc2a_keys(app, &[KeyCode::Digit1, KeyCode::Digit2]);
            let c = app.world().resource::<CombatState>();
            assert_eq!((c.strikes, c.predator_taken / c.div(), cc2a_tints(app)), (1, HIT + 1, vec![crate::player_lineage::Lineage::Human.tint()]));
            cc2a_keys(app, &[KeyCode::Digit2]);
            let (c, buf) = (app.world().resource::<CombatState>(), app.world().resource::<StrikeBuffer>());
            assert_eq!((c.strikes, c.predator_taken / c.div(), buf.fire, buf.until), (1, HIT + 1, false, None));
        });
    }

    #[test]
    fn cc2a_s12_plate_tint_both_lanes_on_the_arm_frame() {
        cc2a("cc2a12", DifficultyTier::Sheltered, Some(0), |app| {
            let human = crate::player_lineage::Lineage::Human.tint();
            assert_eq!(cc2a_tints(app), [human]);
            cc2a_press_at(app, CC2A_TELL);
            assert_eq!(cc2a_lanes(app), [CC2A_PLATE_TINT; 2], "both lanes the arm frame");
            let lin = |c: Color| c.to_linear().to_vec3();
            for l in [crate::player_lineage::Lineage::Human, crate::player_lineage::Lineage::Cydruid, crate::player_lineage::Lineage::Quellorian, crate::player_lineage::Lineage::Draek, crate::player_lineage::Lineage::Ambrosian] {
                assert!(lin(CC2A_PLATE_TINT).distance(lin(l.tint())) > 0.2, "{l:?}");
            }
        });
    }

    #[test]
    fn cc2a_s13_s14_no_reused_cue_no_copy_no_cooldown() {
        cc2a("cc2a13", DifficultyTier::Sheltered, Some(0), |app| {
            let epi = app.world().resource::<FirstHarvestEpiphany>().pulse_line.clone();
            app.world_mut().resource_mut::<CombatState>().lunge_timer = CC2A_TELL;
            tick(app, 0.0);
            let audio = app.world_mut().query::<&AudioPlayer>().iter(app.world()).count();
            cc2a_press_at(app, CC2A_TELL);
            let c = app.world().resource::<CombatState>();
            assert_eq!((c.hurt, c.player_taken, app.world().resource::<FirstHarvestEpiphany>().pulse_line.clone()), (0, 0, epi));
            assert_eq!(app.world_mut().query::<&AudioPlayer>().iter(app.world()).count(), audio);
        });
        assert!(!slot_strikes(Some(1)) && slot_tooltip(1).is_some_and(|t| !t.to_lowercase().contains("cooldown"))); // ABILITY-TOOLTIP-SHOW-1 A3
        let prod = include_str!("combat_core.rs").split("\n#[cfg(test)]\nmod tests {").next().unwrap();
        let state = &prod[prod.find("pub struct CombatState {").unwrap()..];
        assert!(!state[..state.find("\n}").unwrap()].to_lowercase().contains("cooldown"));
    }

    // STRIKE-CANON-1 — COMBAT_AND_PVP.md:435/:676 the player strike lands 8; the lunge stays 15 (:486/:678).
    fn sc1_kill(finds: Option<&FoundFinds>) -> (u32, u32) {
        let (mut c, mut s, mut n) = (CombatState::default(), SkillXp::default(), 0);
        while c.predator_taken < HEALTH { assert!(land_hit_paid(&mut c, &mut s, true, DifficultyTier::Sheltered, None, finds).0); n += 1; } (n, s.xp[COMBAT])
    }
    #[test] fn sc1_s1_one_strike_lands_8_on_every_tier() { assert_eq!(crate::difficulty::TIERS.map(|t| { let mut c = CombatState::default(); assert!(land_hit_on(&mut c, &mut SkillXp::default(), true, t).0); c.predator_taken }), [8; 4]); }
    #[test] fn sc1_s2_24_strikes_leave_192_the_25th_downs_and_the_kill_pays_250() {
        let (mut c, mut s) = (CombatState::default(), SkillXp::default());
        assert!((0..24).all(|_| land_hit(&mut c, &mut s, true)) && c.predator_taken == 192 && land_hit(&mut c, &mut s, true) && c.predator_taken == HEALTH && sc1_kill(None) == (25, 250));
    }
    #[test] fn sc1_s3_kept_proven_storied_land_9_10_11_and_kill_in_23_20_19() {
        let all = FoundFinds { names: shared::temper::NAMED_FINDS.iter().map(|f| f.name).collect(), ..Default::default() };
        for (i, want) in [(0, (9, 23)), (2, (10, 20)), (4, (11, 19))] {
            let (geared, mut c) = (FoundFinds { equipped: Some(all.names[i]), ..all.clone() }, CombatState::default()); land_hit_paid(&mut c, &mut SkillXp::default(), true, DifficultyTier::Sheltered, None, Some(&geared));
            assert_eq!((c.predator_taken, sc1_kill(Some(&geared)).0), want, "{}", all.names[i]);
        }
    }
    #[test] fn sc1_s4_lunge_stays_15_and_the_hurt_lines_hold() {
        assert_eq!(crate::difficulty::TIERS.map(|t| { let mut c = CombatState::default(); predator_tick(&mut c, LUNGE_SECS, true, true, t); c.player_taken }), [15, 15, 15, 17]); assert!(hurt_line(15) == "You 185 / 200" && hurt_line(enemy_hit(DifficultyTier::Unbroken, 15)) == "You 183 / 200");
    }
    #[test] fn sc1_s5_the_droid_takes_8_and_its_shot_still_lands_25() {
        use crate::droid::{shot_step, strike_step, DroidState, DROID_SHOT_SECS};
        let (mut d, mut last, mut p) = (DroidState::default(), 0, 0);
        shot_step(&mut DroidState::default(), &mut p, DROID_SHOT_SECS, true, true, true, DifficultyTier::Sheltered);
        assert!(strike_step(&mut d, &mut last, 1, true, true).is_some() && (d.taken, p) == (8, 25));
    }
    #[test] fn sc1_s6_slot_tooltip_reads_8_and_reach() {
        let text = slot_tooltip(0).unwrap(); assert!(text == SH_STRIKE && ["class", "soon", "coming", "unlock", "cooldown"].iter().all(|b| !text.to_lowercase().contains(b)), "{text}");
    }
    #[test] fn sc1_s7_ten_xp_a_landed_hit_and_the_hits_past_the_cap_pay_nothing() {
        let cap = crate::skill_xp::COMBAT_PAYING_HITS_PER_DAY as usize;
        let (mut c, mut s, mut paid) = (CombatState::default(), SkillXp::default(), vec![]); for _ in 0..cap + 5 { if c.predator_taken >= HEALTH { c.predator_taken = 0 } let xp = s.xp[COMBAT]; assert!(land_hit(&mut c, &mut s, true)); paid.push(s.xp[COMBAT] - xp); }
        assert_eq!((XP_PER_LANDED_HIT, s.xp[COMBAT], &paid[..cap], &paid[cap..]), (10, 10 * cap as u32, &vec![10; cap][..], &[0; 5][..]));
    }
    #[test] fn sc1_s8_a_25_strike_first_kill_finds_the_tend_hook() {
        let find = |n| { let mut f = FoundFinds::default(); assert!(f.first_find(n, PlaceId::Sanctuary as u32)); f.names[0] };
        assert_eq!((find(sc1_kill(None).0), find(14)), ("Yard-Worn Tend Hook", "Steady Climate Pick"));
    }
    #[test] fn sc1_s9_an_8_rise_flashes_and_reads_8_in_combat_text() {
        let ((mut app, _), mut q) = (flash_app(), crate::combat_text::CombatTextQueue::default());
        app.world_mut().resource_mut::<CombatState>().predator_taken = 8; crate::combat_text::hook_player_strike(&mut q, PlaceId::Heartwood, 0, 8, true, Vec3::ZERO);
        assert!(step(&mut app, 0.0) == (HIT_KICK, 1) && q.events.len() == 1 && (q.events[0].amount, q.events[0].kind) == (8, crate::combat_text::CombatTextKind::Dealt));
    }
    #[test] fn sc1_plate_pin_plated_lunge_11_and_12_on_unbroken() {
        let plated = |t| { let mut c = CombatState::default(); predator_tick_plated(&mut c, LUNGE_SECS, true, true, t, true); c.player_taken };
        assert_eq!((plate_hit(15), crate::difficulty::TIERS.map(plated)), (11, [11, 11, 11, 12]));
    }

    // STRIKE-FACING-1 — CUT 7059108080 + AMEND 7059114075: a strike lands only inside ±60° of the body's +Z; reach, Plate and the lunge stay distance-only.
    fn sf1_yaw(app: &mut App, deg: f32) { for mut t in app.world_mut().query_filtered::<&mut Transform, With<crate::human_presence::HumanPresence>>().iter_mut(app.world_mut()) { t.rotation = Quat::from_rotation_y(deg.to_radians()); } }
    /// The yard 2 m on −Z of the predator home (the home is dead ahead at yaw 0), with one body at `deg`.
    fn sf1<R>(tag: &str, at: [f32; 2], deg: f32, body: impl FnOnce(&mut App) -> R) -> R {
        yard(tag, HudPresetId::Classic, PlaceId::Heartwood, DifficultyTier::Sheltered, [PREDATOR_HOME[0] + at[0], PREDATOR_HOME[1] + at[1]], |app| { app.world_mut().spawn((crate::human_presence::HumanPresence, Transform::default())); sf1_yaw(app, deg); body(app) })
    }
    fn sf1_hit(app: &mut App, keys: &[KeyCode]) -> (u32, u32) { cc2a_keys(app, keys); let c = app.world().resource::<CombatState>(); (c.strikes, c.predator_taken / c.div()) } // COMBAT-PACE-1: shown points
    fn sf1_at(deg: f32) -> u32 { sf1(&format!("sf1d{deg}"), [0.0, -2.0], deg, |app| sf1_hit(app, &[KeyCode::Digit1]).1) }
    #[test] fn sf1_f1_facing_away_in_reach_is_a_counted_miss() {
        sf1("sf1f1", [0.0, -2.0], 180.0, |app| { assert_eq!(sf1_hit(app, &[KeyCode::Digit1]), (1, HIT)); assert_eq!(app.world().resource::<FirstHarvestEpiphany>().pulse_line, format!("{PREDATOR_NAME} {} / {} · +{XP_PER_LANDED_HIT} combat XP", HEALTH / PREDATOR_LIGHT_DIV - HIT, HEALTH / PREDATOR_LIGHT_DIV)); });
    }
    // COMBAT-PACE-1 — Sheltered and Steady Prowler toughness 100 (13 plain hits); Sworn and Unbroken keep 200 (25 hits).
    fn cp1_hits_to_down(div: u32, bonus: u32) -> u32 {
        let (mut c, mut s, mut n) = (CombatState { pool_div: div, ..Default::default() }, SkillXp::default(), 0);
        while c.predator_taken < HEALTH { n += 1; if bonus == 0 { assert!(land_hit(&mut c, &mut s, true)); } else { c.predator_taken = (c.predator_taken + (HIT + bonus) * c.div()).min(HEALTH); } }
        n
    }
    fn cp1_live(tier: DifficultyTier, taken: u32) -> World {
        let (mut w, mut lmb, [x, z]) = (World::new(), ButtonInput::<MouseButton>::default(), fight_home(PlaceId::Heartwood));
        lmb.press(FIRE);
        w.insert_resource(Time::<()>::default()); w.insert_resource(lmb); w.insert_resource(LaunchDoor::InYard);
        w.insert_resource(HexTravelState { current: PlaceId::Heartwood }); w.insert_resource(SoftPresence { position: Vec3::new(x, STAND_HEIGHT, z), ..default() });
        w.insert_resource(CombatState { predator_taken: taken, ..default() }); w.insert_resource(SkillXp::default()); w.insert_resource(FirstHarvestEpiphany::default());
        w.insert_resource(AreaDifficulty { default: tier, ..default() }); w.insert_resource(FoundFinds::default()); w.spawn((Window { focused: true, ..default() }, PrimaryWindow));
        w.run_system_once(combat_fire).unwrap(); w
    }
    #[test] fn cp1_c1_the_pool_divides_on_sheltered_and_steady_only() {
        assert_eq!(TIERS_CP1.map(pool_div_for), [PREDATOR_LIGHT_DIV, PREDATOR_LIGHT_DIV, 1, 1]);
        assert_eq!((PREDATOR_LIGHT_DIV, HEALTH / PREDATOR_LIGHT_DIV, CombatState::default().div()), (2, 100, 1));
    }
    const TIERS_CP1: [DifficultyTier; 4] = [DifficultyTier::Sheltered, DifficultyTier::Steady, DifficultyTier::Sworn, DifficultyTier::Unbroken];
    #[test] fn cp1_c2_a_live_sheltered_strike_takes_eight_of_a_hundred_and_the_line_says_so() {
        let w = cp1_live(DifficultyTier::Sheltered, 0);
        let c = w.resource::<CombatState>();
        assert_eq!((c.predator_taken, c.shown_pool()), (2 * HIT, (92, 100)));
        assert_eq!(w.resource::<FirstHarvestEpiphany>().pulse_line, format!("{PREDATOR_NAME} 92 / 100 · +{XP_PER_LANDED_HIT} combat XP"));
        let w = cp1_live(DifficultyTier::Steady, 0);
        assert_eq!(w.resource::<FirstHarvestEpiphany>().pulse_line, format!("{PREDATOR_NAME} 92 / 100 · +12 combat XP"), "Steady pays its x1.15 as before");
    }
    #[test] fn cp1_c3_a_live_sworn_strike_still_takes_eight_of_two_hundred_and_hides_the_number() {
        for t in [DifficultyTier::Sworn, DifficultyTier::Unbroken] {
            let w = cp1_live(t, 0);
            let c = w.resource::<CombatState>();
            assert_eq!((c.predator_taken, c.shown_pool()), (HIT, (192, 200)), "{t:?}");
            assert!(!w.resource::<FirstHarvestEpiphany>().pulse_line.contains('/'), "{t:?}: cues hidden as before");
        }
    }
    #[test] fn cp1_c4_thirteen_plain_hits_down_a_light_prowler_and_twenty_five_a_full_one() {
        assert_eq!((cp1_hits_to_down(PREDATOR_LIGHT_DIV, 0), cp1_hits_to_down(1, 0)), (13, 25));
        // gear +1, +2, +3 shorten it to 12, 10 and 10 hits: a light Prowler never takes fewer than ten.
        assert_eq!([1, 2, 3].map(|b| cp1_hits_to_down(PREDATOR_LIGHT_DIV, b)), [12, 10, 10]);
        let w = cp1_live(DifficultyTier::Sheltered, 2 * HIT * 12);
        assert_eq!(w.resource::<CombatState>().predator_taken, HEALTH, "the 13th live hit downs it");
        assert_eq!(w.resource::<FirstHarvestEpiphany>().pulse_line, format!("{PREDATOR_NAME} is down · +12 kill XP")); // KILL-XP-1
        assert_eq!(w.resource::<SkillXp>().xp[COMBAT], XP_PER_LANDED_HIT + 12, "the kill pays the hit and the 12 kill bonus (KILL-XP-1)");
        let w = cp1_live(DifficultyTier::Sheltered, 2 * HIT * 11);
        assert_eq!(w.resource::<CombatState>().shown_pool(), (4, 100), "after 12 live hits");
    }
    #[test] fn cp1_c5_the_daily_cap_is_still_hits_and_a_kill_pays_no_extra() {
        let cap = crate::skill_xp::COMBAT_PAYING_HITS_PER_DAY;
        assert!(cap > 2 * 13 && cap <= 3 * 13, "the cap falls inside the third light kill: {cap}");
        let (mut c, mut s) = (CombatState { pool_div: PREDATOR_LIGHT_DIV, ..Default::default() }, SkillXp::default());
        let mut paid = 0;
        for _ in 0..3 {
            c.predator_taken = 0;
            while c.predator_taken < HEALTH { let x = s.xp[COMBAT]; assert!(land_hit(&mut c, &mut s, true)); paid += s.xp[COMBAT] - x; }
        }
        assert_eq!((s.combat_day_hits, paid), (cap, XP_PER_LANDED_HIT * cap));
    }
    #[test] fn cp1_c6_the_live_path_scales_the_damage_number_back_to_what_the_player_sees() {
        let prod = include_str!("combat_core.rs").split("
#[cfg(test)]
mod tests {").next().unwrap();
        assert!(prod.contains("pred_before / combat.div(), combat.predator_taken / combat.div()"), "floating damage reads the shown pool");
        assert!(prod.contains("combat.pool_div = pool_div_for(tier);") && !prod.contains("pool_div = 1"));
        let w = cp1_live(DifficultyTier::Sheltered, 0);
        assert_eq!(w.resource::<CombatState>().predator_taken / w.resource::<CombatState>().div(), HIT, "the shown hit is still the 8 the docs name");
    }
    #[test] fn sf1_f2_facing_the_predator_lands_8() { assert_eq!(sf1_at(0.0), 8); }
    #[test] fn sf1_f3_59_lands_61_and_180_miss() { assert_eq!([59.0, 61.0, 180.0, -59.0, -61.0].map(sf1_at), [8, 8, 8, 8, 8]); }
    #[test] fn sf1_f4_within_a_tenth_of_a_metre_or_no_body_counts_as_in_front() {
        assert_eq!(sf1("sf1f4a", [0.0, -0.05], 180.0, |app| sf1_hit(app, &[KeyCode::Digit1])), (1, 8));
        assert_eq!(yard("sf1f4b", HudPresetId::Classic, PlaceId::Heartwood, DifficultyTier::Sheltered, [PREDATOR_HOME[0], PREDATOR_HOME[1] - 2.0], |app| sf1_hit(app, &[KeyCode::Digit1])), (1, 8));
    }
    #[test] fn sf1_f5_modern_and_classic_read_the_same_body() {
        let run = |p: crate::human_presence::ControlPreset| [0.0, 180.0].map(|d| sf1("sf1f5", [0.0, -2.0], d, |app| { app.insert_resource(p); sf1_hit(app, &[KeyCode::Digit1]).1 }));
        assert_eq!(run(crate::human_presence::ControlPreset::Modern), run(crate::human_presence::ControlPreset::Classic));
        let prod = include_str!("combat_core.rs").split("\n#[cfg(test)]\nmod tests {").next().unwrap();
        assert!(["ControlPreset", "FollowOrbit", "BodyFacing", "Camera3d"].iter().all(|w| !prod.contains(w)));
    }
    #[test] fn sf1_f6_key1_lmb_and_rt2_agree() {
        let press = |deg: f32, how: usize| sf1(&format!("sf1f6{how}"), [0.0, -2.0], deg, |app| {
            app.init_resource::<ButtonInput<MouseButton>>(); app.world_mut().spawn(Gamepad::default());
            if how == 1 { app.world_mut().resource_mut::<ButtonInput<MouseButton>>().press(FIRE); }
            if how == 2 { app.world_mut().query::<&mut Gamepad>().single_mut(app.world_mut()).unwrap().digital_mut().press(FIRE_PAD); }
            sf1_hit(app, if how == 0 { &[KeyCode::Digit1] } else { &[] })
        });
        for deg in [0.0, 180.0] { let r = [0, 1, 2].map(|h| press(deg, h)); assert!(r[0] == r[1] && r[1] == r[2] && r[0].0 == 1, "{deg}: {r:?}"); }
        assert_eq!(press(0.0, 2), (1, 8));
    }
    #[test] fn sf1_f7_a_same_frame_sync_body_turn_is_read_by_the_strike() {
        sf1("sf1f7", [0.0, 2.0], 0.0, |app| {
            app.set_error_handler(bevy::ecs::error::ignore);
            app.world_mut().resource_mut::<crate::local_settings::LocalSettingsState>().inner.control_preset = "classic".into();
            app.add_plugins(crate::human_presence::HumanPresencePlugin);
            app.world_mut().resource_mut::<SoftPresence>().velocity = Vec3::new(0.0, 0.0, -0.5);
            assert_eq!(sf1_hit(app, &[KeyCode::Digit1]), (1, HIT), "Classic BodyFacing yaw π turns the body to the home on the press frame");
        });
    }
    #[test] fn sf1_f8_droid_still_takes_8_and_the_predator_nothing() {
        sf1("sf1f8", [crate::droid::DROID_HOME[0] - PREDATOR_HOME[0], crate::droid::DROID_HOME[1] - PREDATOR_HOME[1]], 180.0, |app| {
            app.add_plugins(crate::droid::DroidPlugin);
            assert_eq!(sf1_hit(app, &[KeyCode::Digit1]), (1, 0));
            assert_eq!(app.world().resource::<crate::droid::DroidState>().taken, 8);
        });
    }
    #[test] fn sf1_f10_one_facing_helper_kept_out_of_in_reach_and_plate() {
        let prod = include_str!("combat_core.rs").split("\n#[cfg(test)]\nmod tests {").next().unwrap();
        let (reach, fire) = (&prod[prod.find("pub fn in_reach(").unwrap()..], &prod[prod.find("pub fn combat_fire(").unwrap()..]); let reach = &reach[..reach.find("\n}").unwrap()];
        assert!(prod.matches("fn facing_ok(").count() <= 1 && !reach.contains("facing") && !fire[..fire.find("plate_arm(&mut combat, reach").unwrap()].contains("facing_ok("));
    }
    /// 1/60 s steps; the predator damage after each.
    fn sf1_steps(app: &mut App, n: usize) -> u32 { (0..n).for_each(|_| tick(app, 1.0 / 60.0)); app.world().resource::<CombatState>().predator_taken / app.world().resource::<CombatState>().div() }
    #[test] fn sf1_f11_buffered_press_lands_once_on_a_turn_inside_the_window_and_never_after() {
        sf1("sf1f11a", [0.0, -2.0], 180.0, |app| { app.init_resource::<StrikeBuffer>(); cc2a_keys(app, &[KeyCode::Digit1]); sf1_steps(app, 3); sf1_yaw(app, 0.0); assert_eq!(sf1_steps(app, 3), 8, "turned at 0.05 s"); assert_eq!(sf1_steps(app, 30), 8, "one hit"); });
        sf1("sf1f11b", [0.0, -2.0], 180.0, |app| { app.init_resource::<StrikeBuffer>(); cc2a_keys(app, &[KeyCode::Digit1]); let late = sf1_steps(app, 12); sf1_yaw(app, 0.0); assert_eq!(sf1_steps(app, 30), late, "turned at 0.2 s"); });
    }
    /// DROID-STRIKE-BUFFER-1 — a press at `DROID_REACH + 0.2`, then a step inside 0.12 s, lands once on the sentry. Later than that, or on a down sentry, it does not. Predator damage and XP stay at default.
    #[test]
    fn droid_strike_buffer_1_press_just_out_of_reach_lands_once_inside_the_window_and_never_after() {
        use crate::droid::{droid_in_reach, DroidPlugin, DroidState, DROID_HOME, DROID_REACH};
        let out = [DROID_HOME[0], DROID_HOME[1] - (DROID_REACH + 0.2)];
        let xp_default = |app: &App| format!("{:?}", app.world().resource::<SkillXp>()) == format!("{:?}", SkillXp::default());
        let prep = |app: &mut App, down: bool| {
            cf1_thread(app);
            app.add_plugins(DroidPlugin);
            cf1_thread(app);
            tick(app, 0.0);
            cf1_arm(app);
            app.init_resource::<StrikeBuffer>();
            if down { app.world_mut().resource_mut::<DroidState>().taken = HEALTH; }
            let (place, at, droid) = (app.world().resource::<HexTravelState>().current, app.world().resource::<SoftPresence>().position, app.world().resource::<DroidState>().clone());
            assert!(!droid_in_reach(place, &droid, at.x, at.z), "the press is outside the sentry");
            cc2a_keys(app, &[KeyCode::Digit1]);
        };
        let step_in = |app: &mut App| { app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(DROID_HOME[0], 0.9, DROID_HOME[1]); };
        yard("dsb1in", HudPresetId::Classic, PlaceId::Heartwood, DifficultyTier::Sheltered, out, |app| {
            prep(app, false);
            assert_eq!(app.world().resource::<DroidState>().taken, 0, "the press itself is out of reach");
            (0..3).for_each(|_| tick(app, 1.0 / 60.0));
            step_in(app);
            (0..3).for_each(|_| tick(app, 1.0 / 60.0));
            assert_eq!(app.world().resource::<DroidState>().taken, HIT, "stepped in at 0.05 s");
            (0..30).for_each(|_| tick(app, 1.0 / 60.0));
            assert_eq!((app.world().resource::<DroidState>().taken, app.world().resource::<CombatState>().predator_taken), (HIT, 0), "landed once");
            assert!(xp_default(app), "SkillXp stays default");
        });
        yard("dsb1late", HudPresetId::Classic, PlaceId::Heartwood, DifficultyTier::Sheltered, out, |app| {
            prep(app, false);
            (0..12).for_each(|_| tick(app, 1.0 / 60.0));
            step_in(app);
            (0..30).for_each(|_| tick(app, 1.0 / 60.0));
            assert_eq!((app.world().resource::<DroidState>().taken, app.world().resource::<CombatState>().predator_taken), (0, 0), "stepped in at 0.2 s");
            assert!(xp_default(app), "SkillXp stays default");
        });
        yard("dsb1down", HudPresetId::Classic, PlaceId::Heartwood, DifficultyTier::Sheltered, out, |app| {
            prep(app, true);
            let strikes = app.world().resource::<CombatState>().strikes;
            (0..3).for_each(|_| tick(app, 1.0 / 60.0));
            step_in(app);
            (0..30).for_each(|_| tick(app, 1.0 / 60.0));
            let combat = app.world().resource::<CombatState>();
            assert_eq!((app.world().resource::<DroidState>().taken, combat.predator_taken, combat.strikes), (HEALTH, 0, strikes), "a down droid takes nothing");
            assert!(xp_default(app), "SkillXp stays default");
        });
    }
    #[test] fn sf1_f12_plate_arms_the_same_facing_away() {
        sf1("sf1f12", [0.0, -2.0], 180.0, |app| {
            let mut f = app.world_mut().resource_mut::<FoundFinds>(); f.names = shared::temper::NAMED_FINDS.iter().map(|n| n.name).collect(); assert!(f.cycle_equipped()); drop(f);
            cc2a_press_at(app, CC2A_TELL);
            let c = app.world().resource::<CombatState>(); assert!(c.plate_armed && c.plate_secs > 0.0, "{c:?}");
        });
    }

    // ABILITY-TOOLTIP-SHOW-1 R1–R10 — CUT 7066278335 / ruling 7063122896: the AbilityTip slab shows slot 1's canon Plate text only
    // with the Shell ward equipped and the fight in reach; HudLayoutPlugin owns the final Visibility (R5, R2, §6.3).
    use crate::hud_anchor_registry::{ID_ABILITY_TIP, ID_CARE_STRIP};
    const ATS_PLATE: &str = "Plate, 3 s, incoming damage reduced by 30%.";
    const ATS_WALL: &str = "Wall, 4 m, 4 s, blocks shots.";
    /// Each AbilityTip slab: (final Visibility, its child texts).
    fn ats_tips(app: &mut App) -> Vec<(Visibility, Vec<String>)> {
        let w = app.world_mut();
        let roots: Vec<_> = w.query::<(Entity, &HudSlab, &Visibility)>().iter(w).filter(|(_, s, _)| s.0 == ID_ABILITY_TIP).map(|(e, _, v)| (e, *v)).collect();
        let texts: Vec<(Entity, Entity, String)> = w.query::<(Entity, &Text, &ChildOf)>().iter(w).map(|(te, t, c)| (te, c.parent(), t.as_str().to_string())).collect();
        let spans: Vec<(Entity, String)> = w.query::<(&TextSpan, &ChildOf)>().iter(w).map(|(s, c)| (c.parent(), s.0.clone())).collect();
        // CLASS-KIT-1: a tip line is its root text plus its spans, in spawn order.
        roots.into_iter().map(|(e, v)| (v, texts.iter().filter(|(_, p, _)| *p == e).map(|(te, _, t)| t.clone() + &spans.iter().filter(|(p, _)| p == te).map(|(_, s)| s.as_str()).collect::<String>()).collect())).collect()
    }
    fn ats_all(app: &mut App, want: Visibility) -> bool { ats_tips(app).iter().all(|t| t.0 == want) }
    fn ats_yielded(app: &App) -> bool { app.world().resource::<HudYielded>().0.contains(&ID_ABILITY_TIP) }
    /// The cc2a yard at the Heartwood home (in reach), Shell equipped or not, Guidance dismissed so only the case under test yields.
    fn ats<R>(tag: &str, shell: bool, body: impl FnOnce(&mut App) -> R) -> R {
        cc2a(tag, DifficultyTier::Sheltered, shell.then_some(0), |app| { app.world_mut().resource_mut::<FirstSessionGuidance>().dismiss(); tick(app, 0.0); tick(app, 0.0); body(app) })
    }

    #[test]
    fn ats1_r1_one_ability_tip_slab_spawns() {
        yard("ats1r1", HudPresetId::Classic, PlaceId::Heartwood, DifficultyTier::Sheltered, PREDATOR_HOME, |app| assert_eq!(ats_tips(app).len(), 1));
    }
    #[test]
    fn ats1_r2_shell_in_reach_classic_final_visible() {
        ats("ats1r2", true, |app| { assert_eq!(ats_tips(app).iter().map(|t| t.0).collect::<Vec<_>>(), [Visibility::Visible]); assert!(!ats_yielded(app)); });
    }
    #[test]
    fn ats1_r3_child_text_is_the_canon_plate_line() {
        ats("ats1r3", true, |app| assert_eq!(ats_tips(app), [(Visibility::Visible, vec![sh_want()])]));
    }
    #[test]
    fn ats1_r4_yields_to_care_strip_and_guidance() {
        ats("ats1r4a", true, |app| {
            app.world_mut().spawn((HudSlab(ID_CARE_STRIP), Visibility::Visible, Node::default()));
            tick(app, 0.0);
            assert!(ats_all(app, Visibility::Hidden) && ats_yielded(app) == !ats_tips(app).is_empty(), "CareStrip shown");
        });
        cc2a("ats1r4b", DifficultyTier::Sheltered, Some(0), |app| {
            tick(app, 0.0);
            assert!(app.world().resource::<FirstSessionGuidance>().active && !app.world().resource::<FirstSessionGuidance>().dismissed);
            assert!(ats_all(app, Visibility::Visible) && !ats_yielded(app) && !ats_tips(app).is_empty(), "Guidance shown: the tip outranks it (H2-b)");
        });
    }
    #[test]
    fn ats1_r5_places_plate_hides_then_restores() {
        ats("ats1r5", true, |app| {
            app.world_mut().resource_mut::<PlacesPlate>().open = true;
            tick(app, 0.0);
            assert!(ats_all(app, Visibility::Hidden), "R5 modal");
            app.world_mut().resource_mut::<PlacesPlate>().open = false;
            tick(app, 0.0);
            assert!(ats_all(app, Visibility::Visible), "restored the next frame");
        });
    }
    #[test]
    fn ats1_r6_minimal_and_management_show_it() {
        for (tag, preset) in [("ats1r6m", HudPresetId::Minimal), ("ats1r6g", HudPresetId::Management)] {
            ats(tag, true, |app| { app.insert_resource(ActiveHudPreset { id: Some(preset) }); tick(app, 0.0); tick(app, 0.0); assert!(ats_all(app, Visibility::Visible) && !ats_yielded(app), "{tag}"); });
        }
    }
    #[test]
    fn ats1_r7_no_preset_keeps_the_writer_value() {
        ats("ats1r7", true, |app| {
            app.insert_resource(ActiveHudPreset { id: None });
            tick(app, 0.0);
            assert!(ats_all(app, Visibility::Visible) && app.world().resource::<HudYielded>().0.is_empty());
            app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(PREDATOR_HOME[0] + 2.0 * REACH, 0.9, PREDATOR_HOME[1]);
            tick(app, 0.0);
            assert!(ats_all(app, Visibility::Hidden), "out of reach, no preset");
        });
    }
    #[test]
    fn ats1_r8_slot_one_text_is_the_canon_plate_line() {
        assert_eq!(slot_tooltip(1), Some(ATS_PLATE.to_string()));
        assert!(docs_combat_456().contains(&format!("| **Bulwark** | {ATS_PLATE} ")));
    }
    #[test]
    fn bulwark_wall_tip_1_slot_two_is_the_canon_wall_line_and_reseat_drops_the_wall() {
        assert_eq!(slot_tooltip(2), Some(ATS_WALL.to_string()));
        assert!(docs_combat_456().contains(&format!("| **Bulwark** | {ATS_PLATE} {ATS_WALL} ")));
        let (mut c, mut p) = (CombatState { wall_secs: WALL_SECS, wall_armed: true, ..Default::default() }, SoftPresence::default());
        reseat_at(PlaceId::Heartwood, &mut c, &mut p);
        assert_eq!((c.wall_secs, c.wall_armed, c.plate_secs, c.plate_armed), (0.0, false, 0.0, false));
    }
    #[test]
    fn class_kit_1_the_class_decides_the_kit_and_no_find_grants_one() {
        use shared::{persona::{ClassChoice, ClassKit}, temper::NAMED_FINDS};
        let all = FoundFinds { names: NAMED_FINDS.iter().map(|f| f.name).collect(), ..Default::default() };
        assert!(NAMED_FINDS.iter().any(|f| shell_equipped(Some(&FoundFinds { equipped: Some(f.name), ..all.clone() }))), "a Shell find still exists");
        for c in [ClassChoice::Unset, ClassChoice::Legionnaire, ClassChoice::Arcblade, ClassChoice::Vaultlance, ClassChoice::Resonator, ClassChoice::Harrier, ClassChoice::Hearthkeeper] {
            assert_eq!(equipped_kit(c), crate::class_kits::live_kit(c), "{c:?}");
        }
        assert_eq!((equipped_kit(ClassChoice::Legionnaire), equipped_kit(ClassChoice::Vaultlance), equipped_kit(ClassChoice::Unset)), (Some(ClassKit::Bulwark), Some(ClassKit::Striker), None));
    }
    #[test]
    fn bulwark_wall_1_raise_only_in_tell_once_and_blocks_within_half_width() {
        let mut c = CombatState::default();
        assert!(!wall_raise(&mut c, [0.0, 0.0]) && c.wall_secs == 0.0, "no tell, no Wall");
        c.droid_tell = true;
        assert!(wall_raise(&mut c, [1.0, 2.0]) && c.wall_secs == WALL_SECS && c.wall_armed && c.wall_at == [1.0, 2.0]);
        assert!(!wall_raise(&mut c, [5.0, 5.0]) && c.wall_at == [1.0, 2.0], "never while one stands");
        assert!(wall_blocks(&c, Some(Vec3::new(1.0 + WALL_M / 2.0, 0.9, 2.0))) && !wall_blocks(&c, Some(Vec3::new(1.0 + WALL_M / 2.0 + 0.01, 0.9, 2.0))) && !wall_blocks(&c, None));
        c.wall_secs = 0.0;
        assert!(!wall_blocks(&c, Some(Vec3::new(1.0, 0.9, 2.0))) && !wall_raise(&mut c, [1.0, 2.0]), "once per shot");
        assert!(docs_combat_456().contains("Wall, 4 m, 4 s, blocks shots") && WALL_SECS == 4.0 && WALL_M == 4.0);
    }
    fn docs_combat_456() -> String { include_str!("../../docs/design/COMBAT_AND_PVP.md").lines().nth(455).unwrap_or_default().to_string() }
    #[test]
    fn ats1_r9_budget_44_banned_words_and_plate_values() {
        for t in slot_tooltip(0).iter().chain(slot_tooltip(1).iter()).chain(slot_tooltip(2).iter()).chain([ATS_PLATE.to_string(), ATS_WALL.to_string()].iter()) {
            assert!(t.chars().count() <= 44, "{t}");
            assert!(t.to_lowercase().split(|c: char| !c.is_alphanumeric()).all(|w| !["class", "soon", "coming", "unlock", "cooldown"].contains(&w)), "{t}"); // AMEND 7066441253: whole words; "incoming" is the canon word (COMBAT_AND_PVP.md:456)
        }
        assert!(slot_tooltip(2).as_deref() == Some(ATS_WALL) && slot_tooltip(3).is_none() && PLATE_SECS == 3.0 && plate_hit(100) == 70);
    }
    #[test]
    fn ats1_r10_no_shell_or_out_of_reach_stays_hidden() {
        ats("ats1r10a", false, |app| { tick(app, 0.0); assert!(ats_all(app, Visibility::Visible) && !ats_yielded(app), "fresh save, in reach"); });
        ats("ats1r10b", true, |app| {
            app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(PREDATOR_HOME[0] + 2.0 * REACH, 0.9, PREDATOR_HOME[1]);
            tick(app, 0.0);
            assert!(ats_all(app, Visibility::Hidden) && !ats_yielded(app), "Shell, out of reach");
            app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(PREDATOR_HOME[0], 0.9, PREDATOR_HOME[1]);
            app.world_mut().resource_mut::<CombatState>().predator_taken = HEALTH;
            tick(app, 0.0);
            assert!(ats_all(app, Visibility::Hidden), "Shell, predator down");
        });
    }

    // STRIKE-HINT-1 SH1-F1..F9 — CUT 7156717529: one tip Text, strike line first, Plate second (T-A); AbilityTip ranks above Guidance (H2-b).
    const SH_STRIKE: &str = "Strike: click, trigger or 1";
    const SH_TIP_SHOW: &str = r#"fn ability_tip_show(combat: Res<CombatState>, (travel, presence, droid): (Option<Res<HexTravelState>>, Option<Res<SoftPresence>>, Option<Res<crate::droid::DroidState>>), mut slabs: Query<(&crate::hud_anchor_registry::HudSlab, &mut Visibility)>) {
    let show = travel.zip(presence).is_some_and(|(t, p)| in_reach(t.current, &combat, p.position.x, p.position.z) || droid.as_deref().is_some_and(|d| crate::droid::droid_alive(d) && crate::droid::droid_in_reach(t.current, d, p.position.x, p.position.z)));
    for (_, mut vis) in slabs.iter_mut().filter(|(s, _)| s.0 == crate::hud_anchor_registry::ID_ABILITY_TIP) { vis.set_if_neq(if show { Visibility::Visible } else { Visibility::Hidden }); }
}"#;
    fn sh_want() -> String { format!("{SH_STRIKE}\n2 Plate · 3 Wall") }
    fn sh_shown(app: &mut App) -> bool { ats_tips(app) == [(Visibility::Visible, vec![sh_want()])] && !ats_yielded(app) }
    fn sh_at(app: &mut App, place: PlaceId, at: [f32; 2]) { app.world_mut().resource_mut::<HexTravelState>().current = place; app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(at[0], 0.9, at[1]); tick(app, 0.0); }
    fn sh_hidden(app: &mut App) -> bool { ats_all(app, Visibility::Hidden) && !ats_tips(app).is_empty() }
    #[test]
    fn sh1_f1_fresh_save_in_reach_classic_shows_the_strike_line() { ats("sh1f1", false, |app| assert!(sh_shown(app), "{:?}", ats_tips(app))); }
    #[test]
    fn sh1_f2_sanctuary_practice_fight_shows_it() {
        yard("sh1f2", HudPresetId::Classic, PlaceId::Sanctuary, DifficultyTier::Sheltered, STAVEHOLD_FIGHT_HOME, |app| { app.world_mut().resource_mut::<FirstSessionGuidance>().dismiss(); tick(app, 0.0); tick(app, 0.0); assert!(sh_shown(app), "{:?}", ats_tips(app)); });
    }
    #[test]
    fn sh1_f3_out_of_reach_down_or_off_fight_hidden() {
        ats("sh1f3", false, |app| {
            sh_at(app, PlaceId::Heartwood, [PREDATOR_HOME[0] + 2.0 * REACH, PREDATOR_HOME[1]]); assert!(sh_hidden(app) && !ats_yielded(app), "out of reach");
            sh_at(app, PlaceId::Heartwood, PREDATOR_HOME); assert!(sh_shown(app), "back in reach");
            app.world_mut().resource_mut::<CombatState>().predator_taken = HEALTH; tick(app, 0.0); assert!(sh_hidden(app) && !ats_yielded(app), "predator down");
            app.world_mut().resource_mut::<CombatState>().predator_taken = 0; sh_at(app, PlaceId::Depths, PREDATOR_HOME); assert!(sh_hidden(app) && !ats_yielded(app), "Depths");
        });
    }
    #[test]
    fn sh1_f4_every_preset_and_the_clean_yard() {
        assert!(!crate::hud_presets::LIVED_HUD_CLEAN_SUPPRESSED.contains(&ID_ABILITY_TIP));
        for (tag, id) in [("sh1f4c", Some(HudPresetId::Classic)), ("sh1f4m", Some(HudPresetId::Minimal)), ("sh1f4g", Some(HudPresetId::Management)), ("sh1f4n", None)] {
            ats(tag, false, |app| { app.insert_resource(ActiveHudPreset { id }); tick(app, 0.0); tick(app, 0.0); assert!(sh_shown(app), "{tag}"); });
        }
    }
    #[test]
    fn sh1_f5_r2_yields_to_care_strip_and_guidance() {
        ats("sh1f5a", false, |app| { app.world_mut().spawn((HudSlab(ID_CARE_STRIP), Visibility::Visible, Node::default())); tick(app, 0.0); assert!(sh_hidden(app) && ats_yielded(app), "CareStrip shown"); });
        cc2a("sh1f5b", DifficultyTier::Sheltered, None, |app| {
            tick(app, 0.0);
            assert!(app.world().resource::<FirstSessionGuidance>().active && !app.world().resource::<FirstSessionGuidance>().dismissed);
            assert!(sh_shown(app) && app.world().resource::<HudYielded>().0.contains(&crate::hud_anchor_registry::ID_GUIDANCE), "H2-b: Guidance yields to the tip");
        });
        cc2a("sh1f5c", DifficultyTier::Sheltered, None, |app| {
            app.insert_resource(ActiveHudPreset { id: Some(HudPresetId::Management) }); tick(app, 0.0); tick(app, 0.0);
            assert!(app.world().resource::<FirstSessionGuidance>().active && !app.world().resource::<FirstSessionGuidance>().dismissed);
            assert!(sh_shown(app) && app.world().resource::<HudYielded>().0.contains(&crate::hud_anchor_registry::ID_GUIDANCE), "H2-b Management: Guidance yields to the tip");
        });
    }
    #[test]
    fn sh1_f6_r5_modals_hide_and_restore() {
        ats("sh1f6", false, |app| {
            app.world_mut().resource_mut::<PlacesPlate>().open = true; tick(app, 0.0); assert!(sh_hidden(app), "places");
            app.world_mut().resource_mut::<PlacesPlate>().open = false; tick(app, 0.0); assert!(sh_shown(app), "places restored");
            app.world_mut().resource_mut::<HouseLabel>().settings_open = true; tick(app, 0.0); assert!(sh_hidden(app), "settings");
            app.world_mut().resource_mut::<HouseLabel>().settings_open = false; tick(app, 0.0); assert!(sh_shown(app), "settings restored");
            let mut e = crate::hud_edit_mode::HudEditMode::default(); e.active = true; app.insert_resource(e);
            app.world_mut().resource_mut::<PlacesPlate>().open = true; tick(app, 0.0); assert!(sh_shown(app), "§6.1 edit mode with Places open");
        });
    }
    #[test]
    fn sh1_f7_wording_and_shape_pins() {
        assert_eq!(slot_tooltip(0).as_deref(), Some(SH_STRIKE));
        let prod = include_str!("combat_core.rs").split("\n#[cfg(test)]\nmod tests {").next().unwrap();
        let spawn = &prod[prod.find("fn spawn_ability_tip(").unwrap()..prod.find("fn ability_tip_show(").unwrap()];
        assert_eq!((prod.matches("slot_tooltip(0)").count(), spawn.matches("slot_tooltip(0)").count(), spawn.find("slot_tooltip(0)") < spawn.find("tip_span(1")), (1, 1, true));
        assert_eq!((prod.matches("HudSlab(ID_ABILITY_TIP)").count(), prod.matches("\"Strike: ").count(), spawn.matches("Text::new(").count(), spawn.contains("pad_hint")), (1, 1, 1, false));
        assert!(prod.contains(SH_TIP_SHOW), "ability_tip_show stays byte-identical");
    }
    #[test]
    fn sh1_f8_droid_reach_shows_it_while_the_droid_stands() { ats("sh1f8", false, |app| { sh_at(app, PlaceId::Heartwood, crate::droid::DROID_HOME); assert!(sh_hidden(app), "no droid: hidden"); app.init_resource::<crate::droid::DroidState>(); tick(app, 0.0); assert!(sh_shown(app), "droid reach: {:?}", ats_tips(app)); app.world_mut().resource_mut::<crate::droid::DroidState>().taken = HEALTH; tick(app, 0.0); assert!(sh_hidden(app), "droid down"); }); }
    #[test]
    fn sh1_f9_pad_present_same_text() { ats("sh1f9", false, |app| { app.world_mut().spawn(Gamepad::default()); tick(app, 0.0); tick(app, 0.0); assert!(sh_shown(app), "{:?}", ats_tips(app)); }); }

    // TIP-NEQ-1 N1 — CUT 7066705477: a steady, unyielded tip is not re-marked Changed each frame (Last-schedule tape on the tip).
    #[derive(Resource, Default)] struct TnTape(Vec<bool>);
    fn tn_tape(q: Query<(&HudSlab, Ref<Visibility>)>, mut tape: ResMut<TnTape>) { tape.0.extend(q.iter().filter(|(s, _)| s.0 == ID_ABILITY_TIP).map(|(_, v)| v.is_changed())); }
    #[test]
    fn tn1_n1_steady_tip_is_not_marked_changed() {
        for (tag, shell, want) in [("tn1a", true, Visibility::Visible), ("tn1b", false, Visibility::Visible)] {
            ats(tag, shell, |app| {
                app.init_resource::<TnTape>().add_systems(Last, tn_tape);
                tick(app, 0.0); tick(app, 0.0); app.world_mut().resource_mut::<TnTape>().0.clear(); // warm-up: first run and Added read as changed
                tick(app, 0.0); tick(app, 0.0);
                assert!(ats_all(app, want) && !ats_yielded(app), "{tag}: steady and not yielded");
                assert_eq!(app.world().resource::<TnTape>().0, [false, false], "{tag}");
            });
        }
    }

    // COMBAT-FAIR-1 CF1-F1..F7. Real yard systems; `single_thread` on every App; no `test_env::lock`.
    const CF1_N: usize = 21;
    const CF1_Q: usize = 30;
    const CF1_P: usize = 30;
    fn cf1_thread(app: &mut App) { crate::test_env::single_thread(app); }
    fn cf1_arm(app: &mut App) {
        if app.world_mut().query::<&crate::human_presence::HumanPresence>().iter(app.world()).next().is_none() { app.world_mut().spawn((crate::human_presence::HumanPresence, Transform::default())); }
        app.init_resource::<ButtonInput<MouseButton>>();
        if app.world_mut().query::<&Gamepad>().iter(app.world()).next().is_none() { app.world_mut().spawn(Gamepad::default()); }
    }
    fn cf1_place(app: &mut App, at: [f32; 2], yaw: f32) {
        { let mut p = app.world_mut().resource_mut::<SoftPresence>(); (p.position, p.grounded) = (Vec3::new(at[0], 0.9, at[1]), true); }
        { let mut c = app.world_mut().resource_mut::<CombatState>(); (c.player_taken, c.predator_taken, c.lunge_timer, c.strikes) = (0, 0, 0.0, 0); }
        sf1_yaw(app, yaw);
    }
    fn cf1_lmb(app: &mut App) { app.world_mut().resource_mut::<ButtonInput<MouseButton>>().press(FIRE); tick(app, 0.0); app.world_mut().resource_mut::<ButtonInput<MouseButton>>().reset(FIRE); }
    fn cf1_rt2(app: &mut App) {
        { let mut q = app.world_mut().query::<&mut Gamepad>(); q.single_mut(app.world_mut()).unwrap().digital_mut().press(FIRE_PAD); }
        tick(app, 0.0);
        { let mut q = app.world_mut().query::<&mut Gamepad>(); let mut p = q.single_mut(app.world_mut()).unwrap(); p.digital_mut().release(FIRE_PAD); p.digital_mut().clear(); }
    }
    fn cf1_key(app: &mut App, dt: f32) { app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Digit1); tick(app, dt); app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset(KeyCode::Digit1); }
    #[allow(deprecated)]
    fn cf1_gate(app: &mut App, gate: &str) {
        match gate {
            "settings" => app.world_mut().resource_mut::<HouseLabel>().settings_open = true,
            "hud" => { let mut e = crate::hud_edit_mode::HudEditMode::default(); e.active = true; app.insert_resource(e); }
            "places" => app.world_mut().resource_mut::<PlacesPlate>().open = true,
            "hover" => { app.world_mut().spawn(Interaction::Hovered); }
            "focus" => { for mut w in app.world_mut().query::<&mut Window>().iter_mut(app.world_mut()) { w.focused = false; } }
            "care" => { let mut o = crate::mercy_harvest_nodes::CareCycleOffer::default(); o.active = true; app.insert_resource(o); }
            _ => {}
        }
    }
    fn cf1_hits(frames: &[(u32, bool)], n: usize, q: usize) -> usize {
        let (mut prev, mut hits) = (None, 0usize);
        for k in 0..frames.len() {
            let was = if k == 0 { 0 } else { frames[k - 1].0 };
            if frames[k].0 <= was { continue; }
            assert!(k >= n && frames[k - n..k].iter().all(|f| f.1), "wind-up N={n} at {k}");
            let from = prev.map(|p: usize| p + 1).unwrap_or(0);
            let (mut run, mut best) = (0usize, 0usize);
            for f in &frames[from..k - n] { if !f.1 { run += 1; best = best.max(run); } else { run = 0; } }
            assert!(best >= q, "quiet {best} < {q} before {k}");
            prev = Some(k); hits += 1;
        }
        hits
    }
    #[test]
    fn cf1_f1_every_hostile_that_hurts_you_takes_your_strike() {
        let rows = [("hw", PlaceId::Heartwood, PREDATOR_HOME, false, LUNGE_SECS), ("sanc", PlaceId::Sanctuary, STAVEHOLD_FIGHT_HOME, false, LUNGE_SECS), ("droid", PlaceId::Heartwood, crate::droid::DROID_HOME, true, crate::droid::DROID_SHOT_SECS)];
        for (tag, place, home, droid, period) in rows {
            yard(&format!("cf1f1{tag}"), HudPresetId::Classic, place, DifficultyTier::Sheltered, home, |app| {
                cf1_thread(app);
                if droid { app.add_plugins(crate::droid::DroidPlugin); cf1_thread(app); tick(app, 0.0); }
                cf1_arm(app);
                for bearing in [0.0f32, 90.0, 180.0, 270.0] {
                    for yaw in [0.0f32, 90.0, 180.0, 270.0] {
                        let r = bearing.to_radians();
                        cf1_place(app, [home[0] + 2.0 * r.sin(), home[1] + 2.0 * r.cos()], yaw);
                        if droid { *app.world_mut().resource_mut::<crate::droid::DroidState>() = default(); }
                        let cap = (period * 60.0).round() as usize;
                        let mut n = 0;
                        while app.world().resource::<CombatState>().player_taken == 0 && n < cap + 2 { tick(app, 1.0 / 60.0); n += 1; }
                        assert!(n <= cap + 1 && app.world().resource::<CombatState>().player_taken > 0, "{tag} {bearing}/{yaw} no hit in one cycle ({n})");
                        assert!(droid || n >= 60, "{tag} {bearing}/{yaw} lunge inside 1.0 s ({n})");
                        for how in 0..3 {
                            let before = if droid { app.world().resource::<crate::droid::DroidState>().taken } else { app.world().resource::<CombatState>().predator_taken };
                            if how == 0 { cf1_lmb(app); } else if how == 1 { cf1_rt2(app); } else { cc2a_keys(app, &[KeyCode::Digit1]); }
                            let after = if droid { app.world().resource::<crate::droid::DroidState>().taken } else { app.world().resource::<CombatState>().predator_taken };
                            let scale = if droid { 1 } else { app.world().resource::<CombatState>().div() }; // COMBAT-PACE-1: the droid keeps its own 200 pool
                            assert_eq!(after.saturating_sub(before) / scale, HIT, "{tag} {bearing}/{yaw} press {how}");
                        }
                    }
                }
            });
        }
    }
    /// FFS1-S1 — councils' default (a): with the foe in reach a showing tend prompt does not gate the strike; out of reach it still does.
    #[test]
    fn ffs1_s1_prompts_block_table() {
        assert!(!prompts_block(true, true), "prompt + reach: open");
        assert!(prompts_block(true, false), "prompt, no reach: gated as before");
        assert!(!prompts_block(false, true) && !prompts_block(false, false));
        let fire = include_str!("combat_core.rs").split("#[cfg(test)]").next().unwrap();
        let fire = &fire[fire.find("pub fn combat_fire(").unwrap()..];
        let fire = &fire[..fire.find("\n}\n").unwrap()];
        assert_eq!(fire.matches("prompts_block(").count(), 2, "the sampled strike terms and the strike itself read the same rule");
    }
    #[test]
    fn ffs1_s2_a_tend_prompt_does_not_stop_a_strike_in_reach() {
        sf1("ffs1s2", [0.0, -2.0], 0.0, |app| {
            cf1_gate(app, "care");
            tick(app, 0.0);
            assert_eq!(app.world().resource::<CombatState>().strike_terms.map(|t| t.3), Some(false), "in reach the prompt term is clear");
            assert_eq!(sf1_hit(app, &[KeyCode::Digit1]).0, 1, "the strike runs while the care prompt shows");
        });
    }
    // SENTRY-VISIBLE-1 — the Sentry shows through a tend prompt, and its reach counts for STRIKE_OVER_PROMPT.
    fn sv1_body(app: &mut App) -> Vec<Visibility> { app.world_mut().query_filtered::<&Visibility, With<crate::droid::Droid>>().iter(app.world()).copied().collect() }
    fn sv1_yard(tag: &str, at: [f32; 2], body: impl FnOnce(&mut App)) {
        yard(tag, HudPresetId::Classic, PlaceId::Heartwood, DifficultyTier::Sheltered, at, |app| {
            cf1_thread(app); app.add_plugins(crate::droid::DroidPlugin); cf1_thread(app);
            app.world_mut().run_schedule(Startup); tick(app, 0.0); cf1_arm(app); body(app)
        });
    }
    #[test]
    fn sv1_t1_the_tend_prompt_term_alone_no_longer_hides_the_sentry() {
        use crate::droid::{sentry_shown, DroidState};
        let (up, down) = (DroidState::default(), DroidState { taken: HEALTH, ..Default::default() });
        assert!(sentry_shown(true, Some((true, false, false, true)), &up), "a tend prompt does not hide it");
        assert!(sentry_shown(true, Some((true, false, false, false)), &up) && sentry_shown(true, None, &up));
        for terms in [(false, false, false, false), (true, true, false, false), (true, false, true, false)] { assert!(!sentry_shown(true, Some(terms), &up), "grab, a panel or the pointer on a button still hide it: {terms:?}"); }
        assert!(!sentry_shown(false, None, &up), "not in the yard at the sentry's place");
        assert!(!sentry_shown(true, None, &down), "a down sentry stays hidden");
    }
    #[test]
    fn sv1_t2_out_of_reach_the_prompt_shows_the_sentry_but_it_does_not_fire() {
        sv1_yard("sv1t2", [0.0, 0.0], |app| {
            cf1_gate(app, "care"); tick(app, 0.5);
            assert_eq!(sv1_body(app), [Visibility::Visible], "shown with the care prompt up");
            assert_eq!(app.world().resource::<CombatState>().strike_terms.map(|t| t.3), Some(true), "out of its reach the prompt still gates the strike");
            tick(app, 3.0);
            let (c, d) = (app.world().resource::<CombatState>().player_taken, app.world().resource::<crate::droid::DroidState>().shot_timer);
            assert_eq!((c, d), (0, 0.0), "out of its reach nothing fires");
        });
    }
    #[test]
    fn sv1_t3_every_other_gate_still_hides_the_sentry() {
        sv1_yard("sv1t3ctl", [0.0, 0.0], |app| { tick(app, 0.5); assert_eq!(sv1_body(app), [Visibility::Visible], "control: no gate, shown"); });
        for gate in ["settings", "hud", "places", "hover", "focus"] {
            sv1_yard(&format!("sv1t3{gate}"), [0.0, 0.0], |app| { cf1_gate(app, gate); tick(app, 0.5); assert_eq!(sv1_body(app), [Visibility::Hidden], "{gate}"); });
        }
        sv1_yard("sv1t3door", [0.0, 0.0], |app| { app.insert_resource(LaunchDoor::Title); tick(app, 0.5); assert_eq!(sv1_body(app), [Visibility::Hidden], "off the yard door"); });
    }
    #[test]
    fn sv1_t4_in_reach_a_tend_prompt_does_not_stop_the_strike_and_the_sentry_fires() {
        use crate::droid::{DroidState, DROID_HIT, DROID_HOME};
        sv1_yard("sv1t4", DROID_HOME, |app| {
            app.init_resource::<StrikeBuffer>();
            cf1_gate(app, "care"); tick(app, 0.0);
            assert_eq!(app.world().resource::<CombatState>().strike_terms.map(|t| t.3), Some(false), "in the sentry's reach the prompt term is clear");
            cc2a_keys(app, &[KeyCode::Digit1]);
            assert_eq!(app.world().resource::<DroidState>().taken, HIT, "the strike lands on the sentry while the care prompt shows");
            tick(app, 3.0);
            assert!(app.world().resource::<CombatState>().player_taken >= DROID_HIT, "GAP (stated in the lead): in its reach it fires while a tend prompt shows");
        });
    }
    /// FIND-PICKUP-1 FP1-S1 — a find gem in E reach never stops a strike (STRIKE_OVER_PROMPT, Sherif t3182u), and adds no prompt term to the gate:
    /// with E claimed by the gem, the strike gate's prompt term is the same as with no gem, in the Sentry's reach and out of it, and in the
    /// Sentry's reach the strike lands.
    #[test]
    fn fp1_s1_a_find_gem_in_reach_never_stops_a_strike() {
        use crate::droid::{DroidState, DROID_HOME};
        for (tag, at) in [("fp1s1in", DROID_HOME), ("fp1s1out", [0.0, 0.0])] {
            let mut terms = Vec::new();
            for claims in [false, true] {
                sv1_yard(&format!("{tag}{claims}"), at, |app| {
                    app.init_resource::<StrikeBuffer>();
                    app.world_mut().resource_mut::<crate::first_session_guidance::FirstSessionGuidance>().objective = crate::first_session_guidance::GuidanceObjective::OpenInventory;
                    app.world_mut().resource_mut::<crate::first_harvest_epiphany::FirstHarvestEpiphany>().find_claims_e = claims;
                    tick(app, 0.0);
                    terms.push(app.world().resource::<CombatState>().strike_terms.map(|t| t.3));
                    if tag == "fp1s1in" {
                        cc2a_keys(app, &[KeyCode::Digit1]);
                        assert_eq!(app.world().resource::<DroidState>().taken, HIT, "the strike lands on the sentry (claims {claims})");
                    }
                });
            }
            assert_eq!(terms[0], terms[1], "{tag}: a gem in E reach adds no prompt term");
        }
    }
    /// SENTRY-FIGHT-1 SF1-T1 — the Heartwood Sentry fight shows the fight tip. In the Sentry's reach with a glow somewhere, the care prompt (which
    /// outranks the tip on ACTION_BAR) is gone and the tip shows its two lines; out of reach the prompt is back and the tip is not. The strike lands.
    #[test]
    fn sf1_t1_in_the_sentrys_reach_the_prompt_steps_aside_and_the_tip_shows() {
        use crate::droid::{DroidState, DROID_HOME};
        use crate::first_harvest_epiphany::WorldCarePromptRoot;
        let care = |app: &mut App| if app.world_mut().query_filtered::<&Visibility, With<WorldCarePromptRoot>>().iter(app.world()).any(|v| *v == Visibility::Visible) { Visibility::Visible } else { Visibility::Hidden };
        for (tag, at, in_reach) in [("sf1t1in", DROID_HOME, true), ("sf1t1out", [0.0, 0.0], false)] {
            sv1_yard(tag, at, |app| {
                app.world_mut().resource_mut::<crate::local_settings::LocalSettingsState>().inner.choose_gameplay_tips(true);
                app.init_resource::<StrikeBuffer>();
                app.world_mut().resource_mut::<crate::first_session_guidance::FirstSessionGuidance>().objective = crate::first_session_guidance::GuidanceObjective::OpenInventory; // past the first minute, not dismissed (H would hide the prompt)
                app.world_mut().resource_mut::<crate::mercy_harvest_nodes::NearbyMercyNode>().nodes_exist = true;
                app.world_mut().resource_mut::<crate::first_harvest_epiphany::FirstHarvestEpiphany>().prompt_until = f64::MAX;
                tick(app, 0.0); tick(app, 0.0);
                let (prompt, tip) = (care(app), ats_tips(app));
                assert_eq!((prompt == Visibility::Visible, tip.iter().all(|t| t.0 == Visibility::Visible)), (!in_reach, in_reach), "{tag}: care prompt {prompt:?}, tip {tip:?}");
                if in_reach {
                    assert_eq!(tip[0].1.len(), 1, "one tip slab");
                    assert!(tip[0].1[0].starts_with("Strike: click, trigger or 1"), "the strike line leads: {:?}", tip[0].1);
                    cc2a_keys(app, &[KeyCode::Digit1]);
                    assert_eq!(app.world().resource::<DroidState>().taken, HIT, "the strike lands with the tip up");
                }
            });
        }
    }
    #[test]
    fn sv1_t5_the_wall_key_works_in_the_sentrys_reach_with_a_prompt_up_and_not_out_of_it() {
        for (tag, at, want) in [("sv1t5in", crate::droid::DROID_HOME, WALL_SECS), ("sv1t5out", [0.0, 0.0], 0.0)] {
            sv1_yard(tag, at, |app| {
                cf1_gate(app, "care"); tick(app, 0.0);
                app.world_mut().resource_mut::<CombatState>().droid_tell = true;
                cc2a_keys(app, &[KeyCode::Digit3]);
                assert!((app.world().resource::<CombatState>().wall_secs - want).abs() < 1e-3, "{tag}: wall {}", app.world().resource::<CombatState>().wall_secs);
            });
        }
    }
    /// SENTRY-VISIBLE-1 (tend-first) — nothing a Heartwood player tends or reads stands inside the sentry's reach, so showing it on arrival
    /// puts no tend spot under fire. Samples the ring of the reach and the mercy glows (mercy_harvest_nodes.rs:332-346).
    #[test]
    fn sv1_t6_no_heartwood_tend_spot_is_inside_the_sentrys_reach() {
        use crate::droid::{DROID_HOME, DROID_REACH};
        let place = PlaceId::Heartwood;
        for i in 0..=72u32 {
            for r in [0.0, DROID_REACH * 0.5, DROID_REACH] {
                let a = std::f32::consts::TAU * i as f32 / 72.0;
                let (x, z) = (DROID_HOME[0] + r * a.cos(), DROID_HOME[1] + r * a.sin());
                assert!(!shared::threshold_shelf::threshold_use_in_reach(place, x, z) && !crate::heartwood_plaque::plaque_in_reach(place, x, z), "({x}, {z})");
                assert!(!shared::heartwood_lamp::in_lamp_disk(place, x, z) && !shared::heartwood_lamp::in_water(place, x, z), "({x}, {z})");
            }
        }
        for [x, z] in [[3.6f32, 0.0], [-2.4, 3.1], [1.2, -3.4]] { assert!(Vec2::new(x, z).distance(Vec2::from_array(DROID_HOME)) > DROID_REACH + crate::mercy_harvest_nodes::HARVEST_REACH, "glow ({x}, {z})"); }
        for [x, _, z] in shared::heartwood_wards::WARD_POST_CENTERS { assert!(Vec2::new(x, z).distance(Vec2::from_array(DROID_HOME)) > DROID_REACH + shared::heartwood_wards::WARD_USE_RADIUS, "ward ({x}, {z})"); }
    }
    /// FFS1-N1 — the yard name: "Prowler" in Sanctuary, the full canon name elsewhere; the yard pulse says it.
    #[test]
    fn ffs1_n1_the_yard_foe_is_called_prowler() {
        assert_eq!((foe_name(PlaceId::Sanctuary), foe_name(PlaceId::Heartwood)), (YARD_FOE_NAME, PREDATOR_NAME));
        assert_eq!(YARD_FOE_NAME, "Prowler");
        let c = CombatState::default();
        assert!(fire_cue(PlaceId::Sanctuary, &c, true, 0).is_some_and(|l| l.starts_with("Prowler ")));
        assert!(fire_cue(PlaceId::Heartwood, &c, true, 0).is_some_and(|l| l.starts_with("Heartwood Prowler ")));
    }
    /// FFS1-B4 — the live predator stands off: with the player on its home spot it sits STANDOFF away, facing the player.
    #[test]
    fn ffs1_b4_the_live_prowler_never_overlaps_the_player() {
        yard("ffs1b4", HudPresetId::Classic, PlaceId::Heartwood, DifficultyTier::Sheltered, PREDATOR_HOME, |app| {
            cf1_thread(app);
            for _ in 0..90 {
                tick(app, 1.0 / 60.0);
                let p = app.world().resource::<SoftPresence>().position;
                for t in app.world_mut().query_filtered::<&Transform, With<Predator>>().iter(app.world()) {
                    let d = Vec2::new(t.translation.x - p.x, t.translation.z - p.z).length();
                    assert!(d >= crate::foe_body::STANDOFF - 1e-3, "body {d} m from the player");
                }
            }
        });
    }
    #[test]
    fn cf1_f2_no_lunge_or_shot_while_the_strike_is_gated() {
        let gates = ["settings", "hud", "places", "hover", "focus", "care"];
        // FIRST-FIGHT-SIGNPOST-1: with STRIKE_OVER_PROMPT on, a tend prompt no longer gates the predator while the player is in reach.
        yard("cf1f2ctl", HudPresetId::Classic, PlaceId::Heartwood, DifficultyTier::Sheltered, PREDATOR_HOME, |app| { cf1_thread(app); tick(app, LUNGE_SECS); assert!(app.world().resource::<CombatState>().player_taken >= LUNGE_HIT, "predator control"); });
        yard("cf1f2dctl", HudPresetId::Classic, PlaceId::Heartwood, DifficultyTier::Sheltered, crate::droid::DROID_HOME, |app| { cf1_thread(app); app.add_plugins(crate::droid::DroidPlugin); cf1_thread(app); tick(app, crate::droid::DROID_SHOT_SECS); assert!(app.world().resource::<CombatState>().player_taken >= crate::droid::DROID_HIT, "droid control"); });
        for gate in gates {
            yard(&format!("cf1f2p{gate}"), HudPresetId::Classic, PlaceId::Heartwood, DifficultyTier::Sheltered, PREDATOR_HOME, |app| { cf1_thread(app); cf1_gate(app, gate); tick(app, 3.0); let c = app.world().resource::<CombatState>(); if gate == "care" && STRIKE_OVER_PROMPT { assert!(c.player_taken >= LUNGE_HIT, "predator care: the fight goes on (default a)"); } else { assert_eq!((c.player_taken, c.lunge_timer), (0, 0.0), "predator {gate}"); } });
            yard(&format!("cf1f2d{gate}"), HudPresetId::Classic, PlaceId::Heartwood, DifficultyTier::Sheltered, crate::droid::DROID_HOME, |app| { cf1_thread(app); app.add_plugins(crate::droid::DroidPlugin); cf1_thread(app); cf1_gate(app, gate); tick(app, 3.0); let (c, d) = (app.world().resource::<CombatState>().player_taken, app.world().resource::<crate::droid::DroidState>().shot_timer); if gate == "care" && STRIKE_OVER_PROMPT { assert!(c >= crate::droid::DROID_HIT, "droid care: in its reach the fight goes on (SENTRY-VISIBLE-1)"); } else { assert_eq!((c, d), (0, 0.0), "droid {gate}"); } });
        }
        yard("cf1f2exact", HudPresetId::Classic, PlaceId::Heartwood, DifficultyTier::Sheltered, PREDATOR_HOME, |app| {
            cf1_thread(app); tick(app, 0.0);
            app.world_mut().resource_mut::<CombatState>().lunge_timer = LUNGE_SECS - 1.0 / 120.0;
            app.world_mut().resource_mut::<HouseLabel>().settings_open = true;
            tick(app, 1.0 / 60.0);
            let c = app.world().resource::<CombatState>();
            assert_eq!((c.player_taken, c.lunge_timer), (0, 0.0), "frame-exact settings");
        });
    }
    #[test]
    fn cf1_f3_each_hit_has_a_quiet_then_an_n_frame_wind_up() {
        let rows = [("pred", PREDATOR_HOME, false, LUNGE_SECS), ("droid", crate::droid::DROID_HOME, true, crate::droid::DROID_SHOT_SECS)];
        for (tag, home, droid, period) in rows {
            yard(&format!("cf1f3{tag}"), HudPresetId::Classic, PlaceId::Heartwood, DifficultyTier::Sheltered, home, |app| {
                cf1_thread(app);
                if droid { app.add_plugins(crate::droid::DroidPlugin); cf1_thread(app); app.world_mut().run_schedule(Startup); tick(app, 0.0); }
                let mut frames = Vec::new();
                for _ in 0..(3.0 * period * 60.0).round() as usize + 2 {
                    tick(app, 1.0 / 60.0);
                    let telling = tell_visible(app.world().resource::<CombatState>().lunge_timer, true);
                    let p = app.world().resource::<SoftPresence>().position;
                    let rest = crate::foe_body::standoff(Vec2::from(home), Vec2::new(p.x, p.z), Vec2::from(home)); // FIRST-FIGHT-SIGNPOST-1: the seat with no lean
                    let lean = app.world_mut().query_filtered::<&Transform, With<Predator>>().iter(app.world()).any(|t| Vec2::new(t.translation.x - rest.x, t.translation.z - rest.y).length() > 1e-3);
                    let ring = app.world_mut().query_filtered::<&Visibility, With<crate::droid::DroidTell>>().iter(app.world()).any(|v| *v == Visibility::Visible);
                    frames.push((app.world().resource::<CombatState>().player_taken, if droid { ring } else { telling || lean }));
                }
                assert!(cf1_hits(&frames, CF1_N, CF1_Q) >= 3, "{tag}");
            });
        }
    }
    #[test]
    fn cf1_f4_fifteen_repeat_a_steady_presser_wins() {
        let rows = [("pred", PREDATOR_HOME, false), ("droid", crate::droid::DROID_HOME, true)];
        for (tag, home, droid) in rows {
            yard(&format!("cf1f4{tag}"), HudPresetId::Classic, PlaceId::Heartwood, DifficultyTier::Sheltered, home, |app| {
                cf1_thread(app);
                if droid { app.add_plugins(crate::droid::DroidPlugin); cf1_thread(app); tick(app, 0.0); }
                { let mut f = app.world_mut().resource_mut::<FoundFinds>(); f.names.clear(); f.equipped = None; }
                cf1_arm(app); cf1_place(app, [home[0], home[1] - 2.0], 0.0);
                if droid { *app.world_mut().resource_mut::<crate::droid::DroidState>() = default(); }
                let (mut frame, mut prev, mut fifteens) = (0usize, 0u32, 0u32);
                loop {
                    if frame % CF1_P == 0 { cf1_key(app, 1.0 / 60.0); } else { tick(app, 1.0 / 60.0); }
                    let player = app.world().resource::<CombatState>().player_taken;
                    let target = if droid { app.world().resource::<crate::droid::DroidState>().taken } else { app.world().resource::<CombatState>().predator_taken };
                    let rise = player.saturating_sub(prev);
                    if !droid && rise > 0 { assert_eq!(rise, LUNGE_HIT, "{tag} hit {rise}"); fifteens += 1; }
                    prev = player;
                    if target >= HEALTH { assert!(player < HEALTH, "{tag} target first"); if !droid { assert!(fifteens <= 13, "{tag} fifteens {fifteens}"); } break; }
                    let away = { let p = app.world().resource::<SoftPresence>().position; (p.x - home[0]).hypot(p.z - home[1]) > REACH + 1.0 };
                    assert!(player < HEALTH && !away, "{tag} player died first at {frame}");
                    frame += 1;
                    assert!(frame < 4000, "{tag} timeout");
                }
            });
        }
    }
    #[test]
    fn cf1_f5_way_out_step_out_and_jump_stay_clean() {
        yard("cf1f5", HudPresetId::Classic, PlaceId::Heartwood, DifficultyTier::Sheltered, PREDATOR_HOME, |app| {
            cf1_thread(app);
            tick(app, 0.2);
            assert!(app.world().resource::<CombatState>().lunge_timer > 0.0, "clock was running");
            let taken = app.world().resource::<CombatState>().player_taken;
            app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(80.0, 0.9, 80.0);
            tick(app, 2.0);
            assert_eq!((app.world().resource::<CombatState>().player_taken, app.world().resource::<CombatState>().lunge_timer), (taken, 0.0), "step-out");
            app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(PREDATOR_HOME[0], 0.9, PREDATOR_HOME[1]);
            let mut n = 0;
            while app.world().resource::<CombatState>().player_taken == taken && n < 200 { tick(app, 1.0 / 60.0); n += 1; }
            assert!(app.world().resource::<CombatState>().player_taken > taken && n >= CF1_Q + CF1_N, "re-entry {n}");
            { let mut c = app.world_mut().resource_mut::<CombatState>(); (c.lunge_timer, c.player_taken) = (LUNGE_SECS - 0.02, taken); }
            app.world_mut().resource_mut::<SoftPresence>().grounded = false;
            tick(app, 0.05);
            assert_eq!(app.world().resource::<CombatState>().player_taken, taken, "jump");
            app.world_mut().resource_mut::<SoftPresence>().grounded = true;
            tick(app, 0.0);
            assert_eq!(app.world().resource::<CombatState>().player_taken, taken, "no back-pay");
        });
    }
    #[test]
    fn cf1_f6_a_fresh_save_has_a_defence() {
        yard("cf1f6", HudPresetId::Classic, PlaceId::Heartwood, DifficultyTier::Sheltered, PREDATOR_HOME, |app| {
            cf1_thread(app);
            { let mut f = app.world_mut().resource_mut::<FoundFinds>(); f.names.clear(); f.equipped = None; }
            app.world_mut().resource_mut::<FirstSessionGuidance>().dismiss();
            tick(app, 0.0); tick(app, 0.0);
            app.world_mut().resource_mut::<CombatState>().lunge_timer = LUNGE_SECS - LUNGE_TELL_SECS;
            cc2a_keys(app, &[KeyCode::Digit2]);
            let before = app.world().resource::<CombatState>().player_taken;
            tick(app, LUNGE_TELL_SECS + 0.05);
            assert_eq!(app.world().resource::<CombatState>().player_taken - before, plate_hit(LUNGE_HIT), "key 2 in the tell");
            let tips = ats_tips(app);
            assert_eq!(tips.len(), 1, "one tip");
            assert_eq!((tips[0].0, tips[0].1.as_slice()), (Visibility::Visible, [format!("{}\n2 Plate · 3 Wall", slot_tooltip(0).unwrap())].as_slice()), "Plate tip through HudLayoutPlugin");
        });
    }
    #[test]
    fn cf1_f7_shape_pins() {
        let prod = include_str!("combat_core.rs").split("\n#[cfg(test)]\nmod tests {").next().unwrap();
        let fire = prod.split("pub fn combat_fire(").nth(1).unwrap();
        let fire = &fire[..fire.find("\n}\n").unwrap()];
        let lunge = prod.split("fn predator_lunge(").nth(1).unwrap();
        let lunge = &lunge[..lunge.find("\n}\n").unwrap()];
        let reach = prod.split("pub fn in_reach(").nth(1).unwrap();
        let reach = &reach[..reach.find("\n}").unwrap()];
        let droid = include_str!("droid.rs").split("\n#[cfg(test)]\nmod tests {").next().unwrap();
        assert_eq!(prod.matches("fn strike_gates(").count(), 1, "one helper");
        assert!(fire.contains("combat.strike_terms = Some") && lunge.contains("strike_gates(") && droid.contains("strike_gates("), "sampled in fire, read by lunge and droid");
        assert!(prod.matches("fn facing_ok(").count() <= 1 && !reach.contains("facing"), "facing stays out of in_reach");
        assert!(["ControlPreset", "FollowOrbit", "BodyFacing", "Camera3d"].iter().all(|w| !prod.contains(w)));
        assert!(prod.contains("let plate_key = gate && input.as_deref().and_then(|i| i.ability_slot) == Some(1);"));
        assert!(!prod.contains("plate_arm(&mut combat, reach, shell_equipped(finds.as_deref()))"), "shell arm gate");
        assert_eq!((fire.matches("play_swing(").count(), fire.matches("play_swing_as(").count()), (0, 1)); // COMBAT-FEEL-1: one swing call, the whiff on a miss
        assert_eq!(prod.matches(concat!("play_hit", "(&mut cmd")).count(), 1);
    }

    /// HIT-XP-1 HX9 (Core RETURN 7677214222) — one lance across two Prowlers pays each its own share, each under its own per-foe cap; a
    /// player, a non-hostile creature and a training target on the line pay 0; the shared minute soft cap and the daily cap still bind.
    #[test]
    fn hx9_a_lance_across_two_prowlers_pays_each_capped() {
        use crate::hit_xp::{foe_cap, foe_worth, FoeKind::*, HitXpBook};
        let (worth, dealt) = (foe_worth(HEALTH), crate::class_kits::LANCE_HIT);
        let lance = |paid: [u32; 2], kinds: [crate::hit_xp::FoeKind; 2], book: &mut HitXpBook, s: &mut SkillXp| {
            let (mut a, mut b) = (paid[0], paid[1]);
            let r = { let mut foes = [LineFoe { kind: kinds[0], paid: &mut a, dealt, max: HEALTH, worth }, LineFoe { kind: kinds[1], paid: &mut b, dealt, max: HEALTH, worth }]; line_hits_paid(book, s, &mut foes, 0.0, DifficultyTier::Sheltered, None) };
            (r, [a, b])
        };
        let share = crate::hit_xp::base_hit_xp(dealt, HEALTH, worth);
        assert_eq!(share, 25);
        let mut s = SkillXp::default();
        let ((g, _), paid) = lance([0, foe_cap(worth) - 5], [Hostile, Hostile], &mut HitXpBook::default(), &mut s);
        assert_eq!((paid, g, s.xp[COMBAT], s.combat_day_hits), ([share, foe_cap(worth)], share + 5, share + 5, 2), "each pays, the second only up to its cap");
        let ((g, _), paid) = lance([foe_cap(worth), foe_cap(worth)], [Hostile, Hostile], &mut HitXpBook::default(), &mut SkillXp::default());
        assert_eq!((g, paid), (0, [foe_cap(worth); 2]), "both capped: nothing");
        for k in [Player, NonHostile, Training] {
            let mut s = SkillXp::default();
            let ((g, _), paid) = lance([0, 0], [k, Hostile], &mut HitXpBook::default(), &mut s);
            assert_eq!((g, paid, s.combat_day_hits), (share, [0, share], 1), "{k:?} pays 0 and uses no daily hit");
        }
        let mut s = SkillXp::default();
        s.combat_day_hits = crate::skill_xp::COMBAT_PAYING_HITS_PER_DAY - 1;
        let ((g, _), paid) = lance([0, 0], [Hostile, Hostile], &mut HitXpBook::default(), &mut s);
        assert_eq!((g, paid), (share, [share, 0]), "the daily cap stops the second");
        let mut book = HitXpBook { foe_paid: 0, window: vec![(0.0, crate::hit_xp::MINUTE_SOFT_CAP)] };
        let ((g, _), _) = lance([0, 0], [Hostile, Hostile], &mut book, &mut SkillXp::default());
        assert_eq!(g, 2 * (share * crate::hit_xp::PAST_SOFT_CAP_PCT / 100), "past the minute soft cap each pays a quarter");
    }

    /// HIT-XP-1 HX5 — wiring: a real combat_fire hit pays its share of the Prowler, pushes the +XP float with the XP really gained, and a
    /// crossing pushes the level-up moment; a hit past the per-foe cap pays nothing and pushes no float.
    #[test]
    fn hx5_a_real_strike_pays_by_damage_pushes_the_xp_float_and_the_level_up() {
        use bevy::ecs::system::RunSystemOnce;
        let strike = |combat: CombatState, xp: u32| {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default())).init_asset::<AudioSource>();
            let mut lmb = ButtonInput::<MouseButton>::default();
            lmb.press(FIRE);
            let [x, z] = fight_home(PlaceId::Heartwood);
            let mut skills = SkillXp::default();
            skills.xp[COMBAT] = xp;
            app.insert_resource(lmb).insert_resource(LaunchDoor::InYard).insert_resource(HexTravelState { current: PlaceId::Heartwood }).insert_resource(SoftPresence { position: Vec3::new(x, STAND_HEIGHT, z), ..Default::default() }).insert_resource(combat).insert_resource(skills).insert_resource(crate::local_settings::MasterMuteGain { gain: 1.0, muted: false })
                .init_resource::<crate::combat_text::CombatTextQueue>().init_resource::<crate::level_up::LevelUpQueue>();
            app.world_mut().spawn((Window { focused: true, ..default() }, PrimaryWindow));
            app.world_mut().run_system_once(combat_fire).unwrap();
            app
        };
        let lvl2 = crate::skill_xp::xp_for_level(2);
        let mut app = strike(CombatState::default(), lvl2 - 1);
        let gained = app.world().resource::<SkillXp>().xp[COMBAT] - (lvl2 - 1);
        let taken = app.world().resource::<CombatState>().predator_taken;
        assert!(gained > 0 && taken > 0);
        let worth = crate::hit_xp::foe_worth(app.world().resource::<CombatState>().shown_pool().1);
        assert_eq!(app.world().resource::<CombatState>().hit_xp.foe_paid, crate::hit_xp::base_hit_xp(taken, HEALTH, worth), "paid by the share taken"); // a first hit takes its whole swing
        let xp_evs: Vec<u32> = app.world_mut().resource::<crate::combat_text::CombatTextQueue>().events.iter().filter(|e| e.kind == crate::combat_text::CombatTextKind::Xp).map(|e| e.amount).collect();
        assert_eq!(xp_evs, vec![gained], "the float shows what was really gained");
        assert_eq!(app.world().resource::<crate::level_up::LevelUpQueue>().ups, vec![(COMBAT, 2)]);
        let capped = CombatState { predator_taken: 8, hit_xp: crate::hit_xp::HitXpBook { foe_paid: crate::hit_xp::foe_cap(crate::hit_xp::foe_worth(HEALTH)), window: vec![] }, ..Default::default() };
        let mut app = strike(capped, 0);
        assert!(app.world().resource::<CombatState>().predator_taken > 8, "the hit still lands");
        assert_eq!(app.world().resource::<SkillXp>().xp[COMBAT], 0, "past the per-foe cap it pays nothing");
        assert!(app.world_mut().resource::<crate::combat_text::CombatTextQueue>().events.iter().all(|e| e.kind != crate::combat_text::CombatTextKind::Xp));
        assert_eq!(app.world().resource::<SkillXp>().combat_day_hits, 0, "an unpaid hit does not use the daily paying-hit count");
    }

    /// HIT-XP-1 HX7 — an untouched Prowler is a new foe life: a book left at the per-foe cap pays again on a fresh Prowler, but not on one already hit.
    #[test]
    fn hx7_a_fresh_prowler_starts_the_per_foe_cap_over() {
        let full = crate::hit_xp::HitXpBook { foe_paid: crate::hit_xp::foe_cap(crate::hit_xp::foe_worth(HEALTH)), window: vec![] };
        let (mut c, mut s) = (CombatState { hit_xp: full.clone(), ..Default::default() }, SkillXp::default());
        assert!(land_hit(&mut c, &mut s, true));
        assert_eq!((s.xp[COMBAT], c.hit_xp.foe_paid), (XP_PER_LANDED_HIT, XP_PER_LANDED_HIT), "a fresh Prowler pays from 0");
        let (mut c, mut s) = (CombatState { predator_taken: HIT, hit_xp: full, ..Default::default() }, SkillXp::default());
        assert!(land_hit(&mut c, &mut s, true) && s.xp[COMBAT] == 0, "the same life stays capped");
    }

    /// KILL-XP-1 KX1 — the bonus is a tenth of the foe's worth: 12 on the Sheltered 100 pool, 25 on the 200 pool. It is small against
    /// the hit pay (a 13-hit Sheltered kill pays 130) and a level (level 2 costs 100), and more than one plain hit (10), so it reads.
    #[test]
    fn kx1_k1_the_kill_bonus_is_a_tenth_of_the_foes_worth() {
        let (light, full) = (crate::hit_xp::foe_worth(HEALTH / PREDATOR_LIGHT_DIV), crate::hit_xp::foe_worth(HEALTH));
        assert_eq!((kill_bonus_xp(light), kill_bonus_xp(full), kill_bonus_xp(0)), (12, 25, 0));
        assert!(kill_bonus_xp(light) > XP_PER_LANDED_HIT, "more than one plain hit");
        assert!(kill_bonus_xp(light) * 10 <= 13 * XP_PER_LANDED_HIT && kill_bonus_xp(full) * 10 <= 25 * XP_PER_LANDED_HIT, "about a tenth of the kill's hit pay");
        assert!(kill_bonus_xp(full) < crate::skill_xp::XP_CURVE_STEP / 2, "under half of the first level's cost");
    }

    /// KILL-XP-1 KX2 — the bonus pays only on a paid kill, through the tier premium, and its own crossing is a level.
    #[test]
    fn kx1_k2_the_bonus_pays_only_on_a_paid_kill_through_the_tier_premium() {
        let worth = crate::hit_xp::foe_worth(HEALTH / PREDATOR_LIGHT_DIV);
        let mut s = SkillXp::default();
        assert_eq!(kill_bonus_paid(&mut s, false, worth, DifficultyTier::Sheltered, None), (0, None));
        assert_eq!((s.xp[COMBAT], s.combat_day_hits), (0, 0), "no paid kill, no bonus");
        for tier in crate::difficulty::TIERS {
            let mut s = SkillXp::default();
            let want = premium_paid(tier, kill_bonus_xp(worth), None, SKILL_PREMIUM_LIVE);
            assert_eq!(kill_bonus_paid(&mut s, true, worth, tier, None), (want, None), "{tier:?}");
            assert_eq!((s.xp[COMBAT], s.combat_day_hits), (want, 0), "{tier:?}: the bonus is not a daily paying hit");
        }
        assert_eq!(premium_paid(DifficultyTier::Sheltered, 12, None, SKILL_PREMIUM_LIVE), 12, "Sheltered pays the bonus as is");
        let mut s = SkillXp::default();
        s.xp[COMBAT] = crate::skill_xp::xp_for_level(2) - 1;
        assert_eq!(kill_bonus_paid(&mut s, true, worth, DifficultyTier::Sheltered, None), (12, Some(2)), "a crossing bonus is a level");
    }

    /// KILL-XP-1 KX7 — the kill line passes the clean-yard Pulse hide (Classic and Minimal), as the Combat level line does; the bare
    /// "is down" stays hidden there as before.
    #[test]
    fn kx1_k7_the_kill_line_shows_in_the_clean_yard() {
        for place in [PlaceId::Sanctuary, PlaceId::Heartwood] { assert!(is_kill_line(&kill_line(place, 12)) && crate::hud_presets::pulse_passes_clean_hide(&kill_line(place, 12)), "{place:?}"); }
        for line in ["Prowler is down", "Prowler is down · +0 kill XP", " is down · +12 kill XP", "Prowler is down · +x kill XP", "Prowler is down · +12 XP", "Prowler 92 / 100 · +12 combat XP"] {
            assert!(!is_kill_line(line), "{line}");
        }
        assert!(!crate::hud_presets::pulse_passes_clean_hide("Prowler is down"));
        ttv_pulse_visible("kx1k7c", HudPresetId::Classic, vec![kill_line(PlaceId::Sanctuary, 12)], Visibility::Visible);
        ttv_pulse_visible("kx1k7m", HudPresetId::Minimal, vec![kill_line(PlaceId::Sanctuary, 12)], Visibility::Visible);
    }

    /// KILL-XP-1 KX6 — a hit on a player pays 0 hit XP, so a player kill uses no daily paying hit and pays no bonus.
    #[test]
    fn kx1_k6_a_player_kill_pays_no_bonus() {
        let (mut book, mut s, mut paid) = (crate::hit_xp::HitXpBook::default(), SkillXp::default(), 0u32);
        let foe = LineFoe { kind: crate::hit_xp::FoeKind::Player, paid: &mut paid, dealt: HEALTH, max: HEALTH, worth: crate::hit_xp::foe_worth(HEALTH) };
        let day = s.combat_day_hits;
        let (gained, _) = line_hits_paid(&mut book, &mut s, &mut [foe], 0.0, DifficultyTier::Sheltered, None);
        let paid_kill = s.combat_day_hits > day;
        assert!(!paid_kill && gained == 0);
        assert_eq!(kill_bonus_paid(&mut s, paid_kill, crate::hit_xp::foe_worth(HEALTH), DifficultyTier::Sheltered, None), (0, None));
        assert_eq!(s.xp[COMBAT], 0);
    }

    /// KILL-XP-1 — one real combat_fire strike in Heartwood with the Pulse present; returns the app.
    fn kx1_strike(combat: CombatState, skills: SkillXp) -> App {
        use bevy::ecs::system::RunSystemOnce;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default())).init_asset::<AudioSource>();
        let mut lmb = ButtonInput::<MouseButton>::default();
        lmb.press(FIRE);
        let [x, z] = fight_home(PlaceId::Heartwood);
        app.insert_resource(lmb).insert_resource(LaunchDoor::InYard).insert_resource(HexTravelState { current: PlaceId::Heartwood }).insert_resource(SoftPresence { position: Vec3::new(x, STAND_HEIGHT, z), ..Default::default() }).insert_resource(combat).insert_resource(skills).insert_resource(crate::local_settings::MasterMuteGain { gain: 1.0, muted: false })
            .insert_resource(FirstHarvestEpiphany::default()).init_resource::<crate::combat_text::CombatTextQueue>().init_resource::<crate::level_up::LevelUpQueue>();
        app.world_mut().spawn((Window { focused: true, ..default() }, PrimaryWindow));
        app.world_mut().run_system_once(combat_fire).unwrap();
        app
    }
    fn kx1_xp_floats(app: &mut App) -> Vec<u32> {
        app.world_mut().resource::<crate::combat_text::CombatTextQueue>().events.iter().filter(|e| e.kind == crate::combat_text::CombatTextKind::Xp).map(|e| e.amount).collect()
    }

    /// KILL-XP-1 KX3 — wiring: the killing strike pays its hit XP (the +XP float shows only that) and then the bonus, and the Pulse
    /// kill beat reads "Prowler is down · +12 kill XP". A strike that does not kill pays no bonus.
    #[test]
    fn kx1_k3_a_real_killing_strike_pays_the_bonus_and_says_so_on_the_kill_beat() {
        let mut app = kx1_strike(CombatState { predator_taken: HEALTH - 1, ..Default::default() }, SkillXp::default());
        assert_eq!(app.world().resource::<CombatState>().predator_taken, HEALTH, "the strike kills");
        let floats = kx1_xp_floats(&mut app);
        let (s, line) = (app.world().resource::<SkillXp>(), app.world().resource::<FirstHarvestEpiphany>().pulse_line.clone());
        assert_eq!(floats.len(), 1);
        assert!(floats[0] > 0);
        assert_eq!((s.xp[COMBAT], s.combat_day_hits), (floats[0] + 12, 1), "hit XP, then the 12 bonus; the bonus is not a daily hit");
        assert_eq!(line, "Heartwood Prowler is down · +12 kill XP");
        assert_eq!(line, kill_line(PlaceId::Heartwood, 12));
        assert_eq!(line.strip_prefix(&format!("{} is down · ", foe_name(PlaceId::Heartwood))), Some("+12 kill XP"), "the bonus adds three words");
        assert!(line.chars().count() <= crate::first_harvest_epiphany::LINE_BUDGET, "inside the 44-character line budget");
        assert!(app.world().resource::<crate::level_up::LevelUpQueue>().ups.is_empty());
        let mut app = kx1_strike(CombatState::default(), SkillXp::default());
        let floats = kx1_xp_floats(&mut app);
        assert_eq!(app.world().resource::<SkillXp>().xp[COMBAT], floats[0], "a strike that does not kill pays no bonus");
        assert!(!app.world().resource::<FirstHarvestEpiphany>().pulse_line.contains("kill XP"));
    }

    /// KILL-XP-1 KX4 — the hit caps bind the bonus: past the daily paying hits, or with the foe life at its per-foe cap, the killing
    /// strike pays nothing and the kill beat stays "Prowler is down".
    #[test]
    fn kx1_k4_past_the_daily_or_per_foe_cap_a_kill_pays_no_bonus() {
        let mut day_full = SkillXp::default();
        day_full.combat_day_hits = crate::skill_xp::COMBAT_PAYING_HITS_PER_DAY;
        let cap = crate::hit_xp::foe_cap(crate::hit_xp::foe_worth(HEALTH / PREDATOR_LIGHT_DIV));
        let foe_full = CombatState { predator_taken: HEALTH - 1, hit_xp: crate::hit_xp::HitXpBook { foe_paid: cap, window: vec![] }, ..Default::default() };
        for (tag, combat, skills) in [("daily", CombatState { predator_taken: HEALTH - 1, ..Default::default() }, day_full), ("per-foe", foe_full, SkillXp::default())] {
            let app = kx1_strike(combat, skills);
            assert_eq!(app.world().resource::<CombatState>().predator_taken, HEALTH, "{tag}: the strike still kills");
            assert_eq!(app.world().resource::<SkillXp>().xp[COMBAT], 0, "{tag}: no hit XP, no bonus");
            assert_eq!(app.world().resource::<FirstHarvestEpiphany>().pulse_line, "Heartwood Prowler is down", "{tag}");
        }
    }

    /// KILL-XP-1 KX5 — the level-up moment is unchanged: a kill whose bonus crosses a level pushes the moment once, and the Pulse
    /// shows the level line as before (the bonus words give way to it).
    #[test]
    fn kx1_k5_a_levelling_kill_keeps_the_level_up_moment() {
        let mut probe = kx1_strike(CombatState { predator_taken: HEALTH - 1, ..Default::default() }, SkillXp::default());
        let hit = kx1_xp_floats(&mut probe)[0];
        let lvl2 = crate::skill_xp::xp_for_level(2);
        let mut skills = SkillXp::default();
        skills.xp[COMBAT] = lvl2 - hit - 1; // the hit stays under level 2, the bonus crosses it
        let app = kx1_strike(CombatState { predator_taken: HEALTH - 1, ..Default::default() }, skills);
        assert_eq!(app.world().resource::<SkillXp>().xp[COMBAT], lvl2 - 1 + 12);
        assert_eq!(app.world().resource::<crate::level_up::LevelUpQueue>().ups, vec![(COMBAT, 2)], "the moment, once");
        assert_eq!(app.world().resource::<FirstHarvestEpiphany>().pulse_line, fire_line(PlaceId::Heartwood, app.world().resource::<CombatState>(), true, hit, Some(2)).unwrap());
    }

    /// SIM-SHARED-1 golden: verbatim BASE combat copy vs shared::sim_step across
    /// hit, out-of-range miss, on-cooldown refusal, kill + BASE kill-XP bonus,
    /// 0 XP for hits on players (t3236u), death + reseat, and STRIKE_OVER_PROMPT.
    #[test]
    fn sim_shared_1_golden_combat_hit_miss_cooldown_kill_pvp_zero_xp_death_matches_base() {
        // SIM-SHARED-1 r2: verbatim BASE land_hit_geared (1326d6ac:420-445), gear argument included.
        fn base_land_hit_geared(
            combat: &mut CombatState,
            skills: &mut SkillXp,
            reach: bool,
            tier: DifficultyTier,
            row: Option<RunRow>,
            gear: (Option<&FoundFinds>, Option<&crate::forge::CraftedGear>, Option<&crate::loot_plus::LootPlusState>),
        ) -> (bool, Option<u32>) {
            if !reach || combat.predator_taken >= HEALTH {
                return (false, None);
            }
            let before = combat.predator_taken;
            if before == 0 { combat.hit_xp.new_foe(); } // HIT-XP-1: an untouched Prowler is a new foe life
            let swing = (HIT + crate::gear_power::active_strike_bonus_with_plus(gear.0, gear.1, gear.2)) * combat.div();
            combat.predator_taken = combat.predator_taken.saturating_add(swing).min(HEALTH);
            if skills.combat_day_hits < crate::skill_xp::COMBAT_PAYING_HITS_PER_DAY {
                // HIT-XP-1: the Prowler is hostile and has no regen or leash, so those guards read false here. The hit counts its whole swing
                // (the killing blow too, so a kill by hits pays what it did before); the per-foe cap bounds the total.
                let hit = crate::hit_xp::FoeHit { kind: crate::hit_xp::FoeKind::Hostile, dealt: swing, max: HEALTH, worth: crate::hit_xp::foe_worth(HEALTH / combat.div()), full_regen: false, leashing: false };
                let base = combat.hit_xp.pay(hit, combat.hit_clock);
                if base == 0 { return (true, None); }
                skills.combat_day_hits += 1;
                (true, skills.gain(COMBAT, premium_paid(tier, base, row, SKILL_PREMIUM_LIVE)))
            } else {
                (true, None) // COMBAT-XP-PACE-1: past the daily cap `gain` never runs
            }
        }

        // 1. Out-of-range miss (atomic refusal).
        let (mut c_base, mut s_base) = (CombatState { pool_div: 2, ..Default::default() }, SkillXp::default());
        let (mut c_new, mut s_new) = (CombatState { pool_div: 2, ..Default::default() }, SkillXp::default());
        let far_reach = in_reach(PlaceId::Heartwood, &c_new, PREDATOR_HOME[0] + REACH + 1.0, PREDATOR_HOME[1]);
        assert!(!far_reach);
        assert_eq!(
            land_hit_geared(&mut c_new, &mut s_new, far_reach, DifficultyTier::Sheltered, None, (None, None, None)),
            base_land_hit_geared(&mut c_base, &mut s_base, far_reach, DifficultyTier::Sheltered, None, (None, None, None))
        );
        assert_eq!((c_new.predator_taken, s_new.xp[COMBAT], s_new.combat_day_hits), (0, 0, 0));

        // 2. Landed hit (Sheltered pool_div = 2 -> swing 16, hit XP 10).
        let near_reach = in_reach(PlaceId::Heartwood, &c_new, PREDATOR_HOME[0], PREDATOR_HOME[1]);
        assert!(near_reach);
        let r_base = base_land_hit_geared(&mut c_base, &mut s_base, near_reach, DifficultyTier::Sheltered, None, (None, None, None));
        let r_new = land_hit_geared(&mut c_new, &mut s_new, near_reach, DifficultyTier::Sheltered, None, (None, None, None));
        assert_eq!(r_new, r_base);
        assert_eq!((c_new.predator_taken, s_new.xp[COMBAT], s_new.combat_day_hits), (16, 10, 1));

        // 3. On-cooldown refusal: Plate active/armed refuses atomically, and step_strike refuses while cooldown > 0.
        let mut c_plate = CombatState { lunge_timer: LUNGE_SECS - 0.1, ..Default::default() };
        assert!(plate_arm(&mut c_plate, true, true));
        assert_eq!((c_plate.plate_secs, c_plate.plate_armed), (PLATE_SECS, true));
        assert!(!plate_arm(&mut c_plate, true, true), "already active/armed refuses");
        assert_eq!((c_plate.plate_secs, c_plate.plate_armed), (PLATE_SECS, true));
        let mut cd_taken = 16u32;
        let mut cd_book = crate::hit_xp::HitXpBook::default();
        let cd_out = shared::sim_step::step_strike(
            &mut cd_taken,
            &mut cd_book,
            &shared::sim_step::StrikeInput {
                reach: true,
                target_kind: crate::hit_xp::FoeKind::Hostile,
                strike_bonus: 0,
                pool_div: 2,
                cooldown_remaining: 0.5,
                day_hits_used: 1,
                day_hits_cap: crate::skill_xp::COMBAT_PAYING_HITS_PER_DAY,
                now: 0.5,
            },
        );
        assert!(!cd_out.hit && cd_out.refused_cooldown && cd_taken == 16 && cd_book.foe_paid == 0);

        // 4. Kill + BASE kill-XP bonus (12 more hits on Sheltered down the 200-space pool; bonus = 12).
        for _ in 0..12 {
            let rb = base_land_hit_geared(&mut c_base, &mut s_base, true, DifficultyTier::Sheltered, None, (None, None, None));
            let rn = land_hit_geared(&mut c_new, &mut s_new, true, DifficultyTier::Sheltered, None, (None, None, None));
            assert_eq!(rn, rb);
        }
        assert_eq!((c_new.predator_taken, c_base.predator_taken), (HEALTH, HEALTH));
        assert_eq!((s_new.xp[COMBAT], s_base.xp[COMBAT]), (130, 130));
        let worth = crate::hit_xp::foe_worth(HEALTH / c_new.div());
        assert_eq!(worth, 125);
        let (bonus_new, _) = kill_bonus_paid(&mut s_new, true, worth, DifficultyTier::Sheltered, None);
        assert_eq!(bonus_new, 12, "BASE Sheltered kill-XP bonus is 12");
        assert_eq!(s_new.xp[COMBAT], 142);

        // 5. 0 XP for hits on players (Sherif t3236u / PK-RULES-1).
        let mut pvp_taken = 192u32;
        let mut pvp_book = crate::hit_xp::HitXpBook::default();
        let pvp = shared::sim_step::step_strike(
            &mut pvp_taken,
            &mut pvp_book,
            &shared::sim_step::StrikeInput {
                reach: true,
                target_kind: crate::hit_xp::FoeKind::Player,
                strike_bonus: 0,
                pool_div: 1,
                cooldown_remaining: 0.0,
                day_hits_used: 0,
                day_hits_cap: crate::skill_xp::COMBAT_PAYING_HITS_PER_DAY,
                now: 1.0,
            },
        );
        assert!(pvp.hit && pvp.killed && pvp.damage_dealt == 8 && pvp_taken == HEALTH);
        assert_eq!((pvp.hit_xp_base, pvp.kill_bonus_base, pvp_book.foe_paid), (0, 0, 0));

        // 6. Death + reseat (predator lunges on Steady = 15 dmg/lunge; 14 lunges -> 200 clamped -> defeated).
        let (mut d_base, mut d_new) = (CombatState::default(), CombatState::default());
        let mut dead_new = false;
        for _ in 0..14 {
            let dead_base = base_predator_tick_plated(&mut d_base, LUNGE_SECS, true, true, DifficultyTier::Steady, false);
            dead_new = predator_tick_plated(&mut d_new, LUNGE_SECS, true, true, DifficultyTier::Steady, false);
            assert_eq!(dead_new, dead_base);
            assert_eq!(d_new.player_taken, d_base.player_taken);
            assert_eq!(d_new.lunge_timer, d_base.lunge_timer);
        }
        assert!(dead_new && d_new.player_taken == HEALTH);
        let mut p_reseat = SoftPresence { position: Vec3::new(-18.0, STAND_HEIGHT, -18.0), ..Default::default() };
        reseat_at(PlaceId::Heartwood, &mut d_new, &mut p_reseat);
        assert_eq!(d_new.player_taken, 0);
        assert_eq!(p_reseat.position, Vec3::new(HEARTWOOD_ENTRANCE[0], STAND_HEIGHT, HEARTWOOD_ENTRANCE[1]));

        // 8. Geared strikes vs the verbatim BASE body (gear strike bonus included).
        let blade = crate::forge::CraftedGear { items: vec![crate::forge::FORGED_BLADE.to_string()], equipped: Some(crate::forge::FORGED_BLADE.to_string()) };
        let mut plus3 = crate::loot_plus::LootPlusState::default();
        plus3.gear_temper.insert(crate::forge::FORGED_BLADE.to_string(), 3);
        let pick = shared::temper::NAMED_FINDS[1].name;
        let pick_find = FoundFinds { names: vec![pick], equipped: Some(pick), ..Default::default() };
        let geared_cases: [(&str, (Option<&FoundFinds>, Option<&crate::forge::CraftedGear>, Option<&crate::loot_plus::LootPlusState>), u32, u32, u32, u32); 3] = [
            // (label, gear, bonus, Sheltered div 2 taken, Sworn div 1 taken, hit XP)
            ("Forged Blade", (None, Some(&blade), None), 4, 24, 12, 15),
            ("Forged Blade Temper +3", (None, Some(&blade), Some(&plus3)), 7, 30, 15, 19),
            ("Steady Climate Pick (Kept)", (Some(&pick_find), None, None), 1, 18, 9, 12),
        ];
        for (label, gear, bonus, taken2, taken1, xp) in geared_cases {
            assert_eq!(crate::gear_power::active_strike_bonus_with_plus(gear.0, gear.1, gear.2), bonus, "{label} bonus");
            for (div, taken) in [(2u32, taken2), (1u32, taken1)] {
                let (mut cb, mut sb) = (CombatState { pool_div: div, ..Default::default() }, SkillXp::default());
                let (mut cn, mut sn) = (CombatState { pool_div: div, ..Default::default() }, SkillXp::default());
                let rb = base_land_hit_geared(&mut cb, &mut sb, true, DifficultyTier::Sheltered, None, gear);
                let rn = land_hit_geared(&mut cn, &mut sn, true, DifficultyTier::Sheltered, None, gear);
                assert_eq!(rn, rb, "{label} div {div}");
                assert_eq!((cb.predator_taken, sb.xp[COMBAT], sb.combat_day_hits), (cn.predator_taken, sn.xp[COMBAT], sn.combat_day_hits), "{label} div {div}");
                assert_eq!((cn.predator_taken, sn.xp[COMBAT], sn.combat_day_hits), (taken, xp, 1), "{label} div {div} pinned");
                assert_eq!(cn.predator_taken, (HIT + bonus) * div, "{label} swing = (HIT + bonus) * div");
            }
        }
        // Geared out-of-range refusal stays atomic.
        let (mut cb, mut sb) = (CombatState { pool_div: 2, ..Default::default() }, SkillXp::default());
        let (mut cn, mut sn) = (CombatState { pool_div: 2, ..Default::default() }, SkillXp::default());
        let gear = (None, Some(&blade), Some(&plus3));
        assert_eq!(base_land_hit_geared(&mut cb, &mut sb, false, DifficultyTier::Sheltered, None, gear), land_hit_geared(&mut cn, &mut sn, false, DifficultyTier::Sheltered, None, gear));
        assert_eq!((cn.predator_taken, sn.xp[COMBAT], sn.combat_day_hits), (0, 0, 0));

        // 7. STRIKE_OVER_PROMPT unchanged.
        assert!(STRIKE_OVER_PROMPT && !prompts_block(true, true) && prompts_block(true, false));
    }

    // SIM-SHARED-1 r3: byte-verbatim BASE copies from 1326d6ac, kept in their own
    // module so their helper calls reach the BASE helpers and no other test is shadowed.
    #[cfg(test)]
    mod ss1_base_combat {
        use crate::combat_core::*;
        use crate::difficulty::{DAMAGE_HARD_MAX_PCT, UNBROKEN_DAMAGE_PCT};
        pub fn plate_hit(hit: u32) -> u32 { (hit * 70 + 50) / 100 }
        pub fn ground_shot_connects(grounded: bool) -> bool {
            grounded
        }
        pub fn tell_visible(lunge_timer: f32, reach: bool) -> bool {
            reach && lunge_timer >= LUNGE_SECS - LUNGE_TELL_SECS
        }
        pub fn fight_present(place: PlaceId) -> bool { place == PlaceId::Heartwood || place == PlaceId::Sanctuary }
        pub fn fight_home(place: PlaceId) -> [f32; 2] { if place == PlaceId::Sanctuary { STAVEHOLD_FIGHT_HOME } else { PREDATOR_HOME } }
        pub fn plate_arm(combat: &mut CombatState, reach: bool, shell: bool) -> bool {
            let arm = shell && (tell_visible(combat.lunge_timer, reach) || combat.droid_tell) && !combat.plate_armed && combat.plate_secs <= 0.0;
            if arm { (combat.plate_secs, combat.plate_armed) = (PLATE_SECS, true); }
            arm
        }
        pub fn wall_raise(combat: &mut CombatState, at: [f32; 2]) -> bool {
            let arm = combat.droid_tell && !combat.wall_armed && combat.wall_secs <= 0.0;
            if arm { (combat.wall_secs, combat.wall_armed, combat.wall_at) = (WALL_SECS, true, at); }
            arm
        }
        pub fn in_reach(place: PlaceId, combat: &CombatState, x: f32, z: f32) -> bool {
            let d = Vec2::new(x, z).distance(Vec2::from_array(fight_home(place)));
            fight_present(place) && combat.predator_taken < HEALTH && d <= REACH
        }
        pub fn facing_ok(body_fwd: Option<Vec3>, player: Vec3, target: [f32; 2]) -> bool {
            let to = Vec2::new(target[0] - player.x, target[1] - player.z);
            body_fwd.is_none_or(|f| to.length() <= 0.1 || Vec2::new(f.x, f.z).normalize_or_zero().dot(to.normalize()) >= 0.5)
        }
        pub const fn kill_bonus_xp(worth: u32) -> u32 { worth / KILL_XP_DEN }
        pub fn respawn_step(elapsed: f32, dt: f32, down: bool) -> (f32, bool) {
            if !down {
                return (0.0, false);
            }
            if dt <= 0.0 {
                return (elapsed, false);
            }
            let elapsed = elapsed + dt;
            if elapsed >= PREDATOR_RESPAWN_SECS {
                (0.0, true)
            } else {
                (elapsed, false)
            }
        }
        pub fn predator_tick_plated(combat: &mut CombatState, dt: f32, reach: bool, grounded: bool, tier: DifficultyTier, plate: bool) -> bool {
            combat.lunge_timer = if reach { combat.lunge_timer + dt.max(0.0) } else { 0.0 };
            combat.plate_armed &= reach && combat.lunge_timer < LUNGE_SECS;
            while combat.lunge_timer >= LUNGE_SECS {
                combat.lunge_timer -= LUNGE_SECS;
                if ground_shot_connects(grounded) {
                    let hit = enemy_hit(tier, LUNGE_HIT);
                    combat.player_taken = combat.player_taken.saturating_add(if plate { plate_hit(hit) } else { hit }).min(HEALTH);
                }
            }
            combat.player_taken >= HEALTH
        }
        pub fn reseat_at(place: PlaceId, combat: &mut CombatState, presence: &mut SoftPresence) {
            let [x, z] = if place == PlaceId::Sanctuary { STAVEHOLD_GATE_SPOT } else { HEARTWOOD_ENTRANCE };
            (presence.position, presence.velocity) = (Vec3::new(x, STAND_HEIGHT, z), Vec3::ZERO);
            presence.grounded = true;
            (combat.player_taken, combat.lunge_timer, combat.plate_secs, combat.plate_armed) = (0, 0.0, 0.0, false);
            (combat.wall_secs, combat.wall_armed) = (0.0, false); // BULWARK-WALL-TIP-1: defeat drops the Wall as it drops Plate
        }
        pub const fn enemy_hit(tier: DifficultyTier, base: u32) -> u32 {
            let DifficultyTier::Unbroken = tier else { return base };
            let pct = if UNBROKEN_DAMAGE_PCT < DAMAGE_HARD_MAX_PCT { UNBROKEN_DAMAGE_PCT } else { DAMAGE_HARD_MAX_PCT };
            let (hit, cap) = ((base * (100 + pct) + 50) / 100, (base * 125 + 50) / 100);
            if hit < cap { hit } else { cap }
        }
    }

    use ss1_base_combat::{
        plate_hit as base_plate_hit,
        ground_shot_connects as base_ground_shot_connects,
        tell_visible as base_tell_visible,
        fight_present as base_fight_present,
        fight_home as base_fight_home,
        plate_arm as base_plate_arm,
        wall_raise as base_wall_raise,
        in_reach as base_in_reach,
        facing_ok as base_facing_ok,
        kill_bonus_xp as base_kill_bonus_xp,
        respawn_step as base_respawn_step,
        predator_tick_plated as base_predator_tick_plated,
        reseat_at as base_reseat_at,
        enemy_hit as base_enemy_hit,
    };

    #[test]
    fn sim_shared_1_golden_predator_tick_plated_verbatim_base() {
        // (label, start taken, start timer, armed, dt, reach, grounded, tier, plate,
        //  expected defeated, expected taken, expected timer, expected armed)
        let cases = [
            ("plated lunge", 0, 1.0, true, 0.5, true, true, DifficultyTier::Steady, true, false, 11, 0.0, false),
            ("unplated lunge", 0, 1.0, true, 0.5, true, true, DifficultyTier::Steady, false, false, 15, 0.0, false),
            ("before lunge", 0, 0.25, true, 0.5, true, true, DifficultyTier::Steady, false, false, 0, 0.75, true),
            ("out of reach", 30, 1.0, true, 0.5, false, true, DifficultyTier::Steady, false, false, 30, 0.0, false),
            ("airborne dodge", 30, 1.0, false, 0.5, true, false, DifficultyTier::Steady, false, false, 30, 0.0, false),
            ("negative dt", 30, 0.5, true, -0.5, true, true, DifficultyTier::Steady, false, false, 30, 0.5, true),
            ("double plated lunge", 0, 0.0, true, 3.0, true, true, DifficultyTier::Steady, true, false, 22, 0.0, false),
            ("unbroken unplated", 0, 1.0, false, 0.5, true, true, DifficultyTier::Unbroken, false, false, 17, 0.0, false),
            ("unbroken plated", 0, 1.0, false, 0.5, true, true, DifficultyTier::Unbroken, true, false, 12, 0.0, false),
            ("death", 190, 1.0, true, 0.5, true, true, DifficultyTier::Steady, false, true, 200, 0.0, false),
            ("plated death", 190, 1.0, true, 0.5, true, true, DifficultyTier::Steady, true, true, 200, 0.0, false),
        ];
        for (label, taken, timer, armed, dt, reach, grounded, tier, plate, want_dead, want_taken, want_timer, want_armed) in cases {
            let init = || CombatState { player_taken: taken, lunge_timer: timer, plate_armed: armed, ..Default::default() };
            let (mut cb, mut ch) = (init(), init());
            let rb = base_predator_tick_plated(&mut cb, dt, reach, grounded, tier, plate);
            let rh = predator_tick_plated(&mut ch, dt, reach, grounded, tier, plate);
            assert_eq!(format!("{:?}", ch), format!("{:?}", cb), "{label}");
            assert_eq!(rh, rb, "{label}");
            assert_eq!((rh, ch.player_taken, ch.lunge_timer, ch.plate_armed), (want_dead, want_taken, want_timer, want_armed), "{label}");
        }
        assert!(base_ground_shot_connects(true) && !base_ground_shot_connects(false));
    }

    #[test]
    fn sim_shared_1_golden_reseat_at_verbatim_base() {
        for (place, want) in [
            (PlaceId::Heartwood, Vec3::new(0.0, 0.9, 6.0)),
            (PlaceId::Sanctuary, Vec3::new(0.0, 0.9, -11.0)),
        ] {
            let combat = || CombatState {
                player_taken: 200,
                predator_taken: 48,
                lunge_timer: 1.25,
                plate_secs: 2.0,
                plate_armed: true,
                wall_secs: 3.0,
                wall_armed: true,
                wall_at: [1.0, 2.0],
                strikes: 7,
                ..Default::default()
            };
            let presence = || SoftPresence { position: Vec3::new(-18.0, 2.0, -18.0), velocity: Vec3::new(1.0, 2.0, 3.0), grounded: false, prev_tick: None, curr_tick: Some(Vec3::new(-18.0, 2.0, -18.0)) };
            let (mut cb, mut ch) = (combat(), combat());
            let (mut pb, mut ph) = (presence(), presence());
            base_reseat_at(place, &mut cb, &mut pb);
            reseat_at(place, &mut ch, &mut ph);
            assert_eq!(format!("{:?}", ch), format!("{:?}", cb), "{place:?}");
            assert_eq!(format!("{:?}", ph), format!("{:?}", pb), "{place:?}");
            assert_eq!((ph.position, ph.velocity, ph.grounded), (want, Vec3::ZERO, true), "{place:?}");
            assert_eq!((ch.player_taken, ch.lunge_timer, ch.plate_secs, ch.plate_armed), (0, 0.0, 0.0, false));
            assert_eq!((ch.wall_secs, ch.wall_armed), (0.0, false));
            assert_eq!((ch.predator_taken, ch.strikes, ch.wall_at), (48, 7, [1.0, 2.0]), "other combat fields stay");
        }
    }

    #[test]
    fn sim_shared_1_golden_combat_helpers_verbatim_base() {
        for (hit, want) in [(0, 0), (15, 11), (17, 12), (100, 70)] {
            assert_eq!(base_plate_hit(hit), plate_hit(hit));
            assert_eq!(plate_hit(hit), want, "plate_hit {hit}");
        }

        // (label, lunge timer, droid tell, armed, plate secs, reach, shell, want armed result, want secs, want armed)
        for (label, timer, droid, armed, secs, reach, shell, want) in [
            ("tell arms plate", 1.25, false, false, 0.0, true, true, (true, 3.0, true)),
            ("no shell", 1.25, false, false, 0.0, true, false, (false, 0.0, false)),
            ("before tell", 0.5, false, false, 0.0, true, true, (false, 0.0, false)),
            ("out of reach", 1.25, false, false, 0.0, false, true, (false, 0.0, false)),
            ("droid tell arms plate", 0.0, true, false, 0.0, false, true, (true, 3.0, true)),
            ("plate still active", 1.25, false, false, 1.5, true, true, (false, 1.5, false)),
            ("already armed", 1.25, false, true, 0.0, true, true, (false, 0.0, true)),
        ] {
            let init = || CombatState { lunge_timer: timer, droid_tell: droid, plate_armed: armed, plate_secs: secs, ..Default::default() };
            let (mut cb, mut ch) = (init(), init());
            let (rb, rh) = (base_plate_arm(&mut cb, reach, shell), plate_arm(&mut ch, reach, shell));
            assert_eq!(format!("{:?}", ch), format!("{:?}", cb), "plate_arm {label}");
            assert_eq!(rb, rh, "plate_arm {label}");
            assert_eq!((rh, ch.plate_secs, ch.plate_armed), want, "plate_arm {label}");
        }

        for (label, droid, armed, secs, want) in [
            ("droid tell raises wall", true, false, 0.0, (true, 4.0, true, [2.0, -3.0])),
            ("no droid tell", false, false, 0.0, (false, 0.0, false, [0.0, 0.0])),
            ("wall still standing", true, false, 1.0, (false, 1.0, false, [0.0, 0.0])),
            ("already armed", true, true, 0.0, (false, 0.0, true, [0.0, 0.0])),
        ] {
            let init = || CombatState { droid_tell: droid, wall_armed: armed, wall_secs: secs, ..Default::default() };
            let (mut cb, mut ch) = (init(), init());
            let (rb, rh) = (base_wall_raise(&mut cb, [2.0, -3.0]), wall_raise(&mut ch, [2.0, -3.0]));
            assert_eq!(format!("{:?}", ch), format!("{:?}", cb), "wall_raise {label}");
            assert_eq!(rb, rh, "wall_raise {label}");
            assert_eq!((rh, ch.wall_secs, ch.wall_armed, ch.wall_at), want, "wall_raise {label}");
        }

        for (place, taken, x, z, want) in [
            (PlaceId::Heartwood, 0, -18.0, -18.0, true),
            (PlaceId::Heartwood, 199, -16.0, -18.0, true),
            (PlaceId::Heartwood, 0, -15.0, -18.0, false),
            (PlaceId::Heartwood, 200, -18.0, -18.0, false),
            (PlaceId::Sanctuary, 0, 0.0, -15.0, true),
            (PlaceId::Sanctuary, 0, 3.0, -17.0, false),
            (PlaceId::Depths, 0, -18.0, -18.0, false),
        ] {
            let c = CombatState { predator_taken: taken, ..Default::default() };
            assert_eq!(base_in_reach(place, &c, x, z), in_reach(place, &c, x, z));
            assert_eq!(in_reach(place, &c, x, z), want, "in_reach {place:?} {taken} {x} {z}");
        }

        for (fwd, target, want) in [
            (None, [0.0, -2.0], true),
            (Some(Vec3::Z), [0.0, 2.0], true),
            (Some(Vec3::Z), [0.0, -2.0], false),
            (Some(Vec3::Z), [2.0, 0.0], false),
            (Some(Vec3::Z), [0.0, -0.05], true),
            (Some(Vec3::ZERO), [0.0, 2.0], false),
        ] {
            assert_eq!(base_facing_ok(fwd, Vec3::ZERO, target), facing_ok(fwd, Vec3::ZERO, target));
            assert_eq!(facing_ok(fwd, Vec3::ZERO, target), want, "facing_ok {fwd:?} {target:?}");
        }

        for (worth, want) in [(0, 0), (9, 0), (125, 12), (250, 25)] {
            assert_eq!(base_kill_bonus_xp(worth), kill_bonus_xp(worth));
            assert_eq!(kill_bonus_xp(worth), want, "kill_bonus_xp {worth}");
        }

        for (elapsed, dt, down, want) in [
            (5.0, 1.0, true, (6.0, false)),
            (5.0, 0.0, true, (5.0, false)),
            (5.0, -1.0, true, (5.0, false)),
            (29.0, 1.0, true, (0.0, true)),
            (29.5, 2.0, true, (0.0, true)),
            (5.0, 1.0, false, (0.0, false)),
            (5.0, 0.0, false, (0.0, false)),
        ] {
            assert_eq!(base_respawn_step(elapsed, dt, down), respawn_step(elapsed, dt, down));
            assert_eq!(respawn_step(elapsed, dt, down), want, "respawn_step {elapsed} {dt} {down}");
        }

        // The copied BASE helpers agree with the unchanged client helpers.
        for (tier, want) in [(DifficultyTier::Steady, 15), (DifficultyTier::Unbroken, 17)] {
            assert_eq!(base_enemy_hit(tier, LUNGE_HIT), want);
            assert_eq!(enemy_hit(tier, LUNGE_HIT), want);
        }
        assert!(base_tell_visible(1.25, true) && !base_tell_visible(0.5, true));
        assert_eq!(base_fight_home(PlaceId::Sanctuary), [0.0, -17.0]);
        assert!(base_fight_present(PlaceId::Heartwood) && !base_fight_present(PlaceId::Depths));
    }
}
