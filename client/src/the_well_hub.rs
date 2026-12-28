//! HUB-AMBROSIAN-1: The Well, dedicated Ambrosian Prism Choir capital hub.
//!
//! Hand-made, walkable Peace capital hub for PlaceId::TheWell, anchored directly
//! to Sherif's four verified accepted Ambrosian concept-art plates in Google Drive
//! (docs/design/STARTING_AREAS_GDD.md section 10.1):
//! - Ambrosian-Settlement-v2.png  (1IV7xzZd71xx-gC-b-q4SzgbDbK4lrC2a)
//! - Ambrosian-Buildings-v2.png   (1qqyWjwy9EDwh6trrCmv2wXIUTYjrWIKu)
//! - Ambrosian-Market-Square.png  (1rMy4EESGQkKXJX18u5B-rAFWeyemNOfo)
//! - Ambrosian-Energy-District.png (1xn5RfoSPerUjqITtKP8zME2aFuk7-pOA)
//!
//! Hard guardrails:
//! - Canon name is "The Well" (never "Harmonic Well").
//! - Zero grass, foliage, logs, or stumps on stone, plinths, or plazas
//!   (WORLD_BIOMES_INSTANCES_AND_WARS.md section 6).
//! - Zero wild resource nodes on civic plazas.
//! - Zero bare Bevy primitive constructors in production code (all sculpted
//!   flat-shaded triangle-soup meshes).
//! - Zone-scoped visit state resets cleanly on exit with zero cross-zone leaks.
//!
//! HUB-ARCH-THE-WELL-1: the square plaza plate becomes a faceted six-pointed
//! Ambrosian crystal star-prism sanctum deck (WELL_DECK_OUTLINE), with a
//! stepped crystal skirt, prism-terrace parapets, six resonant prism walkways
//! on the crystal axes, vertex crystal spires and gallery tuning pylons.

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

/// Canon display name for the Ambrosian capital hub (never "Harmonic Well").
pub const THE_WELL_TITLE: &str = "The Well";
/// Vetoable return-pad prompt line (plain, no mystical woo-woo copy).
pub const RETURN_PAD_PROMPT: &str = "E return to Sanctuary";
/// Vetoable arrival status line.
pub const ARRIVAL_LINE: &str = "The Well - Prism Choir capital";

/// Player arrival seat on the south Teleport Pad, facing north (-Z) toward The Well.
pub const WELL_SPAWN_POS: Vec3 = Vec3::new(0.0, 0.9, 8.2);
/// Return Teleport Pad center (x, z).
pub const RETURN_PAD_SPOT: [f32; 2] = [0.0, 8.2];
/// Use reach on the Return Teleport Pad (m, inclusive on ground plane).
pub const RETURN_PAD_USE_RADIUS: f32 = 3.2;
/// Central civic landmark (The Well basin & spire) center (x, z).
pub const WELL_CENTER: [f32; 2] = [0.0, 0.0];
/// Prism Choir Liaison office plinth center (x, z) - ready for QUEST-AMBROSIAN-1.
pub const LIAISON_PLINTH_SPOT: [f32; 2] = [0.0, -9.6];
/// Grand Prism Choir Hall center (x, z).
pub const CHOIR_HALL_SPOT: [f32; 2] = [0.0, -17.5];
/// West Market Square pavilion centers (x, z).
pub const MARKET_STALL_SPOTS: [[f32; 2]; 2] = [[-13.0, 3.6], [-13.0, -4.6]];
/// East Energy District Hall center (x, z).
pub const ENERGY_HALL_SPOT: [f32; 2] = [13.8, -1.0];

// --- Verified Ambrosian Art-Anchor Palette (sRGB) ---
/// Sunlit pearl-white prism plaza slabs (cool prism white, never brown/beige).
pub const WELL_STONE_LIGHT: [f32; 3] = [0.84, 0.86, 0.90];
/// Mid pearl-silver risers, stairs, and curbs.
pub const WELL_STONE_MID: [f32; 3] = [0.66, 0.70, 0.76];
/// Cool silver-slate retaining walls and recessed canal stone.
pub const WELL_STONE_DARK: [f32; 3] = [0.36, 0.40, 0.45];
/// Brushed silver-pewter structural ribs and arches (Ambrosian-Buildings-v2).
pub const WELL_PEWTER_RIB: [f32; 3] = [0.73, 0.76, 0.80];
/// Deep verdigris-teal panelled domes, awnings, and banners.
pub const WELL_TEAL_DOME: [f32; 3] = [0.11, 0.35, 0.41];
/// Warm brushed brass/gold architectural trim and plaza compass inlay.
pub const WELL_GOLD_TRIM: [f32; 3] = [0.84, 0.68, 0.31];
/// Prism Choir cyan-aqua crystal finials, teleport ring, and Energy Core lens.
pub const WELL_CYAN_PRISM: [f32; 3] = [0.22, 0.88, 1.00];
/// Clear turquoise terrace water channels and Well basin.
pub const WELL_WATER_CANAL: [f32; 3] = [0.13, 0.56, 0.72];
/// Warm lantern glow under Market Square awnings.
pub const WELL_LANTERN_GOLD: [f32; 3] = [0.98, 0.78, 0.36];
/// Pearl blush-pink iridescent crystal facets (STARTING_AREAS_GDD section 4 look).
pub const WELL_PEARL_BLUSH: [f32; 3] = [0.93, 0.80, 0.88];
/// Prism violet resonant crystal glow on tuning pylons and walkway seams.
pub const WELL_PRISM_VIOLET: [f32; 3] = [0.62, 0.46, 0.94];
/// Deep prism-navy crystal foundation under the sanctum deck.
pub const WELL_PRISM_NAVY: [f32; 3] = [0.16, 0.20, 0.36];

/// Every palette colour used by The Well (checked against the brown/beige law).
pub const WELL_PALETTE: [[f32; 3]; 12] = [
    WELL_STONE_LIGHT,
    WELL_STONE_MID,
    WELL_STONE_DARK,
    WELL_PEWTER_RIB,
    WELL_TEAL_DOME,
    WELL_GOLD_TRIM,
    WELL_CYAN_PRISM,
    WELL_WATER_CANAL,
    WELL_LANTERN_GOLD,
    WELL_PEARL_BLUSH,
    WELL_PRISM_VIOLET,
    WELL_PRISM_NAVY,
];

/// HUB-ARCH-THE-WELL-1: faceted six-pointed Ambrosian crystal star-prism sanctum
/// deck outline (x, z), in order. Six flat-tipped crystal points (north choir
/// point, north-east, south-east, south arrival point, south-west, north-west)
/// alternate with six flat gallery alcove notches. Not a circle or a square.
pub const WELL_DECK_OUTLINE: [[f32; 2]; 28] = [
    [-2.2, -30.0],
    [2.2, -30.0],
    [5.4, -23.6],
    [8.4, -20.4],
    [24.0, -19.4],
    [28.6, -16.2],
    [24.6, -10.6],
    [19.4, -6.6],
    [19.4, 4.2],
    [23.8, 8.4],
    [27.6, 13.8],
    [23.0, 16.8],
    [8.6, 17.4],
    [5.2, 19.2],
    [2.4, 23.0],
    [-2.4, 23.0],
    [-5.2, 19.2],
    [-8.6, 17.4],
    [-23.0, 16.8],
    [-27.6, 13.8],
    [-23.8, 8.4],
    [-19.4, 4.2],
    [-19.4, -6.6],
    [-24.6, -10.6],
    [-28.6, -16.2],
    [-24.0, -19.4],
    [-8.4, -20.4],
    [-5.4, -23.6],
];
/// Centre (x, z) the lower crystal skirt and keel are scaled about.
pub const WELL_DECK_SCALE_CENTER: [f32; 2] = [0.0, -3.5];
/// Faceted north gallery terrace carrying the Grand Prism Choir Hall.
pub const WELL_NORTH_TERRACE: [[f32; 2]; 8] = [
    [-10.6, -10.6],
    [10.6, -10.6],
    [12.0, -15.6],
    [8.2, -20.2],
    [3.6, -23.6],
    [-3.6, -23.6],
    [-8.2, -20.2],
    [-12.0, -15.6],
];
/// Faceted crystal spire centres (x, z), one inside each of the six points.
pub const WELL_VERTEX_SPIRE_SPOTS: [[f32; 2]; 6] = [
    [0.0, -26.6],
    [24.6, -16.4],
    [23.8, 13.6],
    [0.0, 19.6],
    [-23.8, 13.6],
    [-24.6, -16.4],
];
/// Resonant tuning pylon centres (x, z) in the gallery alcove notches.
pub const WELL_TUNING_PYLON_SPOTS: [[f32; 2]; 4] = [
    [-17.8, 0.4],
    [-17.8, -3.0],
    [-6.6, 16.6],
    [6.6, 16.6],
];
/// Outer ends (x, z) of the six resonant prism walkways on the crystal axes.
pub const WELL_WALKWAY_ENDS: [[f32; 2]; 6] = [
    [0.0, -25.0],
    [22.6, -15.4],
    [21.8, 12.6],
    [0.0, 18.4],
    [-21.8, 12.6],
    [-22.6, -15.4],
];
/// Inner radius (m) where the prism walkways leave the central basin ring.
pub const WELL_WALKWAY_INNER: f32 = 4.3;

