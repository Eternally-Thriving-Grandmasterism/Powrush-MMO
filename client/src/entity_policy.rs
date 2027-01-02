#![cfg(test)]
//! ENTITY-CONTRACT-1a. C1 names any Mesh3d with no policy. C2: walk-throughs are only `KNOWN_GAPS` rows, so dropping a row fails C1. C3: each place's spawn is on the yard and misses shown solids. C6: tells are NoCollide.
//! ENTITY-CONTRACT-1b. C4: every free cell of the 27.7 m rail inset (PLAY_HALF − body radius) joins the spawn's region (a `pocket@x,z` gap row excuses one). C5: every Trigger or usable has a reached cell inside its named use radius.
//! C4 walls the sweep at that inset, where WORLD-TRAVEL-1a stops the walk in realms 1–4 (Heartwood and Depths included). Sanctuary realms None and 0 walk on past the yard, so an edge-pinned pocket there may still be a false red.

use bevy::prelude::*;
use shared::{heartwood_wards::WARD_USE_RADIUS, hex_travel::PlaceId, skirmish_well::{CONTEST_REACH, WELL_ANCHORS}};
use shared::threshold_shelf::THRESHOLD_SHELF_USE_RADIUS;
use crate::{
    climate_plane::{ClimatePlanePlugin, ClimateStone},
    combat_core::{ClearedTell, CombatCorePlugin, LUNGE_TELL_DOTS, LungeTell, Predator, RiseTell},
    depths_landing::DepthsLandingPlugin,
    droid::{Droid, DroidClearedTell, DroidPlugin, DroidRiseTell, DroidTell},
    droid::WallMark,
    grazer::{Grazer, GrazerPlugin},
    heartwood_lip::HeartwoodLipPlugin,
    heartwood_wards::HeartwoodWardsPlugin,
    hex_travel::HexTravelState,
    human_presence::{HumanPresence, HumanPresencePlugin, SoftPresence},
    living_ecology::{EcologyProp, LivingEcologyPlugin, PropKind, YARD_CRYSTAL_R, YARD_ROCK_R, YARD_TRUNK_R},
    living_practice_loop::SoftPlayerRealm,
    local_human_sim::{LocalHumanSim, LocalHumanSimPlugin},
    mercy_harvest_nodes::{MercyHarvestNode, MercyHarvestNodesPlugin, HARVEST_REACH},
    sky_backdrop::{SkyBackdropPart, SkyBackdropPlugin},
    stone_ground::StoneGroundTile,
    terrain::PLAY_HALF,
    vegetation::{CamTrunk, VegetationPlugin, TRUNK_RADIUS},
    water::{BathMark, WaterPlugin},
};

/// Lived trunk radius. Push-out adds it to each solid; `human_presence` keeps that const private.
const BODY_R: f32 = 0.30;
const MESH3D: &str = concat!("Mesh3d", "(");
/// C4/C5 sweep step (m). A cell is free when its centre is outside every shown solid's push-out circle.
const STEP: f32 = 0.1;
const CELLS: usize = (2.0 * PLAY_HALF / STEP + 0.5) as usize + 1;
/// (place, dress realm, shown solids, C5 uses). Sanctuary rows pick the realm; Heartwood and Depths assert the travel sync's.
const PLACES: [(PlaceId, Option<u8>, usize, usize); 7] = [
    (PlaceId::Sanctuary, None, 16, 7), (PlaceId::Sanctuary, Some(0), 16, 7), (PlaceId::Sanctuary, Some(1), 7, 7),
    (PlaceId::Sanctuary, Some(2), 5, 7), (PlaceId::Sanctuary, Some(4), 7, 7), (PlaceId::Heartwood, Some(2), 8, 8), (PlaceId::Depths, Some(3), 0, 7),
];
/// Owning card per walk-through. The row is that mesh's only declaration.
const KNOWN_GAPS: &[(&str, &str)] = &[
    ("deer", "CREATURE-BODY-1"), ("traveler", "CREATURE-BODY-1"), ("travelerdress", "CHAR-MODEL-1a"),
    ("predator", "CREATURE-BODY-1"), ("droid", "CREATURE-BODY-1"), ("grazer", "CREATURE-BODY-1"),
    ("walkway", "PROP-COLLIDE-1"), ("rib", "PROP-COLLIDE-1"), ("shelf", "PROP-COLLIDE-1"),
];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Policy { Solid(f32), NoCollide, Walkable, Trigger(f32), Gap }

