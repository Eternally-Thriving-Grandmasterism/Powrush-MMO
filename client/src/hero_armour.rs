//! WORLD-ART-HERO-1 (Merge 100): AA/AAA Hero Armoured Adventurer Silhouette & Sanctuary Plaza Lanterns.
//!
//! Attaches a sculpted flat-shaded Powrush armoured adventurer kit (layered obsidian-indigo &
//! burnished-gold pauldrons, cuirass with royal-purple sternum crest, flowing lineage-tinted
//! heraldic cape, buckled belt & tabard, armoured greaves, and a readable class weapon silhouette)
//! to `TravelerBodyRoot` without altering `TravelerBodyRoot`'s own components, walk animation, or
//! `PersonPart` invariants.
//!
//! Also places four regal obsidian-and-gold Sanctuary Plaza Torch Lanterns framing the central
//! walkways in Sanctuary Prime (hidden outside Sanctuary).
//!
//! Palette contract: regal gold, logo orange, royal purple, obsidian-indigo, rare ruby, vivid
//! lineage accents — ZERO brown/beige/mud, ZERO leaf-skin/green-skin, ZERO bark.

use bevy::prelude::*;
use shared::hex_travel::PlaceId;

use crate::character_shapes::{
    marshal_belt_mesh, marshal_cuirass_mesh, marshal_staff_mesh,
};
use crate::hex_travel::HexTravelState;
#[cfg(test)]
use crate::human_presence::TravelerBodyRoot;
use crate::human_presence::{AuthoredBodyRoot, HumanPresence, SoftPresence, STAND_HEIGHT};
use crate::living_practice_loop::SoftPlayerRealm;
use crate::player_lineage::{Lineage, PlayerLineage};
use crate::prop_shapes::{
    banner_cloth_mesh, crystal_shard_mesh, faceted_gem_mesh, octagonal_plinth_mesh,
    octagonal_ring_mesh,
};
use crate::vegetation::seated_ground;

// ---- Regal Powrush palette (zero brown/beige/mud, zero leaf/green-skin/bark) --------------------

/// Deep obsidian-indigo armour plate.
pub const ARMOUR_OBSIDIAN: [f32; 3] = [0.14, 0.13, 0.28];
/// Darker royal-slate inner plate / greaves.
pub const ARMOUR_SLATE: [f32; 3] = [0.19, 0.18, 0.36];
/// Burnished Powrush regal gold trim, buckles, and filigree.
pub const ARMOUR_GOLD: [f32; 3] = [0.98, 0.78, 0.22];
/// Royal-purple crest & mantle base.
pub const ARMOUR_ROYAL_PURPLE: [f32; 3] = [0.46, 0.22, 0.82];
/// Logo-orange / amber warm lantern crystal.
pub const LANTERN_AMBER: [f32; 3] = [1.00, 0.56, 0.12];
/// Rare ruby weapon/pommel crystal accent.
pub const WEAPON_RUBY: [f32; 3] = [0.92, 0.16, 0.34];
/// High-sheen forged steel blade.
pub const WEAPON_STEEL: [f32; 3] = [0.76, 0.80, 0.94];

/// Four Sanctuary Plaza Torch Lanterns framing the central stone approaches around the yard.
/// Kept clear of glow shrines, Vance, the Forge, and the Coalition road.
pub const SANCTUARY_LANTERN_SPOTS: [[f32; 2]; 4] =
    [[-5.8, -5.2], [6.4, -5.8], [-5.6, 5.4], [5.4, 5.4]];

// ---- Components ---------------------------------------------------------------------------------

/// Child root under `TravelerBodyRoot` holding the sculpted hero armour kit.
#[derive(Component, Debug)]
pub struct HeroArmourRoot;

/// Marker on every sculpted hero armour mesh part (declared `NoCollide` in `entity_policy.rs`).
#[derive(Component, Debug)]
pub struct HeroArmourPart;

/// Marker on the flowing heraldic cape so movement speed drives a subtle dynamic billow.
#[derive(Component, Debug)]
pub struct HeroCapePart;

/// Marker on cloth pieces (cape + tabard) that carry the player's lineage tint.
#[derive(Component, Debug)]
pub struct HeroLineageCloth;

/// HERO-READABILITY-1: burnished-gold hem along the bottom of the heraldic cape, so the cape
/// edge reads against the paving from the back at the default camera.
#[derive(Component, Debug)]
pub struct HeroCapeHem;

/// HERO-READABILITY-1: the heraldic cape size (was 0.40 x 0.86 in WORLD-ART-HERO-1).
pub const HERO_CAPE_WIDTH: f32 = 0.74;
pub const HERO_CAPE_HEIGHT: f32 = 0.98;
/// HERO-READABILITY-1: pauldron scale (was 0.86).
pub const HERO_PAULDRON_SCALE: f32 = 1.08;

/// Marker on the Sanctuary Plaza Torch Lantern roots (shown in Sanctuary only).
#[derive(Component, Debug)]
pub struct SanctuaryLanternRoot;

/// Marker on Sanctuary Plaza Torch Lantern mesh parts (declared `NoCollide` in `entity_policy.rs`).
#[derive(Component, Debug)]
pub struct SanctuaryLanternPart;

/// Tracks which lineage tint is currently painted on the hero's heraldic cloth.
#[derive(Resource, Default, Debug)]
struct PaintedHeroLineage(Option<Lineage>);

// ---- Pure colour helpers (unit-tested against look-card guards) ---------------------------------

/// Blends the player's `Lineage::tint()` with regal royal-purple so every lineage reads distinctly
/// on the heraldic cape and tabard while never drifting into leaf-green, bark, or mud.
pub fn hero_cloth_color(lineage: Lineage) -> Color {
    let l = lineage.tint().to_srgba();
    let base = ARMOUR_ROYAL_PURPLE;
    let r = (l.red * 0.62 + base[0] * 0.38).clamp(0.0, 1.0);
    let g = (l.green * 0.50 + base[1] * 0.50).clamp(0.0, 1.0);
    let b = (l.blue * 0.62 + base[2] * 0.38).clamp(0.0, 1.0);
    Color::srgb(r, g, b)
}

/// Every base palette colour used by the hero armour kit for a given lineage (for guard tests).
pub fn hero_palette_colors(lineage: Lineage) -> [Color; 7] {
    let c = |rgb: [f32; 3]| Color::srgb(rgb[0], rgb[1], rgb[2]);
    [
        c(ARMOUR_OBSIDIAN),
        c(ARMOUR_SLATE),
        c(ARMOUR_GOLD),
        c(ARMOUR_ROYAL_PURPLE),
        c(WEAPON_RUBY),
        c(WEAPON_STEEL),
        hero_cloth_color(lineage),
    ]
}

/// Every base palette colour used by the Sanctuary Plaza Torch Lanterns.
pub fn lantern_palette_colors() -> [Color; 4] {
    let c = |rgb: [f32; 3]| Color::srgb(rgb[0], rgb[1], rgb[2]);
    [
        c(ARMOUR_OBSIDIAN),
        c(ARMOUR_GOLD),
        c(ARMOUR_ROYAL_PURPLE),
        c(LANTERN_AMBER),
    ]
}

fn armour_mat(rgb: [f32; 3], metallic: f32, roughness: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(rgb[0], rgb[1], rgb[2]),
        metallic,
        perceptual_roughness: roughness,
        ..default()
    }
}

