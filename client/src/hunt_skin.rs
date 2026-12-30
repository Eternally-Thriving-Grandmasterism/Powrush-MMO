//! HUNT-SKIN-1 — every kill pays a common material, the WoW way. A Prowler kill leaves its body where it fell for BODY_SECS: hold E
//! on it to skin it for 1 Hide (the new Skinning skill). A Threshold Sentry kill drops 1 Scrap (Sherif t3251u "3c"): E takes it, or
//! walk over it. Both float FIND-PICKUP-1's world label (find_label.rs WorldMark) and keep its one-owner E rule: a glow in reach, any
//! other Use that owns E here, or a find gem in reach keeps E. The satchel holds up to MATERIAL_CAP of each. Hide and Scrap are plain
//! words for the coming ORE-VEIN-1 and FORGE-1 cards (bar + hide makes the first smithed tier; scrap builds the first droid).

use bevy::prelude::*;
use shared::economy_intent::{
    apply_intent, EconomyIntent, EconomyState, IntentEffect, MaterialBag, PowerCellRollOutcome,
    PowerCellSource,
};

use crate::combat_core::{foe_name, play_find, CombatState, Predator, HEALTH};
use crate::droid::{DroidState, DROID_HOME};
use crate::fight_end::{drop_spot, just_defeated, DROP_GROW, PICKUP_RADIUS, TAKE_REACH};
use crate::find_label::{MarkVerb, WorldMark};
use crate::first_harvest_epiphany::FirstHarvestEpiphany;
use crate::hex_travel::HexTravelState;
use crate::human_presence::SoftPresence;
use crate::input::PlayerInput;
use crate::mercy_harvest_nodes::NearbyMercyNode;
use crate::skill_xp::{SkillXp, SKINNING};

/// How long a fallen Prowler's body lies, in seconds (under the 30 s respawn, so the body is gone before its rise tell).
pub const BODY_SECS: f32 = 20.0;
/// How long E is held to skin a body (a deliberate hold; a glow's tend is 0.42 s).
pub const SKIN_SECS: f32 = 1.2;
/// How long a Sentry's scrap lies, in seconds (under the Sentry's 30 s respawn).
pub const SCRAP_SECS: f32 = 25.0;
/// The most of each material the satchel holds (the councils' cap: room for the first forge recipes, not a hoard).
pub const MATERIAL_CAP: u32 = 50;
/// One skin gives this much Hide; one Sentry kill drops this much Scrap.
pub const HIDE_PER_SKIN: u32 = 1;
pub const SCRAP_PER_KILL: u32 = 1;
/// Skinning XP for one skin (playtest placeholder, like XP_PER_TEND).
pub const XP_PER_SKIN: u32 = 15;
/// Plain names first (Sherif's veto): the materials, as the label, the satchel and the added line say them.
pub const HIDE: &str = "Hide";
pub const SCRAP: &str = "Scrap";
pub const BANDAGE: &str = "Bandage";
pub const POWER_CELL: &str = "Power Cell";
/// Seconds the added line shows.
pub const ADDED_SECS: f64 = 3.0;
/// Where the body lies: its centre this high over the ground, turned on its side.
pub const BODY_Y: f32 = 0.35;
/// The scrap piece: a small steel-blue block on the ground.
pub const SCRAP_SIZE: Vec3 = Vec3::new(0.34, 0.16, 0.26);
/// The body lies in royal purple, the defeat beat's own colour (fight_end.rs DEFEAT_PURPLE), so it reads as the fallen foe in
/// every Place; the scrap is a vivid steel blue. Vivid, never brown or beige (the regal palette).
pub const BODY_COLOR: [f32; 3] = crate::fight_end::DEFEAT_PURPLE;
pub const SCRAP_COLOR: [f32; 3] = [0.16, 0.62, 0.96];

/// Metres above the body or scrap that the label sits.
pub const BODY_LIFT: f32 = 0.9;
pub const SCRAP_LIFT: f32 = 0.5;

/// Cap-full toast (Sherif 2026-12-18: "Inventory" + "Inventory full", 2 words, 14 chars).
pub const INVENTORY_FULL: &str = "Inventory full";
/// "Hide added" / "Scrap added" (2 words).
pub fn added_line(name: &str) -> String { format!("{name} added") }
/// The added line is a reward moment, so a clean HUD shows it (hud_presets::pulse_passes_clean_hide).
pub fn pulse_line_is_added(line: &str) -> bool { [HIDE, SCRAP, crate::ore_vein::ORE, POWER_CELL].iter().any(|n| line == added_line(n)) }

/// The satchel's materials. Saved (local_session_persist.rs).
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Materials { pub hide: u32, pub scrap: u32, pub ore: u32, pub bandages: u32, pub cells: u32 }

/// POWER-CELL-1 (retired): legacy Heartwood Threshold Sentry kill counter kept for save compatibility.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ThresholdSentryKills { pub count: u32 }

/// POWER-CELL-2: saved counter-hash roll state for Power Cell drops.
/// ordinal rises on every eligible kill (never saturates); dry_kills is hidden pity (0..=8).
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct PowerCellRollState {
    pub ordinal: u64,
    pub dry_kills: u32,
}

/// POWER-CELL-2: apply one allowlisted eligible-foe Power Cell roll through shared economy intents.
/// Updates ordinal, dry_kills, and Materials.cells atomically on every roll (hit, miss, or cap refusal).
pub fn roll_power_cell_drop(
    materials: &mut Materials,
    rolls: &mut PowerCellRollState,
    source: PowerCellSource,
    world_seed: u64,
) -> PowerCellRollOutcome {
    let state = EconomyState {
        materials: MaterialBag {
            hide: materials.hide,
            scrap: materials.scrap,
            ore: materials.ore,
            bandages: materials.bandages,
            cells: materials.cells,
        },
        power_cell_roll_ordinal: rolls.ordinal,
        power_cell_dry_kills: rolls.dry_kills,
        ..EconomyState::default()
    };
    let Ok(applied) = apply_intent(&state, &EconomyIntent::RollPowerCellDrop { source, world_seed }) else {
        return PowerCellRollOutcome::Missed;
    };
    rolls.ordinal = applied.state.power_cell_roll_ordinal;
    rolls.dry_kills = applied.state.power_cell_dry_kills;
    materials.cells = applied.state.materials.cells;
    match applied.effect {
        IntentEffect::PowerCellRolled { outcome, .. } => outcome,
        _ => PowerCellRollOutcome::Missed,
    }
}

/// The unified Inventory MATERIALS line: only shows non-zero materials ("Hide 3 · Scrap 1 · Ore 2 · Bandage 1").
pub fn materials_line(m: &Materials) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    if m.hide > 0 { parts.push(format!("{HIDE} {}", m.hide)); }
    if m.scrap > 0 { parts.push(format!("{SCRAP} {}", m.scrap)); }
    if m.ore > 0 { parts.push(format!("{} {}", crate::ore_vein::ORE, m.ore)); }
    if m.bandages > 0 { parts.push(format!("{BANDAGE} {}", m.bandages)); }
    if m.cells > 0 { parts.push(format!("{POWER_CELL} {}", m.cells)); }
    (!parts.is_empty()).then(|| parts.join(" · "))
}