fn gap(key: &str) -> Result<Policy, String> {
    if KNOWN_GAPS.iter().any(|(k, card)| *k == key && !card.is_empty()) { Ok(Policy::Gap) }
    else { Err(key.to_string()) }
}
fn ancestor_name(world: &World, mut id: Entity) -> Option<String> {
    for _ in 0..8 {
        if let Some(name) = world.get::<Name>(id) { return Some(name.as_str().to_string()); }
        id = world.get::<ChildOf>(id)?.parent();
    }
    None
}
fn shown(world: &World, mut id: Entity) -> bool {
    for _ in 0..8 {
        if world.get::<Visibility>(id).copied() == Some(Visibility::Hidden) { return false; }
        if world.get::<Visibility>(id).copied() == Some(Visibility::Visible) { return true; }
        let Some(child) = world.get::<ChildOf>(id) else { return true };
        id = child.parent();
    }
    true
}
fn by_name(name: &str) -> Option<Result<Policy, String>> {
    const PREFIX: &[(&str, &str)] = &[
        ("WardPost", "ward"), ("HeartwoodWalkway", "walkway"),
        ("HeartwoodHangingRib", "rib"), ("ThresholdShelf", "shelf"),
    ];
    if let Some((_, key)) = PREFIX.iter().find(|(p, _)| name.starts_with(p)) { return Some(if *key == "ward" { Ok(Policy::Solid(shared::heartwood_wards::WARD_FOOTPRINT_RADIUS)) } else { gap(key) }); }
    if matches!(name, "Mira" | "Ko" | "Ren") { return Some(gap("traveler")); }
    let nocollide = name.starts_with("VP-") || name.starts_with("Person")
        || matches!(name, "HumanPresence" | "HeartwoodBath" | "LightGenProp");
    if nocollide { return Some(Ok(Policy::NoCollide)); }
    if matches!(name, "ClimateGround" | "DepthsLanding") { return Some(Ok(Policy::Walkable)); }
    // HOMELAND-PILOT-1: the road is walked on; the beacon, flags and gate are look-only dressing.
    if name.starts_with("HomelandRoad") { return Some(Ok(Policy::Walkable)); }
    if name == "HomelandBeaconBase" { return Some(Ok(Policy::Solid(crate::homeland::BEACON_SOLID_R))); }
    if name.starts_with("HomelandGatePylon") { return Some(Ok(Policy::Solid(crate::homeland::PYLON_SOLID_R))); }
    if name.starts_with("Homeland") { return Some(Ok(Policy::NoCollide)); }
    // QUEST-SANCTUARY-1: Sanctuary quest-giver NPC and floating !/? marker are look-only NoCollide.
    if name.starts_with("QuestGiver") { return Some(Ok(Policy::NoCollide)); }
    // WORLD-PROPS-POLISH-1: static Sanctuary glow shrine pedestals are look-only NoCollide.
    if name.starts_with("GlowShrine:") { return Some(Ok(Policy::NoCollide)); }
    // HIT-XP-1: the level-up column and sparks are look-only light around the player.
    // CAM-MOVE-POLISH-1: footstep dust puffs are look-only NoCollide.
    if name == "FootstepDust" { return Some(Ok(Policy::NoCollide)); }
    if name.starts_with("LevelUp") { return Some(Ok(Policy::NoCollide)); }
    // CREATOR-HAIR-LOOK-1: cheek freckle spheres (Core's Merge 111 follow-up) and sculpted hair curl meshes are look-only NoCollide.
    if name.starts_with("HeroAppearanceFreckle") || name.starts_with("HeroAppearanceHair") { return Some(Ok(Policy::NoCollide)); }
    // CELL-RACK-1: the Power Cell Rack and its parts are look-only NoCollide, so the player can stand at it to hold E.
    if name.starts_with("PowerCellRack") { return Some(Ok(Policy::NoCollide)); }
    // LEDGE-ESCAPE-1: the stepped stone ramps through the court riser are walked on; the walk height comes from terrain.
    if name.starts_with("LEDGE-ESCAPE-1 ramp") { return Some(Ok(Policy::Walkable)); }
    if name == "ThresholdPeaceNode" { return Some(Ok(Policy::Trigger(THRESHOLD_SHELF_USE_RADIUS))); }
    if name == "DepthsVein" { return Some(Ok(Policy::Trigger(crate::depths_landing::VEIN_USE_RADIUS))); }
    if matches!(name, "DepthsLantern" | "DepthsLanternBulb") { return Some(Ok(Policy::NoCollide)); }
    if name == "DepthsPeaceNode" { return Some(Ok(Policy::Trigger(crate::depths_landing::DEPTHS_USE_RADIUS))); }
    None
}
fn policy(world: &World, id: Entity) -> Result<Policy, String> {
    if let Some(prop) = world.get::<EcologyProp>(id) {
        return match prop.kind {
            PropKind::Tree if world.get::<CamTrunk>(id).is_some() => Ok(Policy::Solid(YARD_TRUNK_R)),
            // LEVEL-DRESS-1: grove-edge rocks and logs are low dressing outside the play paths, so they do not push.
            PropKind::Tree | PropKind::Mycelium | PropKind::Decor => Ok(Policy::NoCollide),
            PropKind::Stone => Ok(Policy::Solid(YARD_ROCK_R)),
            PropKind::Deer => gap("deer"),
            PropKind::Crystal => Ok(Policy::Solid(YARD_CRYSTAL_R)),
        };
    }
    let has = |id: Entity| {
        world.get::<ClimateStone>(id).is_some() || world.get::<LungeTell>(id).is_some()
            || world.get::<RiseTell>(id).is_some() || world.get::<DroidTell>(id).is_some()
            || world.get::<ClearedTell>(id).is_some() || world.get::<DroidClearedTell>(id).is_some()
            || world.get::<DroidRiseTell>(id).is_some() || world.get::<BathMark>(id).is_some()
            || world.get::<WallMark>(id).is_some() // BULWARK-WALL-MARK-1: telegraph dots, NoCollide
            || world.get::<crate::class_kits::LanceTell>(id).is_some() // CLASS-KIT-1: the lance strip is a ground telegraph, NoCollide
            || world.get::<HumanPresence>(id).is_some()
            || world.get::<crate::hero_armour::HeroArmourPart>(id).is_some()
            || world.get::<crate::hero_armour::SanctuaryLanternPart>(id).is_some()
            || world.get::<crate::stone_foliage_clear::TreePlanterPart>(id).is_some()
    };
    if has(id) { return Ok(Policy::NoCollide); }
    // EC-1c: the belt is one merged mesh at the origin; `ec_1c_belt_trunks_stay_off_the_plate` is its R-C.
    if let Some(part) = world.get::<SkyBackdropPart>(id) {
        return match part {
            SkyBackdropPart::Dome | SkyBackdropPart::Ground | SkyBackdropPart::Ridge | SkyBackdropPart::Band(_) => Ok(Policy::NoCollide),
            SkyBackdropPart::BeltFull | SkyBackdropPart::BeltLow => Ok(Policy::NoCollide),
        };
    }
    if world.get::<Predator>(id).is_some() { return gap("predator"); }
    if world.get::<Droid>(id).is_some() { return gap("droid"); }
    if world.get::<Grazer>(id).is_some() { return gap("grazer"); }
    if world.get::<MercyHarvestNode>(id).is_some() { return Ok(Policy::Trigger(HARVEST_REACH)); }
    if world.get::<StoneGroundTile>(id).is_some() { return Ok(Policy::Walkable); }
    if world.get::<CamTrunk>(id).is_some() {
        let scale = world.get::<Transform>(id).map(|tf| tf.scale.x).unwrap_or(1.0);
        let on = world.get::<Transform>(id).is_some_and(|tf| crate::vegetation::trunk_on_plate(tf.translation.x, tf.translation.z, scale));
        if !on { return Ok(Policy::NoCollide); }
        return Ok(Policy::Solid(TRUNK_RADIUS * scale));
    }
    if world.get::<Mesh3d>(id).is_some() {
        let mut hop = id;
        while let Some(c) = world.get::<ChildOf>(hop) { hop = c.parent(); if world.get::<crate::local_human_sim::TravelerDress>(hop).is_some() { return gap("travelerdress"); } }
    }
    let name = ancestor_name(world, id);
    name.as_deref().and_then(by_name).unwrap_or_else(|| Err(name.unwrap_or_else(|| format!("{id:?}"))))
}
fn mesh_ids(app: &mut App) -> Vec<Entity> {
    let mut query = app.world_mut().query_filtered::<Entity, With<Mesh3d>>();
    query.iter(app.world()).collect()
}
fn assert_declared(app: &mut App) {
    let mut bad: Vec<String> = mesh_ids(app).into_iter().filter_map(|id| policy(app.world(), id).err()).collect();
    bad.sort();
    bad.dedup();
    assert!(bad.is_empty(), "C1 undeclared Mesh3d: {}", bad.join(", "));
}
fn shown_solids(app: &mut App) -> Vec<(Vec2, f32)> {
    let ids = mesh_ids(app);
    let world = app.world();
    let solid = |id| match policy(world, id) { Ok(Policy::Solid(r)) if shown(world, id) => Some(r), _ => None };
    ids.into_iter().filter_map(|id| Some((world.get::<Transform>(id)?.translation.xz(), solid(id)?))).collect()
}
/// Sanctuary keeps the default body; Heartwood and Depths seat it on entry.
fn spawn_of(app: &App, place: PlaceId) -> Vec3 {
    if place == PlaceId::Sanctuary { SoftPresence::default().position } else { app.world().resource::<SoftPresence>().position }
}
fn assert_spawn_clear(place: PlaceId, spawn: Vec3, solids: &[(Vec2, f32)]) {
    assert!(spawn.x.abs() <= PLAY_HALF && spawn.z.abs() <= PLAY_HALF, "C3 {place:?} spawn {spawn} off the yard");
    for &(at, radius) in solids {
        assert!(spawn.xz().distance(at) + 1.0e-4 >= radius + BODY_R, "C3 {place:?} spawn blocked at {at:?} r {radius}");
    }
}
fn cell_xz(i: usize) -> Vec2 {
    Vec2::new((i % CELLS) as f32, (i / CELLS) as f32) * STEP - Vec2::splat(PLAY_HALF)
}
fn fill(free: &[bool], seen: &mut [bool], start: usize) -> usize {
    let (mut stack, mut count) = (vec![start], 0);
    seen[start] = true;
    while let Some(i) = stack.pop() {
        count += 1;
        let (x, z) = (i % CELLS, i / CELLS);
        let next = [(x > 0).then(|| i - 1), (x + 1 < CELLS).then(|| i + 1), (z > 0).then(|| i - CELLS), (z + 1 < CELLS).then(|| i + CELLS)];
        for j in next.into_iter().flatten() {
            if free[j] && !seen[j] { seen[j] = true; stack.push(j); }
        }
    }
    count
}
/// Rail inset (m): the sweep treats cells past it as walls.
const SWEEP_HALF: f32 = PLAY_HALF - BODY_R;
/// Free cells, and the cells the body reaches from `spawn` in 4-neighbour steps.
fn sweep(solids: &[(Vec2, f32)], spawn: Vec2) -> (Vec<bool>, Vec<bool>) {
    let mut free = vec![true; CELLS * CELLS];
    let span = |v: f32, reach: f32| {
        let lo = ((v - reach + PLAY_HALF) / STEP).floor().max(0.0) as usize;
        lo..=(((v + reach + PLAY_HALF) / STEP).ceil().max(0.0) as usize).min(CELLS - 1)
    };
    for &(center, radius) in solids {
        let reach = radius + BODY_R;
        for z in span(center.y, reach) {
            for x in span(center.x, reach) {
                if cell_xz(z * CELLS + x).distance(center) < reach { free[z * CELLS + x] = false; }
            }
        }
    }
    for i in 0..free.len() { if cell_xz(i).abs().max_element() > SWEEP_HALF + 1.0e-3 { free[i] = false; } }
    let at = ((spawn + Vec2::splat(PLAY_HALF)) / STEP).round();
    let start = at.y as usize * CELLS + at.x as usize;
    assert!(free[start], "C4 spawn cell {:?} is blocked", cell_xz(start));
    let mut reached = vec![false; CELLS * CELLS];
    fill(&free, &mut reached, start);
    (free, reached)
}
/// Free regions the spawn's flood never reached, minus `pocket@x,z` gap rows.
fn pockets(free: &[bool], reached: &[bool]) -> Vec<String> {
    let (mut seen, mut bad) = (reached.to_vec(), Vec::new());
    for i in 0..free.len() {
        if !free[i] || seen[i] { continue; }
        let cells = fill(free, &mut seen, i);
        let at = cell_xz(i);
        let key = format!("pocket@{:.0},{:.0}", at.x, at.y);
        if gap(&key).is_err() { bad.push(format!("{key} ({cells} cells)")); }
    }
    bad
}
/// A use target: label, centre, named radius, and whether the lived check is xz (else 3D from the standing body).
type Use = (String, Vec3, f32, bool);
fn uses_of(app: &mut App, place: PlaceId) -> Vec<Use> {
    let mut uses = Vec::new();
    for id in mesh_ids(app) {
        let world = app.world();
        if !shown(world, id) { continue; }
        let label = ancestor_name(world, id).unwrap_or_else(|| format!("{id:?}"));
        let at = world.get::<Transform>(id).map(|tf| tf.translation).unwrap_or_default();
        match policy(world, id) {
            Ok(Policy::Trigger(r)) => uses.push((label, at, r, world.get::<MercyHarvestNode>(id).is_none())),
            Ok(Policy::Gap | Policy::Solid(_)) if label.starts_with("WardPost") => uses.push((label, at, WARD_USE_RADIUS, true)),
            _ => {}
        }
    }
    let spot = |label: &str, [x, z]: [f32; 2], r| (label.to_string(), Vec3::new(x, 0.0, z), r, true);
    if place == PlaceId::Sanctuary {
        let (x, y, z) = WELL_ANCHORS[0];
        uses.push(("SkirmishWell0".into(), Vec3::new(x, y, z), CONTEST_REACH, false));
        use crate::wellsworn::{BOOK_SPOT, PLAQUE_SPOT, SPOT_REACH, STAVEHOLD_GATE_SPOT};
        uses.extend([spot("WellswornPlaque", PLAQUE_SPOT, SPOT_REACH), spot("WellswornBook", BOOK_SPOT, SPOT_REACH)]);
        uses.push(spot("WellswornGate", STAVEHOLD_GATE_SPOT, SPOT_REACH));
    }
    if place == PlaceId::Heartwood {
        use crate::heartwood_plaque::{PLAQUE_REACH, PLAQUE_SPOT};
        uses.push(spot("HeartwoodPlaque", PLAQUE_SPOT, PLAQUE_REACH));
    }
    uses
}
/// Uses with no reached cell inside their radius, sorted.
fn unreachable(uses: &[Use], reached: &[bool]) -> Vec<String> {
    let y = SoftPresence::default().position.y;
    let near = |&(_, at, r, xz): &Use, b: Vec3| if xz { b.xz().distance(at.xz()) <= r } else { b.distance(at) <= r };
    let hit = |u: &Use| (0..reached.len()).any(|i| reached[i] && near(u, cell_xz(i).extend(y).xzy()));
    let mut bad: Vec<String> = uses.iter().filter(|u| !hit(u)).map(|u| u.0.clone()).collect();
    bad.sort();
    bad
}
fn assert_tells(app: &mut App) {
    let mut tells = 0u32;
    for id in mesh_ids(app) {
        let tell = app.world().get::<LungeTell>(id).is_some() || app.world().get::<RiseTell>(id).is_some()
            || app.world().get::<DroidTell>(id).is_some() || app.world().get::<ClearedTell>(id).is_some()
            || app.world().get::<DroidRiseTell>(id).is_some() || app.world().get::<DroidClearedTell>(id).is_some();
        if !tell { continue; }
        tells += 1;
        let label = ancestor_name(app.world(), id).unwrap_or_else(|| format!("{id:?}"));
        assert_eq!(policy(app.world(), id).ok(), Some(Policy::NoCollide), "C6 solid telegraph {label}");
    }
    assert_eq!(tells, 2 * LUNGE_TELL_DOTS as u32 + 4, "C6 tell count (2×LUNGE_TELL_DOTS + 4)");
}
fn boot() -> App { boot_with(|_| {}) }
/// CLASS-KIT-1: with ClassKitsPlugin present the lance strip is declared NoCollide (a missing policy row fails here).
#[test]
fn ck1_the_lance_strip_is_declared_no_collide() {
    let mut app = boot_with(|app| { app.add_plugins(crate::class_kits::ClassKitsPlugin); });
    let strips: Vec<Entity> = { let mut q = app.world_mut().query_filtered::<Entity, With<crate::class_kits::LanceTell>>(); q.iter(app.world()).collect() };
    assert_eq!(strips.len(), 1, "one lance strip");
    assert!(app.world().get::<Mesh3d>(strips[0]).is_some(), "it is a mesh, so the policy sees it");
    assert_eq!(policy(app.world(), strips[0]).ok(), Some(Policy::NoCollide));
    assert_declared(&mut app);
}
/// HOMELAND-PILOT-1 — every homeland mesh is declared: the road is Walkable, the beacon, flags and gate are NoCollide.
/// SANCTUARY-ART-PASS-2: every new sculpted HomelandBeacon monument part and banner trim is declared NoCollide.
#[test]
fn sap2_beacon_monument_parts_declared_no_collide() {
    let mut app = boot_with(|app| { app.add_plugins(crate::homeland::HomelandPlugin); });
    for expected in [
        "HomelandBeaconPlinthLower",
        "HomelandBeaconPlinthUpper",
        "HomelandBeaconPlinthCollar",
        "HomelandBeaconButtresses",
        "HomelandBeaconMidCollars",
        "HomelandBeaconLanternCrown",
        "HomelandBeaconLanternCore",
        "HomelandBeaconFinialRing",
        "HomelandBeaconPennant",
        "HomelandBeaconPennantTrim",
        "HomelandBannerTrim",
    ] {
        let id = mesh_ids(&mut app)
            .into_iter()
            .find(|&id| app.world().get::<Name>(id).is_some_and(|n| n.as_str() == expected))
            .unwrap_or_else(|| panic!("missing spawned monument part {expected}"));
        assert_eq!(policy(app.world(), id).ok(), Some(Policy::NoCollide), "{expected} must be NoCollide");
    }
}

