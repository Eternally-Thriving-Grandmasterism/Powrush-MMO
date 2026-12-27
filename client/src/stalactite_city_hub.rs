//! HUB-STALACTITE-1: hand-made, walkable Cydruid hollows capital hub
//! "Stalactite City" (PlaceId::StalactiteCity, realm 8).
//!
//! Canon grounding (STARTING_AREAS_GDD.md 1.3, 5, 10):
//! - Cydruids are humans housed in cyborg frames (C0 law).
//! - Banner/canon: "Cydruids of Heartwood" (never "Cydruid Conclave").
//! - Look: Orin Hollowell's upside-down stalactite city suspended in Earth's
//!   subterranean hollows -- machined dark slate/obsidian and brushed
//!   bronze/iron stonework, inverted stalactite spire ribs and overhead vault
//!   arches flanking the civic plaza, indigo-violet dusk lighting, and warm
//!   amber forge/beacon lamps with teal-cyan instrument trim.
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

/// Player arrival spot on the south octagonal subterranean transit pad.
pub const STALACTITE_SPAWN_POS: Vec3 = Vec3::new(0.0, 0.9, 14.5);
/// Walkable octagonal machined subterranean plaza radius.
pub const DECK_RADIUS: f32 = 22.5;
/// Center of the Cydruid Relay / Heartwood Hollows Spire centerpiece.
pub const CORE_CENTER: [f32; 2] = [0.0, 0.0];
/// South octagonal arrival / return pad coordinates (x, z).
pub const RETURN_PAD_SPOT: [f32; 2] = [0.0, 14.5];
/// Interaction reach on the return pad.
pub const RETURN_PAD_REACH: f32 = 3.6;
/// Frame Steward dais coordinates (canon office, ready for Cydruid quest hooks).
pub const STEWARD_DAIS_SPOT: [f32; 2] = [0.0, -7.2];

/// Now-card subtitle combined with place_label ("Stalactite City") via place_clarity_line.
pub const ARRIVAL_LINE: &str = "Cydruids of Heartwood";
/// Prompt shown on the Now card and arrival pad.
pub const RETURN_PAD_PROMPT: &str = "E return to Sanctuary";

