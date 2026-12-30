//! LEDGE-ESCAPE-1 — four stepped stone ramps through the Sanctuary court riser.
//!
//! Geometry lives in terrain (COURT_RAMP_*), which the walk and the court lip
//! read too, so the drawn stair and the walk agree. Each step is a solid stone
//! block from just under shelf 1 up to its tread, flush on the ground. Royal-purple Sanctuary path slate, never brown or beige.
//! No foliage on a step.

use bevy::prelude::*;

use crate::terrain::{
    court_ramp_length, court_riser_height, COURT_RADIUS, COURT_RAMP_ANGLES, COURT_RAMP_COURT_LAP,
    COURT_RAMP_HALF_WIDTH, COURT_RAMP_STEPS, COURT_RAMP_TREAD, SHELF_Y,
};

/// Royal-purple Sanctuary path slate (STEP_STONE_SRGB). The pale valley stone
/// [0.70, 0.72, 0.76] renders tan under the gold sun on a sunlit ramp.
pub const RAMP_STONE_SRGB: [f32; 3] = [0.46, 0.40, 0.78];
/// How far each block sinks under shelf 1, so its foot is flush, never floating.
const SINK: f32 = 0.04;
/// Gap between neighbouring step blocks, metres, to stop coplanar faces fighting.
const SEAM_GAP: f32 = 0.002;
/// How far the drawn top tread sits above the court surface, metres.
const TOP_LIFT: f32 = 0.015;

#[derive(Component)]
pub struct LedgeRampStep;

pub struct LedgeRampsPlugin;

impl Plugin for LedgeRampsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_ledge_ramps)
            .add_systems(Update, sync_ledge_ramp_visibility);
    }
}

/// Radial span (inner, outer) of step k of a ramp, k = 0 lowest.
pub fn step_span(k: usize) -> (f32, f32) {
    let foot = COURT_RADIUS + court_ramp_length();
    let outer = foot - k as f32 * COURT_RAMP_TREAD;
    let inner = if k + 1 == COURT_RAMP_STEPS {
        COURT_RADIUS - COURT_RAMP_COURT_LAP
    } else {
        foot - (k + 1) as f32 * COURT_RAMP_TREAD
    };
    (inner, outer)
}

/// World Y of the top of step k.
pub fn step_top(k: usize) -> f32 {
    SHELF_Y[1] + court_riser_height() / COURT_RAMP_STEPS as f32 * (k + 1) as f32
}

fn in_sanctuary(realm: Option<&crate::living_practice_loop::SoftPlayerRealm>) -> bool {
    crate::terrain::terrace_shown(realm.and_then(|r| r.current))
}

fn spawn_ledge_ramps(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    realm: Option<Res<crate::living_practice_loop::SoftPlayerRealm>>,
) {
    let stone = mats.add(StandardMaterial {
        base_color: Color::srgb(RAMP_STONE_SRGB[0], RAMP_STONE_SRGB[1], RAMP_STONE_SRGB[2]),
        perceptual_roughness: 0.85,
        ..default()
    });
    let vis = if in_sanctuary(realm.as_deref()) { Visibility::Inherited } else { Visibility::Hidden };
    let bottom = SHELF_Y[1] - SINK;
    for (i, &a) in COURT_RAMP_ANGLES.iter().enumerate() {
        for k in 0..COURT_RAMP_STEPS {
            let (inner, outer) = step_span(k);
            // Pull each step 2 mm off its taller neighbour so shared faces do not z-fight.
            let outer = if k > 0 { outer - SEAM_GAP } else { outer };
            // The top tread laps onto the court at exactly the court height; lift its
            // drawn top 1.5 cm so the two coplanar faces do not z-fight. The walk keeps
            // the exact tread height.
            let top = step_top(k) + if k + 1 == COURT_RAMP_STEPS { TOP_LIFT } else { 0.0 };
            let depth = outer - inner;
            let height = top - bottom;
            let along = (inner + outer) * 0.5;
            let mesh = meshes.add(Cuboid::new(depth, height, COURT_RAMP_HALF_WIDTH * 2.0));
            commands.spawn((
                Mesh3d(mesh),
                MeshMaterial3d(stone.clone()),
                Transform::from_xyz(along * a.cos(), (top + bottom) * 0.5, along * a.sin())
                    .with_rotation(Quat::from_rotation_y(-a)),
                vis,
                LedgeRampStep,
                Name::new(format!("LEDGE-ESCAPE-1 ramp {i} step {k}")),
            ));
        }
    }
}

fn sync_ledge_ramp_visibility(
    realm: Option<Res<crate::living_practice_loop::SoftPlayerRealm>>,
    mut steps: Query<&mut Visibility, With<LedgeRampStep>>,
) {
    let want = if in_sanctuary(realm.as_deref()) { Visibility::Inherited } else { Visibility::Hidden };
    for mut v in &mut steps {
        v.set_if_neq(want);
    }
}