fn emissive_mat(rgb: [f32; 3], glow: f32, metallic: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(rgb[0], rgb[1], rgb[2]),
        emissive: LinearRgba::rgb(rgb[0] * glow, rgb[1] * glow, rgb[2] * glow),
        metallic,
        perceptual_roughness: 0.20,
        ..default()
    }
}

fn spawn_part(
    parent: &mut ChildSpawnerCommands,
    name: &'static str,
    mesh: Handle<Mesh>,
    mat: Handle<StandardMaterial>,
    transform: Transform,
    extra_cape: bool,
    extra_cloth: bool,
) -> Entity {
    let mut e = parent.spawn((
        Name::new(name),
        HeroArmourPart,
        Mesh3d(mesh),
        MeshMaterial3d(mat),
        transform,
        Visibility::Inherited,
    ));
    if extra_cape {
        e.insert(HeroCapePart);
    }
    if extra_cloth {
        e.insert(HeroLineageCloth);
    }
    e.id()
}

/// HERO-READABILITY-1: a gold cape hem or edge trim, spawned through `spawn_part`.
fn spawn_cape_gold(
    parent: &mut ChildSpawnerCommands,
    name: &'static str,
    mesh: Handle<Mesh>,
    mat: Handle<StandardMaterial>,
    transform: Transform,
) {
    let e = spawn_part(parent, name, mesh, mat, transform, false, false);
    parent.commands().entity(e).insert(HeroCapeHem);
}


// ---- HERO-ARMOUR-FIT-1: fitted pauldrons, bone-fitted greaves and a draped cape ----------

/// HERO-ARMOUR-FIT-1: a greave or sabaton that rides a rig bone (LowerLeg or Foot).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FitKind {
    Greave,
    Sabaton,
}

/// HERO-ARMOUR-FIT-1: a greave, cuff or sabaton waiting to be fitted onto a rig bone.
#[derive(Component, Debug)]
pub struct HeroBoneFitSlot {
    /// -1 for the armour's left (-X), 1 for its right (+X).
    pub side: f32,
    pub kind: FitKind,
    pub done: bool,
}

#[derive(Component, Debug)]
pub struct HeroBoneFit;

/// Bone scale on the licensed rig (ancestors carry x100).
const FIT_BONE_SCALE: f32 = 0.01;

fn fit_tri(pos: &mut Vec<[f32; 3]>, a: Vec3, b: Vec3, c: Vec3) {
    pos.push(a.to_array());
    pos.push(b.to_array());
    pos.push(c.to_array());
}

fn fit_quad(pos: &mut Vec<[f32; 3]>, a: Vec3, b: Vec3, c: Vec3, d: Vec3) {
    fit_tri(pos, a, b, c);
    fit_tri(pos, a, c, d);
}

fn fit_soup(pos: Vec<[f32; 3]>) -> Mesh {
    let mut normals = Vec::with_capacity(pos.len());
    let mut uv = Vec::with_capacity(pos.len());
    for tri in pos.as_chunks::<3>().0 {
        let a = Vec3::from_array(tri[0]);
        let b = Vec3::from_array(tri[1]);
        let c = Vec3::from_array(tri[2]);
        let n = (b - a).cross(c - a).normalize_or(Vec3::Y).to_array();
        normals.extend_from_slice(&[n, n, n]);
        uv.extend_from_slice(&[[0.0, 0.0], [1.0, 0.0], [0.5, 1.0]]);
    }
    let mut m = Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::default(),
    );
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    m
}

/// Closed lathe around +Y through rings of (radius, y), `sides` facets.
fn fit_lathe(rings: &[(f32, f32)], sides: usize, scale_xz: Vec2) -> Vec<[f32; 3]> {
    let mut pos = Vec::new();
    let pt = |r: f32, y: f32, k: usize| {
        let a = k as f32 / sides as f32 * std::f32::consts::TAU;
        Vec3::new(r * a.cos() * scale_xz.x, y, r * a.sin() * scale_xz.y)
    };
    for w in rings.windows(2) {
        let (r0, y0) = w[0];
        let (r1, y1) = w[1];
        for k in 0..sides {
            let k1 = (k + 1) % sides;
            let (a, b, c, d) = (pt(r0, y0, k), pt(r0, y0, k1), pt(r1, y1, k1), pt(r1, y1, k));
            if r0 <= 1e-5 {
                fit_tri(&mut pos, a, c, d);
            } else if r1 <= 1e-5 {
                fit_tri(&mut pos, a, b, c);
            } else {
                fit_quad(&mut pos, a, b, c, d);
            }
        }
    }
    pos
}

/// Fitted layered pauldron: a rounded dome hugging the shoulder, a lower lame flaring
/// slightly down the upper arm, and a bevelled rim. `side` is -1 for the left shoulder
/// and 1 for the right; the mesh is mirrored in itself so winding stays outward.
/// Centred on the shoulder joint, dome top toward +Y.
pub fn fitted_pauldron_mesh(side: f32) -> Mesh {
    let mut pos = fit_lathe(
        &[
            (0.0, 0.075),
            (0.055, 0.066),
            (0.092, 0.040),
            (0.108, 0.008),
            (0.104, -0.012),
        ],
        10,
        Vec2::new(1.0, 0.86),
    );
    // Lower lame: a second rounded plate under the dome, reaching down the arm.
    let mut lame = fit_lathe(
        &[
            (0.100, -0.004),
            (0.112, -0.030),
            (0.104, -0.062),
            (0.080, -0.080),
            (0.0, -0.086),
        ],
        10,
        Vec2::new(1.0, 0.86),
    );
    for v in &mut lame {
        v[0] += 0.012;
    }
    pos.extend(lame);
    if side < 0.0 {
        for v in &mut pos {
            v[0] = -v[0];
        }
        for tri in pos.as_chunks_mut::<3>().0 {
            tri.swap(1, 2);
        }
    }
    fit_soup(pos)
}

/// Gold bevel rim around the pauldron's lower edge.
pub fn fitted_pauldron_rim_mesh() -> Mesh {
    fit_soup(fit_lathe(
        &[
            (0.101, -0.006),
            (0.114, -0.014),
            (0.114, -0.028),
            (0.101, -0.034),
            (0.101, -0.006),
        ],
        10,
        Vec2::new(1.0, 0.86),
    ))
}

/// Shin greave in bone space: a fitted tapered shell along the shin, from just under the
/// knee (`y_top`, negative along the bone's down axis) to the ankle (`y_bot`). Built
/// around +Y; the bone fit turns it to follow the shin.
fn fit_double(mut pos: Vec<[f32; 3]>) -> Vec<[f32; 3]> {
    let n = pos.len();
    for t in 0..n / 3 {
        let (a, b, c) = (pos[t * 3], pos[t * 3 + 1], pos[t * 3 + 2]);
        pos.push(a);
        pos.push(c);
        pos.push(b);
    }
    pos
}

pub fn fitted_greave_mesh() -> Mesh {
    fit_soup(fit_double(fit_lathe(
        &[
            (0.0, -0.02),
            (0.074, -0.02),
            (0.076, 0.02),
            (0.068, 0.14),
            (0.062, 0.26),
            (0.060, 0.20),
            (0.064, 0.22),
            (0.0, 0.22),
        ],
        8,
        Vec2::new(1.0, 1.08),
    )))
}

