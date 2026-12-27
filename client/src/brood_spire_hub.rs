//! HUB-TBS-1: TBS, The Brood Spire, Draek Dominion orbital mothership
//! capital hub.
//!
//! Hand-made, walkable Peace orbital hub for PlaceId::BroodSpire, grounded in
//! Powrush Lore Canon:
//! - docs/PROCGEN_DESIGN.md section 3a (orbital hub towns; Draek hub TBS,
//!   "the central megastructure and mobile throne of the Draek Dominion").
//! - docs/BROOD_SPIRE.md sections 1-6 (dark biomechanical silhouette,
//!   vertical jagged dominance, intricate golden circuitry etched across
//!   dark chitinous/obsidian hull plates, aggressive red-purple psionic and
//!   plasma conduits, Apex Command Spire, Gestation & Bio-Forge Decks,
//!   Psionic Relay Network with glowing purple Crownstone crystal nodes,
//!   Consumption Core, Outer Defensive Spines).
//!
//! Hard guardrails:
//! - Canon names are "TBS" and "The Brood Spire".
//! - Zero grass, foliage, logs, or stumps anywhere on the orbital deck.
//! - Zero wild resource nodes or ore veins on the orbital deck.
//! - Zero bare Bevy primitive constructors in production code (all sculpted
//!   flat-shaded triangle-soup meshes).
//! - Zone-scoped visit state resets cleanly on exit with zero cross-zone leaks.

use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use shared::hex_travel::PlaceId;

use crate::embassy::EmbassyYard;
use crate::hex_travel::{apply_place, HexTravelState};
use crate::human_presence::SoftPresence;
use crate::input::PlayerInput;
use crate::lived_hour_bind::LivedHourBind;

/// Canon short display name for the Draek orbital capital hub.
pub const TBS_TITLE: &str = "TBS";
/// Canon full name.
pub const TBS_FULL_NAME: &str = "The Brood Spire";
/// Vetoable return-pad prompt line (plain, no invented copy).
pub const RETURN_PAD_PROMPT: &str = "E return to Sanctuary";
/// Vetoable arrival status line (Now card body beside the "TBS" label).
pub const ARRIVAL_LINE: &str = "The Brood Spire";

/// Player arrival seat on the south Return Teleport Pad, facing north (-Z).
pub const TBS_SPAWN_POS: Vec3 = Vec3::new(0.0, 0.9, 8.2);
/// Return Teleport Pad center (x, z).
pub const RETURN_PAD_SPOT: [f32; 2] = [0.0, 8.2];
/// Use reach on the Return Teleport Pad (m, inclusive on ground plane).
pub const RETURN_PAD_USE_RADIUS: f32 = 3.2;
/// Central Consumption & Psionic Relay Core center (x, z).
pub const CORE_CENTER: [f32; 2] = [0.0, 0.0];
/// Dominion Command dais center (x, z) - ready for future QUEST-TBS-1.
pub const COMMAND_DAIS_SPOT: [f32; 2] = [0.0, -9.6];
/// Apex Command Spire (Throne of the Hivelord) center (x, z).
pub const APEX_SPIRE_SPOT: [f32; 2] = [0.0, -17.5];
/// West Gestation & Bio-Forge Deck bay centers (x, z).
pub const BIO_FORGE_SPOTS: [[f32; 2]; 2] = [[-13.0, 3.6], [-13.0, -4.6]];
/// East Psionic Relay Array center (x, z).
pub const RELAY_ARRAY_SPOT: [f32; 2] = [13.8, -1.0];
/// Orbital deck perimeter rim radius (m).
pub const PERIMETER_RIM_RADIUS: f32 = 21.0;

// --- Draek Biomechanical Canon Palette (sRGB) ---
/// Dark obsidian-chitin orbital hull deck plating.
pub const TBS_OBSIDIAN: [f32; 3] = [0.15, 0.14, 0.18];
/// Armored dark chitin carapace ribs, spires, and bulkheads.
pub const TBS_CHITIN: [f32; 3] = [0.23, 0.20, 0.26];
/// Industrial gunmetal deck walkways and framing.
pub const TBS_IRON: [f32; 3] = [0.30, 0.28, 0.34];
/// Corrupted ancient golden circuitry etched into dark hull plates.
pub const TBS_CORRUPT_GOLD: [f32; 3] = [0.78, 0.60, 0.26];
/// Bright etched gold inlay trim.
pub const TBS_GOLD_TRIM: [f32; 3] = [0.88, 0.70, 0.32];
/// Aggressive red-purple psionic and plasma conduit energy.
pub const TBS_PSIONIC_CRIMSON: [f32; 3] = [0.92, 0.18, 0.42];
/// Glowing purple Crownstone psionic relay crystal nodes.
pub const TBS_CROWNSTONE_PURPLE: [f32; 3] = [0.66, 0.22, 0.96];
/// Dominion crimson-black standard cloth.
pub const TBS_BANNER_DARK: [f32; 3] = [0.28, 0.06, 0.16];

/// Walkable collision solids (center xz, radius m) on The Brood Spire deck.
/// Arrival pad [0, 8.2], central sightline, and Dominion dais [0, -9.6] stay clear.
pub const TBS_SOLIDS: [([f32; 2], f32); 13] = [
    // Central Consumption & Psionic Relay Core.
    ([0.0, 0.0], 2.55),
    // Apex Command Spire (Throne of the Hivelord) and twin relay obelisks.
    ([0.0, -17.5], 3.3),
    ([-5.8, -16.0], 1.3),
    ([5.8, -16.0], 1.3),
    // West Gestation & Bio-Forge Deck bays (two armored pads).
    ([-13.0, 3.6], 2.85),
    ([-13.0, -4.6], 2.85),
    // East Psionic Relay Array vault and twin relay pylons.
    ([13.8, -1.0], 3.2),
    ([13.2, -7.2], 1.15),
    ([13.2, 5.2], 1.15),
    // Four inner obsidian circuit obelisks framing the central deck.
    ([-6.8, 6.2], 0.85),
    ([6.8, 6.2], 0.85),
    ([-6.8, -7.2], 0.85),
    ([6.8, -7.2], 0.85),
];

/// Iterator over The Brood Spire walkable collision solids for collide::prop_solids.
pub fn brood_spire_solids() -> impl Iterator<Item = (Vec2, f32)> {
    TBS_SOLIDS
        .iter()
        .map(|&(c, r)| (Vec2::new(c[0], c[1]), r))
}

/// True when (x, z) is clear of every Brood Spire collision solid by at least clearance m.
pub fn point_clear_of_solids(x: f32, z: f32, clearance: f32) -> bool {
    let p = Vec2::new(x, z);
    TBS_SOLIDS
        .iter()
        .all(|&(c, r)| p.distance(Vec2::new(c[0], c[1])) >= r + clearance)
}

/// True when (x, z) is within use reach of the Return Teleport Pad.
pub fn near_return_pad(x: f32, z: f32) -> bool {
    let dx = x - RETURN_PAD_SPOT[0];
    let dz = z - RETURN_PAD_SPOT[1];
    dx * dx + dz * dz <= RETURN_PAD_USE_RADIUS * RETURN_PAD_USE_RADIUS
}

/// True for the hand-made capital hubs that hide Sanctuary-only scenery
/// (The Well, TAUN, and The Brood Spire). Leaving all three restores it.
pub fn hides_sanctuary_scenery(place: PlaceId) -> bool {
    matches!(place, PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity)
}

/// Marker on every spawned Brood Spire entity so despawn on exit is total.
#[derive(Component)]
pub struct BroodSpireEntity;

/// Marker on the south Return Teleport Pad.
#[derive(Component)]
pub struct BroodSpireReturnPad;

