//! HUB-TAUN-1: TAUN, The Auroral Unification Nexus, Quellorian orbital
//! mothership capital hub.
//!
//! Hand-made, walkable Peace orbital hub for PlaceId::Taun, grounded in
//! Powrush Lore Canon:
//! - docs/PROCGEN_DESIGN.md section 3a (orbital hub towns; look follows
//!   docs/CODEX_ART_PROMPTS.md section 2: "a compact pale-gold disc, violet
//!   light only in the seams" under the VP-TARGET-0 override).
//! - HUB-ARCH-TAUN-1 (Sherif t3681u / t3682u): the circular floor plate is
//!   replaced by a non-circular Quellorian auroral orbital trident deck
//!   (TAUN_DECK_OUTLINE): wide north astrolabe observation prow, twin swept
//!   lateral unification wings, recessed docking-bay notches and a slender
//!   south arrival docking finger.
//! - docs/AURORAL_NEXUS.md section 5 (central Resonance Nexus Core, Command
//!   Spire "Crown of Light", radial hangar arrays, Resonance Amplification
//!   Chambers) and section 6 (blue-white auroral ribbons).
//! - docs/PLAYABLE_RACES.md section 2 (luminous blue-white, soft gold,
//!   flowing auroral gradients; clean lines, glowing energy conduits).
//! - Accepted Quellorian plates (STYLE_BRIEF.md): Quellorian-Energy-District
//!   (pale-gold radial spire, violet core), Quellorian-Shuttle-Port (pale
//!   hull finish, violet accents), Quellorian-Faction-Capital (KEEP).
//!
//! Hard guardrails:
//! - Canon names are "TAUN" and "The Auroral Unification Nexus".
//! - Zero grass, foliage, logs, or stumps anywhere on the orbital deck
//!   (WORLD_BIOMES_INSTANCES_AND_WARS.md section 6).
//! - Zero wild resource nodes on the orbital deck.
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

/// Canon short display name for the Quellorian orbital capital hub.
pub const TAUN_TITLE: &str = "TAUN";
/// Canon full name.
pub const TAUN_FULL_NAME: &str = "The Auroral Unification Nexus";
/// Vetoable return-pad prompt line (plain, no mystical woo-woo copy).
pub const RETURN_PAD_PROMPT: &str = "E return to Sanctuary";
/// Vetoable arrival status line (Now card body beside the "TAUN" label).
pub const ARRIVAL_LINE: &str = "Auroral Unification Nexus";

/// Player arrival seat on the south Return Teleport Pad, facing north (-Z).
pub const TAUN_SPAWN_POS: Vec3 = Vec3::new(0.0, 0.9, 8.2);
/// Return Teleport Pad center (x, z).
pub const RETURN_PAD_SPOT: [f32; 2] = [0.0, 8.2];
/// Use reach on the Return Teleport Pad (m, inclusive on ground plane).
pub const RETURN_PAD_USE_RADIUS: f32 = 3.2;
/// Central Auroral Unification Core (Resonance Nexus Core) center (x, z).
pub const CORE_CENTER: [f32; 2] = [0.0, 0.0];
/// Quellorian Liaison dais center (x, z) - ready for QUEST-TAUN-1.
pub const LIAISON_DAIS_SPOT: [f32; 2] = [0.0, -9.6];
/// Command Spire (Crown of Light) center (x, z).
pub const COMMAND_SPIRE_SPOT: [f32; 2] = [0.0, -17.5];
/// West radial hangar array bay centers (x, z).
pub const HANGAR_BAY_SPOTS: [[f32; 2]; 2] = [[-13.0, 3.6], [-13.0, -4.6]];
/// East Resonance Amplification Chamber center (x, z).
pub const RESONANCE_CHAMBER_SPOT: [f32; 2] = [13.8, -1.0];
/// HUB-ARCH-TAUN-1: Quellorian auroral orbital trident unification deck outline
/// (x, z), in order. A wide north astrolabe observation prow, two recessed
/// docking-bay notches between the prow and the twin swept lateral unification
/// wings, swept wing tips east and west, and a slender south arrival docking
/// finger. Not a circle. docs/AURORAL_NEXUS.md section 3: a central body with
/// long arms radiating outward.
pub const TAUN_DECK_OUTLINE: [[f32; 2]; 39] = [
    [-8.0, -33.0],
    [8.0, -33.0],
    [11.0, -29.0],
    [11.0, -21.0],
    [14.0, -18.0],
    [18.0, -21.0],
    [22.0, -26.0],
    [28.0, -27.0],
    [33.0, -22.0],
    [35.0, -14.0],
    [34.0, -6.0],
    [29.0, -1.0],
    [23.0, 2.0],
    [19.0, 6.0],
    [17.0, 10.0],
    [12.0, 12.0],
    [7.0, 14.0],
    [5.5, 18.0],
    [5.0, 23.0],
    [3.0, 27.0],
    [0.0, 29.0],
    [-3.0, 27.0],
    [-5.0, 23.0],
    [-5.5, 18.0],
    [-7.0, 14.0],
    [-12.0, 12.0],
    [-17.0, 10.0],
    [-19.0, 6.0],
    [-23.0, 2.0],
    [-29.0, -1.0],
    [-34.0, -6.0],
    [-35.0, -14.0],
    [-33.0, -22.0],
    [-28.0, -27.0],
    [-22.0, -26.0],
    [-18.0, -21.0],
    [-14.0, -18.0],
    [-11.0, -21.0],
    [-11.0, -29.0],
];
/// Centre (x, z) the lower hull skirt and keel are scaled about.
pub const TAUN_DECK_SCALE_CENTER: [f32; 2] = [0.0, -4.0];
/// Faceted north astrolabe observation terrace carrying the Command Spire.
pub const TAUN_NORTH_TERRACE: [[f32; 2]; 8] = [
    [-9.6, -12.6],
    [9.6, -12.6],
    [9.6, -28.4],
    [7.0, -31.4],
    [3.0, -31.4],
    [-3.0, -31.4],
    [-7.0, -31.4],
    [-9.6, -28.4],
];
/// Auroral observation pylon centres (x, z): twin pylons on the north prow
/// shoulders and one at the tip of each swept unification wing.
pub const TAUN_OBS_PYLON_SPOTS: [[f32; 2]; 4] = [
    [-8.4, -28.6],
    [8.4, -28.6],
    [-31.2, -14.0],
    [31.2, -14.0],
];
/// Outer ends (x, z) of the auroral unification conduits: north prow, east
/// wing, west wing and south arrival finger.
pub const TAUN_CONDUIT_ENDS: [[f32; 2]; 4] = [
    [0.0, -29.0],
    [29.0, -13.0],
    [-29.0, -13.0],
    [0.0, 22.0],
];
/// Inner radius (m) where the unification conduits leave the core.
pub const TAUN_CONDUIT_INNER: f32 = 4.2;