/// Gold cuff at the greave top (just below the knee).
pub fn fitted_greave_cuff_mesh() -> Mesh {
    fit_soup(fit_lathe(
        &[
            (0.070, -0.03),
            (0.084, -0.02),
            (0.084, 0.02),
            (0.070, 0.03),
            (0.070, -0.03),
        ],
        8,
        Vec2::new(1.0, 1.08),
    ))
}

/// Sabaton in foot-bone space. The foot bone's local +Y runs toward the toe and local
/// -Z points up, so the shell is built along +Y with its sole toward +Z.
pub fn fitted_sabaton_mesh() -> Mesh {
    // Built in LowerLeg local space: +Y runs down toward the ankle, the toe points to -Z.
    let mut pos = Vec::new();
    // Cross-sections from heel to toe: (z, half width, top y, sole y).
    let secs: [(f32, f32, f32, f32); 5] = [
        (0.075, 0.056, 0.295, 0.435),
        (0.000, 0.064, 0.285, 0.445),
        (-0.080, 0.064, 0.320, 0.448),
        (-0.160, 0.058, 0.355, 0.450),
        (-0.225, 0.032, 0.390, 0.445),
    ];
    let ring = |s: &(f32, f32, f32, f32)| {
        let (z, w, top, bot) = *s;
        [
            Vec3::new(-w, top, z),
            Vec3::new(w, top, z),
            Vec3::new(w * 1.05, (top + bot) * 0.5, z),
            Vec3::new(w, bot, z),
            Vec3::new(-w, bot, z),
            Vec3::new(-w * 1.05, (top + bot) * 0.5, z),
        ]
    };
    for w in secs.windows(2) {
        let (a, b) = (ring(&w[0]), ring(&w[1]));
        for k in 0..6 {
            let k1 = (k + 1) % 6;
            fit_quad(&mut pos, a[k], a[k1], b[k1], b[k]);
        }
    }
    let back = ring(&secs[0]);
    let front = ring(&secs[4]);
    for k in 1..5 {
        fit_tri(&mut pos, back[0], back[k], back[k + 1]);
        fit_tri(&mut pos, front[0], front[k + 1], front[k]);
    }
    let n = pos.len();
    for t in 0..n / 3 {
        let (a, b, c) = (pos[t * 3], pos[t * 3 + 1], pos[t * 3 + 2]);
        pos.push(a);
        pos.push(c);
        pos.push(b);
    }
    fit_soup(pos)
}

/// Draped cape rows: (drop below the clasp, half width, backward depth of the centre).
const CAPE_ROWS: [(f32, f32, f32); 6] = [
    (0.00, 0.17, 0.00),
    (0.16, 0.25, 0.05),
    (0.36, 0.31, 0.10),
    (0.58, 0.35, 0.15),
    (0.80, 0.37, 0.20),
    (1.00, 0.36, 0.27),
];
const CAPE_COLS: usize = 8;

/// Point on the draped cape surface. `u` runs -1..1 across, `row` picks a drape row.
fn cape_point(row: usize, u: f32, height: f32) -> Vec3 {
    let (d, hw, back) = CAPE_ROWS[row];
    // Cloth wraps forward around the body toward the edges, and the hem kicks outward.
    let wrap = 0.075 * u * u;
    let fold = 0.012 * (u * std::f32::consts::PI * 2.0).cos() * (row as f32 / 5.0);
    let sag = if row == CAPE_ROWS.len() - 1 { 0.025 * (1.0 - u * u) } else { 0.0 };
    Vec3::new(u * hw, -d * height - sag, -back - fold + wrap)
}

/// HERO-ARMOUR-FIT-1: natural tapered multi-segment draped cape hanging from y = 0
/// (shoulder clasp) down to y = -height, narrow at the shoulders, flaring to the hem,
/// curving back and outward, with soft folds. Double-sided.
pub fn draped_cape_mesh(height: f32) -> Mesh {
    let mut pos = Vec::new();
    for row in 0..CAPE_ROWS.len() - 1 {
        for c in 0..CAPE_COLS {
            let u0 = -1.0 + 2.0 * c as f32 / CAPE_COLS as f32;
            let u1 = -1.0 + 2.0 * (c + 1) as f32 / CAPE_COLS as f32;
            let a = cape_point(row, u0, height);
            let b = cape_point(row, u1, height);
            let cc = cape_point(row + 1, u1, height);
            let d = cape_point(row + 1, u0, height);
            fit_quad(&mut pos, a, d, cc, b);
            fit_quad(&mut pos, a, b, cc, d);
        }
    }
    fit_soup(pos)
}

/// Gold trim following one draped cape edge (`u` = -1 or 1) or the hem (`hem`).
pub fn draped_cape_trim_mesh(height: f32, edge: f32, hem: bool) -> Mesh {
    let mut pos = Vec::new();
    let off = Vec3::new(0.0, 0.0, -0.006);
    let w = 0.018;
    if hem {
        let row = CAPE_ROWS.len() - 1;
        for c in 0..CAPE_COLS {
            let u0 = -1.0 + 2.0 * c as f32 / CAPE_COLS as f32;
            let u1 = -1.0 + 2.0 * (c + 1) as f32 / CAPE_COLS as f32;
            let a = cape_point(row, u0, height) + off;
            let b = cape_point(row, u1, height) + off;
            let up = Vec3::new(0.0, w * 1.6, 0.0);
            fit_quad(&mut pos, a, b, b + up, a + up);
            fit_quad(&mut pos, a, a + up, b + up, b);
        }
    } else {
        for row in 0..CAPE_ROWS.len() - 1 {
            let a = cape_point(row, edge, height) + off;
            let b = cape_point(row + 1, edge, height) + off;
            let inward = Vec3::new(-edge * w * 1.6, 0.0, 0.0);
            fit_quad(&mut pos, a, b, b + inward, a + inward);
            fit_quad(&mut pos, a, a + inward, b + inward, b);
        }
    }
    fit_soup(pos)
}

/// Shoulder clasp: a small gold dome at the cape top.
pub fn cape_clasp_mesh() -> Mesh {
    fit_soup(fit_lathe(
        &[(0.0, 0.022), (0.026, 0.014), (0.034, 0.0), (0.026, -0.014), (0.0, -0.022)],
        8,
        Vec2::ONE,
    ))
}

// ---- Systems ------------------------------------------------------------------------------------

/// HERO-READABILITY-1: the player's body root: the licensed rig, or the no-file fallback
/// body. The private authored UAL1 body is left alone.
#[derive(bevy::ecs::system::SystemParam)]
struct HeroBodyRoots<'w, 's> {
    roots: Query<
        'w,
        's,
        Entity,
        (
            With<HumanPresence>,
            Without<AuthoredBodyRoot>,
        ),
    >,
    // CREATOR-PREVIEW-1: the creator's preview body wears the same hero armour kit.
    preview: Query<'w, 's, Entity, With<crate::creator_preview::CreatorPreviewDress>>,
}