/// Marker on the Dominion Command dais (hook for future QUEST-TBS-1).
#[derive(Component)]
pub struct DominionCommandDais;

/// Zone-scoped visit state for The Brood Spire. Resets cleanly on leaving PlaceId::BroodSpire.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct BroodSpireVisitState {
    pub active: bool,
    pub near_return_pad: bool,
    pub visits: u32,
    pub last_line: String,
}

pub struct BroodSpireHubPlugin;

impl Plugin for BroodSpireHubPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BroodSpireVisitState>().add_systems(
            Update,
            (
                sync_brood_spire_hub,
                update_return_pad_proximity.after(sync_brood_spire_hub),
                use_return_pad.after(update_return_pad_proximity),
                hide_sanctuary_scenery_in_brood_spire.after(sync_brood_spire_hub),
            ),
        );
    }
}

// --- Sculpted Flat-Shaded Mesh Builders (zero bare Bevy primitives) ---

fn finish_soup(verts: Vec<[f32; 3]>) -> Mesh {
    let mut positions = Vec::with_capacity(verts.len());
    let mut normals = Vec::with_capacity(verts.len());
    let mut uvs = Vec::with_capacity(verts.len());
    for tri in verts.as_chunks::<3>().0 {
        let a = Vec3::from_array(tri[0]);
        let b = Vec3::from_array(tri[1]);
        let c = Vec3::from_array(tri[2]);
        let n = (b - a).cross(c - a).normalize_or_zero();
        let n_arr = if n.length_squared() < 1e-6 {
            [0.0, 1.0, 0.0]
        } else {
            n.to_array()
        };
        for p in [a, b, c] {
            positions.push(p.to_array());
            normals.push(n_arr);
            uvs.push([0.5, 0.5]);
        }
    }
    let indices: Vec<u32> = (0..positions.len() as u32).collect();
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

fn push_quad(v: &mut Vec<[f32; 3]>, a: [f32; 3], b: [f32; 3], c: [f32; 3], d: [f32; 3]) {
    v.extend_from_slice(&[a, b, c, a, c, d]);
}

/// Architectural rectangular slab centered at origin with size (sx, sy, sz).
fn slab_mesh(sx: f32, sy: f32, sz: f32) -> Mesh {
    let (hx, hy, hz) = (sx * 0.5, sy * 0.5, sz * 0.5);
    let mut v = Vec::with_capacity(36);
    push_quad(&mut v, [-hx, hy, hz], [hx, hy, hz], [hx, hy, -hz], [-hx, hy, -hz]);
    push_quad(&mut v, [-hx, -hy, -hz], [hx, -hy, -hz], [hx, -hy, hz], [-hx, -hy, hz]);
    push_quad(&mut v, [-hx, -hy, hz], [hx, -hy, hz], [hx, hy, hz], [-hx, hy, hz]);
    push_quad(&mut v, [hx, -hy, -hz], [-hx, -hy, -hz], [-hx, hy, -hz], [hx, hy, -hz]);
    push_quad(&mut v, [hx, -hy, hz], [hx, -hy, -hz], [hx, hy, -hz], [hx, hy, hz]);
    push_quad(&mut v, [-hx, -hy, -hz], [-hx, -hy, hz], [-hx, hy, hz], [-hx, hy, -hz]);
    finish_soup(v)
}

/// Tapered polygonal prism/frustum centered vertically at y in [0, h].
fn frustum_mesh(r_bot: f32, r_top: f32, h: f32, segs: usize) -> Mesh {
    let mut v = Vec::with_capacity(segs * 12);
    let top_c = [0.0, h, 0.0];
    let bot_c = [0.0, 0.0, 0.0];
    for i in 0..segs {
        let a0 = TAU * (i as f32) / (segs as f32);
        let a1 = TAU * ((i + 1) as f32) / (segs as f32);
        let (c0, s0) = (a0.cos(), a0.sin());
        let (c1, s1) = (a1.cos(), a1.sin());
        let b0 = [r_bot * c0, 0.0, r_bot * s0];
        let b1 = [r_bot * c1, 0.0, r_bot * s1];
        let t0 = [r_top * c0, h, r_top * s0];
        let t1 = [r_top * c1, h, r_top * s1];
        push_quad(&mut v, b1, b0, t0, t1);
        if r_top > 1e-4 {
            v.extend_from_slice(&[top_c, t1, t0]);
        }
        if r_bot > 1e-4 {
            v.extend_from_slice(&[bot_c, b0, b1]);
        }
    }
    finish_soup(v)
}

/// Flat-topped annular ring from r_in to r_out, y in [0, h].
fn ring_mesh(r_in: f32, r_out: f32, h: f32, segs: usize) -> Mesh {
    let mut v = Vec::with_capacity(segs * 24);
    for i in 0..segs {
        let a0 = TAU * (i as f32) / (segs as f32);
        let a1 = TAU * ((i + 1) as f32) / (segs as f32);
        let (c0, s0) = (a0.cos(), a0.sin());
        let (c1, s1) = (a1.cos(), a1.sin());
        let ob0 = [r_out * c0, 0.0, r_out * s0];
        let ob1 = [r_out * c1, 0.0, r_out * s1];
        let ot0 = [r_out * c0, h, r_out * s0];
        let ot1 = [r_out * c1, h, r_out * s1];
        let ib0 = [r_in * c0, 0.0, r_in * s0];
        let ib1 = [r_in * c1, 0.0, r_in * s1];
        let it0 = [r_in * c0, h, r_in * s0];
        let it1 = [r_in * c1, h, r_in * s1];
        push_quad(&mut v, ob1, ob0, ot0, ot1);
        push_quad(&mut v, ib0, ib1, it1, it0);
        push_quad(&mut v, it0, it1, ot1, ot0);
        push_quad(&mut v, ob0, ob1, ib1, ib0);
    }
    finish_soup(v)
}

/// Faceted octahedral Crownstone / psionic crystal centered at origin.
fn diamond_crystal_mesh(r: f32, half_h: f32) -> Mesh {
    let segs = 6usize;
    let mut v = Vec::with_capacity(segs * 6);
    let top = [0.0, half_h, 0.0];
    let bot = [0.0, -half_h, 0.0];
    for i in 0..segs {
        let a0 = TAU * (i as f32) / (segs as f32);
        let a1 = TAU * ((i + 1) as f32) / (segs as f32);
        let p0 = [r * a0.cos(), 0.0, r * a0.sin()];
        let p1 = [r * a1.cos(), 0.0, r * a1.sin()];
        v.extend_from_slice(&[top, p1, p0]);
        v.extend_from_slice(&[bot, p0, p1]);
    }
    finish_soup(v)
}

/// Jagged, leaning Draek biomechanical spine / horn rising from y=0 to y=h.
fn jagged_spine_mesh(w: f32, d: f32, h: f32, lean_z: f32) -> Mesh {
    let (hw, hd) = (w * 0.5, d * 0.5);
    let b0 = [-hw, 0.0, -hd];
    let b1 = [hw, 0.0, -hd];
    let b2 = [hw, 0.0, hd];
    let b3 = [-hw, 0.0, hd];
    let m0 = [-hw * 0.62, h * 0.48, -hd * 0.62 + lean_z * 0.35];
    let m1 = [hw * 0.62, h * 0.48, -hd * 0.62 + lean_z * 0.35];
    let m2 = [hw * 0.62, h * 0.48, hd * 0.62 + lean_z * 0.35];
    let m3 = [-hw * 0.62, h * 0.48, hd * 0.62 + lean_z * 0.35];
    let tip = [0.0, h, lean_z];
    let mut v = Vec::with_capacity(48);
    // Base cap
    push_quad(&mut v, b0, b1, b2, b3);
    // Lower tapered shaft
    push_quad(&mut v, b0, b1, m1, m0);
    push_quad(&mut v, b1, b2, m2, m1);
    push_quad(&mut v, b2, b3, m3, m2);
    push_quad(&mut v, b3, b0, m0, m3);
    // Sharp jagged apex
    v.extend_from_slice(&[m0, m1, tip]);
    v.extend_from_slice(&[m1, m2, tip]);
    v.extend_from_slice(&[m2, m3, tip]);
    v.extend_from_slice(&[m3, m0, tip]);
    finish_soup(v)
}

/// Angled chitinous rib buttress rising from y=0 to y=h with top overhang along +Z.
fn rib_buttress_mesh(w: f32, d: f32, h: f32, lean_z: f32) -> Mesh {
    let (hw, hd) = (w * 0.5, d * 0.5);
    let b0 = [-hw, 0.0, -hd];
    let b1 = [hw, 0.0, -hd];
    let b2 = [hw, 0.0, hd];
    let b3 = [-hw, 0.0, hd];
    let t0 = [-hw * 0.68, h, -hd * 0.68 + lean_z];
    let t1 = [hw * 0.68, h, -hd * 0.68 + lean_z];
    let t2 = [hw * 0.68, h, hd * 0.68 + lean_z];
    let t3 = [-hw * 0.68, h, hd * 0.68 + lean_z];
    let mut v = Vec::with_capacity(36);
    push_quad(&mut v, t3, t2, t1, t0);
    push_quad(&mut v, b0, b1, b2, b3);
    push_quad(&mut v, b3, b2, t2, t3);
    push_quad(&mut v, b1, b0, t0, t1);
    push_quad(&mut v, b2, b1, t1, t2);
    push_quad(&mut v, b0, b3, t3, t0);
    finish_soup(v)
}

fn mat_solid(rgb: [f32; 3], metallic: f32, roughness: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(rgb[0], rgb[1], rgb[2]),
        metallic,
        perceptual_roughness: roughness,
        ..default()
    }
}

