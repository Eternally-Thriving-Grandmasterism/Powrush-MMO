//! STONE-FOLIAGE-CLEAR-1 (Merge 101): Hard-Surface Foliage Realism & Courtyard Tree Planters.
//!
//! Enforces Sherif's standing environment-realism rule (t3543u): zero wild grass tufts, shrubs,
//! or fallen logs on Sanctuary's 56m x 56m cobblestone paving or on the Endgame Arena floor pad.
//! Every courtyard tree standing inside the paved Sanctuary plate (all 5 `YARD_TREE_SPOTS` and
//! all 11 `FIELD_TREES`) is seated inside a sculpted octagonal raised stone-curbed soil planter
//! bed in the Powrush obsidian-slate + burnished-gold + deep forest-moss palette.

use bevy::prelude::*;

use crate::living_ecology::YARD_TREE_SPOTS;
use crate::living_practice_loop::SoftPlayerRealm;
use crate::vegetation::FIELD_TREES;

/// Obsidian-slate outer bevelled stone curb (blue-led dark slate, zero muddy brown/beige).
pub const PLANTER_CURB_SRGB: [f32; 3] = [0.16, 0.15, 0.22];
/// Burnished-gold inlay rim trim echoing the Sanctuary lantern plinths and Warden Vance's dais.
pub const PLANTER_TRIM_SRGB: [f32; 3] = [0.82, 0.66, 0.24];
/// Rich dark forest-moss interior soil pad (green-led dark turf, zero muddy beige/brown).
pub const PLANTER_SOIL_SRGB: [f32; 3] = [0.08, 0.16, 0.11];

/// Octagonal prism resolution for sculpted courtyard planters.
pub const PLANTER_SIDES: u32 = 8;
/// Outer curb radius (m) for `YARD_TREE_SPOTS` (scale 1.25).
pub const YARD_PLANTER_OUTER_R: f32 = 0.92;
/// Ratio of inner soil pad radius to outer curb radius.
pub const PLANTER_SOIL_RATIO: f32 = 0.78;
/// Ratio of burnished-gold trim inlay radius to outer curb radius.
pub const PLANTER_TRIM_RATIO: f32 = 0.91;

/// Marker on each courtyard tree planter root entity.
#[derive(Component, Clone, Copy, Debug)]
pub struct TreePlanterRoot {
    pub x: f32,
    pub z: f32,
    pub outer_r: f32,
    pub is_yard: bool,
}

/// Marker on every mesh part of a courtyard tree planter (declared `NoCollide` in `entity_policy.rs`).
#[derive(Component, Clone, Copy, Debug)]
pub struct TreePlanterPart;

/// Planter specification for one on-plate courtyard tree.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanterSpec {
    pub x: f32,
    pub z: f32,
    pub outer_r: f32,
    pub soil_r: f32,
    pub is_yard: bool,
}

/// Deterministic planter specs for every courtyard tree seated on Sanctuary's cobblestone plate:
/// all 5 `YARD_TREE_SPOTS` plus all 11 `FIELD_TREES`.
pub fn courtyard_tree_planters() -> Vec<PlanterSpec> {
    let mut out = Vec::with_capacity(YARD_TREE_SPOTS.len() + FIELD_TREES.len());
    for pos in YARD_TREE_SPOTS {
        out.push(PlanterSpec {
            x: pos.x,
            z: pos.z,
            outer_r: YARD_PLANTER_OUTER_R,
            soil_r: YARD_PLANTER_OUTER_R * PLANTER_SOIL_RATIO,
            is_yard: true,
        });
    }
    for (x, z, scale, _yaw) in FIELD_TREES {
        let outer_r = (0.76 * scale).clamp(0.68, 1.12);
        out.push(PlanterSpec {
            x,
            z,
            outer_r,
            soil_r: outer_r * PLANTER_SOIL_RATIO,
            is_yard: false,
        });
    }
    out
}

/// Palette colours used by courtyard tree planters (checked by palette tests).
pub fn planter_palette_srgb() -> [[f32; 3]; 3] {
    [PLANTER_CURB_SRGB, PLANTER_TRIM_SRGB, PLANTER_SOIL_SRGB]
}

pub struct StoneFoliageClearPlugin;

impl Plugin for StoneFoliageClearPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_courtyard_tree_planters)
            .add_systems(Update, sync_courtyard_planter_visibility);
    }
}