/// Distance from (x, z) to the segment a-b on the ground plane.
fn deck_seg_dist(x: f32, z: f32, a: [f32; 2], b: [f32; 2]) -> f32 {
    let p = Vec2::new(x, z);
    let a = Vec2::new(a[0], a[1]);
    let b = Vec2::new(b[0], b[1]);
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

/// Distance (m) from (x, z) to the nearest edge of The Well deck outline.
pub fn well_deck_edge_distance(p: Vec2) -> f32 {
    let n = WELL_DECK_OUTLINE.len();
    (0..n)
        .map(|i| deck_seg_dist(p.x, p.y, WELL_DECK_OUTLINE[i], WELL_DECK_OUTLINE[(i + 1) % n]))
        .fold(f32::INFINITY, f32::min)
}

/// True when p lies on the faceted crystal star-prism deck (outline inclusive).
pub fn well_deck_contains(p: Vec2) -> bool {
    let mut inside = false;
    let n = WELL_DECK_OUTLINE.len();
    for i in 0..n {
        let [x1, z1] = WELL_DECK_OUTLINE[i];
        let [x2, z2] = WELL_DECK_OUTLINE[(i + 1) % n];
        if (z1 > p.y) != (z2 > p.y) {
            let xi = x1 + (p.y - z1) * (x2 - x1) / (z2 - z1);
            if p.x < xi {
                inside = !inside;
            }
        }
    }
    inside || well_deck_edge_distance(p) < 1e-3
}

/// True when p is on The Well deck and at least `margin` m inside its edge.
pub fn well_deck_walkable(p: Vec2, margin: f32) -> bool {
    well_deck_contains(p) && well_deck_edge_distance(p) >= margin
}

/// Walkable collision solids inside The Well: (center_xz, radius_m).
/// Keeps arrival pad (0, 14), Liaison plinth (0, -9.6), and central walkway clear.
pub const THE_WELL_SOLIDS: [([f32; 2], f32); 11] = [
    // Central Well basin
    (WELL_CENTER, 3.3),
    // Twin Teleport Pad arch pylons (flanking player spawn cleanly)
    ([-3.1, 8.2], 0.75),
    ([3.1, 8.2], 0.75),
    // North Grand Prism Choir Hall (center spire + twin flanking domes)
    (CHOIR_HALL_SPOT, 4.8),
    ([-6.8, -16.8], 3.8),
    ([6.8, -16.8], 3.8),
    // West Market Square pavilions
    (MARKET_STALL_SPOTS[0], 2.9),
    (MARKET_STALL_SPOTS[1], 2.9),
    // East Energy District Hall + flanking conduit drums
    (ENERGY_HALL_SPOT, 4.2),
    ([13.2, 5.2], 1.9),
    ([13.2, -7.2], 1.9),
];

/// Collision solids iterator for collide::prop_solids when inside PlaceId::TheWell.
pub fn the_well_solids() -> impl Iterator<Item = (Vec2, f32)> {
    THE_WELL_SOLIDS
        .iter()
        .map(|([x, z], r)| (Vec2::new(*x, *z), *r))
}

/// True when a ground-plane point is clear of every collision solid by at least margin.
pub fn point_clear_of_solids(x: f32, z: f32, margin: f32) -> bool {
    let p = Vec2::new(x, z);
    the_well_solids().all(|(c, r)| p.distance(c) >= r + margin)
}

/// True when the player is within Use reach of the Return Teleport Pad.
pub fn near_return_pad(x: f32, z: f32) -> bool {
    Vec2::new(x, z).distance(Vec2::from_array(RETURN_PAD_SPOT)) <= RETURN_PAD_USE_RADIUS
}

/// Marker on every entity belonging to The Well capital hub (despawned on exit).
#[derive(Component)]
pub struct TheWellEntity;

/// Marker on the central Well landmark focal entity.
#[derive(Component)]
pub struct TheWellLandmark;

/// Marker on the Return Teleport Pad entity.
#[derive(Component)]
pub struct TheWellReturnPad;

/// Marker on the Prism Choir Liaison office plinth (hook for QUEST-AMBROSIAN-1).
#[derive(Component)]
pub struct PrismChoirLiaisonPlinth;

/// Zone-scoped visit state for The Well. Resets cleanly on leaving PlaceId::TheWell.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct TheWellVisitState {
    pub active: bool,
    pub near_return_pad: bool,
    pub visits: u32,
    pub last_line: String,
}

pub struct TheWellHubPlugin;

impl Plugin for TheWellHubPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TheWellVisitState>().add_systems(
            Update,
            (
                sync_the_well_hub,
                update_return_pad_proximity.after(sync_the_well_hub),
                use_return_pad.after(update_return_pad_proximity),
                hide_sanctuary_wild_nodes_in_the_well.after(sync_the_well_hub),
                sync_well_ground_plane.after(sync_the_well_hub),
            ),
        );
    }
}

// --- Sculpted Flat-Shaded Mesh Builders (zero bare Bevy primitives) ---

fn finish_soup(verts: Vec<[f32; 3]>) -> Mesh {
    let mut positions = Vec::with_capacity(verts.len());
    let mut normals = Vec::with_capacity(verts.len());
    let mut uvs = Vec::with_capacity(verts.len());
    for tri in verts.chunks_exact(3) {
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
    }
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
            let blocked = idx
                .iter()
                .any(|&k| k != ia && k != ib && k != ic && in_triangle(poly[k], a, b, c));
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
/// bottom and outward side walls. Used for the crystal star-prism sanctum deck.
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

/// Flat band between an outer polygon and the same polygon scaled by k about
/// (cx, cz), lying at height y. Used for gold and cyan prism edge inlays.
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

/// Regular hexagonal outline of circumradius r centred at the origin, flat side
/// facing north (-Z) when pointy is false. Used for faceted prism inlays.
fn hex_poly(r: f32, pointy_x: bool) -> [[f32; 2]; 6] {
    let off = if pointy_x { 0.0 } else { TAU / 12.0 };
    let mut out = [[0.0_f32; 2]; 6];
    for (i, v) in out.iter_mut().enumerate() {
        let a = off + TAU * (i as f32) / 6.0;
        *v = [r * a.cos(), r * a.sin()];
    }
    out
}

/// Flat hexagonal band between circumradii r_in and r_out at height y.
fn hex_band_mesh(r_in: f32, r_out: f32, y: f32) -> Mesh {
    polygon_band_mesh(&hex_poly(r_out, false), 0.0, 0.0, r_in / r_out, y)
}

/// Flat ground strip from radius r0 to r1 along direction (dx, dz), half-width hw,
/// with a pointed crystal tip at the outer end. Used for prism walkways.
fn prism_walkway_mesh(dir: [f32; 2], r0: f32, r1: f32, hw: f32) -> Mesh {
    let (dx, dz) = (dir[0], dir[1]);
    let (px, pz) = (-dz, dx);
    let tip = r1 + hw * 1.6;
    let poly = [
        [dx * r0 + px * hw, dz * r0 + pz * hw],
        [dx * r1 + px * hw, dz * r1 + pz * hw],
        [dx * tip, dz * tip],
        [dx * r1 - px * hw, dz * r1 - pz * hw],
        [dx * r0 - px * hw, dz * r0 - pz * hw],
    ];
    polygon_plate_mesh(&poly, 0.0, 0.03)
}

/// Hemispherical Ambrosian dome with base radius r and height h (y in [0, h]).
fn dome_mesh(r: f32, h: f32, segs: usize, rings: usize) -> Mesh {
    let mut v = Vec::with_capacity(segs * rings * 6);
    for ring in 0..rings {
        let phi0 = std::f32::consts::FRAC_PI_2 * (ring as f32) / (rings as f32);
        let phi1 = std::f32::consts::FRAC_PI_2 * ((ring + 1) as f32) / (rings as f32);
        let r0 = r * phi0.cos();
        let y0 = h * phi0.sin();
        let r1 = r * phi1.cos();
        let y1 = h * phi1.sin();
        for i in 0..segs {
            let a0 = TAU * (i as f32) / (segs as f32);
            let a1 = TAU * ((i + 1) as f32) / (segs as f32);
            let p00 = [r0 * a0.cos(), y0, r0 * a0.sin()];
            let p10 = [r0 * a1.cos(), y0, r0 * a1.sin()];
            let p01 = [r1 * a0.cos(), y1, r1 * a0.sin()];
            let p11 = [r1 * a1.cos(), y1, r1 * a1.sin()];
            if ring + 1 == rings {
                v.extend_from_slice(&[p10, p00, [0.0, h, 0.0]]);
            } else {
                push_quad(&mut v, p10, p00, p01, p11);
            }
        }
    }
    finish_soup(v)
}

/// Faceted cyan prism diamond crystal centered at origin (half_h up and down).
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
        v.extend_from_slice(&[p1, p0, top]);
        v.extend_from_slice(&[p0, p1, bot]);
    }
    finish_soup(v)
}

