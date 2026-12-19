//! Feel-move — fixed 60 Hz Use buffer (SC2-feel contract).
//!
//! One buffered Use ≤120 ms when entering range. Move runs on FixedUpdate
//! in `human_presence`. Does not change Peace verbs, Title Online, A4, or rooms.
//! Contact: info@Rathor.ai

use bevy::prelude::*;

use crate::depths_landing::DepthsPeaceTend;
use crate::first_harvest_epiphany::FirstHarvestEpiphany;
use crate::input::PlayerInput;
use crate::mercy_harvest_nodes::NearbyMercyNode;

/// Fixed sim rate for move + Use (not render frame).
pub const SIM_HZ: f64 = 60.0;
/// Buffer one Use this long when pressed before in-range.
pub const USE_BUFFER_SECS: f64 = 0.120;

#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct UseBuffer {
    /// Elapsed seconds when the buffered Use expires (exclusive).
    pub until: Option<f64>,
}

#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct SimUsePulse {
    /// True for one fixed tick when a buffered Use should fire in range.
    pub fire: bool,
}

pub struct FeelMovePlugin;

impl Plugin for FeelMovePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Time::<Fixed>::from_hz(SIM_HZ))
            .init_resource::<UseBuffer>()
            .init_resource::<SimUsePulse>()
            .add_systems(
                Update,
                (raise_buffered_use, arm_use_buffer_from_edge)
                    .chain()
                    .after(crate::input::InputMapSet),
            )
            .add_systems(FixedUpdate, resolve_use_buffer);
    }
}

/// Fold Fixed-tick buffered Use into the same `PlayerInput.interact` Peace hooks already read.
pub(crate) fn raise_buffered_use(mut input: ResMut<PlayerInput>, mut pulse: ResMut<SimUsePulse>) {
    if pulse.fire {
        input.interact = true;
        pulse.fire = false;
    }
}

pub(crate) fn arm_use_buffer_from_edge(
    input: Res<PlayerInput>,
    time: Res<Time>,
    mut buf: ResMut<UseBuffer>,
    nearby: Option<Res<NearbyMercyNode>>,
    depths: Option<Res<DepthsPeaceTend>>,
    epiphany: Option<Res<FirstHarvestEpiphany>>,
    wood: Option<Res<crate::wood_expedition::WoodHub>>,
    presence: Option<Res<crate::human_presence::SoftPresence>>,
    travel: Option<Res<crate::hex_travel::HexTravelState>>,
    realm: Option<Res<crate::living_practice_loop::SoftPlayerRealm>>,
) {
    if !input.interact {
        return;
    }
    let in_range = use_target_in_range(nearby.as_deref(), depths.as_deref(), epiphany.as_deref());
    let in_range = in_range
        || crate::wood_expedition::use_in_reach(
            wood.as_deref(),
            travel.as_ref().map(|s| s.current),
            realm.as_ref().and_then(|s| s.current),
            presence.as_ref().map(|p| p.position),
        );
    if in_range {
        // Immediate edge this Update — do not leave a buffer that double-fires next Fixed.
        buf.until = None;
        return;
    }
    let now = time.elapsed_secs_f64();
    buf.until = Some(now + USE_BUFFER_SECS);
}

fn resolve_use_buffer(
    time: Res<Time>,
    mut buf: ResMut<UseBuffer>,
    mut pulse: ResMut<SimUsePulse>,
    nearby: Option<Res<NearbyMercyNode>>,
    depths: Option<Res<DepthsPeaceTend>>,
    epiphany: Option<Res<FirstHarvestEpiphany>>,
    wood: Option<Res<crate::wood_expedition::WoodHub>>,
    presence: Option<Res<crate::human_presence::SoftPresence>>,
    travel: Option<Res<crate::hex_travel::HexTravelState>>,
    realm: Option<Res<crate::living_practice_loop::SoftPlayerRealm>>,
) {
    // Do not clear `pulse.fire` here — sticky until Update `raise_buffered_use`
    // consumes it (multi Fixed ticks in one frame must not drop the pulse).
    let Some(until) = buf.until else {
        return;
    };
    let now = time.elapsed_secs_f64();
    if now > until {
        buf.until = None;
        return;
    }
    let in_range = use_target_in_range(nearby.as_deref(), depths.as_deref(), epiphany.as_deref());
    let in_range = in_range
        || crate::wood_expedition::use_in_reach(
            wood.as_deref(),
            travel.as_ref().map(|s| s.current),
            realm.as_ref().and_then(|s| s.current),
            presence.as_ref().map(|p| p.position),
        );
    if !in_range {
        return;
    }
    pulse.fire = true;
    buf.until = None;
}

