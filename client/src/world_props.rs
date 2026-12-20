//! WORLD-PROPS-POLISH-1 (upgrading WORLD-PROPS-GROUND-1): AA/AAA stylized Sanctuary world props matching the vivid
//! Powrush.com / powrush-accepted-art palette (obsidian slate, regal gold, logo orange, royal purple, rare ruby,
//! polished forged steel — NEVER brown, beige, or mud).
//! - Sanctuary Forge: sculpted two-tier octagonal obsidian & regal-gold stone plinth, tiered octagonal hearth brazier
//!   with faceted glowing ember stones, twin gold-trimmed obsidian pillars with overhead forge arch & crest keystone,
//!   warm shadowless hearth light, high-sheen forged-steel anvil with gold trim, and resting smithing hammer.
//! - Ore Veins: zero flat saucer discs; grounded by jagged obsidian/slate anchor rubble and a dramatic multi-tier
//!   boulder cluster embedded with faceted gold, royal-purple, logo-orange/amber, silver, and rare-ruby crystal shards.
//! - Sanctuary Glow Shrines: carved octagonal obsidian & gold shrine pedestals with a tilted gold halo ring cradling
//!   each floating faceted MercyHarvestNode crystal gem.
//! - Warden Vance's Sanctuary Post: regal two-tier octagonal obsidian & gold dais with royal-purple inlay plus a
//!   heraldic Sanctuary Marshal Banner Standard beside/behind Warden Vance.
//!
//! Visual only: positions, reach, prompts, yields, labels and state switches stay owned by their gameplay modules.

use bevy::prelude::*;

use crate::prop_shapes::{
    banner_cloth_mesh, crystal_shard_mesh, faceted_gem_mesh, octagonal_plinth_mesh, octagonal_ring_mesh, rock_mesh,
};

/// Spawn helper: a prop part with its mesh, material and local transform (never pulls the camera).
pub fn part<'a>(
    c: &'a mut ChildSpawnerCommands,
    mesh: Handle<Mesh>,
    mat: Handle<StandardMaterial>,
    tf: Transform,
) -> EntityCommands<'a> {
    c.spawn((Mesh3d(mesh), MeshMaterial3d(mat), tf, crate::human_presence::CamSeeThrough))
}

fn solid(c: [f32; 3], metallic: f32, roughness: f32) -> StandardMaterial {
    StandardMaterial { base_color: Color::srgb(c[0], c[1], c[2]), metallic, perceptual_roughness: roughness, ..default() }
}
fn glow(c: [f32; 3], k: f32, metallic: f32, roughness: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(c[0], c[1], c[2]),
        emissive: LinearRgba::rgb(c[0] * k, c[1] * k, c[2] * k),
        metallic,
        perceptual_roughness: roughness,
        ..default()
    }
}

/// Plinth masonry: deep obsidian slate with a royal cool lean.
pub const PAD_SLATE: [f32; 3] = [0.14, 0.15, 0.28];
/// Plinth trim / contact accent: bright cool slate.
pub const PAD_RIM: [f32; 3] = [0.36, 0.38, 0.62];
/// Regal gold architectural trim: plinth borders, hearth crown, pillars, banner finials, shrine halo.
pub const REGAL_GOLD: [f32; 3] = [0.95, 0.76, 0.22];
/// Deep obsidian stone: forge pillars, shrine base, dais core.
pub const OBSIDIAN_STONE: [f32; 3] = [0.11, 0.12, 0.23];
/// Hearth masonry: deep slate.
pub const HEARTH_SLATE: [f32; 3] = [0.22, 0.23, 0.38];
/// Hearth top tier: lighter cool slate so tiers read cleanly apart.
pub const HEARTH_SLATE_TOP: [f32; 3] = [0.31, 0.32, 0.50];
/// Firebox inside: near-black obsidian.
pub const FIREBOX_DARK: [f32; 3] = [0.06, 0.06, 0.13];
/// Ember bed: vivid logo orange.
pub const EMBER_ORANGE: [f32; 3] = [1.0, 0.46, 0.08];
/// Ember flames: radiant gold.
pub const EMBER_GOLD: [f32; 3] = [1.0, 0.84, 0.26];
/// Anvil iron: dark forged indigo-iron.
pub const IRON_DARK: [f32; 3] = [0.15, 0.16, 0.28];
/// Anvil working face: high-sheen polished steel-slate.
pub const IRON_FACE: [f32; 3] = [0.54, 0.57, 0.74];
/// Hammer head: forged steel.
pub const HAMMER_HEAD: [f32; 3] = [0.34, 0.35, 0.54];
/// Hammer haft: deep royal purple (never wood brown).
pub const HAMMER_HAFT: [f32; 3] = [0.46, 0.22, 0.76];
/// Ore rock: dark cool slate.
pub const VEIN_SLATE: [f32; 3] = [0.21, 0.23, 0.38];
/// Ore rock core: deep obsidian indigo.
pub const VEIN_OBSIDIAN: [f32; 3] = [0.12, 0.12, 0.26];
/// Ore seams & crystal shards: metallic gold.
pub const SEAM_GOLD: [f32; 3] = [1.0, 0.80, 0.22];
/// Ore seams & crystal shards: metallic silver.
pub const SEAM_SILVER: [f32; 3] = [0.88, 0.91, 0.98];
/// Ore seams & crystal shards: vivid logo-orange amber.
pub const SEAM_AMBER: [f32; 3] = [1.0, 0.54, 0.12];
/// Crystal accent: royal purple.
pub const CRYSTAL_PURPLE: [f32; 3] = [0.68, 0.30, 0.98];
/// Rare mineral shard & heraldic crest jewel: rare ruby.
pub const CRYSTAL_RUBY: [f32; 3] = [0.94, 0.18, 0.36];
/// Sanctuary Marshal banner cloth & dais royal inlay: royal purple.
pub const BANNER_PURPLE: [f32; 3] = [0.48, 0.20, 0.82];
/// Carved Sanctuary shrine column: cool royal slate.
pub const SHRINE_SLATE: [f32; 3] = [0.20, 0.22, 0.38];