/// Curved-taper Ambrosian arch pylon (y in [0, h], leans gently inward along +X).
fn arch_pylon_mesh(w: f32, h: f32, d: f32, lean_x: f32) -> Mesh {
    let slices = 5usize;
    let mut v = Vec::with_capacity(slices * 24);
    let profile = |t: f32| -> (f32, f32, f32, f32) {
        let cx = lean_x * t * t;
        let hw = w * 0.5 * (1.0 - 0.55 * t);
        let hd = d * 0.5 * (1.0 - 0.35 * t);
        (cx, h * t, hw, hd)
    };
    for s in 0..slices {
        let t0 = (s as f32) / (slices as f32);
        let t1 = ((s + 1) as f32) / (slices as f32);
        let (x0, y0, hw0, hd0) = profile(t0);
        let (x1, y1, hw1, hd1) = profile(t1);
        let b_fl = [x0 - hw0, y0, hd0];
        let b_fr = [x0 + hw0, y0, hd0];
        let b_bl = [x0 - hw0, y0, -hd0];
        let b_br = [x0 + hw0, y0, -hd0];
        let t_fl = [x1 - hw1, y1, hd1];
        let t_fr = [x1 + hw1, y1, hd1];
        let t_bl = [x1 - hw1, y1, -hd1];
        let t_br = [x1 + hw1, y1, -hd1];
        push_quad(&mut v, b_fl, b_fr, t_fr, t_fl);
        push_quad(&mut v, b_br, b_bl, t_bl, t_br);
        push_quad(&mut v, b_fr, b_br, t_br, t_fr);
        push_quad(&mut v, b_bl, b_fl, t_fl, t_bl);
        if s + 1 == slices {
            push_quad(&mut v, t_fl, t_fr, t_br, t_bl);
        }
    }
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

fn mat_glow(rgb: [f32; 3], boost: f32, metallic: f32, roughness: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(rgb[0], rgb[1], rgb[2]),
        emissive: LinearRgba::rgb(rgb[0] * boost, rgb[1] * boost, rgb[2] * boost),
        metallic,
        perceptual_roughness: roughness,
        ..default()
    }
}

struct WellPalette {
    stone_light: Handle<StandardMaterial>,
    stone_mid: Handle<StandardMaterial>,
    stone_dark: Handle<StandardMaterial>,
    pewter: Handle<StandardMaterial>,
    teal: Handle<StandardMaterial>,
    gold: Handle<StandardMaterial>,
    cyan_glow: Handle<StandardMaterial>,
    water: Handle<StandardMaterial>,
    lantern: Handle<StandardMaterial>,
    blush: Handle<StandardMaterial>,
    violet_glow: Handle<StandardMaterial>,
    navy: Handle<StandardMaterial>,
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
            TheWellEntity,
            crate::human_presence::CamSeeThrough,
            Name::new(name),
        ))
        .id()
}

fn spawn_banner(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    pal: &WellPalette,
    x: f32,
    y_base: f32,
    z: f32,
) {
    let pole = meshes.add(frustum_mesh(0.07, 0.05, 3.8, 6));
    let bar = meshes.add(slab_mesh(0.95, 0.08, 0.08));
    let cloth = meshes.add(slab_mesh(0.76, 2.1, 0.04));
    let emblem = meshes.add(diamond_crystal_mesh(0.18, 0.32));
    spawn_part(commands, pole, pal.pewter.clone(), Transform::from_xyz(x, y_base, z), "WellBannerPole");
    spawn_part(commands, bar, pal.gold.clone(), Transform::from_xyz(x, y_base + 3.55, z), "WellBannerBar");
    spawn_part(commands, cloth, pal.teal.clone(), Transform::from_xyz(x, y_base + 2.45, z + 0.05), "WellBannerCloth");
    spawn_part(commands, emblem, pal.gold.clone(), Transform::from_xyz(x, y_base + 2.55, z + 0.09), "WellBannerSigil");
}

fn spawn_market_pavilion(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    pal: &WellPalette,
    cx: f32,
    cz: f32,
) {
    let pad = meshes.add(slab_mesh(5.8, 0.24, 5.4));
    spawn_part(commands, pad, pal.stone_mid.clone(), Transform::from_xyz(cx, 0.12, cz), "WellMarketPad");
    let col = meshes.add(frustum_mesh(0.24, 0.20, 3.3, 8));
    let cap = meshes.add(slab_mesh(0.54, 0.16, 0.54));
    for (dx, dz) in [(-2.3, -2.1), (2.3, -2.1), (-2.3, 2.1), (2.3, 2.1)] {
        spawn_part(commands, col.clone(), pal.pewter.clone(), Transform::from_xyz(cx + dx, 0.24, cz + dz), "WellMarketCol");
        spawn_part(commands, cap.clone(), pal.gold.clone(), Transform::from_xyz(cx + dx, 3.58, cz + dz), "WellMarketCap");
    }
    let roof = meshes.add(dome_mesh(3.2, 1.9, 10, 4));
    let eave = meshes.add(slab_mesh(5.4, 0.22, 5.0));
    let awning = meshes.add(slab_mesh(1.1, 0.10, 4.4));
    spawn_part(commands, eave, pal.pewter.clone(), Transform::from_xyz(cx, 3.68, cz), "WellMarketEave");
    spawn_part(commands, roof, pal.teal.clone(), Transform::from_xyz(cx, 3.75, cz), "WellMarketDome");
    spawn_part(
        commands,
        awning,
        pal.teal.clone(),
        Transform::from_xyz(cx + 2.85, 3.15, cz).with_rotation(Quat::from_rotation_z(-0.32)),
        "WellMarketAwning",
    );
    let gem = meshes.add(diamond_crystal_mesh(0.22, 0.42));
    spawn_part(commands, gem, pal.cyan_glow.clone(), Transform::from_xyz(cx + 2.7, 3.95, cz), "WellMarketKeystone");
    let counter = meshes.add(slab_mesh(0.9, 1.05, 3.6));
    let lantern = meshes.add(diamond_crystal_mesh(0.18, 0.24));
    spawn_part(commands, counter, pal.stone_light.clone(), Transform::from_xyz(cx + 1.55, 0.76, cz), "WellMarketCounter");
    for dz in [-1.2, 1.2] {
        spawn_part(commands, lantern.clone(), pal.lantern.clone(), Transform::from_xyz(cx + 2.45, 2.85, cz + dz), "WellMarketLantern");
    }
}