/// Attaches the sculpted hero armour kit as a child of the player's body root once spawned.
fn attach_hero_armour(
    mut commands: Commands,
    // HERO-READABILITY-1: the licensed rig, or the no-file fallback body (the HumanPresence
    // root that carries its own hip mesh). The private authored UAL1 body is left alone.
    roots: HeroBodyRoots,
    dressed: Query<&ChildOf, With<HeroArmourRoot>>,
    lineage: Option<Res<PlayerLineage>>,
    meshes: Option<ResMut<Assets<Mesh>>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
    mut painted: ResMut<PaintedHeroLineage>,
) {
    let Some(root) = roots
        .roots
        .iter()
        .chain(roots.preview.iter())
        .find(|r| !dressed.iter().any(|c| c.parent() == *r))
    else {
        return;
    };
    let (Some(mut meshes), Some(mut mats)) = (meshes, materials) else {
        return;
    };

    let lin = lineage.as_deref().map_or(Lineage::Human, |l| l.current);
    painted.0 = Some(lin);

    let obsidian = mats.add(armour_mat(ARMOUR_OBSIDIAN, 0.72, 0.28));
    let slate = mats.add(armour_mat(ARMOUR_SLATE, 0.64, 0.32));
    let gold = mats.add(armour_mat(ARMOUR_GOLD, 0.90, 0.20));
    let cloth = mats.add(StandardMaterial {
        base_color: hero_cloth_color(lin),
        metallic: 0.12,
        perceptual_roughness: 0.68,
        cull_mode: None,
        ..default()
    });
    let crest_gem = mats.add(emissive_mat(ARMOUR_ROYAL_PURPLE, 1.35, 0.25));
    let ruby_gem = mats.add(emissive_mat(WEAPON_RUBY, 1.45, 0.25));
    let steel = mats.add(armour_mat(WEAPON_STEEL, 0.92, 0.18));
    let cape_stripe = mats.add(StandardMaterial {
        base_color: Color::srgb(
            ARMOUR_ROYAL_PURPLE[0],
            ARMOUR_ROYAL_PURPLE[1],
            ARMOUR_ROYAL_PURPLE[2],
        ),
        metallic: 0.10,
        perceptual_roughness: 0.66,
        cull_mode: None,
        ..default()
    });

    let cuirass_m = meshes.add(marshal_cuirass_mesh(0.46));
    let gorget_m = meshes.add(octagonal_ring_mesh(0.125, 0.175, 0.045));
    let chest_gem_m = meshes.add(faceted_gem_mesh(0.068, 0.088));
    let pauldron_l_m = meshes.add(fitted_pauldron_mesh(-1.0));
    let pauldron_r_m = meshes.add(fitted_pauldron_mesh(1.0));
    let pauldron_trim_m = meshes.add(fitted_pauldron_rim_mesh());
    let cape_m = meshes.add(draped_cape_mesh(HERO_CAPE_HEIGHT));
    let cape_hem_m = meshes.add(draped_cape_trim_mesh(HERO_CAPE_HEIGHT, 0.0, true));
    let cape_trim_m = meshes.add(draped_cape_trim_mesh(HERO_CAPE_HEIGHT, -1.0, false));
    let cape_trim_r_m = meshes.add(draped_cape_trim_mesh(HERO_CAPE_HEIGHT, 1.0, false));
    let cape_stripe_m = meshes.add(banner_cloth_mesh(0.07, HERO_CAPE_HEIGHT * 0.80, 0.012));
    let belt_m = meshes.add(marshal_belt_mesh(0.185, 0.145, 0.085));
    let buckle_m = meshes.add(faceted_gem_mesh(0.055, 0.045));
    let tabard_m = meshes.add(banner_cloth_mesh(0.17, 0.38, 0.018));
    let boot_m = meshes.add(fitted_greave_mesh());
    let knee_ring_m = meshes.add(fitted_greave_cuff_mesh());
    let sabaton_m = meshes.add(fitted_sabaton_mesh());
    let clasp_m = meshes.add(cape_clasp_mesh());
    let weapon_shaft_m = meshes.add(marshal_staff_mesh(1.12));
    let weapon_blade_m = meshes.add(crystal_shard_mesh(0.075, 0.44));
    let weapon_guard_m = meshes.add(octagonal_ring_mesh(0.065, 0.115, 0.030));

    commands.entity(root).with_children(|parent| {
        parent
            .spawn((
                Name::new("HeroArmourRoot"),
                HeroArmourRoot,
                Transform::from_xyz(0.0, -STAND_HEIGHT, 0.0),
                Visibility::Inherited,
            ))
            .with_children(|armour| {
                // Sculpted obsidian-indigo cuirass + burnished-gold gorget collar + royal-purple sternum crest
                spawn_part(
                    armour,
                    "HeroArmourCuirass",
                    cuirass_m,
                    obsidian.clone(),
                    Transform::from_xyz(0.0, 0.94, 0.0).with_scale(Vec3::new(0.84, 1.0, 0.86)),
                    false,
                    false,
                );
                spawn_part(
                    armour,
                    "HeroArmourGorget",
                    gorget_m,
                    gold.clone(),
                    Transform::from_xyz(0.0, 1.38, 0.01),
                    false,
                    false,
                );
                spawn_part(
                    armour,
                    "HeroArmourChestCrest",
                    chest_gem_m,
                    crest_gem,
                    Transform::from_xyz(0.0, 1.23, 0.16),
                    false,
                    false,
                );

                // Layered sculpted pauldrons + burnished-gold upper rim trim
                spawn_part(
                    armour,
                    "HeroArmourPauldronL",
                    pauldron_l_m,
                    obsidian.clone(),
                    Transform::from_xyz(-0.165, 1.405, 0.05),
                    false,
                    false,
                );
                spawn_part(
                    armour,
                    "HeroArmourPauldronR",
                    pauldron_r_m,
                    obsidian.clone(),
                    Transform::from_xyz(0.165, 1.405, 0.05),
                    false,
                    false,
                );
                spawn_part(
                    armour,
                    "HeroArmourPauldronTrimL",
                    pauldron_trim_m.clone(),
                    gold.clone(),
                    Transform::from_xyz(-0.165, 1.405, 0.05),
                    false,
                    false,
                );
                spawn_part(
                    armour,
                    "HeroArmourPauldronTrimR",
                    pauldron_trim_m,
                    gold.clone(),
                    Transform::from_xyz(0.165, 1.405, 0.05),
                    false,
                    false,
                );

                // Flowing lineage-tinted heraldic cape / mantle on the back
                let cape = spawn_part(
                    armour,
                    "HeroArmourCape",
                    cape_m,
                    cloth.clone(),
                    Transform::from_xyz(0.0, 1.40, -0.17),
                    true,
                    true,
                );
                armour
                    .commands()
                    .entity(cape)
                    .with_children(|c| {
                        // Gold hem along the cape bottom and gold trim down both cape edges.
                        spawn_cape_gold(
                            c,
                            "HeroArmourCapeHem",
                            cape_hem_m,
                            gold.clone(),
                            Transform::IDENTITY,
                        );
                        for (name, sx) in [
                            ("HeroArmourCapeTrimL", -1.0_f32),
                            ("HeroArmourCapeTrimR", 1.0),
                        ] {
                            spawn_cape_gold(
                                c,
                                name,
                                if sx < 0.0 { cape_trim_m.clone() } else { cape_trim_r_m.clone() },
                                gold.clone(),
                                Transform::IDENTITY,
                            );
                        }
                        spawn_part(
                            c,
                            "HeroArmourCapeStripe",
                            cape_stripe_m,
                            cape_stripe.clone(),
                            Transform::from_xyz(0.0, -HERO_CAPE_HEIGHT * 0.50, -0.215),
                            false,
                            false,
                        );
                    });

                // Shoulder clasps where the cape hangs.
                for sx in [-1.0_f32, 1.0] {
                    spawn_part(
                        armour,
                        "HeroArmourCapeClasp",
                        clasp_m.clone(),
                        gold.clone(),
                        Transform::from_xyz(sx * 0.15, 1.41, -0.12),
                        false,
                        false,
                    );
                }

                // Royal-purple stripe down the middle of the cape back.
                // Buckled belt, gold clasp, and front heraldic tabard
                spawn_part(
                    armour,
                    "HeroArmourBelt",
                    belt_m,
                    slate.clone(),
                    Transform::from_xyz(0.0, 0.90, 0.0),
                    false,
                    false,
                );
                spawn_part(
                    armour,
                    "HeroArmourBuckle",
                    buckle_m.clone(),
                    gold.clone(),
                    Transform::from_xyz(0.0, 0.93, 0.155),
                    false,
                    false,
                );
                spawn_part(
                    armour,
                    "HeroArmourTabardFront",
                    tabard_m,
                    cloth,
                    Transform::from_xyz(0.0, 0.89, 0.148),
                    false,
                    true,
                );

                // HERO-ARMOUR-FIT-1: fitted shin greaves with gold cuffs and fitted sabatons.
                // On the licensed rig they are moved onto the LowerLeg and Foot bones so they
                // follow idle and stride; the fallback body keeps them on the armour root.
                for (tag, sx) in [("L", -0.105_f32), ("R", 0.105)] {
                    let side = if tag == "L" { -1.0 } else { 1.0 };
                    let g = spawn_part(
                        armour,
                        if tag == "L" { "HeroArmourGreaveL" } else { "HeroArmourGreaveR" },
                        boot_m.clone(),
                        slate.clone(),
                        Transform::from_xyz(sx, 0.02, 0.01),
                        false,
                        false,
                    );
                    let cuff = spawn_part(
                        armour,
                        if tag == "L" { "HeroArmourKneeTrimL" } else { "HeroArmourKneeTrimR" },
                        knee_ring_m.clone(),
                        gold.clone(),
                        Transform::from_xyz(sx, 0.02, 0.01),
                        false,
                        false,
                    );
                    let sab = spawn_part(
                        armour,
                        if tag == "L" { "HeroArmourSabatonL" } else { "HeroArmourSabatonR" },
                        sabaton_m.clone(),
                        slate.clone(),
                        Transform::from_xyz(sx, 0.0, 0.06),
                        false,
                        false,
                    );
                    for (e, kind) in [(g, FitKind::Greave), (cuff, FitKind::Greave), (sab, FitKind::Sabaton)] {
                        armour.commands().entity(e).insert(HeroBoneFitSlot { side, kind, done: false });
                    }
                }

                // Readable diagonal back-slung forged-steel & gold adventurer blade/halberd silhouette
                let weapon_rot = Quat::from_rotation_z(-0.56) * Quat::from_rotation_x(0.08);
                spawn_part(
                    armour,
                    "HeroArmourWeaponShaft",
                    weapon_shaft_m,
                    gold.clone(),
                    Transform::from_xyz(-0.08, 0.72, -0.19).with_rotation(weapon_rot),
                    false,
                    false,
                );
                spawn_part(
                    armour,
                    "HeroArmourWeaponBlade",
                    weapon_blade_m,
                    steel,
                    Transform::from_xyz(0.24, 1.38, -0.22).with_rotation(weapon_rot),
                    false,
                    false,
                );
                spawn_part(
                    armour,
                    "HeroArmourWeaponGuard",
                    weapon_guard_m,
                    gold,
                    Transform::from_xyz(0.18, 1.26, -0.21).with_rotation(weapon_rot),
                    false,
                    false,
                );
                spawn_part(
                    armour,
                    "HeroArmourWeaponPommel",
                    buckle_m,
                    ruby_gem,
                    Transform::from_xyz(-0.12, 0.78, -0.18),
                    false,
                    false,
                );
            });
    });
}


