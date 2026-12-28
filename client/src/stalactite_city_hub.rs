//! HUB-STALACTITE-1 / HUB-ARCH-STALACTITE-1: hand-made, walkable Cydruid
//! hollows capital hub "Stalactite City" (PlaceId::StalactiteCity, realm 8).
//!
//! Canon grounding (STARTING_AREAS_GDD.md 1.3, 5, 10):
//! - Cydruids are humans housed in cyborg frames (C0 law).
//! - Banner/canon: "Cydruids of Heartwood" (never "Cydruid Conclave").
//! - Look: Orin Hollowell's upside-down stalactite city suspended in Earth's
//!   subterranean hollows -- machined dark slate/gunmetal and steel
//!   stonework, inverted stalactite spire ribs and overhead vault arches
//!   flanking the civic spine, indigo-violet dusk lighting, and warm amber
//!   forge/beacon lamps with teal-cyan instrument trim.
//! - HUB-ARCH-STALACTITE-1: the old octagonal plaza plate is replaced by a
//!   stepped cruciform / H-bridge industrial hollows foundry deck: wide
//!   cantilevered east and west cyber-foundry bays, a recessed central
//!   spine-bridge, a stepped north Assembly Vault terrace and a south
//!   lift-head docking gantry, anchored by cavern stalactite piers.
//! - Zero bark, vines, foliage, grass, trees, shrubs, ore veins, wild resource
//!   belts, or woo-woo.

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

/// Player arrival spot on the south lift-head docking gantry return pad.
pub const STALACTITE_SPAWN_POS: Vec3 = Vec3::new(0.0, 0.9, 14.5);
/// Center of the Cydruid Relay / Heartwood Hollows Spire centerpiece.
pub const CORE_CENTER: [f32; 2] = [0.0, 0.0];
/// South lift-head arrival / return pad coordinates (x, z).
pub const RETURN_PAD_SPOT: [f32; 2] = [0.0, 14.5];
/// Interaction reach on the return pad.
pub const RETURN_PAD_REACH: f32 = 3.6;
/// Frame Steward dais coordinates (canon office, ready for Cydruid quest hooks).
pub const STEWARD_DAIS_SPOT: [f32; 2] = [0.0, -7.2];

/// Now-card subtitle combined with place_label ("Stalactite City") via place_clarity_line.
pub const ARRIVAL_LINE: &str = "Cydruids of Heartwood";
/// Prompt shown on the Now card and arrival pad.
pub const RETURN_PAD_PROMPT: &str = "E return to Sanctuary";

/// HUB-ARCH-STALACTITE-1: Cydruid stepped cruciform / H-bridge industrial
/// hollows foundry deck outline (x, z), in order. A stepped north Assembly
/// Vault terrace, wide cantilevered east and west cyber-foundry bays, a
/// recessed central spine-bridge between them, and a south lift-head docking
/// gantry. Not a circle and not the old octagonal plaza plate.
pub const STALACTITE_DECK_OUTLINE: [[f32; 2]; 32] = [
    [-9.6, -26.2],
    [9.6, -26.2],
    [13.0, -23.0],
    [13.0, -17.0],
    [10.2, -17.0],
    [10.2, -14.3],
    [21.6, -14.3],
    [25.6, -10.1],
    [26.0, -4.6],
    [26.0, 4.6],
    [25.6, 10.1],
    [21.6, 14.3],
    [10.2, 14.3],
    [10.2, 16.6],
    [11.2, 16.6],
    [11.2, 21.6],
    [7.6, 24.4],
    [-7.6, 24.4],
    [-11.2, 21.6],
    [-11.2, 16.6],
    [-10.2, 16.6],
    [-10.2, 14.3],
    [-21.6, 14.3],
    [-25.6, 10.1],
    [-26.0, 4.6],
    [-26.0, -4.6],
    [-25.6, -10.1],
    [-21.6, -14.3],
    [-10.2, -14.3],
    [-10.2, -17.0],
    [-13.0, -17.0],
    [-13.0, -23.0],
];
/// Centre (x, z) the lower hull skirt and keel are scaled about.
pub const STALACTITE_DECK_SCALE_CENTER: [f32; 2] = [0.0, -1.0];
/// Heavy industrial anchor pier centres (x, z): the outer corners of the east
/// and west foundry bays, the north Assembly Vault terrace shoulders, and the
/// south lift-head gantry corners. Each carries a cavern stalactite anchor.
pub const STALACTITE_ANCHOR_PIER_SPOTS: [[f32; 2]; 8] = [
    [22.5, -8.5],
    [22.5, 8.5],
    [-22.5, -8.5],
    [-22.5, 8.5],
    [-9.6, -22.0],
    [9.6, -22.0],
    [-7.6, 20.6],
    [7.6, 20.6],
];
/// South lift-head docking gantry corner posts (x, z).
pub const STALACTITE_GANTRY_POST_SPOTS: [[f32; 2]; 4] = [
    [-5.2, 18.6],
    [5.2, 18.6],
    [-5.2, 21.8],
    [5.2, 21.8],
];
/// Return pad flanking lamp pylons and Frame Steward stanchions (x, z).
pub const STALACTITE_PAD_DECOR_SPOTS: [[f32; 2]; 4] = [
    [-3.4, 14.5],
    [3.4, 14.5],
    [-2.6, -8.0],
    [2.6, -8.0],
];

