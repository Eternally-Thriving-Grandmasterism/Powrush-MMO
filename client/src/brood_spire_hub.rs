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
/// HUB-ARCH-TBS-1: angular Draek dreadnought command deck outline (x, z), in order.
/// Chevron prow north (-Z), twin swept flank bastion wings, aft hull-trench notches
/// between each wing and the stern, and a chevron stern south (+Z). Not a circle.
pub const TBS_DECK_OUTLINE: [[f32; 2]; 34] = [
    [0.0, -28.0],
    [3.6, -23.0],
    [5.2, -18.0],
    [5.6, -13.0],
    [12.0, -15.5],
    [19.0, -14.0],
    [24.5, -9.5],
    [26.0, -4.0],
    [24.0, 1.5],
    [22.0, 5.5],
    [17.5, 8.2],
    [13.0, 7.6],
    [9.8, 4.6],
    [8.4, 7.2],
    [7.6, 10.0],
    [7.0, 13.0],
    [4.4, 15.8],
    [0.0, 17.8],
    [-4.4, 15.8],
    [-7.0, 13.0],
    [-7.6, 10.0],
    [-8.4, 7.2],
    [-9.6, 4.8],
    [-12.6, 8.0],
    [-16.6, 8.8],
    [-21.0, 6.4],
    [-22.4, 3.0],
    [-24.0, -2.5],
    [-22.6, -8.0],
    [-17.5, -12.4],
    [-11.5, -14.6],
    [-5.6, -13.0],
    [-5.2, -18.0],
    [-3.6, -23.0],
];
/// HUB-ARCH-TBS-1 r2: twin Apex relay obelisk centers (x, z), moved inward from
/// (+/-5.8, -16.0) so each full solid footprint sits on the angular prow deck.
pub const APEX_RELAY_OBELISK_SPOTS: [[f32; 2]; 2] = [[-3.8, -13.6], [3.8, -13.6]];
/// Angular beacon pylon centers (x, z) at the causeway corners; all on the deck.
pub const TBS_BEACON_PYLON_SPOTS: [[f32; 2]; 4] =
    [[-5.4, 11.8], [5.4, 11.8], [-6.0, -11.0], [6.0, -11.0]];
/// Half-width (m) of the central axial war-causeway deck strip.
pub const TBS_CAUSEWAY_HALF_WIDTH: f32 = 4.6;