/// Every base colour this card paints, for the palette guard.
pub const PALETTE: [[f32; 3]; 22] = [
    PAD_SLATE, PAD_RIM, REGAL_GOLD, OBSIDIAN_STONE, HEARTH_SLATE, HEARTH_SLATE_TOP, FIREBOX_DARK,
    EMBER_ORANGE, EMBER_GOLD, IRON_DARK, IRON_FACE, HAMMER_HEAD, HAMMER_HAFT, VEIN_SLATE,
    VEIN_OBSIDIAN, SEAM_GOLD, SEAM_SILVER, SEAM_AMBER, CRYSTAL_PURPLE, CRYSTAL_RUBY, BANNER_PURPLE,
    SHRINE_SLATE,
];

/// Marker on the static stone shrine pedestal placed beneath each Sanctuary glow crystal.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct GlowShrinePedestal;

/// Marker on the Sanctuary Marshal Banner Standard beside Warden Vance.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct SanctuaryBannerStandard;

/// The Forge's shared meshes and materials, built once per placement.
pub struct ForgeKit {
    pub plinth_low: Handle<Mesh>,
    pub plinth_high: Handle<Mesh>,
    pub plinth_gold_rim: Handle<Mesh>,
    pub tier_low: Handle<Mesh>,
    pub tier_high: Handle<Mesh>,
    pub hearth_crown: Handle<Mesh>,
    pub firebox: Handle<Mesh>,
    pub ember_stone: Handle<Mesh>,
    pub flame: Handle<Mesh>,
    pub pillar: Handle<Mesh>,
    pub pillar_cap: Handle<Mesh>,
    pub arch_beam: Handle<Mesh>,
    pub crest_gem: Handle<Mesh>,
    pub foot: Handle<Mesh>,
    pub waist: Handle<Mesh>,
    pub body: Handle<Mesh>,
    pub face: Handle<Mesh>,
    pub anvil_trim: Handle<Mesh>,
    pub horn: Handle<Mesh>,
    pub hammer_head: Handle<Mesh>,
    pub hammer_haft: Handle<Mesh>,
    pub pad_mat: Handle<StandardMaterial>,
    pub obsidian_mat: Handle<StandardMaterial>,
    pub gold_trim: Handle<StandardMaterial>,
    pub slate: Handle<StandardMaterial>,
    pub slate_top: Handle<StandardMaterial>,
    pub dark: Handle<StandardMaterial>,
    pub orange: Handle<StandardMaterial>,
    pub gold_glow: Handle<StandardMaterial>,
    pub purple_crest: Handle<StandardMaterial>,
    pub iron: Handle<StandardMaterial>,
    pub face_mat: Handle<StandardMaterial>,
    pub hammer_mat: Handle<StandardMaterial>,
    pub haft_mat: Handle<StandardMaterial>,
}

impl ForgeKit {
    pub fn build(meshes: &mut Assets<Mesh>, mats: &mut Assets<StandardMaterial>) -> Self {
        Self {
            plinth_low: meshes.add(octagonal_plinth_mesh(2.05, 0.08, 0.03)),
            plinth_high: meshes.add(octagonal_plinth_mesh(1.78, 0.06, 0.02)),
            plinth_gold_rim: meshes.add(octagonal_ring_mesh(1.74, 1.84, 0.045)),
            tier_low: meshes.add(octagonal_plinth_mesh(0.84, 0.22, 0.04)),
            tier_high: meshes.add(octagonal_plinth_mesh(0.68, 0.30, 0.04)),
            hearth_crown: meshes.add(octagonal_ring_mesh(0.46, 0.72, 0.10)),
            firebox: meshes.add(octagonal_plinth_mesh(0.47, 0.05, 0.01)),
            ember_stone: meshes.add(rock_mesh(0.13)),
            flame: meshes.add(crystal_shard_mesh(0.11, 0.44)),
            pillar: meshes.add(Cuboid::new(0.22, 1.55, 0.22)),
            pillar_cap: meshes.add(octagonal_plinth_mesh(0.20, 0.12, 0.03)),
            arch_beam: meshes.add(Cuboid::new(1.78, 0.22, 0.26)),
            crest_gem: meshes.add(faceted_gem_mesh(0.16, 0.30)),
            foot: meshes.add(Cuboid::new(0.64, 0.12, 0.48)),
            waist: meshes.add(Cuboid::new(0.32, 0.22, 0.26)),
            body: meshes.add(Cuboid::new(0.76, 0.20, 0.38)),
            face: meshes.add(Cuboid::new(0.88, 0.07, 0.42)),
            anvil_trim: meshes.add(Cuboid::new(0.78, 0.045, 0.41)),
            horn: meshes.add(Cone { radius: 0.15, height: 0.54 }),
            hammer_head: meshes.add(Cuboid::new(0.24, 0.10, 0.10)),
            hammer_haft: meshes.add(Cuboid::new(0.05, 0.05, 0.42)),
            pad_mat: mats.add(solid(PAD_SLATE, 0.12, 0.76)),
            obsidian_mat: mats.add(solid(OBSIDIAN_STONE, 0.18, 0.58)),
            gold_trim: mats.add(glow(REGAL_GOLD, 0.25, 0.88, 0.22)),
            slate: mats.add(solid(HEARTH_SLATE, 0.08, 0.82)),
            slate_top: mats.add(solid(HEARTH_SLATE_TOP, 0.10, 0.72)),
            dark: mats.add(solid(FIREBOX_DARK, 0.12, 0.92)),
            orange: mats.add(glow(EMBER_ORANGE, 2.8, 0.12, 0.35)),
            gold_glow: mats.add(glow(EMBER_GOLD, 3.4, 0.12, 0.28)),
            purple_crest: mats.add(glow(CRYSTAL_PURPLE, 1.3, 0.45, 0.22)),
            iron: mats.add(solid(IRON_DARK, 0.92, 0.34)),
            face_mat: mats.add(solid(IRON_FACE, 0.96, 0.14)),
            hammer_mat: mats.add(solid(HAMMER_HEAD, 0.92, 0.26)),
            haft_mat: mats.add(solid(HAMMER_HAFT, 0.15, 0.55)),
        }
    }
}