/// Static collision circles (center xz, radius m) for Stalactite City architectural props.
pub const STALACTITE_SOLIDS: [([f32; 2], f32); 13] = [
    // Central Heartwood Hollows Spire plinth
    ([0.0, 0.0], 2.9),
    // 8 octagonal perimeter stalactite anchor piers (r = 20.8)
    ([20.8, 0.0], 1.25),
    ([14.71, 14.71], 1.25),
    ([0.0, 20.8], 1.25),
    ([-14.71, 14.71], 1.25),
    ([-20.8, 0.0], 1.25),
    ([-14.71, -14.71], 1.25),
    ([0.0, -20.8], 1.25),
    ([14.71, -14.71], 1.25),
    // North Hollows Descent Arch twin piers
    ([-4.6, -15.2], 1.15),
    ([4.6, -15.2], 1.15),
    // West Frame-Forge hearth pedestal
    ([-13.5, 0.0], 1.85),
    // East Hollow Cartography relay console
    ([13.5, 0.0], 1.75),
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

fn spawn_stalactite_city_geometry(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    // Cydruid Hollows palette (STARTING_AREAS_GDD.md 1.3 & 5):
    // Machined dark slate/obsidian, brushed bronze/iron stonework, teal-metal
    // instrument trim, warm amber forge/beacon lamps, indigo-violet dusk mood.
    let mat_obsidian_deck = materials.add(StandardMaterial {
        base_color: Color::srgb(0.14, 0.15, 0.21),
        perceptual_roughness: 0.46,
        metallic: 0.34,
        ..default()
    });
    let mat_dark_slate = materials.add(StandardMaterial {
        base_color: Color::srgb(0.21, 0.23, 0.30),
        perceptual_roughness: 0.50,
        metallic: 0.26,
        ..default()
    });
    let mat_iron_frame = materials.add(StandardMaterial {
        base_color: Color::srgb(0.32, 0.35, 0.42),
        perceptual_roughness: 0.38,
        metallic: 0.68,
        ..default()
    });
    let mat_brushed_bronze = materials.add(StandardMaterial {
        base_color: Color::srgb(0.74, 0.54, 0.28),
        perceptual_roughness: 0.32,
        metallic: 0.78,
        ..default()
    });
    let mat_teal_trim = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.62, 0.68),
        emissive: LinearRgba::new(0.28, 1.35, 1.50, 1.0),
        perceptual_roughness: 0.24,
        metallic: 0.35,
        ..default()
    });
    let mat_amber_lamp = materials.add(StandardMaterial {
        base_color: Color::srgb(0.98, 0.72, 0.30),
        emissive: LinearRgba::new(3.2, 1.75, 0.42, 1.0),
        perceptual_roughness: 0.18,
        ..default()
    });
    let mat_amber_conduit = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.60, 0.22),
        emissive: LinearRgba::new(1.55, 0.85, 0.20, 1.0),
        perceptual_roughness: 0.28,
        metallic: 0.45,
        ..default()
    });

    // 1. Main octagonal machined subterranean plaza deck & concentric trim rings
    let deck_mesh = meshes.add(frustum_mesh(DECK_RADIUS + 0.6, DECK_RADIUS, 0.55, 8));
    spawn_part(
        commands,
        deck_mesh,
        mat_obsidian_deck.clone(),
        Transform::from_xyz(0.0, -0.55, 0.0),
        "StalactitePlazaDeck",
    );

    let outer_parapet = meshes.add(ring_mesh(DECK_RADIUS - 0.8, DECK_RADIUS + 0.2, 1.05, 8));
    spawn_part(
        commands,
        outer_parapet,
        mat_dark_slate.clone(),
        Transform::from_xyz(0.0, 0.0, 0.0),
        "StalactiteOuterParapet",
    );
    let bronze_rim = meshes.add(ring_mesh(DECK_RADIUS - 0.95, DECK_RADIUS - 0.75, 1.18, 8));
    spawn_part(
        commands,
        bronze_rim,
        mat_brushed_bronze.clone(),
        Transform::from_xyz(0.0, 0.0, 0.0),
        "StalactiteParapetBronzeRim",
    );

    // Concentric bronze & amber deck rings
    let inner_ring = meshes.add(ring_mesh(6.4, 7.0, 0.06, 8));
    spawn_part(
        commands,
        inner_ring,
        mat_brushed_bronze.clone(),
        Transform::from_xyz(0.0, 0.0, 0.0),
        "StalactiteInnerBronzeRing",
    );
    let mid_conduit_ring = meshes.add(ring_mesh(12.2, 12.55, 0.05, 8));
    spawn_part(
        commands,
        mid_conduit_ring,
        mat_amber_conduit.clone(),
        Transform::from_xyz(0.0, 0.0, 0.0),
        "StalactiteMidAmberRing",
    );

    // Radial machined bronze bridge channels (N-S and E-W)
    let ns_channel = meshes.add(slab_mesh(2.6, 0.06, 36.0));
    spawn_part(
        commands,
        ns_channel,
        mat_dark_slate.clone(),
        Transform::from_xyz(0.0, 0.01, 0.0),
        "StalactiteNsBridgePath",
    );
    let ew_channel = meshes.add(slab_mesh(34.0, 0.06, 2.6));
    spawn_part(
        commands,
        ew_channel,
        mat_dark_slate.clone(),
        Transform::from_xyz(0.0, 0.01, 0.0),
        "StalactiteEwBridgePath",
    );
    let ns_strip = meshes.add(slab_mesh(0.28, 0.08, 35.0));
    spawn_part(
        commands,
        ns_strip,
        mat_amber_conduit.clone(),
        Transform::from_xyz(0.0, 0.01, 0.0),
        "StalactiteNsAmberStrip",
    );
    let ew_strip = meshes.add(slab_mesh(33.0, 0.08, 0.28));
    spawn_part(
        commands,
        ew_strip,
        mat_amber_conduit.clone(),
        Transform::from_xyz(0.0, 0.01, 0.0),
        "StalactiteEwAmberStrip",
    );

    // 2. Central Cydruid Relay / Heartwood Hollows Spire Centerpiece
    let core_plinth = meshes.add(frustum_mesh(3.1, 2.5, 0.9, 8));
    spawn_part(
        commands,
        core_plinth,
        mat_dark_slate.clone(),
        Transform::from_xyz(0.0, 0.0, 0.0),
        "StalactiteCorePlinth",
    );
    let core_collar = meshes.add(ring_mesh(2.15, 2.6, 0.24, 8));
    spawn_part(
        commands,
        core_collar,
        mat_brushed_bronze.clone(),
        Transform::from_xyz(0.0, 0.9, 0.0),
        "StalactiteCoreBronzeCollar",
    );
    let core_shaft = meshes.add(frustum_mesh(1.15, 0.72, 4.4, 8));
    spawn_part(
        commands,
        core_shaft,
        mat_iron_frame.clone(),
        Transform::from_xyz(0.0, 0.9, 0.0),
        "StalactiteCoreShaft",
    );
    let core_teal_band = meshes.add(ring_mesh(0.88, 1.18, 0.28, 8));
    spawn_part(
        commands,
        core_teal_band,
        mat_teal_trim.clone(),
        Transform::from_xyz(0.0, 2.8, 0.0),
        "StalactiteCoreTealTelemetry",
    );
    let core_beacon = meshes.add(octa_beacon_mesh(0.82, 1.15));
    spawn_part(
        commands,
        core_beacon,
        mat_amber_lamp.clone(),
        Transform::from_xyz(0.0, 5.9, 0.0),
        "StalactiteCoreAmberBeacon",
    );

    // Suspended upside-down central Heartwood Hollows Stalactite Capstone overhead!
    let central_hanging_spire = meshes.add(inverted_stalactite_mesh(4.6, 9.2, 8));
    spawn_part(
        commands,
        central_hanging_spire,
        mat_dark_slate.clone(),
        Transform::from_xyz(0.0, 17.6, 0.0),
        "StalactiteCentralInvertedCapstone",
    );
    let central_hanging_bronze = meshes.add(ring_mesh(3.2, 4.8, 0.55, 8));
    spawn_part(
        commands,
        central_hanging_bronze,
        mat_brushed_bronze.clone(),
        Transform::from_xyz(0.0, 16.8, 0.0),
        "StalactiteCapstoneBronzeCrown",
    );
    let central_hanging_amber = meshes.add(ring_mesh(1.9, 2.6, 0.35, 8));
    spawn_part(
        commands,
        central_hanging_amber,
        mat_amber_lamp.clone(),
        Transform::from_xyz(0.0, 13.0, 0.0),
        "StalactiteCapstoneAmberRing",
    );
    let central_hanging_teal = meshes.add(ring_mesh(0.95, 1.45, 0.26, 8));
    spawn_part(
        commands,
        central_hanging_teal,
        mat_teal_trim.clone(),
        Transform::from_xyz(0.0, 10.6, 0.0),
        "StalactiteCapstoneTealRing",
    );

    // 3. Eight Octagonal Perimeter Inverted Stalactite Pylons & Overhead Vault Ribs
    let pier_mesh = meshes.add(frustum_mesh(1.25, 0.95, 11.2, 6));
    let pier_cap_mesh = meshes.add(ring_mesh(0.85, 1.35, 0.38, 6));
    let pier_lamp_mesh = meshes.add(octa_beacon_mesh(0.36, 0.58));
    let hanging_stalactite_mesh = meshes.add(inverted_stalactite_mesh(1.95, 6.8, 6));
    let hanging_bronze_ring = meshes.add(ring_mesh(1.15, 1.85, 0.28, 6));
    let vault_rib_mesh = meshes.add(slab_mesh(0.75, 0.85, 16.5));

    for i in 0..8usize {
        let ang = TAU * (i as f32) / 8.0;
        let (ca, sa) = (ang.cos(), ang.sin());
        let px = 20.8 * ca;
        let pz = 20.8 * sa;

        // Machined slate-iron anchor pier
        spawn_part(
            commands,
            pier_mesh.clone(),
            mat_iron_frame.clone(),
            Transform::from_xyz(px, 0.0, pz),
            "StalactitePerimeterPier",
        );
        // Brushed bronze collar on pier
        spawn_part(
            commands,
            pier_cap_mesh.clone(),
            mat_brushed_bronze.clone(),
            Transform::from_xyz(px, 4.2, pz),
            "StalactitePierBronzeCollar",
        );
        // Warm amber forge lamp mounted inward on each pier
        spawn_part(
            commands,
            pier_lamp_mesh.clone(),
            mat_amber_lamp.clone(),
            Transform::from_xyz(19.1 * ca, 4.6, 19.1 * sa),
            "StalactitePierAmberLamp",
        );
        // Hanging inverted stalactite spire suspended from the upper pier cantilever
        spawn_part(
            commands,
            hanging_stalactite_mesh.clone(),
            mat_dark_slate.clone(),
            Transform::from_xyz(16.6 * ca, 15.8, 16.6 * sa),
            "StalactiteSuspendedSpire",
        );
        spawn_part(
            commands,
            hanging_bronze_ring.clone(),
            mat_brushed_bronze.clone(),
            Transform::from_xyz(16.6 * ca, 14.4, 16.6 * sa),
            "StalactiteSuspendedSpireCollar",
        );

        // Overhead vault bridge ribs spanning from alternating piers to central capstone
        if i % 2 == 0 {
            let rx = 12.2 * ca;
            let rz = 12.2 * sa;
            let yaw = (-sa).atan2(ca) + std::f32::consts::FRAC_PI_2;
            spawn_part(
                commands,
                vault_rib_mesh.clone(),
                mat_brushed_bronze.clone(),
                Transform::from_xyz(rx, 14.6, rz)
                    .with_rotation(Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-0.24)),
                "StalactiteOverheadVaultRib",
            );
        }
    }

    // 4. South Octagonal Arrival / Return Pad (E return to Sanctuary)
    let pad_base = meshes.add(frustum_mesh(3.3, 3.0, 0.24, 8));
    spawn_part(
        commands,
        pad_base,
        mat_iron_frame.clone(),
        Transform::from_xyz(RETURN_PAD_SPOT[0], 0.0, RETURN_PAD_SPOT[1]),
        "StalactiteReturnPad",
    );
    let pad_ring = meshes.add(ring_mesh(2.55, 2.95, 0.14, 8));
    spawn_part(
        commands,
        pad_ring,
        mat_amber_lamp.clone(),
        Transform::from_xyz(RETURN_PAD_SPOT[0], 0.22, RETURN_PAD_SPOT[1]),
        "StalactiteReturnPadBeaconRing",
    );
    let pad_teal_inner = meshes.add(ring_mesh(1.5, 1.75, 0.08, 8));
    spawn_part(
        commands,
        pad_teal_inner,
        mat_teal_trim.clone(),
        Transform::from_xyz(RETURN_PAD_SPOT[0], 0.24, RETURN_PAD_SPOT[1]),
        "StalactiteReturnPadTealRing",
    );
    let pad_post = meshes.add(frustum_mesh(0.28, 0.22, 2.6, 6));
    let pad_post_lamp = meshes.add(octa_beacon_mesh(0.26, 0.36));
    for sx in [-3.4_f32, 3.4_f32] {
        spawn_part(
            commands,
            pad_post.clone(),
            mat_brushed_bronze.clone(),
            Transform::from_xyz(sx, 0.0, RETURN_PAD_SPOT[1]),
            "StalactiteReturnPadPylon",
        );
        spawn_part(
            commands,
            pad_post_lamp.clone(),
            mat_amber_lamp.clone(),
            Transform::from_xyz(sx, 2.95, RETURN_PAD_SPOT[1]),
            "StalactiteReturnPadLamp",
        );
    }

    // 5. Frame Steward Dais (canon office, north-central civic terrace)
    let dais_base = meshes.add(frustum_mesh(3.2, 2.8, 0.42, 8));
    spawn_part(
        commands,
        dais_base,
        mat_dark_slate.clone(),
        Transform::from_xyz(STEWARD_DAIS_SPOT[0], 0.0, STEWARD_DAIS_SPOT[1]),
        "StalactiteFrameStewardDais",
    );
    let dais_trim = meshes.add(ring_mesh(2.55, 2.85, 0.12, 8));
    spawn_part(
        commands,
        dais_trim,
        mat_brushed_bronze.clone(),
        Transform::from_xyz(STEWARD_DAIS_SPOT[0], 0.42, STEWARD_DAIS_SPOT[1]),
        "StalactiteStewardDaisTrim",
    );
    let stanchion = meshes.add(frustum_mesh(0.24, 0.18, 2.3, 6));
    for sx in [-2.6_f32, 2.6_f32] {
        spawn_part(
            commands,
            stanchion.clone(),
            mat_iron_frame.clone(),
            Transform::from_xyz(sx, 0.0, STEWARD_DAIS_SPOT[1] - 0.8),
            "StalactiteStewardStanchion",
        );
        spawn_part(
            commands,
            pad_post_lamp.clone(),
            mat_teal_trim.clone(),
            Transform::from_xyz(sx, 2.6, STEWARD_DAIS_SPOT[1] - 0.8),
            "StalactiteStewardTelemetryLamp",
        );
    }

    // 6. North Hollows Descent Arch & Orin Hollowell's Suspended Spire Hall
    let arch_pier = meshes.add(frustum_mesh(1.15, 0.92, 9.2, 6));
    for sx in [-4.6_f32, 4.6_f32] {
        spawn_part(
            commands,
            arch_pier.clone(),
            mat_dark_slate.clone(),
            Transform::from_xyz(sx, 0.0, -15.2),
            "StalactiteNorthArchPier",
        );
        spawn_part(
            commands,
            pier_lamp_mesh.clone(),
            mat_amber_lamp.clone(),
            Transform::from_xyz(sx * 0.78, 5.4, -14.6),
            "StalactiteNorthArchLamp",
        );
    }
    let arch_lintel = meshes.add(slab_mesh(11.6, 1.15, 1.9));
    spawn_part(
        commands,
        arch_lintel,
        mat_brushed_bronze.clone(),
        Transform::from_xyz(0.0, 9.2, -15.2),
        "StalactiteNorthArchLintel",
    );
    let north_hanging_center = meshes.add(inverted_stalactite_mesh(1.65, 5.4, 6));
    spawn_part(
        commands,
        north_hanging_center,
        mat_iron_frame.clone(),
        Transform::from_xyz(0.0, 14.8, -15.2),
        "StalactiteNorthHallSpire",
    );

    // 7. West Frame-Forge & Calibration Bay
    let forge_hearth = meshes.add(frustum_mesh(1.9, 1.55, 1.25, 6));
    spawn_part(
        commands,
        forge_hearth,
        mat_iron_frame.clone(),
        Transform::from_xyz(-13.5, 0.0, 0.0),
        "StalactiteWestFrameForgeHearth",
    );
    let forge_glow = meshes.add(ring_mesh(0.8, 1.45, 0.26, 6));
    spawn_part(
        commands,
        forge_glow,
        mat_amber_lamp.clone(),
        Transform::from_xyz(-13.5, 1.25, 0.0),
        "StalactiteWestForgeEmberRing",
    );
    let forge_hood = meshes.add(inverted_stalactite_mesh(2.2, 4.4, 6));
    spawn_part(
        commands,
        forge_hood,
        mat_brushed_bronze.clone(),
        Transform::from_xyz(-13.5, 9.2, 0.0),
        "StalactiteWestForgeHangingHood",
    );

    // 8. East Hollow Cartography & Relay Alcove
    let carto_base = meshes.add(frustum_mesh(1.8, 1.45, 1.15, 8));
    spawn_part(
        commands,
        carto_base,
        mat_dark_slate.clone(),
        Transform::from_xyz(13.5, 0.0, 0.0),
        "StalactiteEastCartographyConsole",
    );
    let carto_globe = meshes.add(octa_beacon_mesh(0.68, 0.92));
    spawn_part(
        commands,
        carto_globe,
        mat_teal_trim.clone(),
        Transform::from_xyz(13.5, 2.3, 0.0),
        "StalactiteEastCartographyCore",
    );
    let carto_spire = meshes.add(inverted_stalactite_mesh(1.75, 4.2, 8));
    spawn_part(
        commands,
        carto_spire,
        mat_iron_frame.clone(),
        Transform::from_xyz(13.5, 9.2, 0.0),
        "StalactiteEastHangingSpire",
    );

    // 9. Indigo-Violet Dusk + Warm Amber Forge/Beacon Lighting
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
            color: Color::srgb(0.98, 0.68, 0.28),
            intensity: 480_000.0,
            range: 30.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(0.0, 6.2, 0.0),
        StalactiteCityEntity,
        Name::new("StalactiteCoreAmberLight"),
    ));
    commands.spawn((
        PointLight {
            color: Color::srgb(0.96, 0.64, 0.24),
            intensity: 260_000.0,
            range: 18.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(RETURN_PAD_SPOT[0], 3.8, RETURN_PAD_SPOT[1]),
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
}



