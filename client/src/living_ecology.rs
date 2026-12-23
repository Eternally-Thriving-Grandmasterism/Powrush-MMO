/*!
 * Living Ecology — v22.8.0 + Place-mood dress / work-loop rhyme (H-2026-09-11-E2)
 *
 * PersistentWeb.thread_strength remembers mercy across local sessions
 * (abyssal JSON: persistent_thread_strength + 0.15 decay on return).
 *
 * Ecology props dress Place climate the greet may rhyme with — they are
 * NOT persons, NOT owned inventory, NOT a fence. Work-loop feel is the
 * same Tend / Mend care at Place posts (NPC_SCHEDULE_SPEC). Hour finishes
 * if every person is removed.
 *
 * CARD FLESH-ECOLOGY-LOG — the existing startup log may name the Place
 * (`HexTravelState::chip_name`). Absent travel keeps the bare line.
 * No HUD. No Online.
 * Peak memory, cited: walked · tended · week was the bill · yard remembered.
 * Contact: info@Rathor.ai | Yoi ⚡
 */

use bevy::prelude::*;

use crate::climate_plane::{PropMesh, PropMeshFit};
use crate::living_day::{
    greet_by_place_mood, schedule_copy_is_honest, SacredVerb, SchedulePlace, WellMood,
};
use crate::living_practice_loop::SoftPlayerRealm;
use crate::world_answer::{AnswerKind, WorldAnswer};

/// Hoof-to-centre height of the deer (the old capsule's half-extent, 0.16 + 0.55 / 2), so its feet stay where they stood.
pub(crate) const DEER_STAND_Y: f32 = 0.16 + 0.55 * 0.5;
const DEER_NEAR: Vec3 = Vec3::new(1.8, DEER_STAND_Y, 1.4);
const DEER_FAR: Vec3 = Vec3::new(8.5, DEER_STAND_Y, 6.2);

/// Existing startup log. Absent travel keeps this byte for byte.
const ECOLOGY_SEED_LINE: &str = "Heartwood + Spires + Abyssal threads seeded";

/// CARD FLESH-ECOLOGY-LOG — `{place} · {bare}` when a chip is present.
/// `None` returns the bare line. One string on the existing log. No HUD.
fn ecology_startup_line(place: Option<&str>) -> String {
    match place {
        Some(place) => format!("{place} · {ECOLOGY_SEED_LINE}"),
        None => ECOLOGY_SEED_LINE.to_string(),
    }
}

fn stood_chip(travel: Option<&crate::hex_travel::HexTravelState>) -> Option<&'static str> {
    travel.map(|state| state.chip_name())
}

#[derive(Component)]
pub(crate) struct EcologyProp {
    pub(crate) kind: PropKind,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum PropKind {
    Tree,
    Stone,
    Deer,
    Crystal,
    Mycelium,
    Decor,
}

#[derive(Component)]
struct ResonantDeer;

#[derive(Component)]
struct CrystalGlow {
    handle: Handle<StandardMaterial>,
}

#[derive(Component)]
struct MyceliumGlow {
    handle: Handle<StandardMaterial>,
}

#[derive(Resource, Debug)]
struct EcologyState {
    last_kind: AnswerKind,
}

impl Default for EcologyState {
    fn default() -> Self {
        Self {
            last_kind: AnswerKind::Idle,
        }
    }
}

#[derive(Resource, Debug, PartialEq)]
pub struct BiomeFeel {
    pub regen_mul: f32,
    /// Place-honest climate label the greet may rhyme with.
    pub name: &'static str,
    /// Four Places — dress posts schedules / greets prefer.
    pub place: SchedulePlace,
}

impl Default for BiomeFeel {
    fn default() -> Self {
        Self {
            regen_mul: 1.0,
            name: "Sanctuary",
            place: SchedulePlace::Sanctuary,
        }
    }
}

/// Mycelium memory. Lives in data/powrush_local_session.json.
#[derive(Resource, Debug)]
pub struct PersistentWeb {
    pub thread_strength: f32,
}

impl Default for PersistentWeb {
    fn default() -> Self {
        Self {
            thread_strength: 0.28,
        }
    }
}

impl PersistentWeb {
    pub fn apply_decay_on_return(&mut self) {
        // JSON: cross_session_resonance_decay = 0.15
        self.thread_strength = (self.thread_strength * 0.85).clamp(0.05, 1.0);
    }
}

/// SoftPlayerRealm id → Place the ecology dress rhymes with.
pub fn place_for_realm(realm: Option<u8>) -> SchedulePlace {
    match realm.unwrap_or(0) {
        2 => SchedulePlace::Heartwood,
        4 | 1 => SchedulePlace::Threshold,
        3 => SchedulePlace::Depths,
        _ => SchedulePlace::Sanctuary,
    }
}

/// Place-honest BiomeFeel name (greet / climate slab rhyme).
pub fn place_dress_name(place: SchedulePlace) -> &'static str {
    place.name()
}

/// Ecology care work-loop at a Place post: Tend / Mend only (never Take-as-theft).
/// Threshold Tend-not-Take; Depths restore-not-Take (Mend).
pub fn ecology_care_verb(place: SchedulePlace) -> SacredVerb {
    match place {
        SchedulePlace::Sanctuary | SchedulePlace::Heartwood | SchedulePlace::Threshold => {
            SacredVerb::Tend
        }
        SchedulePlace::Depths => SacredVerb::Mend,
    }
}

/// Still-frame ecology work-loop line: post · Tend/Mend (props dress, not persons).
pub fn ecology_work_loop_line(place: SchedulePlace) -> String {
    format!("{} · {}", place.post(), ecology_care_verb(place).name())
}

/// Greet rhyme: Place + well mood on the one HUD (reuses day helper — ecology dress only).
pub fn ecology_greet_rhyme(place: SchedulePlace, mood: WellMood) -> &'static str {
    greet_by_place_mood(place, mood)
}

/// Ecology props are presentation dress — never persons.
pub fn ecology_props_are_persons() -> bool {
    false
}

/// Ecology props are not owned inventory.
pub fn ecology_props_are_owned_inventory() -> bool {
    false
}

/// Ecology props are not a fence / ownership economy.
pub fn ecology_props_are_fence() -> bool {
    false
}

/// Hour-finish bar: ecology dress never strands the hour when persons are removed.
pub fn hour_finishes_without_persons() -> bool {
    true
}

/// Ecology / greet copy refuses crime · ownership · theft · fence · gold · Market · Online.
pub fn ecology_copy_is_honest(s: &str) -> bool {
    schedule_copy_is_honest(s)
}

pub struct LivingEcologyPlugin;

impl Plugin for LivingEcologyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EcologyState>()
            .init_resource::<BiomeFeel>()
            .init_resource::<PersistentWeb>()
            .init_resource::<crate::climate_plane::AmbientcgTexCache>()
            .add_systems(Startup, spawn_ecology)
            .add_systems(
                Update,
                (
                    remember_care,
                    dress_for_climate,
                    move_deer,
                    sing_or_silence_spires,
                    pulse_mycelium,
                ),
            );
    }
}

/// CARD PT-COLLIDE-1 — the five yard tree spots. Spawn and trunk push-out both read this.
pub const YARD_TREE_SPOTS: [Vec3; 5] = [
    Vec3::new(-4.4, 1.2, -1.3),
    Vec3::new(-6.4, 1.2, 2.8),
    Vec3::new(3.0, 1.2, -7.8),
    Vec3::new(6.6, 1.2, 3.2),
    Vec3::new(-3.8, 1.2, 6.0),
];
/// CARD YARD-TREES-1 — yard trees are the field trees (vegetation.rs) at this scale: the same layered spruce and the same broadleaf cluster, only larger.
/// At this scale vegetation::TIER_RISE lands on YARD_TIER_RISE below, and the crown starts YARD_CROWN_BASE above the ground.
pub const YARD_TREE_SCALE: f32 = 1.25;
pub const YARD_CROWN_BASE: f32 = 1.32;
/// CARD YARD-TREES-2 — how far from a yard trunk the widest crown reaches, read from the same numbers the meshes are cut from
/// (vegetation::crown_reach at the yard scale: the broadleaf cluster's farthest lobe plus its largest wobble, or the spruce hem, whichever is wider),
/// and measured against the built meshes by a test. The wood expedition keeps its sites this far from a yard tree.
pub fn yard_crown_reach() -> f32 {
    crate::vegetation::crown_reach(YARD_TREE_SCALE, true).max(crate::vegetation::crown_reach(YARD_TREE_SCALE, false))
}
/// CARD YARD-TREES-2 — the wine wood of every tree trunk the player can touch (the yard trunks and the owned tree with its sapling): one colour, with the bark
/// texture under a tint that lands near wine when the texture is on disk.
pub(crate) fn tree_wood_material(
    color_only: bool,
    asset_server: Option<&AssetServer>,
    tex_cache: Option<&mut crate::climate_plane::AmbientcgTexCache>,
) -> StandardMaterial {
    let wood_mat = crate::climate_plane::ambientcg_tiled_pbr(
        Color::srgb(YARD_WOOD_SRGB[0], YARD_WOOD_SRGB[1], YARD_WOOD_SRGB[2]),
        0.9,
        "Bark012",
        Vec2::new(1.0, 3.0),
        color_only,
        asset_server,
        tex_cache,
    );
    wine_tinted(wood_mat)
}
/// LEVEL-DRESS-1: the tan bark texture times this tint reads as wine wood on screen, not bark brown. A flat (untextured) wood keeps its colour.
/// NITS-1: split out of tree_wood_material so a headless test can reach it (the bark maps are not found under the test asset root).
fn wine_tinted(mut wood_mat: StandardMaterial) -> StandardMaterial {
    if wood_mat.base_color_texture.is_some() {
        wood_mat.base_color = Color::srgb(YARD_WOOD_TEX_TINT[0], YARD_WOOD_TEX_TINT[1], YARD_WOOD_TEX_TINT[2]);
    }
    wood_mat
}
/// CARD PT-COLLIDE-1 — yard trunk radius, the yard trunk scale in the ecology spawn (YARD-TREES-1: the field trunk mesh widened to this).
pub const YARD_TRUNK_R: f32 = 0.22;
/// LEVEL-DRESS-1: the yard trees are layered conifers at every preset. Canopy tier k sits YARD_TIER_RISE[k] above the base tier
/// at vegetation::TIER_SCALE[k] size, so no yard tree is a lone cone.
pub const YARD_TIER_RISE: [f32; 3] = [0.0, 1.0, 1.8];
/// LEVEL-DRESS-1: wine-red wood for the yard trunks and grove logs (the same wood as vegetation trunks), not bark brown.
pub const YARD_WOOD_SRGB: [f32; 3] = [0.30, 0.13, 0.16];
/// LEVEL-DRESS-1: the tint over the bark texture when it is on disk (texture x tint lands near wine, blue over green).
pub const YARD_WOOD_TEX_TINT: [f32; 3] = [0.80, 0.32, 0.80];
/// LEVEL-DRESS-1: a cool slate for the grove-edge rocks, not mud or beige.
pub const DECOR_STONE_SRGB: [f32; 3] = [0.36, 0.40, 0.52];
/// LEVEL-DRESS-1: fallen logs take a lighter wine wood of their own, so no tree material sits off a tree.
pub const LOG_WOOD_SRGB: [f32; 3] = [0.36, 0.12, 0.25]; // YARD-TREES-1: was [0.40, 0.17, 0.24], which read orange in sunlight; a deeper plum-wine
/// LEVEL-DRESS-1: rocks then logs at the grove edges (x, z, yaw), all out of the four lanes and the open centre.
pub const GROVE_EDGE_ROCKS: usize = 4;
pub const GROVE_EDGE_DECOR: [(f32, f32, f32); 7] = [
    (9.5, -7.0, 0.4),
    (-10.0, -6.5, 1.7),
    (-9.0, 8.5, 2.9),
    (10.5, 8.0, 4.2),
    // STONE-FOLIAGE-CLEAR-1 (t3543u): fallen logs rest in the natural forest verge outside
    // Sanctuary's +-28m cobblestone plate rather than lying across paved stone.
    (32.5, -14.0, 0.6),
    (-33.0, -15.5, 2.4),
    (34.5, -7.5, 1.2),
];
/// LEVEL-DRESS-1: tags the grove-edge rocks and logs.
#[derive(Component)]
pub struct GroveDecor;
/// CARD PT-COLLIDE-1 — yard trees show in realm 0 and 2, so only there they push.
pub const fn yard_trees_shown(realm: Option<u8>) -> bool {
    matches!(realm, None | Some(0) | Some(2))
}
/// CARD ROCK-COLLIDE-1 — the three yard rock spots. Spawn and push-out both read this.
pub const YARD_ROCK_SPOTS: [Vec3; 3] = [Vec3::new(4.2, 0.22, -5.5), Vec3::new(-4.8, 0.22, -5.0), Vec3::new(7.0, 0.22, 0.4)];
pub const YARD_ROCK_R: f32 = 0.42 * 1.4 * 1.06;
pub const fn yard_rocks_shown(realm: Option<u8>) -> bool { matches!(realm, Some(1) | Some(4)) }
/// CARD CRYSTAL-SOLID-1 — the four spire spots and radius (the spire `Cylinder`). Spawn, dress and push-out read these.
pub const YARD_CRYSTAL_SPOTS: [Vec3; 4] = [Vec3::new(5.0, 1.8, -6.2), Vec3::new(-5.4, 1.8, -6.8), Vec3::new(7.4, 1.8, 1.6), Vec3::new(-7.2, 1.8, 2.2)];
pub const YARD_CRYSTAL_R: f32 = 0.16;
pub const fn crystals_shown(realm: Option<u8>) -> bool { matches!(realm, Some(1) | Some(4)) }
/// CARD ROCK-SHAPE-1 — rock sphere radius, PROC-KIT-2 jitter and scale. Spawn and the rock push-out both read these.
pub const YARD_ROCK_MESH_R: f32 = 0.42;
pub const YARD_ROCK_JITTER: f32 = 0.06;
pub const YARD_ROCK_SCALE: Vec3 = Vec3::new(1.4, 0.6, 1.1);