/// Distance from (x, z) to the segment a-b on the ground plane.
fn deck_seg_dist(x: f32, z: f32, a: [f32; 2], b: [f32; 2]) -> f32 {
    let p = Vec2::new(x, z);
    let a = Vec2::new(a[0], a[1]);
    let b = Vec2::new(b[0], b[1]);
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

/// Distance (m) from p to the nearest edge of the Stalactite City deck outline.
pub fn stalactite_deck_edge_distance(p: Vec2) -> f32 {
    let n = STALACTITE_DECK_OUTLINE.len();
    (0..n)
        .map(|i| {
            deck_seg_dist(
                p.x,
                p.y,
                STALACTITE_DECK_OUTLINE[i],
                STALACTITE_DECK_OUTLINE[(i + 1) % n],
            )
        })
        .fold(f32::INFINITY, f32::min)
}

/// True when p lies on the stepped industrial foundry deck (outline inclusive).
pub fn stalactite_deck_contains(p: Vec2) -> bool {
    let mut inside = false;
    let n = STALACTITE_DECK_OUTLINE.len();
    for i in 0..n {
        let [x1, z1] = STALACTITE_DECK_OUTLINE[i];
        let [x2, z2] = STALACTITE_DECK_OUTLINE[(i + 1) % n];
        if (z1 > p.y) != (z2 > p.y) {
            let xi = x1 + (p.y - z1) * (x2 - x1) / (z2 - z1);
            if p.x < xi {
                inside = !inside;
            }
        }
    }
    inside || stalactite_deck_edge_distance(p) < 1e-3
}

/// True when p is on the Stalactite City deck and at least margin m inside its edge.
pub fn stalactite_deck_walkable(p: Vec2, margin: f32) -> bool {
    stalactite_deck_contains(p) && stalactite_deck_edge_distance(p) >= margin
}

// --- Cydruid Hollows Canon Palette (sRGB), machined metal only ---
/// Machined obsidian-slate deck plating with a cool indigo cast.
pub const STALACTITE_OBSIDIAN_DECK: [f32; 3] = [0.14, 0.15, 0.21];
/// Dark slate structural plating, parapets and anchor pier caps.
pub const STALACTITE_DARK_SLATE: [f32; 3] = [0.21, 0.23, 0.30];
/// Gunmetal iron frames, trusses, anchor piers and gantry posts.
pub const STALACTITE_GUNMETAL: [f32; 3] = [0.32, 0.35, 0.42];
/// Brushed cool steel trim, collars, lintels and bolted expansion seams
/// (replaces the old brushed bronze (0.74, 0.54, 0.28), which read brown).
pub const STALACTITE_STEEL_TRIM: [f32; 3] = [0.56, 0.60, 0.70];
/// Deep indigo keel under the suspended deck.
pub const STALACTITE_KEEL_INDIGO: [f32; 3] = [0.12, 0.11, 0.26];
/// Teal-cyan diagnostic conduit and instrument trim.
pub const STALACTITE_CYAN_TRIM: [f32; 3] = [0.18, 0.62, 0.68];
/// Warm amber forge and beacon lamp glow (saturated lamp accent).
pub const STALACTITE_AMBER_LAMP: [f32; 3] = [0.98, 0.72, 0.30];
/// Warm amber diagnostic conduit strips (saturated lamp accent).
pub const STALACTITE_AMBER_CONDUIT: [f32; 3] = [0.92, 0.60, 0.22];

/// Every Stalactite City material colour, checked against the no-brown/beige law.
pub const STALACTITE_PALETTE: [[f32; 3]; 8] = [
    STALACTITE_OBSIDIAN_DECK,
    STALACTITE_DARK_SLATE,
    STALACTITE_GUNMETAL,
    STALACTITE_STEEL_TRIM,
    STALACTITE_KEEL_INDIGO,
    STALACTITE_CYAN_TRIM,
    STALACTITE_AMBER_LAMP,
    STALACTITE_AMBER_CONDUIT,
];

/// Static collision circles (center xz, radius m) for Stalactite City architectural props.
pub const STALACTITE_SOLIDS: [([f32; 2], f32); 13] = [
    // Central Heartwood Hollows Spire plinth
    ([0.0, 0.0], 2.9),
    // 8 heavy industrial anchor piers on the foundry deck corners
    (STALACTITE_ANCHOR_PIER_SPOTS[0], 1.25),
    (STALACTITE_ANCHOR_PIER_SPOTS[1], 1.25),
    (STALACTITE_ANCHOR_PIER_SPOTS[2], 1.25),
    (STALACTITE_ANCHOR_PIER_SPOTS[3], 1.25),
    (STALACTITE_ANCHOR_PIER_SPOTS[4], 1.25),
    (STALACTITE_ANCHOR_PIER_SPOTS[5], 1.25),
    (STALACTITE_ANCHOR_PIER_SPOTS[6], 1.25),
    (STALACTITE_ANCHOR_PIER_SPOTS[7], 1.25),
    // North Hollows Descent Arch twin piers (Assembly Vault terrace)
    ([-4.6, -15.2], 1.15),
    ([4.6, -15.2], 1.15),
    // West Frame-Forge hearth pedestal (west cyber-foundry bay)
    ([-17.5, 0.0], 1.85),
    // East Hollow Cartography relay console (east cyber-foundry bay)
    ([17.5, 0.0], 1.75),
];

pub fn stalactite_city_solids() -> impl Iterator<Item = (Vec2, f32)> {
    STALACTITE_SOLIDS
        .iter()
        .map(|&(c, r)| (Vec2::new(c[0], c[1]), r))
}

/// True when (x, z) is clear of every Stalactite City collision solid by at least clearance m.
pub fn point_clear_of_solids(x: f32, z: f32, clearance: f32) -> bool {
    let p = Vec2::new(x, z);
    STALACTITE_SOLIDS
        .iter()
        .all(|&(c, r)| p.distance(Vec2::new(c[0], c[1])) >= r + clearance)
}

/// True when (x, z) is within interaction reach of the south return pad.
pub fn near_return_pad(x: f32, z: f32) -> bool {
    let dx = x - RETURN_PAD_SPOT[0];
    let dz = z - RETURN_PAD_SPOT[1];
    dx * dx + dz * dz <= RETURN_PAD_REACH * RETURN_PAD_REACH
}

/// True for all four hand-made capital hubs that hide Sanctuary-only scenery
/// (The Well, TAUN, The Brood Spire, and Stalactite City). Leaving all four
/// restores Sanctuary scenery.
pub fn hides_sanctuary_scenery(place: PlaceId) -> bool {
    matches!(
        place,
        PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity
    )
}

/// Marker on every entity belonging to Stalactite City (despawned on exit).
#[derive(Component, Debug, Clone, Copy)]
pub struct StalactiteCityEntity;

/// Runtime visit state for Stalactite City.
#[derive(Resource, Debug, Default, Clone)]
pub struct StalactiteCityVisitState {
    pub active: bool,
    pub near_return_pad: bool,
    pub visits: u32,
    pub last_line: String,
}

pub struct StalactiteCityHubPlugin;

impl Plugin for StalactiteCityHubPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<StalactiteCityVisitState>().add_systems(
            Update,
            (
                sync_stalactite_city_hub,
                hide_sanctuary_scenery_in_stalactite_city,
                update_return_pad_proximity,
                use_return_pad,
                sync_stalactite_ground_plane,
                sync_stalactite_plate_edge,
            )
                .chain(),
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

/// Hanging inverted stalactite spire: broad machined crown at y = 0,
/// tapering downward to a sharp faceted tip at y = -depth.
fn inverted_stalactite_mesh(r_crown: f32, depth: f32, segs: usize) -> Mesh {
    let mut v = Vec::with_capacity(segs * 18);
    let r_mid = r_crown * 0.56;
    let y_mid = -depth * 0.45;
    let tip = [0.0, -depth, 0.0];
    let crown_c = [0.0, 0.0, 0.0];
    for i in 0..segs {
        let a0 = TAU * (i as f32) / (segs as f32);
        let a1 = TAU * ((i + 1) as f32) / (segs as f32);
        let (c0, s0) = (a0.cos(), a0.sin());
        let (c1, s1) = (a1.cos(), a1.sin());
        let u0 = [r_crown * c0, 0.0, r_crown * s0];
        let u1 = [r_crown * c1, 0.0, r_crown * s1];
        let m0 = [r_mid * c0, y_mid, r_mid * s0];
        let m1 = [r_mid * c1, y_mid, r_mid * s1];
        // Top cap
        v.extend_from_slice(&[crown_c, u1, u0]);
        // Upper collar band
        push_quad(&mut v, m1, m0, u0, u1);
        // Lower hanging spire tip
        v.extend_from_slice(&[tip, m0, m1]);
    }
    finish_soup(v)
}

/// Faceted octahedral forge/beacon lamp core centered at origin.
fn octa_beacon_mesh(r: f32, half_h: f32) -> Mesh {
    let segs = 8usize;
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

/// Single Mesh3d spawn helper (entity_policy: 1 Mesh3d site in stalactite_city_hub.rs).
fn spawn_part(
    commands: &mut Commands,
    mesh: Handle<Mesh>,
    mat: Handle<StandardMaterial>,
    tf: Transform,
    label: &'static str,
) {
    commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(mat),
        tf,
        StalactiteCityEntity,
        Name::new(label),
    ));
}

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
/// bottom and outward side walls. Used for the foundry deck, skirt and keel.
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
/// (cx, cz), lying at height y. Used for steel and cyan edge inlays.
fn polygon_band_mesh(poly: &[[f32; 2]], cx: f32, cz: f32, k: f32, y: f32) -> Mesh {
    let inner = scale_poly(poly, cx, cz, k);
    let n = poly.len();
    let mut v = Vec::with_capacity(n * 12);
    for i in 0..n {
        let j = (i + 1) % n;
        let (o0, o1, i0, i1) = (poly[i], poly[j], inner[i], inner[j]);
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

fn mat_solid(rgb: [f32; 3], metallic: f32, roughness: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(rgb[0], rgb[1], rgb[2]),
        metallic,
        perceptual_roughness: roughness,
        ..default()
    }
}

fn mat_glow(rgb: [f32; 3], emissive: LinearRgba, metallic: f32, roughness: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(rgb[0], rgb[1], rgb[2]),
        emissive,
        metallic,
        perceptual_roughness: roughness,
        ..default()
    }
}

struct StalactitePalette {
    deck: Handle<StandardMaterial>,
    slate: Handle<StandardMaterial>,
    gunmetal: Handle<StandardMaterial>,
    steel: Handle<StandardMaterial>,
    keel: Handle<StandardMaterial>,
    cyan: Handle<StandardMaterial>,
    amber_lamp: Handle<StandardMaterial>,
    amber_conduit: Handle<StandardMaterial>,
}

/// Flat rectangular inlay slab lying on the deck between y0 and y1.
fn spawn_inlay(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mat: Handle<StandardMaterial>,
    (sx, sz): (f32, f32),
    (x, z): (f32, f32),
    (y0, y1): (f32, f32),
    label: &'static str,
) {
    let mesh = meshes.add(slab_mesh(sx, y1 - y0, sz));
    spawn_part(
        commands,
        mesh,
        mat,
        Transform::from_xyz(x, (y0 + y1) * 0.5, z),
        label,
    );
}

fn spawn_stalactite_city_geometry(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    // Cydruid Hollows palette (STARTING_AREAS_GDD.md 1.3 & 5): machined dark
    // slate/obsidian, gunmetal and cool steel stonework, teal-cyan instrument
    // trim, warm amber forge/beacon lamps, indigo-violet dusk mood.
    let pal = StalactitePalette {
        deck: materials.add(mat_solid(STALACTITE_OBSIDIAN_DECK, 0.34, 0.46)),
        slate: materials.add(mat_solid(STALACTITE_DARK_SLATE, 0.26, 0.50)),
        gunmetal: materials.add(mat_solid(STALACTITE_GUNMETAL, 0.68, 0.38)),
        steel: materials.add(mat_solid(STALACTITE_STEEL_TRIM, 0.78, 0.32)),
        keel: materials.add(mat_solid(STALACTITE_KEEL_INDIGO, 0.30, 0.44)),
        cyan: materials.add(mat_glow(
            STALACTITE_CYAN_TRIM,
            LinearRgba::new(0.28, 1.35, 1.50, 1.0),
            0.35,
            0.24,
        )),
        amber_lamp: materials.add(mat_glow(
            STALACTITE_AMBER_LAMP,
            LinearRgba::new(3.2, 1.75, 0.42, 1.0),
            0.0,
            0.18,
        )),
        amber_conduit: materials.add(mat_glow(
            STALACTITE_AMBER_CONDUIT,
            LinearRgba::new(1.55, 0.85, 0.20, 1.0),
            0.45,
            0.28,
        )),
    };

    // 1. HUB-ARCH-STALACTITE-1: stepped cruciform / H-bridge industrial hollows
    // foundry deck suspended between anchored cavern stalactite piers.
    let outline = &STALACTITE_DECK_OUTLINE;
    let [scx, scz] = STALACTITE_DECK_SCALE_CENTER;
    let skirt_poly = scale_poly(outline, scx, scz, 1.035);
    let skirt = meshes.add(polygon_plate_mesh(&skirt_poly, -2.2, -0.34));
    spawn_part(commands, skirt, pal.slate.clone(), Transform::IDENTITY, "StalactiteHullSkirt");
    let keel_poly = scale_poly(outline, scx, scz, 0.84);
    let keel = meshes.add(polygon_plate_mesh(&keel_poly, -3.8, -2.15));
    spawn_part(commands, keel, pal.keel.clone(), Transform::IDENTITY, "StalactiteHullKeel");
    let deck = meshes.add(polygon_plate_mesh(outline, -0.34, 0.0));
    spawn_part(commands, deck, pal.deck.clone(), Transform::IDENTITY, "StalactiteFoundryDeck");

    // Cool steel edge inlay and cyan diagnostic seam tracing every deck facet.
    let edge_steel = meshes.add(polygon_band_mesh(outline, scx, scz, 0.978, 0.012));
    spawn_part(commands, edge_steel, pal.steel.clone(), Transform::IDENTITY, "StalactiteEdgeSteelInlay");
    let edge_seam = meshes.add(polygon_band_mesh(
        &scale_poly(outline, scx, scz, 0.958),
        scx,
        scz,
        0.982,
        0.018,
    ));
    spawn_part(commands, edge_seam, pal.cyan.clone(), Transform::IDENTITY, "StalactiteEdgeCyanSeam");

    // Stepped machined truss parapets along every deck edge: a lower gunmetal
    // step and an upper dark-slate rail with a steel cap line.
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
        if !stalactite_deck_contains(Vec2::new(mx + nx * 0.5, mz + nz * 0.5)) {
            nx = -nx;
            nz = -nz;
        }
        let step = meshes.add(slab_mesh(len - 0.5, 0.26, 0.95));
        spawn_part(
            commands,
            step,
            pal.gunmetal.clone(),
            Transform::from_xyz(mx + nx * 0.55, 0.13, mz + nz * 0.55)
                .with_rotation(Quat::from_rotation_y(yaw)),
            "StalactiteTrussParapetStep",
        );
        let rail = meshes.add(slab_mesh(len - 1.1, 0.50, 0.40));
        spawn_part(
            commands,
            rail,
            pal.slate.clone(),
            Transform::from_xyz(mx + nx * 0.36, 0.51, mz + nz * 0.36)
                .with_rotation(Quat::from_rotation_y(yaw)),
            "StalactiteTrussParapetRail",
        );
        let cap = meshes.add(slab_mesh(len - 1.1, 0.07, 0.48));
        spawn_part(
            commands,
            cap,
            pal.steel.clone(),
            Transform::from_xyz(mx + nx * 0.36, 0.79, mz + nz * 0.36)
                .with_rotation(Quat::from_rotation_y(yaw)),
            "StalactiteTrussParapetCap",
        );
    }

    // Recessed central spine-bridge: dark slate bridge deck with twin amber
    // diagnostic conduits and bolted steel expansion seams across it.
    spawn_inlay(commands, meshes, pal.slate.clone(), (3.0, 38.0), (0.0, -1.0), (0.006, 0.03), "StalactiteSpineBridgeDeck");
    for sx in [-1.15_f32, 1.15] {
        spawn_inlay(commands, meshes, pal.amber_conduit.clone(), (0.26, 37.0), (sx, -1.0), (0.03, 0.05), "StalactiteSpineAmberConduit");
    }
    for z in [-13.0_f32, -4.5, 4.5, 12.0] {
        spawn_inlay(commands, meshes, pal.steel.clone(), (6.4, 0.34), (0.0, z), (0.03, 0.055), "StalactiteSpineExpansionSeam");
        for bx in [-2.8_f32, -1.9, 1.9, 2.8] {
            spawn_inlay(commands, meshes, pal.gunmetal.clone(), (0.22, 0.22), (bx, z), (0.055, 0.075), "StalactiteSpineSeamBolt");
        }
    }
    // East-west foundry bridge channels linking the spine to both bays.
    spawn_inlay(commands, meshes, pal.slate.clone(), (42.0, 2.8), (0.0, 0.0), (0.006, 0.025), "StalactiteFoundryCrossBridge");
    for sz in [-1.05_f32, 1.05] {
        spawn_inlay(commands, meshes, pal.cyan.clone(), (40.0, 0.24), (0.0, sz), (0.025, 0.045), "StalactiteFoundryCrossCyanConduit");
    }

    // Stepped north Assembly Vault terrace and south lift-head gantry deck plates.
    spawn_inlay(commands, meshes, pal.gunmetal.clone(), (20.0, 0.5), (0.0, -17.1), (0.006, 0.06), "StalactiteAssemblyVaultStep");
    spawn_inlay(commands, meshes, pal.gunmetal.clone(), (18.0, 0.5), (0.0, 16.7), (0.006, 0.06), "StalactiteLiftHeadStep");

    // 2. Central Cydruid Relay / Heartwood Hollows Spire Centerpiece
    let core_plinth = meshes.add(frustum_mesh(3.1, 2.5, 0.9, 8));
    spawn_part(commands, core_plinth, pal.slate.clone(), Transform::from_xyz(0.0, 0.0, 0.0), "StalactiteCorePlinth");
    let core_collar = meshes.add(ring_mesh(2.15, 2.6, 0.24, 8));
    spawn_part(commands, core_collar, pal.steel.clone(), Transform::from_xyz(0.0, 0.9, 0.0), "StalactiteCoreSteelCollar");
    let core_shaft = meshes.add(frustum_mesh(1.15, 0.72, 4.4, 8));
    spawn_part(commands, core_shaft, pal.gunmetal.clone(), Transform::from_xyz(0.0, 0.9, 0.0), "StalactiteCoreShaft");
    let core_cyan_band = meshes.add(ring_mesh(0.88, 1.18, 0.28, 8));
    spawn_part(commands, core_cyan_band, pal.cyan.clone(), Transform::from_xyz(0.0, 2.8, 0.0), "StalactiteCoreCyanTelemetry");
    let core_beacon = meshes.add(octa_beacon_mesh(0.82, 1.15));
    spawn_part(commands, core_beacon, pal.amber_lamp.clone(), Transform::from_xyz(0.0, 5.9, 0.0), "StalactiteCoreAmberBeacon");

    // Suspended upside-down central Heartwood Hollows Stalactite Capstone overhead.
    let central_hanging_spire = meshes.add(inverted_stalactite_mesh(4.6, 9.2, 8));
    spawn_part(commands, central_hanging_spire, pal.slate.clone(), Transform::from_xyz(0.0, 17.6, 0.0), "StalactiteCentralInvertedCapstone");
    let central_hanging_steel = meshes.add(ring_mesh(3.2, 4.8, 0.55, 8));
    spawn_part(commands, central_hanging_steel, pal.steel.clone(), Transform::from_xyz(0.0, 16.8, 0.0), "StalactiteCapstoneSteelCrown");
    let central_hanging_amber = meshes.add(ring_mesh(1.9, 2.6, 0.35, 8));
    spawn_part(commands, central_hanging_amber, pal.amber_lamp.clone(), Transform::from_xyz(0.0, 13.0, 0.0), "StalactiteCapstoneAmberRing");
    let central_hanging_cyan = meshes.add(ring_mesh(0.95, 1.45, 0.26, 8));
    spawn_part(commands, central_hanging_cyan, pal.cyan.clone(), Transform::from_xyz(0.0, 10.6, 0.0), "StalactiteCapstoneCyanRing");

    // 3. Eight heavy industrial anchor piers with cavern stalactite anchors
    // overhead, plus machined truss beams linking neighbouring piers.
    let pier_mesh = meshes.add(frustum_mesh(1.25, 0.95, 11.2, 6));
    let pier_cap_mesh = meshes.add(ring_mesh(0.85, 1.35, 0.38, 6));
    let pier_lamp_mesh = meshes.add(octa_beacon_mesh(0.36, 0.58));
    let hanging_stalactite_mesh = meshes.add(inverted_stalactite_mesh(1.95, 6.8, 6));
    let hanging_steel_ring = meshes.add(ring_mesh(1.15, 1.85, 0.28, 6));
    let piers = STALACTITE_ANCHOR_PIER_SPOTS;
    for [px, pz] in piers {
        let inward = Vec2::new(-px, -pz).normalize_or_zero();
        spawn_part(commands, pier_mesh.clone(), pal.gunmetal.clone(), Transform::from_xyz(px, 0.0, pz), "StalactiteAnchorPier");
        spawn_part(commands, pier_cap_mesh.clone(), pal.steel.clone(), Transform::from_xyz(px, 4.2, pz), "StalactiteAnchorPierSteelCollar");
        spawn_part(
            commands,
            pier_lamp_mesh.clone(),
            pal.amber_lamp.clone(),
            Transform::from_xyz(px + inward.x * 1.6, 4.6, pz + inward.y * 1.6),
            "StalactiteAnchorPierAmberLamp",
        );
        // Cavern stalactite anchor suspended above the pier, shifted inward.
        let hx = px + inward.x * 3.2;
        let hz = pz + inward.y * 3.2;
        spawn_part(commands, hanging_stalactite_mesh.clone(), pal.slate.clone(), Transform::from_xyz(hx, 15.8, hz), "StalactiteSuspendedAnchorSpire");
        spawn_part(commands, hanging_steel_ring.clone(), pal.steel.clone(), Transform::from_xyz(hx, 14.4, hz), "StalactiteSuspendedAnchorCollar");
    }
    // Overhead truss beams: bay outer pairs, north terrace pair, south gantry
    // pair, and the four bay-to-spine corner links.
    let truss_links: [(usize, usize); 8] = [
        (0, 1),
        (2, 3),
        (4, 5),
        (6, 7),
        (0, 5),
        (2, 4),
        (1, 7),
        (3, 6),
    ];
    for (a, b) in truss_links {
        let [ax, az] = piers[a];
        let [bx, bz] = piers[b];
        let (dx, dz) = (bx - ax, bz - az);
        let len = (dx * dx + dz * dz).sqrt();
        let beam = meshes.add(slab_mesh(0.7, 0.8, len));
        let yaw = dx.atan2(dz);
        spawn_part(
            commands,
            beam,
            pal.gunmetal.clone(),
            Transform::from_xyz((ax + bx) * 0.5, 12.4, (az + bz) * 0.5)
                .with_rotation(Quat::from_rotation_y(yaw)),
            "StalactiteOverheadTrussBeam",
        );
        let strip = meshes.add(slab_mesh(0.22, 0.12, len - 1.0));
        spawn_part(
            commands,
            strip,
            pal.cyan.clone(),
            Transform::from_xyz((ax + bx) * 0.5, 11.95, (az + bz) * 0.5)
                .with_rotation(Quat::from_rotation_y(yaw)),
            "StalactiteOverheadTrussCyanStrip",
        );
    }

    // 4. South lift-head arrival / return pad (E return to Sanctuary)
    let [rx, rz] = RETURN_PAD_SPOT;
    let pad_base = meshes.add(slab_mesh(6.2, 0.24, 6.2));
    spawn_part(commands, pad_base, pal.gunmetal.clone(), Transform::from_xyz(rx, 0.12, rz), "StalactiteReturnPad");
    let pad_ring = meshes.add(ring_mesh(2.55, 2.95, 0.14, 8));
    spawn_part(commands, pad_ring, pal.amber_lamp.clone(), Transform::from_xyz(rx, 0.24, rz), "StalactiteReturnPadBeaconRing");
    let pad_cyan_inner = meshes.add(ring_mesh(1.5, 1.75, 0.08, 8));
    spawn_part(commands, pad_cyan_inner, pal.cyan.clone(), Transform::from_xyz(rx, 0.24, rz), "StalactiteReturnPadCyanRing");
    let pad_post = meshes.add(frustum_mesh(0.28, 0.22, 2.6, 6));
    let pad_post_lamp = meshes.add(octa_beacon_mesh(0.26, 0.36));
    for sx in [-3.4_f32, 3.4] {
        spawn_part(commands, pad_post.clone(), pal.steel.clone(), Transform::from_xyz(sx, 0.0, rz), "StalactiteReturnPadPylon");
        spawn_part(commands, pad_post_lamp.clone(), pal.amber_lamp.clone(), Transform::from_xyz(sx, 2.95, rz), "StalactiteReturnPadLamp");
    }

    // South lift-head docking gantry: four gunmetal posts, twin longitudinal
    // beams and a cross head-beam with amber lift lamps.
    let gantry_post = meshes.add(slab_mesh(0.7, 8.6, 0.7));
    let gantry_foot = meshes.add(slab_mesh(1.2, 0.4, 1.2));
    for [gx, gz] in STALACTITE_GANTRY_POST_SPOTS {
        spawn_part(commands, gantry_foot.clone(), pal.slate.clone(), Transform::from_xyz(gx, 0.2, gz), "StalactiteLiftGantryFoot");
        spawn_part(commands, gantry_post.clone(), pal.gunmetal.clone(), Transform::from_xyz(gx, 4.3, gz), "StalactiteLiftGantryPost");
    }
    let gantry_side = meshes.add(slab_mesh(0.6, 0.7, 4.6));
    for gx in [-5.2_f32, 5.2] {
        spawn_part(commands, gantry_side.clone(), pal.steel.clone(), Transform::from_xyz(gx, 8.6, 20.2), "StalactiteLiftGantrySideBeam");
    }
    let gantry_head = meshes.add(slab_mesh(11.6, 0.9, 0.8));
    spawn_part(commands, gantry_head, pal.gunmetal.clone(), Transform::from_xyz(0.0, 8.7, 21.8), "StalactiteLiftGantryHeadBeam");
    let gantry_lamp = meshes.add(octa_beacon_mesh(0.34, 0.5));
    for gx in [-2.6_f32, 2.6] {
        spawn_part(commands, gantry_lamp.clone(), pal.amber_lamp.clone(), Transform::from_xyz(gx, 8.0, 21.8), "StalactiteLiftGantryAmberLamp");
    }
    let lift_cable = meshes.add(slab_mesh(0.12, 5.6, 0.12));
    spawn_part(commands, lift_cable, pal.steel.clone(), Transform::from_xyz(0.0, 5.6, 21.8), "StalactiteLiftCable");

    // 5. Frame Steward dais (canon office, north-central spine terrace)
    let [dx0, dz0] = STEWARD_DAIS_SPOT;
    let dais_base = meshes.add(frustum_mesh(3.2, 2.8, 0.42, 8));
    spawn_part(commands, dais_base, pal.slate.clone(), Transform::from_xyz(dx0, 0.0, dz0), "StalactiteFrameStewardDais");
    let dais_trim = meshes.add(ring_mesh(2.55, 2.85, 0.12, 8));
    spawn_part(commands, dais_trim, pal.steel.clone(), Transform::from_xyz(dx0, 0.42, dz0), "StalactiteStewardDaisTrim");
    let stanchion = meshes.add(frustum_mesh(0.24, 0.18, 2.3, 6));
    for sx in [-2.6_f32, 2.6] {
        spawn_part(commands, stanchion.clone(), pal.gunmetal.clone(), Transform::from_xyz(sx, 0.0, dz0 - 0.8), "StalactiteStewardStanchion");
        spawn_part(commands, pad_post_lamp.clone(), pal.cyan.clone(), Transform::from_xyz(sx, 2.6, dz0 - 0.8), "StalactiteStewardTelemetryLamp");
    }

    // 6. North Hollows Descent Arch on the stepped Assembly Vault terrace
    let arch_pier = meshes.add(frustum_mesh(1.15, 0.92, 9.2, 6));
    for sx in [-4.6_f32, 4.6] {
        spawn_part(commands, arch_pier.clone(), pal.slate.clone(), Transform::from_xyz(sx, 0.0, -15.2), "StalactiteNorthArchPier");
        spawn_part(commands, pier_lamp_mesh.clone(), pal.amber_lamp.clone(), Transform::from_xyz(sx * 0.78, 5.4, -14.6), "StalactiteNorthArchLamp");
    }
    let arch_lintel = meshes.add(slab_mesh(11.6, 1.15, 1.9));
    spawn_part(commands, arch_lintel, pal.steel.clone(), Transform::from_xyz(0.0, 9.2, -15.2), "StalactiteNorthArchLintel");
    let north_hanging_center = meshes.add(inverted_stalactite_mesh(1.65, 5.4, 6));
    spawn_part(commands, north_hanging_center, pal.gunmetal.clone(), Transform::from_xyz(0.0, 14.8, -15.2), "StalactiteNorthHallSpire");
    // Assembly Vault machinery blocks flanking the arch.
    let vault_block = meshes.add(slab_mesh(3.2, 2.4, 2.6));
    let vault_strip = meshes.add(slab_mesh(2.6, 0.18, 0.18));
    for sx in [-6.0_f32, 6.0] {
        spawn_part(commands, vault_block.clone(), pal.gunmetal.clone(), Transform::from_xyz(sx, 1.2, -21.5), "StalactiteAssemblyVaultBlock");
        spawn_part(commands, vault_strip.clone(), pal.cyan.clone(), Transform::from_xyz(sx, 1.8, -20.15), "StalactiteAssemblyVaultCyanStrip");
    }

    // 7. West Frame-Forge and east Hollow Cartography in the cyber-foundry bays
    let forge_hearth = meshes.add(frustum_mesh(1.9, 1.55, 1.25, 6));
    spawn_part(commands, forge_hearth, pal.gunmetal.clone(), Transform::from_xyz(-17.5, 0.0, 0.0), "StalactiteWestFrameForgeHearth");
    let forge_glow = meshes.add(ring_mesh(0.8, 1.45, 0.26, 6));
    spawn_part(commands, forge_glow, pal.amber_lamp.clone(), Transform::from_xyz(-17.5, 1.25, 0.0), "StalactiteWestForgeEmberRing");
    let forge_hood = meshes.add(inverted_stalactite_mesh(2.2, 4.4, 6));
    spawn_part(commands, forge_hood, pal.steel.clone(), Transform::from_xyz(-17.5, 9.2, 0.0), "StalactiteWestForgeHangingHood");
    // Foundry machinery banks along the bay's north and south inner edges.
    let bank = meshes.add(slab_mesh(7.0, 1.6, 1.8));
    let bank_strip = meshes.add(slab_mesh(6.2, 0.16, 0.16));
    for sz in [-11.0_f32, 11.0] {
        spawn_part(commands, bank.clone(), pal.slate.clone(), Transform::from_xyz(-18.0, 0.8, sz), "StalactiteWestFoundryBank");
        spawn_part(commands, bank_strip.clone(), pal.amber_conduit.clone(), Transform::from_xyz(-18.0, 1.62, sz), "StalactiteWestFoundryBankAmberStrip");
    }

    let carto_base = meshes.add(frustum_mesh(1.8, 1.45, 1.15, 8));
    spawn_part(commands, carto_base, pal.slate.clone(), Transform::from_xyz(17.5, 0.0, 0.0), "StalactiteEastCartographyConsole");
    let carto_globe = meshes.add(octa_beacon_mesh(0.68, 0.92));
    spawn_part(commands, carto_globe, pal.cyan.clone(), Transform::from_xyz(17.5, 2.3, 0.0), "StalactiteEastCartographyCore");
    let carto_spire = meshes.add(inverted_stalactite_mesh(1.75, 4.2, 8));
    spawn_part(commands, carto_spire, pal.gunmetal.clone(), Transform::from_xyz(17.5, 9.2, 0.0), "StalactiteEastHangingSpire");
    for sz in [-11.0_f32, 11.0] {
        spawn_part(commands, bank.clone(), pal.slate.clone(), Transform::from_xyz(18.0, 0.8, sz), "StalactiteEastFoundryBank");
        spawn_part(commands, bank_strip.clone(), pal.cyan.clone(), Transform::from_xyz(18.0, 1.62, sz), "StalactiteEastFoundryBankCyanStrip");
    }

    // 8. Cool indigo-violet cavern dusk lighting. Warm amber stays on the
    // emissive conduit strips, beacon finials and the return-pad ring only,
    // so no warm light floods the slate deck inside shadow zones.
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(0.76, 0.78, 0.98),
            illuminance: 10_000.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(14.0, 22.0, 12.0).looking_at(Vec3::ZERO, Vec3::Y),
        StalactiteCityEntity,
        Name::new("StalactiteDuskKeyLight"),
    ));
    commands.spawn((
        PointLight {
            color: Color::srgb(0.42, 0.80, 0.98),
            intensity: 480_000.0,
            range: 30.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(0.0, 6.2, 0.0),
        StalactiteCityEntity,
        Name::new("StalactiteCoreCyanLight"),
    ));
    commands.spawn((
        PointLight {
            color: Color::srgb(0.68, 0.78, 1.00),
            intensity: 260_000.0,
            range: 18.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(rx, 3.8, rz),
        StalactiteCityEntity,
        Name::new("StalactiteReturnPadLight"),
    ));
}

fn sync_stalactite_city_hub(
    mut commands: Commands,
    travel: Option<Res<HexTravelState>>,
    existing: Query<Entity, With<StalactiteCityEntity>>,
    mut presence: Option<ResMut<SoftPresence>>,
    mut visit: ResMut<StalactiteCityVisitState>,
    mut meshes: Option<ResMut<Assets<Mesh>>>,
    mut materials: Option<ResMut<Assets<StandardMaterial>>>,
) {
    let here = travel
        .as_deref()
        .is_some_and(|t| t.current == PlaceId::StalactiteCity);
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
            p.position = STALACTITE_SPAWN_POS;
            p.velocity = Vec3::ZERO;
        }
    }

    if !existing.is_empty() {
        return;
    }
    let (Some(mut meshes), Some(mut materials)) = (meshes.take(), materials.take()) else {
        return;
    };
    spawn_stalactite_city_geometry(&mut commands, &mut meshes, &mut materials);
}