/// Distance from (x, z) to the segment a-b on the ground plane.
fn deck_seg_dist(x: f32, z: f32, a: [f32; 2], b: [f32; 2]) -> f32 {
    let p = Vec2::new(x, z);
    let a = Vec2::new(a[0], a[1]);
    let b = Vec2::new(b[0], b[1]);
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

/// Distance (m) from (x, z) to the nearest edge of the TBS deck outline.
pub fn tbs_deck_edge_distance(x: f32, z: f32) -> f32 {
    let n = TBS_DECK_OUTLINE.len();
    (0..n)
        .map(|i| deck_seg_dist(x, z, TBS_DECK_OUTLINE[i], TBS_DECK_OUTLINE[(i + 1) % n]))
        .fold(f32::INFINITY, f32::min)
}

/// True when (x, z) lies on the angular TBS dreadnought deck (outline inclusive).
pub fn tbs_deck_contains(x: f32, z: f32) -> bool {
    let mut inside = false;
    let n = TBS_DECK_OUTLINE.len();
    for i in 0..n {
        let [x1, z1] = TBS_DECK_OUTLINE[i];
        let [x2, z2] = TBS_DECK_OUTLINE[(i + 1) % n];
        if (z1 > z) != (z2 > z) {
            let xi = x1 + (z - z1) * (x2 - x1) / (z2 - z1);
            if x < xi {
                inside = !inside;
            }
        }
    }
    inside || tbs_deck_edge_distance(x, z) < 1e-3
}

/// True when (x, z) is on the TBS deck and at least `margin` m inside its edge.
pub fn tbs_deck_walkable(x: f32, z: f32, margin: f32) -> bool {
    tbs_deck_contains(x, z) && tbs_deck_edge_distance(x, z) >= margin
}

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
    ([-3.8, -13.6], 1.3),
    ([3.8, -13.6], 1.3),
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

/// Signed area (x-z plane) of a polygon; positive for counter-clockwise order.
fn poly_signed_area(poly: &[[f32; 2]]) -> f32 {
    let n = poly.len();
    (0..n)
        .map(|i| {
            let [x0, z0] = poly[i];
            let [x1, z1] = poly[(i + 1) % n];
            x0 * z1 - x1 * z0
        })
        .sum::<f32>()
        * 0.5
}

fn cross2(a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> f32 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

fn in_triangle(p: [f32; 2], a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> bool {
    let (d1, d2, d3) = (cross2(a, b, p), cross2(b, c, p), cross2(c, a, p));
    let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(neg && pos)
}

/// Ear-clipping triangulation of a simple polygon, returned counter-clockwise.
fn triangulate(poly: &[[f32; 2]]) -> Vec<[[f32; 2]; 3]> {
    let mut idx: Vec<usize> = (0..poly.len()).collect();
    if poly_signed_area(poly) < 0.0 {
        idx.reverse();
    }
    let mut out = Vec::new();
    let mut guard = 0;
    while idx.len() > 3 && guard < 10_000 {
        guard += 1;
        let n = idx.len();
        let mut clipped = false;
        for i in 0..n {
            let (ia, ib, ic) = (idx[(i + n - 1) % n], idx[i], idx[(i + 1) % n]);
            let (a, b, c) = (poly[ia], poly[ib], poly[ic]);
            if cross2(a, b, c) <= 1e-6 {
                continue;
            }
            let blocked = idx.iter().any(|&k| {
                k != ia && k != ib && k != ic && in_triangle(poly[k], a, b, c)
            });
            if blocked {
                continue;
            }
            out.push([a, b, c]);
            idx.remove(i);
            clipped = true;
            break;
        }
        if !clipped {
            break;
        }
    }
    if idx.len() == 3 {
        out.push([poly[idx[0]], poly[idx[1]], poly[idx[2]]]);
    }
    out
}

/// Push a counter-clockwise (from above) triangle with an upward normal.
fn push_top_tri(v: &mut Vec<[f32; 3]>, t: [[f32; 2]; 3], y: f32) {
    v.extend_from_slice(&[[t[0][0], y, t[0][1]], [t[2][0], y, t[2][1]], [t[1][0], y, t[1][1]]]);
}

/// Push a counter-clockwise (from above) triangle with a downward normal.
fn push_bottom_tri(v: &mut Vec<[f32; 3]>, t: [[f32; 2]; 3], y: f32) {
    v.extend_from_slice(&[[t[0][0], y, t[0][1]], [t[1][0], y, t[1][1]], [t[2][0], y, t[2][1]]]);
}

/// Faceted polygonal deck plate: outline extruded from y_bot to y_top, with top,
/// bottom and outward side walls. Used for the angular TBS dreadnought deck.
fn polygon_plate_mesh(poly: &[[f32; 2]], y_bot: f32, y_top: f32) -> Mesh {
    let tris = triangulate(poly);
    let mut v = Vec::with_capacity(tris.len() * 6 + poly.len() * 6);
    for t in &tris {
        push_top_tri(&mut v, *t, y_top);
        push_bottom_tri(&mut v, *t, y_bot);
    }
    let ccw = poly_signed_area(poly) > 0.0;
    let n = poly.len();
    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        let (p, q) = if ccw { (b, a) } else { (a, b) };
        push_quad(
            &mut v,
            [p[0], y_bot, p[1]],
            [q[0], y_bot, q[1]],
            [q[0], y_top, q[1]],
            [p[0], y_top, p[1]],
        );
    }
    finish_soup(v)
}

/// Scale a polygon about (cx, cz).
fn scale_poly(poly: &[[f32; 2]], cx: f32, cz: f32, k: f32) -> Vec<[f32; 2]> {
    poly.iter()
        .map(|&[x, z]| [cx + (x - cx) * k, cz + (z - cz) * k])
        .collect()
}

/// Flat band between an outer polygon and the same polygon scaled by `k` about
/// (cx, cz), lying at height y. Used for etched gold edge circuitry.
fn polygon_band_mesh(poly: &[[f32; 2]], cx: f32, cz: f32, k: f32, y: f32) -> Mesh {
    let inner = scale_poly(poly, cx, cz, k);
    let n = poly.len();
    let mut v = Vec::with_capacity(n * 12);
    for i in 0..n {
        let j = (i + 1) % n;
        let (o0, o1, i0, i1) = (poly[i], poly[j], inner[i], inner[j]);
        // Upward-facing quad.
        v.extend_from_slice(&[
            [o0[0], y, o0[1]],
            [o1[0], y, o1[1]],
            [i1[0], y, i1[1]],
            [o0[0], y, o0[1]],
            [i1[0], y, i1[1]],
            [i0[0], y, i0[1]],
        ]);
    }
    finish_soup(v)
}

/// Flat ground chevron pointing toward -Z (north), centred at origin.
fn chevron_mesh(width: f32, depth: f32, thick: f32) -> Mesh {
    let hw = width * 0.5;
    let outline = [
        [0.0, -depth],
        [hw, 0.0],
        [hw - thick, 0.0],
        [0.0, -depth + thick * 1.4],
        [-hw + thick, 0.0],
        [-hw, 0.0],
    ];
    polygon_plate_mesh(&outline, 0.0, 0.03)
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

    // 1. HUB-ARCH-TBS-1: angular Draek dreadnought command deck (no circular plate).
    // Lower armoured hull skirt, slightly wider than the deck, gives the warship depth.
    let outline = &TBS_DECK_OUTLINE;
    let skirt_poly = scale_poly(outline, 0.0, -4.0, 1.045);
    let skirt = meshes.add(polygon_plate_mesh(&skirt_poly, -2.6, -0.34));
    spawn_part(commands, skirt, pal.chitin.clone(), Transform::IDENTITY, "TbsHullSkirt");
    let keel_poly = scale_poly(outline, 0.0, -4.0, 0.86);
    let keel = meshes.add(polygon_plate_mesh(&keel_poly, -4.4, -2.55));
    spawn_part(commands, keel, pal.obsidian.clone(), Transform::IDENTITY, "TbsHullKeel");
    let deck = meshes.add(polygon_plate_mesh(outline, -0.34, 0.0));
    spawn_part(commands, deck, pal.obsidian.clone(), Transform::IDENTITY, "TbsMainDeck");

    // Etched golden circuitry band and crimson plasma seam tracing the angular deck edge.
    let edge_gold = meshes.add(polygon_band_mesh(outline, 0.0, -4.0, 0.975, 0.012));
    let edge_seam = meshes.add(polygon_band_mesh(&scale_poly(outline, 0.0, -4.0, 0.955), 0.0, -4.0, 0.985, 0.018));
    spawn_part(commands, edge_gold, pal.corrupt_gold.clone(), Transform::IDENTITY, "TbsEdgeGoldCircuit");
    spawn_part(commands, edge_seam, pal.crimson_glow.clone(), Transform::IDENTITY, "TbsEdgePlasmaSeam");

    // Low beveled gunmetal blast-shield parapet segments along every deck edge.
    let n_edge = outline.len();
    for i in 0..n_edge {
        let [ax, az] = outline[i];
        let [bx, bz] = outline[(i + 1) % n_edge];
        let (dx, dz) = (bx - ax, bz - az);
        let len = (dx * dx + dz * dz).sqrt();
        if len < 1.6 {
            continue;
        }
        let yaw = (-dz).atan2(dx);
        let (mx, mz) = ((ax + bx) * 0.5, (az + bz) * 0.5);
        // Inward normal (toward deck centre line) to seat the parapet on the deck.
        let (mut nx, mut nz) = (-dz / len, dx / len);
        if !tbs_deck_contains(mx + nx * 0.5, mz + nz * 0.5) {
            nx = -nx;
            nz = -nz;
        }
        let seg = meshes.add(slab_mesh(len - 0.9, 0.58, 0.62));
        spawn_part(
            commands,
            seg,
            pal.iron.clone(),
            Transform::from_xyz(mx + nx * 0.42, 0.29, mz + nz * 0.42).with_rotation(Quat::from_rotation_y(yaw)),
            "TbsEdgeBlastShield",
        );
        let cap = meshes.add(slab_mesh(len - 0.9, 0.08, 0.70));
        spawn_part(
            commands,
            cap,
            pal.chitin.clone(),
            Transform::from_xyz(mx + nx * 0.42, 0.60, mz + nz * 0.42).with_rotation(Quat::from_rotation_y(yaw)),
            "TbsEdgeBlastShieldCap",
        );
    }

    // Recessed dark engine / hull trench plates in the aft notches between each wing
    // and the stern, one step below the deck, so the wings read as bridged bastions.
    let trench_e = [[9.9, 4.9], [13.0, 7.9], [17.6, 8.6], [15.4, 11.4], [10.4, 10.6], [8.2, 8.2]];
    let trench_w = [[-9.7, 5.1], [-12.6, 8.3], [-16.7, 9.2], [-15.0, 11.8], [-10.2, 10.8], [-8.2, 8.4]];
    for (trench, name) in [(trench_e, "TbsEastHullTrench"), (trench_w, "TbsWestHullTrench")] {
        let plate = meshes.add(polygon_plate_mesh(&trench, -1.5, -1.1));
        spawn_part(commands, plate, pal.obsidian.clone(), Transform::IDENTITY, name);
    }
    let trench_vent = meshes.add(slab_mesh(0.5, 0.06, 2.6));
    for (vx, vz, vyaw) in [(13.2, 9.4, 0.35), (-13.4, 9.8, -0.35)] {
        spawn_part(
            commands,
            trench_vent.clone(),
            pal.crimson_glow.clone(),
            Transform::from_xyz(vx, -1.08, vz).with_rotation(Quat::from_rotation_y(vyaw)),
            "TbsHullTrenchVent",
        );
    }

    // Outer defensive spines (BROOD_SPIRE.md 5.5) planted along the wing and prow edges,
    // leaning outward, replacing the old circular ring of spines.
    let outer_spine = meshes.add(jagged_spine_mesh(1.25, 1.45, 8.4, 2.4));
    let spine_tip = meshes.add(diamond_crystal_mesh(0.28, 0.65));
    let spine_spots: [([f32; 2], f32); 12] = [
        ([2.4, -24.4], 0.55),
        ([-2.4, -24.4], -0.55),
        ([15.2, -15.6], 0.35),
        ([-14.8, -14.4], -0.35),
        ([24.6, -10.4], 1.15),
        ([-23.0, -9.0], -1.15),
        ([26.4, -3.6], 1.57),
        ([-24.6, -2.2], -1.57),
        ([23.6, 3.4], 2.1),
        ([-22.6, 4.4], -2.1),
        ([18.4, 8.6], 2.8),
        ([-17.6, 9.4], -2.8),
    ];
    for ([sx, sz], yaw) in spine_spots {
        spawn_part(
            commands,
            outer_spine.clone(),
            pal.chitin.clone(),
            Transform::from_xyz(sx, -0.3, sz).with_rotation(Quat::from_rotation_y(yaw)),
            "TbsOuterDefensiveSpine",
        );
        let (tx, tz) = (sx + 2.35 * yaw.sin(), sz + 2.35 * yaw.cos());
        spawn_part(
            commands,
            spine_tip.clone(),
            pal.crimson_glow.clone(),
            Transform::from_xyz(tx, 8.25, tz),
            "TbsOuterSpineEmitter",
        );
    }

    // Central axial war-causeway: faceted gunmetal spine from the south arrival dock
    // through the War-Core to the northern prow command deck, with beveled edges.
    let causeway = [
        [0.0, -21.6],
        [3.4, -18.6],
        [TBS_CAUSEWAY_HALF_WIDTH, -14.0],
        [TBS_CAUSEWAY_HALF_WIDTH, 10.6],
        [3.2, 13.6],
        [0.0, 15.4],
        [-3.2, 13.6],
        [-TBS_CAUSEWAY_HALF_WIDTH, 10.6],
        [-TBS_CAUSEWAY_HALF_WIDTH, -14.0],
        [-3.4, -18.6],
    ];
    let causeway_mesh = meshes.add(polygon_plate_mesh(&causeway, 0.0, 0.035));
    spawn_part(commands, causeway_mesh, pal.iron.clone(), Transform::IDENTITY, "TbsAxialWarCauseway");
    // Recessed crimson-amber energy conduits flanking the causeway, with gold trim.
    let conduit = meshes.add(slab_mesh(0.22, 0.03, 28.0));
    let conduit_gold = meshes.add(slab_mesh(0.10, 0.035, 28.0));
    for sx in [-1.0_f32, 1.0] {
        spawn_part(commands, conduit.clone(), pal.crimson_glow.clone(), Transform::from_xyz(sx * (TBS_CAUSEWAY_HALF_WIDTH - 0.45), 0.035, -1.6), "TbsCausewayConduit");
        spawn_part(commands, conduit_gold.clone(), pal.corrupt_gold.clone(), Transform::from_xyz(sx * (TBS_CAUSEWAY_HALF_WIDTH - 0.95), 0.036, -1.6), "TbsCausewayGoldTrim");
    }
    // Centre keel line of etched gold running the length of the causeway (broken around the core).
    let keel_line = meshes.add(slab_mesh(0.16, 0.02, 5.2));
    for kz in [12.4, -15.6, -20.0] {
        spawn_part(commands, keel_line.clone(), pal.corrupt_gold.clone(), Transform::from_xyz(0.0, 0.04, kz), "TbsCausewayKeelLine");
    }

    // Swept flank bastion wing deck plates (gunmetal facets) on east and west wings.
    let wing_e = [[10.4, -12.6], [18.4, -12.2], [23.2, -8.0], [24.2, -3.6], [22.4, 1.2], [17.2, 4.6], [11.2, 2.6]];
    let wing_w = [[-10.0, -12.0], [-17.0, -10.8], [-21.2, -7.0], [-22.4, -2.4], [-21.0, 2.4], [-16.6, 5.2], [-11.0, 3.4]];
    for wing in [wing_e.as_slice(), wing_w.as_slice()] {
        let plate = meshes.add(polygon_plate_mesh(wing, 0.0, 0.03));
        spawn_part(commands, plate, pal.chitin.clone(), Transform::IDENTITY, "TbsBastionWingPlate");
    }
    // Armoured deck bridge strips linking each wing plate to the causeway.
    let bridge = meshes.add(slab_mesh(5.6, 0.04, 2.2));
    for (bx, byaw) in [(7.6, 0.0), (-7.6, 0.0)] {
        spawn_part(commands, bridge.clone(), pal.iron.clone(), Transform::from_xyz(bx, 0.0, -3.0).with_rotation(Quat::from_rotation_y(byaw)), "TbsWingDeckBridge");
    }

    // Cantilevered obsidian chevron ribs leaning inward over the causeway edges.
    let rib = meshes.add(rib_buttress_mesh(0.5, 0.8, 5.4, 1.7));
    for (rx, rz, side) in [
        (-6.3, 4.6, -1.0_f32),
        (6.3, 4.6, 1.0),
        (-6.3, -4.8, -1.0),
        (6.3, -4.8, 1.0),
        (-6.3, -13.2, -1.0),
        (6.3, -13.2, 1.0),
    ] {
        // rib leans toward +Z locally; rotate so it leans inward toward the causeway axis.
        let yaw = if side < 0.0 { std::f32::consts::FRAC_PI_2 } else { -std::f32::consts::FRAC_PI_2 };
        spawn_part(
            commands,
            rib.clone(),
            pal.chitin.clone(),
            Transform::from_xyz(rx, 0.0, rz).with_rotation(Quat::from_rotation_y(yaw)),
            "TbsCausewayChevronRib",
        );
    }
    // Angular beacon pylons at the causeway corners.
    let beacon = meshes.add(jagged_spine_mesh(0.5, 0.56, 3.6, 0.1));
    let beacon_gem = meshes.add(diamond_crystal_mesh(0.2, 0.42));
    for [bx, bz] in TBS_BEACON_PYLON_SPOTS {
        spawn_part(commands, beacon.clone(), pal.iron.clone(), Transform::from_xyz(bx, 0.0, bz), "TbsBeaconPylon");
        spawn_part(commands, beacon_gem.clone(), pal.crimson_glow.clone(), Transform::from_xyz(bx, 3.85, bz), "TbsBeaconPylonCrystal");
    }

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

    // 3. South Angular Chevron Arrival Dock (E returns to Sanctuary).
    // Sharp diamond Draek drop-dock deck with beveled gold-bronze docking rails.
    let [px, pz] = RETURN_PAD_SPOT;
    let dock = [[0.0, -3.3], [3.0, 0.0], [0.0, 3.3], [-3.0, 0.0]];
    let dock_mesh = meshes.add(polygon_plate_mesh(&dock, 0.0, 0.14));
    let pad_ent = spawn_part(commands, dock_mesh, pal.iron.clone(), Transform::from_xyz(px, 0.035, pz), "TbsChevronDropDock");
    commands.entity(pad_ent).insert(BroodSpireReturnPad);
    let dock_rail = meshes.add(polygon_band_mesh(&dock, 0.0, 0.0, 0.84, 0.0));
    spawn_part(commands, dock_rail, pal.gold_trim.clone(), Transform::from_xyz(px, 0.185, pz), "TbsDropDockGoldRails");
    let dock_inner = [[0.0, -2.2], [2.0, 0.0], [0.0, 2.2], [-2.0, 0.0]];
    let dock_inner_mesh = meshes.add(polygon_plate_mesh(&dock_inner, 0.0, 0.02));
    spawn_part(commands, dock_inner_mesh, pal.obsidian.clone(), Transform::from_xyz(px, 0.175, pz), "TbsDropDockInnerPlate");
    // Crimson guide chevrons on the dock and up the causeway, pointing north (-Z)
    // toward the Dominion Commander and the Command Spire.
    let guide = meshes.add(chevron_mesh(2.2, 1.0, 0.34));
    for (gz, gy) in [(pz + 1.2, 0.2), (pz - 4.4, 0.04), (pz - 6.2, 0.04)] {
        spawn_part(commands, guide.clone(), pal.crimson_glow.clone(), Transform::from_xyz(px, gy, gz), "TbsGuideChevron");
    }

    // Twin boarding pylons flanking the Return Teleport Pad (outside use radius).
    let pad_pylon = meshes.add(jagged_spine_mesh(0.42, 0.48, 3.0, 0.15));
    let pad_gem = meshes.add(diamond_crystal_mesh(0.18, 0.36));
    for sx in [-3.4, 3.4] {
        spawn_part(commands, pad_pylon.clone(), pal.chitin.clone(), Transform::from_xyz(px + sx, 0.0, pz), "TbsPadPylon");
        spawn_part(commands, pad_gem.clone(), pal.crownstone_glow.clone(), Transform::from_xyz(px + sx, 3.25, pz + 0.12), "TbsPadPylonCrystal");
    }

    // 4. Dominion Command Dais (north of core): stepped angular command plate.
    let [lx, lz] = COMMAND_DAIS_SPOT;
    let dais_poly = [[0.0, -2.5], [2.3, -0.8], [1.7, 1.9], [-1.7, 1.9], [-2.3, -0.8]];
    let dais = meshes.add(polygon_plate_mesh(&dais_poly, 0.0, 0.24));
    let dais_trim = meshes.add(polygon_band_mesh(&dais_poly, 0.0, 0.0, 0.86, 0.0));
    let dais_ent = spawn_part(commands, dais, pal.obsidian.clone(), Transform::from_xyz(lx, 0.035, lz), "DominionCommandDais");
    commands.entity(dais_ent).insert(DominionCommandDais);
    spawn_part(commands, dais_trim, pal.gold_trim.clone(), Transform::from_xyz(lx, 0.285, lz), "DominionDaisGoldTrim");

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
    }
    // r2: obelisks sit on the angular prow deck (shared with TBS_SOLIDS).
    for [ox, oz] in APEX_RELAY_OBELISK_SPOTS {
        spawn_part(commands, obelisk.clone(), pal.obsidian.clone(), Transform::from_xyz(ox, 0.0, oz), "ApexRelayObelisk");
        spawn_part(commands, obelisk_gem.clone(), pal.crimson_glow.clone(), Transform::from_xyz(ox, 8.55, oz), "ApexRelayCrystal");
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
                tbs_deck_contains(c.x, c.y) && tbs_deck_edge_distance(c.x, c.y) >= r,
                "{c:?} r={r} solid footprint past the angular deck edge"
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


#[cfg(test)]
mod tbs_arch_tests {
    use super::*;

    #[test]
    fn tbs_arch_deck_footprint_is_angular_not_circular() {
        // Outline vertices are not at one radius from any centre.
        let radii: Vec<f32> = TBS_DECK_OUTLINE
            .iter()
            .map(|&[x, z]| (x * x + (z + 4.0) * (z + 4.0)).sqrt())
            .collect();
        let min = radii.iter().copied().fold(f32::INFINITY, f32::min);
        let max = radii.iter().copied().fold(0.0, f32::max);
        assert!(max - min > 8.0, "outline radii vary {min}..{max}");
        // Chevron prow reaches far north; swept wings reach far east and west.
        assert!(tbs_deck_contains(0.0, -26.0), "prow tip");
        assert!(tbs_deck_contains(24.0, -4.0), "east wing tip");
        assert!(tbs_deck_contains(-22.0, -3.0), "west wing tip");
        // The old circular rim corners are void now, and the aft hull trenches are cut out.
        for (x, z) in [(17.0, 17.0), (-17.0, 17.0), (17.0, -19.0), (-17.0, -19.0), (0.0, 19.5)] {
            assert!(!tbs_deck_contains(x, z), "({x}, {z}) should be off the angular deck");
        }
        assert!(!tbs_deck_contains(13.5, 9.6), "east aft hull trench");
        assert!(!tbs_deck_contains(-13.5, 9.8), "west aft hull trench");
        // Axial shape: longer north-south than the stern is wide.
        assert!(TBS_CAUSEWAY_HALF_WIDTH < 6.0);
    }

    #[test]
    fn tbs_arch_spawn_liaison_and_relay_nodes_are_walkable() {
        assert!(tbs_deck_walkable(TBS_SPAWN_POS.x, TBS_SPAWN_POS.z, 1.0));
        assert!(tbs_deck_walkable(RETURN_PAD_SPOT[0], RETURN_PAD_SPOT[1], 1.0));
        assert!(tbs_deck_walkable(COMMAND_DAIS_SPOT[0], COMMAND_DAIS_SPOT[1], 1.0));
        for (i, [x, z]) in crate::quest_tbs::NODE_SPOTS.iter().enumerate() {
            assert!(tbs_deck_walkable(*x, *z, 1.0), "relay node {i} off deck");
            assert!(point_clear_of_solids(*x, *z, 0.7), "relay node {i} in a solid");
        }
        for [x, z] in BIO_FORGE_SPOTS {
            assert!(tbs_deck_contains(x, z));
        }
        assert!(tbs_deck_contains(RELAY_ARRAY_SPOT[0], RELAY_ARRAY_SPOT[1]));
        assert!(tbs_deck_contains(APEX_SPIRE_SPOT[0], APEX_SPIRE_SPOT[1]));
        // Straight walk from spawn north to the Dominion Commander stays on deck.
        for step in 0..=40 {
            let z = 8.2 - step as f32 * 0.445;
            assert!(tbs_deck_walkable(0.0, z, 0.5), "causeway off deck at z={z}");
        }
    }

    #[test]
    fn tbs_arch_minimap_renders_angular_warship_silhouette() {
        use crate::map_minimap::charted_floor_color;
        let void = charted_floor_color(PlaceId::BroodSpire, 17.0, 17.0);
        assert_eq!(void, charted_floor_color(PlaceId::BroodSpire, 60.0, 60.0));
        assert_eq!(charted_floor_color(PlaceId::BroodSpire, -17.0, -19.0), void);
        for (x, z) in [(0.0, -26.0), (24.0, -4.0), (-22.0, -3.0), (0.0, 16.5)] {
            assert_ne!(charted_floor_color(PlaceId::BroodSpire, x, z), void, "({x}, {z}) on deck");
        }
        // Not rotationally symmetric: a circle maps (x, z) to (z, x); the warship does not.
        let mut differ = 0;
        for i in -30..=30 {
            for j in -30..=30 {
                let (x, z) = (i as f32, j as f32);
                if charted_floor_color(PlaceId::BroodSpire, x, z) != charted_floor_color(PlaceId::BroodSpire, z, x) {
                    differ += 1;
                }
            }
        }
        assert!(differ > 40, "minimap footprint should not be circular, differ={differ}");
    }

    #[test]
    fn tbs_arch_palette_has_no_brown_beige_and_source_is_ascii() {
        for c in [
            TBS_OBSIDIAN,
            TBS_CHITIN,
            TBS_IRON,
            TBS_CORRUPT_GOLD,
            TBS_GOLD_TRIM,
            TBS_PSIONIC_CRIMSON,
            TBS_CROWNSTONE_PURPLE,
            TBS_BANNER_DARK,
        ] {
            assert!(!crate::climate_plane::is_brown_beige_family(Color::srgb(c[0], c[1], c[2])), "{c:?}");
        }
        let src = include_str!("brood_spire_hub.rs");
        assert!(src.is_ascii());
        let allow = concat!("#[", "allow(");
        assert!(!src.contains(allow));
        let tris = triangulate(&TBS_DECK_OUTLINE);
        assert_eq!(tris.len(), TBS_DECK_OUTLINE.len() - 2, "deck triangulates fully");
    }
}

#[cfg(test)]
mod tbs_arch_r2_tests {
    use super::*;

    #[test]
    fn tbs_arch_r2_every_solid_footprint_inside_angular_deck() {
        for (c, r) in brood_spire_solids() {
            assert!(tbs_deck_contains(c.x, c.y), "{c:?} center off deck");
            assert!(
                tbs_deck_edge_distance(c.x, c.y) >= r,
                "{c:?} r={r} footprint overhangs the angular deck"
            );
        }
        for spot in APEX_RELAY_OBELISK_SPOTS {
            assert!(TBS_SOLIDS.iter().any(|&(c, r)| c == spot && r >= 1.3));
            // Visual base is 1.4 m wide; its corners stay on the deck too.
            assert!(tbs_deck_edge_distance(spot[0], spot[1]) >= 1.4 * 0.5 * 2.0_f32.sqrt());
        }
    }

    #[test]
    fn tbs_arch_r2_every_beacon_pylon_sits_on_deck() {
        for [bx, bz] in TBS_BEACON_PYLON_SPOTS {
            assert!(tbs_deck_contains(bx, bz), "beacon ({bx}, {bz}) off deck");
            assert!(tbs_deck_walkable(bx, bz, 0.5), "beacon ({bx}, {bz}) too close to deck edge");
            assert!(point_clear_of_solids(bx, bz, 0.6), "beacon ({bx}, {bz}) in a solid");
        }
        assert!(point_clear_of_solids(COMMAND_DAIS_SPOT[0], COMMAND_DAIS_SPOT[1], 0.65));
        for [x, z] in crate::quest_tbs::NODE_SPOTS {
            assert!(point_clear_of_solids(x, z, 0.7));
        }
        let solids: Vec<_> = brood_spire_solids().collect();
        for (i, (a, ra)) in solids.iter().enumerate() {
            for (b, rb) in solids.iter().skip(i + 1) {
                let gap = a.distance(*b) - ra - rb;
                assert!(gap > -0.05, "solids {a:?} and {b:?} overlap by {}", -gap);
            }
        }
    }
}