/// CARD PROC-KIT-2 — yaw-only variety, hashed from the spawn's own x/z. Spawn and the rock push-out both call this.
pub fn yard_prop_yaw(x: f32, z: f32) -> f32 {
    let mut h = ((x * 10_000.0).round() as i32 as u32).wrapping_mul(0x27D4_EB2F)
        ^ ((z * 10_000.0).round() as i32 as u32).wrapping_mul(0x1656_67B1);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h & 0xFFFF) as f32 / 65535.0 * std::f32::consts::TAU
}

fn spawn_ecology(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut painted: ResMut<Assets<crate::painterly_shader::PainterlyMaterial>>,
    travel: Option<Res<crate::hex_travel::HexTravelState>>,
    settings: Option<Res<crate::local_settings::LocalSettingsState>>,
    mut ramps: Option<ResMut<crate::painterly_mat::PainterlyRampMeshes>>,
    asset_server: Option<Res<AssetServer>>,
    mut tex_cache: Option<ResMut<crate::climate_plane::AmbientcgTexCache>>,
) {
    let preset = settings
        .as_ref()
        .map(|s| s.inner.graphics_preset)
        .unwrap_or(shared::local_settings::GraphicsPreset::Medium);
    let color_only = preset == shared::local_settings::GraphicsPreset::Mobile
        || preset.mesh_lod() == shared::local_settings::MeshLod::Low;
    // CARD VP-MAT-1 — trunk wood stays the earth hue. Canopy walks toward
    // lively valley green with the cheap height ramp.
    // CARD PROC-KIT-2 — in-place organic jitter on a shared mesh. Fixed-seeded
    // per kind (`tag`) and keyed on each vertex's position rounded to 1e-4, so
    // seam and pole twins move together and the mesh stays closed. Only
    // positions scale, by 1 + a·h with h in [−1, 1]: foliage a = 0.04, rocks
    // a = 0.06. Same vertices, same indices. Normals are rebuilt after.
    let jitter = |mesh: &mut Mesh, tag: u32, a: f32| {
        if let Some(bevy::mesh::VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
        {
            for p in positions.iter_mut() {
                let mut h = tag.wrapping_mul(0x9E37_79B9);
                for c in *p {
                    let key = (c * 10_000.0).round() as i32 as u32;
                    h = (h ^ key).wrapping_mul(0x85EB_CA6B);
                    h ^= h >> 13;
                }
                h = h.wrapping_mul(0x2C1B_3C6D);
                h ^= h >> 12;
                let unit = (h & 0xFFFF) as f32 / 65535.0 * 2.0 - 1.0;
                let s = 1.0 + a * unit;
                p[0] *= s;
                p[1] *= s;
                p[2] *= s;
            }
        }
        mesh.compute_normals(); // smooth on an indexed mesh, flat on the shaped rock soup
    };
    // CARD YARD-TREES-1 — the yard trunk, spruce tier and broadleaf lobe are the vegetation meshes, one look for yard and field.
    // The trunk is the field trunk widened to YARD_TRUNK_R and stretched to 2.4 m; the canopy parts carry the painterly height ramp.
    let tree_segments = crate::vegetation::lod_segments(crate::vegetation::vegetation_plan(preset), crate::vegetation::VegLodTier::Fine);
    let trunk = meshes.add(crate::vegetation::veg_mesh(crate::vegetation::VegPart::Trunk, tree_segments));
    let mut crown_meshes = Vec::new();
    for part in [crate::vegetation::VegPart::Canopy, crate::vegetation::VegPart::Round] {
        let handle = meshes.add(crate::vegetation::prototype_mesh(part, tree_segments, preset));
        crate::painterly_mat::remember_ramp(&mut ramps, &handle, crate::painterly_mat::PainterlyRole::Foliage);
        crown_meshes.push(handle);
    }
    let spruce_leaf = painted.add(crate::painterly_mat::painterly_material(
        crate::painterly_mat::PainterlyRole::Foliage,
        crate::vegetation::part_authored(crate::vegetation::VegPart::Canopy),
        preset,
    ));
    let round_leaf = painted.add(crate::painterly_mat::painterly_material(
        crate::painterly_mat::PainterlyRole::Foliage,
        crate::vegetation::part_authored(crate::vegetation::VegPart::Round),
        preset,
    ));
    let wood = materials.add(tree_wood_material(color_only, asset_server.as_deref(), tex_cache.as_deref_mut()));
    for pos in YARD_TREE_SPOTS {
        let ground = Vec3::new(pos.x, pos.y - 1.2, pos.z);
        commands.spawn((
            (
                Mesh3d(trunk.clone()),
                MeshMaterial3d(wood.clone()),
                Transform::from_translation(ground).with_scale(Vec3::new(YARD_TRUNK_R / crate::vegetation::TRUNK_RADIUS, 2.4 / crate::vegetation::TRUNK_HEIGHT, YARD_TRUNK_R / crate::vegetation::TRUNK_RADIUS)),
            ),
            EcologyProp { kind: PropKind::Tree },
            // YARD-TREES-1: no glb trunk swap. The Kenney trunk is a square red post; the lathe trunk flares at the root and tapers like the field trunks.
            crate::vegetation::CamTrunk,
        ));
        let yaw = Quat::from_rotation_y(yard_prop_yaw(pos.x, pos.z));
        // Each crown part is (mesh, leaf, sideways x, rise, sideways z, scale): three stacked spruce tiers, or three broadleaf lobes in a cluster.
        let crown: Vec<(usize, f32, f32, f32, f32)> = if crate::vegetation::tree_is_round(pos.x, pos.z) {
            crate::vegetation::CROWN_LOBES.iter().map(|l| (1, l.0 * YARD_TREE_SCALE, l.1 * YARD_TREE_SCALE, l.2 * YARD_TREE_SCALE, l.3)).collect()
        } else {
            YARD_TIER_RISE.into_iter().zip(crate::vegetation::TIER_SCALE).take(crate::vegetation::CANOPY_TIERS as usize).map(|(rise, scale)| (0, 0.0, rise, 0.0, scale)).collect()
        };
        for (tier_idx, (which, dx, rise, dz, scale)) in crown.into_iter().enumerate() {
            let (leaf, authored) = if which == 0 {
                (spruce_leaf.clone(), crate::vegetation::part_authored(crate::vegetation::VegPart::Canopy))
            } else {
                (round_leaf.clone(), crate::vegetation::part_authored(crate::vegetation::VegPart::Round))
            };
            let twist = if which == 0 { 0.72 } else { 1.15 };
            commands.spawn((
                (
                    Mesh3d(crown_meshes[which].clone()),
                    MeshMaterial3d(leaf),
                    Transform::from_translation(ground + Vec3::new(dx, YARD_CROWN_BASE + rise, dz))
                        .with_rotation(yaw * Quat::from_rotation_y(tier_idx as f32 * twist))
                        .with_scale(Vec3::splat(YARD_TREE_SCALE * scale)),
                ),
                EcologyProp { kind: PropKind::Tree },
                crate::painterly_mat::PainterlyMat {
                    role: crate::painterly_mat::PainterlyRole::Foliage,
                    authored,
                },
            ));
        }
    }

    // PLACEHOLDER-SWEEP-1 — a lumpy boulder that fills the old sphere's collider box, still with the PROC-KIT-2 jitter.
    let mut rock_mesh = crate::prop_shapes::rock_mesh(YARD_ROCK_MESH_R);
    jitter(&mut rock_mesh, 2, YARD_ROCK_JITTER);
    let _ = rock_mesh.generate_tangents();
    let rock = meshes.add(rock_mesh);
    let stone = materials.add(crate::climate_plane::ambientcg_tiled_pbr(
        Color::srgb(0.32, 0.30, 0.28),
        0.95,
        "Rock022",
        Vec2::ONE,
        color_only,
        asset_server.as_deref(),
        tex_cache.as_deref_mut(),
    ));
    for pos in YARD_ROCK_SPOTS {
        commands.spawn((
            (
                Mesh3d(rock.clone()),
                MeshMaterial3d(stone.clone()),
                Transform::from_translation(pos)
                    .with_scale(YARD_ROCK_SCALE)
                    .with_rotation(Quat::from_rotation_y(yard_prop_yaw(pos.x, pos.z))),
            ),
            EcologyProp {
                kind: PropKind::Stone,
            },
        ));
    }

    let decor_stone = materials.add(StandardMaterial {
        base_color: Color::srgb(DECOR_STONE_SRGB[0], DECOR_STONE_SRGB[1], DECOR_STONE_SRGB[2]),
        perceptual_roughness: 0.9,
        ..default()
    });
    // CARD YARD-TREES-1 — a tapered, swelling fallen log with a cut end, centred so it lies where the old cylinder lay.
    let mut log_shape = crate::vegetation::log_mesh(tree_segments);
    log_shape.translate_by(Vec3::new(0.0, -1.1, 0.0));
    let log_mesh = meshes.add(log_shape);
    let log_wood = materials.add(StandardMaterial {
        base_color: Color::srgb(LOG_WOOD_SRGB[0], LOG_WOOD_SRGB[1], LOG_WOOD_SRGB[2]),
        perceptual_roughness: 0.85,
        ..default()
    });
    for (i, (x, z, yaw)) in GROVE_EDGE_DECOR.into_iter().enumerate() {
        let is_log = i >= GROVE_EDGE_ROCKS;
        let (mesh, mat, tf) = if is_log {
            let turn = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
            let y = crate::terrain::terrace_height(x, z) + 0.28;
            (log_mesh.clone(), log_wood.clone(), Transform::from_xyz(x, y, z).with_rotation(turn))
        } else {
            (rock.clone(), decor_stone.clone(), Transform::from_xyz(x, 0.18, z).with_scale(YARD_ROCK_SCALE * 0.8).with_rotation(Quat::from_rotation_y(yaw)))
        };
        let mut e = commands.spawn(((Mesh3d(mesh), MeshMaterial3d(mat), tf), EcologyProp { kind: PropKind::Decor }, GroveDecor));
        if !is_log {
            e.insert(PropMesh { rel: "models/kenney-nature-kit/stone_smallFlatA.glb", primitive: 0, fit: PropMeshFit::Stone });
        }
    }

    // PLACEHOLDER-SWEEP-1 — a low-poly deer in logo orange, not an ochre capsule.
    let deer_mesh = meshes.add(crate::prop_shapes::deer_mesh(DEER_STAND_Y));
    let deer_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(crate::prop_shapes::DEER_SRGB[0], crate::prop_shapes::DEER_SRGB[1], crate::prop_shapes::DEER_SRGB[2]),
        perceptual_roughness: 0.65,
        ..default()
    });
    commands.spawn((
        (
            Mesh3d(deer_mesh),
            MeshMaterial3d(deer_mat),
            Transform::from_translation(DEER_FAR),
        ),
        EcologyProp { kind: PropKind::Deer },
        ResonantDeer,
        Name::new("ResonantDeer"),
    ));

    let spire = meshes.add(Cylinder::new(YARD_CRYSTAL_R, 3.6));
    for pos in YARD_CRYSTAL_SPOTS {
        let handle = materials.add(StandardMaterial {
            base_color: Color::srgb(0.55, 0.78, 0.95),
            emissive: LinearRgba::new(0.25, 0.45, 0.70, 1.0),
            perceptual_roughness: 0.18,
            metallic: 0.12,
            ..default()
        });
        commands.spawn((
            (
                Mesh3d(spire.clone()),
                MeshMaterial3d(handle.clone()),
                Transform::from_translation(pos),
            ),
            EcologyProp {
                kind: PropKind::Crystal,
            },
            CrystalGlow { handle },
        ));
    }

    let thread_mesh = meshes.add(Cylinder::new(0.035, 1.0));
    let anchors = [
        Vec3::new(3.6, 0.08, 0.0),
        Vec3::new(-2.4, 0.08, 3.1),
        Vec3::new(1.2, 0.08, -3.4),
    ];
    let pairs = [(0, 1), (1, 2), (2, 0)];
    for (a, b) in pairs {
        let from = anchors[a];
        let to = anchors[b];
        let mid = (from + to) * 0.5;
        let delta = to - from;
        let len = delta.length().max(0.2);
        let dir = delta.normalize();
        let rot = Quat::from_rotation_arc(Vec3::Y, dir);
        let handle = materials.add(StandardMaterial {
            base_color: Color::srgb(0.18, 0.55, 0.42),
            emissive: LinearRgba::new(0.08, 0.35, 0.28, 1.0),
            perceptual_roughness: 0.4,
            ..default()
        });
        commands.spawn((
            (
                Mesh3d(thread_mesh.clone()),
                MeshMaterial3d(handle.clone()),
                Transform {
                    translation: mid,
                    rotation: rot,
                    scale: Vec3::new(1.0, len, 1.0),
                },
            ),
            EcologyProp {
                kind: PropKind::Mycelium,
            },
            MyceliumGlow { handle },
        ));
    }

    let line = ecology_startup_line(stood_chip(travel.as_deref()));
    info!(target: "powrush::ecology", "{line}");
}

fn remember_care(
    answer: Res<WorldAnswer>,
    mut eco: ResMut<EcologyState>,
    mut web: ResMut<PersistentWeb>,
) {
    if !answer.is_changed() || answer.kind == AnswerKind::Idle {
        return;
    }
    eco.last_kind = answer.kind;
    match answer.kind {
        // Tend / Flow care the web; Reserve banks repair-rights for later Mend.
        AnswerKind::Tend | AnswerKind::Flow => {
            web.thread_strength = (web.thread_strength + 0.08).min(1.0);
        }
        AnswerKind::Reserve => {
            web.thread_strength = (web.thread_strength + 0.04).min(1.0);
        }
        AnswerKind::Take => {
            web.thread_strength = (web.thread_strength - 0.05).max(0.0);
        }
        _ => {}
    }
}

fn dress_for_climate(
    realm: Res<SoftPlayerRealm>,
    mut feel: ResMut<BiomeFeel>,
    mut q: Query<(&EcologyProp, &mut Visibility)>,
) {
    let id = realm.current.unwrap_or(0);
    let place = place_for_realm(realm.current);
    feel.set_if_neq(BiomeFeel {
        place,
        name: place_dress_name(place),
        regen_mul: match id {
            4 | 1 => 1.6,
            3 => 1.9,
            2 => 1.0,
            _ => 1.0,
        },
    });
    for (prop, mut vis) in &mut q {
        let show = match prop.kind {
            PropKind::Tree => yard_trees_shown(realm.current),
            PropKind::Stone => yard_rocks_shown(realm.current),
            PropKind::Deer => matches!(id, 0 | 2),
            PropKind::Crystal => crystals_shown(realm.current),
            PropKind::Mycelium => id == 3,
            PropKind::Decor => yard_trees_shown(realm.current),
        };
        vis.set_if_neq(if show { Visibility::Visible } else { Visibility::Hidden });
    }
}