fn mat_glow(rgb: [f32; 3], scale: f32, metallic: f32, roughness: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(rgb[0], rgb[1], rgb[2]),
        emissive: LinearRgba::rgb(rgb[0] * scale, rgb[1] * scale, rgb[2] * scale),
        metallic,
        perceptual_roughness: roughness,
        ..default()
    }
}

struct TbsPalette {
    obsidian: Handle<StandardMaterial>,
    chitin: Handle<StandardMaterial>,
    iron: Handle<StandardMaterial>,
    corrupt_gold: Handle<StandardMaterial>,
    gold_trim: Handle<StandardMaterial>,
    crimson_glow: Handle<StandardMaterial>,
    crownstone_glow: Handle<StandardMaterial>,
    banner: Handle<StandardMaterial>,
}

fn spawn_part(
    commands: &mut Commands,
    mesh: Handle<Mesh>,
    mat: Handle<StandardMaterial>,
    tf: Transform,
    name: &'static str,
) -> Entity {
    commands
        .spawn((
            Mesh3d(mesh),
            MeshMaterial3d(mat),
            tf,
            BroodSpireEntity,
            crate::human_presence::CamSeeThrough,
            Name::new(name),
        ))
        .id()
}

/// Dominion standard: dark iron pike, crimson-black cloth, etched gold bar, purple crystal sigil.
fn spawn_dominion_standard(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    pal: &TbsPalette,
    x: f32,
    y_base: f32,
    z: f32,
) {
    let pole = meshes.add(frustum_mesh(0.08, 0.04, 4.2, 6));
    let bar = meshes.add(slab_mesh(1.05, 0.09, 0.09));
    let cloth = meshes.add(slab_mesh(0.80, 2.2, 0.04));
    let sigil = meshes.add(diamond_crystal_mesh(0.20, 0.34));
    spawn_part(commands, pole, pal.iron.clone(), Transform::from_xyz(x, y_base, z), "TbsStandardPole");
    spawn_part(commands, bar, pal.corrupt_gold.clone(), Transform::from_xyz(x, y_base + 3.65, z), "TbsStandardBar");
    spawn_part(commands, cloth, pal.banner.clone(), Transform::from_xyz(x, y_base + 2.50, z + 0.05), "TbsStandardCloth");
    spawn_part(commands, sigil, pal.crownstone_glow.clone(), Transform::from_xyz(x, y_base + 2.60, z + 0.10), "TbsStandardSigil");
}

/// West Gestation & Bio-Forge Deck bay: dark gunmetal pad, angled chitinous
/// rib-arches, glowing crimson-purple gestation vat, etched gold circuit trim.
fn spawn_bio_forge_bay(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    pal: &TbsPalette,
    cx: f32,
    cz: f32,
) {
    let pad = meshes.add(slab_mesh(5.8, 0.28, 5.4));
    spawn_part(commands, pad, pal.iron.clone(), Transform::from_xyz(cx, 0.14, cz), "TbsBioForgePad");
    let trim = meshes.add(slab_mesh(5.96, 0.08, 5.56));
    spawn_part(commands, trim, pal.corrupt_gold.clone(), Transform::from_xyz(cx, 0.28, cz), "TbsBioForgeGoldTrim");

    // Four angled chitinous rib-pillars framing the bio-forge bay.
    let rib = meshes.add(rib_buttress_mesh(0.46, 0.62, 3.8, 0.48));
    for (dx, dz, rot_y) in [
        (-2.2, -2.0, std::f32::consts::FRAC_PI_4),
        (2.2, -2.0, -std::f32::consts::FRAC_PI_4),
        (-2.2, 2.0, 3.0 * std::f32::consts::FRAC_PI_4),
        (2.2, 2.0, -3.0 * std::f32::consts::FRAC_PI_4),
    ] {
        spawn_part(
            commands,
            rib.clone(),
            pal.chitin.clone(),
            Transform::from_xyz(cx + dx, 0.28, cz + dz).with_rotation(Quat::from_rotation_y(rot_y)),
            "TbsBioForgeRib",
        );
    }

    // Overhead armored gantry crown and jagged dorsal spine.
    let crown = meshes.add(slab_mesh(5.1, 0.34, 4.6));
    spawn_part(commands, crown, pal.obsidian.clone(), Transform::from_xyz(cx, 4.05, cz), "TbsBioForgeCrown");
    let circuit_band = meshes.add(slab_mesh(5.24, 0.08, 0.20));
    spawn_part(commands, circuit_band, pal.corrupt_gold.clone(), Transform::from_xyz(cx, 4.24, cz), "TbsBioForgeCircuit");
    let dorsal = meshes.add(jagged_spine_mesh(0.70, 1.4, 3.2, -0.55));
    spawn_part(
        commands,
        dorsal,
        pal.chitin.clone(),
        Transform::from_xyz(cx - 0.9, 4.20, cz).with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
        "TbsBioForgeSpine",
    );

    // Central glowing gestation vat (obsidian collar + crimson-purple bio-core).
    let vat_base = meshes.add(frustum_mesh(1.15, 1.05, 0.65, 8));
    let vat_core = meshes.add(frustum_mesh(0.78, 0.72, 2.35, 8));
    let vat_cap = meshes.add(frustum_mesh(1.05, 0.85, 0.55, 8));
    spawn_part(commands, vat_base, pal.obsidian.clone(), Transform::from_xyz(cx, 0.28, cz), "TbsGestationVatBase");
    spawn_part(commands, vat_core, pal.crimson_glow.clone(), Transform::from_xyz(cx, 0.93, cz), "TbsGestationVatCore");
    spawn_part(commands, vat_cap, pal.chitin.clone(), Transform::from_xyz(cx, 3.28, cz), "TbsGestationVatCap");

    // Front relay beacon crystal facing the central deck.
    let beacon = meshes.add(diamond_crystal_mesh(0.24, 0.48));
    spawn_part(commands, beacon, pal.crownstone_glow.clone(), Transform::from_xyz(cx + 2.65, 4.20, cz), "TbsBioForgeBeacon");
}