#[test]
fn hp10_the_homeland_dress_is_declared() {
    let mut app = boot_with(|app| { app.add_plugins(crate::homeland::HomelandPlugin); });
    let ids = mesh_ids(&mut app);
    let named: Vec<(String, Policy)> = ids.into_iter().filter_map(|id| { let n = app.world().get::<Name>(id)?.as_str().to_string(); n.starts_with("Homeland").then(|| (n, policy(app.world(), id).unwrap())) }).collect();
    assert_eq!(named.len(), crate::homeland::dress_parts().len());
    for (n, p) in &named {
        let want = if n.starts_with("HomelandRoad") { Policy::Walkable } else if n == "HomelandBeaconBase" { Policy::Solid(crate::homeland::BEACON_SOLID_R) } else if n.starts_with("HomelandGatePylon") { Policy::Solid(crate::homeland::PYLON_SOLID_R) } else { Policy::NoCollide };
        assert_eq!(*p, want, "{n}");
    }
    assert_eq!(named.iter().filter(|(_, p)| matches!(p, Policy::Solid(_))).count(), crate::homeland::solid_discs().len(), "one declared solid per collision disc");
    assert_declared(&mut app);
}
/// HIT-XP-1 (AMEND 7676343181) — a played level-up: the column and every spark are declared NoCollide (dropping the row fails here).
#[test]
fn hx8_the_level_up_burst_is_declared_no_collide() {
    let mut app = boot_with(|app| { app.add_plugins(crate::level_up::LevelUpPlugin); });
    app.world_mut().resource_mut::<crate::level_up::LevelUpQueue>().ups.push((4, 2));
    app.update();
    let ids = mesh_ids(&mut app);
    let named: Vec<(String, Result<Policy, String>)> = ids.into_iter().filter_map(|id| { let n = app.world().get::<Name>(id)?.as_str().to_string(); n.starts_with("LevelUp").then(|| (n, policy(app.world(), id))) }).collect();
    assert!(named.iter().any(|(n, _)| n == "LevelUpColumn") && named.iter().any(|(n, _)| n == "LevelUpSpark"), "the burst played: {named:?}");
    for (n, p) in &named { assert_eq!(p.clone().ok(), Some(Policy::NoCollide), "{n}"); }
    assert_declared(&mut app);
}
/// `pre` runs before the first update, so Startup sees what it inserts.
fn boot_with(pre: impl FnOnce(&mut App)) -> App {
    crate::loot_drops::tests::in_user_dir("entity-boot", |_| boot_in(pre)) // ENTITY-BOOT-DIR-1: boot never touches the real HOME user dir.
}
fn boot_in(pre: impl FnOnce(&mut App)) -> App {
    let _env = crate::test_env::lock(); // ENTITY-BOOT-LOCK-1: Startup load_finds reads the user dir.
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default())).set_error_handler(bevy::ecs::error::ignore)
        .init_asset::<Mesh>().init_asset::<StandardMaterial>()
        .init_asset::<crate::painterly_shader::PainterlyMaterial>()
        .insert_resource(SoftPlayerRealm { current: Some(0) })
        .insert_resource(HexTravelState { current: PlaceId::Sanctuary })
        .insert_resource(SoftPresence::default())
        .insert_resource(LocalHumanSim { active: true, pocket: 0, last_peer_write: 1.0e9 })
        .add_plugins((
            LivingEcologyPlugin, ClimatePlanePlugin, SkyBackdropPlugin, VegetationPlugin, WaterPlugin,
            MercyHarvestNodesPlugin, CombatCorePlugin, DroidPlugin, GrazerPlugin, LocalHumanSimPlugin,
            HumanPresencePlugin, HeartwoodLipPlugin, HeartwoodWardsPlugin, DepthsLandingPlugin,
        ));
    pre(&mut app);
    crate::test_env::single_thread(&mut app); // CI-HANG-1: no pool worker runs a system while the lock is held.
    app.update();
    app
}
/// Travel first: `sync_place_dress_from_travel` rewrites the realm on a travel change, so the Sanctuary row is set after it.
/// MinimalPlugins inserts no `Visibility`; bare meshes get one so `dress_for_climate` gates yard trees and rocks per realm.
fn enter(app: &mut App, place: PlaceId, realm: Option<u8>) {
    app.world_mut().resource_mut::<HexTravelState>().current = place;
    app.update();
    if place == PlaceId::Sanctuary { app.world_mut().resource_mut::<SoftPlayerRealm>().current = realm; }
    assert_eq!(app.world().resource::<SoftPlayerRealm>().current, realm, "{place:?} dress realm");
    let mut bare = app.world_mut().query_filtered::<Entity, (With<Mesh3d>, Without<Visibility>)>();
    let bare: Vec<Entity> = bare.iter(app.world()).collect();
    for id in bare { app.world_mut().entity_mut(id).insert(Visibility::Inherited); }
    app.update(); app.update();
}
#[test]
fn char_model_f9_policy_c1_holds() { assert!(KNOWN_GAPS.contains(&("travelerdress", "CHAR-MODEL-1a"))); }
#[test]
fn c1_c2_c3_c6_per_place() {
    assert!(include_str!("entity_policy.rs").contains("assert_eq!(tells, 2 * LUNGE_TELL_DOTS as u32 + 4, \"C6 tell count (2×LUNGE_TELL_DOTS + 4)\")"));
    for preset in shared::local_settings::GraphicsPreset::ALL {
    let mut app = boot();
    let mut inner = shared::local_settings::LocalSettings::default();
    inner.set_graphics_preset(preset);
    app.insert_resource(crate::local_settings::LocalSettingsState { inner, dirty: false });
    for (place, realm, solids, _) in PLACES {
        enter(&mut app, place, realm);
        assert_declared(&mut app);
        let shown = shown_solids(&mut app);
        assert_eq!(shown.len(), solids, "C3 {place:?} {realm:?} shown solids");
        assert_spawn_clear(place, spawn_of(&app, place), &shown);
        assert_tells(&mut app);
    }
    }
}
#[test]
fn c4_c5_per_place() {
    for preset in shared::local_settings::GraphicsPreset::ALL {
    let mut app = boot();
    let mut inner = shared::local_settings::LocalSettings::default();
    inner.set_graphics_preset(preset);
    app.insert_resource(crate::local_settings::LocalSettingsState { inner, dirty: false });
    for (place, realm, _, count) in PLACES {
        enter(&mut app, place, realm);
        let (free, reached) = sweep(&shown_solids(&mut app), spawn_of(&app, place).xz());
        assert_eq!(pockets(&free, &reached), Vec::<String>::new(), "C4 trapped pocket in {place:?} {realm:?}");
        let uses = uses_of(&mut app, place);
        assert_eq!(uses.len(), count, "C5 {place:?} uses {:?}", uses.iter().map(|u| &u.0).collect::<Vec<_>>());
        assert_eq!(unreachable(&uses, &reached), Vec::<String>::new(), "C5 unreachable use in {place:?} {realm:?}");
    }
    }
}
#[test]
fn c4_c5_fail_first_fixtures() {
    let ring: Vec<(Vec2, f32)> = (0..24).map(|k| (Vec2::splat(10.0) + Vec2::from_angle(k as f32 * std::f32::consts::TAU / 24.0) * 2.0, BODY_R)).collect();
    let (free, reached) = sweep(&ring, Vec2::ZERO);
    let trapped = pockets(&free, &reached);
    assert!(trapped.len() == 1 && trapped[0].starts_with("pocket@10,9 "), "{trapped:?}");
    let (x, y, z) = WELL_ANCHORS[0];
    let node = Vec3::new(x, y, z);
    let (_, reached) = sweep(&[(node.xz(), HARVEST_REACH)], Vec2::ZERO);
    let uses = [
        ("SwallowedNode".to_string(), node, HARVEST_REACH, false),
        ("OutOfYard".to_string(), Vec3::new(PLAY_HALF + 4.0, y, 0.0), HARVEST_REACH, false),
        ("OpenNode".to_string(), Vec3::new(-10.0, y, -10.0), HARVEST_REACH, false),
    ];
    assert_eq!(unreachable(&uses, &reached), ["OutOfYard", "SwallowedNode"]);
}
/// A wall of discs across the yard whose end leaves a gap at the rail: shut inside the inset when the gap lies past it, open when it does not.
#[test]
fn c4_inset_shuts_a_rail_band_gap_and_keeps_a_wide_one() {
    for (top, want) in [(26.75, 1), (26.65, 0)] {
        for k in 0..4 {
            let (swap, s) = (k & 1 == 1, if k & 2 == 0 { 1.0 } else { -1.0 });
            let wall: Vec<(Vec2, f32)> = (0..37).map(|i| { let p = Vec2::new(10.0, s * (top - 1.5 * i as f32)); (if swap { p.yx() } else { p }, 0.7) }).collect();
            let (free, reached) = sweep(&wall, Vec2::ZERO);
            assert_eq!(pockets(&free, &reached).len(), want, "C4 inset: wall end {top}, orientation {k}");
        }
    }
}
/// EC-1c R-C: no belt trunk (r 0.18·s) reaches the plate inflated by BODY_R, so NoCollide on the belt hides no solid.
#[test]
fn ec_1c_belt_trunks_stay_off_the_plate() {
    use crate::sky_backdrop::{conifer_spots, CONIFER_COUNT, CONIFER_SEED};
    let on_plate: Vec<(i32, i32)> = conifer_spots(CONIFER_SEED, CONIFER_COUNT).iter()
        .filter(|(p, s)| p.x.abs().max(p.z.abs()) <= PLAY_HALF + BODY_R + 0.18 * s)
        .map(|(p, _)| (p.x.round() as i32, p.z.round() as i32)).collect();
    assert_eq!(on_plate, Vec::<(i32, i32)>::new(), "EC-1c belt trunks on the plate");
}

