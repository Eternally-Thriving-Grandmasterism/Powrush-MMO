//! ORE-VEIN-1 — ore veins in Sanctuary and Heartwood, the RuneScape/WoW gather step that feeds FORGE-1. A few veins stand in each
//! Place: walk within E reach and the label over the vein reads "Hold E Mine" (HUNT-SKIN-1's "Hold E Skin" cadence); a 1.2 s hold
//! mines 1 Ore (a new Inventory material, cap 50 like Hide and Scrap) and 15 Mining XP (a seventh skill, counted in Total Level).
//! The mined vein tires (its crystals shrink) and regrows after REGROW_SECS, like the glows. E keeps HUNT-SKIN-1's one-owner rule: a
//! glow in reach, another Use, a find gem, or a body or scrap in reach keeps E; the vein takes it after those. At 50 Ore a try shows
//! "Inventory full" and nothing is mined. Ore and Mining XP are saved with the session; older saves load zero.

use bevy::prelude::*;
use shared::hex_travel::PlaceId;

use crate::fight_end::{DROP_GROW, TAKE_REACH};
use crate::find_label::{MarkVerb, WorldMark};
use crate::first_harvest_epiphany::FirstHarvestEpiphany;
use crate::hex_travel::HexTravelState;
use crate::human_presence::SoftPresence;
use crate::hunt_skin::{add_capped, Materials, ADDED_SECS, INVENTORY_FULL, MATERIAL_CAP};
use crate::input::PlayerInput;
use crate::mercy_harvest_nodes::NearbyMercyNode;
use crate::skill_xp::{SkillXp, MINING};

/// How long E is held to mine a vein: the skin hold's own length (HUNT-SKIN-1 SKIN_SECS).
pub const MINE_SECS: f32 = crate::hunt_skin::SKIN_SECS;
/// Seconds a mined vein stays tired before it regrows (playtest placeholder).
pub const REGROW_SECS: f32 = 30.0;
/// One mine gives this much Ore.
pub const ORE_PER_MINE: u32 = 1;
/// Mining XP for one mine (playtest placeholder, like XP_PER_SKIN).
pub const XP_PER_MINE: u32 = 15;
/// Plain names (Sherif's veto): the vein as its label names it, the material as the added line and the Inventory say it.
pub const ORE_VEIN: &str = "Ore Vein";
pub const ORE: &str = "Ore";
/// Metres above the vein's centre that the label sits.
pub const VEIN_LIFT: f32 = 1.6;
/// The crystals' scale while the vein is tired.
pub const TIRED_SCALE: f32 = 0.3;

/// Where the veins stand (x, z): a few in Sanctuary and in Heartwood (LOOP-PLAN.md:104), clear of the spawn seat, the fight homes and
/// the Sentry. None in Depths, whose three "vein" crystals are DEPTHS-PURPOSE-1's tended lantern veins.
/// SANCTUARY-ORE-OUTCROPS-1: Sanctuary starter veins stand on the rocky court rim outside the 56 m cobblestone plate
/// (docs/design/STARTING_AREAS_GDD.md:85-88, "No wild resources on the plaza"), on shelf 0 so they stay grounded.
pub const SANCTUARY_VEINS: [[f32; 2]; 3] = [[34.0, 0.0], [-34.0, 0.0], [0.0, 34.0]];
pub const HEARTWOOD_VEINS: [[f32; 2]; 3] = [[4.5, -4.0], [-5.0, -5.0], [7.0, -9.0]];
pub fn vein_spots(place: PlaceId) -> &'static [[f32; 2]] {
    match place {
        PlaceId::Sanctuary => &SANCTUARY_VEINS,
        PlaceId::Heartwood => &HEARTWOOD_VEINS,
        PlaceId::Depths | PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity => &[],
    }
}


/// SANCTUARY-ORE-TERRAIN-1: rocky hill-foot apron radius around each Sanctuary rim vein.
pub const OUTCROP_RADIUS: f32 = 3.4;

/// Root of one Sanctuary rim rock outcrop. The core and back rock block the body; low scree stays walkable.
#[derive(Component, Debug)]
pub struct SanctuaryOreOutcrop {
    pub x: f32,
    pub z: f32,
    pub radius: f32,
}

pub fn sanctuary_outcrop_spots() -> [[f32; 2]; 3] {
    SANCTUARY_VEINS
}

/// One look-only stone in a Sanctuary rim hill-foot outcrop, in the outcrop's local frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OutcropPiece {
    pub kind: OutcropKind,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub yaw: f32,
    pub scale: Vec3,
    /// Horizontal reach of this piece from the vein centre, including its own size.
    pub reach: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutcropKind {
    Ledge,
    Boulder,
    Scree,
    Seam,
}

/// Deterministic hill-foot layout for one rim vein. Plaza-facing sector stays open.
pub fn sanctuary_outcrop_layout(x: f32, z: f32) -> Vec<OutcropPiece> {
    let toward_plaza = Vec2::new(-x, -z).normalize_or_zero();
    let away = -toward_plaza;
    let side = Vec2::new(-away.y, away.x);
    let mut out = Vec::new();
    let push = |out: &mut Vec<OutcropPiece>, kind: OutcropKind, local: Vec2, y: f32, yaw: f32, scale: Vec3, radius: f32| {
        let reach = local.length() + radius;
        out.push(OutcropPiece { kind, x: local.x, y, z: local.y, yaw, scale, reach });
    };
    // Stepped bedrock ledges rising behind the vein, away from the plaza.
    let ledges = [
        (0.70_f32, 0.22, 1.55, 1.15, 1.25, 0.78),
        (1.25, 0.55, 1.25, 1.45, 1.05, 0.64),
        (1.75, 0.95, 0.95, 1.70, 0.85, 0.50),
    ];
    for (i, (back, _y, sx, sy, sz, _rad)) in ledges.iter().enumerate() {
        let local = away * *back + side * (if i == 1 { 0.18 } else { -0.12 });
        let seat = 0.72 * *sy * 0.78;
        push(&mut out, OutcropKind::Ledge, local, seat, away.y.atan2(away.x) + i as f32 * 0.35, Vec3::new(*sx, *sy, *sz), 0.72 * sx.max(*sz));
    }
    // Flanking weathered boulders, varied scale and turn, kept off the plaza approach.
    let boulders = [
        (-1.15_f32, 0.85, 1.05, 0.62, 0.95, 0.50),
        (1.25, 0.70, 0.88, 0.70, 0.80, 0.46),
        (-0.55, 1.55, 1.20, 0.78, 1.05, 0.56),
        (0.70, 1.70, 0.82, 0.58, 0.74, 0.42),
        (-1.70, 0.15, 0.70, 0.48, 0.66, 0.36),
        (1.85, 0.05, 0.64, 0.52, 0.60, 0.34),
    ];
    for (i, (s, back, sx, sy, sz, _rad)) in boulders.iter().enumerate() {
        let local = side * *s + away * *back;
        if local.normalize_or_zero().dot(toward_plaza) > 0.55 {
            continue;
        }
        push(
            &mut out,
            OutcropKind::Boulder,
            local,
            0.46 * *sy * 0.72,
            i as f32 * 0.9 + 0.4,
            Vec3::new(*sx, *sy, *sz),
            0.46 * sx.max(*sz),
        );
    }
    // Scree apron tapering outward, still inside the vegetation pad.
    let scree = [
        (-1.9_f32, -0.15, 0.9),
        (-1.4, 1.15, 1.05),
        (-0.4, 1.85, 0.8),
        (0.6, 1.95, 1.0),
        (1.5, 1.20, 0.85),
        (2.05, -0.05, 0.75),
        (-2.15, 0.55, 0.7),
        (2.20, 0.45, 0.72),
        (0.1, 2.35, 0.65),
    ];
    for (i, (s, back, sc)) in scree.iter().enumerate() {
        let local = side * *s + away * *back;
        if local.normalize_or_zero().dot(toward_plaza) > 0.62 {
            continue;
        }
        push(
            &mut out,
            OutcropKind::Scree,
            local,
            0.22 * 0.42 * *sc * 0.7,
            i as f32 * 0.55,
            Vec3::new(*sc, 0.42 * *sc, *sc * 0.85),
            0.22 * sc,
        );
    }
    // Embedded ore seams on the back rock face.
    let seams = [(-0.22_f32, 0.55, 0.48), (0.18, 0.85, 0.78), (-0.05, 1.20, 1.12)];
    for (i, (s, back, y)) in seams.iter().enumerate() {
        let local = side * *s + away * *back;
        push(
            &mut out,
            OutcropKind::Seam,
            local,
            *y,
            away.y.atan2(away.x) + 0.2 * i as f32,
            Vec3::new(1.8, 0.55, 0.7),
            0.16 * 1.8,
        );
    }
    out
}