/// Distance from (x, z) to the segment a-b on the ground plane.
fn deck_seg_dist(x: f32, z: f32, a: [f32; 2], b: [f32; 2]) -> f32 {
    let p = Vec2::new(x, z);
    let a = Vec2::new(a[0], a[1]);
    let b = Vec2::new(b[0], b[1]);
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

/// Distance (m) from p to the nearest edge of the TAUN trident deck outline.
pub fn taun_deck_edge_distance(p: Vec2) -> f32 {
    let n = TAUN_DECK_OUTLINE.len();
    (0..n)
        .map(|i| deck_seg_dist(p.x, p.y, TAUN_DECK_OUTLINE[i], TAUN_DECK_OUTLINE[(i + 1) % n]))
        .fold(f32::INFINITY, f32::min)
}

/// True when p lies on the auroral trident deck (outline inclusive).
pub fn taun_deck_contains(p: Vec2) -> bool {
    let mut inside = false;
    let n = TAUN_DECK_OUTLINE.len();
    for i in 0..n {
        let [x1, z1] = TAUN_DECK_OUTLINE[i];
        let [x2, z2] = TAUN_DECK_OUTLINE[(i + 1) % n];
        if (z1 > p.y) != (z2 > p.y) {
            let xi = x1 + (p.y - z1) * (x2 - x1) / (z2 - z1);
            if p.x < xi {
                inside = !inside;
            }
        }
    }
    inside || taun_deck_edge_distance(p) < 1e-3
}

/// True when p is on the TAUN deck and at least margin m inside its edge.
pub fn taun_deck_walkable(p: Vec2, margin: f32) -> bool {
    taun_deck_contains(p) && taun_deck_edge_distance(p) >= margin
}

// --- Quellorian Canon Palette (sRGB) ---
/// Pearl-silver orbital deck plating with a cool lavender cast (the old
/// pale-gold ivory (0.88, 0.84, 0.74) failed the no-brown/beige law).
pub const TAUN_DECK_IVORY: [f32; 3] = [0.87, 0.86, 0.92];
/// Brushed orbital titanium deck panels and rim walkway.
pub const TAUN_TITANIUM: [f32; 3] = [0.62, 0.64, 0.70];
/// Silver-slate hull underside, rim skirt, and recessed conduit channels.
pub const TAUN_SLATE: [f32; 3] = [0.34, 0.36, 0.44];
/// Cool pearl-champagne structural ribs, arches, and deck seams. The earlier
/// pale gold (0.96, 0.88, 0.66) passed the numeric no-beige check but lit as
/// sandy tan on the resonance vault and pad rings, so the blue channel is
/// lifted above green.
pub const TAUN_PALE_GOLD: [f32; 3] = [0.91, 0.89, 0.98];
/// Cool pearl trim rings and inlay, blue-lifted so lit faces stay pearl.
pub const TAUN_GOLD_TRIM: [f32; 3] = [0.94, 0.91, 0.99];
/// Violet resonance light in the seams, cores, and holographic ring-arches.
pub const TAUN_VIOLET_SEAM: [f32; 3] = [0.62, 0.42, 0.98];
/// Luminous blue-white auroral conduit light.
pub const TAUN_AURORA_BLUE: [f32; 3] = [0.72, 0.84, 1.00];
/// Deep indigo twilight hull shadow panels.
pub const TAUN_INDIGO: [f32; 3] = [0.22, 0.20, 0.42];

/// Every TAUN material colour, checked against the no-brown/beige law.
pub const TAUN_PALETTE: [[f32; 3]; 8] = [
    TAUN_DECK_IVORY,
    TAUN_TITANIUM,
    TAUN_SLATE,
    TAUN_PALE_GOLD,
    TAUN_GOLD_TRIM,
    TAUN_VIOLET_SEAM,
    TAUN_AURORA_BLUE,
    TAUN_INDIGO,
];

/// Walkable collision solids inside TAUN: (center_xz, radius_m).
/// Keeps arrival pad (0, 8.2), Liaison dais (0, -9.6), and central walkway clear.
pub const TAUN_SOLIDS: [([f32; 2], f32); 11] = [
    // Central Auroral Unification Core
    (CORE_CENTER, 3.3),
    // Twin Return Pad ring-arch pylons (flanking player spawn cleanly)
    ([-3.1, 8.2], 0.75),
    ([3.1, 8.2], 0.75),
    // North Command Spire + twin flanking resonance pylons
    (COMMAND_SPIRE_SPOT, 4.8),
    ([-6.8, -16.8], 3.8),
    ([6.8, -16.8], 3.8),
    // West radial hangar array bays
    (HANGAR_BAY_SPOTS[0], 2.9),
    (HANGAR_BAY_SPOTS[1], 2.9),
    // East Resonance Amplification Chamber + flanking resonator pylons
    (RESONANCE_CHAMBER_SPOT, 4.2),
    ([13.2, 5.2], 1.9),
    ([13.2, -7.2], 1.9),
];

/// Collision solids iterator for collide::prop_solids when inside PlaceId::Taun.
pub fn taun_solids() -> impl Iterator<Item = (Vec2, f32)> {
    TAUN_SOLIDS
        .iter()
        .map(|([x, z], r)| (Vec2::new(*x, *z), *r))
}

/// True when a ground-plane point is clear of every collision solid by at least margin.
pub fn point_clear_of_solids(x: f32, z: f32, margin: f32) -> bool {
    let p = Vec2::new(x, z);
    taun_solids().all(|(c, r)| p.distance(c) >= r + margin)
}

/// True when the player is within Use reach of the Return Teleport Pad.
pub fn near_return_pad(x: f32, z: f32) -> bool {
    Vec2::new(x, z).distance(Vec2::from_array(RETURN_PAD_SPOT)) <= RETURN_PAD_USE_RADIUS
}

/// True for the hand-made capital hubs that hide Sanctuary-only scenery
/// (The Well, TAUN, and The Brood Spire). Leaving all three restores it.
pub fn hides_sanctuary_scenery(place: PlaceId) -> bool {
    matches!(place, PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity)
}

/// Marker on every entity belonging to the TAUN orbital hub (despawned on exit).
#[derive(Component)]
pub struct TaunEntity;

/// Marker on the central Auroral Unification Core focal entity.
#[derive(Component)]
pub struct TaunCoreLandmark;

/// Marker on the Return Teleport Pad entity.
#[derive(Component)]
pub struct TaunReturnPad;

/// Marker on the Quellorian Liaison dais (hook for QUEST-TAUN-1).
#[derive(Component)]
pub struct QuellorianLiaisonDais;

/// Zone-scoped visit state for TAUN. Resets cleanly on leaving PlaceId::Taun.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct TaunVisitState {
    pub active: bool,
    pub near_return_pad: bool,
    pub visits: u32,
    pub last_line: String,
}

pub struct TaunHubPlugin;

impl Plugin for TaunHubPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TaunVisitState>().add_systems(
            Update,
            (
                sync_taun_hub,
                update_return_pad_proximity.after(sync_taun_hub),
                use_return_pad.after(update_return_pad_proximity),
                hide_sanctuary_scenery_in_taun.after(sync_taun_hub),
                sync_taun_ground_plane.after(sync_taun_hub),
                sync_taun_plate_edge.after(sync_taun_hub),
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
    }
    finish_soup(v)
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
/// bottom and outward side walls. Used for the trident deck, skirt and keel.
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
/// (cx, cz), lying at height y. Used for gold and auroral edge inlays.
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

/// Flat ground strip from radius r0 to r1 along direction (dx, dz), half-width
/// hw, with a pointed tip at the outer end. Used for unification conduits.
fn conduit_strip_mesh(dir: [f32; 2], r0: f32, r1: f32, hw: f32) -> Mesh {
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
    polygon_plate_mesh(&poly, -0.01, 0.0)
}

/// Regular hexagonal outline of circumradius r centred at the origin.
fn hex_poly(r: f32, pointy_x: bool) -> [[f32; 2]; 6] {
    let off = if pointy_x { 0.0 } else { TAU / 12.0 };
    let mut out = [[0.0_f32; 2]; 6];
    for (i, v) in out.iter_mut().enumerate() {
        let a = off + TAU * (i as f32) / 6.0;
        *v = [r * a.cos(), r * a.sin()];
    }
    out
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

struct TaunPalette {
    ivory: Handle<StandardMaterial>,
    titanium: Handle<StandardMaterial>,
    slate: Handle<StandardMaterial>,
    pale_gold: Handle<StandardMaterial>,
    gold: Handle<StandardMaterial>,
    violet_glow: Handle<StandardMaterial>,
    aurora_glow: Handle<StandardMaterial>,
    indigo: Handle<StandardMaterial>,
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
            TaunEntity,
            crate::human_presence::CamSeeThrough,
            Name::new(name),
        ))
        .id()
}

/// Quellorian standard: pale-gold pole, violet cloth, gold disc sigil.
fn spawn_standard(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    pal: &TaunPalette,
    x: f32,
    y_base: f32,
    z: f32,
) {
    let pole = meshes.add(frustum_mesh(0.07, 0.05, 3.8, 6));
    let bar = meshes.add(slab_mesh(0.95, 0.08, 0.08));
    let cloth = meshes.add(slab_mesh(0.76, 2.1, 0.04));
    let emblem = meshes.add(frustum_mesh(0.22, 0.22, 0.05, 12));
    spawn_part(commands, pole, pal.pale_gold.clone(), Transform::from_xyz(x, y_base, z), "TaunStandardPole");
    spawn_part(commands, bar, pal.gold.clone(), Transform::from_xyz(x, y_base + 3.55, z), "TaunStandardBar");
    spawn_part(commands, cloth, pal.indigo.clone(), Transform::from_xyz(x, y_base + 2.45, z + 0.05), "TaunStandardCloth");
    spawn_part(
        commands,
        emblem,
        pal.violet_glow.clone(),
        Transform::from_xyz(x, y_base + 2.55, z + 0.08).with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
        "TaunStandardSigil",
    );
}

/// West radial hangar array bay: low titanium pad, pale-gold swept canopy, violet seam.
fn spawn_hangar_bay(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    pal: &TaunPalette,
    cx: f32,
    cz: f32,
) {
    let pad = meshes.add(slab_mesh(5.8, 0.24, 5.4));
    spawn_part(commands, pad, pal.titanium.clone(), Transform::from_xyz(cx, 0.12, cz), "TaunHangarPad");
    let col = meshes.add(frustum_mesh(0.24, 0.18, 3.3, 8));
    let cap = meshes.add(slab_mesh(0.54, 0.16, 0.54));
    for (dx, dz) in [(-2.3, -2.1), (2.3, -2.1), (-2.3, 2.1), (2.3, 2.1)] {
        spawn_part(commands, col.clone(), pal.pale_gold.clone(), Transform::from_xyz(cx + dx, 0.24, cz + dz), "TaunHangarCol");
        spawn_part(commands, cap.clone(), pal.gold.clone(), Transform::from_xyz(cx + dx, 3.58, cz + dz), "TaunHangarCap");
    }
    let canopy = meshes.add(dome_mesh(3.2, 1.6, 12, 4));
    let eave = meshes.add(slab_mesh(5.4, 0.22, 5.0));
    let seam = meshes.add(slab_mesh(5.0, 0.06, 0.16));
    spawn_part(commands, eave, pal.pale_gold.clone(), Transform::from_xyz(cx, 3.68, cz), "TaunHangarEave");
    spawn_part(commands, canopy, pal.ivory.clone(), Transform::from_xyz(cx, 3.75, cz), "TaunHangarCanopy");
    spawn_part(commands, seam, pal.violet_glow.clone(), Transform::from_xyz(cx, 3.90, cz), "TaunHangarSeam");
    let fin = meshes.add(arch_pylon_mesh(0.5, 1.6, 2.6, -0.9));
    spawn_part(
        commands,
        fin,
        pal.ivory.clone(),
        Transform::from_xyz(cx - 1.2, 5.0, cz).with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
        "TaunHangarFin",
    );
    let lamp = meshes.add(diamond_crystal_mesh(0.2, 0.4));
    spawn_part(commands, lamp, pal.aurora_glow.clone(), Transform::from_xyz(cx + 2.7, 3.95, cz), "TaunHangarLamp");
    let bench = meshes.add(slab_mesh(0.9, 1.05, 3.6));
    spawn_part(commands, bench, pal.ivory.clone(), Transform::from_xyz(cx + 1.55, 0.76, cz), "TaunHangarBench");
}