/// HERO-ARMOUR-FIT-1: move greaves, cuffs and sabatons onto the licensed rig's leg bones
/// so they follow the legs at idle and through the stride. Parts are built in metres in
/// the bone's own axes; the bone's x100 scale is cancelled by a 0.01 child scale.
fn fit_hero_parts_to_bones(
    mut commands: Commands,
    mut slots: Query<(Entity, &mut HeroBoneFitSlot, &ChildOf)>,
    parents: Query<&ChildOf>,
    children: Query<&Children>,
    names: Query<&Name>,
) {
    for (e, mut slot, child_of) in &mut slots {
        if slot.done {
            continue;
        }
        let armour_root = child_of.parent();
        let Ok(body) = parents.get(armour_root).map(|c| c.parent()) else {
            continue;
        };
        // The rig's LowerLeg.L sits on +X and LowerLeg.R on -X; armour "L" is -X.
        let bone_side = if slot.side < 0.0 { "R" } else { "L" };
        let want = match slot.kind {
            FitKind::Greave => format!("LowerLeg.{bone_side}"),
            FitKind::Sabaton => format!("LowerLeg.{bone_side}"),
        };
        let Some(bone) = children
            .iter_descendants(body)
            .find(|&d| names.get(d).is_ok_and(|n| n.as_str() == want))
        else {
            continue;
        };
        let tf = match slot.kind {
            // LowerLeg local +Y runs from the knee down to the ankle.
            FitKind::Greave => Transform::from_scale(Vec3::splat(FIT_BONE_SCALE)),
            // Foot local +Y runs to the toe.
            FitKind::Sabaton => Transform::from_scale(Vec3::splat(FIT_BONE_SCALE)),
        };
        commands.entity(e).insert((ChildOf(bone), tf, HeroBoneFit));
        slot.done = true;
        info!("HERO-ARMOUR-FIT-1 fitted {:?} side {} onto {}", slot.kind, slot.side, want);
    }
}

/// Keeps the hero's heraldic cloth synced whenever `PlayerLineage` changes.
fn sync_hero_lineage_cloth(
    lineage: Option<Res<PlayerLineage>>,
    mut painted: ResMut<PaintedHeroLineage>,
    cloth_parts: Query<
        &MeshMaterial3d<StandardMaterial>,
        (With<HeroLineageCloth>, Without<crate::creator_preview::CreatorPreviewCloth>),
    >,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
) {
    let Some(lin) = lineage.as_deref().map(|l| l.current) else {
        return;
    };
    if painted.0 == Some(lin) {
        return;
    }
    let Some(mut mats) = materials else {
        return;
    };
    let target = hero_cloth_color(lin);
    for mat_handle in &cloth_parts {
        if let Some(mut mat) = mats.get_mut(&mat_handle.0) {
            mat.base_color = target;
        }
    }
    painted.0 = Some(lin);
}

/// Subtle dynamic cape billow driven by player ground speed.
fn animate_hero_cape(
    presence: Option<Res<SoftPresence>>,
    time: Res<Time>,
    mut capes: Query<&mut Transform, With<HeroCapePart>>,
) {
    let speed = presence
        .as_deref()
        .map_or(0.0, |p| Vec2::new(p.velocity.x, p.velocity.z).length());
    let flutter =
        (time.elapsed_secs() * (2.6 + speed * 1.4)).sin() * (0.03 + speed.min(6.0) * 0.012);
    let billow = (speed * 0.065).clamp(0.0, 0.36) + flutter;
    for mut tf in &mut capes {
        tf.rotation = Quat::from_rotation_x(billow);
    }
}