macro_rules! site {
    ($path:literal, $n:literal) => { ($path, include_str!($path).matches(MESH3D).count(), $n as usize) };
}

/// STONE-FOLIAGE-CLEAR-1: every sculpted courtyard tree planter part is declared NoCollide.
#[test]
fn sfc1_planter_parts_declared_no_collide() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .insert_resource(SoftPlayerRealm { current: Some(0) })
        .add_plugins(crate::stone_foliage_clear::StoneFoliageClearPlugin);
    app.update();
    let ids: Vec<Entity> = app
        .world_mut()
        .query_filtered::<Entity, With<crate::stone_foliage_clear::TreePlanterPart>>()
        .iter(app.world())
        .collect();
    assert_eq!(ids.len(), (crate::living_ecology::YARD_TREE_SPOTS.len() + crate::vegetation::FIELD_TREES.len()) * 3);
    for id in ids {
        assert_eq!(policy(app.world(), id).ok(), Some(Policy::NoCollide));
    }
}

#[test]
fn mesh3d_site_count_guard() {
    let rows = [
        site!("gltf_integration.rs", 1), site!("climate_plane.rs", 10), site!("combat_core.rs", 4), site!("depths_landing.rs", 5),
        site!("droid.rs", 3), site!("flow_weather.rs", 2), site!("grazer.rs", 1),
        site!("heartwood_lip.rs", 4), site!("heartwood_wards.rs", 1), site!("human_presence.rs", 9),
        site!("light_gen.rs", 4), site!("living_ecology.rs", 7), site!("local_human_sim.rs", 0), site!("loot_glow.rs", 1), site!("waypoint.rs", 1),
        site!("mercy_harvest_nodes.rs", 1), site!("sky_backdrop.rs", 6), site!("stone_ground.rs", 1),
        site!("vegetation.rs", 4), site!("water.rs", 3),
        site!("wood_expedition.rs", 1), site!("yard_regrowth.rs", 0), site!("class_kits.rs", 1), site!("homeland.rs", 1), site!("level_up.rs", 2), site!("fight_end.rs", 4), site!("hunt_skin.rs", 2), site!("ore_vein.rs", 1), site!("forge.rs", 0),
        site!("tend_feel.rs", 2), site!("combat_vfx.rs", 9), site!("combat_feel_vfx.rs", 7), site!("cam_move_polish.rs", 1), site!("atmos_light_sky.rs", 2), site!("water_weather.rs", 1), site!("world_props.rs", 1), site!("starting_quests.rs", 20), site!("worker_droid.rs", 12),
        site!("aim_assist.rs", 3), // AIM-ASSIST-1: gold assist ring, gold aim line, violet/steel AutoAim ring
        site!("endgame_arena.rs", 33), // ENDGAME-ARENA-1 + ARENA-ART-PASS-1: boundary pylons, perimeter markers, encounter targets & HP bars, dressed clearing, canon Prowler / Sentry bodies, cover
        site!("hero_armour.rs", 2), // WORLD-ART-HERO-1: sculpted hero armour kit & Sanctuary plaza torch lanterns
        site!("creator_preview.rs", 6), // CREATOR-PREVIEW-1: preview stage plinth and gold rim, plus the no-file fallback body; CREATOR-APPEARANCE-LOOK-1: freckle spheres on the hero face; CREATOR-HAIR-LOOK-1: sculpted hair curl mesh on the hero Head bone
        site!("stone_foliage_clear.rs", 3), // STONE-FOLIAGE-CLEAR-1: sculpted courtyard tree stone planters
        site!("the_well_hub.rs", 1),
        site!("quest_the_well.rs", 8), // QUEST-THE-WELL-1: three Prism Choir stations (5 parts each via one spawn site) and the Liaison quest marker // HUB-AMBROSIAN-1: sculpted Ambrosian capital hub The Well
        site!("taun_hub.rs", 1),
        site!("quest_taun.rs", 8), // QUEST-TAUN-1: three Nexus relay beacons (5 parts each via one spawn site) and the Relay Captain quest marker // HUB-TAUN-1: sculpted Quellorian orbital capital hub TAUN
        site!("brood_spire_hub.rs", 1),
        site!("quest_tbs.rs", 8), // QUEST-TBS-1: three psionic relay nodes (5 parts each via one spawn site) and the Dominion Commander quest marker // HUB-TBS-1: sculpted Draek orbital capital hub TBS
        site!("stalactite_city_hub.rs", 1),
        site!("quest_stalactite.rs", 8), // QUEST-STALACTITE-1: three frame conduit stations (5 parts each via one spawn site) and the Frame Steward quest marker // HUB-STALACTITE-1: sculpted Cydruid hollows capital hub Stalactite City
        site!("hub_liaisons.rs", 1), // HUB-LIAISONS-1: canon capital hub Liaison / Steward figures
        site!("unbound_camp.rs", 1), // UNBOUND-CAMP-1: Unbound camp landmark and Camp Keeper in Depths
        site!("salvage_compact.rs", 1), // SALVAGE-COMPACT-1: Rustgate salvage-yard outpost and Salvage Broker on Heartwood
        site!("cell_rack.rs", 6), // CELL-RACK-1: Power Cell Rack deck, frame, glow strip and cells on the Threshold shelf fringe
        site!("ledge_ramps.rs", 1), // LEDGE-ESCAPE-1: stepped stone ramp steps through the Sanctuary court riser
        site!("bladehold.rs", 3), // BLADEHOLD-1: Bladehold Korrath warband keep, Duel Warden, Champion and duel ring tells in Depths
        site!("quest_unbound.rs", 7), // UNBOUND-QUEST-1: three Dominion salvage caches (4 parts each via one spawn site) and the Camp Keeper quest marker
    ];
    for (name, got, want) in rows { assert_eq!(got, want, "{name}"); }
    let listed: Vec<&str> = rows.iter().map(|row| row.0).collect();
    fn walk(dir: &std::path::Path, listed: &[&str]) {
        for entry in std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()) {
            if entry.is_dir() { walk(&entry, listed); continue; }
            if entry.extension().and_then(|ext| ext.to_str()) != Some("rs") { continue; }
            let count = std::fs::read_to_string(&entry).unwrap().matches(MESH3D).count();
            let name = entry.file_name().unwrap().to_str().unwrap();
            assert!(count == 0 || listed.contains(&name), "C1 file gap: {name} has {count}");
        }
    }
    walk(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src").as_path(), &listed);
}
/// PLATE-EDGE-CUE-1 P3 — in plane and stone modes the 36 rim pieces are shown NoCollide, C1 holds, and the C3/C4/C5 rows stay.
#[test]
fn plate_edge_p3_rim_is_nocollide_in_plane_and_stone_modes() {
    use crate::stone_ground::{tests::{layout, scratch, write_pack, PNG_1X1}, StoneAssetDir};
    let dir = scratch("edge-p3");
    write_pack(&dir, &layout(), PNG_1X1);
    for stone in [false, true] {
        let mut app = boot_with(|app| if stone { app.init_asset::<Image>().insert_resource(StoneAssetDir(dir.clone())); });
        for (place, realm, solids, count) in PLACES {
            enter(&mut app, place, realm);
            assert_declared(&mut app);
            let ids = mesh_ids(&mut app);
            let world = app.world();
            let edge: Vec<Entity> = ids.into_iter().filter(|&id| world.get::<Name>(id).is_some_and(|n| n.as_str() == "PlateEdge")).collect();
            let ok = edge.iter().all(|&id| policy(world, id).ok() == Some(Policy::NoCollide) && shown(world, id));
            assert!(edge.len() == 36 && ok, "stone={stone} {place:?} {realm:?} rim {} nocollide+shown {ok}", edge.len());
            let mut tiles = app.world_mut().query::<(Entity, &StoneGroundTile)>();
            let tiles: Vec<Entity> = tiles.iter(app.world()).map(|(id, _)| id).collect();
            let lit = tiles.iter().filter(|&&id| shown(app.world(), id)).count();
            let want = if stone && place == PlaceId::Sanctuary && matches!(realm, None | Some(0)) { 64 } else { 0 };
            assert_eq!((tiles.len(), lit), (if stone { 64 } else { 0 }, want), "stone={stone} {place:?} {realm:?} tiles");
            let shown = shown_solids(&mut app);
            assert_eq!(shown.len(), solids, "stone={stone} C3 {place:?} {realm:?} shown solids");
            let (free, reached) = sweep(&shown, spawn_of(&app, place).xz());
            assert_eq!(pockets(&free, &reached), Vec::<String>::new(), "stone={stone} C4 {place:?} {realm:?}");
            let uses = uses_of(&mut app, place);
            assert_eq!(uses.len(), count, "stone={stone} C5 {place:?} {realm:?} uses");
            assert_eq!(unreachable(&uses, &reached), Vec::<String>::new(), "stone={stone} C5 {place:?} {realm:?}");
        }
    }
}
/// PARK-DEAD-1 orphan guard. Every `.rs` under `client/src` outside `_parked/` must be reachable from a
/// `mod` line (or a `#[path]` mod) starting at lib.rs or main.rs, and nothing reachable may sit in `_parked/`.
#[test]
fn park_dead_1_every_unparked_src_rs_is_in_a_mod_tree() {
    park_dead_check(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"));
}

/// The PARK-DEAD-1 walk and both asserts, over any `src` dir: the real tree, or a G1 fixture tree.
fn park_dead_check(src: &std::path::Path) {
    use std::{collections::BTreeSet, path::{Path, PathBuf}};
    let (mut seen, mut stack) = (BTreeSet::<PathBuf>::new(), vec![src.join("lib.rs"), src.join("main.rs")]);
    while let Some(file) = stack.pop() {
        if !file.is_file() || !seen.insert(file.clone()) { continue; }
        let dir = file.parent().unwrap().to_path_buf();
        let stem = file.file_stem().unwrap().to_str().unwrap();
        let child = if ["lib", "main", "mod"].contains(&stem) { dir.clone() } else { dir.join(stem) };
        for (inline, name, path_attr) in mod_file_decls(&std::fs::read_to_string(&file).unwrap()) {
            let base = inline.iter().fold(child.clone(), |d, m| d.join(m));
            let flat = base.join(format!("{name}.rs"));
            stack.push(match path_attr {
                Some(p) if inline.is_empty() => dir.join(p),
                Some(p) => base.join(p),
                None if flat.is_file() => flat,
                None => base.join(&name).join("mod.rs"),
            });
        }
    }
    fn walk(dir: &Path, parked: &Path, out: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()) {
            if entry == parked { continue; }
            if entry.is_dir() { walk(&entry, parked, out); }
            else if entry.extension().and_then(|e| e.to_str()) == Some("rs") { out.push(entry); }
        }
    }
    let mut all = Vec::new();
    walk(&src, &src.join("_parked"), &mut all);
    let seen: BTreeSet<PathBuf> = seen.iter().map(|p| p.canonicalize().unwrap()).collect();
    let mut orphans: Vec<String> = all.iter().filter(|p| !seen.contains(&p.canonicalize().unwrap()))
        .map(|p| p.strip_prefix(&src).unwrap().display().to_string()).collect();
    orphans.sort();
    assert!(orphans.is_empty(), "{} unparked orphan .rs (move to client/src/_parked/): {orphans:?}", orphans.len());
    let parked = src.join("_parked").canonicalize().unwrap();
    let reached: Vec<String> = seen.iter().filter(|p| p.starts_with(&parked)).map(|p| p.display().to_string()).collect();
    assert!(reached.is_empty(), "{} parked .rs reached by a mod or #[path] (un-park it instead): {reached:?}", reached.len());
}