fn spawn_brood_spire_geometry(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let pal = TbsPalette {
        obsidian: materials.add(mat_solid(TBS_OBSIDIAN, 0.48, 0.44)),
        chitin: materials.add(mat_solid(TBS_CHITIN, 0.52, 0.38)),
        iron: materials.add(mat_solid(TBS_IRON, 0.72, 0.34)),
        corrupt_gold: materials.add(mat_solid(TBS_CORRUPT_GOLD, 0.82, 0.26)),
        gold_trim: materials.add(mat_solid(TBS_GOLD_TRIM, 0.86, 0.22)),
        crimson_glow: materials.add(mat_glow(TBS_PSIONIC_CRIMSON, 2.5, 0.16, 0.18)),
        crownstone_glow: materials.add(mat_glow(TBS_CROWNSTONE_PURPLE, 2.6, 0.14, 0.16)),
        banner: materials.add(mat_solid(TBS_BANNER_DARK, 0.25, 0.52)),
    };

    // 1. Orbital mothership deck: dark obsidian-chitin hull over an armored skirt.
    let hull = meshes.add(frustum_mesh(33.2, 34.4, 2.0, 16));
    spawn_part(commands, hull, pal.chitin.clone(), Transform::from_xyz(0.0, -2.3, -1.0), "TbsHullSkirt");
    let deck = meshes.add(frustum_mesh(34.4, 34.4, 0.30, 16));
    spawn_part(commands, deck, pal.obsidian.clone(), Transform::from_xyz(0.0, -0.30, -1.0), "TbsMainDeck");

    // Stepped perimeter parapet, etched gold circuitry ring, and red-purple plasma seam.
    let rim_wall = meshes.add(ring_mesh(PERIMETER_RIM_RADIUS, PERIMETER_RIM_RADIUS + 0.95, 0.62, 16));
    let rim_gold = meshes.add(ring_mesh(PERIMETER_RIM_RADIUS - 0.12, PERIMETER_RIM_RADIUS + 0.12, 0.68, 16));
    let rim_seam = meshes.add(ring_mesh(PERIMETER_RIM_RADIUS + 0.38, PERIMETER_RIM_RADIUS + 0.58, 0.66, 16));
    spawn_part(commands, rim_wall, pal.chitin.clone(), Transform::from_xyz(0.0, 0.0, -1.0), "TbsPerimeterRim");
    spawn_part(commands, rim_gold, pal.corrupt_gold.clone(), Transform::from_xyz(0.0, 0.0, -1.0), "TbsPerimeterGoldCircuit");
    spawn_part(commands, rim_seam, pal.crimson_glow.clone(), Transform::from_xyz(0.0, 0.0, -1.0), "TbsPerimeterPlasmaSeam");

    // 12 outer defensive spines jutting upward and outward around the rim (BROOD_SPIRE.md 5.5).
    let outer_spine = meshes.add(jagged_spine_mesh(1.35, 1.55, 8.8, 2.6));
    let spine_tip = meshes.add(diamond_crystal_mesh(0.28, 0.65));
    for i in 0..12 {
        let a = TAU * (i as f32) / 12.0;
        let r = PERIMETER_RIM_RADIUS + 0.75;
        let sx = r * a.cos();
        let sz = -1.0 + r * a.sin();
        let yaw = a.atan2(1.0); // unused; compute outward yaw directly
        let _ = yaw;
        let outward_rot = Quat::from_rotation_y(-a + std::f32::consts::FRAC_PI_2);
        spawn_part(
            commands,
            outer_spine.clone(),
            pal.chitin.clone(),
            Transform::from_xyz(sx, 0.0, sz).with_rotation(outward_rot),
            "TbsOuterDefensiveSpine",
        );
        let tip_r = r + 2.55;
        spawn_part(
            commands,
            spine_tip.clone(),
            pal.crimson_glow.clone(),
            Transform::from_xyz(tip_r * a.cos(), 8.95, -1.0 + tip_r * a.sin()),
            "TbsOuterSpineEmitter",
        );
    }

    // Radial etched golden circuitry veins & aggressive crimson-purple plasma conduits across deck.
    let radial_gold = meshes.add(slab_mesh(0.32, 0.03, 38.0));
    let radial_vein = meshes.add(slab_mesh(0.14, 0.04, 37.4));
    for i in 0..4 {
        let angle = (i as f32) * std::f32::consts::FRAC_PI_4;
        spawn_part(
            commands,
            radial_gold.clone(),
            pal.corrupt_gold.clone(),
            Transform::from_xyz(0.0, 0.015, -1.0).with_rotation(Quat::from_rotation_y(angle)),
            "TbsDeckGoldCircuit",
        );
        spawn_part(
            commands,
            radial_vein.clone(),
            pal.crimson_glow.clone(),
            Transform::from_xyz(0.0, 0.025, -1.0).with_rotation(Quat::from_rotation_y(angle)),
            "TbsDeckPlasmaVein",
        );
    }

    // Concentric industrial iron walkways & golden circuit rings around the core.
    let mid_circuit = meshes.add(ring_mesh(11.4, 11.75, 0.05, 16));
    let inner_walk = meshes.add(ring_mesh(3.9, 5.2, 0.04, 16));
    let inner_vein = meshes.add(ring_mesh(4.35, 4.75, 0.06, 16));
    spawn_part(commands, mid_circuit, pal.corrupt_gold.clone(), Transform::from_xyz(0.0, 0.0, 0.0), "TbsMidGoldRing");
    spawn_part(commands, inner_walk, pal.iron.clone(), Transform::from_xyz(0.0, 0.0, 0.0), "TbsInnerWalkway");
    spawn_part(commands, inner_vein, pal.crimson_glow.clone(), Transform::from_xyz(0.0, 0.0, 0.0), "TbsInnerPlasmaConduit");

    // 2. Central Consumption & Psionic Relay Core (0, 0) - vertical jagged centerpiece.
    let [cx, cz] = CORE_CENTER;
    let core_step1 = meshes.add(frustum_mesh(3.15, 2.75, 0.42, 8));
    let core_step2 = meshes.add(frustum_mesh(2.45, 2.10, 0.50, 8));
    let core_gold_ring = meshes.add(ring_mesh(2.05, 2.42, 0.14, 8));
    let core_well = meshes.add(frustum_mesh(1.65, 1.50, 0.18, 8));
    let core_column = meshes.add(frustum_mesh(0.68, 0.28, 7.6, 6));
    let core_crystal = meshes.add(diamond_crystal_mesh(0.95, 1.85));
    let core_halo_lo = meshes.add(ring_mesh(1.45, 1.78, 0.16, 8));
    let core_halo_hi = meshes.add(ring_mesh(1.10, 1.38, 0.14, 8));
    spawn_part(commands, core_step1, pal.chitin.clone(), Transform::from_xyz(cx, 0.0, cz), "TbsCorePlinthBase");
    spawn_part(commands, core_step2, pal.obsidian.clone(), Transform::from_xyz(cx, 0.42, cz), "TbsCorePlinthUpper");
    spawn_part(commands, core_gold_ring, pal.corrupt_gold.clone(), Transform::from_xyz(cx, 0.92, cz), "TbsCoreGoldRing");
    spawn_part(commands, core_well, pal.crimson_glow.clone(), Transform::from_xyz(cx, 0.90, cz), "TbsCorePlasmaWell");
    spawn_part(commands, core_column, pal.chitin.clone(), Transform::from_xyz(cx, 0.95, cz), "TbsCoreSpireColumn");
    spawn_part(commands, core_crystal, pal.crownstone_glow.clone(), Transform::from_xyz(cx, 9.6, cz), "TbsCoreCrownstone");
    spawn_part(commands, core_halo_lo, pal.corrupt_gold.clone(), Transform::from_xyz(cx, 5.2, cz), "TbsCoreHaloLow");
    spawn_part(commands, core_halo_hi, pal.crimson_glow.clone(), Transform::from_xyz(cx, 7.4, cz), "TbsCoreHaloHigh");

    // Four aggressive diagonal chitin spines arching inward around the central core.
    let core_rib = meshes.add(jagged_spine_mesh(0.58, 0.72, 6.8, -1.15));
    for i in 0..4 {
        let a = std::f32::consts::FRAC_PI_4 + (i as f32) * std::f32::consts::FRAC_PI_2;
        let rx = cx + 2.25 * a.cos();
        let rz = cz + 2.25 * a.sin();
        let rot = Quat::from_rotation_y(-a + std::f32::consts::FRAC_PI_2);
        spawn_part(
            commands,
            core_rib.clone(),
            pal.chitin.clone(),
            Transform::from_xyz(rx, 0.42, rz).with_rotation(rot),
            "TbsCoreRibSpine",
        );
    }

    // 3. South Arrival / Return Teleport Pad (E returns to Sanctuary).
    let [px, pz] = RETURN_PAD_SPOT;
    let pad_base = meshes.add(frustum_mesh(2.60, 2.38, 0.16, 8));
    let pad_gold = meshes.add(ring_mesh(1.88, 2.26, 0.10, 8));
    let pad_glow = meshes.add(ring_mesh(1.42, 1.76, 0.12, 8));
    let pad_ent = spawn_part(commands, pad_base, pal.iron.clone(), Transform::from_xyz(px, 0.0, pz), "TbsReturnPadBase");
    commands.entity(pad_ent).insert(BroodSpireReturnPad);
    spawn_part(commands, pad_gold, pal.corrupt_gold.clone(), Transform::from_xyz(px, 0.15, pz), "TbsReturnPadGoldRing");
    spawn_part(commands, pad_glow, pal.crimson_glow.clone(), Transform::from_xyz(px, 0.16, pz), "TbsReturnPadPlasmaRing");

    // Twin boarding pylons flanking the Return Teleport Pad (outside use radius).
    let pad_pylon = meshes.add(jagged_spine_mesh(0.42, 0.48, 3.0, 0.15));
    let pad_gem = meshes.add(diamond_crystal_mesh(0.18, 0.36));
    for sx in [-3.4, 3.4] {
        spawn_part(commands, pad_pylon.clone(), pal.chitin.clone(), Transform::from_xyz(px + sx, 0.0, pz), "TbsPadPylon");
        spawn_part(commands, pad_gem.clone(), pal.crownstone_glow.clone(), Transform::from_xyz(px + sx, 3.25, pz + 0.12), "TbsPadPylonCrystal");
    }

    // 4. Dominion Command Dais (north of core, ready for future QUEST-TBS-1).
    let [lx, lz] = COMMAND_DAIS_SPOT;
    let dais = meshes.add(frustum_mesh(2.25, 1.98, 0.24, 8));
    let dais_trim = meshes.add(ring_mesh(1.75, 2.00, 0.08, 8));
    let dais_ent = spawn_part(commands, dais, pal.obsidian.clone(), Transform::from_xyz(lx, 0.0, lz), "DominionCommandDais");
    commands.entity(dais_ent).insert(DominionCommandDais);
    spawn_part(commands, dais_trim, pal.gold_trim.clone(), Transform::from_xyz(lx, 0.22, lz), "DominionDaisGoldTrim");

    // 5. North Apex Command Spire - Throne of the Hivelord (BROOD_SPIRE.md 5.1).
    let [hx, hz] = APEX_SPIRE_SPOT;
    let spire_plinth = meshes.add(frustum_mesh(4.2, 3.6, 1.8, 8));
    let spire_lower = meshes.add(frustum_mesh(3.1, 2.2, 5.4, 8));
    let spire_upper = meshes.add(frustum_mesh(2.0, 0.65, 6.8, 6));
    let spire_apex = meshes.add(jagged_spine_mesh(1.3, 1.3, 5.0, 0.0));
    let spire_crown = meshes.add(diamond_crystal_mesh(0.92, 1.75));
    let spire_circuit = meshes.add(ring_mesh(2.18, 2.48, 0.26, 8));
    let spire_plasma = meshes.add(ring_mesh(1.52, 1.84, 0.24, 8));
    spawn_part(commands, spire_plinth, pal.obsidian.clone(), Transform::from_xyz(hx, 0.0, hz), "ApexSpirePlinth");
    spawn_part(commands, spire_lower, pal.chitin.clone(), Transform::from_xyz(hx, 1.8, hz), "ApexSpireLower");
    spawn_part(commands, spire_upper, pal.obsidian.clone(), Transform::from_xyz(hx, 7.2, hz), "ApexSpireUpper");
    spawn_part(commands, spire_apex, pal.chitin.clone(), Transform::from_xyz(hx, 13.8, hz), "ApexSpirePeak");
    spawn_part(commands, spire_crown, pal.crownstone_glow.clone(), Transform::from_xyz(hx, 12.2, hz + 1.15), "ApexCrownstoneBeacon");
    spawn_part(commands, spire_circuit, pal.corrupt_gold.clone(), Transform::from_xyz(hx, 7.1, hz), "ApexSpireGoldCircuit");
    spawn_part(commands, spire_plasma, pal.crimson_glow.clone(), Transform::from_xyz(hx, 10.6, hz), "ApexSpirePlasmaBand");

    // Flank armored buttresses and twin psionic relay obelisks beside the Apex Spire.
    let wing = meshes.add(rib_buttress_mesh(1.35, 1.8, 6.4, 0.8));
    let obelisk = meshes.add(jagged_spine_mesh(1.4, 1.4, 8.2, 0.0));
    let obelisk_gem = meshes.add(diamond_crystal_mesh(0.46, 0.95));
    for dx in [-5.8, 5.8] {
        spawn_part(commands, wing.clone(), pal.chitin.clone(), Transform::from_xyz(hx + dx * 0.56, 0.0, hz + 0.8), "ApexSpireButtress");
        spawn_part(commands, obelisk.clone(), pal.obsidian.clone(), Transform::from_xyz(hx + dx, 0.0, hz + 1.5), "ApexRelayObelisk");
        spawn_part(commands, obelisk_gem.clone(), pal.crimson_glow.clone(), Transform::from_xyz(hx + dx, 8.55, hz + 1.5), "ApexRelayCrystal");
    }

    // 6. West Gestation & Bio-Forge Decks (BROOD_SPIRE.md 5.2).
    for [mx, mz] in BIO_FORGE_SPOTS {
        spawn_bio_forge_bay(commands, meshes, &pal, mx, mz);
    }

    // 7. East Psionic Relay Array (BROOD_SPIRE.md 5.3).
    let [ex, ez] = RELAY_ARRAY_SPOT;
    let e_base = meshes.add(frustum_mesh(3.8, 3.3, 1.6, 8));
    let e_frame = meshes.add(frustum_mesh(2.9, 2.1, 2.6, 8));
    let e_ring = meshes.add(ring_mesh(1.25, 1.68, 0.34, 8));
    let e_crystal = meshes.add(diamond_crystal_mesh(1.15, 2.25));
    spawn_part(commands, e_base, pal.obsidian.clone(), Transform::from_xyz(ex, 0.0, ez), "PsionicRelayBase");
    spawn_part(commands, e_frame, pal.chitin.clone(), Transform::from_xyz(ex, 1.6, ez), "PsionicRelayHousing");
    spawn_part(
        commands,
        e_ring,
        pal.corrupt_gold.clone(),
        Transform::from_xyz(ex - 2.35, 3.3, ez).with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        "PsionicRelayGoldAperture",
    );
    spawn_part(commands, e_crystal, pal.crownstone_glow.clone(), Transform::from_xyz(ex, 5.8, ez), "PsionicRelayCrownstone");

    let relay_pylon = meshes.add(jagged_spine_mesh(1.25, 1.25, 5.2, 0.0));
    let relay_node = meshes.add(diamond_crystal_mesh(0.45, 0.90));
    for dz in [-6.2, 6.2] {
        spawn_part(commands, relay_pylon.clone(), pal.chitin.clone(), Transform::from_xyz(ex - 0.6, 0.0, ez + dz), "PsionicRelayPylon");
        spawn_part(commands, relay_node.clone(), pal.crimson_glow.clone(), Transform::from_xyz(ex - 0.6, 5.55, ez + dz), "PsionicRelayNode");
    }

    // 8. Four inner obsidian circuit obelisks + Dominion standards framing the deck.
    let inner_obelisk = meshes.add(jagged_spine_mesh(0.82, 0.82, 4.4, 0.0));
    let inner_gem = meshes.add(diamond_crystal_mesh(0.26, 0.52));
    for [ox, oz] in [[-6.8, 6.2], [6.8, 6.2], [-6.8, -7.2], [6.8, -7.2]] {
        spawn_part(commands, inner_obelisk.clone(), pal.obsidian.clone(), Transform::from_xyz(ox, 0.0, oz), "TbsInnerObelisk");
        spawn_part(commands, inner_gem.clone(), pal.crimson_glow.clone(), Transform::from_xyz(ox, 4.65, oz), "TbsInnerObeliskCrystal");
    }
    for [bx, bz] in [[-3.8, -11.4], [3.8, -11.4], [-4.6, 10.6], [4.6, 10.6]] {
        spawn_dominion_standard(commands, meshes, &pal, bx, 0.0, bz);
    }

    // 9. Distinct Brood Spire orbital lighting: cool rim key + crimson-purple core light.
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(0.92, 0.78, 0.96),
            illuminance: 10_500.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(14.0, 22.0, 12.0).looking_at(Vec3::ZERO, Vec3::Y),
        BroodSpireEntity,
        Name::new("TbsOrbitalKeyLight"),
    ));
    commands.spawn((
        PointLight {
            color: Color::srgb(0.92, 0.24, 0.56),
            intensity: 460_000.0,
            range: 28.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(0.0, 5.4, 0.0),
        BroodSpireEntity,
        Name::new("TbsCoreLight"),
    ));
}