fn spawn_the_well_geometry(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let pal = WellPalette {
        stone_light: materials.add(mat_solid(WELL_STONE_LIGHT, 0.06, 0.56)),
        stone_mid: materials.add(mat_solid(WELL_STONE_MID, 0.06, 0.62)),
        stone_dark: materials.add(mat_solid(WELL_STONE_DARK, 0.10, 0.58)),
        pewter: materials.add(mat_solid(WELL_PEWTER_RIB, 0.65, 0.28)),
        teal: materials.add(mat_solid(WELL_TEAL_DOME, 0.25, 0.40)),
        gold: materials.add(mat_solid(WELL_GOLD_TRIM, 0.78, 0.26)),
        cyan_glow: materials.add(mat_glow(WELL_CYAN_PRISM, 2.4, 0.15, 0.18)),
        water: materials.add(mat_glow(WELL_WATER_CANAL, 0.45, 0.12, 0.16)),
        lantern: materials.add(mat_glow(WELL_LANTERN_GOLD, 2.1, 0.10, 0.22)),
        blush: materials.add(mat_solid(WELL_PEARL_BLUSH, 0.12, 0.34)),
        violet_glow: materials.add(mat_glow(WELL_PRISM_VIOLET, 2.2, 0.14, 0.18)),
        navy: materials.add(mat_solid(WELL_PRISM_NAVY, 0.20, 0.42)),
    };

    // 1. HUB-ARCH-THE-WELL-1: faceted six-pointed Ambrosian crystal star-prism
    // sanctum deck (no square plate, no circular rim; zero foliage on hard surfaces).
    let outline = &WELL_DECK_OUTLINE;
    let [scx, scz] = WELL_DECK_SCALE_CENTER;
    // Stepped crystalline foundation: a wider pearl-silver skirt and a deep
    // prism-navy keel under the deck give the floating sanctum crystal depth.
    let skirt_poly = scale_poly(outline, scx, scz, 1.04);
    let skirt = meshes.add(polygon_plate_mesh(&skirt_poly, -1.7, -0.30));
    spawn_part(commands, skirt, pal.stone_mid.clone(), Transform::IDENTITY, "WellCrystalSkirt");
    let keel_poly = scale_poly(outline, scx, scz, 0.84);
    let keel = meshes.add(polygon_plate_mesh(&keel_poly, -3.6, -1.65));
    spawn_part(commands, keel, pal.navy.clone(), Transform::IDENTITY, "WellCrystalKeel");
    let deck = meshes.add(polygon_plate_mesh(outline, -0.30, 0.0));
    spawn_part(commands, deck, pal.stone_light.clone(), Transform::IDENTITY, "WellPrismSanctumDeck");

    // Gold edge inlay and cyan resonant seam tracing every crystal facet.
    let edge_gold = meshes.add(polygon_band_mesh(outline, scx, scz, 0.978, 0.012));
    let edge_seam = meshes.add(polygon_band_mesh(&scale_poly(outline, scx, scz, 0.958), scx, scz, 0.982, 0.018));
    spawn_part(commands, edge_gold, pal.gold.clone(), Transform::IDENTITY, "WellEdgeGoldInlay");
    spawn_part(commands, edge_seam, pal.cyan_glow.clone(), Transform::IDENTITY, "WellEdgePrismSeam");

    // Stepped crystalline prism-terrace parapets along every deck edge: a lower
    // pearl step and an upper blush-crystal rail with a cyan cap line.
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
        let (mut nx, mut nz) = (-dz / len, dx / len);
        if !well_deck_contains(Vec2::new(mx + nx * 0.5, mz + nz * 0.5)) {
            nx = -nx;
            nz = -nz;
        }
        let step = meshes.add(slab_mesh(len - 0.5, 0.26, 0.95));
        spawn_part(
            commands,
            step,
            pal.stone_mid.clone(),
            Transform::from_xyz(mx + nx * 0.55, 0.13, mz + nz * 0.55).with_rotation(Quat::from_rotation_y(yaw)),
            "WellParapetStep",
        );
        let rail = meshes.add(slab_mesh(len - 1.1, 0.46, 0.42));
        spawn_part(
            commands,
            rail,
            pal.blush.clone(),
            Transform::from_xyz(mx + nx * 0.36, 0.49, mz + nz * 0.36).with_rotation(Quat::from_rotation_y(yaw)),
            "WellParapetRail",
        );
        let cap = meshes.add(slab_mesh(len - 1.1, 0.07, 0.50));
        spawn_part(
            commands,
            cap,
            pal.cyan_glow.clone(),
            Transform::from_xyz(mx + nx * 0.36, 0.75, mz + nz * 0.36).with_rotation(Quat::from_rotation_y(yaw)),
            "WellParapetCap",
        );
    }

    // Six resonant prism walkways radiating from The Well along the crystal axes
    // to the six points, each a pearl strip with cyan edges and a violet core line.
    for end in WELL_WALKWAY_ENDS {
        let len = (end[0] * end[0] + end[1] * end[1]).sqrt();
        let dir = [end[0] / len, end[1] / len];
        let strip = meshes.add(prism_walkway_mesh(dir, WELL_WALKWAY_INNER, len - 1.2, 1.35));
        spawn_part(commands, strip, pal.pewter.clone(), Transform::from_xyz(0.0, 0.004, 0.0), "WellPrismWalkway");
        let core = meshes.add(prism_walkway_mesh(dir, WELL_WALKWAY_INNER + 0.3, len - 1.6, 0.22));
        spawn_part(commands, core, pal.cyan_glow.clone(), Transform::from_xyz(0.0, 0.036, 0.0), "WellPrismWalkwayCore");
        let yaw = (-dir[1]).atan2(dir[0]);
        let seam = meshes.add(slab_mesh(len - 1.2 - WELL_WALKWAY_INNER, 0.02, 0.12));
        let mid = (WELL_WALKWAY_INNER + len - 1.2) * 0.5;
        for side in [-1.0_f32, 1.0] {
            let ox = -dir[1] * side * 1.05;
            let oz = dir[0] * side * 1.05;
            spawn_part(
                commands,
                seam.clone(),
                pal.violet_glow.clone(),
                Transform::from_xyz(dir[0] * mid + ox, 0.04, dir[1] * mid + oz)
                    .with_rotation(Quat::from_rotation_y(yaw)),
                "WellPrismWalkwaySeam",
            );
        }
    }

    // Six faceted crystal spires, one inside each star point, on hexagonal plinths.
    let spire_plinth = meshes.add(frustum_mesh(1.25, 1.05, 0.34, 6));
    let spire_shaft = meshes.add(frustum_mesh(0.62, 0.40, 4.6, 6));
    let spire_collar = meshes.add(frustum_mesh(0.74, 0.66, 0.22, 6));
    let spire_crystal = meshes.add(diamond_crystal_mesh(0.62, 1.45));
    for [sx, sz] in WELL_VERTEX_SPIRE_SPOTS {
        spawn_part(commands, spire_plinth.clone(), pal.stone_mid.clone(), Transform::from_xyz(sx, 0.0, sz), "WellVertexSpirePlinth");
        spawn_part(commands, spire_shaft.clone(), pal.pewter.clone(), Transform::from_xyz(sx, 0.34, sz), "WellVertexSpireShaft");
        spawn_part(commands, spire_collar.clone(), pal.gold.clone(), Transform::from_xyz(sx, 4.30, sz), "WellVertexSpireCollar");
        spawn_part(commands, spire_crystal.clone(), pal.cyan_glow.clone(), Transform::from_xyz(sx, 6.35, sz), "WellVertexSpireCrystal");
    }

    // Resonant tuning pylons in the gallery alcoves: slim hexagonal pearl shafts
    // crowned with violet prism crystals.
    let tune_base = meshes.add(frustum_mesh(0.78, 0.66, 0.28, 6));
    let tune_shaft = meshes.add(frustum_mesh(0.34, 0.26, 3.2, 6));
    let tune_crystal = meshes.add(diamond_crystal_mesh(0.40, 0.95));
    for [tx, tz] in WELL_TUNING_PYLON_SPOTS {
        spawn_part(commands, tune_base.clone(), pal.stone_mid.clone(), Transform::from_xyz(tx, 0.0, tz), "WellTuningPylonBase");
        spawn_part(commands, tune_shaft.clone(), pal.blush.clone(), Transform::from_xyz(tx, 0.28, tz), "WellTuningPylonShaft");
        spawn_part(commands, tune_crystal.clone(), pal.violet_glow.clone(), Transform::from_xyz(tx, 4.35, tz), "WellTuningPylonCrystal");
    }

    // Raised faceted north gallery terrace for the Grand Prism Choir Hall + steps.
    let north_terrace = meshes.add(polygon_plate_mesh(&WELL_NORTH_TERRACE, 0.0, 0.80));
    spawn_part(commands, north_terrace, pal.stone_mid.clone(), Transform::IDENTITY, "WellNorthTerrace");
    let terrace_trim = meshes.add(polygon_band_mesh(&WELL_NORTH_TERRACE, 0.0, -17.0, 0.955, 0.81));
    spawn_part(commands, terrace_trim, pal.gold.clone(), Transform::IDENTITY, "WellNorthTerraceGoldTrim");
    for step in 0..4 {
        let s = meshes.add(slab_mesh(9.4 - step as f32 * 0.3, 0.20, 0.90));
        spawn_part(
            commands,
            s,
            pal.stone_light.clone(),
            Transform::from_xyz(0.0, 0.10 + step as f32 * 0.20, -10.9 - step as f32 * 0.75),
            "WellTerraceStep",
        );
    }

    // Recessed turquoise water canals flanking the central avenue (Ambrosian-Settlement-v2).
    let canal_bed = meshes.add(slab_mesh(2.6, 0.14, 16.0));
    let canal_curb = meshes.add(slab_mesh(0.28, 0.24, 16.4));
    for sx in [-7.2, 7.2] {
        spawn_part(commands, canal_bed.clone(), pal.water.clone(), Transform::from_xyz(sx, 0.04, 5.5), "WellWaterCanal");
        spawn_part(commands, canal_curb.clone(), pal.stone_dark.clone(), Transform::from_xyz(sx - 1.38, 0.12, 5.5), "WellCanalCurb");
        spawn_part(commands, canal_curb.clone(), pal.stone_dark.clone(), Transform::from_xyz(sx + 1.38, 0.12, 5.5), "WellCanalCurb");
    }

    // Gold-inlaid faceted hexagonal prism frames around The Well.
    let compass_outer = meshes.add(hex_band_mesh(5.2, 5.55, 0.05));
    let compass_inner = meshes.add(hex_band_mesh(3.75, 3.98, 0.05));
    spawn_part(commands, compass_outer, pal.gold.clone(), Transform::IDENTITY, "WellPrismFrameOuter");
    spawn_part(commands, compass_inner, pal.gold.clone(), Transform::IDENTITY, "WellPrismFrameInner");

    // 2. Central Civic Landmark: THE WELL (stepped octagonal basin + turquoise water + Prism Spire).
    let basin_base = meshes.add(frustum_mesh(3.6, 3.35, 0.36, 6));
    let basin_rim = meshes.add(ring_mesh(2.55, 3.25, 0.68, 6));
    let basin_gold = meshes.add(ring_mesh(2.52, 3.30, 0.12, 6));
    let basin_water = meshes.add(frustum_mesh(2.58, 2.58, 0.48, 6));
    let well_root = spawn_part(commands, basin_base, pal.stone_mid.clone(), Transform::from_xyz(0.0, 0.0, 0.0), "TheWellBasinBase");
    commands.entity(well_root).insert(TheWellLandmark);
    spawn_part(commands, basin_rim, pal.stone_light.clone(), Transform::from_xyz(0.0, 0.34, 0.0), "TheWellBasinRim");
    spawn_part(commands, basin_gold, pal.gold.clone(), Transform::from_xyz(0.0, 0.98, 0.0), "TheWellBasinGoldTrim");
    spawn_part(commands, basin_water, pal.water.clone(), Transform::from_xyz(0.0, 0.36, 0.0), "TheWellBasinWater");

    let spire_pedestal = meshes.add(frustum_mesh(1.15, 0.85, 1.8, 6));
    let spire_crown = meshes.add(frustum_mesh(0.92, 0.52, 1.9, 6));
    let spire_core = meshes.add(diamond_crystal_mesh(0.68, 1.35));
    let spire_halo = meshes.add(ring_mesh(1.05, 1.24, 0.14, 6));
    spawn_part(commands, spire_pedestal, pal.pewter.clone(), Transform::from_xyz(0.0, 0.60, 0.0), "TheWellSpireBase");
    spawn_part(commands, spire_crown, pal.teal.clone(), Transform::from_xyz(0.0, 2.40, 0.0), "TheWellSpireCrown");
    spawn_part(commands, spire_halo, pal.gold.clone(), Transform::from_xyz(0.0, 4.15, 0.0), "TheWellSpireHalo");
    spawn_part(commands, spire_core, pal.cyan_glow.clone(), Transform::from_xyz(0.0, 5.10, 0.0), "TheWellPrismCore");

    let rib_mesh = meshes.add(arch_pylon_mesh(0.42, 4.1, 0.42, -0.55));
    for i in 0..4 {
        let angle = (i as f32) * std::f32::consts::FRAC_PI_2;
        let rx = 1.45 * angle.cos();
        let rz = 1.45 * angle.sin();
        spawn_part(
            commands,
            rib_mesh.clone(),
            pal.pewter.clone(),
            Transform::from_xyz(rx, 0.85, rz).with_rotation(Quat::from_rotation_y(-angle)),
            "TheWellSpireRib",
        );
    }

    // 3. Faceted hexagonal prism arrival and Return Teleport plinth.
    let [rx, rz] = RETURN_PAD_SPOT;
    let pad_step = meshes.add(frustum_mesh(3.55, 3.25, 0.22, 6));
    let pad_teal = meshes.add(ring_mesh(2.55, 3.15, 0.16, 6));
    let pad_cyan_ring = meshes.add(ring_mesh(1.95, 2.45, 0.06, 6));
    let pad_disc = meshes.add(frustum_mesh(1.95, 1.95, 0.04, 6));
    let ret_root = spawn_part(commands, pad_step, pal.stone_mid.clone(), Transform::from_xyz(rx, 0.0, rz), "TheWellReturnPad");
    commands.entity(ret_root).insert(TheWellReturnPad);
    spawn_part(commands, pad_teal, pal.teal.clone(), Transform::from_xyz(rx, 0.22, rz), "ReturnPadTealRim");
    spawn_part(commands, pad_cyan_ring, pal.cyan_glow.clone(), Transform::from_xyz(rx, 0.24, rz), "ReturnPadCyanRing");
    spawn_part(commands, pad_disc, pal.stone_dark.clone(), Transform::from_xyz(rx, 0.22, rz), "ReturnPadDisc");

    let tp_pylon = meshes.add(arch_pylon_mesh(0.95, 3.6, 1.15, 0.65));
    let tp_gem = meshes.add(diamond_crystal_mesh(0.28, 0.56));
    spawn_part(commands, tp_pylon.clone(), pal.pewter.clone(), Transform::from_xyz(rx - 3.05, 0.20, rz), "ReturnPadPylonLeft");
    spawn_part(commands, tp_gem.clone(), pal.cyan_glow.clone(), Transform::from_xyz(rx - 2.65, 2.75, rz), "ReturnPadGemLeft");
    spawn_part(
        commands,
        tp_pylon,
        pal.pewter.clone(),
        Transform::from_xyz(rx + 3.05, 0.20, rz).with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
        "ReturnPadPylonRight",
    );
    spawn_part(commands, tp_gem, pal.cyan_glow.clone(), Transform::from_xyz(rx + 2.65, 2.75, rz), "ReturnPadGemRight");

    // 4. Faceted hexagonal Prism Choir dais: Liaison office plinth (QUEST-AMBROSIAN-1).
    let [lx, lz] = LIAISON_PLINTH_SPOT;
    let l_base = meshes.add(frustum_mesh(2.35, 2.10, 0.22, 6));
    let l_top = meshes.add(frustum_mesh(1.75, 1.65, 0.16, 6));
    let l_trim = meshes.add(ring_mesh(1.55, 1.72, 0.05, 6));
    let l_root = spawn_part(commands, l_base, pal.stone_mid.clone(), Transform::from_xyz(lx, 0.0, lz), "PrismChoirLiaisonPlinth");
    commands.entity(l_root).insert(PrismChoirLiaisonPlinth);
    spawn_part(commands, l_top, pal.stone_light.clone(), Transform::from_xyz(lx, 0.22, lz), "LiaisonPlinthTop");
    spawn_part(commands, l_trim, pal.gold.clone(), Transform::from_xyz(lx, 0.38, lz), "LiaisonPlinthGoldTrim");
    spawn_banner(commands, meshes, &pal, lx - 2.6, 0.0, lz - 0.5);
    spawn_banner(commands, meshes, &pal, lx + 2.6, 0.0, lz - 0.5);

    // 5. Grand Prism Choir Hall (Ambrosian-Buildings-v2 "GUILD OFFICE" + Settlement-v2 center).
    let [hx, hz] = CHOIR_HALL_SPOT;
    let hall_core = meshes.add(frustum_mesh(4.6, 3.8, 5.4, 8));
    let hall_spire_dome = meshes.add(dome_mesh(3.9, 5.2, 12, 5));
    let hall_gold_band = meshes.add(ring_mesh(3.75, 4.10, 0.32, 12));
    let hall_finial = meshes.add(diamond_crystal_mesh(0.75, 1.55));
    let hall_portal = meshes.add(slab_mesh(3.2, 3.4, 1.6));
    let hall_door_glow = meshes.add(slab_mesh(1.7, 2.5, 0.20));
    spawn_part(commands, hall_core, pal.pewter.clone(), Transform::from_xyz(hx, 0.80, hz), "ChoirHallCore");
    spawn_part(commands, hall_spire_dome, pal.teal.clone(), Transform::from_xyz(hx, 6.10, hz), "ChoirHallSpireDome");
    spawn_part(commands, hall_gold_band, pal.gold.clone(), Transform::from_xyz(hx, 6.00, hz), "ChoirHallGoldBand");
    spawn_part(commands, hall_finial, pal.cyan_glow.clone(), Transform::from_xyz(hx, 9.50, hz + 2.8), "ChoirHallFinial");
    spawn_part(commands, hall_portal, pal.stone_light.clone(), Transform::from_xyz(hx, 2.50, hz + 3.8), "ChoirHallPortal");
    spawn_part(commands, hall_door_glow, pal.lantern.clone(), Transform::from_xyz(hx, 2.05, hz + 4.55), "ChoirHallDoor");

    let wing_base = meshes.add(frustum_mesh(3.9, 3.6, 2.6, 10));
    let wing_dome = meshes.add(dome_mesh(3.7, 3.4, 12, 5));
    let wing_band = meshes.add(ring_mesh(3.55, 3.85, 0.24, 12));
    for dx in [-6.8, 6.8] {
        spawn_part(commands, wing_base.clone(), pal.pewter.clone(), Transform::from_xyz(hx + dx, 0.80, hz + 0.7), "ChoirHallWingBase");
        spawn_part(commands, wing_dome.clone(), pal.teal.clone(), Transform::from_xyz(hx + dx, 3.35, hz + 0.7), "ChoirHallWingDome");
        spawn_part(commands, wing_band.clone(), pal.gold.clone(), Transform::from_xyz(hx + dx, 3.25, hz + 0.7), "ChoirHallWingBand");
    }

    // 6. West Wing: Ambrosian Market Square Pavilions (Ambrosian-Market-Square.png).
    for [mx, mz] in MARKET_STALL_SPOTS {
        spawn_market_pavilion(commands, meshes, &pal, mx, mz);
    }

    // 7. East Wing: Ambrosian Energy District Hall & Conduits (Ambrosian-Energy-District.png).
    let [ex, ez] = ENERGY_HALL_SPOT;
    let e_base = meshes.add(slab_mesh(6.8, 3.2, 8.6));
    let e_vault = meshes.add(dome_mesh(4.3, 3.6, 12, 5));
    let e_lens_rim = meshes.add(ring_mesh(1.15, 1.55, 0.36, 16));
    let e_lens_core = meshes.add(diamond_crystal_mesh(1.10, 0.55));
    spawn_part(commands, e_base, pal.teal.clone(), Transform::from_xyz(ex, 1.60, ez), "EnergyHallBase");
    spawn_part(commands, e_vault, pal.pewter.clone(), Transform::from_xyz(ex, 3.10, ez), "EnergyHallVault");
    spawn_part(
        commands,
        e_lens_rim,
        pal.gold.clone(),
        Transform::from_xyz(ex - 3.45, 3.45, ez).with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        "EnergyCoreLensRim",
    );
    spawn_part(commands, e_lens_core, pal.cyan_glow.clone(), Transform::from_xyz(ex - 3.55, 3.45, ez), "EnergyCoreLens");

    let drum = meshes.add(frustum_mesh(1.7, 1.6, 2.2, 10));
    let drum_cap = meshes.add(dome_mesh(1.65, 0.9, 10, 3));
    let canister = meshes.add(frustum_mesh(0.28, 0.28, 0.95, 8));
    for dz in [-6.2, 6.2] {
        spawn_part(commands, drum.clone(), pal.teal.clone(), Transform::from_xyz(ex - 0.6, 0.0, ez + dz), "EnergyConduitDrum");
        spawn_part(commands, drum_cap.clone(), pal.pewter.clone(), Transform::from_xyz(ex - 0.6, 2.15, ez + dz), "EnergyConduitCap");
        spawn_part(commands, canister.clone(), pal.cyan_glow.clone(), Transform::from_xyz(ex - 2.6, 0.0, ez + dz), "EnergyCanister");
    }

    spawn_banner(commands, meshes, &pal, -4.6, 0.0, 4.4);
    spawn_banner(commands, meshes, &pal, 4.6, 0.0, 4.4);

    // 8. Dedicated golden-hour sun + soft cyan Well accent light (despawned on exit).
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.95, 0.86),
            illuminance: 13_500.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(22.0, 32.0, 18.0).looking_at(Vec3::ZERO, Vec3::Y),
        TheWellEntity,
        Name::new("TheWellSunLight"),
    ));
    commands.spawn((
        PointLight {
            color: Color::srgb(0.28, 0.90, 1.0),
            intensity: 420_000.0,
            range: 26.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(0.0, 5.2, 0.0),
        TheWellEntity,
        Name::new("TheWellPrismLight"),
    ));
}