/// Any Peace Use claim that can accept a buffered tap.
pub fn use_target_in_range(
    nearby: Option<&NearbyMercyNode>,
    depths: Option<&DepthsPeaceTend>,
    epiphany: Option<&FirstHarvestEpiphany>,
) -> bool {
    if nearby.map(|n| n.in_range).unwrap_or(false) {
        return true;
    }
    if depths.map(|d| d.near).unwrap_or(false) {
        return true;
    }
    let Some(e) = epiphany else {
        return false;
    };
    e.threshold_near || e.wards_near || e.depths_near
}

/// True when this tick should treat Use as pressed (edge or buffer pulse).
pub fn use_should_fire(input: &PlayerInput, pulse: &SimUsePulse) -> bool {
    input.interact || pulse.fire
}

/// Pure: arm buffer timestamp from a press at `now`.
pub fn arm_use_at(now: f64) -> f64 {
    now + USE_BUFFER_SECS
}

/// Pure: buffered Use still live at `now`?
pub fn buffer_alive(until: f64, now: f64) -> bool {
    now <= until
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sim_tick_is_sixty() {
        assert!((SIM_HZ - 60.0).abs() < f64::EPSILON);
        let step = 1.0 / SIM_HZ;
        assert!((step - 1.0 / 60.0).abs() < 1e-9);
    }

    #[test]
    fn use_buffer_window_is_120ms() {
        assert!((USE_BUFFER_SECS - 0.120).abs() < 1e-9);
        let armed = arm_use_at(1.0);
        assert!(buffer_alive(armed, 1.0));
        assert!(buffer_alive(armed, 1.12));
        assert!(!buffer_alive(armed, 1.121));
    }

    #[test]
    fn use_should_fire_from_edge_or_pulse() {
        let mut input = PlayerInput::default();
        let mut pulse = SimUsePulse::default();
        assert!(!use_should_fire(&input, &pulse));
        input.interact = true;
        assert!(use_should_fire(&input, &pulse));
        input.interact = false;
        pulse.fire = true;
        assert!(use_should_fire(&input, &pulse));
    }

    // FEEL-MOVE-BUFFER-EDGE-TESTS-1: the Use-claim truth table, the pulse fold, arming and
    // clearing the 120 ms buffer, and the fixed-tick resolve (inclusive edge, sticky pulse), each
    // through the real system. Wood reach is left absent here (its own module owns it). Tests only.
    use bevy::ecs::system::RunSystemOnce;
    use std::time::Duration;

    #[derive(Clone, Copy, Default)]
    struct Near {
        node: bool,
        depths: bool,
        threshold: bool,
        wards: bool,
        depths_shelf: bool,
    }

    fn world_at(now: f64, near: Near, buf: Option<f64>, interact: bool, fire: bool) -> World {
        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_secs_f64(now));
        world.insert_resource(time);
        world.insert_resource(PlayerInput {
            interact,
            ..Default::default()
        });
        world.insert_resource(UseBuffer { until: buf });
        world.insert_resource(SimUsePulse { fire });
        world.insert_resource(NearbyMercyNode {
            in_range: near.node,
            ..Default::default()
        });
        world.insert_resource(DepthsPeaceTend {
            near: near.depths,
            ..Default::default()
        });
        world.insert_resource(FirstHarvestEpiphany {
            threshold_near: near.threshold,
            wards_near: near.wards,
            depths_near: near.depths_shelf,
            ..Default::default()
        });
        world
    }

    fn state(world: &World) -> (Option<f64>, bool, bool) {
        (
            world.resource::<UseBuffer>().until,
            world.resource::<SimUsePulse>().fire,
            world.resource::<PlayerInput>().interact,
        )
    }

    #[test]
    fn fmb1_use_claim_truth_table() {
        assert!(!use_target_in_range(None, None, None));
        let node = |in_range| NearbyMercyNode {
            in_range,
            ..Default::default()
        };
        let depths = |near| DepthsPeaceTend {
            near,
            ..Default::default()
        };
        assert!(use_target_in_range(Some(&node(true)), None, None));
        assert!(!use_target_in_range(
            Some(&node(false)),
            Some(&depths(false)),
            None
        ));
        assert!(use_target_in_range(
            Some(&node(false)),
            Some(&depths(true)),
            None
        ));
        let quiet = FirstHarvestEpiphany::default();
        assert!(!use_target_in_range(
            Some(&node(false)),
            Some(&depths(false)),
            Some(&quiet)
        ));
        for flag in 0..3 {
            let e = FirstHarvestEpiphany {
                threshold_near: flag == 0,
                wards_near: flag == 1,
                depths_near: flag == 2,
                ..Default::default()
            };
            assert!(
                use_target_in_range(None, None, Some(&e)),
                "epiphany flag {flag}"
            );
        }
    }

    #[test]
    fn fmb1_pulse_folds_into_interact_once() {
        let mut world = world_at(1.0, Near::default(), None, false, true);
        world.run_system_once(raise_buffered_use).unwrap();
        assert_eq!(
            state(&world),
            (None, false, true),
            "pulse raises interact and is consumed"
        );
        world.resource_mut::<PlayerInput>().interact = false;
        world.run_system_once(raise_buffered_use).unwrap();
        assert_eq!(
            state(&world),
            (None, false, false),
            "no second interact from a spent pulse"
        );
        let mut world = world_at(1.0, Near::default(), None, true, false);
        world.run_system_once(raise_buffered_use).unwrap();
        assert!(
            world.resource::<PlayerInput>().interact,
            "a live edge is never cleared here"
        );
    }

    #[test]
    fn fmb1_arm_buffers_out_of_range_and_clears_in_range() {
        // No press: the buffer is left exactly as it was.
        let mut world = world_at(2.0, Near::default(), Some(9.0), false, false);
        world.run_system_once(arm_use_buffer_from_edge).unwrap();
        assert_eq!(world.resource::<UseBuffer>().until, Some(9.0));
        // Press out of range: arm now + 120 ms (also replaces an older window).
        let mut world = world_at(2.0, Near::default(), Some(1.0), true, false);
        world.run_system_once(arm_use_buffer_from_edge).unwrap();
        let until = world.resource::<UseBuffer>().until.unwrap();
        assert!((until - (2.0 + USE_BUFFER_SECS)).abs() < 1e-9, "{until}");
        assert_eq!(
            until,
            arm_use_at(world.resource::<Time>().elapsed_secs_f64())
        );
        // Press in range (any claim): fire now, and drop any pending buffer so Fixed can't double-fire.
        for near in [
            Near {
                node: true,
                ..Default::default()
            },
            Near {
                depths: true,
                ..Default::default()
            },
            Near {
                wards: true,
                ..Default::default()
            },
        ] {
            let mut world = world_at(2.0, near, Some(2.05), true, false);
            world.run_system_once(arm_use_buffer_from_edge).unwrap();
            assert_eq!(state(&world), (None, false, true));
        }
    }

    #[test]
    fn fmb1_resolve_fires_once_in_window_and_expires_after_it() {
        let near = Near {
            node: true,
            ..Default::default()
        };
        // Nothing buffered: nothing happens even in range.
        let mut world = world_at(1.0, near, None, false, false);
        world.run_system_once(resolve_use_buffer).unwrap();
        assert_eq!(state(&world), (None, false, false));
        // In window and in range: one pulse, buffer spent.
        let mut world = world_at(1.0, near, Some(1.1), false, false);
        world.run_system_once(resolve_use_buffer).unwrap();
        assert_eq!(state(&world), (None, true, false));
        // The window edge itself is still live (matches `buffer_alive`).
        let mut world = world_at(1.5, near, Some(1.5), false, false);
        world.run_system_once(resolve_use_buffer).unwrap();
        assert_eq!(state(&world), (None, true, false));
        assert!(buffer_alive(1.5, 1.5));
        // Past the window: dropped without firing, even in range.
        let mut world = world_at(1.5, near, Some(1.49), false, false);
        world.run_system_once(resolve_use_buffer).unwrap();
        assert_eq!(state(&world), (None, false, false));
        // In window but out of range: keep waiting.
        let mut world = world_at(1.0, Near::default(), Some(1.1), false, false);
        world.run_system_once(resolve_use_buffer).unwrap();
        assert_eq!(state(&world), (Some(1.1), false, false));
    }

    #[test]
    fn fmb1_resolve_never_clears_a_waiting_pulse() {
        // Several fixed ticks in one frame: a pulse raised earlier stays until Update reads it.
        for (buf, near) in [
            (None, Near::default()),
            (Some(0.5), Near::default()),
            (Some(5.0), Near::default()),
        ] {
            let mut world = world_at(1.0, near, buf, false, true);
            world.run_system_once(resolve_use_buffer).unwrap();
            assert!(world.resource::<SimUsePulse>().fire, "buf {buf:?}");
        }
    }

    #[test]
    fn fmb1_press_then_walk_into_range_fires_exactly_once() {
        let mut world = world_at(1.0, Near::default(), None, true, false);
        world.run_system_once(arm_use_buffer_from_edge).unwrap();
        assert!(world.resource::<UseBuffer>().until.is_some());
        world.resource_mut::<PlayerInput>().interact = false;
        // Two fixed ticks later the node is in reach.
        world
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs_f64(2.0 / SIM_HZ));
        world.resource_mut::<NearbyMercyNode>().in_range = true;
        world.run_system_once(resolve_use_buffer).unwrap();
        world.run_system_once(resolve_use_buffer).unwrap();
        assert_eq!(state(&world), (None, true, false));
        world.run_system_once(raise_buffered_use).unwrap();
        assert_eq!(state(&world), (None, false, true));
        world.resource_mut::<PlayerInput>().interact = false;
        world.run_system_once(resolve_use_buffer).unwrap();
        world.run_system_once(raise_buffered_use).unwrap();
        assert_eq!(state(&world), (None, false, false), "one press, one Use");
    }

    #[test]
    fn fmb1_plugin_sets_the_sixty_hertz_fixed_step_and_empty_buffers() {
        let mut app = App::new();
        app.add_plugins(FeelMovePlugin);
        let step = app.world().resource::<Time<Fixed>>().timestep();
        assert_eq!(step, Duration::from_secs_f64(1.0 / 60.0));
        assert_eq!(
            *app.world().resource::<UseBuffer>(),
            UseBuffer { until: None }
        );
        assert_eq!(
            *app.world().resource::<SimUsePulse>(),
            SimUsePulse { fire: false }
        );
    }

    // FEEL-MOVE-WOOD-REACH-TESTS-1: the wood claim (`wood_expedition::use_in_reach`) at both the
    // arming and the resolving site, with a real hub tuned live, depleted or unbooted. Tests only.
    use crate::wood_expedition::tests::{open_hub, tune_hub};
    use crate::wood_expedition::WoodHub;

    struct Wood {
        live: bool,
        depleted: bool,
        place: shared::hex_travel::PlaceId,
        realm: Option<u8>,
        at: Option<Vec2>,
    }

    fn site() -> Vec2 {
        crate::wood_expedition::first_passing_site().expect("a passing wood site")
    }

    fn in_reach() -> Wood {
        Wood {
            live: true,
            depleted: false,
            place: shared::hex_travel::PlaceId::Sanctuary,
            realm: Some(0),
            at: Some(site()),
        }
    }

    fn with_wood(world: &mut World, wood: Wood) {
        let mut hub = open_hub();
        tune_hub(&mut hub, wood.live, false, false, wood.depleted);
        world.insert_resource(hub);
        world.insert_resource(crate::hex_travel::HexTravelState {
            current: wood.place,
        });
        world.insert_resource(crate::living_practice_loop::SoftPlayerRealm {
            current: wood.realm,
        });
        if let Some(at) = wood.at {
            world.insert_resource(crate::human_presence::SoftPresence {
                position: Vec3::new(at.x, 0.9, at.y),
                ..Default::default()
            });
        }
    }

    fn done(mut world: World) {
        world.resource_mut::<WoodHub>().shutdown();
    }

    fn arm_with(wood: Wood) -> Option<f64> {
        let mut world = world_at(2.0, Near::default(), Some(0.5), true, false);
        with_wood(&mut world, wood);
        world.run_system_once(arm_use_buffer_from_edge).unwrap();
        let until = world.resource::<UseBuffer>().until;
        done(world);
        until
    }

    #[test]
    fn fmw1_press_beside_a_standing_trunk_fires_now_and_leaves_no_buffer() {
        assert_eq!(
            arm_with(in_reach()),
            None,
            "wood in reach is an in-range claim"
        );
        let off = |w: Wood| arm_with(w).map(|u| (u - (2.0 + USE_BUFFER_SECS)).abs() < 1e-9);
        assert_eq!(
            off(Wood {
                at: Some(site() + Vec2::X),
                ..in_reach()
            }),
            Some(true),
            "a metre off: buffer"
        );
        assert_eq!(
            off(Wood {
                place: shared::hex_travel::PlaceId::Heartwood,
                ..in_reach()
            }),
            Some(true),
            "wood only lives in Sanctuary"
        );
        assert_eq!(
            off(Wood {
                realm: Some(2),
                ..in_reach()
            }),
            Some(true),
            "no vegetation, no wood"
        );
        assert_eq!(
            off(Wood {
                live: false,
                ..in_reach()
            }),
            Some(true),
            "unbooted hub"
        );
        assert_eq!(
            off(Wood {
                depleted: true,
                ..in_reach()
            }),
            Some(true),
            "felled trunk"
        );
        assert_eq!(
            off(Wood {
                at: None,
                ..in_reach()
            }),
            Some(true),
            "no presence"
        );
    }

    #[test]
    fn fmw1_buffered_press_resolves_when_the_trunk_comes_into_reach() {
        // Out of reach: the window keeps waiting.
        let mut world = world_at(1.0, Near::default(), Some(1.1), false, false);
        with_wood(
            &mut world,
            Wood {
                at: Some(site() + Vec2::X),
                ..in_reach()
            },
        );
        world.run_system_once(resolve_use_buffer).unwrap();
        assert_eq!(state(&world), (Some(1.1), false, false));
        // Step to the trunk inside the window: one pulse, buffer spent.
        let s = site();
        world
            .resource_mut::<crate::human_presence::SoftPresence>()
            .position = Vec3::new(s.x, 0.9, s.y);
        world.run_system_once(resolve_use_buffer).unwrap();
        assert_eq!(state(&world), (None, true, false));
        done(world);
        // Each gate on the wood claim keeps the buffer waiting instead of firing.
        for (tag, wood) in [
            (
                "heartwood",
                Wood {
                    place: shared::hex_travel::PlaceId::Heartwood,
                    ..in_reach()
                },
            ),
            (
                "realm 2",
                Wood {
                    realm: Some(2),
                    ..in_reach()
                },
            ),
            (
                "unbooted",
                Wood {
                    live: false,
                    ..in_reach()
                },
            ),
            (
                "felled",
                Wood {
                    depleted: true,
                    ..in_reach()
                },
            ),
            (
                "no presence",
                Wood {
                    at: None,
                    ..in_reach()
                },
            ),
        ] {
            let mut world = world_at(1.0, Near::default(), Some(1.1), false, false);
            with_wood(&mut world, wood);
            world.run_system_once(resolve_use_buffer).unwrap();
            assert_eq!(state(&world), (Some(1.1), false, false), "{tag}");
            done(world);
        }
        // Past the window the trunk does not revive a stale press.
        let mut world = world_at(1.5, Near::default(), Some(1.4), false, false);
        with_wood(&mut world, in_reach());
        world.run_system_once(resolve_use_buffer).unwrap();
        assert_eq!(state(&world), (None, false, false));
        done(world);
    }
}