fn sync_brood_spire_hub(
    mut commands: Commands,
    travel: Option<Res<HexTravelState>>,
    existing: Query<Entity, With<BroodSpireEntity>>,
    mut presence: Option<ResMut<SoftPresence>>,
    mut visit: ResMut<BroodSpireVisitState>,
    mut meshes: Option<ResMut<Assets<Mesh>>>,
    mut materials: Option<ResMut<Assets<StandardMaterial>>>,
) {
    let here = travel
        .as_deref()
        .is_some_and(|t| t.current == PlaceId::BroodSpire);
    if !here {
        for entity in &existing {
            commands.entity(entity).despawn();
        }
        if visit.active || visit.near_return_pad || !visit.last_line.is_empty() {
            visit.active = false;
            visit.near_return_pad = false;
            visit.last_line.clear();
        }
        return;
    }

    if !visit.active {
        visit.active = true;
        visit.visits = visit.visits.saturating_add(1);
        visit.last_line = ARRIVAL_LINE.to_string();
        if let Some(p) = presence.as_deref_mut() {
            p.position = TBS_SPAWN_POS;
            p.velocity = Vec3::ZERO;
        }
    }

    if !existing.is_empty() {
        return;
    }
    let (Some(mut meshes), Some(mut materials)) = (meshes.take(), materials.take()) else {
        return;
    };
    spawn_brood_spire_geometry(&mut commands, &mut meshes, &mut materials);
}