/// SANCTUARY-ORE-COLLIDE-1: core disk radius. Its plaza-facing edge sits just outside the front ledge.
pub const OUTCROP_CORE_RADIUS: f32 = 1.90;
/// Metres the core disk reaches past the vein centre toward the plaza.
pub const OUTCROP_CORE_PLAZA_EDGE: f32 = 0.50;

/// SANCTUARY-ORE-COLLIDE-1: solid disks for the core and back rock of each Sanctuary rim outcrop.
/// Ledges and flanking boulders block the body. Low scree and embedded ore seams stay walkable.
pub fn sanctuary_outcrop_solids() -> Vec<(Vec2, f32)> {
    let mut out = Vec::new();
    for [x, z] in SANCTUARY_VEINS {
        for piece in sanctuary_outcrop_layout(x, z) {
            if !matches!(piece.kind, OutcropKind::Ledge | OutcropKind::Boulder) {
                continue;
            }
            let local = Vec2::new(piece.x, piece.z);
            let radius = (piece.reach - local.length()).max(0.05);
            out.push((Vec2::new(x + piece.x, z + piece.z), radius));
        }
        // One disk on the plaza axis, so a straight walk from the plaza meets the
        // front face head-on and stays there instead of sliding off an offset ledge.
        let away = Vec2::new(x, z).normalize_or_zero();
        let back = OUTCROP_CORE_RADIUS - OUTCROP_CORE_PLAZA_EDGE;
        let center = Vec2::new(x, z) + away * back;
        out.push((center, OUTCROP_CORE_RADIUS));
    }
    out
}

fn spawn_sanctuary_outcrops(cmd: &mut Commands, meshes: &mut Assets<Mesh>, mats: &mut Assets<StandardMaterial>) {
    let ledge = meshes.add(crate::prop_shapes::rock_mesh(0.72));
    let boulder = meshes.add(crate::prop_shapes::rock_mesh(0.46));
    let scree = meshes.add(crate::prop_shapes::rock_mesh(0.22));
    let seam = meshes.add(crate::prop_shapes::rock_mesh(0.16));
    let slate = mats.add(StandardMaterial {
        base_color: Color::srgb(crate::world_props::VEIN_SLATE[0], crate::world_props::VEIN_SLATE[1], crate::world_props::VEIN_SLATE[2]),
        metallic: 0.08,
        perceptual_roughness: 0.88,
        ..default()
    });
    let obsidian = mats.add(StandardMaterial {
        base_color: Color::srgb(crate::world_props::VEIN_OBSIDIAN[0], crate::world_props::VEIN_OBSIDIAN[1], crate::world_props::VEIN_OBSIDIAN[2]),
        metallic: 0.22,
        perceptual_roughness: 0.48,
        ..default()
    });
    let warm = mats.add(StandardMaterial {
        base_color: Color::srgb(0.34, 0.28, 0.30),
        metallic: 0.06,
        perceptual_roughness: 0.92,
        ..default()
    });
    let gold = mats.add(StandardMaterial {
        base_color: Color::srgb(crate::world_props::SEAM_GOLD[0], crate::world_props::SEAM_GOLD[1], crate::world_props::SEAM_GOLD[2]),
        emissive: LinearRgba::rgb(1.4, 0.95, 0.18),
        metallic: 0.45,
        perceptual_roughness: 0.35,
        ..default()
    });
    for [x, z] in sanctuary_outcrop_spots() {
        let ground = crate::terrain::terrace_height(x, z);
        cmd.spawn((
            SanctuaryOreOutcrop { x, z, radius: OUTCROP_RADIUS },
            Name::new("SanctuaryOreOutcrop"),
            Transform::from_xyz(x, ground, z),
            Visibility::Visible,
            crate::human_presence::CamSeeThrough,
        ))
        .with_children(|c| {
            for (i, piece) in sanctuary_outcrop_layout(x, z).into_iter().enumerate() {
                let (mesh, mat) = match piece.kind {
                    OutcropKind::Ledge => (ledge.clone(), if i % 2 == 0 { slate.clone() } else { obsidian.clone() }),
                    OutcropKind::Boulder => (boulder.clone(), if i % 3 == 0 { warm.clone() } else if i % 2 == 0 { obsidian.clone() } else { slate.clone() }),
                    OutcropKind::Scree => (scree.clone(), slate.clone()),
                    OutcropKind::Seam => (seam.clone(), gold.clone()),
                };
                crate::world_props::part(
                    c,
                    mesh,
                    mat,
                    Transform::from_xyz(piece.x, piece.y, piece.z)
                        .with_rotation(Quat::from_rotation_y(piece.yaw))
                        .with_scale(piece.scale),
                );
            }
        });
    }
}


/// Root of one Heartwood yard rock outcrop. Same hill-foot layout as the Sanctuary rim.
#[derive(Component, Debug)]
pub struct HeartwoodOreOutcrop {
    pub x: f32,
    pub z: f32,
    pub radius: f32,
}

pub fn heartwood_outcrop_spots() -> [[f32; 2]; 3] {
    HEARTWOOD_VEINS
}

/// Heartwood uses the Sanctuary hill-foot layout, oriented toward the open yard
/// at the origin so the glowing seam and the front mining reach stay clear.
pub fn heartwood_outcrop_layout(x: f32, z: f32) -> Vec<OutcropPiece> {
    sanctuary_outcrop_layout(x, z)
}

/// Solid disks for the core and back rock of each Heartwood yard outcrop.
/// Low scree and embedded ore seams stay walkable.
pub fn heartwood_outcrop_solids() -> Vec<(Vec2, f32)> {
    let mut out = Vec::new();
    for [x, z] in HEARTWOOD_VEINS {
        for piece in heartwood_outcrop_layout(x, z) {
            if !matches!(piece.kind, OutcropKind::Ledge | OutcropKind::Boulder) {
                continue;
            }
            let local = Vec2::new(piece.x, piece.z);
            let radius = (piece.reach - local.length()).max(0.05);
            out.push((Vec2::new(x + piece.x, z + piece.z), radius));
        }
        let away = Vec2::new(x, z).normalize_or_zero();
        let back = OUTCROP_CORE_RADIUS - OUTCROP_CORE_PLAZA_EDGE;
        let center = Vec2::new(x, z) + away * back;
        out.push((center, OUTCROP_CORE_RADIUS));
    }
    out
}