fn spawn_taun_geometry(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let pal = TaunPalette {
        ivory: materials.add(mat_solid(TAUN_DECK_IVORY, 0.35, 0.38)),
        titanium: materials.add(mat_solid(TAUN_TITANIUM, 0.70, 0.30)),
        slate: materials.add(mat_solid(TAUN_SLATE, 0.55, 0.42)),
        pale_gold: materials.add(mat_solid(TAUN_PALE_GOLD, 0.72, 0.28)),
        gold: materials.add(mat_solid(TAUN_GOLD_TRIM, 0.78, 0.24)),
        violet_glow: materials.add(mat_glow(TAUN_VIOLET_SEAM, 2.4, 0.15, 0.18)),
        aurora_glow: materials.add(mat_glow(TAUN_AURORA_BLUE, 2.0, 0.12, 0.18)),
        indigo: materials.add(mat_solid(TAUN_INDIGO, 0.30, 0.40)),
    };

    // 1. HUB-ARCH-TAUN-1: Quellorian auroral orbital trident unification deck
    // (no circular plate, no circular observation rim; zero foliage on hard surfaces).
    let outline = &TAUN_DECK_OUTLINE;
    let [scx, scz] = TAUN_DECK_SCALE_CENTER;
    // Stepped orbital hull: a wider silver-slate skirt and a deep indigo keel
    // under the deck give the mothership deck depth.
    let skirt_poly = scale_poly(outline, scx, scz, 1.045);
    let skirt = meshes.add(polygon_plate_mesh(&skirt_poly, -2.4, -0.32));
    spawn_part(commands, skirt, pal.slate.clone(), Transform::IDENTITY, "TaunHullSkirt");
    let keel_poly = scale_poly(outline, scx, scz, 0.86);
    let keel = meshes.add(polygon_plate_mesh(&keel_poly, -4.2, -2.35));
    spawn_part(commands, keel, pal.indigo.clone(), Transform::IDENTITY, "TaunHullKeel");
    let deck = meshes.add(polygon_plate_mesh(outline, -0.32, 0.0));
    spawn_part(commands, deck, pal.ivory.clone(), Transform::IDENTITY, "TaunTridentDeck");

    // Pale-gold edge inlay and blue-white auroral seam tracing every deck facet.
    let edge_gold = meshes.add(polygon_band_mesh(outline, scx, scz, 0.976, 0.012));
    let edge_seam = meshes.add(polygon_band_mesh(&scale_poly(outline, scx, scz, 0.956), scx, scz, 0.982, 0.018));
    spawn_part(commands, edge_gold, pal.pale_gold.clone(), Transform::IDENTITY, "TaunEdgeGoldInlay");
    spawn_part(commands, edge_seam, pal.aurora_glow.clone(), Transform::IDENTITY, "TaunEdgeAuroralSeam");

    // Stepped orbital observation parapets along every deck edge: a lower
    // titanium step and an upper pearl-silver rail with a pale-gold cap line.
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
        if !taun_deck_contains(Vec2::new(mx + nx * 0.5, mz + nz * 0.5)) {
            nx = -nx;
            nz = -nz;
        }
        let step = meshes.add(slab_mesh(len - 0.5, 0.26, 0.95));
        spawn_part(
            commands,
            step,
            pal.titanium.clone(),
            Transform::from_xyz(mx + nx * 0.55, 0.13, mz + nz * 0.55).with_rotation(Quat::from_rotation_y(yaw)),
            "TaunParapetStep",
        );
        let rail = meshes.add(slab_mesh(len - 1.1, 0.50, 0.40));
        spawn_part(
            commands,
            rail,
            pal.ivory.clone(),
            Transform::from_xyz(mx + nx * 0.36, 0.51, mz + nz * 0.36).with_rotation(Quat::from_rotation_y(yaw)),
            "TaunParapetRail",
        );
        let cap = meshes.add(slab_mesh(len - 1.1, 0.07, 0.48));
        spawn_part(
            commands,
            cap,
            pal.pale_gold.clone(),
            Transform::from_xyz(mx + nx * 0.36, 0.79, mz + nz * 0.36).with_rotation(Quat::from_rotation_y(yaw)),
            "TaunParapetCap",
        );
    }

    // Auroral unification conduits from the core to the north prow, both swept
    // wings and the south arrival finger: titanium beds with blue-white cores
    // and violet seams.
    for end in TAUN_CONDUIT_ENDS {
        let len = (end[0] * end[0] + end[1] * end[1]).sqrt();
        let dir = [end[0] / len, end[1] / len];
        let bed = meshes.add(conduit_strip_mesh(dir, TAUN_CONDUIT_INNER, len - 1.2, 1.25));
        spawn_part(commands, bed, pal.titanium.clone(), Transform::from_xyz(0.0, 0.012, 0.0), "TaunUnificationConduitBed");
        let core = meshes.add(conduit_strip_mesh(dir, TAUN_CONDUIT_INNER + 0.3, len - 1.6, 0.24));
        spawn_part(commands, core, pal.aurora_glow.clone(), Transform::from_xyz(0.0, 0.030, 0.0), "TaunUnificationConduitCore");
        let yaw = (-dir[1]).atan2(dir[0]);
        let seam = meshes.add(slab_mesh(len - 1.2 - TAUN_CONDUIT_INNER, 0.02, 0.10));
        let mid = (TAUN_CONDUIT_INNER + len - 1.2) * 0.5;
        for side in [-1.0_f32, 1.0] {
            let ox = -dir[1] * side * 0.95;
            let oz = dir[0] * side * 0.95;
            spawn_part(
                commands,
                seam.clone(),
                pal.violet_glow.clone(),
                Transform::from_xyz(dir[0] * mid + ox, 0.034, dir[1] * mid + oz)
                    .with_rotation(Quat::from_rotation_y(yaw)),
                "TaunUnificationConduitSeam",
            );
        }
    }

    // Auroral observation pylons: twin pylons on the north prow shoulders and
    // one at the tip of each swept unification wing.
    let obs_plinth = meshes.add(frustum_mesh(1.15, 0.95, 0.34, 6));
    let obs_shaft = meshes.add(frustum_mesh(0.52, 0.34, 4.4, 6));
    let obs_collar = meshes.add(frustum_mesh(0.66, 0.58, 0.20, 6));
    let obs_crystal = meshes.add(diamond_crystal_mesh(0.56, 1.35));
    for [px, pz] in TAUN_OBS_PYLON_SPOTS {
        spawn_part(commands, obs_plinth.clone(), pal.titanium.clone(), Transform::from_xyz(px, 0.0, pz), "TaunObservationPylonPlinth");
        spawn_part(commands, obs_shaft.clone(), pal.ivory.clone(), Transform::from_xyz(px, 0.34, pz), "TaunObservationPylonShaft");
        spawn_part(commands, obs_collar.clone(), pal.pale_gold.clone(), Transform::from_xyz(px, 4.74, pz), "TaunObservationPylonCollar");
        spawn_part(commands, obs_crystal.clone(), pal.aurora_glow.clone(), Transform::from_xyz(px, 6.1, pz), "TaunObservationPylonCrystal");
    }

    // Raised faceted north astrolabe terrace for the Command Spire + low deck steps.
    let terrace = meshes.add(polygon_plate_mesh(&TAUN_NORTH_TERRACE, 0.0, 0.80));
    spawn_part(commands, terrace, pal.titanium.clone(), Transform::IDENTITY, "TaunCommandTerrace");
    let terrace_trim = meshes.add(polygon_band_mesh(&TAUN_NORTH_TERRACE, 0.0, -22.0, 0.94, 0.812));
    spawn_part(commands, terrace_trim, pal.pale_gold.clone(), Transform::IDENTITY, "TaunCommandTerraceTrim");
    for step in 0..4 {
        let s = meshes.add(slab_mesh(9.4 - step as f32 * 0.3, 0.20, 0.90));
        spawn_part(
            commands,
            s,
            pal.ivory.clone(),
            Transform::from_xyz(0.0, 0.10 + step as f32 * 0.20, -9.6 - step as f32 * 0.75),
            "TaunTerraceStep",
        );
    }

    // Auroral conduit channels flanking the south arrival avenue (blue-white light).
    let conduit_bed = meshes.add(slab_mesh(2.2, 0.05, 12.0));
    let conduit_curb = meshes.add(slab_mesh(0.28, 0.18, 12.4));
    for sx in [-7.2, 7.2] {
        spawn_part(commands, conduit_bed.clone(), pal.aurora_glow.clone(), Transform::from_xyz(sx, 0.045, 6.0), "TaunAuroralConduit");
        spawn_part(commands, conduit_curb.clone(), pal.slate.clone(), Transform::from_xyz(sx - 1.24, 0.09, 6.0), "TaunConduitCurb");
        spawn_part(commands, conduit_curb.clone(), pal.slate.clone(), Transform::from_xyz(sx + 1.24, 0.09, 6.0), "TaunConduitCurb");
    }

    // Faceted hexagonal pale-gold and violet frames around the Auroral Unification Core.
    let hex_outer = meshes.add(polygon_band_mesh(&hex_poly(5.55, false), 0.0, 0.0, 5.2 / 5.55, 0.04));
    let hex_inner = meshes.add(polygon_band_mesh(&hex_poly(3.98, false), 0.0, 0.0, 3.75 / 3.98, 0.04));
    spawn_part(commands, hex_outer, pal.pale_gold.clone(), Transform::from_xyz(0.0, 0.0, 0.0), "TaunCoreFrameOuter");
    spawn_part(commands, hex_inner, pal.violet_glow.clone(), Transform::from_xyz(0.0, 0.0, 0.0), "TaunCoreFrameInner");

    // 2. Central Auroral Unification Core (Resonance Nexus Core): stepped disc dais,
    //    violet resonance column, pale-gold ribs, floating holographic ring-arches.
    let dais_base = meshes.add(frustum_mesh(3.6, 3.35, 0.36, 24));
    let dais_rim = meshes.add(ring_mesh(2.55, 3.25, 0.68, 24));
    let dais_gold = meshes.add(ring_mesh(2.52, 3.30, 0.12, 24));
    let dais_field = meshes.add(frustum_mesh(2.58, 2.58, 0.48, 24));
    let core_root = spawn_part(commands, dais_base, pal.titanium.clone(), Transform::from_xyz(0.0, 0.0, 0.0), "TaunCoreDaisBase");
    commands.entity(core_root).insert(TaunCoreLandmark);
    spawn_part(commands, dais_rim, pal.ivory.clone(), Transform::from_xyz(0.0, 0.34, 0.0), "TaunCoreDaisRim");
    spawn_part(commands, dais_gold, pal.pale_gold.clone(), Transform::from_xyz(0.0, 0.98, 0.0), "TaunCoreDaisGoldTrim");
    spawn_part(commands, dais_field, pal.violet_glow.clone(), Transform::from_xyz(0.0, 0.36, 0.0), "TaunCoreResonanceField");

    let column = meshes.add(frustum_mesh(0.95, 0.70, 3.6, 12));
    let column_core = meshes.add(diamond_crystal_mesh(0.72, 1.6));
    let halo_a = meshes.add(ring_mesh(1.25, 1.42, 0.12, 24));
    let halo_b = meshes.add(ring_mesh(1.70, 1.84, 0.10, 24));
    spawn_part(commands, column, pal.ivory.clone(), Transform::from_xyz(0.0, 0.80, 0.0), "TaunCoreColumn");
    spawn_part(commands, column_core, pal.violet_glow.clone(), Transform::from_xyz(0.0, 5.30, 0.0), "TaunCoreCrystal");
    spawn_part(commands, halo_a, pal.aurora_glow.clone(), Transform::from_xyz(0.0, 4.45, 0.0), "TaunCoreHaloLower");
    spawn_part(
        commands,
        halo_b,
        pal.violet_glow.clone(),
        Transform::from_xyz(0.0, 5.30, 0.0).with_rotation(Quat::from_rotation_x(0.55)),
        "TaunCoreHaloTilted",
    );

    let rib_mesh = meshes.add(arch_pylon_mesh(0.42, 4.1, 0.42, -0.55));
    for i in 0..4 {
        let angle = (i as f32) * std::f32::consts::FRAC_PI_2;
        let rx = 1.45 * angle.cos();
        let rz = 1.45 * angle.sin();
        spawn_part(
            commands,
            rib_mesh.clone(),
            pal.pale_gold.clone(),
            Transform::from_xyz(rx, 0.85, rz).with_rotation(Quat::from_rotation_y(-angle)),
            "TaunCoreRib",
        );
    }

    // Holographic ring-arches straddling the avenue north and south of the core.
    let arch = meshes.add(ring_mesh(3.9, 4.15, 0.22, 32));
    for az in [-5.6, 5.6] {
        spawn_part(
            commands,
            arch.clone(),
            pal.violet_glow.clone(),
            Transform::from_xyz(0.0, 4.05, az).with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            "TaunHoloRingArch",
        );
    }

    // 3. Arrival & Return Teleport Pad: faceted hexagonal orbital docking pad.
    let [rx, rz] = RETURN_PAD_SPOT;
    let pad_step = meshes.add(frustum_mesh(3.55, 3.25, 0.22, 6));
    let pad_rim = meshes.add(ring_mesh(2.55, 3.15, 0.16, 6));
    let pad_ring = meshes.add(ring_mesh(1.95, 2.45, 0.06, 6));
    let pad_disc = meshes.add(frustum_mesh(1.95, 1.95, 0.04, 6));
    let ret_root = spawn_part(commands, pad_step, pal.titanium.clone(), Transform::from_xyz(rx, 0.0, rz), "TaunReturnPad");
    commands.entity(ret_root).insert(TaunReturnPad);
    spawn_part(commands, pad_rim, pal.pale_gold.clone(), Transform::from_xyz(rx, 0.22, rz), "TaunReturnPadGoldRim");
    spawn_part(commands, pad_ring, pal.violet_glow.clone(), Transform::from_xyz(rx, 0.24, rz), "TaunReturnPadVioletRing");
    spawn_part(commands, pad_disc, pal.slate.clone(), Transform::from_xyz(rx, 0.22, rz), "TaunReturnPadDisc");

    let tp_pylon = meshes.add(arch_pylon_mesh(0.95, 3.6, 1.15, 0.65));
    let tp_gem = meshes.add(diamond_crystal_mesh(0.28, 0.56));
    spawn_part(commands, tp_pylon.clone(), pal.ivory.clone(), Transform::from_xyz(rx - 3.05, 0.20, rz), "TaunReturnPadPylonLeft");
    spawn_part(commands, tp_gem.clone(), pal.violet_glow.clone(), Transform::from_xyz(rx - 2.65, 2.75, rz), "TaunReturnPadGemLeft");
    spawn_part(
        commands,
        tp_pylon,
        pal.ivory.clone(),
        Transform::from_xyz(rx + 3.05, 0.20, rz).with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
        "TaunReturnPadPylonRight",
    );
    spawn_part(commands, tp_gem, pal.violet_glow.clone(), Transform::from_xyz(rx + 2.65, 2.75, rz), "TaunReturnPadGemRight");

    // 4. Quellorian Liaison (Unification Envoy) dais, faceted hexagonal (ready for QUEST-TAUN-1).
    let [lx, lz] = LIAISON_DAIS_SPOT;
    let l_base = meshes.add(frustum_mesh(2.35, 2.10, 0.22, 6));
    let l_top = meshes.add(frustum_mesh(1.75, 1.65, 0.16, 6));
    let l_trim = meshes.add(ring_mesh(1.55, 1.72, 0.05, 6));
    let l_root = spawn_part(commands, l_base, pal.titanium.clone(), Transform::from_xyz(lx, 0.0, lz), "QuellorianLiaisonDais");
    commands.entity(l_root).insert(QuellorianLiaisonDais);
    spawn_part(commands, l_top, pal.ivory.clone(), Transform::from_xyz(lx, 0.22, lz), "LiaisonDaisTop");
    spawn_part(commands, l_trim, pal.violet_glow.clone(), Transform::from_xyz(lx, 0.38, lz), "LiaisonDaisVioletTrim");
    spawn_standard(commands, meshes, &pal, lx - 2.6, 0.0, lz - 0.5);
    spawn_standard(commands, meshes, &pal, lx + 2.6, 0.0, lz - 0.5);

    // 5. Command Spire (Crown of Light): pale-gold radial crown with violet core.
    let [hx, hz] = COMMAND_SPIRE_SPOT;
    let spire_core = meshes.add(frustum_mesh(4.6, 3.4, 5.4, 12));
    let spire_crown = meshes.add(frustum_mesh(3.9, 0.6, 5.6, 12));
    let spire_band = meshes.add(ring_mesh(3.35, 3.75, 0.32, 24));
    let spire_finial = meshes.add(diamond_crystal_mesh(0.6, 1.4));
    let spire_portal = meshes.add(slab_mesh(3.2, 3.4, 1.6));
    let spire_door = meshes.add(slab_mesh(1.7, 2.5, 0.20));
    spawn_part(commands, spire_core, pal.ivory.clone(), Transform::from_xyz(hx, 0.80, hz), "CommandSpireCore");
    spawn_part(commands, spire_crown, pal.pale_gold.clone(), Transform::from_xyz(hx, 6.10, hz), "CommandSpireCrown");
    spawn_part(commands, spire_band, pal.violet_glow.clone(), Transform::from_xyz(hx, 6.00, hz), "CommandSpireVioletBand");
    spawn_part(commands, spire_finial, pal.aurora_glow.clone(), Transform::from_xyz(hx, 12.4, hz), "CommandSpireFinial");
    spawn_part(commands, spire_portal, pal.ivory.clone(), Transform::from_xyz(hx, 2.50, hz + 3.8), "CommandSpirePortal");
    spawn_part(commands, spire_door, pal.aurora_glow.clone(), Transform::from_xyz(hx, 2.05, hz + 4.55), "CommandSpireDoor");

    let wing_base = meshes.add(frustum_mesh(3.9, 3.2, 2.6, 12));
    let wing_top = meshes.add(frustum_mesh(3.3, 0.5, 3.6, 12));
    let wing_band = meshes.add(ring_mesh(3.15, 3.45, 0.24, 24));
    for dx in [-6.8, 6.8] {
        spawn_part(commands, wing_base.clone(), pal.ivory.clone(), Transform::from_xyz(hx + dx, 0.80, hz + 0.7), "CommandSpireWingBase");
        spawn_part(commands, wing_top.clone(), pal.pale_gold.clone(), Transform::from_xyz(hx + dx, 3.35, hz + 0.7), "CommandSpireWingCrown");
        spawn_part(commands, wing_band.clone(), pal.violet_glow.clone(), Transform::from_xyz(hx + dx, 3.25, hz + 0.7), "CommandSpireWingBand");
    }

    // 6. West radial hangar arrays (Wings of Deployment).
    for [mx, mz] in HANGAR_BAY_SPOTS {
        spawn_hangar_bay(commands, meshes, &pal, mx, mz);
    }

    // 7. East Resonance Amplification Chamber with crystalline resonators.
    let [ex, ez] = RESONANCE_CHAMBER_SPOT;
    let e_base = meshes.add(slab_mesh(6.8, 3.2, 8.6));
    let e_vault = meshes.add(dome_mesh(4.3, 3.2, 12, 5));
    let e_lens_rim = meshes.add(ring_mesh(1.15, 1.55, 0.36, 24));
    let e_lens_core = meshes.add(diamond_crystal_mesh(1.10, 0.55));
    spawn_part(commands, e_base, pal.ivory.clone(), Transform::from_xyz(ex, 1.60, ez), "ResonanceChamberBase");
    spawn_part(commands, e_vault, pal.ivory.clone(), Transform::from_xyz(ex, 3.10, ez), "ResonanceChamberVault");
    spawn_part(
        commands,
        e_lens_rim,
        pal.pale_gold.clone(),
        Transform::from_xyz(ex - 3.45, 3.45, ez).with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        "ResonanceLensRim",
    );
    spawn_part(commands, e_lens_core, pal.violet_glow.clone(), Transform::from_xyz(ex - 3.55, 3.45, ez), "ResonanceLensCore");

    let resonator = meshes.add(frustum_mesh(1.7, 1.2, 2.2, 12));
    let resonator_cap = meshes.add(diamond_crystal_mesh(0.7, 1.3));
    let canister = meshes.add(frustum_mesh(0.28, 0.28, 0.95, 8));
    for dz in [-6.2, 6.2] {
        spawn_part(commands, resonator.clone(), pal.titanium.clone(), Transform::from_xyz(ex - 0.6, 0.0, ez + dz), "ResonatorPylon");
        spawn_part(commands, resonator_cap.clone(), pal.violet_glow.clone(), Transform::from_xyz(ex - 0.6, 3.3, ez + dz), "ResonatorCrystal");
        spawn_part(commands, canister.clone(), pal.aurora_glow.clone(), Transform::from_xyz(ex - 2.6, 0.0, ez + dz), "ResonanceConduitLamp");
    }

    spawn_standard(commands, meshes, &pal, -4.6, 0.0, 4.4);
    spawn_standard(commands, meshes, &pal, 4.6, 0.0, 4.4);

    // 8. Cool orbital twilight key light + violet core glow (despawned on exit).
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(0.86, 0.88, 1.0),
            illuminance: 11_000.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(22.0, 32.0, 18.0).looking_at(Vec3::ZERO, Vec3::Y),
        TaunEntity,
        Name::new("TaunOrbitalKeyLight"),
    ));
    commands.spawn((
        PointLight {
            color: Color::srgb(0.66, 0.48, 1.0),
            intensity: 420_000.0,
            range: 26.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(0.0, 5.2, 0.0),
        TaunEntity,
        Name::new("TaunCoreLight"),
    ));
}