type TbsTravelerFilter = (
    With<crate::local_human_sim::PracticeTraveler>,
    Without<crate::mercy_harvest_nodes::MercyHarvestNode>,
    Without<crate::world_props::GlowShrinePedestal>,
);

/// Hide Sanctuary wild nodes, glow shrines, and practice travelers while TBS
/// is current. Restore only when leaving every hub that hides them, so hops
/// between The Well, TAUN, and TBS never flash Sanctuary scenery.
fn hide_sanctuary_scenery_in_brood_spire(
    travel: Option<Res<HexTravelState>>,
    mut was_here: Local<bool>,
    mut nodes: Query<&mut Visibility, With<crate::mercy_harvest_nodes::MercyHarvestNode>>,
    mut shrines: Query<
        &mut Visibility,
        (
            With<crate::world_props::GlowShrinePedestal>,
            Without<crate::mercy_harvest_nodes::MercyHarvestNode>,
        ),
    >,
    mut travelers: Query<&mut Visibility, TbsTravelerFilter>,
) {
    let current = travel.as_deref().map(|t| t.current);
    let here = current == Some(PlaceId::BroodSpire);
    if here {
        *was_here = true;
        for mut vis in &mut nodes {
            vis.set_if_neq(Visibility::Hidden);
        }
        for mut vis in &mut shrines {
            vis.set_if_neq(Visibility::Hidden);
        }
        for mut vis in &mut travelers {
            vis.set_if_neq(Visibility::Hidden);
        }
    } else if *was_here {
        *was_here = false;
        if current.is_some_and(hides_sanctuary_scenery) {
            return;
        }
        for mut vis in &mut nodes {
            vis.set_if_neq(Visibility::Inherited);
        }
        for mut vis in &mut shrines {
            vis.set_if_neq(Visibility::Inherited);
        }
        for mut vis in &mut travelers {
            vis.set_if_neq(Visibility::Inherited);
        }
    }
}

fn update_return_pad_proximity(
    travel: Option<Res<HexTravelState>>,
    presence: Option<Res<SoftPresence>>,
    mut visit: ResMut<BroodSpireVisitState>,
) {
    let here = travel
        .as_deref()
        .is_some_and(|t| t.current == PlaceId::BroodSpire);
    if !here {
        visit.near_return_pad = false;
        return;
    }
    let Some(p) = presence.as_deref() else {
        visit.near_return_pad = false;
        return;
    };
    let near = near_return_pad(p.position.x, p.position.z);
    if visit.near_return_pad != near {
        visit.near_return_pad = near;
        visit.last_line = if near {
            RETURN_PAD_PROMPT.to_string()
        } else {
            ARRIVAL_LINE.to_string()
        };
    }
}