/// G1: the reverse `_parked` assert on a temp tree. Unwired parked files pass; a `#[path]` or `mod` into `_parked/` must fail.
#[test]
fn park_guard_reverse_parked_fixture() {
    let root = std::env::temp_dir().join(format!("powrush-pg-g1-{}", std::process::id()));
    struct Tmp(std::path::PathBuf);
    impl Drop for Tmp { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }
    let _tmp = Tmp(root.clone());
    let fails = |lib: &str| {
        let src = root.join("src");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(src.join("_parked")).unwrap();
        for (f, body) in [("lib.rs", lib), ("main.rs", ""), ("live.rs", ""), ("_parked/zz_p.rs", ""), ("_parked/mod.rs", "")] { std::fs::write(src.join(f), body).unwrap(); }
        std::panic::catch_unwind(|| park_dead_check(&src)).err().map(|e| e.downcast_ref::<String>().cloned().unwrap_or_default())
    };
    let parked = |m: Option<String>, f: &str| m.is_some_and(|m| m.starts_with("1 parked .rs reached") && m.contains(f));
    assert_eq!(fails("mod live;"), None, "G1a clean tree, unwired parked files pass");
    assert!(parked(fails("mod live;\n#[path = \"_parked/zz_p.rs\"] mod zz_p;"), "zz_p.rs"), "G1b #[path] into _parked/ must fail");
    assert!(parked(fails("mod live;\nmod _parked;"), "mod.rs"), "G1c mod _parked; must fail");
    assert!(fails("").is_some_and(|m| m.starts_with("1 unparked orphan")), "G1d orphan assert still runs");
}