fn sync_taun_hub(
    mut commands: Commands,
    travel: Option<Res<HexTravelState>>,
    existing: Query<Entity, With<TaunEntity>>,
    mut presence: Option<ResMut<SoftPresence>>,
    mut visit: ResMut<TaunVisitState>,
    mut meshes: Option<ResMut<Assets<Mesh>>>,
    mut materials: Option<ResMut<Assets<StandardMaterial>>>,
) {
    let here = travel.as_deref().is_some_and(|t| t.current == PlaceId::Taun);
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
            p.position = TAUN_SPAWN_POS;
            p.velocity = Vec3::ZERO;
        }
    }

    if !existing.is_empty() {
        return;
    }
    let (Some(mut meshes), Some(mut materials)) = (meshes.take(), materials.take()) else {
        return;
    };
    spawn_taun_geometry(&mut commands, &mut meshes, &mut materials);
}

/// World Y of the shared climate ground plane (climate_plane.rs spawns
/// ClimateGround at y = 0). The trident deck top also lies at y = 0, so the
/// two coplanar surfaces would fight and draw striped bands across the deck.
const CLIMATE_GROUND_Y: f32 = 0.0;
/// World Y the climate ground plane is lowered to while the player is in
/// TAUN: below the silver-slate hull skirt top (-0.32) and above the indigo
/// keel top (-2.35), so the stepped hull and the trident perimeter read
/// crisply. The plane stays visible and covers the sky dome below the
/// horizon, which is warm brown (sky_backdrop SKY_BELOW). Its TAUN colour is
/// a deep orbital indigo (climate_plane.rs), so the ground outside the
/// parapets is not beige. The same drop as The Well keeps hub hops stable.
const TAUN_GROUND_DROP_Y: f32 = -0.60;

