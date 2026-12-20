//! WORLD-PROPS-GROUND-1: stylized Sanctuary world props for the AA/AAA visual wave (REVIEW-9 #3). The placeholder Forge boxes
//! become a tiered dark-slate smithy hearth with a glowing orange-gold ember bed and a forged-iron anvil (foot, waist, face, horn)
//! with a resting hammer; the placeholder Ore Vein block becomes a faceted dark-slate boulder cluster laced with metallic gold,
//! silver and amber ore seams and crystal clusters. Low stone-slate trim pads ground both props into the courtyard. Visual only:
//! positions, reach, prompts, yields, labels and the ready/tired state switch are owned by forge.rs and ore_vein.rs and unchanged.
//! Regal vivid palette only (deep slate / obsidian, iron indigo, gold, logo orange, silver, amber, royal-purple crystal), never brown.

use bevy::prelude::*;

use crate::prop_shapes::rock_mesh;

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

/// Courtyard trim pad: cool stone slate with a royal lean.
pub const PAD_SLATE: [f32; 3] = [0.17, 0.18, 0.34];
/// Pad rim / contact ring: brighter cool slate edge.
pub const PAD_RIM: [f32; 3] = [0.36, 0.38, 0.62];
/// Hearth masonry: deep slate.
pub const HEARTH_SLATE: [f32; 3] = [0.24, 0.24, 0.40];
/// Hearth top tier: lighter slate so the tiers read apart.
pub const HEARTH_SLATE_TOP: [f32; 3] = [0.33, 0.33, 0.52];
/// Firebox inside: near-black obsidian.
pub const FIREBOX_DARK: [f32; 3] = [0.07, 0.06, 0.14];
/// Ember bed: logo orange.
pub const EMBER_ORANGE: [f32; 3] = [1.0, 0.46, 0.08];
/// Ember flames: radiant gold.
pub const EMBER_GOLD: [f32; 3] = [1.0, 0.84, 0.26];
/// Anvil iron: dark forged indigo-iron.
pub const IRON_DARK: [f32; 3] = [0.15, 0.15, 0.27];
/// Anvil working face: polished cool steel-slate.
pub const IRON_FACE: [f32; 3] = [0.46, 0.48, 0.66];
/// Hammer head: forged iron.
pub const HAMMER_HEAD: [f32; 3] = [0.30, 0.30, 0.48];
/// Hammer haft: deep royal purple (not wood brown).
pub const HAMMER_HAFT: [f32; 3] = [0.42, 0.22, 0.70];
/// Ore rock: dark slate.
pub const VEIN_SLATE: [f32; 3] = [0.25, 0.26, 0.42];
/// Ore rock core: obsidian indigo.
pub const VEIN_OBSIDIAN: [f32; 3] = [0.15, 0.14, 0.30];
/// Ore seams: metallic gold.
pub const SEAM_GOLD: [f32; 3] = [1.0, 0.80, 0.22];
/// Ore seams: metallic silver.
pub const SEAM_SILVER: [f32; 3] = [0.86, 0.89, 0.97];
/// Ore seams: bright amber.
pub const SEAM_AMBER: [f32; 3] = [1.0, 0.58, 0.16];
/// Crystal accent: royal purple.
pub const CRYSTAL_PURPLE: [f32; 3] = [0.66, 0.32, 0.98];

/// Every base colour this card paints, for the palette guard.
pub const PALETTE: [[f32; 3]; 15] = [
    PAD_SLATE, PAD_RIM, HEARTH_SLATE, HEARTH_SLATE_TOP, FIREBOX_DARK, EMBER_ORANGE, EMBER_GOLD, IRON_DARK, IRON_FACE,
    HAMMER_HEAD, HAMMER_HAFT, VEIN_SLATE, VEIN_OBSIDIAN, SEAM_SILVER, CRYSTAL_PURPLE,
];

/// The Forge's shared meshes and materials, built once per placement.
pub struct ForgeKit {
    pub pad: Handle<Mesh>,
    pub pad_rim: Handle<Mesh>,
    pub tier_low: Handle<Mesh>,
    pub tier_high: Handle<Mesh>,
    pub rim: Handle<Mesh>,
    pub firebox: Handle<Mesh>,
    pub ember_bed: Handle<Mesh>,
    pub flame: Handle<Mesh>,
    pub foot: Handle<Mesh>,
    pub waist: Handle<Mesh>,
    pub body: Handle<Mesh>,
    pub face: Handle<Mesh>,
    pub horn: Handle<Mesh>,
    pub hammer_head: Handle<Mesh>,
    pub hammer_haft: Handle<Mesh>,
    pub pad_mat: Handle<StandardMaterial>,
    pub rim_mat: Handle<StandardMaterial>,
    pub slate: Handle<StandardMaterial>,
    pub slate_top: Handle<StandardMaterial>,
    pub dark: Handle<StandardMaterial>,
    pub orange: Handle<StandardMaterial>,
    pub gold: Handle<StandardMaterial>,
    pub iron: Handle<StandardMaterial>,
    pub face_mat: Handle<StandardMaterial>,
    pub hammer_mat: Handle<StandardMaterial>,
    pub haft_mat: Handle<StandardMaterial>,
}

