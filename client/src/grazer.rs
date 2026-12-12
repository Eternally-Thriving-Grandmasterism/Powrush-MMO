//! ENEMY-GRAZER-1 — one Heartwood Grazer that flees and never fights (COMBAT_AND_PVP.md:485).
//! Client-local, never saved. Cannot be struck, deals 0, pays 0.

use bevy::prelude::*;
use crate::combat_core::{predator_present, PREDATOR_HOME, PREDATOR_NAME, REACH};
use crate::{hex_travel::HexTravelState, human_presence::SoftPresence, terrain::PLAY_HALF, title_screen::LaunchDoor};

/// Teeth band, far from the predator and clear of lamp, pond, Wards and threshold node.
pub const GRAZER_HOME: [f32; 2] = [-12.0, 14.0];
/// Playtest-tunable. Sherif may veto.
pub const FLEE_RADIUS: f32 = 6.0;
pub const FLEE_SPEED: f32 = 3.0;
/// Extra distance past `REACH` the grazer keeps from `PREDATOR_HOME`, so it never looks struck.
pub const RING_MARGIN: f32 = 0.5;
pub const EDGE_MARGIN: f32 = 1.0;
pub const GRAZER_COLOR: Color = Color::srgb(0.62, 0.66, 0.44);
const FALLBACK_DIR: Vec2 = Vec2::X;

// The predator sits 18 m from centre, so the ring plus edge margin must fit before the edge.
const _: () = assert!(REACH + RING_MARGIN + EDGE_MARGIN < PLAY_HALF - 18.0);

#[derive(Component)]
pub struct Grazer;

fn dir_or_fallback(v: Vec2) -> Vec2 {
    Some(v.normalize_or_zero()).filter(|d| *d != Vec2::ZERO).unwrap_or(FALLBACK_DIR)
}

/// Within `FLEE_RADIUS` of the player, move directly away at `FLEE_SPEED`; otherwise stay.
pub fn flee_step(grazer: Vec2, player: Vec2, dt: f32) -> Vec2 {
    let near = dt > 0.0 && grazer.distance(player) <= FLEE_RADIUS;
    if near { grazer + dir_or_fallback(grazer - player) * FLEE_SPEED * dt } else { grazer }
}

/// Inside `REACH + RING_MARGIN` of `PREDATOR_HOME`, push radially out to that ring.
pub fn push_out(p: Vec2) -> Vec2 {
    let (home, ring) = (Vec2::from_array(PREDATOR_HOME), REACH + RING_MARGIN);
    if p.distance(home) >= ring { p } else { home + dir_or_fallback(p - home) * ring }
}

pub fn clamp_plate(p: Vec2) -> Vec2 {
    p.clamp(Vec2::splat(EDGE_MARGIN - PLAY_HALF), Vec2::splat(PLAY_HALF - EDGE_MARGIN))
}

/// One frame: flee, then predator push-out, then edge clamp. Pure.
pub fn grazer_step(grazer: Vec2, player: Vec2, dt: f32) -> Vec2 {
    clamp_plate(push_out(flee_step(grazer, player, dt)))
}

pub struct GrazerPlugin;

impl Plugin for GrazerPlugin {
    fn build(&self, app: &mut App) { app.add_systems(Startup, spawn_grazer).add_systems(Update, grazer_flee); }
}

fn spawn_grazer(mut cmd: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    cmd.spawn((
        Mesh3d(meshes.add(Sphere::new(0.5))),
        MeshMaterial3d(mats.add(GRAZER_COLOR)),
        Transform::from_xyz(GRAZER_HOME[0], 0.5, GRAZER_HOME[1]),
        (Visibility::Hidden, Grazer, Name::new(PREDATOR_NAME)),
    ));
}