/// A save's Hide and Scrap (`None` = an older save: 0), held to MATERIAL_CAP.
pub fn loaded_materials(hide: Option<u32>, scrap: Option<u32>) -> Materials {
    loaded_materials_with_ore(hide, scrap, None)
}

/// ORE-VEIN-1: a save's Hide, Scrap and Ore (`None` = an older save: 0), each held to MATERIAL_CAP.
pub fn loaded_materials_with_ore(hide: Option<u32>, scrap: Option<u32>, ore: Option<u32>) -> Materials {
    loaded_materials_full(hide, scrap, ore, None)
}

/// SALVAGE-1: a save's Hide, Scrap, Ore and Bandages (`None` = an older save: 0), each held to MATERIAL_CAP.
pub fn loaded_materials_full(hide: Option<u32>, scrap: Option<u32>, ore: Option<u32>, bandages: Option<u32>) -> Materials {
    loaded_materials_with_cells(hide, scrap, ore, bandages, None)
}

/// POWER-CELL-1: a save's Hide, Scrap, Ore, Bandages and Power Cells (`None` = an older save: 0), each held to MATERIAL_CAP.
pub fn loaded_materials_with_cells(
    hide: Option<u32>,
    scrap: Option<u32>,
    ore: Option<u32>,
    bandages: Option<u32>,
    cells: Option<u32>,
) -> Materials {
    Materials {
        hide: hide.unwrap_or(0).min(MATERIAL_CAP),
        scrap: scrap.unwrap_or(0).min(MATERIAL_CAP),
        ore: ore.unwrap_or(0).min(MATERIAL_CAP),
        bandages: bandages.unwrap_or(0).min(MATERIAL_CAP),
        cells: cells.unwrap_or(0).min(MATERIAL_CAP),
    }
}

/// Adds n up to MATERIAL_CAP; false (nothing added) when it is already full.
pub fn add_capped(have: &mut u32, n: u32) -> bool {
    if *have >= MATERIAL_CAP { return false; }
    *have = have.saturating_add(n).min(MATERIAL_CAP);
    true
}

/// A fallen Prowler's body; skin is how long E has been held on it.
#[derive(Component, Debug, Default)]
pub struct Carcass { pub skin: f32 }
/// A Sentry's scrap on the ground.
#[derive(Component, Debug)]
pub struct ScrapDrop;

/// E belongs to a body or scrap: it has grown in, the player is within the one E reach, there is room for it, and nothing else owns E.
pub fn hunt_gets_e(dist: f32, age: f32, room: bool, owned_elsewhere: bool) -> bool { age >= DROP_GROW && dist <= TAKE_REACH && room && !owned_elsewhere }
/// True when a player tries to take a carcass or scrap whose material is already at MATERIAL_CAP.
pub fn hunt_hits_cap(dist: f32, age: f32, room: bool, owned_elsewhere: bool, tried: bool) -> bool { age >= DROP_GROW && dist <= TAKE_REACH && !room && !owned_elsewhere && tried }

/// One frame of the skin hold: the new progress and whether the skin is done. Letting go, or E not being the body's, starts over.
pub fn skin_step(progress: f32, held: bool, claimed: bool, dt: f32) -> (f32, bool) {
    if !(held && claimed) { return (0.0, false); }
    let p = progress + dt;
    if p >= SKIN_SECS { (0.0, true) } else { (p, false) }
}

/// The body's material: royal purple, a soft glow so it reads in shade.
pub fn body_material() -> StandardMaterial {
    let [r, g, b] = BODY_COLOR;
    StandardMaterial { base_color: Color::srgb(r, g, b), emissive: LinearRgba::rgb(r * 0.4, g * 0.4, b * 0.4), perceptual_roughness: 0.6, ..default() }
}
/// The scrap's material: vivid steel blue metal.
pub fn scrap_material() -> StandardMaterial {
    let [r, g, b] = SCRAP_COLOR;
    StandardMaterial { base_color: Color::srgb(r, g, b), emissive: LinearRgba::rgb(r * 0.5, g * 0.5, b * 0.5), metallic: 0.7, perceptual_roughness: 0.35, ..default() }
}

type Assets3d<'w> = (Option<ResMut<'w, Assets<Mesh>>>, Option<ResMut<'w, Assets<StandardMaterial>>>);
type Foes<'w> = (Option<Res<'w, CombatState>>, Option<Res<'w, DroidState>>);
type Here<'w> = (Option<Res<'w, HexTravelState>>, Option<Res<'w, SoftPresence>>);
type CellDrop<'w> = (
    Option<ResMut<'w, Materials>>,
    Option<ResMut<'w, PowerCellRollState>>,
    Option<ResMut<'w, FirstHarvestEpiphany>>,
    Option<Res<'w, Time>>,
    Sound<'w>,
);

/// The frame the Prowler goes down its body lies where it stood; the frame the Sentry goes down its scrap lands a step past its home.
/// A newer body or scrap replaces an older one.
fn spawn_hunt_drops(
    mut cmd: Commands,
    ((combat, droid), (travel, presence)): (Foes, Here),
    mut last: Local<(u32, u32)>,
    foe: Query<(&Transform, Option<&Mesh3d>), With<Predator>>,
    old: HuntMarks,
    (meshes, mats): Assets3d,
    (mut materials, mut cell_rolls, mut epi, time, (assets, mute)): CellDrop,
) {
    let Some(travel) = travel else { return };
    let place = travel.current;
    let (mut meshes, mut mats) = (meshes, mats);
    if let Some(c) = combat.as_ref() {
        let before = std::mem::replace(&mut last.0, c.predator_taken);
        if just_defeated(before, c.predator_taken) {
            if let Ok((at, body)) = foe.single() {
                for (e, carcass) in &old { if carcass { cmd.entity(e).despawn(); } }
                let rot = at.rotation * Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
                let mut e = cmd.spawn((
                    Carcass::default(),
                    crate::human_presence::CamSeeThrough, // FIND-PICKUP-2's marker: a body never pulls the camera
                    WorldMark { place, age: 0.0, name: foe_name(place), verb: MarkVerb::Skin, lift: BODY_LIFT, claimed: false },
                    Name::new("Carcass"),
                    Transform { translation: Vec3::new(at.translation.x, BODY_Y, at.translation.z), rotation: rot, scale: at.scale },
                    Visibility::Visible,
                ));
                if let (Some(body), Some(m)) = (body, mats.as_mut()) {
                    e.insert((body.clone(), MeshMaterial3d(m.add(body_material()))));
                }
            }
        }
    }
    if let Some(d) = droid.as_ref() {
        let before = std::mem::replace(&mut last.1, d.taken);
        if just_defeated(before, d.taken) && crate::combat_core::predator_present(place) {
            for (e, carcass) in &old { if !carcass { cmd.entity(e).despawn(); } }
            let home = Vec2::new(DROID_HOME[0], DROID_HOME[1]);
            let player = presence.as_ref().map_or(home, |p| p.position.xz());
            let Vec2 { x, y: z } = drop_spot(home, player);
            let mut e = cmd.spawn((
                ScrapDrop,
                crate::human_presence::CamSeeThrough,
                WorldMark { place, age: 0.0, name: SCRAP, verb: MarkVerb::Take, lift: SCRAP_LIFT, claimed: false },
                Name::new("ScrapDrop"),
                Transform::from_xyz(x, SCRAP_SIZE.y / 2.0, z).with_rotation(Quat::from_rotation_y(0.6)).with_scale(Vec3::ZERO),
                Visibility::Visible,
            ));
            if let (Some(me), Some(m)) = (meshes.as_mut(), mats.as_mut()) {
                e.insert((Mesh3d(me.add(Cuboid::from_size(SCRAP_SIZE))), MeshMaterial3d(m.add(scrap_material()))));
            }
            if let (Some(m), Some(r)) = (materials.as_deref_mut(), cell_rolls.as_deref_mut()) {
                let now = time.as_deref().map_or(0.0, Time::elapsed_secs_f64);
                match roll_power_cell_drop(
                    m,
                    r,
                    PowerCellSource::ThresholdSentry,
                    shared::sim_tick::DEFAULT_WORLD_SEED,
                ) {
                    PowerCellRollOutcome::Dropped => {
                        if let Some(epi) = epi.as_mut() {
                            crate::combat_core::set_pulse(epi, added_line(POWER_CELL), now + ADDED_SECS);
                        }
                        play_find(&mut cmd, assets.as_deref(), mute.as_deref());
                    }
                    PowerCellRollOutcome::Missed => {}
                    PowerCellRollOutcome::CapRefused => {
                        if let Some(epi) = epi.as_mut() {
                            crate::combat_core::set_pulse(epi, INVENTORY_FULL.to_string(), now + ADDED_SECS);
                        }
                    }
                }
            }
        }
    }
}