impl ForgeKit {
    pub fn build(meshes: &mut Assets<Mesh>, mats: &mut Assets<StandardMaterial>) -> Self {
        Self {
            pad: meshes.add(Cylinder::new(1.95, 0.06)),
            pad_rim: meshes.add(Torus::new(1.86, 1.98)),
            tier_low: meshes.add(Cylinder::new(0.80, 0.18)),
            tier_high: meshes.add(Cylinder::new(0.66, 0.30)),
            rim: meshes.add(Torus::new(0.42, 0.68)),
            firebox: meshes.add(Cylinder::new(0.44, 0.04)),
            ember_bed: meshes.add(Sphere::new(0.13)),
            flame: meshes.add(Cone { radius: 0.11, height: 0.40 }),
            foot: meshes.add(Cuboid::new(0.62, 0.12, 0.46)),
            waist: meshes.add(Cuboid::new(0.30, 0.22, 0.26)),
            body: meshes.add(Cuboid::new(0.74, 0.20, 0.36)),
            face: meshes.add(Cuboid::new(0.86, 0.06, 0.40)),
            horn: meshes.add(Cone { radius: 0.15, height: 0.52 }),
            hammer_head: meshes.add(Cuboid::new(0.24, 0.10, 0.10)),
            hammer_haft: meshes.add(Cuboid::new(0.05, 0.05, 0.42)),
            pad_mat: mats.add(solid(PAD_SLATE, 0.05, 0.85)),
            rim_mat: mats.add(solid(PAD_RIM, 0.10, 0.6)),
            slate: mats.add(solid(HEARTH_SLATE, 0.05, 0.9)),
            slate_top: mats.add(solid(HEARTH_SLATE_TOP, 0.05, 0.8)),
            dark: mats.add(solid(FIREBOX_DARK, 0.1, 0.95)),
            orange: mats.add(glow(EMBER_ORANGE, 2.6, 0.1, 0.4)),
            gold: mats.add(glow(EMBER_GOLD, 3.2, 0.1, 0.3)),
            iron: mats.add(solid(IRON_DARK, 0.9, 0.38)),
            face_mat: mats.add(solid(IRON_FACE, 0.95, 0.18)),
            hammer_mat: mats.add(solid(HAMMER_HEAD, 0.9, 0.3)),
            haft_mat: mats.add(solid(HAMMER_HAFT, 0.1, 0.6)),
        }
    }
}

/// Hearth centre (local x) and anvil centre (local x) inside the Forge root.
pub const HEARTH_X: f32 = -0.62;
pub const ANVIL_X: f32 = 0.66;
/// Top of the courtyard pad.
const PAD_TOP: f32 = 0.06;