fn spawn_heartwood_outcrops(
    cmd: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &mut Assets<StandardMaterial>,
) {
    let ledge = meshes.add(crate::prop_shapes::rock_mesh(0.72));
    let boulder = meshes.add(crate::prop_shapes::rock_mesh(0.46));
    let scree = meshes.add(crate::prop_shapes::rock_mesh(0.22));
    let seam = meshes.add(crate::prop_shapes::rock_mesh(0.16));
    // Mossy slate and forest granite: cool slate with a green-grey cast, never brown.
    let moss = mats.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.36, 0.38),
        metallic: 0.06,
        perceptual_roughness: 0.90,
        ..default()
    });
    let granite = mats.add(StandardMaterial {
        base_color: Color::srgb(0.30, 0.36, 0.46),
        metallic: 0.10,
        perceptual_roughness: 0.78,
        ..default()
    });
    let deep = mats.add(StandardMaterial {
        base_color: Color::srgb(0.16, 0.22, 0.32),
        metallic: 0.16,
        perceptual_roughness: 0.55,
        ..default()
    });
    let gold = mats.add(StandardMaterial {
        base_color: Color::srgb(
            crate::world_props::SEAM_GOLD[0],
            crate::world_props::SEAM_GOLD[1],
            crate::world_props::SEAM_GOLD[2],
        ),
        emissive: LinearRgba::rgb(1.4, 0.95, 0.18),
        metallic: 0.45,
        perceptual_roughness: 0.35,
        ..default()
    });
    for [x, z] in heartwood_outcrop_spots() {
        let ground = crate::terrain::terrace_height(x, z);
        cmd.spawn((
            HeartwoodOreOutcrop {
                x,
                z,
                radius: OUTCROP_RADIUS,
            },
            Name::new("HeartwoodOreOutcrop"),
            Transform::from_xyz(x, ground, z),
            Visibility::Visible,
            crate::human_presence::CamSeeThrough,
        ))
        .with_children(|c| {
            for (i, piece) in heartwood_outcrop_layout(x, z).into_iter().enumerate() {
                let (mesh, mat) = match piece.kind {
                    OutcropKind::Ledge => (
                        ledge.clone(),
                        if i % 2 == 0 { moss.clone() } else { granite.clone() },
                    ),
                    OutcropKind::Boulder => (
                        boulder.clone(),
                        if i % 3 == 0 {
                            deep.clone()
                        } else if i % 2 == 0 {
                            granite.clone()
                        } else {
                            moss.clone()
                        },
                    ),
                    OutcropKind::Scree => (scree.clone(), moss.clone()),
                    OutcropKind::Seam => (seam.clone(), gold.clone()),
                };
                crate::world_props::part(
                    c,
                    mesh,
                    mat,
                    Transform::from_xyz(piece.x, piece.y, piece.z)
                        .with_rotation(Quat::from_rotation_y(piece.yaw))
                        .with_scale(piece.scale),
                );
            }
        });
    }
}

/// An ore vein: mine is how long E has been held on it; tired counts down the seconds until it regrows (0 = ready).
#[derive(Component, Debug, Default)]
pub struct OreVein { pub mine: f32, pub tired: f32 }
/// The vein's crystal cluster (child), scaled down while tired.
#[derive(Component, Debug)]
pub struct VeinCrystals;

/// E belongs to a vein: it is ready (not tired), the player is within the one E reach, there is room for Ore, and nothing else owns E.
pub fn vein_gets_e(dist: f32, tired: f32, room: bool, owned_elsewhere: bool) -> bool { tired <= 0.0 && dist <= TAKE_REACH && room && !owned_elsewhere }
/// True when a player holds E on a ready vein in reach while Ore is already at MATERIAL_CAP.
pub fn vein_hits_cap(dist: f32, tired: f32, room: bool, owned_elsewhere: bool, held: bool) -> bool { tired <= 0.0 && dist <= TAKE_REACH && !room && !owned_elsewhere && held }

/// One frame of the mine hold: the new progress and whether the mine is done. Letting go, or E not being the vein's, starts over.
pub fn mine_step(progress: f32, held: bool, claimed: bool, dt: f32) -> (f32, bool) {
    if !(held && claimed) { return (0.0, false); }
    let p = progress + dt;
    if p >= MINE_SECS { (0.0, true) } else { (p, false) }
}

/// One frame of a tired vein: the seconds left.
pub fn regrow_step(tired: f32, dt: f32) -> f32 { (tired - dt).max(0.0) }

/// The crystal cluster's scale: full when ready, small while tired.
pub fn crystal_scale(tired: f32) -> f32 { if tired > 0.0 { TIRED_SCALE } else { 1.0 } }

#[derive(Resource, Default)]
struct VeinsPlaced(Option<PlaceId>);

type Assets3d<'w> = (Option<ResMut<'w, Assets<Mesh>>>, Option<ResMut<'w, Assets<StandardMaterial>>>);

/// Keeps the current Place's veins standing: on the first frame and whenever the Place changes, the old veins go and this Place's
/// veins rise, ready.
fn place_veins(
    mut cmd: Commands,
    travel: Option<Res<HexTravelState>>,
    mut placed: ResMut<VeinsPlaced>,
    old: Query<Entity, With<OreVein>>,
    old_rock: Query<Entity, With<SanctuaryOreOutcrop>>,
    old_heartwood_rock: Query<Entity, With<HeartwoodOreOutcrop>>,
    (meshes, mats): Assets3d,
) {
    let Some(travel) = travel else { return };
    let place = travel.current;
    if placed.0 == Some(place) { return; }
    placed.0 = Some(place);
    for e in &old { cmd.entity(e).despawn(); }
    for e in &old_rock { cmd.entity(e).despawn(); }
    for e in &old_heartwood_rock { cmd.entity(e).despawn(); }
    let (Some(mut meshes), Some(mut mats)) = (meshes, mats) else { return };
    let kit = crate::world_props::VeinKit::build(&mut meshes, &mut mats);
    for [x, z] in vein_spots(place) {
        cmd.spawn((
            OreVein::default(),
            crate::human_presence::CamSeeThrough, // a vein never pulls the camera
            WorldMark { place, age: DROP_GROW, name: ORE_VEIN, verb: MarkVerb::Mine, lift: VEIN_LIFT, claimed: false },
            Name::new("OreVein"),
            Transform::from_xyz(*x, 0.0, *z),
            Visibility::Visible,
        ))
        .with_children(|c| crate::world_props::spawn_vein(c, &kit));
    }
    if place == PlaceId::Sanctuary {
        spawn_sanctuary_outcrops(&mut cmd, &mut meshes, &mut mats);
    }
    if place == PlaceId::Heartwood {
        spawn_heartwood_outcrops(&mut cmd, &mut meshes, &mut mats);
    }
}