fn use_return_pad(
    input: Option<Res<PlayerInput>>,
    mut travel: Option<ResMut<HexTravelState>>,
    mut bind: Option<ResMut<LivedHourBind>>,
    mut embassy: Option<ResMut<EmbassyYard>>,
    mut presence: Option<ResMut<SoftPresence>>,
    mut visit: ResMut<BroodSpireVisitState>,
) {
    if !visit.near_return_pad {
        return;
    }
    let Some(input) = input.as_deref() else {
        return;
    };
    if !input.interact {
        return;
    }
    let Some(mut travel) = travel.take() else {
        return;
    };
    if travel.current != PlaceId::BroodSpire {
        return;
    }
    if let Some(mut bind) = bind.take() {
        apply_place(&mut travel, &mut bind, embassy.as_deref_mut(), PlaceId::Sanctuary, true);
    } else {
        travel.current = PlaceId::Sanctuary;
    }
    if let Some(p) = presence.as_deref_mut() {
        p.position = Vec3::new(0.0, 0.9, 6.0);
        p.velocity = Vec3::ZERO;
    }
    visit.active = false;
    visit.near_return_pad = false;
    visit.last_line.clear();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::climate_plane::{dress_realm_for_place, dress_token_for_place};
    use crate::map_minimap::{WorldMapFog, WORLD_MAP_HUB_PINS};
    use crate::ore_vein::vein_spots;
    use crate::resource_belts::belts_for;
    use crate::terrain::terrace_shown;

    fn tbs_test_app(start: PlaceId) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .insert_resource(HexTravelState { current: start })
            .insert_resource(LivedHourBind::default())
            .insert_resource(SoftPresence::default())
            .init_resource::<PlayerInput>()
            .add_plugins(BroodSpireHubPlugin);
        app
    }

    #[test]
    fn hbs1_canon_title_and_full_name() {
        assert_eq!(TBS_TITLE, "TBS");
        assert_eq!(TBS_FULL_NAME, "The Brood Spire");
        assert_eq!(PlaceId::BroodSpire.full_title(), "The Brood Spire");
        assert_eq!(dress_token_for_place(PlaceId::BroodSpire), "TBS");
        assert_eq!(RETURN_PAD_PROMPT, "E return to Sanctuary");
    }

    #[test]
    fn hbs1_spawn_clearance_and_sightline_free_of_solids() {
        assert!(point_clear_of_solids(TBS_SPAWN_POS.x, TBS_SPAWN_POS.z, 0.65));
        assert!(point_clear_of_solids(COMMAND_DAIS_SPOT[0], COMMAND_DAIS_SPOT[1], 0.65));
        for step in 0..=10 {
            let z = 8.2 - step as f32 * 0.42;
            assert!(
                point_clear_of_solids(0.0, z, 0.55),
                "central sightline blocked at z={z}"
            );
        }
        assert!(!point_clear_of_solids(CORE_CENTER[0], CORE_CENTER[1], 0.4));
        for (c, r) in brood_spire_solids() {
            assert!(
                c.distance(Vec2::new(0.0, -1.0)) + r < 23.4,
                "{c:?} solid past the deck edge"
            );
        }
    }

    #[test]
    fn hbs1_collision_solids_wired_only_in_brood_spire() {
        let tbs = crate::collide::prop_solids(Some(PlaceId::BroodSpire), Some(7)).count();
        assert_eq!(tbs, TBS_SOLIDS.len());
        let taun = crate::collide::prop_solids(Some(PlaceId::Taun), Some(6)).count();
        assert_eq!(taun, crate::taun_hub::TAUN_SOLIDS.len());
        assert!(crate::collide::prop_solids(Some(PlaceId::BroodSpire), Some(7))
            .all(|(c, _)| c.distance(Vec2::new(TBS_SPAWN_POS.x, TBS_SPAWN_POS.z)) > 0.65));
    }

    #[test]
    fn hbs1_zero_wild_resources_and_zero_sanctuary_foliage_in_tbs() {
        assert!(vein_spots(PlaceId::BroodSpire).is_empty());
        assert!(belts_for(PlaceId::BroodSpire).next().is_none());
        let realm = dress_realm_for_place(PlaceId::BroodSpire);
        assert_eq!(realm, Some(7));
        assert!(!terrace_shown(realm));
        assert_eq!(dress_realm_for_place(PlaceId::Taun), Some(6));
        assert_eq!(dress_realm_for_place(PlaceId::TheWell), Some(5));
        assert_eq!(dress_realm_for_place(PlaceId::Sanctuary), Some(0));
    }

    #[test]
    fn hbs1_world_map_pin_and_sanctuary_fog_isolation() {
        assert!(WORLD_MAP_HUB_PINS.contains(&PlaceId::BroodSpire));
        assert!(WORLD_MAP_HUB_PINS.contains(&PlaceId::Taun));
        assert!(WORLD_MAP_HUB_PINS.contains(&PlaceId::TheWell));
        assert!(WORLD_MAP_HUB_PINS.contains(&PlaceId::Sanctuary));
        assert!(WORLD_MAP_HUB_PINS.contains(&PlaceId::Heartwood));
        assert!(WORLD_MAP_HUB_PINS.contains(&PlaceId::Depths));
        assert_eq!(WORLD_MAP_HUB_PINS.len(), 7);

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(HexTravelState {
                current: PlaceId::BroodSpire,
            })
            .insert_resource(SoftPresence {
                position: TBS_SPAWN_POS,
                ..Default::default()
            })
            .add_plugins(crate::map_minimap::MapMinimapPlugin);
        app.update();
        assert_eq!(
            app.world().resource::<WorldMapFog>().revealed_count(),
            0,
            "Sanctuary fog must stay isolated when walking in TBS"
        );
    }

    #[test]
    fn hbs1_spawns_on_enter_and_return_pad_travels_back_to_sanctuary() {
        let mut app = tbs_test_app(PlaceId::Sanctuary);
        app.update();
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<BroodSpireEntity>>()
                .iter(app.world())
                .count(),
            0,
            "Sanctuary must not spawn TBS geometry"
        );

        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::BroodSpire;
        app.update();
        let spawned = app
            .world_mut()
            .query_filtered::<Entity, With<BroodSpireEntity>>()
            .iter(app.world())
            .count();
        assert!(spawned > 40, "expected rich TBS architecture, got {spawned}");
        assert!(app.world().resource::<BroodSpireVisitState>().active);
        assert!(app.world().resource::<BroodSpireVisitState>().near_return_pad);
        assert_eq!(app.world().resource::<SoftPresence>().position, TBS_SPAWN_POS);

        // Press E on Return Teleport Pad -> returns to Sanctuary and despawns all TBS entities.
        app.world_mut().resource_mut::<PlayerInput>().interact = true;
        app.update();
        app.world_mut().resource_mut::<PlayerInput>().interact = false;
        app.update();
        assert_eq!(app.world().resource::<HexTravelState>().current, PlaceId::Sanctuary);
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<BroodSpireEntity>>()
                .iter(app.world())
                .count(),
            0,
            "all TBS entities must despawn on exit"
        );
        let visit = app.world().resource::<BroodSpireVisitState>();
        assert!(!visit.active);
        assert!(!visit.near_return_pad);
        assert!(visit.last_line.is_empty());
    }

    #[test]
    fn hbs1_hides_sanctuary_scenery_and_guards_well_taun_tbs_hops() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .insert_resource(HexTravelState {
                current: PlaceId::Sanctuary,
            })
            .insert_resource(LivedHourBind::default())
            .insert_resource(SoftPresence::default())
            .init_resource::<PlayerInput>()
            .add_plugins((
                crate::the_well_hub::TheWellHubPlugin,
                crate::taun_hub::TaunHubPlugin,
                BroodSpireHubPlugin,
            ));

        let node = app
            .world_mut()
            .spawn((
                crate::mercy_harvest_nodes::MercyHarvestNode {
                    name: "Verdant well",
                    climate_id: 1,
                    vitality: 1.0,
                    harvests: 0,
                    pulse: 0.0,
                },
                Visibility::Inherited,
            ))
            .id();
        let shrine = app
            .world_mut()
            .spawn((
                crate::world_props::GlowShrinePedestal,
                Visibility::Inherited,
            ))
            .id();
        let traveler = app
            .world_mut()
            .spawn((
                crate::local_human_sim::PracticeTraveler::for_test(),
                Visibility::Inherited,
            ))
            .id();

        app.update();
        assert_eq!(app.world().get::<Visibility>(node), Some(&Visibility::Inherited));

        // Sanctuary -> TBS hides all three.
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::BroodSpire;
        app.update();
        assert_eq!(app.world().get::<Visibility>(node), Some(&Visibility::Hidden));
        assert_eq!(app.world().get::<Visibility>(shrine), Some(&Visibility::Hidden));
        assert_eq!(app.world().get::<Visibility>(traveler), Some(&Visibility::Hidden));

        // TBS -> TAUN keeps all three hidden (no Sanctuary flash).
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Taun;
        app.update();
        assert_eq!(app.world().get::<Visibility>(node), Some(&Visibility::Hidden));
        assert_eq!(app.world().get::<Visibility>(shrine), Some(&Visibility::Hidden));
        assert_eq!(app.world().get::<Visibility>(traveler), Some(&Visibility::Hidden));

        // TAUN -> TheWell keeps all three hidden.
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::TheWell;
        app.update();
        assert_eq!(app.world().get::<Visibility>(node), Some(&Visibility::Hidden));
        assert_eq!(app.world().get::<Visibility>(shrine), Some(&Visibility::Hidden));
        assert_eq!(app.world().get::<Visibility>(traveler), Some(&Visibility::Hidden));

        // TheWell -> TBS keeps all three hidden.
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::BroodSpire;
        app.update();
        assert_eq!(app.world().get::<Visibility>(node), Some(&Visibility::Hidden));
        assert_eq!(app.world().get::<Visibility>(shrine), Some(&Visibility::Hidden));
        assert_eq!(app.world().get::<Visibility>(traveler), Some(&Visibility::Hidden));

        // TBS -> Sanctuary restores all three cleanly.
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary;
        app.update();
        assert_eq!(app.world().get::<Visibility>(node), Some(&Visibility::Inherited));
        assert_eq!(app.world().get::<Visibility>(shrine), Some(&Visibility::Inherited));
        assert_eq!(app.world().get::<Visibility>(traveler), Some(&Visibility::Inherited));
    }

    fn hub_click_app(settled: bool, book: bool, with_bind: bool) -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(crate::map_minimap::MapMinimapPlugin)
            .insert_resource(HexTravelState {
                current: PlaceId::Sanctuary,
            })
            .insert_resource(crate::hour_sacred::HourSacred {
                session: Default::default(),
                complete: settled,
                hour_three_complete: book,
            });
        if with_bind {
            app.insert_resource(LivedHourBind::default());
        }
        app.update();
        let pin = app
            .world_mut()
            .spawn((
                crate::map_minimap::WorldHubPinBtn(PlaceId::BroodSpire),
                bevy::ui::Pressed,
            ))
            .id();
        (app, pin)
    }

    fn press_hub(app: &mut App, pin: Entity, dest: PlaceId) {
        app.world_mut()
            .entity_mut(pin)
            .insert(crate::map_minimap::WorldHubPinBtn(dest));
        app.world_mut().entity_mut(pin).remove::<bevy::ui::Pressed>();
        app.update();
        app.world_mut().entity_mut(pin).insert(bevy::ui::Pressed);
        app.world_mut()
            .resource_mut::<crate::map_minimap::MapState>()
            .world_open = true;
        app.update();
    }

    #[test]
    fn hbs1_world_map_tbs_click_respects_settled_book_and_bind() {
        let (mut app, pin) = hub_click_app(false, true, true);
        press_hub(&mut app, pin, PlaceId::BroodSpire);
        assert_eq!(app.world().resource::<HexTravelState>().current, PlaceId::Sanctuary);
        assert_eq!(app.world().resource::<crate::map_minimap::MapState>().place, PlaceId::Sanctuary);

        let (mut app, pin) = hub_click_app(true, false, true);
        press_hub(&mut app, pin, PlaceId::BroodSpire);
        assert_eq!(app.world().resource::<HexTravelState>().current, PlaceId::Sanctuary);
        assert_eq!(app.world().resource::<crate::map_minimap::MapState>().place, PlaceId::Sanctuary);

        let (mut app, pin) = hub_click_app(true, true, false);
        press_hub(&mut app, pin, PlaceId::BroodSpire);
        assert_eq!(app.world().resource::<HexTravelState>().current, PlaceId::Sanctuary);
        assert_eq!(app.world().resource::<crate::map_minimap::MapState>().place, PlaceId::Sanctuary);

        let (mut app, pin) = hub_click_app(true, true, true);
        press_hub(&mut app, pin, PlaceId::BroodSpire);
        assert_eq!(app.world().resource::<HexTravelState>().current, PlaceId::BroodSpire);
        assert_eq!(app.world().resource::<crate::map_minimap::MapState>().place, PlaceId::BroodSpire);
    }

    #[test]
    fn hbs1_tbs_does_not_track_or_prompt_hidden_sanctuary_nodes() {
        use crate::first_harvest_epiphany::{
            update_world_care_prompt, FirstHarvestEpiphany, WorldCarePromptRoot,
        };
        use crate::first_session_guidance::{FirstSessionGuidance, GuidanceObjective};
        use crate::mercy_harvest_nodes::{
            MercyHarvestNode, MercyHarvestNodesPlugin, NearbyMercyNode,
        };

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .insert_resource(HexTravelState {
                current: PlaceId::Sanctuary,
            })
            .insert_resource(SoftPresence {
                position: TBS_SPAWN_POS,
                ..Default::default()
            })
            .init_resource::<FirstHarvestEpiphany>()
            .init_resource::<FirstSessionGuidance>()
            .add_plugins((MercyHarvestNodesPlugin, bevy::input::InputPlugin))
            .init_resource::<crate::fabricator::FabricatorYard>()
            .init_resource::<crate::harvest_feel::SoftRbePool>()
            .add_systems(Update, update_world_care_prompt);
        app.world_mut()
            .resource_mut::<FirstSessionGuidance>()
            .objective = GuidanceObjective::HarvestWithInteract;
        app.world_mut()
            .spawn((WorldCarePromptRoot, Visibility::Hidden));
        let node = app
            .world_mut()
            .spawn((
                MercyHarvestNode {
                    name: "Verdant well",
                    climate_id: 1,
                    vitality: 1.0,
                    harvests: 0,
                    pulse: 0.0,
                },
                Transform::from_translation(TBS_SPAWN_POS),
                Visibility::Visible,
            ))
            .id();

        let prompt_vis = |app: &mut App| {
            let mut q = app
                .world_mut()
                .query_filtered::<&Visibility, With<WorldCarePromptRoot>>();
            *q.single(app.world()).unwrap()
        };

        app.update();
        let nearby = app.world().resource::<NearbyMercyNode>();
        assert_eq!(nearby.entity, Some(node));
        assert!(nearby.in_range);
        assert!(nearby.nodes_exist);
        assert_eq!(prompt_vis(&mut app), Visibility::Visible);

        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::BroodSpire;
        app.update();
        let nearby = app.world().resource::<NearbyMercyNode>();
        assert_eq!(nearby.entity, None);
        assert!(!nearby.in_range);
        assert!(!nearby.nodes_exist);
        assert_eq!(prompt_vis(&mut app), Visibility::Hidden);

        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary;
        app.update();
        let nearby = app.world().resource::<NearbyMercyNode>();
        assert_eq!(nearby.entity, Some(node));
        assert!(nearby.in_range);
        assert_eq!(prompt_vis(&mut app), Visibility::Visible);
    }
}