#[derive(PartialEq)]
enum ModTok { Ident(String), Str(String), Punct(char) }

/// Rust tokens minus comments (`//`, nested `/* */`), with string, raw string, byte and char literals kept whole.
fn mod_tokens(text: &str) -> Vec<ModTok> {
    let (c, mut i, mut out) = (text.chars().collect::<Vec<char>>(), 0, Vec::new());
    let at = |i: usize| c.get(i).copied().unwrap_or('\0');
    while i < c.len() {
        let ch = c[i];
        if ch.is_whitespace() { i += 1; }
        else if ch == '/' && at(i + 1) == '/' { while i < c.len() && c[i] != '\n' { i += 1; } }
        else if ch == '/' && at(i + 1) == '*' {
            let (mut depth, mut j) = (1, i + 2);
            while j < c.len() && depth > 0 {
                if c[j] == '/' && at(j + 1) == '*' { depth += 1; j += 2; }
                else if c[j] == '*' && at(j + 1) == '/' { depth -= 1; j += 2; } else { j += 1; }
            }
            i = j;
        } else if ch == '"' || (matches!(ch, 'r' | 'b' | 'c') && (at(i + 1) == '"' || at(i + 1) == '#'
            || (ch == 'b' && at(i + 1) == 'r' && matches!(at(i + 2), '"' | '#')))) {
            let mut j = i;
            while c[j] != '"' && c[j] != '#' { j += 1; }
            let hashes = { let s = j; while at(j) == '#' { j += 1; } j - s };
            if at(j) != '"' { if ch == 'r' { i += 2; } else { out.push(ModTok::Ident(ch.to_string())); i += 1; } continue; } // r#ident
            let raw = hashes > 0 || c[i..j].contains(&'r');
            let (start, mut k) = (j + 1, j + 1);
            while k < c.len() {
                if !raw && c[k] == '\\' { k += 2; continue; }
                if c[k] == '"' && (0..hashes).all(|h| at(k + 1 + h) == '#') { break; }
                k += 1;
            }
            out.push(ModTok::Str(c[start..k.min(c.len())].iter().collect()));
            i = k + 1 + hashes;
        } else if ch == '\'' {
            if at(i + 1) == '\\' { let mut j = i + 3; while j < c.len() && c[j] != '\'' { j += 1; } i = j + 1; }
            else if at(i + 2) == '\'' { i += 3; }
            else { i += 1; while at(i).is_alphanumeric() || at(i) == '_' { i += 1; } }
        } else if ch.is_alphanumeric() || ch == '_' {
            let s = i;
            while at(i).is_alphanumeric() || at(i) == '_' { i += 1; }
            out.push(ModTok::Ident(c[s..i].iter().collect()));
        } else { out.push(ModTok::Punct(ch)); i += 1; }
    }
    out
}