/// Builds the stylized Forge under its root: trim pad, tiered slate hearth with a recessed firebox and glowing ember bed
/// (the ember cluster keeps the `ForgeHearth` marker so the forge pulse still flares it), warm hearth light, and the anvil.
pub fn spawn_forge(c: &mut ChildSpawnerCommands, k: &ForgeKit) {
    let hx = HEARTH_X;
    let ax = ANVIL_X;
    part(c, k.pad.clone(), k.pad_mat.clone(), Transform::from_xyz(0.0, PAD_TOP * 0.5, 0.0).with_scale(Vec3::new(1.0, 1.0, 0.78)));
    part(c, k.pad_rim.clone(), k.rim_mat.clone(), Transform::from_xyz(0.0, PAD_TOP, 0.0).with_scale(Vec3::new(1.0, 0.6, 0.78)));
    // Tiered hearth masonry and the recessed firebox.
    part(c, k.tier_low.clone(), k.slate.clone(), Transform::from_xyz(hx, PAD_TOP + 0.09, 0.0));
    part(c, k.tier_high.clone(), k.slate_top.clone(), Transform::from_xyz(hx, PAD_TOP + 0.18 + 0.15, 0.0));
    let top = PAD_TOP + 0.48;
    part(c, k.rim.clone(), k.slate.clone(), Transform::from_xyz(hx, top, 0.0).with_scale(Vec3::new(1.0, 0.7, 1.0)));
    part(c, k.firebox.clone(), k.dark.clone(), Transform::from_xyz(hx, top - 0.05, 0.0));
    // Glowing orange-gold ember bed and flames.
    c.spawn((crate::forge::ForgeHearth, Transform::from_xyz(hx, top - 0.03, 0.0), Visibility::Inherited, crate::human_presence::CamSeeThrough))
        .with_children(|h| {
            let coals = [
                (0.0, 0.0, 1.25, false), (0.22, 0.08, 1.0, true), (-0.21, 0.10, 0.95, false), (0.08, -0.22, 1.0, false),
                (-0.12, -0.20, 0.9, true), (0.24, -0.12, 0.8, true), (-0.25, -0.06, 0.8, true),
            ];
            for (x, z, s, gold) in coals {
                let m = if gold { k.gold.clone() } else { k.orange.clone() };
                part(h, k.ember_bed.clone(), m, Transform::from_xyz(x, 0.06, z).with_scale(Vec3::new(s, s * 0.62, s)));
            }
            part(h, k.flame.clone(), k.gold.clone(), Transform::from_xyz(0.0, 0.26, 0.0));
            part(h, k.flame.clone(), k.orange.clone(), Transform::from_xyz(0.13, 0.20, 0.06).with_rotation(Quat::from_rotation_z(-0.25)).with_scale(Vec3::splat(0.75)));
            part(h, k.flame.clone(), k.orange.clone(), Transform::from_xyz(-0.12, 0.19, -0.07).with_rotation(Quat::from_rotation_z(0.28)).with_scale(Vec3::splat(0.7)));
        });
    // Warm, low-cost hearth accent light (no shadows), localized to the Forge.
    c.spawn((
        PointLight { color: Color::srgb(1.0, 0.60, 0.22), intensity: 12_000.0, range: 4.5, shadow_maps_enabled: false, ..default() },
        Transform::from_xyz(hx, top + 0.55, 0.0),
    ));
    // Dark forged-iron anvil: foot, tapered waist, body, flat working face, pointed horn.
    part(c, k.foot.clone(), k.iron.clone(), Transform::from_xyz(ax, PAD_TOP + 0.06, 0.0));
    part(c, k.waist.clone(), k.iron.clone(), Transform::from_xyz(ax - 0.04, PAD_TOP + 0.12 + 0.11, 0.0));
    part(c, k.body.clone(), k.iron.clone(), Transform::from_xyz(ax - 0.02, PAD_TOP + 0.34 + 0.10, 0.0));
    part(c, k.face.clone(), k.face_mat.clone(), Transform::from_xyz(ax - 0.04, PAD_TOP + 0.54 + 0.03, 0.0));
    let face_y = PAD_TOP + 0.54;
    part(
        c,
        k.horn.clone(),
        k.iron.clone(),
        Transform::from_xyz(ax - 0.04 + 0.43 + 0.26, face_y - 0.07, 0.0).with_rotation(Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2)),
    );
    // Resting hammer across the anvil face.
    let fy = PAD_TOP + 0.60;
    part(c, k.hammer_head.clone(), k.hammer_mat.clone(), Transform::from_xyz(ax - 0.10, fy + 0.05, 0.02).with_rotation(Quat::from_rotation_y(0.5)));
    part(c, k.hammer_haft.clone(), k.haft_mat.clone(), Transform::from_xyz(ax - 0.10 + 0.05, fy + 0.03, 0.02 + 0.24).with_rotation(Quat::from_rotation_y(0.5)));
}

/// The Ore Vein's shared meshes and materials, built once per placement.
pub struct VeinKit {
    pub pad: Handle<Mesh>,
    pub pad_rim: Handle<Mesh>,
    pub big: Handle<Mesh>,
    pub mid: Handle<Mesh>,
    pub small: Handle<Mesh>,
    pub seam: Handle<Mesh>,
    pub crystal: Handle<Mesh>,
    pub pad_mat: Handle<StandardMaterial>,
    pub rim_mat: Handle<StandardMaterial>,
    pub slate: Handle<StandardMaterial>,
    pub obsidian: Handle<StandardMaterial>,
    pub gold: Handle<StandardMaterial>,
    pub silver: Handle<StandardMaterial>,
    pub amber: Handle<StandardMaterial>,
    pub purple: Handle<StandardMaterial>,
}