/// ORE-VEIN-1: ore veins float the same WorldMark but are not hunt drops, so the hunt never ages or clears them.
/// UNBOUND-QUEST-1: Depths salvage caches are quest props too, and stay until the player leaves Depths.
type HuntRow<'a> = (Entity, &'a mut WorldMark, &'a mut Transform, Option<&'a mut Carcass>);
type HuntOnly = (Without<crate::ore_vein::OreVein>, Without<crate::forge::ForgeAnvil>, Without<crate::starting_quests::QuestGiver>, Without<crate::quest_unbound::UnboundSalvageCache>, Without<crate::cell_rack::CellRackRoot>);
type HuntMarks<'w, 's> = Query<'w, 's, (Entity, Has<Carcass>), (With<WorldMark>, HuntOnly)>;
type Gains<'w> = (Option<ResMut<'w, Materials>>, Option<ResMut<'w, SkillXp>>);
type Sound<'w> = (Option<Res<'w, AssetServer>>, Option<Res<'w, crate::local_settings::MasterMuteGain>>);

/// Ages bodies and scrap, hands E to the nearest one in reach when nothing else owns it, skins on a held E, takes scrap on an E tap
/// or by walking over it, and clears them when they time out, the Place changes, or the Sentry is back up.
pub(crate) fn tend_hunt(
    (mut cmd, time): (Commands, Res<Time>),
    ((travel, presence), droid): (Here, Option<Res<DroidState>>),
    (input, nearby): (Option<Res<PlayerInput>>, Option<Res<NearbyMercyNode>>),
    mut epi: Option<ResMut<FirstHarvestEpiphany>>,
    (mut materials, mut skills): Gains,
    (assets, mute): Sound,
    mut rows: Query<HuntRow, HuntOnly>,
) {
    let dt = time.delta_secs();
    let now = time.elapsed_secs_f64();
    let here = presence.as_ref().map(|p| p.position.xz());
    // One owner for E: a glow in reach, any other Use that owns E here, or a find gem that can be taken keeps it.
    let owned = nearby.is_some_and(|n| n.in_range) || epi.as_ref().is_some_and(|e| e.use_owned_elsewhere() || e.find_claims_e);
    let take = epi.as_ref().is_some_and(|e| e.hunt_take);
    let held = input.is_some_and(|i| i.interact_held);
    let sentry_up = droid.as_ref().is_some_and(|d| d.taken < HEALTH);
    let have = materials.as_deref().copied().unwrap_or_default();
    // The nearest one that could take E this frame.
    let mut best: Option<(Entity, f32)> = None;
    let mut cleared: Vec<Entity> = Vec::new();
    for (e, mut mark, t, carcass) in &mut rows {
        mark.age += dt;
        let moved = travel.as_ref().is_some_and(|tr| tr.current != mark.place);
        let gone = if carcass.is_some() { mark.age >= BODY_SECS } else { mark.age >= SCRAP_SECS || sentry_up };
        if gone || moved { cmd.entity(e).despawn(); cleared.push(e); continue; }
        let room = if carcass.is_some() { have.hide < MATERIAL_CAP } else { have.scrap < MATERIAL_CAP };
        let dist = here.map_or(f32::MAX, |p| t.translation.xz().distance(p));
        if hunt_gets_e(dist, mark.age, room, owned) && best.is_none_or(|(_, d)| dist < d) { best = Some((e, dist)); }
    }
    let mut added: Option<&'static str> = None;
    let mut hit_cap = false;
    let mut level = None;
    for (e, mut mark, mut t, carcass) in &mut rows {
        if cleared.contains(&e) { continue; }
        let claimed = best.is_some_and(|(b, _)| b == e);
        if mark.claimed != claimed { mark.claimed = claimed; }
        let dist = here.map_or(f32::MAX, |p| t.translation.xz().distance(p));
        let grow = (mark.age / DROP_GROW).clamp(0.0, 1.0);
        match carcass {
            Some(mut c) => {
                if hunt_hits_cap(dist, mark.age, have.hide < MATERIAL_CAP, owned, held || take) {
                    hit_cap = true;
                }
                let (p, done) = skin_step(c.skin, held, claimed, dt);
                c.skin = p;
                if done {
                    if let Some(m) = materials.as_mut() { add_capped(&mut m.hide, HIDE_PER_SKIN); }
                    level = skills.as_mut().and_then(|s| s.gain(SKINNING, XP_PER_SKIN));
                    added = Some(HIDE);
                    cmd.entity(e).despawn();
                    continue;
                }
                // The body flattens as the skin goes on.
                t.scale.x = 1.0 - 0.4 * (c.skin / SKIN_SECS);
            }
            None => {
                let at_foot = dist <= PICKUP_RADIUS;
                if hunt_hits_cap(dist, mark.age, have.scrap < MATERIAL_CAP, owned, held || take || at_foot) {
                    hit_cap = true;
                }
                let walk = at_foot && mark.age >= DROP_GROW && have.scrap < MATERIAL_CAP;
                if claimed && take || walk {
                    if let Some(m) = materials.as_mut() { add_capped(&mut m.scrap, SCRAP_PER_KILL); }
                    added = Some(SCRAP);
                    cmd.entity(e).despawn();
                    continue;
                }
                t.scale = Vec3::splat(grow);
            }
        }
    }
    if let Some(epi) = epi.as_mut() {
        if let Some(name) = added {
            // The added line always shows (a clean HUD lets it through, as it does "Found {name}"); a level-up is the toast's.
            crate::combat_core::set_pulse(epi, added_line(name), now + ADDED_SECS);
            play_find(&mut cmd, assets.as_deref(), mute.as_deref());
            if let Some(l) = level { crate::level_up::push_level_up(&mut cmd, SKINNING, l); }
        } else if hit_cap && (epi.pulse_line != INVENTORY_FULL || now >= epi.pulse_until) {
            // INV-UNIFIED-1: cap-full toast ("Inventory full") when Hide or Scrap is at MATERIAL_CAP.
            crate::combat_core::set_pulse(epi, INVENTORY_FULL.to_string(), now + ADDED_SECS);
        }
        let claims = best.is_some() && added.is_none();
        if epi.hunt_claims_e != claims { epi.hunt_claims_e = claims; }
        if epi.hunt_take { epi.hunt_take = false; }
    }
}