/// Hearth centre (local x) and anvil centre (local x) inside the Forge root.
pub const HEARTH_X: f32 = -0.62;
pub const ANVIL_X: f32 = 0.66;
/// Top of the sculpted two-tier octagonal plinth.
const PAD_TOP: f32 = 0.14;

/// Builds the stylized Sanctuary Forge under its root: two-tier octagonal obsidian & regal-gold plinth,
/// tiered octagonal hearth brazier with recessed firebox and faceted glowing ember stones (keeping ForgeHearth),
/// twin gold-trimmed obsidian pillars with overhead arch & royal-purple keystone, warm shadowless hearth light,
/// and a high-sheen forged-steel anvil with gold trim and resting hammer.
pub fn spawn_forge(c: &mut ChildSpawnerCommands, k: &ForgeKit) {
    let hx = HEARTH_X;
    let ax = ANVIL_X;
    // Two-tier octagonal obsidian & regal-gold plinth (zero flat brown discs).
    part(c, k.plinth_low.clone(), k.obsidian_mat.clone(), Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::new(1.0, 1.0, 0.80)));
    part(c, k.plinth_high.clone(), k.pad_mat.clone(), Transform::from_xyz(0.0, 0.08, 0.0).with_scale(Vec3::new(1.0, 1.0, 0.80)));
    part(c, k.plinth_gold_rim.clone(), k.gold_trim.clone(), Transform::from_xyz(0.0, 0.095, 0.0).with_scale(Vec3::new(1.0, 1.0, 0.80)));

    // Tiered octagonal hearth brazier with burnished regal-gold crown rim & obsidian firebox.
    part(c, k.tier_low.clone(), k.slate.clone(), Transform::from_xyz(hx, PAD_TOP, 0.0));
    part(c, k.tier_high.clone(), k.slate_top.clone(), Transform::from_xyz(hx, PAD_TOP + 0.22, 0.0));
    let top = PAD_TOP + 0.52;
    part(c, k.hearth_crown.clone(), k.gold_trim.clone(), Transform::from_xyz(hx, top - 0.03, 0.0));
    part(c, k.firebox.clone(), k.dark.clone(), Transform::from_xyz(hx, top - 0.06, 0.0));

    // Twin gold-trimmed obsidian pillars + overhead smithy arch & royal-purple crest keystone framing the back.
    let arch_z = -0.78;
    for sx in [-0.74_f32, 0.74] {
        part(c, k.pillar_cap.clone(), k.gold_trim.clone(), Transform::from_xyz(sx, PAD_TOP, arch_z));
        part(c, k.pillar.clone(), k.obsidian_mat.clone(), Transform::from_xyz(sx, PAD_TOP + 0.12 + 0.775, arch_z));
        part(c, k.pillar_cap.clone(), k.gold_trim.clone(), Transform::from_xyz(sx, PAD_TOP + 1.66, arch_z));
    }
    part(c, k.arch_beam.clone(), k.slate.clone(), Transform::from_xyz(0.0, PAD_TOP + 1.86, arch_z));
    part(c, k.crest_gem.clone(), k.purple_crest.clone(), Transform::from_xyz(0.0, PAD_TOP + 1.88, arch_z + 0.16));

    // Glowing logo-orange & radiant-gold faceted ember stones and flames (keeps ForgeHearth pulse marker).
    c.spawn((crate::forge::ForgeHearth, Transform::from_xyz(hx, top - 0.02, 0.0), Visibility::Inherited, crate::human_presence::CamSeeThrough))
        .with_children(|h| {
            let coals = [
                (0.0, 0.0, 1.25, false), (0.22, 0.08, 1.0, true), (-0.21, 0.10, 0.95, false), (0.08, -0.22, 1.0, false),
                (-0.12, -0.20, 0.9, true), (0.24, -0.12, 0.85, true), (-0.25, -0.06, 0.85, true),
            ];
            for (x, z, s, gold) in coals {
                let m = if gold { k.gold_glow.clone() } else { k.orange.clone() };
                part(h, k.ember_stone.clone(), m, Transform::from_xyz(x, 0.06, z).with_scale(Vec3::new(s, s * 0.68, s)));
            }
            part(h, k.flame.clone(), k.gold_glow.clone(), Transform::from_xyz(0.0, 0.08, 0.0));
            part(h, k.flame.clone(), k.orange.clone(), Transform::from_xyz(0.14, 0.06, 0.06).with_rotation(Quat::from_rotation_z(-0.24)).with_scale(Vec3::splat(0.76)));
            part(h, k.flame.clone(), k.orange.clone(), Transform::from_xyz(-0.13, 0.06, -0.07).with_rotation(Quat::from_rotation_z(0.26)).with_scale(Vec3::splat(0.72)));
        });

    // Warm, low-cost hearth accent light (no shadows), localized to the Forge.
    c.spawn((
        PointLight { color: Color::srgb(1.0, 0.58, 0.20), intensity: 15_000.0, range: 4.5, shadow_maps_enabled: false, ..default() },
        Transform::from_xyz(hx, top + 0.58, 0.0),
    ));

    // Detailed forged-steel anvil: dark indigo-iron foot, waist, body, regal gold trim band, high-sheen steel face, horn.
    part(c, k.foot.clone(), k.iron.clone(), Transform::from_xyz(ax, PAD_TOP + 0.06, 0.0));
    part(c, k.waist.clone(), k.iron.clone(), Transform::from_xyz(ax - 0.04, PAD_TOP + 0.12 + 0.11, 0.0));
    part(c, k.body.clone(), k.iron.clone(), Transform::from_xyz(ax - 0.02, PAD_TOP + 0.34 + 0.10, 0.0));
    part(c, k.anvil_trim.clone(), k.gold_trim.clone(), Transform::from_xyz(ax - 0.02, PAD_TOP + 0.52, 0.0));
    part(c, k.face.clone(), k.face_mat.clone(), Transform::from_xyz(ax - 0.04, PAD_TOP + 0.54 + 0.035, 0.0));
    let face_y = PAD_TOP + 0.54;
    part(
        c,
        k.horn.clone(),
        k.iron.clone(),
        Transform::from_xyz(ax - 0.04 + 0.44 + 0.27, face_y - 0.06, 0.0).with_rotation(Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2)),
    );
    // Resting smithing hammer across the anvil face.
    let fy = PAD_TOP + 0.61;
    part(c, k.hammer_head.clone(), k.hammer_mat.clone(), Transform::from_xyz(ax - 0.10, fy + 0.05, 0.02).with_rotation(Quat::from_rotation_y(0.5)));
    part(c, k.hammer_haft.clone(), k.haft_mat.clone(), Transform::from_xyz(ax - 0.10 + 0.05, fy + 0.03, 0.02 + 0.24).with_rotation(Quat::from_rotation_y(0.5)));
}