pub(crate) type VeinRow<'w, 's> = Query<'w, 's, (Entity, &'static mut OreVein, &'static mut WorldMark, &'static Transform, &'static Children)>;
pub(crate) type CrystalQ<'w, 's> = Query<'w, 's, (&'static ChildOf, &'static mut Transform), (With<VeinCrystals>, Without<OreVein>)>;
pub(crate) type Gains<'w> = (Option<ResMut<'w, Materials>>, Option<ResMut<'w, SkillXp>>);

/// Tires and regrows veins, hands E to the nearest ready vein in reach when nothing else owns it (HUNT-SKIN-1's body or scrap
/// included), mines on a held E, and shows "Ore added" or, at 50 Ore, "Inventory full".
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct VeinCtx<'w> {
    time: Res<'w, Time>,
    presence: Option<Res<'w, SoftPresence>>,
    input: Option<Res<'w, PlayerInput>>,
    nearby: Option<Res<'w, NearbyMercyNode>>,
    assets: Option<Res<'w, AssetServer>>,
    mute: Option<Res<'w, crate::local_settings::MasterMuteGain>>,
}

pub(crate) fn tend_veins(
    ctx: VeinCtx,
    mut epi: Option<ResMut<FirstHarvestEpiphany>>,
    (mut materials, mut skills): Gains,
    mut cmd: Commands,
    mut rows: VeinRow,
    mut crystals: CrystalQ,
) {
    let dt = ctx.time.delta_secs();
    let now = ctx.time.elapsed_secs_f64();
    let here = ctx.presence.as_ref().map(|p| p.position.xz());
    // One owner for E, as HUNT-SKIN-1 orders it, then the hunt itself: a glow in reach, any other Use that owns E here, a find gem
    // that can be taken, or a body or scrap in reach keeps it.
    let owned = ctx.nearby.is_some_and(|n| n.in_range)
        || epi.as_ref().is_some_and(|e| e.use_owned_elsewhere() || e.find_claims_e || e.hunt_claims_e);
    let held = ctx.input.is_some_and(|i| i.interact_held);
    let have = materials.as_deref().map_or(0, |m| m.ore);
    let room = have < MATERIAL_CAP;
    let mut best: Option<(Entity, f32)> = None;
    for (e, mut vein, _, t, _) in &mut rows {
        vein.tired = regrow_step(vein.tired, dt);
        let dist = here.map_or(f32::MAX, |p| t.translation.xz().distance(p));
        if vein_gets_e(dist, vein.tired, room, owned) && best.is_none_or(|(_, d)| dist < d) { best = Some((e, dist)); }
    }
    let mut added = false;
    let mut hit_cap = false;
    let mut level = None;
    for (e, mut vein, mut mark, t, kids) in &mut rows {
        let claimed = best.is_some_and(|(b, _)| b == e);
        if mark.claimed != claimed { mark.claimed = claimed; }
        let dist = here.map_or(f32::MAX, |p| t.translation.xz().distance(p));
        if vein_hits_cap(dist, vein.tired, room, owned, held) { hit_cap = true; }
        let (p, done) = mine_step(vein.mine, held, claimed, dt);
        vein.mine = p;
        if done {
            if let Some(m) = materials.as_mut() { add_capped(&mut m.ore, ORE_PER_MINE); }
            level = skills.as_mut().and_then(|s| s.gain(MINING, XP_PER_MINE));
            added = true;
            vein.tired = REGROW_SECS;
            vein.mine = 0.0;
        }
        let want = Vec3::splat(crystal_scale(vein.tired));
        for k in kids.iter() {
            if let Ok((_, mut ct)) = crystals.get_mut(k) { if ct.scale != want { ct.scale = want; } }
        }
    }
    if let Some(epi) = epi.as_mut() {
        if added {
            crate::combat_core::set_pulse(epi, crate::hunt_skin::added_line(ORE), now + ADDED_SECS);
            crate::combat_core::play_find(&mut cmd, ctx.assets.as_deref(), ctx.mute.as_deref());
            if let Some(l) = level { crate::level_up::push_level_up(&mut cmd, MINING, l); }
        } else if hit_cap && (epi.pulse_line != INVENTORY_FULL || now >= epi.pulse_until) {
            crate::combat_core::set_pulse(epi, INVENTORY_FULL.to_string(), now + ADDED_SECS);
        }
        // A vein that owns E spends the press the way a body does (first_harvest_epiphany.rs hunt_claims_e), so no tend or take fires.
        if best.is_some() && !epi.hunt_claims_e { epi.hunt_claims_e = true; }
    }
}