/// Lowers the shared climate ground plane under TAUN while the player is
/// there, and restores it on leaving. While The Well is current, The Well's
/// own ground sync owns the plane.
fn sync_taun_ground_plane(
    travel: Option<Res<HexTravelState>>,
    mut grounds: Query<(&Name, &mut Transform)>,
) {
    let current = travel.as_deref().map(|t| t.current);
    let here = current == Some(PlaceId::Taun);
    for (name, mut tf) in &mut grounds {
        if name.as_str() != "ClimateGround" {
            continue;
        }
        let want = if here {
            TAUN_GROUND_DROP_Y
        } else if current != Some(PlaceId::TheWell)
            && current != Some(PlaceId::StalactiteCity)
            && (tf.translation.y - TAUN_GROUND_DROP_Y).abs() < 1e-4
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
/// climate_plane.rs) while the player is in TAUN. An orbital mothership
/// deck should not show a square yard fence outside its trident wings.
/// Restores Visibility::Visible on leaving, which is the visibility the
/// fence is spawned with. Other hubs are left alone.
fn sync_taun_plate_edge(
    travel: Option<Res<HexTravelState>>,
    mut edges: Query<(&Name, &mut Visibility)>,
) {
    let current = travel.as_deref().map(|t| t.current);
    let here = current == Some(PlaceId::Taun);
    for (name, mut vis) in &mut edges {
        if name.as_str() != "PlateEdge" {
            continue;
        }
        let want = if here {
            Visibility::Hidden
        } else if current == Some(PlaceId::StalactiteCity) {
            // HUB-ARCH-STALACTITE-1: Stalactite City hides the fence too.
            continue;
        } else {
            Visibility::Visible
        };
        if *vis != want {
            *vis = want;
        }
    }
}

type TaunTravelerFilter = (
    With<crate::local_human_sim::PracticeTraveler>,
    Without<crate::mercy_harvest_nodes::MercyHarvestNode>,
    Without<crate::world_props::GlowShrinePedestal>,
);

/// Hide Sanctuary wild nodes, glow shrines, and practice travelers while TAUN
/// is current. Restore only when leaving every hub that hides them, so a hop
/// from TAUN straight into The Well never flashes Sanctuary scenery.
fn hide_sanctuary_scenery_in_taun(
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
    mut travelers: Query<&mut Visibility, TaunTravelerFilter>,
) {
    let current = travel.as_deref().map(|t| t.current);
    let here = current == Some(PlaceId::Taun);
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
    mut visit: ResMut<TaunVisitState>,
) {
    let here = travel.as_deref().is_some_and(|t| t.current == PlaceId::Taun);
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
    mut visit: ResMut<TaunVisitState>,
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
    if travel.current != PlaceId::Taun {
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

    fn taun_test_app(start: PlaceId) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .insert_resource(HexTravelState { current: start })
            .insert_resource(LivedHourBind::default())
            .insert_resource(SoftPresence::default())
            .init_resource::<PlayerInput>()
            .add_plugins(TaunHubPlugin);
        app
    }

    #[test]
    fn ht1_canon_title_and_full_name() {
        assert_eq!(TAUN_TITLE, "TAUN");
        assert_eq!(TAUN_FULL_NAME, "The Auroral Unification Nexus");
        assert_eq!(PlaceId::Taun.full_title(), "The Auroral Unification Nexus");
        assert_eq!(dress_token_for_place(PlaceId::Taun), "TAUN");
        assert_eq!(RETURN_PAD_PROMPT, "E return to Sanctuary");
    }

    #[test]
    fn ht1_spawn_clearance_and_sightline_free_of_solids() {
        assert!(point_clear_of_solids(TAUN_SPAWN_POS.x, TAUN_SPAWN_POS.z, 0.65));
        assert!(point_clear_of_solids(LIAISON_DAIS_SPOT[0], LIAISON_DAIS_SPOT[1], 0.65));
        for step in 0..=10 {
            let z = 8.2 - step as f32 * 0.42;
            assert!(
                point_clear_of_solids(0.0, z, 0.55),
                "central sightline blocked at z={z}"
            );
        }
        assert!(!point_clear_of_solids(CORE_CENTER[0], CORE_CENTER[1], 0.4));
        // Every solid sits inside the trident orbital deck, footprint included.
        for (c, r) in taun_solids() {
            assert!(taun_deck_contains(c), "{c:?} solid centre off the deck");
            assert!(taun_deck_edge_distance(c) >= r, "{c:?} solid past the deck edge");
        }
    }

    #[test]
    fn ht1_collision_solids_wired_only_in_taun() {
        let taun = crate::collide::prop_solids(Some(PlaceId::Taun), Some(6)).count();
        assert_eq!(taun, TAUN_SOLIDS.len());
        let well = crate::collide::prop_solids(Some(PlaceId::TheWell), Some(5)).count();
        assert_eq!(well, crate::the_well_hub::THE_WELL_SOLIDS.len());
        assert!(crate::collide::prop_solids(Some(PlaceId::Taun), Some(6))
            .all(|(c, _)| c.distance(Vec2::new(TAUN_SPAWN_POS.x, TAUN_SPAWN_POS.z)) > 0.65));
    }

    #[test]
    fn ht1_zero_wild_resources_and_zero_sanctuary_foliage_in_taun() {
        assert!(vein_spots(PlaceId::Taun).is_empty());
        assert!(belts_for(PlaceId::Taun).next().is_none());
        let realm = dress_realm_for_place(PlaceId::Taun);
        assert_eq!(realm, Some(6));
        assert!(!terrace_shown(realm));
        assert_eq!(dress_realm_for_place(PlaceId::TheWell), Some(5));
        assert_eq!(dress_realm_for_place(PlaceId::Sanctuary), Some(0));
    }

    #[test]
    fn ht1_world_map_pin_and_sanctuary_fog_isolation() {
        assert!(WORLD_MAP_HUB_PINS.contains(&PlaceId::Taun));
        assert!(WORLD_MAP_HUB_PINS.contains(&PlaceId::TheWell));
        assert!(WORLD_MAP_HUB_PINS.contains(&PlaceId::Sanctuary));
        assert!(WORLD_MAP_HUB_PINS.contains(&PlaceId::Heartwood));
        assert!(WORLD_MAP_HUB_PINS.contains(&PlaceId::Depths));
        assert_eq!(WORLD_MAP_HUB_PINS.len(), 7);
        // Walking inside TAUN must not mutate Sanctuary's WorldMapFog.
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(HexTravelState { current: PlaceId::Taun })
            .insert_resource(SoftPresence { position: TAUN_SPAWN_POS, ..Default::default() })
            .add_plugins(crate::map_minimap::MapMinimapPlugin);
        app.update();
        assert_eq!(
            app.world().resource::<WorldMapFog>().revealed_count(),
            0,
            "Sanctuary fog must stay isolated when walking in TAUN"
        );
    }

    #[test]
    fn ht1_spawns_on_enter_and_return_pad_travels_back_to_sanctuary() {
        let mut app = taun_test_app(PlaceId::Sanctuary);
        app.update();
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<TaunEntity>>()
                .iter(app.world())
                .count(),
            0,
            "Sanctuary must not spawn TAUN geometry"
        );

        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Taun;
        app.update();
        let spawned = app
            .world_mut()
            .query_filtered::<Entity, With<TaunEntity>>()
            .iter(app.world())
            .count();
        assert!(spawned >= 35, "expected full TAUN orbital architecture, got {spawned}");
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<TaunCoreLandmark>>()
                .iter(app.world())
                .count(),
            1
        );
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<TaunReturnPad>>()
                .iter(app.world())
                .count(),
            1
        );
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<QuellorianLiaisonDais>>()
                .iter(app.world())
                .count(),
            1
        );
        assert_eq!(app.world().resource::<SoftPresence>().position, TAUN_SPAWN_POS);
        assert!(app.world().resource::<TaunVisitState>().active);
        assert!(app.world().resource::<TaunVisitState>().near_return_pad);
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<crate::the_well_hub::TheWellEntity>>()
                .iter(app.world())
                .count(),
            0
        );

        // Press E on the Return Pad to return cleanly to Sanctuary.
        app.world_mut().resource_mut::<PlayerInput>().interact = true;
        app.update();
        app.world_mut().resource_mut::<PlayerInput>().interact = false;
        app.update();
        assert_eq!(app.world().resource::<HexTravelState>().current, PlaceId::Sanctuary);
        assert!(!app.world().resource::<TaunVisitState>().active);
        assert!(!app.world().resource::<TaunVisitState>().near_return_pad);
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<TaunEntity>>()
                .iter(app.world())
                .count(),
            0,
            "leaving TAUN must despawn every hub entity"
        );
    }

    #[test]
    fn ht1_old_save_backward_compat_and_place_id_roundtrip() {
        assert_eq!(serde_json::from_str::<PlaceId>("\"Sanctuary\"").unwrap(), PlaceId::Sanctuary);
        assert_eq!(serde_json::from_str::<PlaceId>("\"Heartwood\"").unwrap(), PlaceId::Heartwood);
        assert_eq!(serde_json::from_str::<PlaceId>("\"Depths\"").unwrap(), PlaceId::Depths);
        assert_eq!(serde_json::from_str::<PlaceId>("\"TheWell\"").unwrap(), PlaceId::TheWell);
        let taun_json = serde_json::to_string(&PlaceId::Taun).unwrap();
        assert_eq!(taun_json, "\"taun\"");
        assert_eq!(serde_json::from_str::<PlaceId>(&taun_json).unwrap(), PlaceId::Taun);
        assert_eq!(
            serde_json::from_str::<PlaceId>("\"UnknownFutureHub\"").unwrap(),
            PlaceId::Sanctuary
        );
    }

    fn scenery(app: &mut App) -> (Entity, Entity, Entity) {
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
        (shrine, traveler, node)
    }

    fn all_hidden(app: &App, ids: (Entity, Entity, Entity)) -> bool {
        [ids.0, ids.1, ids.2]
            .iter()
            .all(|&e| app.world().get::<Visibility>(e) == Some(&Visibility::Hidden))
    }

    #[test]
    fn ht1_hides_and_restores_sanctuary_scenery_in_taun() {
        let mut app = taun_test_app(PlaceId::Sanctuary);
        let ids = scenery(&mut app);
        let (shrine, traveler, node) = ids;
        app.update();
        assert!(!all_hidden(&app, ids));

        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Taun;
        app.update();
        assert_eq!(app.world().get::<Visibility>(shrine), Some(&Visibility::Hidden));
        assert_eq!(app.world().get::<Visibility>(traveler), Some(&Visibility::Hidden));
        assert_eq!(app.world().get::<Visibility>(node), Some(&Visibility::Hidden));

        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary;
        app.update();
        assert_eq!(app.world().get::<Visibility>(shrine), Some(&Visibility::Inherited));
        assert_eq!(app.world().get::<Visibility>(traveler), Some(&Visibility::Inherited));
        assert_eq!(app.world().get::<Visibility>(node), Some(&Visibility::Inherited));

        for other in [PlaceId::Heartwood, PlaceId::Depths] {
            app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Taun;
            app.update();
            assert!(all_hidden(&app, ids), "hidden in TAUN before {other:?}");
            app.world_mut().resource_mut::<HexTravelState>().current = other;
            app.update();
            assert_eq!(app.world().get::<Visibility>(shrine), Some(&Visibility::Inherited), "{other:?}");
            assert_eq!(app.world().get::<Visibility>(traveler), Some(&Visibility::Inherited), "{other:?}");
            assert_eq!(app.world().get::<Visibility>(node), Some(&Visibility::Inherited), "{other:?}");
        }

        // Sanctuary, Heartwood and Depths on their own are never touched.
        for other in [PlaceId::Sanctuary, PlaceId::Heartwood, PlaceId::Depths] {
            app.world_mut().resource_mut::<HexTravelState>().current = other;
            app.world_mut().entity_mut(shrine).insert(Visibility::Visible);
            app.world_mut().entity_mut(traveler).insert(Visibility::Visible);
            app.update();
            assert_eq!(app.world().get::<Visibility>(shrine), Some(&Visibility::Visible), "{other:?}");
            assert_eq!(app.world().get::<Visibility>(traveler), Some(&Visibility::Visible), "{other:?}");
        }
    }

    #[test]
    fn ht1_hub_hop_between_taun_and_the_well_keeps_sanctuary_scenery_hidden() {
        let mut app = taun_test_app(PlaceId::Sanctuary);
        app.add_plugins(crate::the_well_hub::TheWellHubPlugin);
        let ids = scenery(&mut app);
        app.update();

        for (from, to) in [
            (PlaceId::TheWell, PlaceId::Taun),
            (PlaceId::Taun, PlaceId::TheWell),
        ] {
            app.world_mut().resource_mut::<HexTravelState>().current = from;
            app.update();
            assert!(all_hidden(&app, ids), "hidden in {from:?}");
            app.world_mut().resource_mut::<HexTravelState>().current = to;
            app.update();
            app.update();
            assert!(all_hidden(&app, ids), "still hidden after {from:?} -> {to:?}");
        }
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary;
        app.update();
        for e in [ids.0, ids.1, ids.2] {
            assert_eq!(app.world().get::<Visibility>(e), Some(&Visibility::Inherited));
        }

        // The Well alone still hides and restores exactly as before.
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::TheWell;
        app.update();
        assert!(all_hidden(&app, ids));
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Heartwood;
        app.update();
        for e in [ids.0, ids.1, ids.2] {
            assert_eq!(app.world().get::<Visibility>(e), Some(&Visibility::Inherited));
        }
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
                crate::map_minimap::WorldHubPinBtn(PlaceId::Taun),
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
    fn ht1_world_map_taun_click_respects_settled_book_and_bind() {
        // Not settled, book held.
        let (mut app, pin) = hub_click_app(false, true, true);
        press_hub(&mut app, pin, PlaceId::Taun);
        assert_eq!(app.world().resource::<HexTravelState>().current, PlaceId::Sanctuary, "TAUN without settled");
        assert_eq!(app.world().resource::<crate::map_minimap::MapState>().place, PlaceId::Sanctuary, "TAUN without settled");

        // Settled, no book.
        let (mut app, pin) = hub_click_app(true, false, true);
        press_hub(&mut app, pin, PlaceId::Taun);
        assert_eq!(app.world().resource::<HexTravelState>().current, PlaceId::Sanctuary, "TAUN without book");
        assert_eq!(app.world().resource::<crate::map_minimap::MapState>().place, PlaceId::Sanctuary, "TAUN without book");

        // LivedHourBind missing must not bypass the gate, even with Settled + book.
        let (mut app, pin) = hub_click_app(true, true, false);
        press_hub(&mut app, pin, PlaceId::Taun);
        assert_eq!(app.world().resource::<HexTravelState>().current, PlaceId::Sanctuary);
        assert_eq!(app.world().resource::<crate::map_minimap::MapState>().place, PlaceId::Sanctuary);

        // Settled + book + bind: TAUN is reachable from the World Map.
        let (mut app, pin) = hub_click_app(true, true, true);
        press_hub(&mut app, pin, PlaceId::Taun);
        assert_eq!(app.world().resource::<HexTravelState>().current, PlaceId::Taun);
        assert_eq!(app.world().resource::<crate::map_minimap::MapState>().place, PlaceId::Taun);
    }

    #[test]
    fn ht1_taun_does_not_track_or_prompt_hidden_sanctuary_nodes() {
        use crate::first_harvest_epiphany::{
            update_world_care_prompt, FirstHarvestEpiphany, WorldCarePromptRoot,
        };
        use crate::first_session_guidance::{FirstSessionGuidance, GuidanceObjective};
        use crate::mercy_harvest_nodes::{MercyHarvestNode, MercyHarvestNodesPlugin, NearbyMercyNode};

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .insert_resource(HexTravelState {
                current: PlaceId::Sanctuary,
            })
            .insert_resource(SoftPresence {
                position: Vec3::new(0.0, 0.9, 8.2),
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
        // A Sanctuary mercy node sitting on the TAUN arrival spot.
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
                Transform::from_xyz(0.0, 0.9, 8.2),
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
        assert_eq!(nearby.entity, Some(node), "Sanctuary still tracks its node");
        assert!(nearby.in_range, "Sanctuary node on the spot is in reach");
        assert!(nearby.nodes_exist);
        assert_eq!(
            prompt_vis(&mut app),
            Visibility::Visible,
            "Sanctuary care prompt still shows"
        );

        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Taun;
        app.update();
        let nearby = app.world().resource::<NearbyMercyNode>();
        assert_eq!(nearby.entity, None, "TAUN must not track a Sanctuary node");
        assert!(!nearby.in_range, "TAUN must not put a Sanctuary node in reach");
        assert!(!nearby.nodes_exist);
        assert_eq!(
            prompt_vis(&mut app),
            Visibility::Hidden,
            "TAUN hides the Sanctuary care prompt"
        );

        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary;
        app.update();
        let nearby = app.world().resource::<NearbyMercyNode>();
        assert_eq!(nearby.entity, Some(node), "leaving TAUN restores tracking");
        assert!(nearby.in_range);
        assert_eq!(
            prompt_vis(&mut app),
            Visibility::Visible,
            "leaving TAUN restores the Sanctuary care prompt"
        );
    }

    #[test]
    fn taun_arch_deck_footprint_is_auroral_trident_not_circular() {
        let [cx, cz] = TAUN_DECK_SCALE_CENTER;
        let radii: Vec<f32> = TAUN_DECK_OUTLINE
            .iter()
            .map(|&[x, z]| ((x - cx) * (x - cx) + (z - cz) * (z - cz)).sqrt())
            .collect();
        let min = radii.iter().copied().fold(f32::INFINITY, f32::min);
        let max = radii.iter().copied().fold(0.0, f32::max);
        assert!(max - min > 8.0, "outline radii vary {min}..{max}");
        // North astrolabe prow, twin swept wing tips, south arrival finger.
        for (x, z) in [(0.0, -31.5), (31.0, -14.0), (-31.0, -14.0), (0.0, 26.0)] {
            assert!(taun_deck_contains(Vec2::new(x, z)), "trident lobe ({x}, {z})");
        }
        // Recessed docking-bay notches between the prow and each wing.
        for (x, z) in [(14.5, -25.0), (-14.5, -25.0)] {
            assert!(!taun_deck_contains(Vec2::new(x, z)), "docking notch ({x}, {z}) should be cut in");
        }
        // Old circular plate corners and the gaps beside the south finger are outside.
        for (x, z) in [(22.0, 20.0), (-22.0, 20.0), (20.0, -31.0), (-20.0, -31.0), (12.0, 22.0), (-12.0, 22.0)] {
            assert!(!taun_deck_contains(Vec2::new(x, z)), "({x}, {z}) should be off the trident deck");
        }
        let tris = triangulate(&TAUN_DECK_OUTLINE);
        assert_eq!(tris.len(), TAUN_DECK_OUTLINE.len() - 2, "deck triangulates fully");
        let tris = triangulate(&TAUN_NORTH_TERRACE);
        assert_eq!(tris.len(), TAUN_NORTH_TERRACE.len() - 2, "terrace triangulates fully");
        for &[x, z] in TAUN_NORTH_TERRACE.iter() {
            assert!(taun_deck_walkable(Vec2::new(x, z), 0.8), "terrace vertex ({x}, {z}) off deck");
        }
    }

    #[test]
    fn taun_arch_spawn_pad_liaison_and_quest_nodes_are_walkable() {
        assert!(taun_deck_walkable(Vec2::new(TAUN_SPAWN_POS.x, TAUN_SPAWN_POS.z), 1.0));
        assert!(taun_deck_walkable(Vec2::from_array(RETURN_PAD_SPOT), 1.0));
        assert!(taun_deck_walkable(Vec2::from_array(LIAISON_DAIS_SPOT), 1.0));
        assert!(taun_deck_walkable(Vec2::from_array(COMMAND_SPIRE_SPOT), 1.0));
        for (i, &[x, z]) in crate::quest_taun::BEACON_SPOTS.iter().enumerate() {
            let p = Vec2::new(x, z);
            assert!(taun_deck_walkable(p, 1.0), "beacon {i} off deck");
            assert!(point_clear_of_solids(x, z, 0.7), "beacon {i} in a solid");
        }
        for spot in HANGAR_BAY_SPOTS {
            assert!(taun_deck_contains(Vec2::from_array(spot)));
        }
        assert!(taun_deck_contains(Vec2::from_array(RESONANCE_CHAMBER_SPOT)));
        // Straight walk from the south finger spawn north past the core to the Liaison.
        for step in 0..=40 {
            let z = 8.2 - step as f32 * 0.445;
            assert!(taun_deck_walkable(Vec2::new(0.0, z), 0.5), "avenue off deck at z={z}");
        }
        // Walk out onto the south arrival finger and both wing tips.
        for step in 0..=30 {
            let z = 8.2 + step as f32 * 0.55;
            assert!(taun_deck_walkable(Vec2::new(0.0, z), 0.5), "south finger off deck at z={z}");
        }
        for step in 0..=28 {
            let x = step as f32;
            assert!(taun_deck_contains(Vec2::new(x, -13.0)), "east wing at x={x}");
            assert!(taun_deck_contains(Vec2::new(-x, -13.0)), "west wing at x={x}");
        }
        // Spawn sightline north stays free of solids.
        for step in 0..=10 {
            let z = 8.2 - step as f32 * 0.42;
            assert!(point_clear_of_solids(0.0, z, 0.55), "sightline blocked at z={z}");
        }
    }

    #[test]
    fn taun_arch_every_solid_and_decorative_pylon_inside_trident_deck() {
        for (c, r) in taun_solids() {
            assert!(taun_deck_contains(c), "{c:?} center off deck");
            assert!(
                taun_deck_edge_distance(c) >= r,
                "{c:?} r={r} footprint overhangs the trident deck"
            );
        }
        let solids: Vec<_> = taun_solids().collect();
        for [x, z] in TAUN_OBS_PYLON_SPOTS {
            let p = Vec2::new(x, z);
            assert!(taun_deck_contains(p), "observation pylon ({x}, {z}) off deck");
            // Hex plinth circumradius 1.15 m; the whole plinth stays on the deck.
            assert!(taun_deck_edge_distance(p) >= 1.15, "observation pylon ({x}, {z}) plinth over edge");
            for (c, r) in &solids {
                assert!(p.distance(*c) >= r + 1.15, "observation pylon ({x}, {z}) overlaps solid {c:?}");
            }
        }
        // Return pad pylons, standards and liaison standards stand on the deck.
        for (x, z) in [(-3.05, 8.2), (3.05, 8.2), (-4.6, 4.4), (4.6, 4.4), (-2.6, -10.1), (2.6, -10.1)] {
            assert!(taun_deck_walkable(Vec2::new(x, z), 0.3), "decor ({x}, {z}) off deck");
        }
        // Resonator pylons and conduit lamps beside the east chamber.
        let [ex, ez] = RESONANCE_CHAMBER_SPOT;
        for dz in [-6.2, 6.2] {
            for dx in [-0.6, -2.6] {
                let p = Vec2::new(ex + dx, ez + dz);
                assert!(taun_deck_walkable(p, 0.3), "resonator decor {p:?} off deck");
            }
        }
        // Hangar bay corner columns.
        for [mx, mz] in HANGAR_BAY_SPOTS {
            for (dx, dz) in [(-2.3, -2.1), (2.3, -2.1), (-2.3, 2.1), (2.3, 2.1)] {
                assert!(taun_deck_contains(Vec2::new(mx + dx, mz + dz)), "hangar column off deck");
            }
        }
        // Conduit tips stay on the deck.
        for e in TAUN_CONDUIT_ENDS {
            assert!(taun_deck_contains(Vec2::from_array(e)), "conduit end {e:?} off deck");
        }
    }

    #[test]
    fn taun_arch_minimap_renders_auroral_trident_silhouette() {
        use crate::map_minimap::charted_floor_color;
        let void = charted_floor_color(PlaceId::Taun, 60.0, 60.0);
        for (x, z) in [(14.5, -25.0), (-14.5, -25.0), (22.0, 20.0), (-22.0, 20.0), (12.0, 22.0), (0.0, -35.0)] {
            assert_eq!(charted_floor_color(PlaceId::Taun, x, z), void, "({x}, {z}) off deck is void");
        }
        for (x, z) in [(0.0, -31.5), (31.0, -14.0), (-31.0, -14.0), (0.0, 26.0)] {
            assert_ne!(charted_floor_color(PlaceId::Taun, x, z), void, "({x}, {z}) on a trident lobe");
        }
        // The drawn silhouette matches the 3D deck outline cell by cell.
        for i in -40..=40 {
            for j in -40..=40 {
                let (x, z) = (i as f32 + 0.5, j as f32 + 0.5);
                let drawn = charted_floor_color(PlaceId::Taun, x, z) != void;
                assert_eq!(drawn, taun_deck_contains(Vec2::new(x, z)), "minimap vs deck at ({x}, {z})");
            }
        }
    }

    #[test]
    fn taun_arch_palette_has_no_brown_beige_and_source_is_ascii() {
        for c in TAUN_PALETTE {
            assert!(
                !crate::climate_plane::is_brown_beige_family(Color::srgb(c[0], c[1], c[2])),
                "{c:?} is brown/beige"
            );
        }
        // The old pale-gold ivory and champagne gold fail, so the check is meaningful.
        for old in [[0.88, 0.84, 0.74], [0.86, 0.74, 0.46], [0.93, 0.82, 0.55]] {
            assert!(crate::climate_plane::is_brown_beige_family(Color::srgb(old[0], old[1], old[2])));
        }
        for src in [include_str!("taun_hub.rs"), include_str!("map_minimap.rs")] {
            assert!(src.is_ascii());
            let allow = concat!("#[", "allow(");
            assert!(!src.contains(allow), "allow attribute present");
        }
        assert_eq!(TAUN_TITLE, "TAUN");
        assert_eq!(TAUN_FULL_NAME, "The Auroral Unification Nexus");
        assert!(crate::ore_vein::vein_spots(PlaceId::Taun).is_empty());
        assert!(crate::resource_belts::belts_for(PlaceId::Taun).next().is_none());
    }

    #[test]
    fn taun_arch_outer_ground_is_cool_and_not_brown_beige() {
        // The climate ground plane shows outside the trident parapets (it is
        // lowered, not hidden, so the warm brown sky below the horizon stays
        // covered). Its TAUN colour must not be brown/beige and must be cool.
        let ground = crate::climate_plane::taun_ground_colour();
        assert!(
            !crate::climate_plane::is_brown_beige_family(ground),
            "TAUN outer ground {:?} is brown/beige",
            ground.to_srgba()
        );
        let srgba = ground.to_srgba();
        assert!(srgba.blue > srgba.red + 0.1, "TAUN outer ground is not cool");
        assert!(crate::climate_plane::is_brown_beige_family(Color::srgb(0.80, 0.77, 0.70)));
    }

    #[test]
    fn taun_arch_ground_plane_lowers_in_taun_and_restores_on_exit() {
        let mut app = taun_test_app(PlaceId::Sanctuary);
        let ground = app
            .world_mut()
            .spawn((Name::new("ClimateGround"), Transform::from_xyz(0.0, 0.0, 0.0)))
            .id();
        app.update();
        assert_eq!(app.world().get::<Transform>(ground).unwrap().translation.y, 0.0);
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Taun;
        app.update();
        assert_eq!(app.world().get::<Transform>(ground).unwrap().translation.y, TAUN_GROUND_DROP_Y);
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::TheWell;
        app.update();
        assert_eq!(
            app.world().get::<Transform>(ground).unwrap().translation.y,
            TAUN_GROUND_DROP_Y,
            "hop to The Well keeps the shared lowered height"
        );
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary;
        app.update();
        assert_eq!(app.world().get::<Transform>(ground).unwrap().translation.y, 0.0);
    }

    #[test]
    fn taun_arch_plate_edge_fence_hides_in_taun_and_restores_on_exit() {
        let mut app = taun_test_app(PlaceId::Sanctuary);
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
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Taun;
        app.update();
        assert_eq!(*app.world().get::<Visibility>(edge).unwrap(), Visibility::Hidden);
        assert_eq!(*app.world().get::<Visibility>(other).unwrap(), Visibility::Visible);
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::TheWell;
        app.update();
        assert_eq!(*app.world().get::<Visibility>(edge).unwrap(), Visibility::Visible);
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Taun;
        app.update();
        assert_eq!(*app.world().get::<Visibility>(edge).unwrap(), Visibility::Hidden);
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary;
        app.update();
        assert_eq!(*app.world().get::<Visibility>(edge).unwrap(), Visibility::Visible);
    }

    #[test]
    fn taun_arch_climate_ground_stone_and_fence_are_not_brown_beige() {
        for (name, c) in [
            ("ground", crate::climate_plane::taun_ground_colour()),
            ("stone", crate::climate_plane::taun_stone_colour()),
            ("fence", crate::climate_plane::taun_fence_colour()),
        ] {
            assert!(
                !crate::climate_plane::is_brown_beige_family(c),
                "TAUN {name} {:?} is brown/beige",
                c.to_srgba()
            );
        }
        assert!(crate::climate_plane::is_brown_beige_family(Color::srgb(0.88, 0.84, 0.74)));
        assert!(crate::climate_plane::is_brown_beige_family(Color::srgb(0.86, 0.74, 0.46)));
    }
}