fn move_deer(
    eco: Res<EcologyState>,
    time: Res<Time>,
    bond: Option<Res<crate::companion_bond::CompanionBond>>,
    mut q: Query<&mut Transform, With<ResonantDeer>>,
    settings: Option<Res<crate::local_settings::LocalSettingsState>>,
    realm: Option<Res<SoftPlayerRealm>>,
) {
    if bond.is_some_and(|b| b.mounted) {
        return;
    }
    // Care (Tend / Flow / Reserve→Mend bank) draws the deer near; Take keeps it far.
    let target = match eco.last_kind {
        AnswerKind::Tend | AnswerKind::Flow | AnswerKind::Reserve => DEER_NEAR,
        AnswerKind::Take => DEER_FAR,
        _ => Vec3::new(5.2, DEER_STAND_Y, 3.6),
    };
    let dt = time.delta_secs();
    for mut tf in &mut q {
        let before = tf.translation;
        tf.translation = tf.translation.lerp(target, (1.6 * dt).min(1.0));
        if let Some(turn) = crate::prop_shapes::face_motion(before, tf.translation) { tf.rotation = turn; }
        tf.translation.y = DEER_STAND_Y + crate::terrain::ground_offset(tf.translation.x, tf.translation.z, crate::terrain::live_plan(settings.as_deref()), realm.as_ref().and_then(|r| r.current));
    }
}

fn sing_or_silence_spires(
    eco: Res<EcologyState>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    q: Query<&CrystalGlow>,
) {
    let peak = matches!(
        eco.last_kind,
        AnswerKind::Tend | AnswerKind::Flow | AnswerKind::Reserve
    );
    let silent = matches!(eco.last_kind, AnswerKind::Take);
    let e = if peak {
        LinearRgba::new(0.55, 0.85, 1.2, 1.0)
    } else if silent {
        LinearRgba::new(0.08, 0.12, 0.22, 1.0)
    } else {
        LinearRgba::new(0.25, 0.45, 0.70, 1.0)
    };
    for glow in &q {
        if let Some(mut mat) = materials.get_mut(&glow.handle) {
            mat.emissive = e;
        }
    }
}