/// Spawns four sculpted obsidian-and-gold Sanctuary Plaza Torch Lanterns once on startup.
fn spawn_sanctuary_lanterns(
    mut commands: Commands,
    existing: Query<Entity, With<SanctuaryLanternRoot>>,
    meshes: Option<ResMut<Assets<Mesh>>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
) {
    if !existing.is_empty() {
        return;
    }
    let (Some(mut meshes), Some(mut mats)) = (meshes, materials) else {
        return;
    };

    let obsidian = mats.add(armour_mat(ARMOUR_OBSIDIAN, 0.65, 0.32));
    let gold = mats.add(armour_mat(ARMOUR_GOLD, 0.90, 0.20));
    let purple = mats.add(emissive_mat(ARMOUR_ROYAL_PURPLE, 0.95, 0.25));
    let amber = mats.add(emissive_mat(LANTERN_AMBER, 2.2, 0.15));

    let plinth_m = meshes.add(octagonal_plinth_mesh(0.46, 0.28, 0.08));
    let shaft_m = meshes.add(octagonal_plinth_mesh(0.15, 2.05, 0.02));
    let collar_m = meshes.add(octagonal_ring_mesh(0.16, 0.24, 0.06));
    let crown_m = meshes.add(octagonal_ring_mesh(0.24, 0.33, 0.07));
    let crystal_m = meshes.add(faceted_gem_mesh(0.20, 0.30));
    let finial_m = meshes.add(crystal_shard_mesh(0.11, 0.28));

    for (idx, [x, z]) in SANCTUARY_LANTERN_SPOTS.into_iter().enumerate() {
        let y = seated_ground(x, z);
        commands
            .spawn((
                Name::new(format!("SanctuaryLanternRoot{idx}")),
                SanctuaryLanternRoot,
                Transform::from_xyz(x, y, z),
                Visibility::Visible,
            ))
            .with_children(|c| {
                let mut add = |label: &'static str,
                               m: Handle<Mesh>,
                               mat: Handle<StandardMaterial>,
                               tf: Transform| {
                    c.spawn((
                        Name::new(label),
                        SanctuaryLanternPart,
                        Mesh3d(m),
                        MeshMaterial3d(mat),
                        tf,
                        Visibility::Inherited,
                    ));
                };
                add(
                    "SanctuaryLanternPlinth",
                    plinth_m.clone(),
                    obsidian.clone(),
                    Transform::from_xyz(0.0, 0.0, 0.0),
                );
                add(
                    "SanctuaryLanternBaseTrim",
                    collar_m.clone(),
                    gold.clone(),
                    Transform::from_xyz(0.0, 0.28, 0.0),
                );
                add(
                    "SanctuaryLanternColumn",
                    shaft_m.clone(),
                    obsidian.clone(),
                    Transform::from_xyz(0.0, 0.28, 0.0),
                );
                add(
                    "SanctuaryLanternCollar",
                    crown_m.clone(),
                    gold.clone(),
                    Transform::from_xyz(0.0, 2.30, 0.0),
                );
                add(
                    "SanctuaryLanternCrystal",
                    crystal_m.clone(),
                    amber.clone(),
                    Transform::from_xyz(0.0, 2.55, 0.0),
                );
                add(
                    "SanctuaryLanternCrown",
                    collar_m.clone(),
                    gold.clone(),
                    Transform::from_xyz(0.0, 2.84, 0.0),
                );
                add(
                    "SanctuaryLanternFinial",
                    finial_m.clone(),
                    purple.clone(),
                    Transform::from_xyz(0.0, 2.90, 0.0),
                );
                c.spawn((
                    PointLight {
                        color: Color::srgb(1.0, 0.68, 0.28),
                        intensity: 18_000.0,
                        range: 9.5,
                        shadow_maps_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(0.0, 2.65, 0.0),
                ));
            });
    }
}

/// Shows the Sanctuary Plaza Torch Lanterns only in Sanctuary Prime.
fn sync_sanctuary_lantern_visibility(
    travel: Option<Res<HexTravelState>>,
    realm: Option<Res<SoftPlayerRealm>>,
    mut lanterns: Query<&mut Visibility, With<SanctuaryLanternRoot>>,
) {
    let in_sanctuary = travel
        .as_deref()
        .is_none_or(|t| t.current == PlaceId::Sanctuary)
        && realm
            .as_deref()
            .is_none_or(|r| r.current.is_none_or(|id| id == 0));
    let want = if in_sanctuary {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    for mut vis in &mut lanterns {
        if *vis != want {
            *vis = want;
        }
    }
}

pub struct HeroArmourPlugin;

impl Plugin for HeroArmourPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PaintedHeroLineage>()
            .add_systems(Startup, spawn_sanctuary_lanterns)
            .add_systems(
                Update,
                (
                    attach_hero_armour,
                    fit_hero_parts_to_bones,
                    sync_hero_lineage_cloth,
                    animate_hero_cape,
                    sync_sanctuary_lantern_visibility,
                ),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_leaf_or_green_skin(c: Color) -> bool {
        let s = c.to_srgba();
        s.green > s.red + 0.08 && s.green > s.blue + 0.08
    }

    fn is_bark(c: Color) -> bool {
        let s = c.to_srgba();
        s.red > s.green && s.green > s.blue && (s.red - s.blue) >= 0.12 && s.red <= 0.34
    }

    fn is_brown_or_beige(c: Color) -> bool {
        let s = c.to_srgba();
        s.red > s.green
            && s.green > s.blue
            && (s.red - s.blue) >= 0.06
            && s.red < 0.72
            && s.blue > 0.10
    }

    /// WAH1-1: Every hero armour & lantern material across all five lineages stays clear of
    /// leaf-skin/green-skin, bark, and brown/beige mud (non-vacuous: proves the guards catch bad colours).
    #[test]
    fn wah1_hero_and_lantern_materials_never_trip_leaf_bark_or_mud() {
        // Non-vacuous guard proof
        assert!(is_leaf_or_green_skin(Color::srgb(0.18, 0.42, 0.28)));
        assert!(is_bark(Color::srgb(0.28, 0.18, 0.10)));
        assert!(is_brown_or_beige(Color::srgb(0.55, 0.42, 0.28)));

        let all_lineages = [
            Lineage::Human,
            Lineage::Ambrosian,
            Lineage::Quellorian,
            Lineage::Draek,
            Lineage::Cydruid,
        ];
        for lin in all_lineages {
            for c in hero_palette_colors(lin) {
                assert!(
                    !is_leaf_or_green_skin(c) && !is_bark(c) && !is_brown_or_beige(c),
                    "lineage {lin:?} hero colour tripped guard: {:?}",
                    c.to_srgba()
                );
            }
        }
        for c in lantern_palette_colors() {
            assert!(
                !is_leaf_or_green_skin(c) && !is_bark(c) && !is_brown_or_beige(c),
                "lantern colour tripped guard: {:?}",
                c.to_srgba()
            );
        }
    }

    /// WAH1-2: Hero armour attaches sculpted parts to TravelerBodyRoot without adding Mesh3d
    /// to TravelerBodyRoot or PersonPart children, and lineage tinting updates heraldic cloth live.
    #[test]
    fn wah1_hero_armour_attaches_and_preserves_lineage_tinting() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .insert_resource(PlayerLineage {
                current: Lineage::Human,
            })
            .add_plugins(HeroArmourPlugin);
        crate::test_env::single_thread(&mut app);

        let root = app
            .world_mut()
            .spawn((
                crate::human_presence::HumanPresence,
                TravelerBodyRoot,
                Transform::from_xyz(0.0, STAND_HEIGHT, 0.0),
                Visibility::Visible,
            ))
            .id();

        app.update();
        app.update();

        assert!(
            app.world().get::<Mesh3d>(root).is_none(),
            "TravelerBodyRoot must keep no Mesh3d of its own"
        );
        let part_count = app
            .world_mut()
            .query::<&HeroArmourPart>()
            .iter(app.world())
            .count();
        assert!(
            part_count >= 14,
            "sculpted hero armour kit must spawn full silhouette parts (got {part_count})"
        );
        let cape_count = app
            .world_mut()
            .query::<&HeroCapePart>()
            .iter(app.world())
            .count();
        assert_eq!(cape_count, 1, "one flowing heraldic cape");

        // Switch lineage and confirm cloth material updates cleanly
        let before = hero_cloth_color(Lineage::Human);
        let after_expected = hero_cloth_color(Lineage::Draek);
        assert_ne!(
            before, after_expected,
            "distinct lineages tint heraldic cloth differently"
        );

        app.world_mut().resource_mut::<PlayerLineage>().current = Lineage::Draek;
        app.update();

        let cloth_handles: Vec<Handle<StandardMaterial>> = app
            .world_mut()
            .query_filtered::<&MeshMaterial3d<StandardMaterial>, With<HeroLineageCloth>>()
            .iter(app.world())
            .map(|h| h.0.clone())
            .collect();
        assert!(!cloth_handles.is_empty());
        let mats = app.world().resource::<Assets<StandardMaterial>>();
        for h in cloth_handles {
            let c = mats.get(&h).unwrap().base_color;
            assert_eq!(c, after_expected, "lineage tint must propagate to cloth");
            assert!(!is_leaf_or_green_skin(c) && !is_bark(c));
        }
    }

    /// WAH1-8: Every Sanctuary Plaza Torch Lantern base stays strictly clear of all vegetation
    /// tufts, shrubs, and trees (zero foliage clipping into lantern stone plinths).
    #[test]
    fn wah1_sanctuary_lanterns_clear_all_foliage_and_props() {
        let plants =
            crate::vegetation::vegetation_plants(shared::local_settings::GraphicsPreset::High);
        let min_clearance = 1.15_f32;
        for [lx, lz] in SANCTUARY_LANTERN_SPOTS {
            for p in &plants {
                let d = ((p.x - lx).powi(2) + (p.z - lz).powi(2)).sqrt();
                assert!(
                    d >= min_clearance,
                    "foliage ({:?}) at ({:.2}, {:.2}) clips lantern plinth at ({:.2}, {:.2}) (dist {:.2}m < {:.2}m)",
                    p.kind, p.x, p.z, lx, lz, d, min_clearance
                );
            }
        }
    }

    /// WAH1-3: Four Sanctuary Plaza Torch Lanterns spawn in Sanctuary and hide in other Places.
    #[test]
    fn wah1_sanctuary_lanterns_spawn_and_follow_place() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .insert_resource(HexTravelState::default())
            .add_plugins(HeroArmourPlugin);
        crate::test_env::single_thread(&mut app);
        app.update();

        let vis_list = |app: &mut App| -> Vec<Visibility> {
            app.world_mut()
                .query_filtered::<&Visibility, With<SanctuaryLanternRoot>>()
                .iter(app.world())
                .copied()
                .collect()
        };
        let v0 = vis_list(&mut app);
        assert_eq!(v0.len(), 4);
        assert!(v0.iter().all(|v| *v == Visibility::Visible));

        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Heartwood;
        app.update();
        let v1 = vis_list(&mut app);
        assert!(v1.iter().all(|v| *v == Visibility::Hidden));
    }

    fn hr1_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .insert_resource(PlayerLineage {
                current: Lineage::Human,
            })
            .add_plugins(HeroArmourPlugin);
        crate::test_env::single_thread(&mut app);
        app
    }

    fn cape_entity(app: &mut App) -> Entity {
        app.world_mut()
            .query_filtered::<Entity, With<HeroCapePart>>()
            .single(app.world())
            .unwrap()
    }

    fn hr1_armour_roots_under(app: &mut App, root: Entity) -> usize {
        app.world_mut()
            .query::<(&HeroArmourRoot, &ChildOf)>()
            .iter(app.world())
            .filter(|(_, c)| c.parent() == root)
            .count()
    }

    /// HERO-READABILITY-1: the no-file fallback body (HumanPresence root with its own hip
    /// Mesh3d) wears the same hero armour kit as the licensed rig, attached once.
    #[test]
    fn hero_readability_1_fallback_body_wears_the_hero_armour() {
        let mut app = hr1_app();
        let root = app
            .world_mut()
            .spawn((
                HumanPresence,
                Transform::from_xyz(0.0, STAND_HEIGHT, 0.0),
                Visibility::Visible,
            ))
            .id();
        for _ in 0..4 {
            app.update();
        }
        assert_eq!(
            hr1_armour_roots_under(&mut app, root),
            1,
            "fallback body must wear exactly one hero armour kit"
        );
        let parts = app
            .world_mut()
            .query::<&HeroArmourPart>()
            .iter(app.world())
            .count();
        assert!(parts >= 14, "full hero armour kit on the fallback body (got {parts})");
        let capes = app
            .world_mut()
            .query::<&HeroCapePart>()
            .iter(app.world())
            .count();
        assert_eq!(capes, 1, "one heraldic cape on the fallback body");
    }

    /// HERO-READABILITY-1: the private authored UAL1 body is not dressed by this card.
    #[test]
    fn hero_readability_1_authored_ual1_body_is_left_alone() {
        let mut app = hr1_app();
        let root = app
            .world_mut()
            .spawn((
                HumanPresence,
                AuthoredBodyRoot,
                Transform::from_xyz(0.0, STAND_HEIGHT, 0.0),
                Visibility::Visible,
            ))
            .id();
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(hr1_armour_roots_under(&mut app, root), 0);
    }

    /// HERO-READABILITY-1: the licensed rig keeps one kit, the cape is wider than the
    /// WORLD-ART-HERO-1 cape (0.40), and the cape carries a gold hem and edge trim.
    #[test]
    fn hero_readability_1_rig_cape_is_wider_and_hemmed_once() {
        let mut app = hr1_app();
        let root = app
            .world_mut()
            .spawn((
                HumanPresence,
                TravelerBodyRoot,
                Transform::from_xyz(0.0, STAND_HEIGHT, 0.0),
                Visibility::Visible,
            ))
            .id();
        for _ in 0..4 {
            app.update();
        }
        assert_eq!(hr1_armour_roots_under(&mut app, root), 1, "one kit on the rig");
        // The spawned cape mesh must be wider than the WORLD-ART-HERO-1 cape (0.40 wide).
        let cape = cape_entity(&mut app);
        let cape_mesh = app.world().get::<Mesh3d>(cape).unwrap().0.clone();
        let meshes = app.world().resource::<Assets<Mesh>>();
        let xs = meshes
            .get(&cape_mesh)
            .unwrap()
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap()
            .iter()
            .map(|p| p[0])
            .collect::<Vec<f32>>();
        let width = xs.iter().cloned().fold(f32::MIN, f32::max)
            - xs.iter().cloned().fold(f32::MAX, f32::min);
        assert!(
            width > 0.40 * 0.72 * 2.0 + 0.01,
            "spawned cape wider than the WORLD-ART-HERO-1 cape (got {width})"
        );
        let hems = app
            .world_mut()
            .query::<&HeroCapeHem>()
            .iter(app.world())
            .count();
        assert_eq!(hems, 3, "gold hem plus two gold edge trims");
        let cape = app
            .world_mut()
            .query_filtered::<Entity, With<HeroCapePart>>()
            .single(app.world())
            .unwrap();
        let hem_parents_ok = app
            .world_mut()
            .query_filtered::<&ChildOf, With<HeroCapeHem>>()
            .iter(app.world())
            .all(|c| c.parent() == cape);
        assert!(hem_parents_ok, "hem and trim ride the cape so they billow with it");
    }

    fn haf1_positions(m: &Mesh) -> Vec<[f32; 3]> {
        m.attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|a| a.as_float3())
            .unwrap()
            .to_vec()
    }

    fn haf1_bounds(p: &[[f32; 3]]) -> ([f32; 3], [f32; 3]) {
        let mut lo = [f32::MAX; 3];
        let mut hi = [f32::MIN; 3];
        for v in p {
            for k in 0..3 {
                lo[k] = lo[k].min(v[k]);
                hi[k] = hi[k].max(v[k]);
            }
        }
        (lo, hi)
    }

    #[test]
    fn hero_armour_fit_1_pauldrons_are_rounded_and_hug_the_shoulder() {
        for side in [-1.0_f32, 1.0] {
            let p = haf1_positions(&fitted_pauldron_mesh(side));
            assert!(!p.is_empty());
            let (lo, hi) = haf1_bounds(&p);
            let w = hi[0] - lo[0];
            let d = hi[2] - lo[2];
            assert!(w < 0.26 && d < 0.24, "pauldron stays close to the shoulder (w {w}, d {d})");
            assert!(hi[1] - lo[1] < 0.20, "pauldron is a low dome, not a tall slab");
            // Rounded: the dome narrows toward its top.
            let top: Vec<f32> = p.iter().filter(|v| v[1] > 0.06).map(|v| v[0].abs()).collect();
            let mid: Vec<f32> = p.iter().filter(|v| v[1] < 0.02 && v[1] > -0.02).map(|v| v[0].abs()).collect();
            let tmax = top.iter().cloned().fold(0.0, f32::max);
            let mmax = mid.iter().cloned().fold(0.0, f32::max);
            assert!(tmax < mmax, "dome top is narrower than the rim");
            // Mirrored sides.
            let l = haf1_bounds(&haf1_positions(&fitted_pauldron_mesh(-side)));
            assert!((lo[0] + l.1[0]).abs() < 1e-4 && (hi[0] + l.0[0]).abs() < 1e-4, "pauldrons mirror across X");
        }
        let rim = haf1_positions(&fitted_pauldron_rim_mesh());
        let (lo, hi) = haf1_bounds(&rim);
        assert!(hi[0] - lo[0] < 0.26, "gold rim follows the fitted pauldron");
    }

    #[test]
    fn hero_armour_fit_1_greaves_and_sabatons_fit_the_lower_leg_and_foot() {
        let g = haf1_positions(&fitted_greave_mesh());
        let (lo, hi) = haf1_bounds(&g);
        assert!(hi[0] < 0.09 && hi[2] < 0.095, "greave hugs the shin");
        assert!(lo[1] >= -0.03 && hi[1] <= 0.40 && hi[1] > 0.15, "greave runs from below the knee toward the ankle");
        let c = haf1_positions(&fitted_greave_cuff_mesh());
        let (clo, chi) = haf1_bounds(&c);
        assert!(chi[0] > hi[0] * 0.9 && chi[1] <= 0.04 && clo[1] >= -0.04, "gold cuff sits at the greave top");
        let s = haf1_positions(&fitted_sabaton_mesh());
        let (slo, shi) = haf1_bounds(&s);
        // Foot in LowerLeg space: y about 0.30..0.46 after the lift, toe toward -Z.
        assert!(slo[1] < 0.31 && shi[1] > 0.42, "sabaton spans the foot height");
        assert!(slo[2] <= -0.22 && shi[2] >= 0.07, "sabaton runs from heel to toe");
        assert!(shi[0] < 0.075, "sabaton stays close to the foot");
        assert!(shi[1] < 0.47, "sabaton sole stays above the ground plane");
    }

    #[test]
    fn hero_armour_fit_1_cape_is_a_tapered_draped_cloth_with_trim() {
        let h = HERO_CAPE_HEIGHT;
        let p = haf1_positions(&draped_cape_mesh(h));
        let top = cape_point(0, 1.0, h);
        let hem = cape_point(CAPE_ROWS.len() - 1, 1.0, h);
        assert!(hem.x.abs() > top.x.abs() + 0.1, "cape flares from shoulders to hem");
        assert!(hem.z < top.z - 0.15, "hem curves back and outward");
        let zs: Vec<f32> = (0..CAPE_COLS + 1)
            .map(|c| cape_point(3, -1.0 + 2.0 * c as f32 / CAPE_COLS as f32, h).z)
            .collect();
        let spread = zs.iter().cloned().fold(f32::MIN, f32::max) - zs.iter().cloned().fold(f32::MAX, f32::min);
        assert!(spread > 0.01, "mid drape has folds and wrap, not a flat board");
        assert_eq!(p.len() % 3, 0);
        assert!(p.len() >= (CAPE_ROWS.len() - 1) * CAPE_COLS * 12, "cape is double-sided");
        for (edge, hem_flag) in [(-1.0, false), (1.0, false), (0.0, true)] {
            let t = haf1_positions(&draped_cape_trim_mesh(h, edge, hem_flag));
            assert!(!t.is_empty(), "gold trim present");
        }
        assert!(!haf1_positions(&cape_clasp_mesh()).is_empty());
    }

    #[test]
    fn hero_armour_fit_1_peoples_cape_tints_stay_distinct_and_canon() {
        let all = [
            Lineage::Human,
            Lineage::Quellorian,
            Lineage::Draek,
            Lineage::Cydruid,
            Lineage::Ambrosian,
        ];
        let cols: Vec<[f32; 3]> = all
            .iter()
            .map(|l| {
                let c = hero_cloth_color(*l).to_srgba();
                [c.red, c.green, c.blue]
            })
            .collect();
        for i in 0..cols.len() {
            assert!(!is_brown_or_beige(hero_cloth_color(all[i])), "no brown or beige cloth");
            for j in i + 1..cols.len() {
                let d: f32 = (0..3).map(|k| (cols[i][k] - cols[j][k]).abs()).sum();
                assert!(d > 0.03, "Peoples {:?} and {:?} keep distinct cape tints", all[i], all[j]);
            }
        }
    }
}