fn grazer_flee(
    time: Res<Time>,
    door: Option<Res<LaunchDoor>>,
    travel: Option<Res<HexTravelState>>,
    presence: Option<Res<SoftPresence>>,
    mut grazers: Query<(&mut Transform, &mut Visibility), With<Grazer>>,
) {
    let Some(travel) = travel else { return };
    let (show, in_yard) = (predator_present(travel.current), door.as_deref().copied() == Some(LaunchDoor::InYard));
    for (mut tf, mut vis) in &mut grazers {
        vis.set_if_neq(if show { Visibility::Visible } else { Visibility::Hidden });
        let (true, true, Some(p)) = (show, in_yard, presence.as_deref()) else { continue };
        let n = grazer_step(tf.translation.xz(), p.position.xz(), time.delta_secs());
        (tf.translation.x, tf.translation.z) = (n.x, n.y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat_core::{in_reach, CombatState};
    use shared::heartwood_lamp::{LAMP_DISK_CENTER, LAMP_DISK_RADIUS, WATER_POND_CENTER, WATER_POND_RADIUS};
    use shared::{heartwood_wards::{WARD_POST_CENTERS, WARD_USE_RADIUS}, hex_travel::PlaceId};
    use shared::threshold_shelf::{THRESHOLD_NODE_CENTER, THRESHOLD_SHELF_USE_RADIUS};

    fn safe(p: Vec2) -> bool {
        !in_reach(PlaceId::Heartwood, &CombatState::default(), p.x, p.y)
    }

    #[test]
    fn flee_in_out_of_range_zero_distance_and_dt_zero() {
        let g = Vec2::new(2.0, 0.0);
        assert!((flee_step(g, Vec2::ZERO, 0.5) - Vec2::new(2.0 + FLEE_SPEED * 0.5, 0.0)).length() < 1e-5);
        assert_eq!(flee_step(Vec2::new(FLEE_RADIUS + 1.0, 0.0), Vec2::ZERO, 0.5).x, FLEE_RADIUS + 1.0);
        assert!(flee_step(g, g, 0.5).is_finite() && flee_step(g, g, 0.5) != g);
        assert_eq!(flee_step(g, Vec2::ZERO, 0.0), g);
    }

    #[test]
    fn corners_clamp_inside_plate() {
        let h = PLAY_HALF - EDGE_MARGIN;
        for s in [Vec2::new(1., 1.), Vec2::new(-1., 1.), Vec2::new(1., -1.), Vec2::new(-1., -1.)] {
            let mut g = s * (h - 0.2);
            for _ in 0..200 {
                g = grazer_step(g, g - s, 0.1);
                assert!(g.x.abs() <= h && g.y.abs() <= h && g.is_finite());
            }
            assert!((g - s * h).length() < 1e-4, "pinned in the corner");
        }
    }

    #[test]
    fn push_out_leaves_reach_and_center_has_no_nan() {
        let home = Vec2::from_array(PREDATOR_HOME);
        let p = push_out(home + Vec2::new(0.5, -0.3));
        assert!(safe(p) && (p.distance(home) - (REACH + RING_MARGIN)).abs() < 1e-4);
        assert!(push_out(home).is_finite() && safe(push_out(home)));
    }

    #[test]
    fn ring_sits_inside_clamp_box() {
        let (home, r, h) = (Vec2::from_array(PREDATOR_HOME), REACH + RING_MARGIN, PLAY_HALF - EDGE_MARGIN);
        assert!(home.x.abs() + r < h && home.y.abs() + r < h);
        let g = grazer_step(home + Vec2::new(-0.1, 0.0), home + Vec2::new(1.0, 0.0), 0.1);
        assert!(safe(g) && g.x.abs() <= h && g.y.abs() <= h);
    }

    #[test]
    fn pinned_against_ring_settles_without_jitter() {
        let home = Vec2::from_array(PREDATOR_HOME);
        let (player, mut g, mut last, mut touched) =
            (home + Vec2::new(5.0, 0.4), home + Vec2::new(3.5, 0.2), Vec2::ZERO, false);
        for i in 0..3000 {
            let next = grazer_step(g, player, 1.0 / 60.0);
            assert!(safe(next) && (next - g).dot(last) >= 0.0, "step {i}: in reach or direction reversed");
            touched |= (next.distance(home) - (REACH + RING_MARGIN)).abs() < 1e-4;
            (g, last) = (next, next - g);
        }
        assert!(touched && last == Vec2::ZERO && g.distance(home) >= REACH + RING_MARGIN - 1e-4, "settled at rest");
    }

    #[test]
    fn spawn_clear_of_teaching_ground_and_predator() {
        let home = Vec2::from_array(GRAZER_HOME);
        let clear = |c: Vec2, r: f32| home.distance(c) > r + REACH;
        assert!(clear(Vec2::from_array(LAMP_DISK_CENTER), LAMP_DISK_RADIUS));
        assert!(clear(Vec2::from_array(WATER_POND_CENTER), WATER_POND_RADIUS));
        assert!(WARD_POST_CENTERS.iter().all(|w| clear(Vec2::new(w[0], w[2]), WARD_USE_RADIUS)));
        let node = Vec2::new(THRESHOLD_NODE_CENTER[0], THRESHOLD_NODE_CENTER[2]);
        assert!(clear(node, THRESHOLD_SHELF_USE_RADIUS));
        assert!(home.x.abs() + REACH < PLAY_HALF && home.y.abs() + REACH < PLAY_HALF);
        assert!(home.distance(Vec2::from_array(PREDATOR_HOME)) > REACH + FLEE_RADIUS);
    }

    // GRAZER-EDGE-TESTS-1: flee boundary and direction, ring and plate edges, the step order and
    // the `grazer_flee` system gates (place, door, presence, time). Tests only; the tuning values
    // are used by name, never copied.
    use bevy::ecs::system::RunSystemOnce;
    use shared::hex_travel::LOCAL_HEXES;
    use std::time::Duration;

    fn gz1_world(
        place: Option<PlaceId>,
        door: Option<LaunchDoor>,
        player: Option<Vec3>,
        at: Vec2,
        vis: Visibility,
        dt_ms: u64,
    ) -> World {
        let mut w = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_millis(dt_ms));
        w.insert_resource(time);
        if let Some(current) = place {
            w.insert_resource(HexTravelState { current });
        }
        if let Some(door) = door {
            w.insert_resource(door);
        }
        if let Some(position) = player {
            w.insert_resource(SoftPresence {
                position,
                velocity: Vec3::ZERO,
                grounded: true,
                prev_tick: None,
                curr_tick: None,
            });
        }
        w.spawn((Grazer, Transform::from_xyz(at.x, 0.5, at.y), vis));
        w
    }

    fn gz1_read(w: &mut World) -> (Vec3, Visibility) {
        let mut q = w.query_filtered::<(&Transform, &Visibility), With<Grazer>>();
        let (tf, vis) = q.single(w).unwrap();
        (tf.translation, *vis)
    }

    #[test]
    fn gz1_flee_is_inclusive_at_the_radius_and_moves_straight_away() {
        let dt = 0.25;
        let g = Vec2::new(3.0, -2.0);
        // Exactly FLEE_RADIUS away: still near.
        let on_edge = g + Vec2::new(0.0, FLEE_RADIUS);
        assert_eq!(on_edge.distance(g), FLEE_RADIUS);
        assert!(flee_step(g, on_edge, dt) != g, "inclusive at the radius");
        assert_eq!(
            flee_step(g, g + Vec2::new(0.0, FLEE_RADIUS + 0.01), dt),
            g,
            "just past the radius stays"
        );
        // Player on +y: the grazer moves along -y only, by speed * dt.
        let n = flee_step(g, on_edge, dt);
        assert!(
            (n - (g - Vec2::new(0.0, FLEE_SPEED * dt))).length() < 1e-5,
            "{n:?}"
        );
        // Player on -x: the grazer moves along +x only.
        let n = flee_step(g, g - Vec2::new(2.0, 0.0), dt);
        assert!(
            (n - (g + Vec2::new(FLEE_SPEED * dt, 0.0))).length() < 1e-5,
            "{n:?}"
        );
        // Diagonal: the step has length speed * dt and increases the distance.
        let p = g + Vec2::new(1.5, 2.0);
        let n = flee_step(g, p, dt);
        assert!(((n - g).length() - FLEE_SPEED * dt).abs() < 1e-5);
        assert!(n.distance(p) > g.distance(p));
        // Step scales with dt; a negative dt never moves.
        assert!(((flee_step(g, p, 0.5) - g).length() - FLEE_SPEED * 0.5).abs() < 1e-5);
        assert_eq!(flee_step(g, p, -0.5), g);
        // Standing on the player: the fallback direction (+x) is used, finite.
        assert!((flee_step(g, g, dt) - (g + Vec2::X * FLEE_SPEED * dt)).length() < 1e-5);
    }

    #[test]
    fn gz1_push_out_keeps_the_ring_and_pushes_radially() {
        let home = Vec2::from_array(PREDATOR_HOME);
        let ring = REACH + RING_MARGIN;
        for p in [
            home + Vec2::new(ring, 0.0),
            home + Vec2::new(0.0, -ring - 0.5),
            home + Vec2::new(9.0, 9.0),
        ] {
            assert_eq!(push_out(p), p, "at or past the ring: untouched");
        }
        // Inside: pushed out along the same ray, onto the ring.
        let ray = Vec2::new(0.6, -0.8);
        let n = push_out(home + ray * 0.5);
        assert!((n - (home + ray * ring)).length() < 1e-4, "{n:?}");
        let n = push_out(home + Vec2::new(0.0, 0.2));
        assert!((n - (home + Vec2::new(0.0, ring))).length() < 1e-4, "{n:?}");
        // Dead centre: the fallback direction (+x), not NaN or zero.
        assert!((push_out(home) - (home + Vec2::X * ring)).length() < 1e-4);
    }

    #[test]
    fn gz1_clamp_plate_is_per_axis_and_inclusive() {
        let h = PLAY_HALF - EDGE_MARGIN;
        assert_eq!(
            clamp_plate(Vec2::new(h, -h)),
            Vec2::new(h, -h),
            "the bounds themselves are inside"
        );
        assert_eq!(clamp_plate(Vec2::new(1.5, -2.5)), Vec2::new(1.5, -2.5));
        assert_eq!(clamp_plate(Vec2::new(100.0, 0.5)), Vec2::new(h, 0.5));
        assert_eq!(clamp_plate(Vec2::new(-100.0, 0.5)), Vec2::new(-h, 0.5));
        assert_eq!(clamp_plate(Vec2::new(0.5, 100.0)), Vec2::new(0.5, h));
        assert_eq!(clamp_plate(Vec2::new(0.5, -100.0)), Vec2::new(0.5, -h));
        assert_eq!(clamp_plate(Vec2::new(-100.0, 100.0)), Vec2::new(-h, h));
    }

    #[test]
    fn gz1_grazer_step_is_flee_then_ring_then_plate() {
        let home = Vec2::from_array(PREDATOR_HOME);
        let ring = REACH + RING_MARGIN;
        let h = PLAY_HALF - EDGE_MARGIN;
        let dt = 0.2;
        // Fleeing from the player drives the grazer into the predator ring: the ring wins.
        let player = home + Vec2::new(ring + 1.0, 0.0);
        let g = home + Vec2::new(ring + 0.05, 0.0);
        let n = grazer_step(g, player, dt);
        assert!(n.distance(home) >= ring - 1e-4 && flee_step(g, player, dt).distance(home) < ring);
        assert_eq!(n, clamp_plate(push_out(flee_step(g, player, dt))));
        // Fleeing off the plate: the edge wins.
        let edge = Vec2::new(h - 0.01, 0.0);
        let n = grazer_step(edge, edge - Vec2::X, dt);
        assert_eq!(n, Vec2::new(h, 0.0));
        // Far from the player the grazer does not move at all.
        let rest = Vec2::new(5.0, 5.0);
        assert_eq!(
            grazer_step(rest, rest + Vec2::new(FLEE_RADIUS + 1.0, 0.0), dt),
            rest
        );
    }

    #[test]
    fn gz1_system_shows_only_in_heartwood_and_moves_only_in_the_yard_with_a_player() {
        let start = Vec2::new(GRAZER_HOME[0], GRAZER_HOME[1]);
        let near = Vec3::new(start.x + 2.0, 0.9, start.y);
        let moved = |dt_ms: u64| grazer_step(start, near.xz(), dt_ms as f32 / 1000.0);
        assert!(moved(250) != start, "the setup really is in flee range");
        // Heartwood, in the yard, with a player: shown and fled, y untouched, xz written as (x, z).
        let mut w = gz1_world(
            Some(PlaceId::Heartwood),
            Some(LaunchDoor::InYard),
            Some(near),
            start,
            Visibility::Hidden,
            250,
        );
        w.run_system_once(grazer_flee).unwrap();
        let (pos, vis) = gz1_read(&mut w);
        let want = moved(250);
        assert_eq!(vis, Visibility::Visible);
        assert!(
            (pos.x - want.x).abs() < 1e-5 && (pos.z - want.y).abs() < 1e-5 && pos.y == 0.5,
            "{pos:?}"
        );
        // The player's own height does not matter, only (x, z).
        let mut w = gz1_world(
            Some(PlaceId::Heartwood),
            Some(LaunchDoor::InYard),
            Some(Vec3::new(near.x, 40.0, near.z)),
            start,
            Visibility::Hidden,
            250,
        );
        w.run_system_once(grazer_flee).unwrap();
        let (pos, _) = gz1_read(&mut w);
        assert!((pos.x - want.x).abs() < 1e-5 && (pos.z - want.y).abs() < 1e-5);
        // Every other place hides it and it never moves, even with the player beside it.
        for place in LOCAL_HEXES.into_iter().filter(|p| *p != PlaceId::Heartwood) {
            let mut w = gz1_world(
                Some(place),
                Some(LaunchDoor::InYard),
                Some(near),
                start,
                Visibility::Visible,
                250,
            );
            w.run_system_once(grazer_flee).unwrap();
            let (pos, vis) = gz1_read(&mut w);
            assert!(
                vis == Visibility::Hidden && pos == Vec3::new(start.x, 0.5, start.y),
                "{place:?}"
            );
        }
        // Heartwood but not in the yard (no door, or any other door): shown, held still.
        for door in [
            None,
            Some(LaunchDoor::Title),
            Some(LaunchDoor::NameHouse),
            Some(LaunchDoor::HouseDress),
        ] {
            let mut w = gz1_world(
                Some(PlaceId::Heartwood),
                door,
                Some(near),
                start,
                Visibility::Hidden,
                250,
            );
            w.run_system_once(grazer_flee).unwrap();
            let (pos, vis) = gz1_read(&mut w);
            assert!(
                vis == Visibility::Visible && pos == Vec3::new(start.x, 0.5, start.y),
                "{door:?}"
            );
        }
        // No presence: shown, held still. No travel state at all: nothing is touched.
        let mut w = gz1_world(
            Some(PlaceId::Heartwood),
            Some(LaunchDoor::InYard),
            None,
            start,
            Visibility::Hidden,
            250,
        );
        w.run_system_once(grazer_flee).unwrap();
        assert_eq!(
            gz1_read(&mut w),
            (Vec3::new(start.x, 0.5, start.y), Visibility::Visible)
        );
        let mut w = gz1_world(
            None,
            Some(LaunchDoor::InYard),
            Some(near),
            start,
            Visibility::Visible,
            250,
        );
        w.run_system_once(grazer_flee).unwrap();
        assert_eq!(
            gz1_read(&mut w),
            (Vec3::new(start.x, 0.5, start.y), Visibility::Visible)
        );
        let mut w = gz1_world(
            None,
            Some(LaunchDoor::InYard),
            Some(near),
            start,
            Visibility::Hidden,
            250,
        );
        w.run_system_once(grazer_flee).unwrap();
        assert_eq!(
            gz1_read(&mut w).1,
            Visibility::Hidden,
            "no travel state: visibility is left alone"
        );
        // A frame with no elapsed time moves nothing.
        let mut w = gz1_world(
            Some(PlaceId::Heartwood),
            Some(LaunchDoor::InYard),
            Some(near),
            start,
            Visibility::Hidden,
            0,
        );
        w.run_system_once(grazer_flee).unwrap();
        assert_eq!(gz1_read(&mut w).0, Vec3::new(start.x, 0.5, start.y));
    }

    #[test]
    fn gz1_plugin_spawns_one_hidden_grazer_at_home() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
            bevy::mesh::MeshPlugin,
        ))
        .init_asset::<StandardMaterial>()
        .add_plugins(GrazerPlugin)
        .insert_resource(HexTravelState {
            current: PlaceId::Sanctuary,
        });
        app.update();
        app.update();
        let w = app.world_mut();
        let mut q = w.query_filtered::<(&Transform, &Visibility, &Name), With<Grazer>>();
        let rows: Vec<_> = q
            .iter(w)
            .map(|(t, v, n)| (t.translation, *v, n.as_str().to_owned()))
            .collect();
        assert_eq!(rows.len(), 1);
        let (pos, vis, name) = &rows[0];
        assert_eq!(*pos, Vec3::new(GRAZER_HOME[0], 0.5, GRAZER_HOME[1]));
        assert_eq!(
            *vis,
            Visibility::Hidden,
            "outside Heartwood the system keeps it hidden"
        );
        assert_eq!(name, PREDATOR_NAME);
        // Arriving in Heartwood shows it.
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Heartwood;
        app.update();
        let w = app.world_mut();
        let mut q = w.query_filtered::<&Visibility, With<Grazer>>();
        assert_eq!(*q.single(w).unwrap(), Visibility::Visible);
    }

    #[test]
    fn gz1_spawn_alone_leaves_the_grazer_hidden() {
        // Only Startup runs: the spawn itself is Hidden, before any Update can hide it.
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
            bevy::mesh::MeshPlugin,
        ))
        .init_asset::<StandardMaterial>()
        .add_plugins(GrazerPlugin);
        app.world_mut().run_schedule(Startup);
        let w = app.world_mut();
        let mut q = w.query_filtered::<&Visibility, With<Grazer>>();
        assert_eq!(*q.single(w).unwrap(), Visibility::Hidden);
    }
}