/// The Ore Vein's shared meshes and materials, built once per placement.
pub struct VeinKit {
    pub big: Handle<Mesh>,
    pub mid: Handle<Mesh>,
    pub small: Handle<Mesh>,
    pub rubble: Handle<Mesh>,
    pub seam: Handle<Mesh>,
    pub shard: Handle<Mesh>,
    pub slate: Handle<StandardMaterial>,
    pub obsidian: Handle<StandardMaterial>,
    pub gold: Handle<StandardMaterial>,
    pub silver: Handle<StandardMaterial>,
    pub amber: Handle<StandardMaterial>,
    pub purple: Handle<StandardMaterial>,
    pub ruby: Handle<StandardMaterial>,
}

impl VeinKit {
    pub fn build(meshes: &mut Assets<Mesh>, mats: &mut Assets<StandardMaterial>) -> Self {
        let mineral = |c: [f32; 3], em: f32| StandardMaterial {
            base_color: Color::srgb(c[0], c[1], c[2]),
            emissive: LinearRgba::rgb(c[0] * em, c[1] * em, c[2] * em),
            metallic: 0.90,
            perceptual_roughness: 0.18,
            ..default()
        };
        Self {
            big: meshes.add(rock_mesh(0.64)),
            mid: meshes.add(rock_mesh(0.44)),
            small: meshes.add(rock_mesh(0.30)),
            rubble: meshes.add(rock_mesh(0.24)),
            seam: meshes.add(Cuboid::new(0.11, 0.07, 0.62)),
            shard: meshes.add(crystal_shard_mesh(0.15, 0.68)),
            slate: mats.add(solid(VEIN_SLATE, 0.08, 0.88)),
            obsidian: mats.add(solid(VEIN_OBSIDIAN, 0.22, 0.48)),
            gold: mats.add(mineral(SEAM_GOLD, 1.15)),
            silver: mats.add(mineral(SEAM_SILVER, 0.95)),
            amber: mats.add(mineral(SEAM_AMBER, 1.20)),
            purple: mats.add(mineral(CRYSTAL_PURPLE, 1.35)),
            ruby: mats.add(mineral(CRYSTAL_RUBY, 1.25)),
        }
    }
}