/// World Y of the shared climate ground plane (climate_plane.rs spawns
/// ClimateGround at y = 0). The foundry deck top also lies at y = 0, so the
/// two coplanar surfaces would fight and draw striped bands across the deck.
const CLIMATE_GROUND_Y: f32 = 0.0;
/// World Y the climate ground plane is lowered to while the player is in
/// Stalactite City: below the dark-slate hull skirt top (-0.34) and above the
/// indigo keel top (-2.15), so the stepped hull and the foundry perimeter
/// read crisply. The plane stays visible and covers the sky dome below the
/// horizon. Its Stalactite City colour is a deep indigo slate
/// (climate_plane.rs), so the hollows floor outside the parapets is not
/// beige. The same drop as The Well and TAUN keeps hub hops stable.
const STALACTITE_GROUND_DROP_Y: f32 = -0.60;

/// Lowers the shared climate ground plane under Stalactite City while the
/// player is there, and restores it on leaving. While The Well or TAUN is
/// current, that hub's own ground sync owns the plane.
fn sync_stalactite_ground_plane(
    travel: Option<Res<HexTravelState>>,
    mut grounds: Query<(&Name, &mut Transform)>,
) {
    let current = travel.as_deref().map(|t| t.current);
    let here = current == Some(PlaceId::StalactiteCity);
    for (name, mut tf) in &mut grounds {
        if name.as_str() != "ClimateGround" {
            continue;
        }
        let want = if here {
            STALACTITE_GROUND_DROP_Y
        } else if current != Some(PlaceId::TheWell)
            && current != Some(PlaceId::Taun)
            && (tf.translation.y - STALACTITE_GROUND_DROP_Y).abs() < 1e-4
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

/// Hides the shared +/-28 m plate-edge yard fence (PlateEdge, spawned by
/// climate_plane.rs) while the player is in Stalactite City. The square yard
/// fence would otherwise cut across the cantilevered foundry bays and float
/// beside the deck. Restores Visibility::Visible on leaving, which is the
/// visibility the fence is spawned with. While TAUN is current, TAUN's own
/// plate-edge sync keeps the fence hidden.
fn sync_stalactite_plate_edge(
    travel: Option<Res<HexTravelState>>,
    mut edges: Query<(&Name, &mut Visibility)>,
) {
    let current = travel.as_deref().map(|t| t.current);
    let here = current == Some(PlaceId::StalactiteCity);
    for (name, mut vis) in &mut edges {
        if name.as_str() != "PlateEdge" {
            continue;
        }
        let want = if here {
            Visibility::Hidden
        } else if current == Some(PlaceId::Taun) {
            continue;
        } else {
            Visibility::Visible
        };
        if *vis != want {
            *vis = want;
        }
    }
}

type StalactiteTravelerFilter = (
    With<crate::local_human_sim::PracticeTraveler>,
    Without<crate::mercy_harvest_nodes::MercyHarvestNode>,
    Without<crate::world_props::GlowShrinePedestal>,
);

/// Hide Sanctuary wild nodes, glow shrines, and practice travelers while
/// Stalactite City is current. Restore only when leaving every hub that hides
/// them, so hops between The Well, TAUN, TBS, and Stalactite City never flash
/// Sanctuary scenery.
fn hide_sanctuary_scenery_in_stalactite_city(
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
    mut travelers: Query<&mut Visibility, StalactiteTravelerFilter>,
) {
    let current = travel.as_deref().map(|t| t.current);
    let here = current == Some(PlaceId::StalactiteCity);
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
    mut visit: ResMut<StalactiteCityVisitState>,
) {
    let here = travel
        .as_deref()
        .is_some_and(|t| t.current == PlaceId::StalactiteCity);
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
    mut visit: ResMut<StalactiteCityVisitState>,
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
    if travel.current != PlaceId::StalactiteCity {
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
    use shared::hex_travel::{ALL_PLACES, LOCAL_HEXES, ORBITAL_HUBS};

    fn test_app(initial_place: PlaceId) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .insert_resource(HexTravelState {
                current: initial_place,
            })
            .insert_resource(SoftPresence::default())
            .insert_resource(PlayerInput::default())
            .add_plugins(StalactiteCityHubPlugin);
        app
    }

    #[test]
    fn hsc1_place_id_stalactite_city_serde_and_canon_invariants() {
        assert_eq!(ALL_PLACES.len(), 7);
        assert_eq!(ALL_PLACES[6], PlaceId::StalactiteCity);
        assert_eq!(LOCAL_HEXES, [PlaceId::Sanctuary, PlaceId::Heartwood, PlaceId::Depths]);
        assert_eq!(ORBITAL_HUBS, [PlaceId::Taun, PlaceId::BroodSpire]);
        assert!(!PlaceId::StalactiteCity.is_orbital());
        assert!(!PlaceId::StalactiteCity.is_earth_local_hex());
        assert_eq!(PlaceId::StalactiteCity.as_str(), "stalactite_city");
        assert_eq!(PlaceId::StalactiteCity.display_name(), "Stalactite City");
        assert_eq!(PlaceId::parse("stalactite_city"), Some(PlaceId::StalactiteCity));
        assert_eq!(PlaceId::parse("stalactite-city"), Some(PlaceId::StalactiteCity));

        let encoded = serde_json::to_string(&PlaceId::StalactiteCity).expect("serialize");
        assert_eq!(encoded, "\"stalactite_city\"");
        let decoded: PlaceId = serde_json::from_str(&encoded).expect("deserialize");
        assert_eq!(decoded, PlaceId::StalactiteCity);

        assert_eq!(dress_realm_for_place(PlaceId::StalactiteCity), Some(8));
        assert_eq!(dress_token_for_place(PlaceId::StalactiteCity), "Stalactite City");
        assert_eq!(ARRIVAL_LINE, "Cydruids of Heartwood");
        assert!(!ARRIVAL_LINE.to_ascii_lowercase().contains("conclave"));
        assert!(!ARRIVAL_LINE.to_ascii_lowercase().contains("harmony"));
    }

    #[test]
    fn hsc1_spawns_on_enter_and_despawns_cleanly_on_exit() {
        let mut app = test_app(PlaceId::Sanctuary);
        app.update();
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<StalactiteCityEntity>>()
                .iter(app.world())
                .count(),
            0
        );

        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::StalactiteCity;
        app.update();

        let spawned = app
            .world_mut()
            .query_filtered::<Entity, With<StalactiteCityEntity>>()
            .iter(app.world())
            .count();
        assert!(spawned >= 40, "expected full sculpted Stalactite City geometry, got {spawned}");
        assert_eq!(app.world().resource::<SoftPresence>().position, STALACTITE_SPAWN_POS);
        assert!(app.world().resource::<StalactiteCityVisitState>().active);

        // Exit back to Sanctuary: every StalactiteCityEntity despawns cleanly.
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary;
        app.update();
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<StalactiteCityEntity>>()
                .iter(app.world())
                .count(),
            0
        );
        assert!(!app.world().resource::<StalactiteCityVisitState>().active);
    }

    #[test]
    fn hsc1_collision_solids_and_return_pad_teleport() {
        let solids: Vec<(Vec2, f32)> = stalactite_city_solids().collect();
        assert!(solids.len() >= 10);
        let live: Vec<(Vec2, f32)> = crate::collide::prop_solids(Some(PlaceId::StalactiteCity), Some(8)).collect();
        assert!(live.iter().any(|(p, _)| (p.x - CORE_CENTER[0]).abs() < 0.01 && (p.y - CORE_CENTER[1]).abs() < 0.01));

        assert!(near_return_pad(STALACTITE_SPAWN_POS.x, STALACTITE_SPAWN_POS.z));
        assert!(!near_return_pad(CORE_CENTER[0], CORE_CENTER[1]));

        let mut app = test_app(PlaceId::StalactiteCity);
        app.update();
        assert!(app.world().resource::<StalactiteCityVisitState>().near_return_pad);

        app.world_mut().resource_mut::<PlayerInput>().interact = true;
        app.update();
        assert_eq!(app.world().resource::<HexTravelState>().current, PlaceId::Sanctuary);
    }

    #[test]
    fn hsc1_world_map_pin_and_fog_isolation() {
        assert!(WORLD_MAP_HUB_PINS.contains(&PlaceId::StalactiteCity));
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
                current: PlaceId::StalactiteCity,
            })
            .insert_resource(SoftPresence {
                position: STALACTITE_SPAWN_POS,
                ..Default::default()
            })
            .add_plugins(crate::map_minimap::MapMinimapPlugin);
        app.update();
        assert_eq!(
            app.world().resource::<WorldMapFog>().revealed_count(),
            0,
            "Sanctuary fog must stay isolated when walking in Stalactite City"
        );
    }

    #[test]
    fn hsc1_hides_sanctuary_scenery_and_guards_all_four_capital_hubs() {
        for hub in [
            PlaceId::TheWell,
            PlaceId::Taun,
            PlaceId::BroodSpire,
            PlaceId::StalactiteCity,
        ] {
            assert!(hides_sanctuary_scenery(hub));
            assert!(crate::taun_hub::hides_sanctuary_scenery(hub));
            assert!(crate::brood_spire_hub::hides_sanctuary_scenery(hub));
        }
        for local in LOCAL_HEXES {
            assert!(!hides_sanctuary_scenery(local));
        }

        let mut app = test_app(PlaceId::Sanctuary);
        app.add_plugins((
            crate::the_well_hub::TheWellHubPlugin,
            crate::taun_hub::TaunHubPlugin,
            crate::brood_spire_hub::BroodSpireHubPlugin,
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
            .spawn((crate::world_props::GlowShrinePedestal, Visibility::Inherited))
            .id();
        let traveler = app
            .world_mut()
            .spawn((
                crate::local_human_sim::PracticeTraveler::for_test(),
                Visibility::Inherited,
            ))
            .id();

        // Enter Stalactite City -> all three Sanctuary markers hidden.
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::StalactiteCity;
        app.update();
        for e in [node, shrine, traveler] {
            assert_eq!(*app.world().get::<Visibility>(e).unwrap(), Visibility::Hidden);
        }

        // Hop directly to The Well -> must stay hidden (zero flash).
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::TheWell;
        app.update();
        for e in [node, shrine, traveler] {
            assert_eq!(*app.world().get::<Visibility>(e).unwrap(), Visibility::Hidden);
        }

        // Re-enter Stalactite City then return to Sanctuary -> restored cleanly.
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::StalactiteCity;
        app.update();
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary;
        app.update();
        for e in [node, shrine, traveler] {
            assert_eq!(*app.world().get::<Visibility>(e).unwrap(), Visibility::Inherited);
        }
    }

    #[test]
    fn hsc1_zero_foliage_veins_belts_and_no_sanctuary_terrace() {
        assert!(vein_spots(PlaceId::StalactiteCity).is_empty());
        assert!(belts_for(PlaceId::StalactiteCity).next().is_none());
        assert!(!terrace_shown(dress_realm_for_place(PlaceId::StalactiteCity)));

        let mut app = test_app(PlaceId::StalactiteCity);
        app.update();
        let banned = ["bark", "vine", "foliage", "grass", "tree", "shrub", "leaf", "conclave"];
        for name in app
            .world_mut()
            .query_filtered::<&Name, With<StalactiteCityEntity>>()
            .iter(app.world())
        {
            let lower = name.as_str().to_ascii_lowercase();
            for word in banned {
                assert!(
                    !lower.contains(word),
                    "C0 law violation: entity {} contains banned word {}",
                    name.as_str(),
                    word
                );
            }
        }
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
                crate::map_minimap::WorldHubPinBtn(PlaceId::StalactiteCity),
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
    fn hsc1_world_map_stalactite_click_respects_settled_book_and_bind() {
        let (mut app, pin) = hub_click_app(false, true, true);
        press_hub(&mut app, pin, PlaceId::StalactiteCity);
        assert_eq!(app.world().resource::<HexTravelState>().current, PlaceId::Sanctuary);

        let (mut app, pin) = hub_click_app(true, false, true);
        press_hub(&mut app, pin, PlaceId::StalactiteCity);
        assert_eq!(app.world().resource::<HexTravelState>().current, PlaceId::Sanctuary);

        let (mut app, pin) = hub_click_app(true, true, false);
        press_hub(&mut app, pin, PlaceId::StalactiteCity);
        assert_eq!(app.world().resource::<HexTravelState>().current, PlaceId::Sanctuary);

        let (mut app, pin) = hub_click_app(true, true, true);
        press_hub(&mut app, pin, PlaceId::StalactiteCity);
        assert_eq!(app.world().resource::<HexTravelState>().current, PlaceId::StalactiteCity);
        assert_eq!(
            app.world().resource::<crate::map_minimap::MapState>().place,
            PlaceId::StalactiteCity
        );
    }

    #[test]
    fn hsc1_suppresses_sanctuary_care_prompt_and_node_tracking_in_stalactite_and_well() {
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
                position: STALACTITE_SPAWN_POS,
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
                Transform::from_translation(STALACTITE_SPAWN_POS),
                Visibility::Visible,
            ))
            .id();

        let prompt_vis = |app: &mut App| {
            let mut q = app
                .world_mut()
                .query_filtered::<&Visibility, With<WorldCarePromptRoot>>();
            *q.single(app.world()).unwrap()
        };

        // In Sanctuary: node tracked and care prompt visible.
        app.update();
        let nearby = app.world().resource::<NearbyMercyNode>();
        assert_eq!(nearby.entity, Some(node));
        assert!(nearby.in_range);
        assert!(nearby.nodes_exist);
        assert_eq!(prompt_vis(&mut app), Visibility::Visible);

        // In StalactiteCity: nearby node suppressed, care prompt hidden.
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::StalactiteCity;
        app.update();
        let nearby = app.world().resource::<NearbyMercyNode>();
        assert_eq!(nearby.entity, None);
        assert!(!nearby.in_range);
        assert!(!nearby.nodes_exist);
        assert_eq!(prompt_vis(&mut app), Visibility::Hidden);

        // In TheWell: nearby node also suppressed, care prompt hidden.
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::TheWell;
        app.update();
        let nearby = app.world().resource::<NearbyMercyNode>();
        assert_eq!(nearby.entity, None);
        assert!(!nearby.in_range);
        assert!(!nearby.nodes_exist);
        assert_eq!(prompt_vis(&mut app), Visibility::Hidden);

        // Round-trip back to Sanctuary: node tracking & care prompt resume cleanly.
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary;
        app.update();
        let nearby = app.world().resource::<NearbyMercyNode>();
        assert_eq!(nearby.entity, Some(node));
        assert!(nearby.in_range);
        assert_eq!(prompt_vis(&mut app), Visibility::Visible);
    }

    #[test]
    fn stalactite_arch_deck_footprint_is_stepped_foundry_h_bridge_not_circular() {
        let [cx, cz] = STALACTITE_DECK_SCALE_CENTER;
        let radii: Vec<f32> = STALACTITE_DECK_OUTLINE
            .iter()
            .map(|&[x, z]| ((x - cx) * (x - cx) + (z - cz) * (z - cz)).sqrt())
            .collect();
        let min = radii.iter().copied().fold(f32::INFINITY, f32::min);
        let max = radii.iter().copied().fold(0.0, f32::max);
        assert!(max - min > 8.0, "outline radii vary {min}..{max}");
        // East and west cantilevered foundry bays, north Assembly Vault, south lift head.
        for (x, z) in [(24.0, 0.0), (-24.0, 0.0), (0.0, -24.0), (0.0, 22.5), (0.0, 14.5)] {
            assert!(stalactite_deck_contains(Vec2::new(x, z)), "foundry deck lobe ({x}, {z})");
        }
        // Recessed notches beside the spine, north of the bays and south of them.
        for (x, z) in [
            (17.0, -20.0),
            (-17.0, -20.0),
            (17.0, 19.0),
            (-17.0, 19.0),
            (12.0, -15.8),
            (-12.0, 15.8),
        ] {
            assert!(
                !stalactite_deck_contains(Vec2::new(x, z)),
                "spine notch ({x}, {z}) should be cut in"
            );
        }
        // Old octagonal plate corners and far points are outside the new deck.
        for (x, z) in [(20.0, 20.0), (-20.0, 20.0), (20.0, -20.0), (-20.0, -20.0), (0.0, 27.0), (27.5, 0.0)] {
            assert!(!stalactite_deck_contains(Vec2::new(x, z)), "({x}, {z}) should be off the foundry deck");
        }
        let tris = triangulate(&STALACTITE_DECK_OUTLINE);
        assert_eq!(tris.len(), STALACTITE_DECK_OUTLINE.len() - 2, "deck triangulates fully");
    }

    #[test]
    fn stalactite_arch_spawn_pad_steward_and_quest_nodes_are_walkable() {
        assert!(stalactite_deck_walkable(Vec2::new(STALACTITE_SPAWN_POS.x, STALACTITE_SPAWN_POS.z), 1.0));
        assert!(stalactite_deck_walkable(Vec2::from_array(RETURN_PAD_SPOT), 1.0));
        assert!(stalactite_deck_walkable(Vec2::from_array(STEWARD_DAIS_SPOT), 1.0));
        assert!(stalactite_deck_contains(Vec2::from_array(CORE_CENTER)));
        for (i, &[x, z]) in crate::quest_stalactite::STATION_SPOTS.iter().enumerate() {
            assert!(stalactite_deck_walkable(Vec2::new(x, z), 1.0), "conduit station {i} off deck");
            assert!(point_clear_of_solids(x, z, 0.7), "conduit station {i} in a solid");
        }
        // Straight walk from the south lift-head spawn north along the spine bridge.
        for step in 0..=80 {
            let z = 22.5 - step as f32 * 0.58;
            assert!(stalactite_deck_walkable(Vec2::new(0.0, z), 0.5), "spine off deck at z={z}");
        }
        // Walk out into both cantilevered foundry bays.
        for step in 0..=23 {
            let x = step as f32;
            assert!(stalactite_deck_contains(Vec2::new(x, 0.0)), "east bay at x={x}");
            assert!(stalactite_deck_contains(Vec2::new(-x, 0.0)), "west bay at x={x}");
        }
        // Spawn sightline north stays free of solids.
        for step in 0..=16 {
            let z = 14.5 - step as f32 * 0.68;
            assert!(point_clear_of_solids(0.0, z, 0.55), "sightline blocked at z={z}");
        }
    }

    #[test]
    fn stalactite_arch_every_solid_and_decorative_pier_inside_foundry_deck() {
        for (c, r) in stalactite_city_solids() {
            assert!(stalactite_deck_contains(c), "{c:?} center off deck");
            assert!(
                stalactite_deck_edge_distance(c) >= r,
                "{c:?} r={r} footprint overhangs the foundry deck"
            );
        }
        for [x, z] in STALACTITE_ANCHOR_PIER_SPOTS {
            let p = Vec2::new(x, z);
            assert!(stalactite_deck_contains(p), "anchor pier ({x}, {z}) off deck");
            assert!(stalactite_deck_edge_distance(p) >= 1.25, "anchor pier ({x}, {z}) base over edge");
            // Suspended cavern stalactite anchor hangs inward over the deck.
            let inward = Vec2::new(-x, -z).normalize_or_zero();
            let h = p + inward * 3.2;
            assert!(stalactite_deck_contains(h), "suspended anchor over ({x}, {z}) off deck");
        }
        for [x, z] in STALACTITE_GANTRY_POST_SPOTS {
            assert!(stalactite_deck_walkable(Vec2::new(x, z), 0.6), "gantry post ({x}, {z}) off deck");
        }
        for [x, z] in STALACTITE_PAD_DECOR_SPOTS {
            assert!(stalactite_deck_walkable(Vec2::new(x, z), 0.3), "decor ({x}, {z}) off deck");
        }
        // North arch piers, assembly vault blocks and foundry machinery banks.
        for (x, z) in [
            (-4.6, -15.2),
            (4.6, -15.2),
            (-6.0, -21.5),
            (6.0, -21.5),
            (-18.0, -11.0),
            (-18.0, 11.0),
            (18.0, -11.0),
            (18.0, 11.0),
        ] {
            assert!(stalactite_deck_walkable(Vec2::new(x, z), 0.9), "decor ({x}, {z}) off deck");
        }
    }

    #[test]
    fn stalactite_arch_minimap_renders_stepped_foundry_silhouette() {
        use crate::map_minimap::charted_floor_color;
        let void = charted_floor_color(PlaceId::StalactiteCity, 60.0, 60.0);
        for (x, z) in [(17.0, -20.0), (-17.0, 19.0), (20.0, 20.0), (-20.0, -20.0), (0.0, 27.0)] {
            assert_eq!(charted_floor_color(PlaceId::StalactiteCity, x, z), void, "({x}, {z}) off deck is void");
        }
        for (x, z) in [(24.0, 0.0), (-24.0, 0.0), (0.0, -24.0), (0.0, 22.5)] {
            assert_ne!(charted_floor_color(PlaceId::StalactiteCity, x, z), void, "({x}, {z}) on the foundry deck");
        }
        // The drawn silhouette matches the 3D deck outline cell by cell.
        for i in -40..=40 {
            for j in -40..=40 {
                let (x, z) = (i as f32 + 0.5, j as f32 + 0.5);
                let drawn = charted_floor_color(PlaceId::StalactiteCity, x, z) != void;
                assert_eq!(drawn, stalactite_deck_contains(Vec2::new(x, z)), "minimap vs deck at ({x}, {z})");
            }
        }
    }

    #[test]
    fn stalactite_arch_minimap_colours_including_return_pad_are_not_brown_beige() {
        use crate::climate_plane::is_brown_beige_family;
        use crate::map_minimap::charted_floor_color;
        // South return pad fill and its cyan inner ring.
        let [rx, rz] = RETURN_PAD_SPOT;
        for (dx, dz) in [(0.0, 0.0), (1.0, 0.0), (0.0, 2.4), (-2.6, 0.0), (1.62, 0.0), (0.0, -1.62)] {
            let c = charted_floor_color(PlaceId::StalactiteCity, rx + dx, rz + dz).unwrap();
            assert!(!is_brown_beige_family(c), "return pad minimap colour {c:?} at ({dx}, {dz})");
        }
        assert_eq!(
            charted_floor_color(PlaceId::StalactiteCity, rx + 2.4, rz),
            Some(Color::srgb(0.32, 0.35, 0.42)),
            "return pad fill is the gunmetal 3D pad base"
        );
        // Every colour the Stalactite City minimap draws, sampled on a fine grid.
        let mut seen = 0;
        let mut i = -320;
        while i <= 320 {
            let mut j = -320;
            while j <= 320 {
                let (x, z) = (i as f32 * 0.1, j as f32 * 0.1);
                let c = charted_floor_color(PlaceId::StalactiteCity, x, z).unwrap();
                assert!(!is_brown_beige_family(c), "minimap colour {c:?} at ({x}, {z})");
                seen += 1;
                j += 1;
            }
            i += 1;
        }
        assert!(seen > 400_000);
        // The old tan iron/amber return-pad mix is gone from the renderer.
        let src = include_str!("map_minimap.rs");
        let old_mix = concat!("hub_mix(STALACTITE_IRON, ", "STALACTITE_AMBER, 0.45)");
        assert!(!src.contains(old_mix), "tan return-pad mix is gone");
    }

    #[test]
    fn stalactite_arch_palette_has_no_brown_beige_and_source_is_ascii() {
        for c in STALACTITE_PALETTE {
            assert!(
                !crate::climate_plane::is_brown_beige_family(Color::srgb(c[0], c[1], c[2])),
                "{c:?} is brown/beige"
            );
        }
        // The old warm brown/bronze fence colour is gone from realm 8.
        assert_ne!(
            crate::climate_plane::stalactite_fence_colour().to_srgba(),
            Color::srgb(0.76, 0.56, 0.30).to_srgba()
        );
        for src in [
            include_str!("stalactite_city_hub.rs"),
            include_str!("map_minimap.rs"),
        ] {
            assert!(src.is_ascii());
            let allow = concat!("#[", "allow(");
            assert!(!src.contains(allow), "allow attribute present");
        }
        // Deck lights are cool cavern cyan / indigo-white, never warm amber.
        let src = include_str!("stalactite_city_hub.rs");
        assert!(src.contains("color: Color::srgb(0.42, 0.80, 0.98)"));
        assert!(src.contains("color: Color::srgb(0.68, 0.78, 1.00)"));
        let warm_core = concat!("color: Color::srgb(0.98, ", "0.68, 0.28)");
        let warm_pad = concat!("color: Color::srgb(0.96, ", "0.64, 0.24)");
        assert!(!src.contains(warm_core), "warm amber core light is gone");
        assert!(!src.contains(warm_pad), "warm amber pad light is gone");
        assert_eq!(ARRIVAL_LINE, "Cydruids of Heartwood");
        assert!(vein_spots(PlaceId::StalactiteCity).is_empty());
        assert!(belts_for(PlaceId::StalactiteCity).next().is_none());
    }

    #[test]
    fn stalactite_arch_climate_ground_stone_and_fence_are_not_brown_beige() {
        for (name, c) in [
            ("ground", crate::climate_plane::stalactite_ground_colour()),
            ("stone", crate::climate_plane::stalactite_stone_colour()),
            ("fence", crate::climate_plane::stalactite_fence_colour()),
        ] {
            assert!(
                !crate::climate_plane::is_brown_beige_family(c),
                "Stalactite City {name} {:?} is brown/beige",
                c.to_srgba()
            );
        }
        let fence = crate::climate_plane::stalactite_fence_colour().to_srgba();
        assert!(fence.blue > fence.red, "Stalactite City fence is not cool");
        assert_ne!(
            crate::climate_plane::stalactite_fence_colour().to_srgba(),
            Color::srgb(0.76, 0.56, 0.30).to_srgba()
        );
    }

    #[test]
    fn stalactite_arch_ground_plane_lowers_in_stalactite_and_restores_on_exit() {
        let mut app = test_app(PlaceId::Sanctuary);
        app.add_plugins((
            crate::the_well_hub::TheWellHubPlugin,
            crate::taun_hub::TaunHubPlugin,
        ));
        let ground = app
            .world_mut()
            .spawn((Name::new("ClimateGround"), Transform::from_xyz(0.0, 0.0, 0.0)))
            .id();
        app.update();
        assert_eq!(app.world().get::<Transform>(ground).unwrap().translation.y, 0.0);
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::StalactiteCity;
        app.update();
        app.update();
        assert_eq!(
            app.world().get::<Transform>(ground).unwrap().translation.y,
            STALACTITE_GROUND_DROP_Y
        );
        for hop in [PlaceId::TheWell, PlaceId::Taun] {
            app.world_mut().resource_mut::<HexTravelState>().current = hop;
            app.update();
            app.update();
            assert_eq!(
                app.world().get::<Transform>(ground).unwrap().translation.y,
                STALACTITE_GROUND_DROP_Y,
                "hop to {hop:?} keeps the shared lowered height"
            );
            app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::StalactiteCity;
            app.update();
            app.update();
            assert_eq!(
                app.world().get::<Transform>(ground).unwrap().translation.y,
                STALACTITE_GROUND_DROP_Y
            );
        }
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary;
        app.update();
        app.update();
        assert_eq!(app.world().get::<Transform>(ground).unwrap().translation.y, 0.0);
    }

    #[test]
    fn stalactite_arch_plate_edge_fence_hides_in_stalactite_and_restores_on_exit() {
        let mut app = test_app(PlaceId::Sanctuary);
        app.add_plugins((
            crate::the_well_hub::TheWellHubPlugin,
            crate::taun_hub::TaunHubPlugin,
        ));
        let edge = app
            .world_mut()
            .spawn((Name::new("PlateEdge"), Visibility::Visible))
            .id();
        let other = app
            .world_mut()
            .spawn((Name::new("ClimateGround"), Visibility::Visible))
            .id();
        app.update();
        assert_eq!(*app.world().get::<Visibility>(edge).unwrap(), Visibility::Visible);
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::StalactiteCity;
        app.update();
        app.update();
        assert_eq!(*app.world().get::<Visibility>(edge).unwrap(), Visibility::Hidden);
        assert_eq!(*app.world().get::<Visibility>(other).unwrap(), Visibility::Visible);
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::TheWell;
        app.update();
        app.update();
        assert_eq!(*app.world().get::<Visibility>(edge).unwrap(), Visibility::Visible);
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::StalactiteCity;
        app.update();
        app.update();
        assert_eq!(*app.world().get::<Visibility>(edge).unwrap(), Visibility::Hidden);
        // Hop to TAUN: TAUN keeps the fence hidden.
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Taun;
        app.update();
        app.update();
        assert_eq!(*app.world().get::<Visibility>(edge).unwrap(), Visibility::Hidden);
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::StalactiteCity;
        app.update();
        app.update();
        assert_eq!(*app.world().get::<Visibility>(edge).unwrap(), Visibility::Hidden);
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary;
        app.update();
        app.update();
        assert_eq!(*app.world().get::<Visibility>(edge).unwrap(), Visibility::Visible);
    }
}