fn pulse_mycelium(
    eco: Res<EcologyState>,
    web: Res<PersistentWeb>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    q: Query<&MyceliumGlow>,
) {
    let s = web.thread_strength;
    let surge = matches!(
        eco.last_kind,
        AnswerKind::Tend | AnswerKind::Flow | AnswerKind::Reserve
    );
    let night = matches!(eco.last_kind, AnswerKind::Take);
    let e = if surge {
        LinearRgba::new(0.12 + s * 0.20, 0.45 + s * 0.70, 0.28 + s * 0.40, 1.0)
    } else if night {
        LinearRgba::new(0.02 + s * 0.04, 0.06 + s * 0.10, 0.05 + s * 0.08, 1.0)
    } else {
        LinearRgba::new(0.05 + s * 0.12, 0.18 + s * 0.40, 0.14 + s * 0.28, 1.0)
    };
    for glow in &q {
        if let Some(mut mat) = materials.get_mut(&glow.handle) {
            mat.emissive = e;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mesh_positions(app: &App, handle: &Handle<Mesh>) -> Vec<[f32; 3]> {
        let mesh = app.world().resource::<Assets<Mesh>>().get(handle).expect("mesh");
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|v| v.as_float3())
            .expect("positions")
            .to_vec()
    }

    fn primitive_positions(mesh: Mesh) -> Vec<[f32; 3]> {
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|v| v.as_float3())
            .expect("positions")
            .to_vec()
    }

    /// CARD PROC-KIT-2 — jitter is in place: same count, within 1 ± a of the
    /// primitive, twins stay twins, and something actually moved.
    fn assert_jittered(fresh: &[[f32; 3]], got: &[[f32; 3]], a: f32) {
        assert_eq!(fresh.len(), got.len());
        let len = |p: &[f32; 3]| (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
        let mut moved = false;
        for (i, (f, g)) in fresh.iter().zip(got).enumerate() {
            if len(f) > 1e-6 {
                let r = len(g) / len(f);
                assert!(r >= 1.0 - a - 1e-5 && r <= 1.0 + a + 1e-5, "vertex {i} ratio {r}");
            }
            moved |= f != g;
            for (j, f2) in fresh.iter().enumerate().skip(i + 1) {
                if f == f2 {
                    let g2 = got[j];
                    let d = (g[0] - g2[0]).abs() + (g[1] - g2[1]).abs() + (g[2] - g2[2]).abs();
                    assert!(d < 1e-6, "twins {i}/{j} split by {d}");
                }
            }
        }
        assert!(moved, "jitter left the primitive unchanged");
    }

    /// LEVEL-DRESS-1: every yard tree is a trunk with three canopy tiers that climb and shrink (no glb cone swap at any preset,
    /// see props_wire_f3), and the grove-edge rocks and logs stand out of the four lanes, the open centre and the yard trees.
    #[test]
    fn ld1_yard_trees_are_layered_and_grove_decor_stays_off_the_paths() {
        let mut app = ecology_build();
        let mut q = app.world_mut().query::<(&Transform, &EcologyProp, Option<&crate::painterly_mat::PainterlyMat>)>();
        let mut tiers: Vec<Transform> = q.iter(app.world()).filter(|(_, p, m)| p.kind == PropKind::Tree && m.is_some()).map(|(t, _, _)| *t).collect();
        assert_eq!(tiers.len(), YARD_TREE_SPOTS.len() * crate::vegetation::TIER_SCALE.len());
        tiers.sort_by(|a, b| a.translation.y.total_cmp(&b.translation.y));
        for spot in YARD_TREE_SPOTS {
            // YARD-TREES-1: a broadleaf tree's lobes stand up to 0.7 m to the side, and the next tree is much farther than that.
            let mine: Vec<&Transform> = tiers.iter().filter(|t| (t.translation.x - spot.x).abs() < 1.0 && (t.translation.z - spot.z).abs() < 1.0).collect();
            assert_eq!(mine.len(), 3, "{spot:?} has three canopy tiers");
            assert!(mine.windows(2).all(|w| w[1].translation.y > w[0].translation.y + 0.3 && w[1].scale.x < w[0].scale.x), "{spot:?} tiers climb and shrink");
        }
        let mut d = app.world_mut().query::<(&Transform, &EcologyProp, &GroveDecor)>();
        let decor: Vec<Transform> = d.iter(app.world()).map(|(t, p, _)| { assert!(p.kind == PropKind::Decor); *t }).collect();
        assert_eq!(decor.len(), GROVE_EDGE_DECOR.len());
        for t in decor {
            let xz = Vec2::new(t.translation.x, t.translation.z);
            assert!(!crate::vegetation::in_lane(xz, 0.5), "{xz:?} sits in a lane");
            assert!(xz.length() >= crate::vegetation::YARD_CLEAR, "{xz:?} sits in the open centre");
            assert!(YARD_TREE_SPOTS.iter().all(|s| Vec2::new(s.x, s.z).distance(xz) >= 2.0), "{xz:?} crowds a yard tree");
        }
    }

    fn ecology_build() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_resource::<crate::climate_plane::AmbientcgTexCache>()
            .init_asset::<Image>()
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<crate::painterly_shader::PainterlyMaterial>()
            .add_systems(Startup, spawn_ecology);
        app.finish();
        app.cleanup();
        crate::test_env::single_thread(&mut app);
        app.update();
        app
    }

    /// (canopy mesh, canopy transforms, rock mesh, rock transforms), sorted by x.
    #[allow(clippy::type_complexity)]
    fn yard_canopy_and_rocks(
        app: &mut App,
    ) -> (Handle<Mesh>, Vec<Transform>, Handle<Mesh>, Vec<Transform>) {
        let mut canopy = Vec::new();
        let mut rocks = Vec::new();
        let mut q = app.world_mut().query::<(
            &Mesh3d,
            &Transform,
            &EcologyProp,
            Option<&crate::painterly_mat::PainterlyMat>,
        )>();
        for (mesh, tf, prop, painted) in q.iter(app.world()) {
            match prop.kind {
                PropKind::Tree if painted.is_some() && (tf.scale.x - YARD_TREE_SCALE).abs() < 1e-5 => canopy.push((mesh.0.clone(), *tf)),
                PropKind::Stone => rocks.push((mesh.0.clone(), *tf)),
                _ => {}
            }
        }
        canopy.sort_by(|a, b| a.1.translation.x.total_cmp(&b.1.translation.x));
        rocks.sort_by(|a, b| a.1.translation.x.total_cmp(&b.1.translation.x));
        assert_eq!(canopy.len(), 5);
        assert_eq!(rocks.len(), 3);
        (
            canopy[0].0.clone(),
            canopy.iter().map(|c| c.1).collect(),
            rocks[0].0.clone(),
            rocks.iter().map(|r| r.1).collect(),
        )
    }

    /// CARD PROC-KIT-2 — two builds give the same jittered canopy and rock
    /// meshes and the same yaw; seating and scale stay byte-true.
    #[test]
    fn proc_kit_2_yard_jitter_and_yaw_are_deterministic() {
        let mut first = ecology_build();
        let mut second = ecology_build();
        let (c1, ct1, r1, rt1) = yard_canopy_and_rocks(&mut first);
        let (c2, ct2, r2, rt2) = yard_canopy_and_rocks(&mut second);
        let canopy_a = mesh_positions(&first, &c1);
        let rock_a = mesh_positions(&first, &r1);
        assert_eq!(canopy_a, mesh_positions(&second, &c2));
        assert_eq!(rock_a, mesh_positions(&second, &r2));
        // YARD-TREES-1: the yard crown is the shared vegetation mesh (no per-yard jitter), so it must not be an indexed primitive.
        assert!(first.world().resource::<Assets<Mesh>>().get(&c1).unwrap().indices().is_none(), "the yard crown is not a bare primitive");
        assert_jittered(&primitive_positions(crate::prop_shapes::rock_mesh(0.42)), &rock_a, 0.06); // PLACEHOLDER-SWEEP-1: the shaped boulder, jittered

        assert_eq!(ct1, ct2);
        assert_eq!(rt1, rt2);
        let mut spots: Vec<Vec3> = YARD_TREE_SPOTS.iter().map(|p| *p + Vec3::Y * (YARD_CROWN_BASE - 1.2)).collect();
        spots.sort_by(|a, b| a.x.total_cmp(&b.x));
        for (tf, want) in ct1.iter().zip(&spots) {
            assert_eq!(tf.translation, *want);
            assert_eq!(tf.scale, Vec3::splat(YARD_TREE_SCALE));
        }
        for tf in &rt1 {
            assert_eq!(tf.translation.y, 0.22);
            assert_eq!(tf.scale, Vec3::new(1.4, 0.6, 1.1));
        }
        assert!(ct1.iter().chain(&rt1).any(|tf| tf.rotation != Quat::IDENTITY));
    }

    #[test]
    fn rock_collide_1_spawn_and_visibility_read_rock_consts() {
        let mut app = ecology_build();
        let (_, _, _, rocks) = yard_canopy_and_rocks(&mut app);
        let mut spots = YARD_ROCK_SPOTS.to_vec();
        spots.sort_by(|a, b| a.x.total_cmp(&b.x));
        assert_eq!(rocks.iter().map(|t| t.translation).collect::<Vec<_>>(), spots);
        assert_eq!(YARD_ROCK_R, 0.42 * 1.4 * 1.06);
        let mut spawned = app.world_mut().query_filtered::<Entity, With<EcologyProp>>();
        let ids: Vec<Entity> = spawned.iter(app.world()).collect();
        for e in ids { app.world_mut().entity_mut(e).insert(Visibility::Inherited); }
        app.insert_resource(SoftPlayerRealm { current: None })
            .init_resource::<BiomeFeel>()
            .add_systems(Update, dress_for_climate);
        for realm in [None, Some(0), Some(1), Some(2), Some(3), Some(4)] {
            app.world_mut().resource_mut::<SoftPlayerRealm>().current = realm;
            app.update();
            let mut n = 0;
            let mut q = app.world_mut().query::<(&EcologyProp, &Visibility)>();
            for (prop, vis) in q.iter(app.world()) {
                if prop.kind == PropKind::Stone {
                    n += 1;
                    assert_eq!(*vis == Visibility::Visible, yard_rocks_shown(realm), "{realm:?} {vis:?}");
                }
            }
            assert_eq!(n, 3, "{realm:?}");
        }
    }

    /// CARD ROCK-SHAPE-1 — canopy and rock spawn yaw is the shared `yard_prop_yaw` (PROC-KIT-2 values held). The
    /// jittered rock silhouette on each rock-local axis is within 0.05 m of the collider semi-axes, under the top.
    #[test]
    fn rock_shape_1_spawn_reads_shared_yaw_and_mesh_fits_collider() {
        let mut app = ecology_build();
        let (_, canopy, rock, rocks) = yard_canopy_and_rocks(&mut app);
        for tf in canopy.iter().chain(&rocks) {
            assert_eq!(tf.rotation, Quat::from_rotation_y(yard_prop_yaw(tf.translation.x, tf.translation.z)));
        }
        for (tf, want) in rocks.iter().zip([1.936_105_f32, 2.580_291, 5.639_479]) {
            assert!((yard_prop_yaw(tf.translation.x, tf.translation.z) - want).abs() < 1e-5, "{tf:?}");
        }
        assert_eq!((YARD_ROCK_MESH_R, YARD_ROCK_JITTER, YARD_ROCK_SCALE), (0.42, 0.06, Vec3::new(1.4, 0.6, 1.1)));
        let pts = mesh_positions(&app, &rock);
        let ext = |f: fn(&[f32; 3]) -> f32| pts.iter().map(f).fold(f32::MIN, f32::max);
        let (long, short) = (0.42 * 1.4, 0.42 * 1.1);
        for (got, axis) in [(ext(|p| p[0]) * 1.4, long), (ext(|p| -p[0]) * 1.4, long), (ext(|p| p[2]) * 1.1, short), (ext(|p| -p[2]) * 1.1, short)] {
            assert!((got - axis).abs() <= 0.05, "silhouette {got} vs axis {axis}");
        }
        assert!(0.22 + ext(|p| p[1]) * 0.6 <= 0.48712 + 1e-5);
    }

    /// Leaf / needle green: green clearly leads both other channels.
    fn is_leaf_or_green_skin(c: Color) -> bool {
        let c = c.to_srgba();
        c.green > c.red + 0.08 && c.green > c.blue + 0.08
    }

    /// Bark brown: warm, R > G > B with a clear spread, darker than tan.
    fn is_bark(c: Color) -> bool {
        let c = c.to_srgba();
        c.red > c.green && c.green > c.blue && c.red - c.blue >= 0.12 && c.red <= 0.34
    }


    /// CLASS-KIT-1 - the lance strip (class_kits::LanceTell) reuses the lunge tell's unlit neutral grey. It is one entity with no parent, inside no rig
    /// (the player person, Mira, Ko, Ren, every descendant), it is not leaf, green-skin or bark, and no rig colour (StandardMaterial, painted, or traveler glb
    /// factor) is within the ss1 hue tolerance (0.03 on the normalised linear colour) of it. A green control colour is flagged by the same check.
    #[test]
    fn ck1_the_lance_strip_is_neutral_grey_and_no_rig_wears_it() {
        use crate::class_kits::{ClassKitsPlugin, LanceTell};
        use crate::human_presence::{HumanPresence, HumanPresencePlugin};
        use crate::local_human_sim::LocalHumanSimPlugin;
        use crate::sky_backdrop::SkyBackdropPlugin;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_resource::<crate::climate_plane::AmbientcgTexCache>()
            .init_asset::<Image>()
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<crate::painterly_shader::PainterlyMaterial>()
            .add_plugins((LivingEcologyPlugin, SkyBackdropPlugin, HumanPresencePlugin, LocalHumanSimPlugin, ClassKitsPlugin));
        app.finish();
        app.cleanup();
        app.world_mut().run_schedule(Startup);
        let world = app.world_mut();
        let mut q = world.query_filtered::<Entity, With<LanceTell>>();
        let strips: Vec<Entity> = q.iter(world).collect();
        assert_eq!(strips.len(), 1, "one lance strip");
        let strip = strips[0];
        assert!(world.get::<ChildOf>(strip).is_none(), "the strip is parented to nothing");
        let strip_colour = world.resource::<Assets<StandardMaterial>>().get(&world.get::<MeshMaterial3d<StandardMaterial>>(strip).expect("strip material").0).expect("material").base_color;
        assert!(!is_leaf_or_green_skin(strip_colour) && !is_bark(strip_colour), "the strip is not leaf, green-skin or bark: {:?}", strip_colour.to_srgba());
        let hue = |c: LinearRgba| { let m = c.red.max(c.green).max(c.blue).max(1e-6); [c.red / m, c.green / m, c.blue / m] };
        let strip_hue = hue(strip_colour.to_linear());
        let near = |c: Color| { let l = c.to_linear(); l.red.max(l.green).max(l.blue) > 0.02 && hue(l).iter().zip(&strip_hue).all(|(a, b)| (a - b).abs() < 0.03) };
        let flagged = |c: Color| is_leaf_or_green_skin(c) || is_bark(c);
        assert!(near(strip_colour) && !flagged(strip_colour), "the check sees the strip's own colour, and it is neither green nor bark");
        assert!(flagged(Color::srgb(0.36, 0.84, 0.30)) && !near(Color::srgb(0.36, 0.84, 0.30)), "a green control colour is flagged");
        assert!(flagged(Color::srgb(0.30, 0.22, 0.14)), "and a bark control");
        let mut roots: Vec<(String, Entity)> = Vec::new();
        let mut player = world.query_filtered::<Entity, With<HumanPresence>>();
        roots.extend(player.iter(world).map(|e| ("player".to_string(), e)));
        let mut named = world.query::<(Entity, &Name)>();
        for (e, n) in named.iter(world) { if ["Mira", "Ko", "Ren"].contains(&n.as_str()) { roots.push((n.as_str().to_string(), e)); } }
        for who in ["player", "Mira", "Ko", "Ren"] { assert!(roots.iter().any(|(n, _)| n == who), "{who} spawned"); }
        let mut checked = 0u32;
        let mut stack = roots.clone();
        let mut seen = std::collections::HashSet::new();
        while let Some((who, e)) = stack.pop() {
            if !seen.insert(e) { continue; }
            assert_ne!(e, strip, "{who}: the strip is inside this rig");
            assert!(world.get::<LanceTell>(e).is_none(), "{who}: a rig child carries the strip marker");
            if let Some(children) = world.get::<Children>(e) { stack.extend(children.iter().map(|c| (who.clone(), c))); }
            if let Some(mat) = world.get::<MeshMaterial3d<StandardMaterial>>(e) {
                let c = world.resource::<Assets<StandardMaterial>>().get(&mat.0).expect("material").base_color;
                assert!(!near(c), "{who} material {:?} is within 0.03 of the lance strip", c.to_srgba());
                checked += 1;
            }
            if let Some(mat) = world.get::<MeshMaterial3d<crate::painterly_shader::PainterlyMaterial>>(e) {
                let c = world.resource::<Assets<crate::painterly_shader::PainterlyMaterial>>().get(&mat.0).expect("painted").base.base_color;
                assert!(!near(c), "{who} painted material {:?} is within 0.03 of the lance strip", c.to_srgba());
                checked += 1;
            }
        }
        assert!(checked >= 4, "rig materials reached: {checked}");
        let dir = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../assets/models/quaternius-modular-men");
        let mut glb_materials = 0;
        for who in ["mira", "ko", "ren"] {
            let bytes = std::fs::read(dir.join(format!("{who}-traveler.glb"))).expect("traveler glb on disk");
            let len = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize;
            let json: serde_json::Value = serde_json::from_slice(&bytes[20..20 + len]).expect("glb json chunk");
            for m in json["materials"].as_array().expect("glb materials") {
                let f = &m["pbrMetallicRoughness"]["baseColorFactor"];
                let f = if f.is_array() { [f[0].as_f64().unwrap(), f[1].as_f64().unwrap(), f[2].as_f64().unwrap()] } else { [1.0; 3] };
                let c = Color::linear_rgb(f[0] as f32, f[1] as f32, f[2] as f32);
                assert!(!near(c), "{who} glb material {} {f:?} is within 0.03 of the lance strip", m["name"].as_str().unwrap_or(""));
                glb_materials += 1;
            }
        }
        assert!(glb_materials >= 20, "glb materials checked: {glb_materials}");
    }

    /// CARD VP-SKY-1 — Clerk's no-tree-people check. Leaf, bark and
    /// green-skin materials appear only on the tree belt and the yard canopy
    /// and trunks; no character, NPC or golem rig gets one; ecology props
    /// are still not persons.
    #[test]
    fn vp_sky_no_tree_people_leaf_and_bark_only_on_trees() {
        use crate::human_presence::{HumanPresence, HumanPresencePlugin};
        use crate::local_human_sim::LocalHumanSimPlugin;
        use crate::sky_backdrop::{SkyBackdropPart, SkyBackdropPlugin};
        assert!(!ecology_props_are_persons());

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_resource::<crate::climate_plane::AmbientcgTexCache>()
            .init_asset::<Image>()
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<crate::painterly_shader::PainterlyMaterial>()
            .add_plugins((
                LivingEcologyPlugin,
                SkyBackdropPlugin,
                HumanPresencePlugin,
                LocalHumanSimPlugin,
            ));
        app.finish();
        app.cleanup();
        app.world_mut().run_schedule(Startup);

        let world = app.world_mut();
        let mut plain = world.query::<(
            Entity,
            &MeshMaterial3d<StandardMaterial>,
            Option<&Mesh3d>,
            Option<&EcologyProp>,
            Option<&SkyBackdropPart>,
            Option<&Name>,
        )>();
        let plain_rows: Vec<_> = plain
            .iter(world)
            .map(|(e, m, mesh, eco, sky, name)| {
                (
                    e,
                    m.0.id(),
                    mesh.map(|mesh| mesh.0.id()),
                    eco.map(|p| p.kind),
                    sky.copied(),
                    name.map(|n| n.as_str().to_string()),
                )
            })
            .collect();
        let mut painted_q = world.query::<(
            Entity,
            &MeshMaterial3d<crate::painterly_shader::PainterlyMaterial>,
            Option<&Mesh3d>,
            Option<&EcologyProp>,
            Option<&SkyBackdropPart>,
            Option<&Name>,
        )>();
        let painted_rows: Vec<_> = painted_q
            .iter(world)
            .map(|(e, m, mesh, eco, sky, name)| {
                (
                    e,
                    m.0.id(),
                    mesh.map(|mesh| mesh.0.id()),
                    eco.map(|p| p.kind),
                    sky.copied(),
                    name.map(|n| n.as_str().to_string()),
                )
            })
            .collect();
        let mut rows = Vec::new();
        {
            let mats = world.resource::<Assets<StandardMaterial>>();
            for (e, mat, mesh, eco, sky, name) in plain_rows {
                let color = mats.get(mat).expect("material").base_color;
                rows.push((e, mat.untyped(), color, mesh, eco, sky, name));
            }
        }
        {
            let painted_mats =
                world.resource::<Assets<crate::painterly_shader::PainterlyMaterial>>();
            for (e, mat, mesh, eco, sky, name) in painted_rows {
                let color = painted_mats.get(mat).expect("painted").base.base_color;
                rows.push((e, mat.untyped(), color, mesh, eco, sky, name));
            }
        }
        // Rig = the player person (HumanPresence root and every descendant)
        // and the practice travelers (named roster).
        let mut rigs = std::collections::HashSet::new();
        let mut roots = world.query_filtered::<Entity, With<HumanPresence>>();
        let mut stack: Vec<Entity> = roots.iter(world).collect();
        assert!(!stack.is_empty(), "player rig spawned");
        while let Some(e) = stack.pop() {
            rigs.insert(e);
            if let Some(children) = world.get::<Children>(e) {
                stack.extend(children.iter());
            }
        }
        let travelers = ["Mira", "Ko", "Ren"];
        for (e, _, _, _, _, _, name) in &rows {
            if name.as_deref().is_some_and(|n| travelers.contains(&n)) {
                rigs.insert(*e);
            }
        }
        assert!(rigs.len() > travelers.len(), "rigs found: {}", rigs.len());

        let is_tree = |eco: &Option<PropKind>, sky: &Option<SkyBackdropPart>| {
            *eco == Some(PropKind::Tree)
                || matches!(sky, Some(SkyBackdropPart::BeltFull | SkyBackdropPart::BeltLow))
        };
        // CARD YARD-TREES-2 — the tree code's own leaf, needle and wood tones, read from the constants the trees are built from (the old list of four
        // hand-typed tones had gone stale when YARD-TREES-1 retuned them).
        use crate::vegetation::{part_authored, VegPart, TRUNK_SRGB};
        let tree_tones = [
            part_authored(VegPart::Canopy),
            part_authored(VegPart::Round),
            TRUNK_SRGB,
            YARD_WOOD_SRGB,
            crate::sky_backdrop::CONIFER_BARK,
            crate::sky_backdrop::CONIFER_NEEDLE,
        ]
        .map(|c| Color::srgb(c[0], c[1], c[2]).to_srgba());
        // Tree meshes and materials: every handle used by a tree entity.
        let tree_meshes: std::collections::HashSet<_> = rows
            .iter()
            .filter(|r| is_tree(&r.4, &r.5))
            .filter_map(|r| r.3)
            .collect();
        let tree_mats: std::collections::HashSet<_> = rows
            .iter()
            .filter(|r| is_tree(&r.4, &r.5))
            .map(|r| r.1)
            .collect();
        let mut tree_leaf = 0;
        for (e, mat, color, mesh, eco, sky, name) in &rows {
            if rigs.contains(e) {
                assert!(
                    !is_leaf_or_green_skin(*color) && !is_bark(*color),
                    "rig {name:?} wears leaf/bark/green-skin {:?}",
                    color.to_srgba()
                );
                assert!(eco.is_none() && sky.is_none(), "rig {name:?} is tagged as dress");
            }
            let tree = is_tree(eco, sky);
            if tree_tones.contains(&color.to_srgba()) || tree_mats.contains(mat) {
                assert!(
                    tree,
                    "tree material off the trees on {name:?} {:?}",
                    color.to_srgba()
                );
                tree_leaf += 1;
            }
            if let Some(m) = mesh {
                if tree_meshes.contains(m) {
                    assert!(tree, "tree mesh off the trees on {name:?}");
                }
            }
        }
        // 5 yard trunks + 5 trees x 3 canopy tiers (LEVEL-DRESS-1) + full and low belts (bark + needle each).
        assert_eq!(tree_leaf, 5 + 5 * 3 + 4);
    }

    /// HEARTWOOD-LOOK-1 R2 — the rig test for this card's colours. The real character rigs (the player person and the travelers Mira,
    /// Ko and Ren) spawn with the player in Heartwood, and every material, painted material and vertex colour, walked through every
    /// child mesh, is checked: none is leaf, bark or green-skin, and none takes the hue of a colour this card sets (the floor tint, the
    /// sky, the fog, the log, rib and shelf purples). The orb's amber lamp predates this card and is not a body colour check here.
    #[test]
    fn hwl1_r2_no_rig_in_heartwood_wears_this_cards_colours() {
        use crate::human_presence::{HumanPresence, HumanPresencePlugin};
        use crate::local_human_sim::LocalHumanSimPlugin;
        use crate::sky_backdrop::SkyBackdropPlugin;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_resource::<crate::climate_plane::AmbientcgTexCache>()
            .init_asset::<Image>()
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<crate::painterly_shader::PainterlyMaterial>()
            .insert_resource(crate::hex_travel::HexTravelState { current: shared::hex_travel::PlaceId::Heartwood })
            .add_plugins((LivingEcologyPlugin, SkyBackdropPlugin, HumanPresencePlugin, LocalHumanSimPlugin));
        app.finish();
        app.cleanup();
        app.world_mut().run_schedule(Startup);
        let world = app.world_mut();
        let mut roots: Vec<(String, Entity)> = world.query_filtered::<Entity, With<HumanPresence>>().iter(world).map(|e| ("player".to_string(), e)).collect();
        let mut named = world.query::<(Entity, &Name)>();
        roots.extend(named.iter(world).filter(|(_, n)| ["Mira", "Ko", "Ren"].contains(&n.as_str())).map(|(e, n)| (n.as_str().to_string(), e)));
        let hue = |c: LinearRgba| { let m = c.red.max(c.green).max(c.blue).max(1e-6); [c.red / m, c.green / m, c.blue / m] };
        let card = crate::climate_plane::heartwood_look_colours();
        let card_hues: Vec<[f32; 3]> = card.iter().map(|c| hue(c.to_linear())).collect();
        let near_card = |c: Color| { let l = c.to_linear(); let h = hue(l); l.red.max(l.green).max(l.blue) > 0.02 && card_hues.iter().any(|t| h.iter().zip(t).all(|(a, b)| (a - b).abs() < 0.03)) };
        assert!(card.iter().all(|c| near_card(*c)), "the check flags the card's own colours");
        // The floor tint is green by design (a jade floor, ART_BIBLE.md:79), so only the sky, fog and props must not be plant colours themselves.
        for c in &card[1..] { assert!(!is_leaf_or_green_skin(*c) && !is_bark(*c), "{:?}", c.to_srgba()); }
        assert!(!near_card(Color::srgb(0.85, 0.62, 0.48)), "and passes a skin tone");
        let bad = |c: Color| is_leaf_or_green_skin(c) || is_bark(c) || near_card(c);
        let mut checked = std::collections::BTreeMap::<String, u32>::new();
        let mut stack: Vec<(String, Entity)> = roots.clone();
        let mut seen = std::collections::HashSet::new();
        let mut child_hits = 0u32;
        while let Some((who, e)) = stack.pop() {
            if !seen.insert(e) { continue; }
            if let Some(children) = world.get::<Children>(e) { stack.extend(children.iter().map(|c| (who.clone(), c))); }
            let mut hit = 0u32;
            if let Some(mat) = world.get::<MeshMaterial3d<StandardMaterial>>(e) {
                let c = world.resource::<Assets<StandardMaterial>>().get(&mat.0).expect("material").base_color;
                assert!(!bad(c), "{who} material {:?}", c.to_srgba());
                hit += 1;
            }
            if let Some(mat) = world.get::<MeshMaterial3d<crate::painterly_shader::PainterlyMaterial>>(e) {
                let c = world.resource::<Assets<crate::painterly_shader::PainterlyMaterial>>().get(&mat.0).expect("painted").base.base_color;
                assert!(!bad(c), "{who} painted material {:?}", c.to_srgba());
                hit += 1;
            }
            if let Some(mesh) = world.get::<Mesh3d>(e) {
                if let Some(bevy::mesh::VertexAttributeValues::Float32x4(cols)) = world.resource::<Assets<Mesh>>().get(&mesh.0).and_then(|m| m.attribute(Mesh::ATTRIBUTE_COLOR)) {
                    for v in cols { assert!(!bad(Color::linear_rgba(v[0], v[1], v[2], v[3])), "{who} vertex colour {v:?}"); }
                }
            }
            if !roots.iter().any(|(_, r)| *r == e) { child_hits += hit; }
            *checked.entry(who).or_default() += hit;
        }
        for who in ["player", "Mira", "Ko", "Ren"] { assert!(checked.get(who).copied().unwrap_or(0) >= 1, "{who}: no material reached: {checked:?}"); }
        assert!(child_hits >= 1, "the walk reached child meshes: {checked:?}");
    }

    /// CARD SANCTUARY-STONE-1 — Sherif's no-tree-people rule for a card that adds a material colour. The Sanctuary stone tint is a
    /// cool-tinted neutral-grey result, not leaf, bark or green-skin. No rig (the player person and the three travelers, walked through
    /// every child mesh) wears leaf, bark or green-skin in a material or a vertex colour, or the stone tint's hue. The traveler glb
    /// files, which load as child scenes in the game but not in this headless app, are read from disk: no material factor is leaf or
    /// green-skin, and the Skin material is not bark.
    #[test]
    fn ss1_no_rig_wears_leaf_bark_green_skin_or_the_stone_tint() {
        use crate::human_presence::{HumanPresence, HumanPresencePlugin};
        use crate::local_human_sim::LocalHumanSimPlugin;
        use crate::sky_backdrop::SkyBackdropPlugin;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_resource::<crate::climate_plane::AmbientcgTexCache>()
            .init_asset::<Image>()
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<crate::painterly_shader::PainterlyMaterial>()
            .add_plugins((LivingEcologyPlugin, SkyBackdropPlugin, HumanPresencePlugin, LocalHumanSimPlugin));
        app.finish();
        app.cleanup();
        app.world_mut().run_schedule(Startup);
        let world = app.world_mut();
        // Roots: the player rig and the three travelers by name. Every root is walked through all its descendants.
        let mut roots: Vec<(String, Entity)> = Vec::new();
        let mut player = world.query_filtered::<Entity, With<HumanPresence>>();
        roots.extend(player.iter(world).map(|e| ("player".to_string(), e)));
        assert!(!roots.is_empty(), "player rig spawned");
        let mut named = world.query::<(Entity, &Name)>();
        for (e, n) in named.iter(world) {
            if ["Mira", "Ko", "Ren"].contains(&n.as_str()) {
                roots.push((n.as_str().to_string(), e));
            }
        }
        for who in ["Mira", "Ko", "Ren"] {
            assert!(roots.iter().any(|(n, _)| n == who), "{who} spawned");
        }
        // A colour is "the stone tint" when its normalised linear hue matches the tint's (it can match: the tint's own blue is above 1).
        let hue = |c: LinearRgba| {
            let m = c.red.max(c.green).max(c.blue).max(1e-6);
            [c.red / m, c.green / m, c.blue / m]
        };
        // HEARTWOOD-VIVID-1: the Heartwood jade floor tint is checked the same way (no rig wears the room's floor hue).
        let tint_hues = [crate::climate_plane::SANCTUARY_STONE_TINT, crate::climate_plane::HEARTWOOD_GROUND_TINT].map(|t| hue(t.to_linear()));
        let near_tint = |c: Color| {
            let h = hue(c.to_linear());
            c.to_linear().red.max(c.to_linear().green).max(c.to_linear().blue) > 0.02
                && tint_hues.iter().any(|th| h.iter().zip(th).all(|(a, b)| (a - b).abs() < 0.03))
        };
        assert!(near_tint(Color::linear_rgb(0.03, 0.40, 0.30)), "and a half-brightness Heartwood floor tint (HEARTWOOD-LOOK-1 emerald)");
        assert!(near_tint(Color::linear_rgb(0.225, 0.40, 0.80)), "the hue check can match a half-brightness tint");
        assert!(!near_tint(Color::linear_rgb(0.5, 0.4, 0.2)), "and rejects brown");
        let bad = |c: Color| is_leaf_or_green_skin(c) || is_bark(c) || near_tint(c);
        assert!(!is_leaf_or_green_skin(crate::climate_plane::SANCTUARY_STONE_TINT) && !is_bark(crate::climate_plane::SANCTUARY_STONE_TINT));
        let mut checked = std::collections::BTreeMap::<String, u32>::new();
        let mut child_checked = 0u32;
        let mut stack: Vec<(String, Entity, bool)> = roots.iter().map(|(n, e)| (n.clone(), *e, true)).collect();
        let mut seen = std::collections::HashSet::new();
        while let Some((who, e, is_root)) = stack.pop() {
            if !seen.insert(e) {
                continue;
            }
            if let Some(children) = world.get::<Children>(e) {
                stack.extend(children.iter().map(|c| (who.clone(), c, false)));
            }
            let mut hit = 0u32;
            if let Some(mat) = world.get::<MeshMaterial3d<StandardMaterial>>(e) {
                let c = world.resource::<Assets<StandardMaterial>>().get(&mat.0).expect("material").base_color;
                assert!(!bad(c), "{who} material {:?}", c.to_srgba());
                hit += 1;
            }
            if let Some(mat) = world.get::<MeshMaterial3d<crate::painterly_shader::PainterlyMaterial>>(e) {
                let c = world.resource::<Assets<crate::painterly_shader::PainterlyMaterial>>().get(&mat.0).expect("painted").base.base_color;
                assert!(!bad(c), "{who} painted material {:?}", c.to_srgba());
                hit += 1;
            }
            if let Some(mesh) = world.get::<Mesh3d>(e) {
                if let Some(bevy::mesh::VertexAttributeValues::Float32x4(cols)) = world.resource::<Assets<Mesh>>().get(&mesh.0).and_then(|m| m.attribute(Mesh::ATTRIBUTE_COLOR)) {
                    for v in cols {
                        assert!(!bad(Color::linear_rgba(v[0], v[1], v[2], v[3])), "{who} vertex colour {v:?}");
                    }
                }
            }
            *checked.entry(who).or_default() += hit;
            if !is_root {
                child_checked += hit;
            }
        }
        for who in ["player", "Mira", "Ko", "Ren"] {
            assert!(checked.get(who).copied().unwrap_or(0) >= 1, "{who}: no material reached through its tree: {checked:?}");
        }
        // The traveler glb scenes: their materials, read from the file (the headless app cannot load a glb).
        let glb_bad = |name: &str, f: [f64; 4]| {
            let c = Color::linear_rgb(f[0] as f32, f[1] as f32, f[2] as f32);
            is_leaf_or_green_skin(c) || near_tint(c) || (name == "Skin" && is_bark(c))
        };
        assert!(glb_bad("Skin", [0.05, 0.40, 0.05, 1.0]), "the glb check flags green skin");
        assert!(glb_bad("Hair", [0.05, 0.30, 0.04, 1.0]), "and a leaf-green hair");
        assert!(!glb_bad("Hair", [0.0534, 0.0219, 0.0072, 1.0]), "and passes brown hair");
        let dir = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../assets/models/quaternius-modular-men");
        let mut glb_materials = 0;
        for who in ["mira", "ko", "ren"] {
            let bytes = std::fs::read(dir.join(format!("{who}-traveler.glb"))).expect("traveler glb on disk");
            assert_eq!(&bytes[0..4], b"glTF");
            let len = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize;
            let json: serde_json::Value = serde_json::from_slice(&bytes[20..20 + len]).expect("glb json chunk");
            for m in json["materials"].as_array().expect("glb materials") {
                let name = m["name"].as_str().unwrap_or("");
                let f = &m["pbrMetallicRoughness"]["baseColorFactor"];
                let f = if f.is_array() { [f[0].as_f64().unwrap(), f[1].as_f64().unwrap(), f[2].as_f64().unwrap(), 1.0] } else { [1.0; 4] };
                assert!(!glb_bad(name, f), "{who} glb material {name} {f:?}");
                glb_materials += 1;
            }
        }
        assert!(glb_materials >= 20, "glb materials checked: {glb_materials}");
        eprintln!("ss1 rig walk: materials per root {checked:?}, through child entities {child_checked}, glb materials {glb_materials}");
    }

    /// CARD YARD-REGROWTH-1 AMEND (Clerk) — the new sapling uses leaf green and trunk brown meshes, so Sherif's no-tree-people rule gets its
    /// own check. Same rig walk as ss1 (player, Mira, Ko, Ren, every child, plus the traveler glb materials). The sapling is drawn for real
    /// (regrowth active, yard live): it exists, it hangs from no rig, no rig child carries its marker, and no rig material sits in the hue of
    /// the sapling's leaf (the spruce crown green) or trunk (the wine wood) at the ss1 hue tolerance (0.03 on the normalised linear colour).
    #[test]
    fn yr1_no_rig_wears_the_sapling_leaf_or_bark() {
        use crate::human_presence::{HumanPresence, HumanPresencePlugin};
        use crate::local_human_sim::LocalHumanSimPlugin;
        use crate::sky_backdrop::SkyBackdropPlugin;
        use crate::yard_regrowth::{draw_sapling, Sapling, YardRegrowth};
        use bevy::ecs::system::RunSystemOnce;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_resource::<crate::climate_plane::AmbientcgTexCache>()
            .init_asset::<Image>()
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<crate::painterly_shader::PainterlyMaterial>()
            .add_plugins((LivingEcologyPlugin, SkyBackdropPlugin, HumanPresencePlugin, LocalHumanSimPlugin));
        app.finish();
        app.cleanup();
        app.world_mut().run_schedule(Startup);
        let world = app.world_mut();
        world.insert_resource(YardRegrowth { active: true, ..default() });
        world.insert_resource(crate::wood_expedition::WoodFacts::live_for_test());
        world.run_system_once(draw_sapling).expect("draw_sapling ran");
        // The sapling exists, once.
        let mut sap = world.query_filtered::<Entity, With<Sapling>>();
        let saplings: Vec<Entity> = sap.iter(world).collect();
        assert_eq!(saplings.len(), 1, "one sapling stands");
        let sapling = saplings[0];
        assert!(world.get::<ChildOf>(sapling).is_none(), "the sapling is parented to nothing");
        let mut roots: Vec<(String, Entity)> = Vec::new();
        let mut player = world.query_filtered::<Entity, With<HumanPresence>>();
        roots.extend(player.iter(world).map(|e| ("player".to_string(), e)));
        let mut named = world.query::<(Entity, &Name)>();
        for (e, n) in named.iter(world) {
            if ["Mira", "Ko", "Ren"].contains(&n.as_str()) {
                roots.push((n.as_str().to_string(), e));
            }
        }
        for who in ["player", "Mira", "Ko", "Ren"] {
            assert!(roots.iter().any(|(n, _)| n == who), "{who} spawned");
        }
        let hue = |c: LinearRgba| {
            let m = c.red.max(c.green).max(c.blue).max(1e-6);
            [c.red / m, c.green / m, c.blue / m]
        };
        // CARD YARD-TREES-2 — the sapling is the spruce: it wears the spruce crown green and the wine wood, both already rig-checked as colours.
        let canopy = crate::vegetation::CANOPY_SRGB;
        let wood = YARD_WOOD_SRGB;
        let leaf = hue(Color::srgb(canopy[0], canopy[1], canopy[2]).to_linear());
        let trunk = hue(Color::srgb(wood[0], wood[1], wood[2]).to_linear());
        let near = |c: Color| {
            let l = c.to_linear();
            let h = hue(l);
            l.red.max(l.green).max(l.blue) > 0.02 && [leaf, trunk].iter().any(|t| h.iter().zip(t).all(|(a, b)| (a - b).abs() < 0.03))
        };
        assert!(near(Color::srgb(canopy[0], canopy[1], canopy[2])) && near(Color::srgb(wood[0], wood[1], wood[2])), "the check flags the sapling's own colours");
        let dim = Color::srgb(canopy[0], canopy[1], canopy[2]).to_linear();
        assert!(near(Color::linear_rgb(dim.red * 0.5, dim.green * 0.5, dim.blue * 0.5)), "and a darker leaf of the same hue");
        assert!(!near(Color::srgb(0.2, 0.3, 0.9)), "and passes blue");
        // The check is not empty: the sapling really wears those colours (the wine trunk, and three painterly crown tiers).
        let mut sapling_mats = 0;
        let mut crown_tiers = 0;
        let mut kids = vec![sapling];
        while let Some(e) = kids.pop() {
            if let Some(children) = world.get::<Children>(e) {
                kids.extend(children.iter());
            }
            if let Some(mat) = world.get::<MeshMaterial3d<StandardMaterial>>(e) {
                let c = world.resource::<Assets<StandardMaterial>>().get(&mat.0).expect("material").base_color;
                assert!(near(c), "sapling colour {:?} is one the rig check watches for", c.to_srgba());
                sapling_mats += 1;
            }
            if let Some(tier) = world.get::<crate::painterly_mat::PainterlyMat>(e) {
                assert_eq!(tier.authored, crate::vegetation::part_authored(crate::vegetation::VegPart::Canopy), "the sapling crown is the spruce crown colour");
                assert!(near(Color::srgb(tier.authored[0], tier.authored[1], tier.authored[2])), "the crown colour is one the rig check watches for");
                crown_tiers += 1;
            }
        }
        assert_eq!((sapling_mats, crown_tiers), (1, 3), "one wine trunk, three crown tiers");
        // Walk every rig through all descendants.
        let mut checked = 0u32;
        let mut stack: Vec<(String, Entity)> = roots.clone();
        let mut seen = std::collections::HashSet::new();
        while let Some((who, e)) = stack.pop() {
            if !seen.insert(e) {
                continue;
            }
            assert_ne!(e, sapling, "{who}: the sapling is inside this rig");
            assert!(world.get::<Sapling>(e).is_none(), "{who}: a rig child carries the sapling marker");
            if let Some(children) = world.get::<Children>(e) {
                stack.extend(children.iter().map(|c| (who.clone(), c)));
            }
            if let Some(mat) = world.get::<MeshMaterial3d<StandardMaterial>>(e) {
                let c = world.resource::<Assets<StandardMaterial>>().get(&mat.0).expect("material").base_color;
                assert!(!near(c), "{who} material {:?} is in the sapling's hue", c.to_srgba());
                checked += 1;
            }
            if let Some(mat) = world.get::<MeshMaterial3d<crate::painterly_shader::PainterlyMaterial>>(e) {
                let c = world.resource::<Assets<crate::painterly_shader::PainterlyMaterial>>().get(&mat.0).expect("painted").base.base_color;
                assert!(!near(c), "{who} painted material {:?} is in the sapling's hue", c.to_srgba());
                checked += 1;
            }
        }
        assert!(checked >= 4, "rig materials reached: {checked}");
        // The traveler glb materials, read from disk as in ss1.
        let dir = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../assets/models/quaternius-modular-men");
        let mut glb_materials = 0;
        for who in ["mira", "ko", "ren"] {
            let bytes = std::fs::read(dir.join(format!("{who}-traveler.glb"))).expect("traveler glb on disk");
            let len = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize;
            let json: serde_json::Value = serde_json::from_slice(&bytes[20..20 + len]).expect("glb json chunk");
            for m in json["materials"].as_array().expect("glb materials") {
                let f = &m["pbrMetallicRoughness"]["baseColorFactor"];
                let f = if f.is_array() { [f[0].as_f64().unwrap(), f[1].as_f64().unwrap(), f[2].as_f64().unwrap()] } else { [1.0; 3] };
                let c = Color::linear_rgb(f[0] as f32, f[1] as f32, f[2] as f32);
                assert!(!near(c), "{who} glb material {} {f:?} is in the sapling's hue", m["name"].as_str().unwrap_or(""));
                glb_materials += 1;
            }
        }
        assert!(glb_materials >= 20, "glb materials checked: {glb_materials}");
    }

    /// PLAYER-BODY-1 RIG TEST. Every colour the card gives the player stays off the green, bark and brown families, in both lanes,
    /// for all five lineages (the Cydruid tint was green plant skin before this card), with and without the Shell Plate; and none of
    /// them reaches the townsfolk rigs. Capsule lane: the real player root, painted by the real painter for each lineage. Rig lane:
    /// the glTF scene cannot load headless, so its materials are read from the real file on disk (every non-cloth material keeps
    /// its own factor) and the cloth takes the real outfit colours.
    #[test]
    fn pb1_player_colours_stay_off_green_bark_brown_and_off_the_townsfolk() {
        use crate::human_presence::{HumanPresence, HumanPresencePlugin};
        use crate::local_human_sim::LocalHumanSimPlugin;
        use crate::player_lineage::{outfit_color, outfit_for_material, paint_body, Lineage, Outfit, PlayerLineage, PLATE_TINT};
        use crate::sky_backdrop::SkyBackdropPlugin;
        let all = [Lineage::Human, Lineage::Cydruid, Lineage::Quellorian, Lineage::Draek, Lineage::Ambrosian];
        let banned = |c: Color| {
            let s = c.to_srgba();
            is_leaf_or_green_skin(c) || is_bark(c) || (s.red >= s.green && s.green >= s.blue && s.red - s.blue >= 0.03)
        };
        assert!(banned(Color::srgb(0.16, 0.42, 0.22)) && banned(Color::srgb(0.30, 0.25, 0.18)) && !banned(Color::srgb(0.14, 0.34, 0.80)), "the check flags the old Cydruid green and a bark brown, passes the Human blue");
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_resource::<crate::climate_plane::AmbientcgTexCache>()
            .init_asset::<Image>()
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<crate::painterly_shader::PainterlyMaterial>()
            .init_resource::<PlayerLineage>()
            .add_plugins((LivingEcologyPlugin, SkyBackdropPlugin, HumanPresencePlugin, LocalHumanSimPlugin));
        app.finish();
        app.cleanup();
        app.world_mut().run_schedule(Startup);
        let walk = |world: &World, root: Entity| -> Vec<(Entity, Color)> {
            let mut out = Vec::new();
            let mut stack = vec![root];
            while let Some(e) = stack.pop() {
                if let Some(children) = world.get::<Children>(e) { stack.extend(children.iter()); }
                if let Some(mat) = world.get::<MeshMaterial3d<StandardMaterial>>(e) {
                    out.push((e, world.resource::<Assets<StandardMaterial>>().get(&mat.0).expect("material").base_color));
                }
            }
            out
        };
        let player: Vec<Entity> = { let w = app.world_mut(); let mut q = w.query_filtered::<Entity, With<HumanPresence>>(); q.iter(w).collect() };
        assert_eq!(player.len(), 1, "one player root");
        let mut capsule_colours = 0;
        for l in all {
            app.world_mut().resource_mut::<PlayerLineage>().current = l;
            { use bevy::ecs::system::RunSystemOnce; app.world_mut().run_system_once(paint_body).expect("paint_body runs"); }
            for (_, c) in walk(app.world(), player[0]) {
                if c == Color::srgb(0.86, 0.66, 0.29) { continue; } // the single gold accent at the hand, a different material
                assert_eq!(c, l.tint(), "{l:?}: the capsule takes the lineage colour");
                assert!(!banned(c), "{l:?} capsule {:?}", c.to_srgba());
                capsule_colours += 1;
            }
        }
        assert!(capsule_colours >= 5 * 6, "capsule parts checked: {capsule_colours}");
        // The rig lane, from the real file.
        let dir = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../assets/models/quaternius-modular-men");
        let bytes = std::fs::read(dir.join("ko-traveler.glb")).expect("rig glb on disk");
        let len = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize;
        let json: serde_json::Value = serde_json::from_slice(&bytes[20..20 + len]).expect("glb json chunk");
        let mut kept = Vec::new();
        for m in json["materials"].as_array().expect("glb materials") {
            let name = m["name"].as_str().unwrap_or("");
            let f = &m["pbrMetallicRoughness"]["baseColorFactor"];
            let f = if f.is_array() { [f[0].as_f64().unwrap(), f[1].as_f64().unwrap(), f[2].as_f64().unwrap()] } else { [1.0; 3] };
            if outfit_for_material(name).is_none() {
                let c = Color::linear_rgb(f[0] as f32, f[1] as f32, f[2] as f32);
                assert!(!is_leaf_or_green_skin(c) && (name == "Hair" || !is_bark(c)), "rig material {name} {:?}", c.to_srgba()); // a brown mop of hair is hair; the skin and cloth are never bark
                kept.push(c);
            }
        }
        assert!(kept.len() >= 5, "kept materials: {}", kept.len());
        let mut cloth = Vec::new();
        for l in all {
            for plate in [false, true] {
                for part in [Outfit::Shirt, Outfit::Trousers] {
                    let c = outfit_color(part, l, plate);
                    if plate && part == Outfit::Shirt { assert_eq!(c, PLATE_TINT); continue; } // the one amber Plate state, a look call of its own
                    assert!(!banned(c), "{l:?} {part:?} plate {plate}: {:?}", c.to_srgba());
                    cloth.push(c);
                }
            }
        }
        // None of the new colours reaches the townsfolk: Mira, Ko and Ren's materials sit outside every player colour's hue.
        let hue = |c: LinearRgba| { let m = c.red.max(c.green).max(c.blue).max(1e-6); [c.red / m, c.green / m, c.blue / m] };
        let mut watched: Vec<[f32; 3]> = all.iter().map(|l| hue(l.tint().to_linear())).collect();
        watched.extend(cloth.iter().map(|c| hue(c.to_linear())));
        let near = |c: Color| { let l = c.to_linear(); let h = hue(l); l.red.max(l.green).max(l.blue) > 0.02 && watched.iter().any(|t| h.iter().zip(t).all(|(a, b)| (a - b).abs() < 0.03)) };
        assert!(near(Lineage::Human.tint()) && !near(Color::srgb(0.9, 0.8, 0.1)), "the check flags a player colour, passes yellow");
        let npcs: Vec<Entity> = { let w = app.world_mut(); let mut q = w.query::<(Entity, &Name)>(); q.iter(w).filter(|(_, n)| ["Mira", "Ko", "Ren"].contains(&n.as_str())).map(|(e, _)| e).collect() };
        assert_eq!(npcs.len(), 3);
        let mut npc_checked = 0;
        for npc in npcs {
            for (_, c) in walk(app.world(), npc) {
                assert!(!near(c), "townsfolk material {:?} sits in a player hue", c.to_srgba());
                npc_checked += 1;
            }
        }
        assert!(npc_checked >= 3, "townsfolk materials checked: {npc_checked}");
        // None of the player's colours sits in the hue of a Depths vein, the Deep Lantern post or its bulb at any stage (DEPTHS-PURPOSE-1).
        {
            use crate::depths_landing::{lantern_look, vein_look};
            let mut depths: Vec<Color> = vec![vein_look(false).0, vein_look(true).0, Color::srgb(0.26, 0.22, 0.62)];
            depths.extend((0..=3).map(|st| lantern_look(st).0));
            let depths_hues: Vec<[f32; 3]> = depths.iter().map(|c| hue(c.to_linear())).collect();
            let in_depths = |c: Color| { let l = c.to_linear(); let h = hue(l); l.red.max(l.green).max(l.blue) > 0.02 && depths_hues.iter().any(|t| h.iter().zip(t).all(|(a, b)| (a - b).abs() < 0.03)) };
            assert!(in_depths(vein_look(true).0) && !in_depths(Color::srgb(0.9, 0.8, 0.1)), "the check flags a vein colour, passes yellow");
            for l in all { assert!(!in_depths(l.tint()), "{l:?} tint sits in a Depths prop hue: {:?}", l.tint().to_srgba()); }
            for c in &cloth { assert!(!in_depths(*c), "cloth {:?} sits in a Depths prop hue", c.to_srgba()); }
        }
    }

    #[test]
    fn place_mood_dress_maps_realm_to_four_places() {
        assert_eq!(place_for_realm(Some(0)), SchedulePlace::Sanctuary);
        assert_eq!(place_for_realm(None), SchedulePlace::Sanctuary);
        assert_eq!(place_for_realm(Some(2)), SchedulePlace::Heartwood);
        assert_eq!(place_for_realm(Some(1)), SchedulePlace::Threshold);
        assert_eq!(place_for_realm(Some(4)), SchedulePlace::Threshold);
        assert_eq!(place_for_realm(Some(3)), SchedulePlace::Depths);
        assert_eq!(place_dress_name(SchedulePlace::Heartwood), "Heartwood");
        assert_eq!(place_dress_name(SchedulePlace::Depths), "Depths");
        let feel = BiomeFeel::default();
        assert_eq!(feel.place, SchedulePlace::Sanctuary);
        assert_eq!(feel.name, "Sanctuary");
    }

    #[test]
    fn ecology_work_loop_tend_mend_place_honest() {
        assert_eq!(
            ecology_care_verb(SchedulePlace::Sanctuary),
            SacredVerb::Tend
        );
        assert_eq!(
            ecology_care_verb(SchedulePlace::Heartwood),
            SacredVerb::Tend
        );
        assert_eq!(
            ecology_care_verb(SchedulePlace::Threshold),
            SacredVerb::Tend
        );
        assert_eq!(ecology_care_verb(SchedulePlace::Depths), SacredVerb::Mend);
        // Never Take as ecology care work.
        for place in [
            SchedulePlace::Sanctuary,
            SchedulePlace::Heartwood,
            SchedulePlace::Threshold,
            SchedulePlace::Depths,
        ] {
            assert_ne!(ecology_care_verb(place), SacredVerb::Take);
            let line = ecology_work_loop_line(place);
            assert!(line.contains(place.post()), "{line}");
            assert!(
                line.contains("Tend") || line.contains("Mend"),
                "{line}"
            );
            assert!(ecology_copy_is_honest(&line), "{line}");
        }
        assert_eq!(
            ecology_work_loop_line(SchedulePlace::Threshold),
            "Threshold pipe · Tend"
        );
        assert_eq!(
            ecology_work_loop_line(SchedulePlace::Depths),
            "Depths landing · Mend"
        );
    }

    #[test]
    fn greet_rhyme_honest_with_place_mood_dress() {
        for place in [
            SchedulePlace::Sanctuary,
            SchedulePlace::Heartwood,
            SchedulePlace::Threshold,
            SchedulePlace::Depths,
        ] {
            for mood in [
                WellMood::Idle,
                WellMood::Glowing,
                WellMood::Tended,
                WellMood::Resting,
                WellMood::Stressed,
            ] {
                let greet = ecology_greet_rhyme(place, mood);
                assert_eq!(greet, greet_by_place_mood(place, mood));
                assert!(ecology_copy_is_honest(greet), "{greet}");
            }
        }
    }

    #[test]
    fn ecology_props_not_persons_owned_or_fence_hour_finishes() {
        assert!(!ecology_props_are_persons());
        assert!(!ecology_props_are_owned_inventory());
        assert!(!ecology_props_are_fence());
        assert!(hour_finishes_without_persons());
        // Prop kinds exist as dress only — removing persons cannot strand these flags.
        let _ = [
            PropKind::Tree,
            PropKind::Stone,
            PropKind::Deer,
            PropKind::Crystal,
            PropKind::Mycelium,
        ];
        assert!(hour_finishes_without_persons());
    }

    #[test]
    fn refuse_crime_gold_market_online_copy() {
        assert!(!ecology_copy_is_honest("sell gold on Market"));
        assert!(!ecology_copy_is_honest("crime meter Online"));
        assert!(!ecology_copy_is_honest("theft and fence ownership"));
        assert!(!ecology_copy_is_honest("pickpocket the stall"));
        assert!(ecology_copy_is_honest("Heartwood Wards · Tend"));
        assert!(ecology_copy_is_honest("Depths landing · Mend"));
        assert!(ecology_copy_is_honest(
            "Threshold pipe — Tend, not Take."
        ));
    }

    /// CARD FLESH-ECOLOGY-LOG — Place prefixes the startup log; no travel keeps it exact.
    #[test]
    fn flesh_ecology_log_names_chip_or_keeps_bare_line() {
        use shared::hex_travel::PlaceId;

        assert_eq!(ecology_startup_line(None), ECOLOGY_SEED_LINE);
        assert_eq!(
            ecology_startup_line(None),
            "Heartwood + Spires + Abyssal threads seeded"
        );

        let cases = [
            (PlaceId::Sanctuary, "Sanctuary Prime"),
            (PlaceId::Heartwood, "Heartwood"),
            (PlaceId::Depths, "Depths"),
        ];
        for (id, name) in cases {
            assert_eq!(id.chip_name(), name);
            let travel = crate::hex_travel::HexTravelState { current: id };
            assert_eq!(stood_chip(Some(&travel)), Some(name));
            let line = ecology_startup_line(stood_chip(Some(&travel)));
            assert_eq!(line, format!("{name} · {ECOLOGY_SEED_LINE}"));
            assert!(ecology_copy_is_honest(&line), "{line}");
            let low = line.to_lowercase();
            assert!(!low.contains("online"), "{line}");
            assert!(!low.contains("hud"), "{line}");
            assert!(!low.contains("gold"), "{line}");
            assert!(!low.contains("market"), "{line}");
        }
    }

    #[test]
    fn persistent_web_decay_stays_clamped() {
        let mut web = PersistentWeb {
            thread_strength: 1.0,
        };
        web.apply_decay_on_return();
        assert!((web.thread_strength - 0.85).abs() < 1e-5);
        web.thread_strength = 0.05;
        web.apply_decay_on_return();
        assert!(web.thread_strength >= 0.05);
    }

    /// NITS-1 — the yard trees as spawned: every crown part is drawn at 1.25 times its tier or lobe size, and each tree's lowest crown part sits 1.32 m
    /// above its trunk's foot, under the 2.4 m trunk top, so no crown floats. The numbers are written out, not read back from the constants they check.
    #[test]
    fn nits_1_yard_crowns_spawn_at_scale_1_25_on_the_trunk() {
        let mut app = ecology_build();
        let w = app.world_mut();
        let feet: Vec<Vec3> = w.query_filtered::<(&EcologyProp, &Transform), With<crate::vegetation::CamTrunk>>().iter(w).filter(|(p, _)| p.kind == PropKind::Tree).map(|(_, t)| t.translation).collect();
        let crowns: Vec<Transform> = w.query_filtered::<(&EcologyProp, &Transform), With<crate::painterly_mat::PainterlyMat>>().iter(w).filter(|(p, _)| p.kind == PropKind::Tree).map(|(_, t)| *t).collect();
        assert_eq!((feet.len(), crowns.len()), (YARD_TREE_SPOTS.len(), YARD_TREE_SPOTS.len() * 3), "one trunk and three crown parts a yard tree");
        let sizes = [1.0_f32, 0.74, 0.50, 0.58];
        for c in &crowns {
            assert!(sizes.iter().any(|s| (c.scale - Vec3::splat(1.25 * s)).length() < 1e-5), "crown part at 1.25 x its size: {:?}", c.scale);
        }
        for foot in &feet {
            let lowest = crowns.iter().filter(|c| Vec2::new(c.translation.x - foot.x, c.translation.z - foot.z).length() < 1.0).map(|c| c.translation.y - foot.y).fold(f32::INFINITY, f32::min);
            assert!((lowest - 1.32).abs() < 1e-4, "crown base 1.32 m above the foot at {foot:?}: {lowest}");
            assert!(lowest < 2.4, "the crown starts below the trunk top");
        }
    }

    /// NITS-1 — a textured yard wood is the bark texture times the wine tint (0.80, 0.32, 0.80); a flat one keeps the wine wood (0.30, 0.13, 0.16).
    /// The headless asset root has no bark maps, so the textured case hands wine_tinted a material that carries a texture handle.
    #[test]
    fn nits_1_tree_wood_takes_the_wine_tint_over_the_bark_texture() {
        let textured = wine_tinted(StandardMaterial { base_color: Color::WHITE, base_color_texture: Some(Handle::default()), ..default() });
        assert_eq!(textured.base_color, Color::srgb(0.80, 0.32, 0.80), "the texture wears the wine tint");
        let flat = tree_wood_material(false, None, None);
        assert!(flat.base_color_texture.is_none());
        assert_eq!(flat.base_color, Color::srgb(0.30, 0.13, 0.16), "flat, it is the wine wood");
        assert_eq!(wine_tinted(flat.clone()).base_color, flat.base_color, "no texture, no tint");
    }

    #[test]
    fn ground_tex_rock_bark_ecology() {
        let _hold = crate::test_env::BEVY_ASSET_ROOT_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut app = ecology_build();
        let mut q = app.world_mut().query::<(&EcologyProp, &MeshMaterial3d<StandardMaterial>)>();
        let (rock, trunk) = (
            q.iter(app.world()).find(|(p, _)| p.kind == PropKind::Stone).unwrap().1.0.clone(),
            q.iter(app.world()).find(|(p, _)| p.kind == PropKind::Tree).unwrap().1.0.clone(),
        );
        let mats = app.world().resource::<Assets<StandardMaterial>>();
        if crate::climate_plane::ambientcg_maps_on_disk("Rock022") {
            assert!(mats.get(&rock).unwrap().base_color_texture.is_some());
        }
        if crate::climate_plane::ambientcg_maps_on_disk("Bark012") {
            assert!(mats.get(&trunk).unwrap().base_color_texture.is_some());
        }
    }
    #[test]
    fn props_wire_f3_f5_f12_f7_headless_swap_trunk_extent_and_stone_lod() {
        use bevy::prelude::{AssetPlugin, Entity, MinimalPlugins, World};
        use bevy::tasks::tick_global_task_pools_on_main_thread;
        use crate::climate_plane::{place_dress_lod_scale, PropMeshFit};
        let _g = crate::test_env::lock();
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").canonicalize().unwrap();
        let mut app = App::new();
        app.set_error_handler(bevy::ecs::error::ignore).add_plugins((MinimalPlugins, AssetPlugin { file_path: root.join("assets").into_os_string().into_string().unwrap(), watch_for_changes_override: Some(false), use_asset_processor_override: Some(false), ..AssetPlugin::default() }, bevy::image::ImagePlugin::default(), bevy::mesh::MeshPlugin, bevy::gltf::GltfPlugin::default(), bevy::world_serialization::WorldSerializationPlugin)).init_resource::<crate::climate_plane::AmbientcgTexCache>().init_asset::<Image>().init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<crate::painterly_shader::PainterlyMaterial>().insert_resource(crate::local_settings::LocalMeshLodFeel { preset: shared::local_settings::GraphicsPreset::Medium }).insert_resource(crate::living_practice_loop::SoftPlayerRealm { current: Some(0) }).add_plugins((LivingEcologyPlugin, crate::climate_plane::ClimatePlanePlugin));
        app.finish(); app.cleanup(); crate::test_env::single_thread(&mut app); app.world_mut().run_schedule(Startup);
        assert_eq!(app.world_mut().query::<&PropMesh>().iter(app.world()).count(), 16); // YARD-TREES-1: was 21, the five yard trunks no longer swap to the glb post
        let snap = |w: &mut World| { let mut v: Vec<_> = w.query::<(Entity, &PropMesh, &Mesh3d)>().iter(w).filter(|(_, p, _)| matches!(p.fit, PropMeshFit::Trunk | PropMeshFit::Stone)).map(|(e, p, m)| (e, p.fit, m.0.id())).collect(); v.sort_by_key(|a| a.0); v };
        let before = snap(app.world_mut());
        assert_eq!((before.iter().filter(|(_, f, _)| *f == PropMeshFit::Stone).count(), before.iter().filter(|(_, f, _)| *f == PropMeshFit::Trunk).count()), (16, 0)); // YARD-TREES-1: was (16, 5)
        let swapped = |w: &World| before.iter().all(|(e, _, h0)| w.get::<Mesh3d>(*e).is_some_and(|m| m.0.id() != *h0) && !matches!(w.get::<Visibility>(*e), Some(Visibility::Hidden)));
        for _ in 0..2400 { crate::test_env::with_bevy_asset_root(&root, || { app.update(); tick_global_task_pools_on_main_thread(); }); if swapped(app.world()) { break; } }
        assert!(swapped(app.world()));
        use bevy::mesh::Indices;
        let drawn = |m: &Mesh| {
            let p = m.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|a| a.as_float3()).unwrap();
            let (mut y0, mut y1, mut r) = (f32::MAX, f32::MIN, 0_f32);
            let mut dot = |i: usize| { let q = p[i]; y0 = y0.min(q[1]); y1 = y1.max(q[1]); r = r.max((q[0] * q[0] + q[2] * q[2]).sqrt()); };
            match m.indices() { Some(Indices::U16(ix)) => ix.iter().for_each(|&u| dot(u as usize)), Some(Indices::U32(ix)) => ix.iter().for_each(|&u| dot(u as usize)), None => (0..p.len()).for_each(dot) };
            (y0, y1, r)
        };
        let (sh, se) = { let w = app.world_mut(); let mut q = w.query::<(Entity, &PropMesh, &Mesh3d, &Transform, Option<&GroveDecor>)>(); assert!(q.iter(w).all(|(_, p, _, _, _)| p.fit != PropMeshFit::Canopy), "LEVEL-DRESS-1: yard canopies stay layered tiers, no glb cone swap"); let s = q.iter(w).find(|(_, p, _, _, g)| p.fit == PropMeshFit::Stone && g.is_none()).unwrap(); (s.2.0.clone(), s.0) };
        let ma = app.world().resource::<Assets<Mesh>>();
        let (_, _, sxz) = drawn(ma.get(&sh).unwrap());
        // YARD-TREES-1: the trunk extent check (was: the glb trunk's radius and height) moved to yard_trees_1_trunk_is_the_lathe_trunk_at_the_collider_radius.
        app.world_mut().insert_resource(crate::local_settings::LocalMeshLodFeel { preset: shared::local_settings::GraphicsPreset::Low }); app.update();
        assert!((app.world().get::<Transform>(se).unwrap().scale.x - place_dress_lod_scale(shared::local_settings::GraphicsPreset::Low)).abs() < f32::EPSILON && sxz > 0.1 && sxz < 0.5);
    }

    /// YARD-TREES-1: the five yard trees are not all one species.
    #[test]
    fn yard_trees_1_the_yard_mixes_spruce_and_broadleaf() {
        let round = YARD_TREE_SPOTS.iter().filter(|s| crate::vegetation::tree_is_round(s.x, s.z)).count();
        assert!((1..=3).contains(&round), "{round} of 5 yard trees are broadleaf");
        let mut app = ecology_build();
        let mut q = app.world_mut().query::<(&Mesh3d, &EcologyProp, &crate::painterly_mat::PainterlyMat)>();
        let meshes: std::collections::HashSet<_> = q.iter(app.world()).filter(|(_, p, _)| p.kind == PropKind::Tree).map(|(m, _, _)| m.0.id()).collect();
        assert_eq!(meshes.len(), 2, "one spruce tier mesh and one broadleaf lobe mesh are shared by every yard tree");
    }

    /// YARD-TREES-1: the yard trunk is the field's lathe trunk (flared, tapered), scaled so its ground ring is the collider radius and it stands 2.4 m on the ground.
    #[test]
    fn yard_trees_1_trunk_is_the_lathe_trunk_at_the_collider_radius() {
        let mut app = ecology_build();
        let mut q = app.world_mut().query::<(&Mesh3d, &Transform, &crate::vegetation::CamTrunk)>();
        let mut trunks: Vec<(Handle<Mesh>, Transform)> = q.iter(app.world()).map(|(m, t, _)| (m.0.clone(), *t)).collect();
        assert_eq!(trunks.len(), YARD_TREE_SPOTS.len());
        trunks.sort_by(|a, b| a.1.translation.x.total_cmp(&b.1.translation.x));
        let mut spots = YARD_TREE_SPOTS.to_vec();
        spots.sort_by(|a, b| a.x.total_cmp(&b.x));
        assert!(app.world_mut().query::<&PropMesh>().iter(app.world()).all(|p| p.fit != crate::climate_plane::PropMeshFit::Trunk), "no yard trunk swaps to the glb post");
        let meshes = app.world().resource::<Assets<Mesh>>();
        for (spot, (handle, tf)) in spots.iter().zip(&trunks) {
            assert_eq!((tf.translation.x, tf.translation.z), (spot.x, spot.z));
            assert!(tf.translation.y.abs() < 1e-4, "the trunk stands on the ground");
            let p = meshes.get(handle).unwrap().attribute(Mesh::ATTRIBUTE_POSITION).and_then(|a| a.as_float3()).unwrap().to_vec();
            let ground_r = p.iter().filter(|v| v[1] <= 1e-6).map(|v| (v[0] * v[0] + v[2] * v[2]).sqrt()).fold(0.0_f32, f32::max);
            let top = p.iter().map(|v| v[1]).fold(0.0_f32, f32::max);
            assert!((ground_r * tf.scale.x - YARD_TRUNK_R).abs() < 1e-4, "the collider radius is the trunk's ground ring");
            assert!((top * tf.scale.y - 2.4).abs() < 1e-4, "the trunk is 2.4 m tall");
        }
    }

    // ECO-NEQ-1 E1 — CUT 7067367028: a steady realm leaves every ecology prop's Visibility unmarked; a realm switch marks it.
    #[derive(Resource, Default)] struct EnTape(Vec<bool>);
    fn en_tape(q: Query<Ref<Visibility>, With<EcologyProp>>, mut tape: ResMut<EnTape>) { tape.0.push(q.iter().any(|v| v.is_changed())); }
    #[test]
    fn eco_neq_1_e1_steady_props_not_marked_changed_realm_switch_is() {
        let mut app = ecology_build();
        for e in app.world_mut().query_filtered::<Entity, With<EcologyProp>>().iter(app.world()).collect::<Vec<_>>() { app.world_mut().entity_mut(e).insert(Visibility::Inherited); }
        app.insert_resource(SoftPlayerRealm { current: None }).init_resource::<BiomeFeel>().init_resource::<EnTape>().add_systems(Update, dress_for_climate).add_systems(Last, en_tape);
        for (realm, next) in [(0, 1), (1, 3), (3, 0)] {
            app.world_mut().resource_mut::<SoftPlayerRealm>().current = Some(realm);
            app.update(); app.update(); app.world_mut().resource_mut::<EnTape>().0.clear(); // warm-up: first run and Inherited -> shown/hidden
            app.update(); app.update(); app.world_mut().resource_mut::<SoftPlayerRealm>().current = Some(next); app.update();
            assert_eq!(std::mem::take(&mut app.world_mut().resource_mut::<EnTape>().0), [false, false, true], "realm {realm} steady x2, then switch to {next}");
        }
    }
    // BIOMEFEEL-NEQ-1 BF1 — CUT 7070810677: a steady realm leaves BiomeFeel unmarked; a realm switch marks it only when the value changes.
    #[derive(Resource, Default)] struct BfTape(Vec<bool>);
    fn bf_tape(f: Res<BiomeFeel>, mut t: ResMut<BfTape>) { t.0.push(f.is_changed()); }
    #[test]
    fn biomefeel_neq_1_bf1_steady_realm_leaves_feel_unmarked_switch_marks_only_on_new_value() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).insert_resource(SoftPlayerRealm { current: Some(0) }).init_resource::<BiomeFeel>().init_resource::<BfTape>().add_systems(Update, dress_for_climate).add_systems(Last, bf_tape);
        app.update(); app.update(); app.world_mut().resource_mut::<BfTape>().0.clear(); // warm-up: the first run sees the added resource
        for step in [None, None, Some(Some(2)), None, Some(Some(1)), Some(Some(4)), Some(None), Some(Some(0))] {
            if let Some(r) = step { app.world_mut().resource_mut::<SoftPlayerRealm>().current = r; } app.update();
            let f = app.world().resource::<BiomeFeel>(); assert!(step != Some(Some(4)) || (f.place == SchedulePlace::Threshold && f.regen_mul == 1.6), "after ->4: {f:?}");
        }
        assert_eq!(app.world().resource::<BfTape>().0, [false, false, true, false, true, false, true, false], "steady, steady, ->2, steady, ->1, ->4, ->None, ->0");
    }
    /// PLACEHOLDER-SWEEP-1 rig test — the deer spawns as the shaped deer in logo orange, the yard and grove-edge rocks share the
    /// shaped boulder, and the deer turns to face the way it walks.
    #[test]
    fn ps1_deer_and_rocks_spawn_shaped_and_the_deer_faces_its_walk() {
        let mut app = ecology_build();
        let (mesh, mat) = {
            let mut q = app.world_mut().query_filtered::<(&Mesh3d, &MeshMaterial3d<StandardMaterial>), With<ResonantDeer>>();
            let (m, c) = q.single(app.world()).unwrap();
            (m.0.clone(), c.0.clone())
        };
        assert_eq!(mesh_positions(&app, &mesh), primitive_positions(crate::prop_shapes::deer_mesh(DEER_STAND_Y)));
        let c = app.world().resource::<Assets<StandardMaterial>>().get(&mat).unwrap().base_color.to_srgba();
        assert_eq!([c.red, c.green, c.blue], crate::prop_shapes::DEER_SRGB);
        let (_, _, rock, _) = yard_canopy_and_rocks(&mut app);
        assert!(app.world().resource::<Assets<Mesh>>().get(&rock).unwrap().indices().is_none(), "the rock is not an indexed sphere");
        let decor: Vec<Handle<Mesh>> = {
            let mut q = app.world_mut().query_filtered::<&Mesh3d, (With<GroveDecor>, With<PropMesh>)>();
            q.iter(app.world()).map(|m| m.0.clone()).collect()
        };
        assert!(!decor.is_empty() && decor.iter().all(|m| *m == rock), "the grove-edge rocks wear the shaped boulder");

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default())).init_asset::<Image>().init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<crate::painterly_shader::PainterlyMaterial>().init_resource::<WorldAnswer>().init_resource::<SoftPlayerRealm>().init_resource::<crate::human_presence::SoftPresence>().insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(16))).add_plugins(LivingEcologyPlugin);
        app.update();
        let deer = { let mut q = app.world_mut().query_filtered::<Entity, With<ResonantDeer>>(); q.single(app.world()).unwrap() };
        let start = Vec3::new(4.0, DEER_STAND_Y, 3.0);
        app.world_mut().get_mut::<Transform>(deer).unwrap().translation = start;
        app.world_mut().resource_mut::<EcologyState>().last_kind = AnswerKind::Tend;
        app.update();
        let tf = *app.world().get::<Transform>(deer).unwrap();
        let want = Vec3::new(DEER_NEAR.x - start.x, 0.0, DEER_NEAR.z - start.z).normalize();
        assert!((tf.rotation * Vec3::Z).abs_diff_eq(want, 1e-4), "faces {:?}, walks {want:?}", tf.rotation * Vec3::Z);
    }

    // DEER-ONE-WRITER-1 — mounted ends where follow_or_wait put the deer; free and no-bond still care-lerp.
    #[test]
    fn deer_one_writer_1_mounted_seat_holds_care_lerp_when_free() {
        let start = Vec3::new(4.0, 0.55, 3.0); let dt = std::time::Duration::from_millis(16).as_secs_f32();
        let follow = start.lerp(Vec3::new(0.0, 0.15, 0.0), (8.0 * dt).min(1.0)); let care = start.lerp(DEER_NEAR, (1.6 * dt).min(1.0)).with_y(DEER_STAND_Y);
        let run = |mounted: Option<bool>| -> Vec3 { let mut app = App::new();
            app.add_plugins((MinimalPlugins, AssetPlugin::default())).init_asset::<Image>().init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<crate::painterly_shader::PainterlyMaterial>().init_resource::<WorldAnswer>().init_resource::<SoftPlayerRealm>().init_resource::<crate::human_presence::SoftPresence>().insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(16))).add_plugins(LivingEcologyPlugin);
            if mounted.is_some() { app.init_resource::<ButtonInput<KeyCode>>().init_resource::<crate::input::PlayerInput>().init_resource::<crate::mercy_harvest_nodes::NearbyMercyNode>().add_plugins(crate::companion_bond::CompanionBondPlugin); }
            app.update();
            let deer = { let mut q = app.world_mut().query_filtered::<Entity, With<ResonantDeer>>(); q.single(app.world()).unwrap() };
            app.world_mut().get_mut::<Transform>(deer).unwrap().translation = start;
            app.world_mut().resource_mut::<EcologyState>().last_kind = AnswerKind::Tend;
            app.world_mut().resource_mut::<crate::human_presence::SoftPresence>().position = Vec3::ZERO;
            if let Some(m) = mounted { let mut b = app.world_mut().resource_mut::<crate::companion_bond::CompanionBond>(); b.mounted = m; b.trust = 0.2; }
            app.update();
            app.world().get::<Transform>(deer).unwrap().translation
        };
        let (a, b, c) = (run(Some(true)), run(Some(false)), run(None));
        assert!((b - care).length() < 1e-4, "free {b:?} {care:?}");
        assert!((c - care).length() < 1e-4, "unbound {c:?} {care:?}");
        assert!((a - follow).length() < 1e-4, "mounted {a:?} {follow:?}");
    }

    /// GROUND-SNAP-1 F3 — care, take, and idle keep the deer's feet on the plate.
    #[test]
    fn ground_snap_1_deer_feet_on_plate_for_care_take_and_idle() {
        for kind in [AnswerKind::Tend, AnswerKind::Take, AnswerKind::Idle] {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, AssetPlugin::default())).init_asset::<Image>().init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<crate::painterly_shader::PainterlyMaterial>().init_resource::<WorldAnswer>().init_resource::<SoftPlayerRealm>().init_resource::<crate::human_presence::SoftPresence>().insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(16))).add_plugins(LivingEcologyPlugin);
            app.finish();
            app.cleanup();
            crate::test_env::single_thread(&mut app);
            app.world_mut().resource_mut::<EcologyState>().last_kind = kind;
            for step in 0..400 {
                app.update();
                let y = {
                    let mut q = app.world_mut().query_filtered::<&Transform, With<ResonantDeer>>();
                    q.single(app.world()).unwrap().translation.y
                };
                assert!((y - 0.435).abs() <= 0.01, "{kind:?} step {step} y {y}");
            }
        }
    }

    /// GROUND-SNAP-2 F8 — move_deer puts the deer on the drawn tread of the live plan.
    #[test]
    fn ground_snap_2_deer_y_uses_drawn_tread() {
        use shared::local_settings::GraphicsPreset;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default())).init_asset::<Image>().init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<crate::painterly_shader::PainterlyMaterial>().init_resource::<WorldAnswer>().init_resource::<SoftPlayerRealm>().init_resource::<crate::human_presence::SoftPresence>().insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(16))).add_plugins(LivingEcologyPlugin);
        let mut inner = shared::local_settings::LocalSettings::default();
        inner.set_graphics_preset(GraphicsPreset::Mobile);
        app.insert_resource(crate::local_settings::LocalSettingsState { inner, dirty: false });
        app.finish();
        app.cleanup();
        crate::test_env::single_thread(&mut app);
        app.world_mut().resource_mut::<EcologyState>().last_kind = AnswerKind::Take;
        app.update();
        let t = std::f32::consts::PI / 8.0;
        let start = Vec3::new(40.0 * t.cos(), DEER_STAND_Y, 40.0 * t.sin());
        app.world_mut().query_filtered::<&mut Transform, With<ResonantDeer>>().single_mut(app.world_mut()).unwrap().translation = start;
        app.update();
        let at = app.world_mut().query_filtered::<&Transform, With<ResonantDeer>>().single(app.world()).unwrap().translation;
        let plan = crate::terrain::terrain_plan(GraphicsPreset::Mobile);
        assert!(at.xz().length() > crate::terrain::rim_radius(at.x, at.z, 0, plan) + 0.1, "deer left the band: {at:?}");
        assert!((at.y - (DEER_STAND_Y - 1.38)).abs() <= 0.01, "deer y {}", at.y);
    }

    /// GROUND-SNAP-4 H5b — in Heartwood (no terrace drawn) move_deer keeps the deer on the plate.
    #[test]
    fn ground_snap_4_deer_y_flat_in_heartwood() {
        use shared::local_settings::GraphicsPreset;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default())).init_asset::<Image>().init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<crate::painterly_shader::PainterlyMaterial>().init_resource::<WorldAnswer>().insert_resource(SoftPlayerRealm { current: Some(2) }).init_resource::<crate::human_presence::SoftPresence>().insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(16))).add_plugins(LivingEcologyPlugin);
        let mut inner = shared::local_settings::LocalSettings::default();
        inner.set_graphics_preset(GraphicsPreset::Mobile);
        app.insert_resource(crate::local_settings::LocalSettingsState { inner, dirty: false });
        app.finish();
        app.cleanup();
        crate::test_env::single_thread(&mut app);
        app.world_mut().resource_mut::<EcologyState>().last_kind = AnswerKind::Take;
        app.update();
        let t = std::f32::consts::PI / 8.0;
        app.world_mut().query_filtered::<&mut Transform, With<ResonantDeer>>().single_mut(app.world_mut()).unwrap().translation = Vec3::new(40.0 * t.cos(), DEER_STAND_Y, 40.0 * t.sin());
        app.update();
        let at = app.world_mut().query_filtered::<&Transform, With<ResonantDeer>>().single(app.world()).unwrap().translation;
        assert!(at.xz().length() > crate::terrain::rim_radius(at.x, at.z, 0, crate::terrain::terrain_plan(GraphicsPreset::Mobile)) + 0.1, "deer left the band: {at:?}");
        assert!((at.y - DEER_STAND_Y).abs() <= 0.01, "deer y {}", at.y);
    }
}