fn sync_the_well_hub(
    mut commands: Commands,
    travel: Option<Res<HexTravelState>>,
    existing: Query<Entity, With<TheWellEntity>>,
    mut presence: Option<ResMut<SoftPresence>>,
    mut visit: ResMut<TheWellVisitState>,
    mut meshes: Option<ResMut<Assets<Mesh>>>,
    mut materials: Option<ResMut<Assets<StandardMaterial>>>,
) {
    let here = travel.as_deref().is_some_and(|t| t.current == PlaceId::TheWell);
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
            p.position = WELL_SPAWN_POS;
            p.velocity = Vec3::ZERO;
        }
    }

    if !existing.is_empty() {
        return;
    }
    let (Some(mut meshes), Some(mut materials)) = (meshes.take(), materials.take()) else {
        return;
    };
    spawn_the_well_geometry(&mut commands, &mut meshes, &mut materials);
}

/// World Y of the shared climate ground plane (climate_plane.rs spawns
/// ClimateGround at y = 0). The star-prism deck top also lies at y = 0, so
/// the two coplanar surfaces fight and draw striped bands across the deck.
const CLIMATE_GROUND_Y: f32 = 0.0;
/// World Y the climate ground plane is lowered to while the player is in The
/// Well: below the pearl-silver crystal skirt top (-0.30) and above the
/// prism-navy keel top (-1.65), so the stepped crystal foundation and the
/// star-prism perimeter read crisply and nothing fights the deck.
/// The plane stays visible and covers the sky dome below the horizon, which
/// is warm brown (sky_backdrop SKY_BELOW); hiding the plane showed that
/// brown outside the parapets. Its Well colour is a cool pearl-cerulean
/// (climate_plane.rs), so the ground outside the parapets is not beige.
const WELL_GROUND_DROP_Y: f32 = -0.60;