/// File-backed `mod name;` decls as (enclosing inline mods, name, `#[path]`). `mod x { .. }` blocks nest; cfg is ignored.
fn mod_file_decls(text: &str) -> Vec<(Vec<String>, String, Option<String>)> {
    let (t, mut i, mut out) = (mod_tokens(text), 0, Vec::new());
    let (mut depth, mut inline, mut path) = (0usize, Vec::<(String, usize)>::new(), None::<String>);
    let ident = |i: usize| match t.get(i) { Some(ModTok::Ident(s)) => Some(s.as_str()), _ => None };
    while i < t.len() {
        match &t[i] {
            ModTok::Punct('#') if t.get(i + 1) == Some(&ModTok::Punct('[')) => {
                if ident(i + 2) == Some("path") && t.get(i + 3) == Some(&ModTok::Punct('=')) {
                    if let Some(ModTok::Str(p)) = t.get(i + 4) { path = Some(p.clone()); }
                }
                let mut b = 0;
                while i < t.len() {
                    if t[i] == ModTok::Punct('[') { b += 1; }
                    if t[i] == ModTok::Punct(']') { b -= 1; if b == 0 { break; } }
                    i += 1;
                }
            }
            ModTok::Ident(k) if k == "mod" => if let Some(name) = ident(i + 1) {
                match t.get(i + 2) {
                    Some(ModTok::Punct(';')) => out.push((inline.iter().map(|m| m.0.clone()).collect(), name.to_string(), path.take())),
                    Some(ModTok::Punct('{')) => { inline.push((name.to_string(), depth)); depth += 1; path = None; i += 1; }
                    _ => {}
                }
                i += 1;
            },
            ModTok::Punct('{') => { depth += 1; path = None; }
            ModTok::Punct('}') => { depth = depth.saturating_sub(1); path = None; if inline.last().is_some_and(|m| m.1 == depth) { inline.pop(); } }
            ModTok::Punct(';') => path = None,
            _ => {}
        }
        i += 1;
    }
    out
}