/// Builds one stylized Ore Vein under its root with ZERO flat saucer disc: jagged obsidian/slate anchor rubble
/// and a multi-tier boulder cluster embedded with metallic ore seams and faceted crystal shards under VeinCrystals
/// so depleted/regrown veins still shrink and regrow smoothly via TIRED_SCALE.
pub fn spawn_vein(c: &mut ChildSpawnerCommands, k: &VeinKit) {
    // Low jagged obsidian/slate anchor rubble grounding the crag directly onto the cobblestone.
    let anchors = [
        (-0.82, 0.09, 0.36, 0.4_f32, true),
        (0.84, 0.08, 0.28, 1.7, false),
        (0.18, 0.09, 0.78, 2.5, true),
        (-0.48, 0.08, -0.74, 1.1, false),
    ];
    for (x, y, z, yaw, obs) in anchors {
        let m = if obs { k.obsidian.clone() } else { k.slate.clone() };
        part(c, k.rubble.clone(), m, Transform::from_xyz(x, y, z).with_rotation(Quat::from_rotation_y(yaw)).with_scale(Vec3::new(1.25, 0.58, 1.05)));
    }
    // Jagged dark slate & obsidian boulder cluster.
    part(c, k.big.clone(), k.slate.clone(), Transform::from_xyz(0.0, 0.44, 0.0).with_rotation(Quat::from_rotation_y(0.4)).with_scale(Vec3::new(1.12, 1.02, 1.0)));
    part(c, k.mid.clone(), k.obsidian.clone(), Transform::from_xyz(-0.54, 0.28, 0.16).with_rotation(Quat::from_rotation_y(1.1)).with_scale(Vec3::new(1.05, 0.88, 1.0)));
    part(c, k.mid.clone(), k.slate.clone(), Transform::from_xyz(0.56, 0.26, -0.10).with_rotation(Quat::from_rotation_y(2.2)).with_scale(Vec3::new(1.02, 0.82, 0.96)));
    part(c, k.small.clone(), k.obsidian.clone(), Transform::from_xyz(0.24, 0.18, 0.54).with_rotation(Quat::from_rotation_y(0.8)));
    part(c, k.small.clone(), k.slate.clone(), Transform::from_xyz(-0.32, 0.17, -0.52).with_rotation(Quat::from_rotation_y(1.9)));

    // Metallic ore seams & faceted vivid crystal shards under VeinCrystals.
    c.spawn((crate::ore_vein::VeinCrystals, Transform::from_xyz(0.0, 0.52, 0.0), Visibility::Inherited, crate::human_presence::CamSeeThrough))
        .with_children(|o| {
            let seams = [
                (-0.18, 0.22, 0.42, 0.3, 0u8), (0.16, 0.28, 0.40, -0.4, 1), (0.02, 0.04, 0.54, 0.1, 2),
                (-0.52, 0.04, 0.48, 0.6, 1), (0.54, 0.02, 0.28, -0.5, 0), (0.30, 0.20, 0.32, 1.2, 2),
            ];
            for (x, y, z, roll, kind) in seams {
                let m = match kind { 0 => k.gold.clone(), 1 => k.silver.clone(), _ => k.amber.clone() };
                let lean = Quat::from_rotation_x(-0.75) * Quat::from_rotation_z(roll);
                part(o, k.seam.clone(), m, Transform::from_xyz(x, y, z).with_rotation(lean));
            }
            let shards = [
                (0.0, 0.36, 0.04, 0.12_f32, -0.10_f32, 1.05_f32, 0u8),
                (-0.24, 0.32, 0.14, 0.38, 0.22, 0.88, 1),
                (0.26, 0.28, -0.08, -0.42, -0.18, 0.82, 2),
                (-0.54, 0.16, 0.20, 0.34, 0.28, 0.72, 0),
                (0.56, 0.14, -0.02, -0.36, -0.22, 0.68, 1),
                (0.14, 0.24, 0.36, -0.20, 0.36, 0.70, 3),
                (-0.14, 0.22, -0.32, 0.25, -0.35, 0.66, 4),
                (0.36, 0.12, 0.30, -0.44, 0.26, 0.58, 0),
            ];
            for (x, y, z, roll, pitch, s, kind) in shards {
                let m = match kind {
                    0 => k.gold.clone(),
                    1 => k.purple.clone(),
                    2 => k.silver.clone(),
                    3 => k.amber.clone(),
                    _ => k.ruby.clone(),
                };
                let rot = Quat::from_rotation_x(pitch) * Quat::from_rotation_z(roll);
                part(o, k.shard.clone(), m, Transform::from_xyz(x, y, z).with_rotation(rot).with_scale(Vec3::splat(s)));
            }
        });
}

/// Shared meshes & materials for the carved Sanctuary Glow shrine pedestals beneath each MercyHarvestNode.
pub struct GlowShrineKit {
    pub base_low: Handle<Mesh>,
    pub base_gold: Handle<Mesh>,
    pub column: Handle<Mesh>,
    pub inlay_ring: Handle<Mesh>,
    pub cap_ring: Handle<Mesh>,
    pub halo_ring: Handle<Mesh>,
    pub obsidian: Handle<StandardMaterial>,
    pub slate: Handle<StandardMaterial>,
    pub gold: Handle<StandardMaterial>,
    pub purple: Handle<StandardMaterial>,
}

impl GlowShrineKit {
    pub fn build(meshes: &mut Assets<Mesh>, mats: &mut Assets<StandardMaterial>) -> Self {
        Self {
            base_low: meshes.add(octagonal_plinth_mesh(0.62, 0.10, 0.03)),
            base_gold: meshes.add(octagonal_ring_mesh(0.50, 0.58, 0.035)),
            column: meshes.add(octagonal_plinth_mesh(0.30, 0.38, 0.03)),
            inlay_ring: meshes.add(octagonal_ring_mesh(0.28, 0.34, 0.055)),
            cap_ring: meshes.add(octagonal_ring_mesh(0.22, 0.36, 0.05)),
            halo_ring: meshes.add(octagonal_ring_mesh(0.46, 0.54, 0.045)),
            obsidian: mats.add(solid(OBSIDIAN_STONE, 0.18, 0.56)),
            slate: mats.add(solid(SHRINE_SLATE, 0.12, 0.72)),
            gold: mats.add(glow(REGAL_GOLD, 0.35, 0.90, 0.20)),
            purple: mats.add(glow(CRYSTAL_PURPLE, 0.95, 0.35, 0.28)),
        }
    }
}

/// Builds a carved octagonal stone shrine pedestal + tilted regal-gold accent halo beneath a Sanctuary glow crystal.
pub fn spawn_glow_shrine(c: &mut ChildSpawnerCommands, k: &GlowShrineKit) {
    part(c, k.base_low.clone(), k.obsidian.clone(), Transform::from_xyz(0.0, 0.0, 0.0));
    part(c, k.base_gold.clone(), k.gold.clone(), Transform::from_xyz(0.0, 0.085, 0.0));
    part(c, k.column.clone(), k.slate.clone(), Transform::from_xyz(0.0, 0.10, 0.0));
    part(c, k.inlay_ring.clone(), k.purple.clone(), Transform::from_xyz(0.0, 0.26, 0.0));
    part(c, k.cap_ring.clone(), k.gold.clone(), Transform::from_xyz(0.0, 0.45, 0.0));
    part(
        c,
        k.halo_ring.clone(),
        k.gold.clone(),
        Transform::from_xyz(0.0, 0.90, 0.0).with_rotation(Quat::from_rotation_x(0.28) * Quat::from_rotation_z(-0.18)),
    );
}