/// Lowers the shared climate ground plane under The Well while the player is
/// there, and restores it on leaving. While TAUN is current, TAUN's own
/// ground sync owns the plane (both hubs use the same lowered height).
fn sync_well_ground_plane(
    travel: Option<Res<HexTravelState>>,
    mut grounds: Query<(&Name, &mut Transform)>,
) {
    let current = travel.as_deref().map(|t| t.current);
    let here = current == Some(PlaceId::TheWell);
    for (name, mut tf) in &mut grounds {
        if name.as_str() != "ClimateGround" {
            continue;
        }
        let want = if here {
            WELL_GROUND_DROP_Y
        } else if current != Some(PlaceId::Taun)
            && current != Some(PlaceId::StalactiteCity)
            && (tf.translation.y - WELL_GROUND_DROP_Y).abs() < 1e-4
        {
            CLIMATE_GROUND_Y
        } else {
            continue;
        };
        if (tf.translation.y - want).abs() > 1e-4 {
            tf.translation.y = want;
        }
    }
}

fn hide_sanctuary_wild_nodes_in_the_well(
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
    mut travelers: Query<
        &mut Visibility,
        (
            With<crate::local_human_sim::PracticeTraveler>,
            Without<crate::mercy_harvest_nodes::MercyHarvestNode>,
            Without<crate::world_props::GlowShrinePedestal>,
        ),
    >,
) {
    let here = travel.as_deref().is_some_and(|t| t.current == PlaceId::TheWell);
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
        // HUB-TAUN-1: hopping straight from The Well into TAUN keeps Sanctuary
        // scenery hidden (TAUN hides it too); restore only outside both hubs.
        if travel
            .as_deref()
            .is_some_and(|t| crate::taun_hub::hides_sanctuary_scenery(t.current))
        {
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
    mut visit: ResMut<TheWellVisitState>,
) {
    let here = travel.as_deref().is_some_and(|t| t.current == PlaceId::TheWell);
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
    mut visit: ResMut<TheWellVisitState>,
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
    if travel.current != PlaceId::TheWell {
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

    fn well_test_app(start: PlaceId) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .insert_resource(HexTravelState { current: start })
            .insert_resource(LivedHourBind::default())
            .insert_resource(SoftPresence::default())
            .init_resource::<PlayerInput>()
            .add_plugins(TheWellHubPlugin);
        app
    }

    #[test]
    fn ha1_canon_title_and_zero_harmonic_well() {
        assert_eq!(THE_WELL_TITLE, "The Well");
        assert_eq!(PlaceId::TheWell.full_title(), "The Well");
        assert_eq!(dress_token_for_place(PlaceId::TheWell), "The Well");
        assert!(!THE_WELL_TITLE.to_lowercase().contains("harmonic"));
        assert!(!ARRIVAL_LINE.to_lowercase().contains("harmonic"));
        assert!(!RETURN_PAD_PROMPT.to_lowercase().contains("harmonic"));
    }

    #[test]
    fn ha1_spawn_clearance_and_sightline_free_of_solids() {
        assert!(point_clear_of_solids(WELL_SPAWN_POS.x, WELL_SPAWN_POS.z, 0.65));
        assert!(point_clear_of_solids(LIAISON_PLINTH_SPOT[0], LIAISON_PLINTH_SPOT[1], 0.65));
        for step in 0..=10 {
            let z = 8.2 - step as f32 * 0.42;
            assert!(
                point_clear_of_solids(0.0, z, 0.55),
                "central sightline blocked at z={z}"
            );
        }
        assert!(!point_clear_of_solids(WELL_CENTER[0], WELL_CENTER[1], 0.4));
        // HUB-ARCH-THE-WELL-1: every solid footprint sits inside the faceted deck.
        for (c, r) in the_well_solids() {
            assert!(
                well_deck_contains(c) && well_deck_edge_distance(c) >= r,
                "{c:?} r={r} solid footprint past the faceted crystal deck edge"
            );
        }
    }

    #[test]
    fn ha1_zero_wild_resources_and_zero_sanctuary_foliage_in_the_well() {
        assert!(vein_spots(PlaceId::TheWell).is_empty());
        assert!(belts_for(PlaceId::TheWell).next().is_none());
        let realm = dress_realm_for_place(PlaceId::TheWell);
        assert_eq!(realm, Some(5));
        assert!(!terrace_shown(realm));
    }

    #[test]
    fn ha1_world_map_pin_and_sanctuary_fog_isolation() {
        assert!(WORLD_MAP_HUB_PINS.contains(&PlaceId::TheWell));
        assert!(WORLD_MAP_HUB_PINS.contains(&PlaceId::Sanctuary));
        assert!(WORLD_MAP_HUB_PINS.contains(&PlaceId::Heartwood));
        assert!(WORLD_MAP_HUB_PINS.contains(&PlaceId::Depths));
        // Walking inside The Well must not mutate Sanctuary's WorldMapFog.
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(HexTravelState { current: PlaceId::TheWell })
            .insert_resource(SoftPresence { position: WELL_SPAWN_POS, ..Default::default() })
            .add_plugins(crate::map_minimap::MapMinimapPlugin);
        app.update();
        assert_eq!(
            app.world().resource::<WorldMapFog>().revealed_count(),
            0,
            "Sanctuary fog must stay isolated when walking in The Well"
        );
    }

    #[test]
    fn ha1_spawns_on_enter_and_despawns_with_zone_isolation_on_exit() {
        let mut app = well_test_app(PlaceId::Sanctuary);
        app.update();
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<TheWellEntity>>()
                .iter(app.world())
                .count(),
            0,
            "Sanctuary must not spawn The Well geometry"
        );

        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::TheWell;
        app.update();
        let spawned = app
            .world_mut()
            .query_filtered::<Entity, With<TheWellEntity>>()
            .iter(app.world())
            .count();
        assert!(spawned >= 35, "expected full Ambrosian hub architecture, got {spawned}");
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<TheWellLandmark>>()
                .iter(app.world())
                .count(),
            1
        );
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<TheWellReturnPad>>()
                .iter(app.world())
                .count(),
            1
        );
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<PrismChoirLiaisonPlinth>>()
                .iter(app.world())
                .count(),
            1
        );
        assert_eq!(app.world().resource::<SoftPresence>().position, WELL_SPAWN_POS);
        assert!(app.world().resource::<TheWellVisitState>().active);
        assert!(app.world().resource::<TheWellVisitState>().near_return_pad);

        // Press E on the Return Pad to return cleanly to Sanctuary.
        app.world_mut().resource_mut::<PlayerInput>().interact = true;
        app.update();
        app.world_mut().resource_mut::<PlayerInput>().interact = false;
        app.update();
        assert_eq!(app.world().resource::<HexTravelState>().current, PlaceId::Sanctuary);
        assert!(!app.world().resource::<TheWellVisitState>().active);
        assert!(!app.world().resource::<TheWellVisitState>().near_return_pad);
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<TheWellEntity>>()
                .iter(app.world())
                .count(),
            0,
            "leaving The Well must despawn every hub entity"
        );
    }

    #[test]
    fn ha1_old_save_backward_compat_and_place_id_roundtrip() {
        assert_eq!(serde_json::from_str::<PlaceId>("\"Sanctuary\"").unwrap(), PlaceId::Sanctuary);
        assert_eq!(serde_json::from_str::<PlaceId>("\"Heartwood\"").unwrap(), PlaceId::Heartwood);
        assert_eq!(serde_json::from_str::<PlaceId>("\"Depths\"").unwrap(), PlaceId::Depths);
        let well_json = serde_json::to_string(&PlaceId::TheWell).unwrap();
        assert_eq!(serde_json::from_str::<PlaceId>(&well_json).unwrap(), PlaceId::TheWell);
        assert_eq!(
            serde_json::from_str::<PlaceId>("\"UnknownFutureHub\"").unwrap(),
            PlaceId::Sanctuary
        );
    }

    #[test]
    fn ha1_hides_sanctuary_shrines_and_travelers_in_the_well() {
        let mut app = well_test_app(PlaceId::Sanctuary);
        let shrine = app
            .world_mut()
            .spawn((
                crate::world_props::GlowShrinePedestal,
                Visibility::Visible,
                Name::new("GlowShrine:test"),
            ))
            .id();
        let traveler = app
            .world_mut()
            .spawn((
                crate::local_human_sim::PracticeTraveler::for_test(),
                Visibility::Inherited,
                Name::new("Ren"),
            ))
            .id();
        let node = app
            .world_mut()
            .spawn((
                crate::mercy_harvest_nodes::MercyHarvestNode {
                    name: "Sanctuary ember",
                    climate_id: 1,
                    vitality: 1.0,
                    harvests: 0,
                    pulse: 0.0,
                },
                Visibility::Visible,
            ))
            .id();
        app.update();
        assert_ne!(app.world().get::<Visibility>(shrine), Some(&Visibility::Hidden));
        assert_ne!(app.world().get::<Visibility>(traveler), Some(&Visibility::Hidden));

        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::TheWell;
        app.update();
        assert_eq!(app.world().get::<Visibility>(shrine), Some(&Visibility::Hidden));
        assert_eq!(app.world().get::<Visibility>(traveler), Some(&Visibility::Hidden));
        assert_eq!(app.world().get::<Visibility>(node), Some(&Visibility::Hidden));

        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary;
        app.update();
        assert_eq!(app.world().get::<Visibility>(shrine), Some(&Visibility::Inherited));
        assert_eq!(app.world().get::<Visibility>(traveler), Some(&Visibility::Inherited));
        assert_eq!(app.world().get::<Visibility>(node), Some(&Visibility::Inherited));

        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Heartwood;
        app.world_mut().entity_mut(shrine).insert(Visibility::Visible);
        app.world_mut().entity_mut(traveler).insert(Visibility::Visible);
        app.update();
        assert_eq!(app.world().get::<Visibility>(shrine), Some(&Visibility::Visible));
        assert_eq!(app.world().get::<Visibility>(traveler), Some(&Visibility::Visible));
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Depths;
        app.update();
        assert_eq!(app.world().get::<Visibility>(shrine), Some(&Visibility::Visible));
        assert_eq!(app.world().get::<Visibility>(traveler), Some(&Visibility::Visible));
    }

    fn hub_click_app(settled: bool, book: bool, with_bind: bool) -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(crate::map_minimap::MapMinimapPlugin)
            .insert_resource(HexTravelState { current: PlaceId::Sanctuary })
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
                crate::map_minimap::WorldHubPinBtn(PlaceId::TheWell),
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
        app.world_mut().resource_mut::<crate::map_minimap::MapState>().world_open = true;
        app.update();
    }

    #[test]
    fn ha1_world_map_hub_click_respects_settled_book_and_bind() {
        for dest in [PlaceId::Heartwood, PlaceId::Depths, PlaceId::TheWell] {
            // Not settled, book held.
            let (mut app, pin) = hub_click_app(false, true, true);
            press_hub(&mut app, pin, dest);
            assert_eq!(app.world().resource::<HexTravelState>().current, PlaceId::Sanctuary, "{dest:?} without settled");
            assert_eq!(app.world().resource::<crate::map_minimap::MapState>().place, PlaceId::Sanctuary, "{dest:?} without settled");

            // Settled, no book.
            let (mut app, pin) = hub_click_app(true, false, true);
            press_hub(&mut app, pin, dest);
            assert_eq!(app.world().resource::<HexTravelState>().current, PlaceId::Sanctuary, "{dest:?} without book");
            assert_eq!(app.world().resource::<crate::map_minimap::MapState>().place, PlaceId::Sanctuary, "{dest:?} without book");
        }

        // LivedHourBind missing must not bypass the gate, even with Settled + book.
        let (mut app, pin) = hub_click_app(true, true, false);
        press_hub(&mut app, pin, PlaceId::TheWell);
        assert_eq!(app.world().resource::<HexTravelState>().current, PlaceId::Sanctuary);
        assert_eq!(app.world().resource::<crate::map_minimap::MapState>().place, PlaceId::Sanctuary);

        // Settled + book + bind: The Well is reachable from the World Map.
        let (mut app, pin) = hub_click_app(true, true, true);
        press_hub(&mut app, pin, PlaceId::TheWell);
        assert_eq!(app.world().resource::<HexTravelState>().current, PlaceId::TheWell);
        assert_eq!(app.world().resource::<crate::map_minimap::MapState>().place, PlaceId::TheWell);
    }
}