pub struct OreVeinPlugin;
impl Plugin for OreVeinPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<VeinsPlaced>().add_systems(
            Update,
            (place_veins, tend_veins).chain()
                .after(crate::hunt_skin::tend_hunt)
                .before(crate::first_harvest_epiphany::handle_interact_harvest)
                .before(crate::companion_bond::try_mount)
                .before(crate::living_practice_loop::soft_interact_harvest_credit),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::find_label::mine_line;
    use crate::hunt_skin::{Carcass, HuntSkinPlugin, HIDE};

    fn tick(app: &mut App, dt: f32) {
        let n = (dt / 0.1).ceil().max(1.0) as u32;
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f32(dt / n as f32)));
        for _ in 0..n { app.update(); }
    }
    fn vein_app(place: PlaceId) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default())).init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<bevy::audio::AudioSource>()
            .insert_resource(crate::combat_core::CombatState::default())
            .insert_resource(crate::droid::DroidState::default())
            .insert_resource(HexTravelState { current: place })
            .insert_resource(SoftPresence { position: Vec3::new(0.0, 0.9, 40.0), ..Default::default() })
            .init_resource::<PlayerInput>().init_resource::<FirstHarvestEpiphany>().init_resource::<NearbyMercyNode>()
            .init_resource::<SkillXp>()
            .add_plugins((HuntSkinPlugin, OreVeinPlugin));
        crate::test_env::single_thread(&mut app);
        tick(&mut app, 0.016);
        app
    }
    fn veins(app: &mut App) -> Vec<(Entity, Vec3, OreVein)> {
        let mut v: Vec<_> = app.world_mut().query::<(Entity, &Transform, &OreVein)>().iter(app.world()).map(|(e, t, o)| (e, t.translation, OreVein { mine: o.mine, tired: o.tired })).collect();
        v.sort_by(|a, b| a.1.x.total_cmp(&b.1.x));
        v
    }
    /// A real Prowler kill through HUNT-SKIN-1: the Prowler stands at the spot and goes down, leaving its body there.
    fn kill_prowler_at(app: &mut App, spot: Vec3) {
        let mesh = app.world_mut().resource_mut::<Assets<Mesh>>().add(Cuboid::new(1.0, 0.6, 0.4));
        app.world_mut().spawn((crate::combat_core::Predator, Mesh3d(mesh), Transform::from_translation(spot + Vec3::Y * 0.8)));
        tick(app, 0.016);
        app.world_mut().resource_mut::<crate::combat_core::CombatState>().predator_taken = crate::combat_core::HEALTH;
        tick(app, 0.5);
        assert_eq!(app.world_mut().query::<&Carcass>().iter(app.world()).count(), 1, "the kill left its body");
    }
    fn stand(app: &mut App, at: Vec3, d: f32) { app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(at.x, 0.9, at.z + d); }
    fn hold(app: &mut App, on: bool) { app.world_mut().resource_mut::<PlayerInput>().interact_held = on; }
    fn ore(app: &App) -> u32 { app.world().resource::<Materials>().ore }
    fn pulse(app: &App) -> String { app.world().resource::<FirstHarvestEpiphany>().pulse_line.clone() }
    fn claimed(app: &App, e: Entity) -> bool { app.world().get::<WorldMark>(e).map(|m| m.claimed).unwrap_or(false) }
    fn crystal_scales(app: &mut App) -> Vec<f32> {
        let mut v: Vec<f32> = app.world_mut().query_filtered::<&Transform, With<VeinCrystals>>().iter(app.world()).map(|t| t.scale.x).collect();
        v.sort_by(f32::total_cmp);
        v
    }

    /// OV1-R1 — the numbers and words: plain names, "Hold E Mine" (3 words, 11 characters, the skin cadence), the mine hold that
    /// starts over when let go, the tired vein's regrow countdown and crystal scale, vein spots per Place (none in Depths).
    #[test]
    fn ov1_r1_the_numbers_words_and_hold() {
        assert_eq!((ORE, ORE_VEIN, crate::hunt_skin::added_line(ORE).as_str(), mine_line("E").as_str()), ("Ore", "Ore Vein", "Ore added", "Hold E Mine"));
        for line in [crate::hunt_skin::added_line(ORE), mine_line("E"), mine_line("Space")] {
            assert!(line.split_whitespace().count() <= 6 && line.chars().count() <= 44, "{line}");
        }
        assert_eq!(MINE_SECS, crate::hunt_skin::SKIN_SECS, "the skin hold's cadence");
        assert!(crate::hud_presets::pulse_passes_clean_hide("Ore added"), "a clean HUD shows Ore added");
        assert_eq!(crate::skill_xp::SKILL_NAMES[MINING], "Mining");
        assert_eq!(crate::skill_xp::level_up_line(MINING, 2), "Mining · level 2");
        assert_eq!(mine_step(0.5, true, true, 0.2), (0.7, false));
        assert_eq!(mine_step(MINE_SECS - 0.1, true, true, 0.2), (0.0, true));
        assert_eq!(mine_step(0.9, false, true, 0.2), (0.0, false), "let go: starts over");
        assert_eq!(mine_step(0.9, true, false, 0.2), (0.0, false), "not E's: starts over");
        assert_eq!((regrow_step(1.0, 0.4), regrow_step(0.2, 0.4), regrow_step(0.0, 0.4)), (0.6, 0.0, 0.0));
        assert_eq!((crystal_scale(0.0), crystal_scale(5.0)), (1.0, TIRED_SCALE));
        assert_eq!((vein_spots(PlaceId::Sanctuary).len(), vein_spots(PlaceId::Heartwood).len(), vein_spots(PlaceId::Depths).len()), (3, 3, 0));
        assert!(vein_gets_e(TAKE_REACH, 0.0, true, false));
        assert!(!vein_gets_e(TAKE_REACH + 0.01, 0.0, true, false), "out of reach");
        assert!(!vein_gets_e(1.0, 0.1, true, false), "tired");
        assert!(!vein_gets_e(1.0, 0.0, false, false), "no room");
        assert!(!vein_gets_e(1.0, 0.0, true, true), "E owned elsewhere");
        assert!(vein_hits_cap(1.0, 0.0, false, false, true) && !vein_hits_cap(1.0, 0.0, false, false, false), "the cap toast answers a held E");
    }

    /// OV1-V1 — veins spawn: three in Sanctuary and three in Heartwood at their spots, each named "Ore Vein" with the Mine verb, a
    /// rock and crystal cluster in vivid regal colours (never brown or beige), CamSeeThrough; none in Depths. A Place change swaps
    /// the veins for the new Place's.
    #[test]
    fn ov1_v1_veins_spawn_in_sanctuary_and_heartwood_with_vivid_look() {
        for place in [PlaceId::Sanctuary, PlaceId::Heartwood] {
            let mut app = vein_app(place);
            let v = veins(&mut app);
            assert_eq!(v.len(), 3, "{place:?}: three veins");
            let mut spots: Vec<(i32, i32)> = v.iter().map(|(_, t, _)| ((t.x * 10.0).round() as i32, (t.z * 10.0).round() as i32)).collect();
            let mut want: Vec<(i32, i32)> = vein_spots(place).iter().map(|[x, z]| ((x * 10.0).round() as i32, (z * 10.0).round() as i32)).collect();
            spots.sort(); want.sort();
            assert_eq!(spots, want);
            for (e, _, o) in &v {
                let m = app.world().get::<WorldMark>(*e).unwrap();
                assert_eq!((m.name, m.verb, m.place, m.claimed), (ORE_VEIN, MarkVerb::Mine, place, false));
                assert_eq!((o.tired, o.mine), (0.0, 0.0), "ready");
                assert!(app.world().get::<crate::human_presence::CamSeeThrough>(*e).is_some(), "a vein never pulls the camera");
            }
            assert_eq!(crystal_scales(&mut app), vec![1.0; 3], "ready crystals full size");
            let colours: Vec<[f32; 3]> = {
                let mut handles = Vec::new();
                for (e, _, _) in &v {
                    let mut stack = vec![*e];
                    while let Some(id) = stack.pop() {
                        if let Some(mat) = app.world().get::<MeshMaterial3d<StandardMaterial>>(id) {
                            handles.push(mat.0.clone());
                        }
                        if let Some(kids) = app.world().get::<Children>(id) {
                            stack.extend(kids.iter());
                        }
                    }
                }
                let mats = app.world().resource::<Assets<StandardMaterial>>();
                handles.iter().map(|h| { let c = mats.get(h).unwrap().base_color.to_srgba(); [c.red, c.green, c.blue] }).collect()
            };
            assert_eq!(colours.len(), 3 * 23, "three veins: four anchor rubble, five rocks, six seams and eight crystal shards each");
            for c in &colours {
                assert!(!crate::climate_plane::is_brown_beige_family(Color::srgb(c[0], c[1], c[2])), "never brown or beige: {c:?}");
            }
            assert!(colours.iter().any(|c| (c[0] - crate::world_props::SEAM_GOLD[0]).abs() < 1e-4 && (c[2] - crate::world_props::SEAM_GOLD[2]).abs() < 1e-4), "gold ore crystals");
        }
        let mut app = vein_app(PlaceId::Depths);
        assert_eq!(veins(&mut app).len(), 0, "Depths keeps its own tended lantern veins");
        let mut app = vein_app(PlaceId::Sanctuary);
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Heartwood;
        tick(&mut app, 0.016);
        let v = veins(&mut app);
        assert_eq!(v.len(), 3);
        assert!(v.iter().all(|(e, _, _)| app.world().get::<WorldMark>(*e).unwrap().place == PlaceId::Heartwood), "Heartwood's veins after the trip");
    }

    /// OV1-M1 — mining: out of reach E is not the vein's; in reach the vein claims E and the label's verb shows; a short hold let go
    /// starts over; a full hold mines 1 Ore, 15 Mining XP and "Ore added"; the vein tires (crystals shrink, E not its) and regrows
    /// after REGROW_SECS.
    #[test]
    fn ov1_m1_holding_e_mines_a_vein_for_ore_then_it_tires_and_regrows() {
        let mut app = vein_app(PlaceId::Sanctuary);
        let (e, at, _) = veins(&mut app)[2];
        tick(&mut app, 0.1);
        assert!(!claimed(&app, e) && !app.world().resource::<FirstHarvestEpiphany>().hunt_claims_e, "far away: not E's");
        stand(&mut app, at, 2.0);
        tick(&mut app, 0.016);
        assert!(claimed(&app, e) && app.world().resource::<FirstHarvestEpiphany>().hunt_claims_e, "in reach: E is the vein's");
        hold(&mut app, true);
        tick(&mut app, MINE_SECS * 0.6);
        hold(&mut app, false);
        tick(&mut app, 0.1);
        hold(&mut app, true);
        tick(&mut app, MINE_SECS * 0.6);
        assert_eq!(ore(&app), 0, "a short hold let go starts over");
        tick(&mut app, MINE_SECS * 0.6);
        hold(&mut app, false);
        tick(&mut app, 0.016);
        assert_eq!((ore(&app), app.world().resource::<SkillXp>().xp[MINING], pulse(&app)), (1, XP_PER_MINE, "Ore added".to_string()));
        assert!(veins(&mut app).iter().find(|v| v.0 == e).unwrap().2.tired > 0.0, "mined: tired");
        assert!(!claimed(&app, e), "a tired vein does not take E");
        tick(&mut app, 0.1);
        let scales = crystal_scales(&mut app);
        assert_eq!((scales[0], scales[2]), (TIRED_SCALE, 1.0), "the mined vein's crystals shrink; the others stay full");
        hold(&mut app, true);
        tick(&mut app, MINE_SECS * 1.5);
        assert_eq!(ore(&app), 1, "a tired vein gives nothing");
        hold(&mut app, false);
        tick(&mut app, REGROW_SECS + 0.2);
        assert_eq!(veins(&mut app).iter().find(|v| v.0 == e).unwrap().2.tired, 0.0, "regrown");
        assert_eq!(crystal_scales(&mut app), vec![1.0; 3]);
        tick(&mut app, 0.016);
        assert!(claimed(&app, e), "regrown: E is the vein's again");
        hold(&mut app, true);
        tick(&mut app, MINE_SECS + 0.1);
        assert_eq!(ore(&app), 2, "mined again after regrowth");
    }

    /// OV1-C1 — at 50 Ore, holding E on a vein in reach shows "Inventory full", keeps Ore at 50, and the vein stays ready; below the
    /// cap the same hold mines.
    #[test]
    fn ov1_c1_ore_at_cap_shows_inventory_full_and_mines_nothing() {
        let mut app = vein_app(PlaceId::Heartwood);
        app.world_mut().resource_mut::<Materials>().ore = MATERIAL_CAP;
        let (e, at, _) = veins(&mut app)[2];
        stand(&mut app, at, 2.0);
        tick(&mut app, 0.016);
        assert!(!claimed(&app, e), "full: the vein does not take E (as a full body does not)");
        hold(&mut app, true);
        tick(&mut app, MINE_SECS + 0.2);
        assert_eq!(pulse(&app), INVENTORY_FULL);
        assert_eq!(ore(&app), MATERIAL_CAP);
        assert_eq!(veins(&mut app).iter().find(|v| v.0 == e).unwrap().2.tired, 0.0, "the vein stays ready");
        assert_eq!(app.world().resource::<SkillXp>().xp[MINING], 0);
    }

    /// OV1-E1 — one owner for E: a glow in reach, a find gem's claim, or a body in reach keeps E; holding E there mines nothing.
    /// Out of the body's reach, the vein takes E.
    #[test]
    fn ov1_e1_glow_gem_or_body_in_reach_keeps_e_before_a_vein() {
        for case in ["glow", "gem", "body"] {
            let mut app = vein_app(PlaceId::Sanctuary);
            let (e, at, _) = veins(&mut app)[2];
            stand(&mut app, at, 2.0);
            match case {
                "glow" => app.world_mut().resource_mut::<NearbyMercyNode>().in_range = true,
                "gem" => app.world_mut().resource_mut::<FirstHarvestEpiphany>().find_claims_e = true,
                _ => kill_prowler_at(&mut app, at + Vec3::new(0.5, 0.0, 0.5)),
            }
            tick(&mut app, 0.1);
            hold(&mut app, true);
            tick(&mut app, MINE_SECS * 0.5);
            assert!(!claimed(&app, e), "{case}: the vein does not take E");
            tick(&mut app, MINE_SECS * 0.7);
            assert_eq!(ore(&app), 0, "{case}: nothing mined");
        }
        // A body out of its own reach does not keep E from the vein.
        let mut app = vein_app(PlaceId::Sanctuary);
        let (e, at, _) = veins(&mut app)[2];
        stand(&mut app, at, 2.0);
        kill_prowler_at(&mut app, Vec3::new(at.x + 30.0, 0.0, at.z));
        tick(&mut app, 0.1);
        assert!(claimed(&app, e), "a far body leaves E to the vein");
    }

    /// OV1-K1 — strike over prompt (Sherif t3182u): a vein's "Hold E Mine" label and E claim add no term to the strike gate; with a
    /// foe in reach a showing prompt never stops a strike.
    #[test]
    fn ov1_k1_a_vein_prompt_never_stops_a_strike_in_reach() {
        use crate::combat_core::{prompts_block, STRIKE_OVER_PROMPT};
        assert!(STRIKE_OVER_PROMPT && !prompts_block(true, true));
        let src = include_str!("combat_core.rs");
        let fire = src.split("fn combat_fire").nth(1).unwrap().split("\n}\n").next().unwrap();
        assert!(!fire.contains("ore_vein") && !fire.contains("OreVein"), "the strike reads no vein term");
        let mut app = vein_app(PlaceId::Sanctuary);
        let (e, at, _) = veins(&mut app)[2];
        stand(&mut app, at, 2.0);
        tick(&mut app, 0.016);
        assert!(claimed(&app, e));
        assert!(!prompts_block(claimed(&app, e), true), "vein prompt + foe in reach: the strike stays open");
    }

    /// OV1-S1 — Mining XP counts toward Total Level beside Gathering, Tending and Skinning: Mining is the seventh skill, and one
    /// Mining level raises Total Level by one.
    #[test]
    fn ov1_s1_mining_counts_toward_total_level() {
        use crate::skill_xp::{total_level, xp_for_level, GATHER, SKILL_NAMES, SKINNING, TEND};
        assert_eq!(SKILL_NAMES.len(), 8);
        assert_eq!([SKILL_NAMES[GATHER], SKILL_NAMES[TEND], SKILL_NAMES[SKINNING], SKILL_NAMES[MINING]], ["Gathering", "Tending", "Skinning", "Mining"]);
        let mut app = vein_app(PlaceId::Sanctuary);
        let before = total_level(&app.world().resource::<SkillXp>().xp);
        assert_eq!(before, 8);
        let (_, at, _) = veins(&mut app)[2];
        stand(&mut app, at, 2.0);
        app.world_mut().resource_mut::<SkillXp>().xp[MINING] = xp_for_level(2) - XP_PER_MINE;
        tick(&mut app, 0.016);
        hold(&mut app, true);
        tick(&mut app, MINE_SECS + 0.1);
        let s = app.world().resource::<SkillXp>();
        assert_eq!(crate::skill_xp::level_for_xp(s.xp[MINING]), 2, "the mine crosses Mining level 2");
        assert_eq!(total_level(&s.xp), total_level(&[0; 8]) + 1);
    }

    /// OV1-I1 — the Inventory MATERIALS line lists Ore beside Hide and Scrap.
    #[test]
    fn ov1_i1_materials_line_lists_ore_beside_hide_and_scrap() {
        use crate::hunt_skin::materials_line;
        assert_eq!(materials_line(&Materials { hide: 3, scrap: 1, ore: 2, bandages: 0, cells: 0 }).as_deref(), Some("Hide 3 \u{00b7} Scrap 1 \u{00b7} Ore 2"));
        assert_eq!(materials_line(&Materials { hide: 0, scrap: 0, ore: 2, bandages: 0, cells: 0 }).as_deref(), Some("Ore 2"));
        assert_eq!(materials_line(&Materials { hide: 3, scrap: 1, ore: 0, bandages: 0, cells: 0 }).as_deref(), Some("Hide 3 \u{00b7} Scrap 1"), "no Ore: the old line");
        assert_eq!(materials_line(&Materials::default()), None);
        let _ = HIDE;
    }

    /// SANCTUARY-ORE-OUTCROPS-1: every Sanctuary Ore Vein sits outside the paved 56 m cobblestone plate,
    /// on the rocky court rim (shelf 0), and Heartwood keeps its own yard spots.
    #[test]
    fn sanctuary_ore_outcrops_1_veins_sit_off_the_paved_plate_on_the_rocky_rim() {
        let plate = crate::terrain::PLAY_HALF;
        let rim = crate::terrain::COURT_RADIUS;
        // Vein rubble reaches about 1.3 m from the centre; keep the whole cluster off the plate edge.
        let cluster = 1.6;
        for [x, z] in SANCTUARY_VEINS {
            let outside_plate = x.abs() > plate + cluster || z.abs() > plate + cluster;
            assert!(outside_plate, "Sanctuary vein [{x}, {z}] is on the paved plate");
            let r = (x * x + z * z).sqrt();
            assert!(r + cluster < rim, "Sanctuary vein [{x}, {z}] leaves the court rim (r {r})");
            assert_eq!(crate::terrain::terrace_shelf(x, z), 0, "vein [{x}, {z}] is not on shelf 0");
            assert!((crate::terrain::terrace_height(x, z) - crate::terrain::PLAY_FLOOR_Y).abs() < 1e-4);
        }
        assert_eq!(HEARTWOOD_VEINS, [[4.5, -4.0], [-5.0, -5.0], [7.0, -9.0]]);
    }

    /// SANCTUARY-ORE-TERRAIN-1: three outcrop footprints sit on the Sanctuary veins,
    /// off the cobblestone plaza and inside the court rim.
    #[test]
    fn sanctuary_ore_terrain_1_outcrops_match_rim_veins() {
        let spots = sanctuary_outcrop_spots();
        assert_eq!(spots, SANCTUARY_VEINS);
        assert_eq!(spots.len(), 3);
        let plate = crate::terrain::PLAY_HALF;
        let rim = crate::terrain::COURT_RADIUS;
        for [x, z] in spots {
            let outside_plate = x.abs() > plate + OUTCROP_RADIUS || z.abs() > plate + OUTCROP_RADIUS;
            assert!(outside_plate, "outcrop [{x}, {z}] reaches the paved plate");
            let r = (x * x + z * z).sqrt();
            assert!(r + OUTCROP_RADIUS < rim, "outcrop [{x}, {z}] leaves the court rim");
            assert_eq!(crate::terrain::terrace_shelf(x, z), 0);
        }
    }

    /// SANCTUARY-ORE-TERRAIN-1: no tuft, shrub, or tree footprint overlaps a Sanctuary ore-vein rock outcrop.
    #[test]
    fn sanctuary_ore_terrain_1_no_foliage_inside_rock_footprints() {
        use shared::local_settings::GraphicsPreset;
        for preset in GraphicsPreset::ALL {
            let plants = crate::vegetation::vegetation_plants(preset);
            for plant in &plants {
                let reach = crate::vegetation::footprint(plant.kind, plant.scale);
                let at = Vec2::new(plant.x, plant.z);
                for [x, z] in SANCTUARY_VEINS {
                    let d = at.distance(Vec2::new(x, z));
                    assert!(
                        d >= OUTCROP_RADIUS + reach,
                        "{preset:?} {:?} at ({}, {}) overlaps outcrop [{x}, {z}] (d {d}, reach {reach})",
                        plant.kind,
                        plant.x,
                        plant.z
                    );
                }
            }
            if let Some(plants) = crate::vegetation::cleared_plants(preset, None) {
                for plant in &plants {
                    let reach = crate::vegetation::footprint(plant.kind, plant.scale);
                    let at = Vec2::new(plant.x, plant.z);
                    for [x, z] in SANCTUARY_VEINS {
                        let d = at.distance(Vec2::new(x, z));
                        assert!(d >= OUTCROP_RADIUS + reach, "{preset:?} cleared plant overlaps outcrop [{x}, {z}]");
                    }
                }
            }
        }
    }

    #[test]
    fn sot2_rim_outcrops_have_ledges_scree_and_seams() {
        for [x, z] in SANCTUARY_VEINS {
            let layout = sanctuary_outcrop_layout(x, z);
            assert!(layout.iter().any(|p| p.kind == OutcropKind::Ledge), "ledge missing at [{x}, {z}]");
            assert!(layout.iter().filter(|p| p.kind == OutcropKind::Ledge).count() >= 3);
            assert!(layout.iter().any(|p| p.kind == OutcropKind::Boulder));
            assert!(layout.iter().any(|p| p.kind == OutcropKind::Scree));
            assert!(layout.iter().any(|p| p.kind == OutcropKind::Seam));
        }
    }

    #[test]
    fn sot2_plaza_approach_stays_clear() {
        for [x, z] in SANCTUARY_VEINS {
            let toward = Vec2::new(-x, -z).normalize_or_zero();
            for p in sanctuary_outcrop_layout(x, z) {
                let local = Vec2::new(p.x, p.z);
                if local.length() < 0.35 {
                    continue;
                }
                let plaza_side = local.normalize().dot(toward);
                assert!(plaza_side < 0.55, "{:?} sits on the plaza approach at [{x}, {z}]", p.kind);
            }
        }
    }

    #[test]
    fn sot2_every_stone_stays_inside_the_vegetation_pad() {
        for [x, z] in SANCTUARY_VEINS {
            for p in sanctuary_outcrop_layout(x, z) {
                assert!(
                    p.reach <= OUTCROP_RADIUS + 0.001,
                    "{:?} reach {} exceeds pad {}",
                    p.kind,
                    p.reach,
                    OUTCROP_RADIUS
                );
            }
        }
        assert_eq!(crate::vegetation::VEIN_PAD_RADIUS, OUTCROP_RADIUS);
    }

    #[test]
    fn sot2_layout_is_deterministic_per_vein() {
        for [x, z] in SANCTUARY_VEINS {
            assert_eq!(sanctuary_outcrop_layout(x, z), sanctuary_outcrop_layout(x, z));
        }
        assert_ne!(
            sanctuary_outcrop_layout(34.0, 0.0),
            sanctuary_outcrop_layout(0.0, 34.0),
            "different rim veins face different plaza directions"
        );
    }

    fn soc1_solids_for(x: f32, z: f32) -> Vec<(Vec2, f32)> {
        sanctuary_outcrop_solids()
            .into_iter()
            .filter(|(c, _)| (c.x - x).abs() < 6.0 && (c.y - z).abs() < 6.0)
            .collect()
    }

    fn soc1_walk_into(start: Vec2, dir: Vec2, steps: usize) -> Vec3 {
        let solids = sanctuary_outcrop_solids();
        let mut pos = Vec3::new(start.x, 0.0, start.y);
        let step = dir.normalize() * 0.05;
        for _ in 0..steps {
            pos.x += step.x;
            pos.z += step.y;
            let mut vel = Vec3::new(step.x, 0.0, step.y);
            crate::collide::push_out_clear(&mut pos, &mut vel, solids.iter().copied());
        }
        pos
    }

    #[test]
    fn soc1_all_three_rim_outcrops_register_core_solids() {
        let solids = sanctuary_outcrop_solids();
        assert!(!solids.is_empty());
        for [x, z] in SANCTUARY_VEINS {
            let mine = soc1_solids_for(x, z);
            let core = sanctuary_outcrop_layout(x, z)
                .into_iter()
                .filter(|p| matches!(p.kind, OutcropKind::Ledge | OutcropKind::Boulder))
                .count();
            let scree = sanctuary_outcrop_layout(x, z)
                .into_iter()
                .filter(|p| p.kind == OutcropKind::Scree)
                .count();
            assert!(core >= 3, "core missing at [{x}, {z}]");
            assert_eq!(mine.len(), core + 1, "core solids plus axis disk at [{x}, {z}]");
            assert!(scree > 0, "scree missing at [{x}, {z}]");
            for piece in sanctuary_outcrop_layout(x, z) {
                if piece.kind != OutcropKind::Scree {
                    continue;
                }
                let at = Vec2::new(x + piece.x, z + piece.z);
                assert!(
                    mine.iter().all(|(c, _)| c.distance(at) > 0.01),
                    "scree registered as solid at [{x}, {z}]"
                );
            }
        }
        let registered: Vec<_> = solids;
        assert_eq!(
            registered.len(),
            SANCTUARY_VEINS
                .iter()
                .map(|[x, z]| sanctuary_outcrop_layout(*x, *z)
                    .into_iter()
                    .filter(|p| matches!(p.kind, OutcropKind::Ledge | OutcropKind::Boulder))
                    .count())
                .sum::<usize>()
                + SANCTUARY_VEINS.len()
        );
    }

    #[test]
    fn soc1_walk_toward_vein_center_is_blocked_from_rock_core() {
        for [x, z] in SANCTUARY_VEINS {
            let toward_plaza = Vec2::new(-x, -z).normalize();
            let start = Vec2::new(x, z) + toward_plaza * 6.0;
            let dir = -toward_plaza;
            let end = soc1_walk_into(start, dir, 220);
            let core = soc1_solids_for(x, z);
            for (c, r) in &core {
                let d = end.xz().distance(*c);
                assert!(
                    d + 1e-3 >= *r + crate::collide::PLAYER_TRUNK_RADIUS,
                    "inside core at [{x}, {z}]: dist {d} radius {r}"
                );
            }
            let center = Vec2::new(x, z);
            assert!(
                end.xz().distance(center) > 0.35,
                "reached vein center at [{x}, {z}]"
            );
            // Stopped on the plaza side of the vein, not past it.
            assert!(
                (end.xz() - center).dot(toward_plaza) > 0.15,
                "not stopped on the plaza-facing side at [{x}, {z}]"
            );
        }
    }

    #[test]
    fn soc1_plaza_facing_stop_stays_inside_mine_reach() {
        for [x, z] in SANCTUARY_VEINS {
            let toward_plaza = Vec2::new(-x, -z).normalize();
            let start = Vec2::new(x, z) + toward_plaza * 6.0;
            let end = soc1_walk_into(start, -toward_plaza, 220);
            let dist = end.xz().distance(Vec2::new(x, z));
            assert!(
                dist <= TAKE_REACH,
                "stop {dist} is outside Hold E Mine reach {TAKE_REACH} at [{x}, {z}]"
            );
            assert!(
                vein_gets_e(dist, 0.0, true, false),
                "Hold E Mine not available at stop {dist} for [{x}, {z}]"
            );
        }
    }

    fn hw_ore_outcrops(app: &mut App) -> Vec<(f32, f32)> {
        let mut v: Vec<_> = app
            .world_mut()
            .query::<&HeartwoodOreOutcrop>()
            .iter(app.world())
            .map(|o| (o.x, o.z))
            .collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v
    }

    #[test]
    fn hw_ore_three_heartwood_outcrops_spawn_and_despawn_on_leaving() {
        let mut app = vein_app(PlaceId::Heartwood);
        let mut got = hw_ore_outcrops(&mut app);
        let mut want: Vec<_> = HEARTWOOD_VEINS.iter().map(|[x, z]| (*x, *z)).collect();
        want.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert_eq!(got, want);
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary;
        tick(&mut app, 0.016);
        got = hw_ore_outcrops(&mut app);
        assert!(got.is_empty(), "Heartwood outcrops stayed after leaving: {got:?}");
        let sanctuary = app
            .world_mut()
            .query::<&SanctuaryOreOutcrop>()
            .iter(app.world())
            .count();
        assert_eq!(sanctuary, 3);
    }

    #[test]
    fn hw_ore_solids_block_core_and_keep_front_mining_reach_clear() {
        let solids = heartwood_outcrop_solids();
        assert!(!solids.is_empty());
        for [x, z] in HEARTWOOD_VEINS {
            let toward = Vec2::new(-x, -z).normalize_or_zero();
            let front = Vec2::new(x, z) + toward * 1.35;
            assert!(
                solids
                    .iter()
                    .all(|(c, r)| front.distance(*c) > *r + 0.15),
                "front mining reach blocked at [{x}, {z}]"
            );
            let back = Vec2::new(x, z) - toward * 0.8;
            assert!(
                solids.iter().any(|(c, r)| back.distance(*c) <= *r),
                "core not solid behind [{x}, {z}]"
            );
            let layout = heartwood_outcrop_layout(x, z);
            for piece in layout.iter().filter(|p| p.kind == OutcropKind::Scree) {
                let at = Vec2::new(x + piece.x, z + piece.z);
                assert!(
                    solids.iter().all(|(c, _)| c.distance(at) > 0.01),
                    "scree registered as solid at [{x}, {z}]"
                );
            }
        }
        let origin = Vec2::ZERO;
        assert!(
            solids.iter().all(|(c, r)| origin.distance(*c) > *r + 0.4),
            "spawn landing blocked"
        );
    }

    #[test]
    fn hw_ore_foliage_stays_clear_of_heartwood_outcrop_aprons() {
        use shared::local_settings::GraphicsPreset;
        for preset in GraphicsPreset::ALL {
            let plants = crate::vegetation::vegetation_plants(preset);
            for plant in &plants {
                let reach = crate::vegetation::footprint(plant.kind, plant.scale);
                let at = Vec2::new(plant.x, plant.z);
                for [x, z] in HEARTWOOD_VEINS {
                    let d = at.distance(Vec2::new(x, z));
                    assert!(
                        d >= OUTCROP_RADIUS + reach,
                        "{preset:?} {:?} overlaps Heartwood outcrop [{x}, {z}]",
                        plant.kind
                    );
                }
            }
        }
    }
}

