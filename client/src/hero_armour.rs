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
    marshal_belt_mesh, marshal_boot_mesh, marshal_cape_mesh, marshal_cuirass_mesh,
    marshal_pauldron_mesh, marshal_staff_mesh,
};
use crate::hex_travel::HexTravelState;
use crate::human_presence::{SoftPresence, TravelerBodyRoot, STAND_HEIGHT};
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
) {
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
}

// ---- Systems ------------------------------------------------------------------------------------

/// Attaches the sculpted hero armour kit as a child of `TravelerBodyRoot` once spawned.
fn attach_hero_armour(
    mut commands: Commands,
    roots: Query<Entity, With<TravelerBodyRoot>>,
    existing: Query<Entity, With<HeroArmourRoot>>,
    lineage: Option<Res<PlayerLineage>>,
    meshes: Option<ResMut<Assets<Mesh>>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
    mut painted: ResMut<PaintedHeroLineage>,
) {
    if !existing.is_empty() {
        return;
    }
    let Some(root) = roots.iter().next() else {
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

    let cuirass_m = meshes.add(marshal_cuirass_mesh(0.46));
    let gorget_m = meshes.add(octagonal_ring_mesh(0.125, 0.175, 0.045));
    let chest_gem_m = meshes.add(faceted_gem_mesh(0.068, 0.088));
    let pauldron_l_m = meshes.add(marshal_pauldron_mesh(-1.0));
    let pauldron_r_m = meshes.add(marshal_pauldron_mesh(1.0));
    let pauldron_trim_m = meshes.add(octagonal_ring_mesh(0.09, 0.135, 0.032));
    let cape_m = meshes.add(marshal_cape_mesh(0.40, 0.86));
    let belt_m = meshes.add(marshal_belt_mesh(0.185, 0.145, 0.085));
    let buckle_m = meshes.add(faceted_gem_mesh(0.055, 0.045));
    let tabard_m = meshes.add(banner_cloth_mesh(0.17, 0.38, 0.018));
    let boot_m = meshes.add(marshal_boot_mesh(0.34));
    let knee_ring_m = meshes.add(octagonal_ring_mesh(0.068, 0.095, 0.028));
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
                    Transform::from_xyz(-0.23, 1.37, 0.0).with_scale(Vec3::splat(0.86)),
                    false,
                    false,
                );
                spawn_part(
                    armour,
                    "HeroArmourPauldronR",
                    pauldron_r_m,
                    obsidian.clone(),
                    Transform::from_xyz(0.23, 1.37, 0.0).with_scale(Vec3::splat(0.86)),
                    false,
                    false,
                );
                spawn_part(
                    armour,
                    "HeroArmourPauldronTrimL",
                    pauldron_trim_m.clone(),
                    gold.clone(),
                    Transform::from_xyz(-0.25, 1.40, 0.0)
                        .with_rotation(Quat::from_rotation_z(0.32)),
                    false,
                    false,
                );
                spawn_part(
                    armour,
                    "HeroArmourPauldronTrimR",
                    pauldron_trim_m,
                    gold.clone(),
                    Transform::from_xyz(0.25, 1.40, 0.0)
                        .with_rotation(Quat::from_rotation_z(-0.32)),
                    false,
                    false,
                );

                // Flowing lineage-tinted heraldic cape / mantle on the back
                spawn_part(
                    armour,
                    "HeroArmourCape",
                    cape_m,
                    cloth.clone(),
                    Transform::from_xyz(0.0, 1.38, -0.145),
                    true,
                    true,
                );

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

                // Armoured greaves / boots with burnished-gold knee trim rings
                for (tag, sx) in [("L", -0.105_f32), ("R", 0.105)] {
                    let boot_name = if tag == "L" {
                        "HeroArmourGreaveL"
                    } else {
                        "HeroArmourGreaveR"
                    };
                    let ring_name = if tag == "L" {
                        "HeroArmourKneeTrimL"
                    } else {
                        "HeroArmourKneeTrimR"
                    };
                    spawn_part(
                        armour,
                        boot_name,
                        boot_m.clone(),
                        slate.clone(),
                        Transform::from_xyz(sx, 0.02, 0.01).with_scale(Vec3::new(0.88, 1.0, 0.92)),
                        false,
                        false,
                    );
                    spawn_part(
                        armour,
                        ring_name,
                        knee_ring_m.clone(),
                        gold.clone(),
                        Transform::from_xyz(sx, 0.36, 0.01),
                        false,
                        false,
                    );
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

/// Keeps the hero's heraldic cloth synced whenever `PlayerLineage` changes.
fn sync_hero_lineage_cloth(
    lineage: Option<Res<PlayerLineage>>,
    mut painted: ResMut<PaintedHeroLineage>,
    cloth_parts: Query<&MeshMaterial3d<StandardMaterial>, With<HeroLineageCloth>>,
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
}