#[cfg(test)]
mod well_arch_tests {
    use super::*;

    fn v(p: [f32; 2]) -> Vec2 {
        Vec2::new(p[0], p[1])
    }

    #[test]
    fn well_arch_deck_footprint_is_faceted_star_prism_not_circular() {
        let [cx, cz] = WELL_DECK_SCALE_CENTER;
        let radii: Vec<f32> = WELL_DECK_OUTLINE
            .iter()
            .map(|&[x, z]| ((x - cx) * (x - cx) + (z - cz) * (z - cz)).sqrt())
            .collect();
        let min = radii.iter().copied().fold(f32::INFINITY, f32::min);
        let max = radii.iter().copied().fold(0.0, f32::max);
        assert!(max - min > 6.0, "outline radii vary {min}..{max}");
        // Six crystal points.
        for (x, z) in [(0.0, -28.5), (26.0, -17.6), (25.0, 14.6), (0.0, 21.5), (-25.0, 14.6), (-26.0, -17.6)] {
            assert!(well_deck_contains(Vec2::new(x, z)), "crystal point ({x}, {z})");
        }
        // Six gallery alcove notches cut in between the points, and the old square
        // plaza corners are outside the deck.
        for (x, z) in [(21.0, -1.0), (-21.0, -1.0), (8.0, -23.5), (-8.0, -23.5), (8.0, 20.5), (-8.0, 20.5)] {
            assert!(!well_deck_contains(Vec2::new(x, z)), "alcove notch ({x}, {z}) should be cut in");
        }
        for (x, z) in [(21.5, 20.5), (-21.5, 20.5), (21.5, -22.5), (-21.5, -22.5)] {
            assert!(!well_deck_contains(Vec2::new(x, z)), "old square corner ({x}, {z})");
        }
        let tris = triangulate(&WELL_DECK_OUTLINE);
        assert_eq!(tris.len(), WELL_DECK_OUTLINE.len() - 2, "deck triangulates fully");
        let tris = triangulate(&WELL_NORTH_TERRACE);
        assert_eq!(tris.len(), WELL_NORTH_TERRACE.len() - 2, "terrace triangulates fully");
        // The north gallery terrace lies wholly on the deck.
        for &[x, z] in WELL_NORTH_TERRACE.iter() {
            assert!(well_deck_contains(Vec2::new(x, z)), "terrace vertex ({x}, {z}) off deck");
        }
    }