/// Shared meshes & materials for Warden Vance's Sanctuary dais & heraldic Marshal Banner Standard.
pub struct VanceDaisKit {
    pub dais_outer: Handle<Mesh>,
    pub dais_gold_rim: Handle<Mesh>,
    pub dais_inlay: Handle<Mesh>,
    pub banner_socket: Handle<Mesh>,
    pub banner_socket_rim: Handle<Mesh>,
    pub pole: Handle<Mesh>,
    pub crossbar: Handle<Mesh>,
    pub finial: Handle<Mesh>,
    pub ruby_gem: Handle<Mesh>,
    pub cloth: Handle<Mesh>,
    pub emblem: Handle<Mesh>,
    pub obsidian: Handle<StandardMaterial>,
    pub gold: Handle<StandardMaterial>,
    pub purple: Handle<StandardMaterial>,
    pub steel: Handle<StandardMaterial>,
    pub ruby: Handle<StandardMaterial>,
}

impl VanceDaisKit {
    pub fn build(meshes: &mut Assets<Mesh>, mats: &mut Assets<StandardMaterial>) -> Self {
        Self {
            dais_outer: meshes.add(octagonal_plinth_mesh(1.18, 0.045, 0.015)),
            dais_gold_rim: meshes.add(octagonal_ring_mesh(1.06, 1.16, 0.03)),
            dais_inlay: meshes.add(octagonal_ring_mesh(0.80, 0.94, 0.025)),
            banner_socket: meshes.add(octagonal_plinth_mesh(0.24, 0.14, 0.03)),
            banner_socket_rim: meshes.add(octagonal_ring_mesh(0.18, 0.24, 0.04)),
            pole: meshes.add(octagonal_plinth_mesh(0.04, 2.55, 0.01)),
            crossbar: meshes.add(Cuboid::new(0.82, 0.06, 0.06)),
            finial: meshes.add(faceted_gem_mesh(0.09, 0.18)),
            ruby_gem: meshes.add(faceted_gem_mesh(0.11, 0.24)),
            cloth: meshes.add(banner_cloth_mesh(0.64, 1.24, 0.26)),
            emblem: meshes.add(Cuboid::new(0.24, 0.50, 0.04)),
            obsidian: mats.add(solid(OBSIDIAN_STONE, 0.18, 0.55)),
            gold: mats.add(glow(REGAL_GOLD, 0.28, 0.90, 0.20)),
            purple: mats.add(solid(BANNER_PURPLE, 0.14, 0.58)),
            steel: mats.add(solid(IRON_FACE, 0.92, 0.22)),
            ruby: mats.add(glow(CRYSTAL_RUBY, 1.35, 0.40, 0.18)),
        }
    }
}