fn spawn_courtyard_tree_planters(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    existing: Query<Entity, With<TreePlanterRoot>>,
) {
    if !existing.is_empty() {
        return;
    }
    let curb_mesh = meshes.add(
        Cylinder::new(1.0, 0.16)
            .mesh()
            .resolution(PLANTER_SIDES)
            .build(),
    );
    let trim_mesh = meshes.add(
        Cylinder::new(1.0, 0.03)
            .mesh()
            .resolution(PLANTER_SIDES)
            .build(),
    );
    let soil_mesh = meshes.add(
        Cylinder::new(1.0, 0.175)
            .mesh()
            .resolution(PLANTER_SIDES)
            .build(),
    );

    let curb_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(
            PLANTER_CURB_SRGB[0],
            PLANTER_CURB_SRGB[1],
            PLANTER_CURB_SRGB[2],
        ),
        perceptual_roughness: 0.78,
        metallic: 0.12,
        ..default()
    });
    let trim_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(
            PLANTER_TRIM_SRGB[0],
            PLANTER_TRIM_SRGB[1],
            PLANTER_TRIM_SRGB[2],
        ),
        perceptual_roughness: 0.34,
        metallic: 0.72,
        ..default()
    });
    let soil_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(
            PLANTER_SOIL_SRGB[0],
            PLANTER_SOIL_SRGB[1],
            PLANTER_SOIL_SRGB[2],
        ),
        perceptual_roughness: 0.94,
        metallic: 0.0,
        ..default()
    });

    for (idx, spec) in courtyard_tree_planters().into_iter().enumerate() {
        let trim_r = spec.outer_r * PLANTER_TRIM_RATIO;
        commands
            .spawn((
                Name::new(format!("CourtyardTreePlanter{idx}")),
                TreePlanterRoot {
                    x: spec.x,
                    z: spec.z,
                    outer_r: spec.outer_r,
                    is_yard: spec.is_yard,
                },
                Transform::from_xyz(spec.x, 0.0, spec.z),
                Visibility::Visible,
            ))
            .with_children(|parent| {
                parent.spawn((
                    Name::new("TreePlanterCurb"),
                    TreePlanterPart,
                    Mesh3d(curb_mesh.clone()),
                    MeshMaterial3d(curb_mat.clone()),
                    Transform::from_xyz(0.0, 0.08, 0.0).with_scale(Vec3::new(
                        spec.outer_r,
                        1.0,
                        spec.outer_r,
                    )),
                ));
                parent.spawn((
                    Name::new("TreePlanterTrim"),
                    TreePlanterPart,
                    Mesh3d(trim_mesh.clone()),
                    MeshMaterial3d(trim_mat.clone()),
                    Transform::from_xyz(0.0, 0.165, 0.0).with_scale(Vec3::new(trim_r, 1.0, trim_r)),
                ));
                parent.spawn((
                    Name::new("TreePlanterSoil"),
                    TreePlanterPart,
                    Mesh3d(soil_mesh.clone()),
                    MeshMaterial3d(soil_mat.clone()),
                    Transform::from_xyz(0.0, 0.095, 0.0).with_scale(Vec3::new(
                        spec.soil_r,
                        1.0,
                        spec.soil_r,
                    )),
                ));
            });
    }
}