impl VeinKit {
    pub fn build(meshes: &mut Assets<Mesh>, mats: &mut Assets<StandardMaterial>) -> Self {
        let metal = |c: [f32; 3]| StandardMaterial {
            base_color: Color::srgb(c[0], c[1], c[2]),
            emissive: LinearRgba::rgb(c[0] * 0.9, c[1] * 0.9, c[2] * 0.9),
            metallic: 0.9,
            perceptual_roughness: 0.2,
            ..default()
        };
        Self {
            pad: meshes.add(Cylinder::new(1.25, 0.05)),
            pad_rim: meshes.add(Torus::new(1.18, 1.28)),
            big: meshes.add(rock_mesh(0.62)),
            mid: meshes.add(rock_mesh(0.42)),
            small: meshes.add(rock_mesh(0.28)),
            seam: meshes.add(Cuboid::new(0.11, 0.07, 0.62)),
            crystal: meshes.add(Cone { radius: 0.13, height: 0.62 }),
            pad_mat: mats.add(solid(PAD_SLATE, 0.05, 0.85)),
            rim_mat: mats.add(solid(PAD_RIM, 0.10, 0.6)),
            slate: mats.add(solid(VEIN_SLATE, 0.05, 0.92)),
            obsidian: mats.add(solid(VEIN_OBSIDIAN, 0.15, 0.55)),
            gold: mats.add(metal(SEAM_GOLD)),
            silver: mats.add(metal(SEAM_SILVER)),
            amber: mats.add(metal(SEAM_AMBER)),
            purple: mats.add(metal(CRYSTAL_PURPLE)),
        }
    }
}