pub struct HuntSkinPlugin;
impl Plugin for HuntSkinPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Materials>().init_resource::<ThresholdSentryKills>().init_resource::<PowerCellRollState>().add_systems(
            Update,
            (spawn_hunt_drops, tend_hunt).chain()
                .after(crate::combat_core::combat_fire)
                .after(crate::fight_end::tend_loot_drop)
                .before(crate::first_harvest_epiphany::handle_interact_harvest)
                .before(crate::companion_bond::try_mount)
                .before(crate::living_practice_loop::soft_interact_harvest_credit),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::hex_travel::PlaceId;
    use crate::companion_bond::{try_mount, CompanionBond};
    use crate::find_label::skin_line;

    fn tick(app: &mut App, dt: f32) {
        let n = (dt / 0.1).ceil().max(1.0) as u32;
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f32(dt / n as f32)));
        for _ in 0..n { app.update(); }
    }
    fn hunt_app(place: PlaceId) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default())).init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<bevy::audio::AudioSource>()
            .insert_resource(CombatState::default())
            .insert_resource(DroidState::default())
            .insert_resource(HexTravelState { current: place })
            .insert_resource(SoftPresence { position: Vec3::new(0.0, 0.9, 40.0), ..Default::default() })
            .init_resource::<PlayerInput>().init_resource::<FirstHarvestEpiphany>().init_resource::<NearbyMercyNode>()
            .init_resource::<SkillXp>()
            .add_plugins(HuntSkinPlugin);
        crate::test_env::single_thread(&mut app);
        let mesh = app.world_mut().resource_mut::<Assets<Mesh>>().add(Cuboid::new(1.0, 0.6, 0.4));
        app.world_mut().spawn((Predator, Mesh3d(mesh), Transform::from_xyz(4.0, 0.8, -2.0)));
        tick(&mut app, 0.016);
        app
    }
    fn bodies(app: &mut App) -> usize { app.world_mut().query_filtered::<Entity, With<Carcass>>().iter(app.world()).count() }
    fn scraps(app: &mut App) -> usize { app.world_mut().query_filtered::<Entity, With<ScrapDrop>>().iter(app.world()).count() }
    fn mark<C: Component>(app: &mut App) -> (WorldMark, Vec3) {
        app.world_mut().query_filtered::<(&WorldMark, &Transform), With<C>>().single(app.world()).map(|(m, t)| (m.clone(), t.translation)).unwrap()
    }
    fn stand(app: &mut App, at: Vec3, d: f32) { app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(at.x, 0.9, at.z + d); }
    fn hold(app: &mut App, on: bool) { let mut i = app.world_mut().resource_mut::<PlayerInput>(); i.interact_held = on; }
    fn mats(app: &App) -> Materials { *app.world().resource::<Materials>() }
    fn pulse(app: &App) -> String { app.world().resource::<FirstHarvestEpiphany>().pulse_line.clone() }

    /// HS1-R1 — the numbers and words: plain names, the added line, "Hold E Skin" (UI-DOCTRINE-1: <=6 words, <=44 characters), the cap,
    /// E's owner rule, the skin hold that starts over when let go, a save's materials, the satchel line, and both lie times end before
    /// the foe's rise tell.
    #[test]
    fn hs1_r1_the_numbers_words_cap_and_hold() {
        assert_eq!((HIDE, SCRAP, added_line(HIDE).as_str(), added_line(SCRAP).as_str()), ("Hide", "Scrap", "Hide added", "Scrap added"));
        for line in [added_line(HIDE), added_line(SCRAP), added_line(POWER_CELL), skin_line("E"), crate::find_label::take_line("E"), materials_line(&Materials { hide: MATERIAL_CAP, scrap: MATERIAL_CAP, ore: 0, bandages: 0, cells: 0 }).unwrap()] {
            assert!(line.split_whitespace().count() <= 6 && line.chars().count() <= 44, "{line}");
        }
        assert_eq!(skin_line("E"), "Hold E Skin");
        assert!(crate::hud_presets::pulse_passes_clean_hide("Hide added") && crate::hud_presets::pulse_passes_clean_hide("Scrap added"), "a clean HUD shows the added line");
        assert!(pulse_line_is_added("Hide added") && !pulse_line_is_added("Hide") && pulse_line_is_added("Ore added") && !pulse_line_is_added("Ore"));
        assert_eq!(crate::skill_xp::SKILL_NAMES[SKINNING], "Skinning");
        assert_eq!(crate::skill_xp::level_up_line(SKINNING, 2), "Skinning · level 2");
        let mut h = MATERIAL_CAP - 1;
        assert!(add_capped(&mut h, 5) && h == MATERIAL_CAP, "a gain past the cap is held at the cap");
        assert!(!add_capped(&mut h, 1) && h == MATERIAL_CAP, "full: nothing added");
        assert!(hunt_gets_e(TAKE_REACH, DROP_GROW, true, false));
        assert!(!hunt_gets_e(TAKE_REACH + 0.01, 5.0, true, false) && !hunt_gets_e(1.0, DROP_GROW - 0.01, true, false));
        assert!(!hunt_gets_e(1.0, 5.0, false, false), "no room: not E's");
        assert!(!hunt_gets_e(1.0, 5.0, true, true), "E owned elsewhere: not E's");
        assert_eq!(skin_step(0.5, true, true, 0.2), (0.7, false));
        assert_eq!(skin_step(SKIN_SECS - 0.1, true, true, 0.2), (0.0, true));
        assert_eq!(skin_step(0.9, false, true, 0.2), (0.0, false), "let go: starts over");
        assert_eq!(skin_step(0.9, true, false, 0.2), (0.0, false), "not E's: starts over");
        assert_eq!(loaded_materials(None, None), Materials::default());
        assert_eq!(loaded_materials(Some(3), Some(MATERIAL_CAP + 9)), Materials { hide: 3, scrap: MATERIAL_CAP, ore: 0, bandages: 0, cells: 0 });
        assert_eq!(materials_line(&Materials::default()), None);
        assert_eq!(materials_line(&Materials { hide: 3, scrap: 1, ore: 0, bandages: 0, cells: 0 }).as_deref(), Some("Hide 3 \u{00b7} Scrap 1"));
        const RISE: f32 = crate::combat_core::PREDATOR_RESPAWN_SECS - crate::combat_core::PREDATOR_TELL_SECS;
        const { assert!(BODY_SECS < RISE) };
        const { assert!(SCRAP_SECS < RISE) };
    }

    /// HS1-N1 — with two bodies in reach E is the nearer one's, whichever lies first in the world.
    #[test]
    fn hs1_n1_e_is_the_nearer_bodys() {
        let mut app = hunt_app(PlaceId::Sanctuary);
        app.world_mut().resource_mut::<CombatState>().predator_taken = HEALTH;
        tick(&mut app, 0.5);
        let (m, at) = mark::<Carcass>(&mut app);
        let first = app.world_mut().query_filtered::<Entity, With<Carcass>>().single(app.world()).unwrap();
        let second = app.world_mut().spawn((m.clone(), Transform::from_translation(at + Vec3::new(0.0, 0.0, 2.0)), Carcass { skin: 0.0 })).id();
        for (d, want_first) in [(2.5, false), (-0.5, true)] {
            stand(&mut app, at, d);
            tick(&mut app, 0.016);
            let claimed = |app: &App, e: Entity| app.world().get::<WorldMark>(e).unwrap().claimed;
            assert_eq!((claimed(&app, first), claimed(&app, second)), (want_first, !want_first), "the nearer body owns E (stand {d})");
        }
    }

    /// HS1-C1 — the new colours are vivid (saturated and bright, not in the brown/beige/orange hues): the body is the defeat beat's
    /// royal purple, the scrap a steel blue, and the materials carry exactly those colours.
    #[test]
    fn hs1_c1_the_body_and_scrap_colours_are_vivid_not_brown() {
        fn hsv([r, g, b]: [f32; 3]) -> (f32, f32, f32) {
            let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
            let d = mx - mn;
            let h = if d == 0.0 { 0.0 } else if mx == r { 60.0 * (((g - b) / d).rem_euclid(6.0)) } else if mx == g { 60.0 * ((b - r) / d + 2.0) } else { 60.0 * ((r - g) / d + 4.0) };
            (h, if mx == 0.0 { 0.0 } else { d / mx }, mx)
        }
        for (name, c) in [("body", BODY_COLOR), ("scrap", SCRAP_COLOR)] {
            let (h, s, v) = hsv(c);
            assert!(s >= 0.6 && v >= 0.6, "{name}: vivid (s {s}, v {v})");
            assert!(!(10.0..=65.0).contains(&h), "{name}: not a brown, beige or orange hue ({h})");
        }
        assert_eq!(BODY_COLOR, crate::fight_end::DEFEAT_PURPLE);
        let srgb = |m: StandardMaterial| { let c = m.base_color.to_srgba(); [c.red, c.green, c.blue] };
        let close = |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-4);
        assert!(close(srgb(body_material()), BODY_COLOR) && close(srgb(scrap_material()), SCRAP_COLOR));
    }

    /// HS1-K1 — through the real systems: a Prowler kill leaves one body where it stood, named for the foe, in royal purple; standing
    /// in E reach makes E the body's; a hold shorter than SKIN_SECS, let go, starts over; a full hold skins it for 1 Hide, 15 Skinning
    /// XP and "Hide added", and the body goes. Out of reach, a glow in reach, a find gem's claim, or a full satchel leave E alone and a
    /// hold does nothing; an unskinned body goes after BODY_SECS.
    #[test]
    fn hs1_k1_a_kill_leaves_a_body_and_holding_e_skins_it_for_hide() {
        let mut app = hunt_app(PlaceId::Sanctuary);
        assert_eq!(bodies(&mut app), 0, "no body while it lives");
        app.world_mut().resource_mut::<CombatState>().predator_taken = HEALTH;
        tick(&mut app, 0.016);
        assert_eq!(bodies(&mut app), 1, "one body at the kill");
        assert_eq!(app.world_mut().query_filtered::<Entity, (With<Carcass>, With<crate::human_presence::CamSeeThrough>)>().iter(app.world()).count(), 1, "a body never pulls the camera");
        let (m, at) = mark::<Carcass>(&mut app);
        assert_eq!((m.name, m.verb, m.place, at.x, at.z), (foe_name(PlaceId::Sanctuary), MarkVerb::Skin, PlaceId::Sanctuary, 4.0, -2.0));
        let colour = { let h = app.world_mut().query_filtered::<&MeshMaterial3d<StandardMaterial>, With<Carcass>>().single(app.world()).unwrap().0.clone(); app.world().resource::<Assets<StandardMaterial>>().get(&h).unwrap().base_color.to_srgba() };
        assert!((colour.red - BODY_COLOR[0]).abs() < 1e-4 && (colour.blue - BODY_COLOR[2]).abs() < 1e-4, "the body is royal purple");
        tick(&mut app, 0.5);
        assert!(!app.world().resource::<FirstHarvestEpiphany>().hunt_claims_e, "far away: not E's");
        stand(&mut app, at, 2.0);
        tick(&mut app, 0.016);
        assert!(app.world().resource::<FirstHarvestEpiphany>().hunt_claims_e && mark::<Carcass>(&mut app).0.claimed, "in reach: E is the body's");
        hold(&mut app, true);
        tick(&mut app, SKIN_SECS * 0.6);
        hold(&mut app, false);
        tick(&mut app, 0.1);
        hold(&mut app, true);
        tick(&mut app, SKIN_SECS * 0.6);
        assert_eq!((bodies(&mut app), mats(&app).hide), (1, 0), "a short hold let go starts over");
        tick(&mut app, SKIN_SECS * 0.6);
        hold(&mut app, false);
        tick(&mut app, 0.016);
        assert_eq!((bodies(&mut app), mats(&app).hide, app.world().resource::<SkillXp>().xp[SKINNING], pulse(&app)), (0, 1, XP_PER_SKIN, "Hide added".to_string()));
        assert!(!app.world().resource::<FirstHarvestEpiphany>().hunt_claims_e, "the body is gone: E is free");
        // Who keeps E instead: each case holds E for twice the skin time and nothing is skinned.
        for case in 0..5 {
            let mut app = hunt_app(PlaceId::Sanctuary);
            app.world_mut().resource_mut::<CombatState>().predator_taken = HEALTH;
            tick(&mut app, 0.5);
            let (_, at) = mark::<Carcass>(&mut app);
            stand(&mut app, at, if case == 0 { TAKE_REACH + 0.5 } else { 2.0 });
            match case {
                1 => app.world_mut().resource_mut::<NearbyMercyNode>().in_range = true,
                2 => app.world_mut().resource_mut::<FirstHarvestEpiphany>().find_claims_e = true,
                3 => app.world_mut().resource_mut::<Materials>().hide = MATERIAL_CAP,
                4 => app.world_mut().resource_mut::<FirstHarvestEpiphany>().peace_visitor = true,
                _ => {}
            }
            hold(&mut app, true);
            tick(&mut app, SKIN_SECS * 2.0);
            assert_eq!((bodies(&mut app), app.world().resource::<FirstHarvestEpiphany>().hunt_claims_e), (1, false), "case {case}: not skinned, not E's");
        }
        let mut app = hunt_app(PlaceId::Sanctuary);
        app.world_mut().resource_mut::<CombatState>().predator_taken = HEALTH;
        tick(&mut app, BODY_SECS - 0.5);
        assert_eq!(bodies(&mut app), 1);
        tick(&mut app, 1.0);
        assert_eq!(bodies(&mut app), 0, "an unskinned body goes after BODY_SECS");
        let mut app = hunt_app(PlaceId::Sanctuary);
        app.world_mut().resource_mut::<CombatState>().predator_taken = HEALTH;
        tick(&mut app, 0.5);
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Heartwood;
        tick(&mut app, 0.016);
        assert_eq!(bodies(&mut app), 0, "a body goes when the player changes Place");
    }

    /// HS1-S1 — through the real systems: a Threshold Sentry kill in Heartwood drops one Scrap a step past its home; E takes it in
    /// reach (the tap set by the interact system), walking over it takes it too, each with "Scrap added"; it goes when the Sentry is
    /// back up; a Sentry down outside Heartwood drops nothing.
    #[test]
    fn hs1_s1_a_sentry_kill_drops_scrap_that_e_or_a_step_takes() {
        let down = |app: &mut App| { app.world_mut().resource_mut::<DroidState>().taken = HEALTH; tick(app, 0.016); };
        let mut app = hunt_app(PlaceId::Heartwood);
        down(&mut app);
        assert_eq!(scraps(&mut app), 1, "one scrap at the kill");
        assert_eq!(app.world_mut().query_filtered::<Entity, (With<ScrapDrop>, With<crate::human_presence::CamSeeThrough>)>().iter(app.world()).count(), 1, "scrap never pulls the camera");
        let (m, at) = mark::<ScrapDrop>(&mut app);
        assert_eq!((m.name, m.verb), (SCRAP, MarkVerb::Take));
        assert!(Vec2::new(at.x - DROID_HOME[0], at.z - DROID_HOME[1]).length() > 1.0, "a step past the Sentry's home");
        tick(&mut app, 0.5);
        stand(&mut app, at, 2.0);
        tick(&mut app, 0.016);
        assert!(app.world().resource::<FirstHarvestEpiphany>().hunt_claims_e, "in reach: E is the scrap's");
        app.world_mut().resource_mut::<FirstHarvestEpiphany>().hunt_take = true;
        tick(&mut app, 0.016);
        assert_eq!((scraps(&mut app), mats(&app).scrap, pulse(&app)), (0, 1, "Scrap added".to_string()), "E takes it");
        assert!(!app.world().resource::<FirstHarvestEpiphany>().hunt_take, "the tap is spent");
        // Walk-over.
        let mut app = hunt_app(PlaceId::Heartwood);
        down(&mut app);
        tick(&mut app, 0.5);
        let (_, at) = mark::<ScrapDrop>(&mut app);
        stand(&mut app, at, 0.5);
        tick(&mut app, 0.016);
        assert_eq!((scraps(&mut app), mats(&app).scrap), (0, 1), "walking over takes it");
        // A tap far from the scrap (outside E reach and the step) takes nothing: the tap is spent, not obeyed.
        let mut app = hunt_app(PlaceId::Heartwood);
        down(&mut app);
        tick(&mut app, 0.5);
        let (_, at) = mark::<ScrapDrop>(&mut app);
        stand(&mut app, at, TAKE_REACH + 0.5);
        tick(&mut app, 0.016);
        app.world_mut().resource_mut::<FirstHarvestEpiphany>().hunt_take = true;
        tick(&mut app, 0.016);
        assert_eq!((scraps(&mut app), mats(&app).scrap, app.world().resource::<FirstHarvestEpiphany>().hunt_take), (1, 0, false), "far: the tap takes nothing and is spent");
        // The Sentry back up clears it.
        let mut app = hunt_app(PlaceId::Heartwood);
        down(&mut app);
        app.world_mut().resource_mut::<DroidState>().taken = 0;
        tick(&mut app, 0.016);
        assert_eq!(scraps(&mut app), 0, "the Sentry is back: the scrap goes");
        let mut app = hunt_app(PlaceId::Sanctuary);
        down(&mut app);
        assert_eq!(scraps(&mut app), 0, "no Sentry outside Heartwood, no scrap");
    }

    /// HS1-M2 — the same press, through the real interact, mount and practice systems: with a body that owns E, one E press skins (no
    /// mount, no practice-loop harvest credit), also when the press lands on the frame the player steps into reach; with no body the
    /// same press mounts and credits, so the rig is live.
    #[test]
    fn hs1_m2_e_on_a_body_beside_a_deer_and_the_practice_loop_is_the_hunts_only() {
        use crate::first_harvest_epiphany::handle_interact_harvest;
        use crate::living_practice_loop::{soft_interact_harvest_credit, LivingPracticeLoop, SoftPlayerRealm};
        let rig = |body: bool, same_frame: bool| {
            let mut app = hunt_app(PlaceId::Sanctuary);
            app.init_resource::<crate::first_session_guidance::FirstSessionGuidance>().init_resource::<crate::thriving_moments::ThrivingMoments>()
                .init_resource::<crate::abundance_journey_echo::AbundanceJourneyEcho>().init_resource::<crate::harvest_feel::SoftRbePool>()
                .init_resource::<crate::world_answer::WorldAnswer>().init_resource::<ButtonInput<KeyCode>>().init_resource::<SoftPlayerRealm>()
                .insert_resource(CompanionBond { trust: 0.9, mounted: false, nearby: true })
                .insert_resource(LivingPracticeLoop { active: true, dismissed: false, principle_sealed: false, realm_aware: false, ..Default::default() })
                .add_message::<bevy::input::gamepad::GamepadRumbleRequest>()
                .add_systems(Update, (handle_interact_harvest, try_mount, soft_interact_harvest_credit));
            if body {
                app.world_mut().resource_mut::<CombatState>().predator_taken = HEALTH;
                tick(&mut app, 0.5);
                let (_, at) = mark::<Carcass>(&mut app);
                stand(&mut app, at, 2.0);
                if !same_frame { tick(&mut app, 0.016); assert!(app.world().resource::<FirstHarvestEpiphany>().hunt_claims_e, "the body owns E"); }
            }
            let before = app.world().resource::<LivingPracticeLoop>().mercy_harvests_on_surface;
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(crate::soft_play_bindings::INTERACT);
            { let mut i = app.world_mut().resource_mut::<PlayerInput>(); i.interact = true; i.interact_held = true; }
            tick(&mut app, 0.016);
            { let mut k = app.world_mut().resource_mut::<ButtonInput<KeyCode>>(); k.release(crate::soft_play_bindings::INTERACT); k.clear(); }
            { let mut i = app.world_mut().resource_mut::<PlayerInput>(); i.interact = false; i.interact_held = false; }
            tick(&mut app, 0.016);
            let credited = app.world().resource::<LivingPracticeLoop>().mercy_harvests_on_surface != before;
            (app.world().resource::<CompanionBond>().mounted, credited)
        };
        assert_eq!(rig(true, false), (false, false), "a body owns E: no mount, no credit");
        assert_eq!(rig(true, true), (false, false), "also on the frame the player steps into reach");
        assert_eq!(rig(false, false), (true, true), "no body: the same press mounts and credits (the rig is live)");
    }

    /// HS1-M1 — holding E on a body beside a bonded deer (trust 0.9, in mount reach) skins it and does not mount the deer.
    #[test]
    fn hs1_m1_skinning_beside_a_bonded_deer_does_not_mount_it() {
        let mut app = hunt_app(PlaceId::Sanctuary);
        app.init_resource::<ButtonInput<KeyCode>>().insert_resource(CompanionBond { trust: 0.9, mounted: false, nearby: true })
            .add_systems(Update, try_mount);
        app.world_mut().resource_mut::<CombatState>().predator_taken = HEALTH;
        tick(&mut app, 0.5);
        let (_, at) = mark::<Carcass>(&mut app);
        stand(&mut app, at, 2.0);
        tick(&mut app, 0.016);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(crate::soft_play_bindings::INTERACT);
        { let mut i = app.world_mut().resource_mut::<PlayerInput>(); i.interact = true; i.interact_held = true; }
        tick(&mut app, 0.016);
        { app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear(); app.world_mut().resource_mut::<PlayerInput>().interact = false; }
        tick(&mut app, SKIN_SECS + 0.2);
        assert_eq!((mats(&app).hide, app.world().resource::<CompanionBond>().mounted), (1, false));
    }

    /// INV-UNIFIED-1 CAP-1 — at Hide == MATERIAL_CAP, holding E in reach of a Prowler body shows "Inventory full",
    /// passes clean HUD hide, leaves Hide at 50, and keeps the body on the ground.
    #[test]
    fn inv1_cap_1_hide_at_cap_shows_inventory_full_and_keeps_body() {
        assert_eq!(INVENTORY_FULL, "Inventory full");
        assert!(INVENTORY_FULL.split_whitespace().count() <= 6 && INVENTORY_FULL.chars().count() <= 44);
        assert!(crate::hud_presets::pulse_passes_clean_hide(INVENTORY_FULL));
        assert!(hunt_hits_cap(TAKE_REACH, DROP_GROW, false, false, true));
        assert!(!hunt_hits_cap(TAKE_REACH, DROP_GROW, true, false, true));
        assert!(!hunt_hits_cap(TAKE_REACH, DROP_GROW, false, true, true));
        assert!(!hunt_hits_cap(TAKE_REACH, DROP_GROW, false, false, false));

        let mut app = hunt_app(PlaceId::Sanctuary);
        app.world_mut().resource_mut::<Materials>().hide = MATERIAL_CAP;
        app.world_mut().resource_mut::<CombatState>().predator_taken = HEALTH;
        tick(&mut app, 0.5);
        let (_, at) = mark::<Carcass>(&mut app);
        stand(&mut app, at, 2.0);
        hold(&mut app, true);
        tick(&mut app, 0.1);
        assert_eq!(pulse(&app), INVENTORY_FULL, "full hide shows Inventory full");
        assert_eq!((bodies(&mut app), mats(&app).hide), (1, MATERIAL_CAP), "body kept and hide held at cap");
    }

    /// INV-UNIFIED-1 CAP-2 — at Scrap == MATERIAL_CAP, walking over or pressing E on Sentry scrap shows
    /// "Inventory full", leaves Scrap at 50, and keeps the scrap on the ground.
    #[test]
    fn inv1_cap_2_scrap_at_cap_shows_inventory_full_on_walk_or_e() {
        let mut app = hunt_app(PlaceId::Heartwood);
        app.world_mut().resource_mut::<Materials>().scrap = MATERIAL_CAP;
        app.world_mut().resource_mut::<DroidState>().taken = HEALTH;
        tick(&mut app, 0.5);
        let (_, at) = mark::<ScrapDrop>(&mut app);
        stand(&mut app, at, 0.5);
        tick(&mut app, 0.05);
        assert_eq!(pulse(&app), INVENTORY_FULL, "walk-over at scrap cap shows Inventory full");
        assert_eq!((scraps(&mut app), mats(&app).scrap), (1, MATERIAL_CAP), "scrap kept and held at cap");

        let mut app2 = hunt_app(PlaceId::Heartwood);
        app2.world_mut().resource_mut::<Materials>().scrap = MATERIAL_CAP;
        app2.world_mut().resource_mut::<DroidState>().taken = HEALTH;
        tick(&mut app2, 0.5);
        let (_, at2) = mark::<ScrapDrop>(&mut app2);
        stand(&mut app2, at2, 2.0);
        hold(&mut app2, true);
        tick(&mut app2, 0.05);
        assert_eq!(pulse(&app2), INVENTORY_FULL, "E in reach at scrap cap shows Inventory full");
        assert_eq!((scraps(&mut app2), mats(&app2).scrap), (1, MATERIAL_CAP));
    }

    #[test]
    fn bu1_materials_line_hides_zero_scrap_and_hide() {
        assert_eq!(materials_line(&Materials { hide: 1, scrap: 0, ore: 0, bandages: 0, cells: 0 }).as_deref(), Some("Hide 1"));
        assert_eq!(materials_line(&Materials { hide: 0, scrap: 2, ore: 0, bandages: 0, cells: 0 }).as_deref(), Some("Scrap 2"));
        assert_eq!(materials_line(&Materials { hide: 1, scrap: 0, ore: 2, bandages: 1, cells: 0 }).as_deref(), Some("Hide 1 \u{00b7} Ore 2 \u{00b7} Bandage 1"));
        assert_eq!(materials_line(&Materials { hide: 1, scrap: 2, ore: 3, bandages: 4, cells: 0 }).as_deref(), Some("Hide 1 \u{00b7} Scrap 2 \u{00b7} Ore 3 \u{00b7} Bandage 4"));
        assert_eq!(materials_line(&Materials { hide: 0, scrap: 0, ore: 0, bandages: 0, cells: 2 }).as_deref(), Some("Power Cell 2"));
    }

    #[test]
    fn pc1_threshold_sentry_every_4th_kill_drops_power_cell_and_respects_cap() {
        let mut app = hunt_app(PlaceId::Heartwood);

        // Non-eligible beast (Prowler) defeat never advances PowerCellRollState or grants cells.
        app.world_mut().resource_mut::<CombatState>().predator_taken = HEALTH;
        tick(&mut app, 0.05);
        app.world_mut().resource_mut::<CombatState>().predator_taken = 0;
        tick(&mut app, 0.05);
        assert_eq!(*app.world().resource::<PowerCellRollState>(), PowerCellRollState { ordinal: 0, dry_kills: 0 });
        assert_eq!(mats(&app).cells, 0);

        // DEFAULT_WORLD_SEED on Heartwood Threshold Sentry: kills 1..=7 miss, kill 8 drops 1 Power Cell.
        for kill in 1..=8u64 {
            app.world_mut().resource_mut::<DroidState>().taken = HEALTH;
            tick(&mut app, 0.05);
            app.world_mut().resource_mut::<DroidState>().taken = 0;
            tick(&mut app, 0.05);
            let want_cells = u32::from(kill >= 8);
            assert_eq!(mats(&app).cells, want_cells, "after kill {kill}");
            assert_eq!(app.world().resource::<PowerCellRollState>().ordinal, kill);
        }
        assert_eq!(pulse(&app), added_line(POWER_CELL));

        // Cap at 50 on hitting roll (ordinal 7): shows Inventory full, cells stay 50, ordinal advances to 8.
        app.world_mut().resource_mut::<Materials>().cells = MATERIAL_CAP;
        *app.world_mut().resource_mut::<PowerCellRollState>() = PowerCellRollState { ordinal: 7, dry_kills: 7 };
        app.world_mut().resource_mut::<DroidState>().taken = HEALTH;
        tick(&mut app, 0.05);
        assert_eq!(pulse(&app), INVENTORY_FULL);
        assert_eq!(mats(&app).cells, MATERIAL_CAP);
        assert_eq!(app.world().resource::<PowerCellRollState>().ordinal, 8);
    }

    /// Verbatim BASE copies for the POWER-CELL-2 pre/post golden (main 5de325ec):
    /// client/src/hunt_skin.rs:72-99 and the shared helper it calls,
    /// shared/economy_intent.rs:449-467, plus the BASE intent and effect shapes.
    /// Only change: record_threshold_sentry_kill renamed base_record_threshold_sentry_kill.
    mod base_pc1 {
        use super::{Materials, ThresholdSentryKills};
        use shared::economy_intent::{EconomyState, IntentReject, MaterialBag, MATERIAL_CAP};

        /// Interim Threshold Sentry drop cadence in Heartwood: every 4th kill grants 1 Power Cell.
        pub const THRESHOLD_SENTRY_KILLS_PER_POWER_CELL: u32 = 4;

        /// BASE intent EconomyIntent::RecordThresholdSentryKill.
        pub enum EconomyIntent {
            RecordThresholdSentryKill,
        }

        /// BASE effect IntentEffect::ThresholdSentryKill.
        pub enum IntentEffect {
            ThresholdSentryKill {
                kills: u32,
                power_cell_granted: bool,
            },
        }

        /// BASE IntentApplied.
        pub struct IntentApplied {
            pub state: EconomyState,
            pub effect: IntentEffect,
        }

        /// BASE dispatch arm: EconomyIntent::RecordThresholdSentryKill => apply_threshold_sentry_kill(state)
        fn apply_threshold_sentry_kill(state: &EconomyState) -> Result<IntentApplied, IntentReject> {
            let next_kills = state.threshold_sentry_kills.saturating_add(1);
            let due = next_kills.is_multiple_of(THRESHOLD_SENTRY_KILLS_PER_POWER_CELL);
            if due && state.materials.cells.saturating_add(1) > MATERIAL_CAP {
                return Err(IntentReject::InventoryFull);
            }
            let mut next = state.clone();
            next.threshold_sentry_kills = next_kills;
            if due {
                next.materials.cells += 1;
            }
            Ok(IntentApplied {
                state: next,
                effect: IntentEffect::ThresholdSentryKill {
                    kills: next_kills,
                    power_cell_granted: due,
                },
            })
        }

        pub fn apply_intent(
            state: &EconomyState,
            intent: &EconomyIntent,
        ) -> Result<IntentApplied, IntentReject> {
            match intent {
                EconomyIntent::RecordThresholdSentryKill => apply_threshold_sentry_kill(state),
            }
        }

        /// POWER-CELL-1: apply one Heartwood Threshold Sentry kill through shared economy intents.
        /// Returns Ok(true) when a Power Cell was granted, Ok(false) on non-drop kills, or Err(InventoryFull)
        /// when cells are already at MATERIAL_CAP (leaving state unchanged).
        pub fn base_record_threshold_sentry_kill(
            materials: &mut Materials,
            kills: &mut ThresholdSentryKills,
        ) -> Result<bool, IntentReject> {
            let state = EconomyState {
                materials: MaterialBag {
                    hide: materials.hide,
                    scrap: materials.scrap,
                    ore: materials.ore,
                    bandages: materials.bandages,
                    cells: materials.cells,
                },
                threshold_sentry_kills: kills.count,
                ..EconomyState::default()
            };
            let applied = apply_intent(&state, &EconomyIntent::RecordThresholdSentryKill)?;
            kills.count = applied.state.threshold_sentry_kills;
            materials.cells = applied.state.materials.cells;
            let granted = matches!(
                applied.effect,
                IntentEffect::ThresholdSentryKill { power_cell_granted: true, .. }
            );
            Ok(granted)
        }
    }

    #[test]
    fn pc2_pre_post_golden_against_verbatim_base_sentry_drop() {
        // BASE pre-side, kills 1..=8: exact (kills, cells, granted).
        let mut base_m = Materials::default();
        let mut base_k = ThresholdSentryKills::default();
        let mut base_rows = Vec::new();
        for _ in 1..=8u32 {
            let granted =
                base_pc1::base_record_threshold_sentry_kill(&mut base_m, &mut base_k).expect("base kill");
            base_rows.push((base_k.count, base_m.cells, granted));
        }
        assert_eq!(
            base_rows,
            vec![
                (1, 0, false),
                (2, 0, false),
                (3, 0, false),
                (4, 1, true),
                (5, 1, false),
                (6, 1, false),
                (7, 1, false),
                (8, 2, true),
            ]
        );
        // BASE cap at 50 on the 4th kill: Err(InventoryFull), counter frozen at 3, cells 50.
        let mut full_m = Materials { cells: MATERIAL_CAP, ..Materials::default() };
        let mut full_k = ThresholdSentryKills { count: 3 };
        assert_eq!(
            base_pc1::base_record_threshold_sentry_kill(&mut full_m, &mut full_k),
            Err(shared::economy_intent::IntentReject::InventoryFull)
        );
        assert_eq!((full_k.count, full_m.cells), (3, MATERIAL_CAP));

        // POST through the live Heartwood Sentry kill hook on DEFAULT_WORLD_SEED, kills 1..=8:
        // exact (ordinal, dry_kills, cells). Kill 4 no longer drops; kill 8 drops.
        let mut app = hunt_app(PlaceId::Heartwood);
        let mut post_rows = Vec::new();
        for _ in 1..=8u64 {
            app.world_mut().resource_mut::<DroidState>().taken = HEALTH;
            tick(&mut app, 0.05);
            app.world_mut().resource_mut::<DroidState>().taken = 0;
            tick(&mut app, 0.05);
            let r = *app.world().resource::<PowerCellRollState>();
            post_rows.push((r.ordinal, r.dry_kills, mats(&app).cells));
        }
        assert_eq!(
            post_rows,
            vec![
                (1, 1, 0),
                (2, 2, 0),
                (3, 3, 0),
                (4, 4, 0),
                (5, 5, 0),
                (6, 6, 0),
                (7, 7, 0),
                (8, 0, 1),
            ]
        );
        assert_eq!(pulse(&app), added_line(POWER_CELL));

        // POST cap at 50 on the hitting roll at ordinal 7: "Inventory full", cells 50, ordinal 8.
        app.world_mut().resource_mut::<Materials>().cells = MATERIAL_CAP;
        *app.world_mut().resource_mut::<PowerCellRollState>() = PowerCellRollState { ordinal: 7, dry_kills: 7 };
        app.world_mut().resource_mut::<DroidState>().taken = HEALTH;
        tick(&mut app, 0.05);
        assert_eq!(pulse(&app), INVENTORY_FULL);
        assert_eq!(mats(&app).cells, MATERIAL_CAP);
        assert_eq!(app.world().resource::<PowerCellRollState>().ordinal, 8);
    }
}