    #[test]
    fn well_arch_spawn_pad_liaison_and_quest_nodes_are_walkable() {
        assert!(well_deck_walkable(Vec2::new(WELL_SPAWN_POS.x, WELL_SPAWN_POS.z), 1.0));
        assert!(well_deck_walkable(v(RETURN_PAD_SPOT), 1.0));
        assert!(well_deck_walkable(v(LIAISON_PLINTH_SPOT), 1.0));
        assert!(well_deck_walkable(v(CHOIR_HALL_SPOT), 1.0));
        for (i, &[x, z]) in crate::quest_the_well::STATION_SPOTS.iter().enumerate() {
            let p = Vec2::new(x, z);
            assert!(well_deck_walkable(p, 1.0), "station {i} off deck");
            assert!(point_clear_of_solids(x, z, 0.7), "station {i} in a solid");
        }
        for spot in MARKET_STALL_SPOTS {
            assert!(well_deck_contains(v(spot)));
        }
        assert!(well_deck_contains(v(ENERGY_HALL_SPOT)));
        // Straight walk from spawn north past The Well to the Prism Choir Liaison.
        for step in 0..=40 {
            let z = 8.2 - step as f32 * 0.445;
            assert!(well_deck_walkable(Vec2::new(0.0, z), 0.5), "avenue off deck at z={z}");
        }
        // Spawn sightline north stays free of solids.
        for step in 0..=10 {
            let z = 8.2 - step as f32 * 0.42;
            assert!(point_clear_of_solids(0.0, z, 0.55), "sightline blocked at z={z}");
        }
    }

    #[test]
    fn well_arch_every_solid_and_decorative_pylon_inside_faceted_deck() {
        for (c, r) in the_well_solids() {
            assert!(well_deck_contains(c), "{c:?} center off deck");
            assert!(
                well_deck_edge_distance(c) >= r,
                "{c:?} r={r} footprint overhangs the faceted deck"
            );
        }
        let solids: Vec<_> = the_well_solids().collect();
        for [x, z] in WELL_VERTEX_SPIRE_SPOTS {
            let p = Vec2::new(x, z);
            assert!(well_deck_contains(p), "vertex spire ({x}, {z}) off deck");
            // Plinth circumradius 1.25 m; the whole plinth stays on the deck.
            assert!(well_deck_edge_distance(p) >= 1.25, "vertex spire ({x}, {z}) plinth over edge");
            for (c, r) in &solids {
                assert!(p.distance(*c) >= r + 1.25, "vertex spire ({x}, {z}) overlaps solid {c:?}");
            }
        }
        for [x, z] in WELL_TUNING_PYLON_SPOTS {
            let p = Vec2::new(x, z);
            assert!(well_deck_contains(p), "tuning pylon ({x}, {z}) off deck");
            assert!(well_deck_edge_distance(p) >= 0.78, "tuning pylon ({x}, {z}) base over edge");
            for (c, r) in &solids {
                assert!(p.distance(*c) >= r + 0.78, "tuning pylon ({x}, {z}) overlaps solid {c:?}");
            }
        }
        // Return pad pylons and banners stand on the deck.
        for (x, z) in [(-3.05, 8.2), (3.05, 8.2), (-4.6, 4.4), (4.6, 4.4), (-2.6, -10.1), (2.6, -10.1)] {
            assert!(well_deck_walkable(Vec2::new(x, z), 0.3), "decor ({x}, {z}) off deck");
        }
        // Walkway tips stay on the deck.
        for e in WELL_WALKWAY_ENDS {
            assert!(well_deck_contains(v(e)), "walkway end {e:?} off deck");
        }
    }

    #[test]
    fn well_arch_minimap_renders_faceted_star_prism_silhouette() {
        use crate::map_minimap::charted_floor_color;
        let void = charted_floor_color(PlaceId::TheWell, 60.0, 60.0);
        for (x, z) in [(21.0, -1.0), (-21.0, -1.0), (21.5, 20.5), (-21.5, -22.5), (0.0, 24.0)] {
            assert_eq!(charted_floor_color(PlaceId::TheWell, x, z), void, "({x}, {z}) off deck is void");
        }
        for (x, z) in [(0.0, -28.5), (26.0, -17.6), (25.0, 14.6), (0.0, 21.5), (-25.0, 14.6), (-26.0, -17.6)] {
            assert_ne!(charted_floor_color(PlaceId::TheWell, x, z), void, "({x}, {z}) on a crystal point");
        }
        // Not rotationally symmetric: a circle or square maps (x, z) to (z, x).
        let mut differ = 0;
        for i in -32..=32 {
            for j in -32..=32 {
                let (x, z) = (i as f32, j as f32);
                if charted_floor_color(PlaceId::TheWell, x, z) != charted_floor_color(PlaceId::TheWell, z, x) {
                    differ += 1;
                }
            }
        }
        assert!(differ > 40, "minimap footprint should not be circular, differ={differ}");
        // The drawn silhouette matches the 3D deck outline cell by cell.
        for i in -32..=32 {
            for j in -32..=32 {
                let (x, z) = (i as f32 + 0.5, j as f32 + 0.5);
                let drawn = charted_floor_color(PlaceId::TheWell, x, z) != void;
                assert_eq!(drawn, well_deck_contains(Vec2::new(x, z)), "minimap vs deck at ({x}, {z})");
            }
        }
    }

    #[test]
    fn well_arch_palette_has_no_brown_beige_and_source_is_ascii() {
        for c in WELL_PALETTE {
            assert!(
                !crate::climate_plane::is_brown_beige_family(Color::srgb(c[0], c[1], c[2])),
                "{c:?} is brown/beige"
            );
        }
        for src in [include_str!("the_well_hub.rs"), include_str!("map_minimap.rs")] {
            assert!(src.is_ascii());
            let allow = concat!("#[", "allow(");
            assert!(!src.contains(allow));
        }
        assert_eq!(THE_WELL_TITLE, "The Well");
        assert!(ARRIVAL_LINE.contains("Prism Choir"));
        assert!(crate::ore_vein::vein_spots(PlaceId::TheWell).is_empty());
        assert!(crate::resource_belts::belts_for(PlaceId::TheWell).next().is_none());
    }

    #[test]
    fn well_arch_outer_ground_is_cool_and_not_brown_beige() {
        // The climate ground plane shows outside the star-prism parapets
        // (it is lowered, not hidden, so the warm brown sky below the
        // horizon stays covered). Its Well colour must not be brown/beige,
        // and it must be cool: blue strictly above red.
        let ground = crate::climate_plane::well_ground_colour();
        assert!(
            !crate::climate_plane::is_brown_beige_family(ground),
            "Well outer ground {:?} is brown/beige",
            ground.to_srgba()
        );
        let srgba = ground.to_srgba();
        let (r, b) = (srgba.red, srgba.blue);
        assert!(b > r + 0.1, "Well outer ground is not cool: r {r} b {b}");
        // The old beige fails, so the check is meaningful.
        assert!(crate::climate_plane::is_brown_beige_family(Color::srgb(
            0.66, 0.65, 0.62
        )));
    }
}