/// Builds one stylized Ore Vein under its root: trim pad, faceted boulder cluster, and the ore cluster (metallic seams and
/// crystals) under the `VeinCrystals` marker, so a tired vein still shrinks its ore to TIRED_SCALE and regrows it.
pub fn spawn_vein(c: &mut ChildSpawnerCommands, k: &VeinKit) {
    part(c, k.pad.clone(), k.pad_mat.clone(), Transform::from_xyz(0.0, 0.025, 0.0).with_scale(Vec3::new(1.0, 1.0, 0.85)));
    part(c, k.pad_rim.clone(), k.rim_mat.clone(), Transform::from_xyz(0.0, 0.05, 0.0).with_scale(Vec3::new(1.0, 0.6, 0.85)));
    // Boulder cluster: a tall main rock, an obsidian shoulder, and two smaller side rocks.
    part(c, k.big.clone(), k.slate.clone(), Transform::from_xyz(0.0, 0.05 + 0.40, 0.0).with_rotation(Quat::from_rotation_y(0.4)).with_scale(Vec3::new(1.1, 0.95, 1.0)));
    part(c, k.mid.clone(), k.obsidian.clone(), Transform::from_xyz(-0.52, 0.05 + 0.26, 0.14).with_rotation(Quat::from_rotation_y(1.1)).with_scale(Vec3::new(1.0, 0.85, 1.0)));
    part(c, k.mid.clone(), k.slate.clone(), Transform::from_xyz(0.55, 0.05 + 0.24, -0.10).with_rotation(Quat::from_rotation_y(2.2)).with_scale(Vec3::new(1.0, 0.8, 0.95)));
    part(c, k.small.clone(), k.obsidian.clone(), Transform::from_xyz(0.22, 0.05 + 0.16, 0.52).with_rotation(Quat::from_rotation_y(0.8)));
    part(c, k.small.clone(), k.slate.clone(), Transform::from_xyz(-0.30, 0.05 + 0.15, -0.50).with_rotation(Quat::from_rotation_y(1.9)));
    c.spawn((crate::ore_vein::VeinCrystals, Transform::from_xyz(0.0, 0.55, 0.0), Visibility::Inherited, crate::human_presence::CamSeeThrough))
        .with_children(|o| {
            // Metallic seams running over the boulders' camera-facing slopes.
            let seams = [
                (-0.18, 0.20, 0.40, 0.3, 0u8), (0.16, 0.26, 0.38, -0.4, 1), (0.02, 0.02, 0.52, 0.1, 2),
                (-0.50, 0.02, 0.46, 0.6, 1), (0.52, 0.0, 0.26, -0.5, 0), (0.30, 0.18, 0.30, 1.2, 2),
            ];
            for (x, y, z, roll, kind) in seams {
                let m = match kind { 0 => k.gold.clone(), 1 => k.silver.clone(), _ => k.amber.clone() };
                let lean = Quat::from_rotation_x(-0.75) * Quat::from_rotation_z(roll);
                part(o, k.seam.clone(), m, Transform::from_xyz(x, y, z).with_rotation(lean));
            }
            // Crystal clusters crowning the rocks.
            let crystals = [
                (0.0, 0.50, 0.0, 0.0, 1.0, 0u8), (0.20, 0.42, 0.08, -0.35, 0.78, 1), (-0.20, 0.40, -0.06, 0.4, 0.72, 2),
                (-0.52, 0.22, 0.20, 0.25, 0.6, 0), (0.55, 0.18, -0.02, -0.3, 0.55, 1),
            ];
            for (x, y, z, roll, s, kind) in crystals {
                let m = match kind { 0 => k.gold.clone(), 1 => k.purple.clone(), _ => k.silver.clone() };
                part(o, k.crystal.clone(), m, Transform::from_xyz(x, y, z).with_rotation(Quat::from_rotation_z(roll)).with_scale(Vec3::splat(s)));
            }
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
    use crate::ore_vein::{OreVein, OreVeinPlugin, VeinCrystals, SANCTUARY_VEINS, TIRED_SCALE};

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
            .init_resource::<crate::first_harvest_epiphany::FirstHarvestEpiphany>()
            .init_resource::<crate::mercy_harvest_nodes::NearbyMercyNode>()
            .init_resource::<crate::skill_xp::SkillXp>()
            .add_plugins((crate::hunt_skin::HuntSkinPlugin, OreVeinPlugin, ForgePlugin));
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

    /// WPG1-F1: the Forge spawns the stylized smithy: trim pad and rim, tiered hearth, ember bed and flames under the
    /// ForgeHearth pulse marker, anvil foot/waist/body/face/horn and a resting hammer, plus one shadowless warm hearth light.
    #[test]
    fn wpg1_f1_forge_spawns_hearth_embers_anvil_and_palette_is_never_brown() {
        let app = props_app();
        let world = app.world();
        let forge = world.iter_entities().find(|e| e.contains::<ForgeAnvil>()).map(|e| e.id()).expect("forge");
        let parts = parts_under(&app, forge);
        assert_eq!(parts.len(), 2 + 4 + 10 + 7, "pad + rim, 4 hearth pieces, 10 ember parts, 7 anvil/hammer parts");
        for want in [PAD_SLATE, HEARTH_SLATE, FIREBOX_DARK, EMBER_ORANGE, EMBER_GOLD, IRON_DARK, IRON_FACE, HAMMER_HAFT] {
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

    /// WPG1-V1: each Ore Vein spawns the faceted boulder cluster on a trim pad, with metallic seams and crystals under the
    /// VeinCrystals marker, so mining still shrinks the ore to TIRED_SCALE and regrowth restores it.
    #[test]
    fn wpg1_v1_ore_vein_rock_cluster_seams_and_ready_depleted_switch() {
        let mut app = props_app();
        let veins: Vec<Entity> = app.world().iter_entities().filter(|e| e.contains::<OreVein>()).map(|e| e.id()).collect();
        assert_eq!(veins.len(), SANCTUARY_VEINS.len());
        for v in &veins {
            let parts = parts_under(&app, *v);
            assert_eq!(parts.len(), 18, "pad + rim, five rocks, six seams, five crystals");
            for want in [PAD_SLATE, VEIN_SLATE, VEIN_OBSIDIAN, SEAM_GOLD, SEAM_SILVER, SEAM_AMBER, CRYSTAL_PURPLE] {
                assert!(parts.iter().any(|(_, c)| near(*c, want)), "vein carries {want:?}");
            }
            for (_, c) in &parts {
                assert!(!crate::climate_plane::is_brown_beige_family(Color::srgb(c[0], c[1], c[2])), "never brown or beige: {c:?}");
            }
            let cluster = cluster_of(&app, *v);
            let ore_parts = app.world().get::<Children>(cluster).map(|k| k.len()).unwrap_or(0);
            assert_eq!(ore_parts, 11, "six seams and five crystals shrink together when tired");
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

    /// WPG1-G1: grounding is visual only: the Forge and veins keep their exact spots, labels and ground height, and the trim
    /// pads are flat and low so nothing about reach or walking changes.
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
        for pad in [Mesh::from(Cylinder::new(1.95, 0.06)), Mesh::from(Cylinder::new(1.25, 0.05))] {
            let ys: Vec<f32> = match pad.attribute(Mesh::ATTRIBUTE_POSITION) { Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) => p.iter().map(|v| v[1]).collect(), _ => panic!("positions") };
            let (lo, hi) = ys.iter().fold((f32::MAX, f32::MIN), |(a, b), y| (a.min(*y), b.max(*y)));
            assert!(hi - lo <= 0.061, "trim pad is flat: {lo}..{hi}");
        }
        for c in PALETTE {
            assert!(!crate::climate_plane::is_brown_beige_family(Color::srgb(c[0], c[1], c[2])), "palette never brown: {c:?}");
        }
    }
}