/// Courtyard stone planters appear in Sanctuary Prime (realm 0), where the cobblestone plate lives.
fn sync_courtyard_planter_visibility(
    realm: Option<Res<SoftPlayerRealm>>,
    mut planters: Query<&mut Visibility, With<TreePlanterRoot>>,
) {
    let in_sanctuary = realm.as_deref().and_then(|r| r.current).unwrap_or(0) == 0;
    let want = if in_sanctuary {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    for mut vis in &mut planters {
        if *vis != want {
            *vis = want;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::climate_plane::PLATE_EDGE_T;
    use crate::endgame_arena::{ARENA_CENTER, ARENA_FLOOR_RADIUS};
    use crate::hero_armour::SANCTUARY_LANTERN_SPOTS;
    use crate::living_ecology::{GROVE_EDGE_DECOR, GROVE_EDGE_ROCKS};
    use crate::terrain::PLAY_HALF;
    use crate::vegetation::{footprint, vegetation_plants, VegKind};
    use shared::local_settings::GraphicsPreset;

    /// SFC1-1: Zero scattered Tuft or Shrub overlaps Sanctuary's +-28m cobblestone plate,
    /// the Endgame Arena encounter floor pad, or any Sanctuary Plaza lantern plinth.
    #[test]
    fn sfc1_zero_tuft_or_shrub_on_stone_plate_arena_or_lanterns() {
        let outer = PLAY_HALF + PLATE_EDGE_T;
        let arena = Vec2::from_array(ARENA_CENTER);
        for preset in GraphicsPreset::ALL {
            for p in vegetation_plants(preset) {
                if !matches!(p.kind, VegKind::Tuft | VegKind::Shrub) {
                    continue;
                }
                let xz = Vec2::new(p.x, p.z);
                let r = footprint(p.kind, p.scale);
                let plate_dist = (xz.abs() - Vec2::splat(outer)).max(Vec2::ZERO).length();
                assert!(
                    plate_dist > r,
                    "{preset:?} {:?} at ({:.2}, {:.2}) r={r:.2} overlaps Sanctuary stone plate",
                    p.kind,
                    p.x,
                    p.z
                );
                let arena_dist = xz.distance(arena);
                assert!(
                    arena_dist > ARENA_FLOOR_RADIUS + r,
                    "{preset:?} {:?} at ({:.2}, {:.2}) overlaps Endgame Arena pad",
                    p.kind,
                    p.x,
                    p.z
                );
                for [lx, lz] in SANCTUARY_LANTERN_SPOTS {
                    assert!(
                        xz.distance(Vec2::new(lx, lz)) > 1.15 + r,
                        "{preset:?} {:?} at ({:.2}, {:.2}) crowds lantern ({lx}, {lz})",
                        p.kind,
                        p.x,
                        p.z
                    );
                }
            }
        }
    }

    /// SFC1-2: Zero fallen logs sit on Sanctuary's +-28m cobblestone plate or the Endgame Arena pad.
    #[test]
    fn sfc1_zero_fallen_logs_on_stone_plate_or_arena() {
        let outer = PLAY_HALF + PLATE_EDGE_T;
        let log_half_len = 1.15_f32;
        let arena = Vec2::from_array(ARENA_CENTER);
        let logs = &GROVE_EDGE_DECOR[GROVE_EDGE_ROCKS..];
        assert_eq!(logs.len(), 3, "three fallen logs in GROVE_EDGE_DECOR");
        for &(x, z, _yaw) in logs {
            let xz = Vec2::new(x, z);
            let plate_dist = (xz.abs() - Vec2::splat(outer)).max(Vec2::ZERO).length();
            assert!(
                plate_dist > log_half_len,
                "fallen log at ({x}, {z}) overlaps Sanctuary cobblestone plate (dist {plate_dist:.2})"
            );
            assert!(
                xz.distance(arena) > ARENA_FLOOR_RADIUS + log_half_len,
                "fallen log at ({x}, {z}) overlaps Endgame Arena floor pad"
            );
        }
    }

    /// SFC1-3: Every on-plate courtyard tree (all 5 YARD_TREE_SPOTS and all 11 FIELD_TREES)
    /// is seated centered inside a sculpted octagonal stone-curbed soil planter bed.
    #[test]
    fn sfc1_every_courtyard_tree_has_centered_stone_planter() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .insert_resource(SoftPlayerRealm { current: Some(0) })
            .add_plugins(StoneFoliageClearPlugin);
        app.update();

        let mut root_q = app
            .world_mut()
            .query::<(&TreePlanterRoot, &Transform, &Visibility)>();
        let roots: Vec<(TreePlanterRoot, Vec3, Visibility)> = root_q
            .iter(app.world())
            .map(|(r, tf, v)| (*r, tf.translation, *v))
            .collect();
        assert_eq!(
            roots.len(),
            YARD_TREE_SPOTS.len() + FIELD_TREES.len(),
            "one planter per on-plate courtyard tree"
        );
        for (_, _, vis) in &roots {
            assert_eq!(*vis, Visibility::Visible);
        }

        for spot in YARD_TREE_SPOTS {
            assert!(
                roots.iter().any(|(r, tf, _)| {
                    r.is_yard && (tf.x - spot.x).abs() < 1e-4 && (tf.z - spot.z).abs() < 1e-4
                }),
                "yard tree at ({}, {}) missing centered planter",
                spot.x,
                spot.z
            );
        }
        for (x, z, _scale, _yaw) in FIELD_TREES {
            assert!(
                roots.iter().any(|(r, tf, _)| {
                    !r.is_yard
                        && (tf.x - x).abs() < 1e-4
                        && (tf.z - z).abs() < 1e-4
                        && tf.x.abs() + r.outer_r < PLAY_HALF
                        && tf.z.abs() + r.outer_r < PLAY_HALF
                }),
                "field tree at ({x}, {z}) missing centered in-bounds planter"
            );
        }

        let mut part_q = app
            .world_mut()
            .query_filtered::<Entity, With<TreePlanterPart>>();
        assert_eq!(
            part_q.iter(app.world()).count(),
            roots.len() * 3,
            "each planter has curb, gold trim, and soil pad"
        );

        // Switching out of Sanctuary hides the courtyard stone planters.
        app.world_mut().resource_mut::<SoftPlayerRealm>().current = Some(2);
        app.update();
        let mut vis_q = app
            .world_mut()
            .query_filtered::<&Visibility, With<TreePlanterRoot>>();
        assert!(vis_q.iter(app.world()).all(|v| *v == Visibility::Hidden));
    }

    /// SFC1-4: Planter palette stays strictly inside Powrush obsidian-slate / gold / moss (zero muddy brown/beige).
    #[test]
    fn sfc1_planter_palette_avoids_muddy_brown_or_beige() {
        let curb = PLANTER_CURB_SRGB;
        assert!(
            curb[2] > curb[0] && curb[2] > curb[1],
            "curb is cool obsidian-slate, never brown: {curb:?}"
        );
        let soil = PLANTER_SOIL_SRGB;
        assert!(
            soil[1] > soil[0] && soil[1] > soil[2],
            "soil pad is deep forest moss, never muddy beige: {soil:?}"
        );
        let trim = PLANTER_TRIM_SRGB;
        assert!(
            trim[0] > 0.70 && trim[1] > 0.55 && trim[2] < 0.35,
            "trim is burnished gold: {trim:?}"
        );
    }
}