/// Builds Warden Vance's octagonal obsidian-and-gold Sanctuary dais plus a royal-purple Sanctuary Marshal
/// Banner Standard standing cleanly behind-left of the Marshal so it frames the starting hub.
pub fn spawn_vance_dais(c: &mut ChildSpawnerCommands, k: &VanceDaisKit) {
    // Broad octagonal Sanctuary dais framing Warden Vance's central plinth.
    part(c, k.dais_outer.clone(), k.obsidian.clone(), Transform::from_xyz(0.0, 0.0, 0.0));
    part(c, k.dais_gold_rim.clone(), k.gold.clone(), Transform::from_xyz(0.0, 0.032, 0.0));
    part(c, k.dais_inlay.clone(), k.purple.clone(), Transform::from_xyz(0.0, 0.038, 0.0));

    // Heraldic Sanctuary Marshal Banner Standard at back-left of the dais.
    c.spawn((
        SanctuaryBannerStandard,
        Transform::from_xyz(-0.82, 0.045, -0.56).with_rotation(Quat::from_rotation_y(0.32)),
        Visibility::Inherited,
        crate::human_presence::CamSeeThrough,
    ))
    .with_children(|b| {
        part(b, k.banner_socket.clone(), k.obsidian.clone(), Transform::from_xyz(0.0, 0.0, 0.0));
        part(b, k.banner_socket_rim.clone(), k.gold.clone(), Transform::from_xyz(0.0, 0.12, 0.0));
        part(b, k.pole.clone(), k.steel.clone(), Transform::from_xyz(0.0, 0.10, 0.0));
        part(b, k.ruby_gem.clone(), k.ruby.clone(), Transform::from_xyz(0.0, 2.74, 0.0));
        part(b, k.crossbar.clone(), k.gold.clone(), Transform::from_xyz(0.0, 2.42, 0.05));
        for sx in [-0.44_f32, 0.44] {
            part(b, k.finial.clone(), k.gold.clone(), Transform::from_xyz(sx, 2.42, 0.05));
        }
        part(b, k.cloth.clone(), k.purple.clone(), Transform::from_xyz(0.0, 2.38, 0.08));
        part(b, k.emblem.clone(), k.gold.clone(), Transform::from_xyz(0.0, 1.92, 0.11));
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::hex_travel::PlaceId;

    use crate::find_label::WorldMark;
    use crate::forge::{ForgeAnvil, ForgeHearth, ForgePlugin, FORGE_NAME, SANCTUARY_FORGE_SPOT};
    use crate::hex_travel::HexTravelState;
    use crate::human_presence::SoftPresence;
    use crate::input::PlayerInput;
    use crate::mercy_harvest_nodes::{MercyHarvestNode, MercyHarvestNodesPlugin};
    use crate::ore_vein::{OreVein, OreVeinPlugin, VeinCrystals, SANCTUARY_VEINS, TIRED_SCALE};
    use crate::starting_quests::{QuestGiver, StartingQuestsPlugin};

    fn tick(app: &mut App, dt: f32) {
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f32(dt)));
        app.update();
    }

    fn props_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<bevy::audio::AudioSource>()
            .insert_resource(crate::combat_core::CombatState::default())
            .insert_resource(crate::droid::DroidState::default())
            .insert_resource(HexTravelState { current: PlaceId::Sanctuary })
            .insert_resource(SoftPresence { position: Vec3::new(0.0, 0.9, 40.0), ..Default::default() })
            .init_resource::<PlayerInput>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<crate::hunt_skin::Materials>()
            .init_resource::<crate::forge::CraftedGear>()
            .init_resource::<crate::harvest_feel::SoftRbePool>()
            .init_resource::<crate::fabricator::FabricatorYard>()
            .init_resource::<crate::first_harvest_epiphany::FirstHarvestEpiphany>()
            .init_resource::<crate::mercy_harvest_nodes::NearbyMercyNode>()
            .init_resource::<crate::skill_xp::SkillXp>()
            .add_plugins((
                crate::hunt_skin::HuntSkinPlugin,
                OreVeinPlugin,
                ForgePlugin,
                MercyHarvestNodesPlugin,
                StartingQuestsPlugin,
            ));
        tick(&mut app, 0.016);
        app
    }

    /// Every descendant mesh under root, with its material base colour.
    fn parts_under(app: &App, root: Entity) -> Vec<(Entity, [f32; 3])> {
        let world = app.world();
        let mats = world.resource::<Assets<StandardMaterial>>();
        let mut out = Vec::new();
        let mut stack = vec![root];
        while let Some(e) = stack.pop() {
            if let Some(kids) = world.get::<Children>(e) { stack.extend(kids.iter()); }
            if world.get::<Mesh3d>(e).is_some() {
                let c = world.get::<MeshMaterial3d<StandardMaterial>>(e).and_then(|m| mats.get(&m.0)).map(|m| m.base_color.to_srgba());
                let c = c.map(|c| [c.red, c.green, c.blue]).unwrap_or([0.0; 3]);
                out.push((e, c));
            }
        }
        out
    }

    fn near(a: [f32; 3], b: [f32; 3]) -> bool { (0..3).all(|i| (a[i] - b[i]).abs() < 1e-3) }

    fn cluster_of(app: &App, v: Entity) -> Entity {
        let w = app.world();
        w.get::<Children>(v).unwrap().iter().find(|&k| w.get::<VeinCrystals>(k).is_some()).expect("ore cluster")
    }

    /// WPP1-F1: the Forge spawns the octagonal obsidian & regal-gold plinth, tiered brazier, twin pillars + arch +
    /// crest keystone, faceted embers under ForgeHearth, high-sheen steel anvil with gold trim, and warm hearth light.
    #[test]
    fn wpg1_f1_forge_spawns_hearth_embers_anvil_and_palette_is_never_brown() {
        let app = props_app();
        let world = app.world();
        let forge = world.iter_entities().find(|e| e.contains::<ForgeAnvil>()).map(|e| e.id()).expect("forge");
        let parts = parts_under(&app, forge);
        assert_eq!(parts.len(), 3 + 4 + 8 + 10 + 8, "3 plinth, 4 hearth, 8 arch/pillars, 10 embers, 8 anvil/hammer");
        for want in [
            PAD_SLATE, OBSIDIAN_STONE, REGAL_GOLD, HEARTH_SLATE, FIREBOX_DARK,
            EMBER_ORANGE, EMBER_GOLD, CRYSTAL_PURPLE, IRON_DARK, IRON_FACE, HAMMER_HAFT,
        ] {
            assert!(parts.iter().any(|(_, c)| near(*c, want)), "forge carries {want:?}");
        }
        let hearth = world.iter_entities().find(|e| e.contains::<ForgeHearth>()).expect("ember cluster keeps ForgeHearth");
        let ember_meshes = hearth.get::<Children>().map(|k| k.iter().filter(|&c| world.get::<Mesh3d>(c).is_some()).count()).unwrap_or(0);
        assert_eq!(ember_meshes, 10, "coals and flames ride the pulsing ember cluster");
        let lights: Vec<&PointLight> = world.iter_entities().filter_map(|e| e.get::<PointLight>()).filter(|l| !l.shadow_maps_enabled).collect();
        assert!(lights.iter().any(|l| (l.range - 4.5).abs() < 1e-3), "localized warm hearth light, no shadows");
        for (_, c) in &parts {
            assert!(!crate::climate_plane::is_brown_beige_family(Color::srgb(c[0], c[1], c[2])), "never brown or beige: {c:?}");
        }
    }

    /// WPP1-V1: each Ore Vein drops the flat circular saucer disc in favour of jagged obsidian/slate anchor rubble
    /// and crags with faceted gold/purple/amber/silver/ruby shards under VeinCrystals; tired/regrown scale still holds.
    #[test]
    fn wpg1_v1_ore_vein_rock_cluster_seams_and_ready_depleted_switch() {
        let mut app = props_app();
        let veins: Vec<Entity> = app.world().iter_entities().filter(|e| e.contains::<OreVein>()).map(|e| e.id()).collect();
        assert_eq!(veins.len(), SANCTUARY_VEINS.len());
        for v in &veins {
            let parts = parts_under(&app, *v);
            assert_eq!(parts.len(), 4 + 5 + 6 + 8, "4 anchor rubble, 5 crag boulders, 6 seams, 8 crystal shards");
            for want in [VEIN_SLATE, VEIN_OBSIDIAN, SEAM_GOLD, SEAM_SILVER, SEAM_AMBER, CRYSTAL_PURPLE, CRYSTAL_RUBY] {
                assert!(parts.iter().any(|(_, c)| near(*c, want)), "vein carries {want:?}");
            }
            for (_, c) in &parts {
                assert!(!crate::climate_plane::is_brown_beige_family(Color::srgb(c[0], c[1], c[2])), "never brown or beige: {c:?}");
            }
            let cluster = cluster_of(&app, *v);
            let ore_parts = app.world().get::<Children>(cluster).map(|k| k.len()).unwrap_or(0);
            assert_eq!(ore_parts, 14, "6 seams and 8 crystal shards shrink together when tired");
        }
        let v = veins[0];
        app.world_mut().get_mut::<OreVein>(v).unwrap().tired = crate::ore_vein::REGROW_SECS;
        tick(&mut app, 0.016);
        let k = cluster_of(&app, v);
        assert!((app.world().get::<Transform>(k).unwrap().scale.x - TIRED_SCALE).abs() < 1e-4, "depleted vein ore recedes");
        for _ in 0..400 { tick(&mut app, 0.1); }
        let k = cluster_of(&app, v);
        assert!((app.world().get::<Transform>(k).unwrap().scale.x - 1.0).abs() < 1e-4, "regrown vein ore gleams full size");
    }

    /// WPP1-S1: each Sanctuary Glow sits over a static carved octagonal stone shrine pedestal with gold halo ring,
    /// and the floating MercyHarvestNode uses a non-indexed faceted crystal gem mesh (never a bare sphere).
    #[test]
    fn wpp1_s1_sanctuary_glows_have_carved_shrine_pedestals_and_faceted_crystals() {
        let app = props_app();
        let world = app.world();
        let meshes = world.resource::<Assets<Mesh>>();
        let nodes: Vec<(Entity, Vec3)> = world
            .iter_entities()
            .filter(|e| e.contains::<MercyHarvestNode>())
            .map(|e| (e.id(), e.get::<Transform>().unwrap().translation))
            .collect();
        let shrines: Vec<(Entity, Vec3)> = world
            .iter_entities()
            .filter(|e| e.contains::<GlowShrinePedestal>())
            .map(|e| (e.id(), e.get::<Transform>().unwrap().translation))
            .collect();
        assert_eq!(nodes.len(), 3, "three Sanctuary glows");
        assert_eq!(shrines.len(), 3, "one static shrine pedestal per glow");
        for (ne, npos) in &nodes {
            let m = meshes.get(&world.get::<Mesh3d>(*ne).unwrap().0).expect("crystal gem mesh");
            assert!(m.indices().is_none(), "glow crystal is a non-indexed faceted gem soup");
            assert!(shrines.iter().any(|(_, sp)| (sp.x - npos.x).abs() < 1e-3 && (sp.z - npos.z).abs() < 1e-3 && sp.y.abs() < 1e-3));
        }
        for (se, _) in &shrines {
            let parts = parts_under(&app, *se);
            assert_eq!(parts.len(), 6, "base, gold rim, column, purple inlay, cap ring, tilted gold halo");
            for want in [OBSIDIAN_STONE, SHRINE_SLATE, REGAL_GOLD, CRYSTAL_PURPLE] {
                assert!(parts.iter().any(|(_, c)| near(*c, want)), "shrine carries {want:?}");
            }
            for (_, c) in &parts {
                assert!(!crate::climate_plane::is_brown_beige_family(Color::srgb(c[0], c[1], c[2])), "never brown: {c:?}");
            }
        }
    }

    /// WPP1-D1: Warden Vance stands on a regal octagonal obsidian-and-gold dais flanked by the Sanctuary Marshal Banner.
    #[test]
    fn wpp1_d1_warden_vance_has_regal_dais_and_sanctuary_banner_standard() {
        let app = props_app();
        let world = app.world();
        let vance = world.iter_entities().find(|e| e.contains::<QuestGiver>()).map(|e| e.id()).expect("Warden Vance");
        let banner = world.iter_entities().find(|e| e.contains::<SanctuaryBannerStandard>()).map(|e| e.id()).expect("Sanctuary banner");
        let banner_parts = parts_under(&app, banner);
        assert_eq!(banner_parts.len(), 9, "socket, socket rim, pole, ruby finial, crossbar, 2 finials, cloth, gold emblem");
        let all_parts = parts_under(&app, vance);
        for want in [OBSIDIAN_STONE, REGAL_GOLD, BANNER_PURPLE, CRYSTAL_RUBY] {
            assert!(all_parts.iter().any(|(_, c)| near(*c, want)), "Vance landmark carries {want:?}");
        }
        for (_, c) in &all_parts {
            assert!(!crate::climate_plane::is_brown_beige_family(Color::srgb(c[0], c[1], c[2])), "never brown: {c:?}");
        }
    }

    /// WPG1-G1: grounding is visual only: the Forge and veins keep their exact spots, labels and ground height,
    /// the sculpted Forge plinth stays low so reach/walking never change, and PALETTE never enters brown/beige.
    #[test]
    fn wpg1_g1_props_keep_spots_labels_and_flat_ground_pads() {
        let mut app = props_app();
        let world = app.world_mut();
        let (_, t, m) = world.query::<(&ForgeAnvil, &Transform, &WorldMark)>().iter(world).next().expect("forge");
        assert_eq!([t.translation.x, t.translation.z], SANCTUARY_FORGE_SPOT);
        assert_eq!((m.name, t.translation.y), (FORGE_NAME, 0.0));
        let mut spots: Vec<[f32; 2]> = world.query::<(&OreVein, &Transform, &WorldMark)>().iter(world)
            .map(|(_, t, m)| { assert_eq!(m.name, crate::ore_vein::ORE_VEIN); [t.translation.x, t.translation.z] }).collect();
        spots.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let mut want = SANCTUARY_VEINS.to_vec();
        want.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert_eq!(spots, want);
        let plinth = octagonal_plinth_mesh(2.05, 0.08, 0.03);
        let ys: Vec<f32> = match plinth.attribute(Mesh::ATTRIBUTE_POSITION) { Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) => p.iter().map(|v| v[1]).collect(), _ => panic!("positions") };
        let (lo, hi) = ys.iter().fold((f32::MAX, f32::MIN), |(a, b), y| (a.min(*y), b.max(*y)));
        assert!(hi - lo <= 0.081, "octagonal plinth tier is low: {lo}..{hi}");
        for c in PALETTE {
            assert!(!crate::climate_plane::is_brown_beige_family(Color::srgb(c[0], c[1], c[2])), "palette never brown: {c:?}");
        }
    }
}