/// Orphan-guard parser fixtures: comments, literals and inline blocks never yield a false `mod` decl.
#[test]
fn park_guard_mod_parse_fixtures() {
    let names = |s: &str| mod_file_decls(s).into_iter().map(|(inl, n, p)| format!("{}{n}{}", inl.iter().map(|m| format!("{m}::")).collect::<String>(), p.map_or(String::new(), |p| format!("@{p}")))).collect::<Vec<_>>();
    assert_eq!(names("/*\nmod m9;\n*/ mod a; // mod b;\n/* /* nested */ mod c; */ mod d;"), ["a", "d"], "F1 M9 block + line + nested comments");
    assert_eq!(names("#[cfg(any())] mod m8 { mod inner; }\nmod after;"), ["m8::inner", "after"], "F2 M8 cfg'd inline block");
    assert_eq!(names("#[cfg(test)]\nmod tests { use super::*; fn f() { let _ = '{'; } mod deep { mod x; } }\nmod y;"), ["tests::deep::x", "y"], "F3 inline tests block, char brace");
    assert_eq!(names("const A: &str = \"mod s1; {\";\nconst B: &str = r#\"mod s2; \"} {\"#;\nconst C: &[u8] = br\"mod s3;\";\nconst D: char = '\"';\nfn l<'a>(x: &'a str) {}\nmod z;"), ["z"], "F4 strings, raw strings, char, lifetime");
    assert_eq!(names("#[path = \"gltf_integration.rs\"]\npub(crate) mod gltf;\n#[path = \"x.rs\"] fn f() {}\nmod q;\n#[cfg(feature = \"steam\")]\n#[allow(dead_code)] pub mod s;"), ["gltf@gltf_integration.rs", "q", "s"], "F5 #[path], pub(crate), stale path cleared, stacked cfg attrs");
    assert_eq!(names("#![cfg(test)]\n//! mod doc;\n/// mod doc2;\nmod real;\nmod r#match;"), ["real", "match"], "F6 inner attr, doc comments, raw ident");
    assert_eq!(names("#[cfg(any())] mod zz { const Q: [char; 2] = ['\\'','}']; mod inner; }\nmod after;"), ["zz::inner", "after"], "F7 P3 escaped-quote char then close-brace char must not close the block");
    assert_eq!(names("mod zz { const Q: [char; 2] = ['\\'','{']; mod inner; }\nmod after;"), ["zz::inner", "after"], "F8 P4 escaped-quote char then open-brace char must not open a block");
    assert_eq!(names("mod w { const E: [char; 4] = ['\\\\','}','\\n','}']; const U: char = '\\u{7D}'; const B: (u8, char) = (b'\\'','}'); mod x; }\nmod z;"), ["w::x", "z"], "F9 backslash, newline, unicode and byte escapes");
    assert_eq!(names("mod w { fn f() -> char {'\\n'} fn g() -> char {'\\''} fn h() -> char {'x'} mod x; }\nmod z;"), ["w::x", "z"], "F10 X1 char literal directly before a close brace");
}

#[test]
fn creator_hair_look_1_freckles_and_hair_curl_meshes_are_no_collide() {
    let mut world = World::new();
    for name in [
        "HeroAppearanceFreckles",
        "HeroAppearanceFreckle0",
        "HeroAppearanceFreckle7",
        "HeroAppearanceHair",
    ] {
        let id = world.spawn((Mesh3d::default(), Name::new(name))).id();
        assert_eq!(policy(&world, id).ok(), Some(Policy::NoCollide), "{name}");
    }
}


/// WORLD-RULES-CHECK-1: read-only snapshot of the declared walk-through gaps
/// (mesh key, owning card) for the test-only map validator.
pub(crate) fn world_rules_known_gaps() -> Vec<(&'static str, &'static str)> {
    KNOWN_GAPS.to_vec()
}

/// WORLD-RULES-CHECK-1: read-only snapshot of every shown mesh in one
/// place, preset and realm, as (name, world x, world z), from the isolated
/// boot above. The map validator uses it to count visible bound markers.
pub(crate) fn world_rules_shown_meshes(
    place: PlaceId,
    realm: Option<u8>,
    preset: shared::local_settings::GraphicsPreset,
) -> Vec<(String, f32, f32)> {
    let mut app = boot();
    let mut inner = shared::local_settings::LocalSettings::default();
    inner.set_graphics_preset(preset);
    app.insert_resource(crate::local_settings::LocalSettingsState { inner, dirty: false });
    enter(&mut app, place, realm);
    let ids = mesh_ids(&mut app);
    let world = app.world();
    let mut out: Vec<(String, f32, f32)> = ids
        .into_iter()
        .filter(|&id| shown(world, id))
        .filter_map(|id| {
            let t = world
                .get::<GlobalTransform>(id)
                .map(|g| g.translation())
                .or_else(|| world.get::<Transform>(id).map(|t| t.translation))?;
            let name = ancestor_name(world, id).unwrap_or_default();
            Some((name, t.x, t.z))
        })
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.total_cmp(&b.2)));
    out
}
