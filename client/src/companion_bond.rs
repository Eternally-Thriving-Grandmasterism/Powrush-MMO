/*!
 * Companion Bond — v22.9.0
 *
 * ARK ride, without the club. Tend raises trust. Take lowers it.
 * When trust is enough and you are not harvesting, E mounts.
 *
 * CARD FLESH-COMPANION-LINE — the existing mount and feet lines may name
 * the Place (`HexTravelState::chip_name` / `PlaceId::chip_name`). Absent
 * travel keeps each bare line. No pet HUD. No XP. No new widget.
 * Peak memory, cited: walked · tended · week was the bill · yard remembered.
 *
 * Contact: info@Rathor.ai | Yoi ⚡
 */

use bevy::prelude::*;

use crate::human_presence::SoftPresence;
use crate::input::PlayerInput;
use crate::living_practice_loop::SoftPlayerRealm;
use crate::mercy_harvest_nodes::NearbyMercyNode;
use crate::soft_play_bindings;
use crate::world_answer::{AnswerKind, WorldAnswer};

const FOLLOW_TRUST: f32 = 0.32;
const MOUNT_TRUST: f32 = 0.55;
const MOUNT_REACH: f32 = 2.15;

/// Existing dismount line. Absent travel keeps this byte for byte.
const FEET_LINE: &str = "feet on the ground";
/// Existing mount line. Absent travel keeps this byte for byte.
const RIDE_LINE: &str = "companion offered a ride";

/// CARD FLESH-COMPANION-LINE — `{place} · {bare}` when a chip is present.
/// `None` returns `bare` unchanged. One string. No second widget.
fn companion_bond_line(bare: &str, place: Option<&str>) -> String {
    match place {
        Some(place) => format!("{place} · {bare}"),
        None => bare.to_string(),
    }
}

#[derive(Resource, Debug)]
pub struct CompanionBond {
    pub trust: f32,
    pub mounted: bool,
    pub nearby: bool,
}

impl Default for CompanionBond {
    fn default() -> Self {
        Self {
            trust: 0.18,
            mounted: false,
            nearby: false,
        }
    }
}

pub struct CompanionBondPlugin;

impl Plugin for CompanionBondPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CompanionBond>()
            .add_systems(
                Update,
                (
                    note_care,
                    follow_or_wait,
                    try_mount.after(crate::wood_expedition::claim_wood_press),
                )
                    .chain(),
            );
    }
}

fn note_care(answer: Res<WorldAnswer>, mut bond: ResMut<CompanionBond>) {
    if !answer.is_changed() || answer.kind == AnswerKind::Idle {
        return;
    }
    match answer.kind {
        AnswerKind::Tend | AnswerKind::Flow => {
            bond.trust = (bond.trust + 0.10).min(1.0);
        }
        AnswerKind::Take => {
            bond.trust = (bond.trust - 0.07).max(0.0);
            if bond.trust < MOUNT_TRUST {
                bond.mounted = false;
            }
        }
        _ => {}
    }
}

fn follow_or_wait(
    presence: Res<SoftPresence>,
    realm: Res<SoftPlayerRealm>,
    mut bond: ResMut<CompanionBond>,
    time: Res<Time>,
    mut deer: Query<(&Name, &mut Transform)>,
    settings: Option<Res<crate::local_settings::LocalSettingsState>>,
) {
    let id = realm.current.unwrap_or(0);
    if !matches!(id, 0 | 2) {
        bond.mounted = false;
        bond.nearby = false;
        return;
    }
    let dt = time.delta_secs();
    let player = presence.position;
    for (name, mut tf) in &mut deer {
        if name.as_str() != "ResonantDeer" {
            continue;
        }
        let d = tf.translation.distance(player);
        bond.nearby = d <= MOUNT_REACH;
        if bond.mounted {
            let seat = player + Vec3::new(0.0, 0.15, 0.0);
            tf.translation = tf.translation.lerp(seat, (8.0 * dt).min(1.0));
            continue;
        }
        if bond.trust < FOLLOW_TRUST {
            continue;
        }
        let mut want = player + Vec3::new(1.1, 0.0, 1.0);
        want.y = 0.55;
        if d > 2.4 {
            tf.translation = tf.translation.lerp(want, (1.8 * dt).min(1.0));
        }
        tf.translation.y = crate::living_ecology::DEER_STAND_Y + crate::terrain::ground_offset(tf.translation.x, tf.translation.z, crate::terrain::live_plan(settings.as_deref()), realm.current);
    }
}

pub(crate) fn try_mount(
    keyboard: Res<ButtonInput<KeyCode>>,
    input: Res<PlayerInput>,
    (nearby_node, epi): (Res<NearbyMercyNode>, Option<Res<crate::first_harvest_epiphany::FirstHarvestEpiphany>>),
    travel: Option<Res<crate::hex_travel::HexTravelState>>,
    claim: Option<Res<crate::wood_expedition::WoodClaim>>,
    mut bond: ResMut<CompanionBond>,
    ctx: (Option<Res<crate::title_screen::LaunchDoor>>, Option<Res<crate::title_screen::HouseLabel>>, Option<Res<crate::licences_screen::LicencesScreen>>, Option<Res<crate::hex_travel::PlacesPlate>>),
) {
    if nearby_node.in_range {
        return;
    }
    // FIND-PICKUP-1: a find gem that owns E takes this press; the deer neither mounts nor drops off.
    // HUNT-SKIN-1: so does a body or scrap that owns E.
    if epi.is_some_and(|e| e.find_claims_e || e.hunt_claims_e) {
        return;
    }
    let press = !crate::title_screen::keys_captured(ctx.0.as_deref(), ctx.1.as_deref(), ctx.2.as_deref(), ctx.3.as_deref()) && (keyboard.just_pressed(soft_play_bindings::INTERACT) || input.interact);
    if !press {
        return;
    }
    if claim.is_some_and(|c| c.blocks()) {
        return;
    }
    let place = travel.as_ref().map(|state| state.chip_name());
    if bond.mounted {
        bond.mounted = false;
        let line = companion_bond_line(FEET_LINE, place);
        info!(target: "powrush::companion", "{line}");
        return;
    }
    if bond.trust >= MOUNT_TRUST && bond.nearby {
        bond.mounted = true;
        let line = companion_bond_line(RIDE_LINE, place);
        info!(target: "powrush::companion", trust = bond.trust, "{line}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::hex_travel::PlaceId;

    /// CARD FLESH-COMPANION-LINE — Place prefixes the bond line; no travel keeps it exact.
    #[test]
    fn flesh_companion_line_names_chip_or_keeps_bare_line() {
        assert_eq!(companion_bond_line(RIDE_LINE, None), RIDE_LINE);
        assert_eq!(companion_bond_line(FEET_LINE, None), FEET_LINE);
        assert_eq!(companion_bond_line(RIDE_LINE, None), "companion offered a ride");
        assert_eq!(companion_bond_line(FEET_LINE, None), "feet on the ground");

        let cases = [
            (PlaceId::Sanctuary, "Sanctuary Prime"),
            (PlaceId::Heartwood, "Heartwood"),
            (PlaceId::Depths, "Depths"),
        ];
        for (id, name) in cases {
            assert_eq!(id.chip_name(), name);
            let travel = crate::hex_travel::HexTravelState { current: id };
            assert_eq!(travel.chip_name(), id.chip_name());
            assert_eq!(
                companion_bond_line(RIDE_LINE, Some(travel.chip_name())),
                format!("{name} · companion offered a ride")
            );
            assert_eq!(
                companion_bond_line(FEET_LINE, Some(id.chip_name())),
                format!("{name} · feet on the ground")
            );
        }

        for sample in [
            companion_bond_line(RIDE_LINE, Some(PlaceId::Heartwood.chip_name())),
            companion_bond_line(FEET_LINE, Some(PlaceId::Depths.chip_name())),
            companion_bond_line(RIDE_LINE, None),
        ] {
            let low = sample.to_lowercase();
            assert!(!low.contains("gold"), "{sample}");
            assert!(!low.contains("market"), "{sample}");
            assert!(!low.contains("xp"), "{sample}");
            assert!(!low.contains("hud"), "{sample}");
            assert!(!low.contains("widget"), "{sample}");
            assert!(!sample.contains("Threshold"), "{sample}");
        }
    }

    #[test]
    fn absent_wood_claim_keeps_legacy_mount_and_held_claim_blocks() {
        use crate::input::PlayerInput;
        use crate::living_practice_loop::SoftPlayerRealm;
        use crate::wood_expedition::WoodClaim;

        fn bond_app(claim: bool) -> App {
            let mut app = App::new();
            app.add_plugins(bevy::MinimalPlugins)
                .init_resource::<CompanionBond>()
                .init_resource::<NearbyMercyNode>()
                .init_resource::<PlayerInput>()
                .init_resource::<SoftPlayerRealm>()
                .init_resource::<crate::human_presence::SoftPresence>()
                .init_resource::<WorldAnswer>()
                .init_resource::<ButtonInput<KeyCode>>()
                .add_plugins(CompanionBondPlugin);
            if claim {
                app.init_resource::<WoodClaim>();
            }
            let here = Vec3::new(0.0, 0.9, 0.0);
            app.world_mut()
                .resource_mut::<crate::human_presence::SoftPresence>()
                .position = here;
            app.world_mut().resource_mut::<SoftPlayerRealm>().current = Some(0);
            app.world_mut().spawn((
                Name::new("ResonantDeer"),
                Transform::from_translation(here + Vec3::new(0.4, 0.55, 0.4)),
            ));
            {
                let mut bond = app.world_mut().resource_mut::<CompanionBond>();
                bond.trust = 0.6;
                bond.nearby = true;
            }
            app
        }

        fn tap(app: &mut App) {
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(soft_play_bindings::INTERACT);
            app.world_mut().resource_mut::<PlayerInput>().interact = true;
            app.update();
        }

        let mut legacy = bond_app(false);
        tap(&mut legacy);
        assert!(
            legacy.world().resource::<CompanionBond>().mounted,
            "absent claim should still mount"
        );
        tap(&mut legacy);
        assert!(
            !legacy.world().resource::<CompanionBond>().mounted,
            "absent claim should still dismount"
        );

        let mut held = bond_app(true);
        held.world_mut().resource_mut::<WoodClaim>().set_held(true);
        let mounted_before = held.world().resource::<CompanionBond>().mounted;
        tap(&mut held);
        assert_eq!(
            held.world().resource::<CompanionBond>().mounted,
            mounted_before,
            "held wood claim should block mount toggle"
        );
        held.world_mut().resource_mut::<CompanionBond>().mounted = true;
        tap(&mut held);
        assert!(
            held.world().resource::<CompanionBond>().mounted,
            "held wood claim should block dismount"
        );
    }

    fn gs_deer(player: Vec3, deer: Vec3) -> App {
        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins).init_resource::<CompanionBond>().init_resource::<NearbyMercyNode>().init_resource::<PlayerInput>().init_resource::<SoftPlayerRealm>().init_resource::<crate::human_presence::SoftPresence>().init_resource::<WorldAnswer>().init_resource::<ButtonInput<KeyCode>>().insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(16))).add_plugins(CompanionBondPlugin);
        app.finish(); app.cleanup(); crate::test_env::single_thread(&mut app);
        app.world_mut().resource_mut::<crate::human_presence::SoftPresence>().position = player;
        app.world_mut().resource_mut::<SoftPlayerRealm>().current = Some(0);
        app.world_mut().spawn((Name::new("ResonantDeer"), Transform::from_translation(deer)));
        { let mut b = app.world_mut().resource_mut::<CompanionBond>(); b.trust = 0.6; b.mounted = false; }; app
    }
    fn gs_feet(app: &mut App, plan: crate::terrain::TerrainPlan) -> (Vec3, Vec3) {
        app.update();
        let deer = app.world_mut().query::<(&Name, &Transform)>().iter(app.world()).find(|(n, _)| n.as_str() == "ResonantDeer").unwrap().1.translation;
        let player = app.world().resource::<crate::human_presence::SoftPresence>().position;
        if crate::terrain::seat_clear(deer.x, deer.z, 0.16) { let tread = crate::terrain::tread_y_mesh(deer.x, deer.z, plan); assert!((deer.y - 0.435 - tread).abs() <= 0.03, "deer {deer:?} tread {tread}"); }
        (deer, player)
    }
    #[test]
    fn ground_snap_1_deer_follows_onto_shelf_one_with_feet_on_tread() {
        use crate::terrain::{shelf_offset, terrain_plan}; use shared::local_settings::GraphicsPreset;
        let plan = terrain_plan(GraphicsPreset::Medium);
        let mut app = gs_deer(Vec3::new(45.0, 0.90 + shelf_offset(45.0, 0.0), 0.0), Vec3::new(44.0, 0.55, -3.0));
        let (deer, at) = (0..300).fold((Vec3::ZERO, Vec3::ZERO), |_, _| gs_feet(&mut app, plan));
        assert!(deer.distance(at) <= 2.4, "deer {deer:?} player {at:?}");
    }
    #[test]
    fn ground_snap_1_deer_follow_court_edge_and_shelf_two_points() {
        use crate::terrain::{shelf_offset, terrain_plan}; use shared::local_settings::GraphicsPreset;
        let plan = terrain_plan(GraphicsPreset::Medium);
        for (x, z) in [(40.0_f32, 0.0_f32), (90.0, 0.0)] {
            let mut app = gs_deer(Vec3::new(x, 0.90 + shelf_offset(x, z), z), Vec3::new(x, 0.55, z - 3.0));
            let (deer, at) = (0..300).fold((Vec3::ZERO, Vec3::ZERO), |_, _| gs_feet(&mut app, plan));
            assert!(deer.distance(at) <= 2.4, "({x},{z}) deer {deer:?} player {at:?}");
        }
    }

    /// GROUND-SNAP-2 F7 — the follow snap puts the deer on the drawn tread of the live plan.
    #[test]
    fn ground_snap_2_companion_follow_uses_drawn_tread() {
        use shared::local_settings::GraphicsPreset;
        let t = std::f32::consts::PI / 8.0;
        let at = Vec3::new(40.0 * t.cos(), 0.55, 40.0 * t.sin());
        let mut app = gs_deer(at + Vec3::new(1.0, 0.0, 0.0), at);
        let mut inner = shared::local_settings::LocalSettings::default();
        inner.set_graphics_preset(GraphicsPreset::Mobile);
        app.insert_resource(crate::local_settings::LocalSettingsState { inner, dirty: false });
        app.update();
        let deer = app.world_mut().query::<(&Name, &Transform)>().iter(app.world()).find(|(n, _)| n.as_str() == "ResonantDeer").unwrap().1.translation;
        assert!((deer.xz() - at.xz()).length() < 1e-4, "no lerp inside 2.4: {deer:?}");
        assert!((deer.y - (crate::living_ecology::DEER_STAND_Y - 1.38)).abs() <= 0.01, "deer y {}", deer.y);
    }

    /// GS-2 banked F7 case (ACCEPT-SHIP 7163419514) — beyond 2.4 m the follow lerps first, then snaps onto the drawn tread where the deer now is.
    #[test]
    fn ground_snap_2_companion_follow_beyond_reach_snaps_after_lerp() {
        use shared::local_settings::GraphicsPreset;
        let t = std::f32::consts::PI / 8.0;
        let at = Vec3::new(40.0 * t.cos(), 0.55, 40.0 * t.sin());
        let player = at + Vec3::new(-t.sin(), 0.0, t.cos()) * 3.0;
        let mut app = gs_deer(player, at);
        let mut inner = shared::local_settings::LocalSettings::default();
        inner.set_graphics_preset(GraphicsPreset::Mobile);
        app.insert_resource(crate::local_settings::LocalSettingsState { inner, dirty: false });
        for _ in 0..3 { app.update(); }
        let deer = app.world_mut().query::<(&Name, &Transform)>().iter(app.world()).find(|(n, _)| n.as_str() == "ResonantDeer").unwrap().1.translation;
        assert!((deer.xz() - at.xz()).length() > 0.05, "no lerp beyond 2.4: {deer:?}");
        let want = crate::living_ecology::DEER_STAND_Y + crate::terrain::ground_offset(deer.x, deer.z, crate::terrain::terrain_plan(GraphicsPreset::Mobile), Some(0));
        assert!((want - (crate::living_ecology::DEER_STAND_Y - 1.38)).abs() <= 0.01 && (deer.y - want).abs() <= 1e-3, "deer y {} want {want}", deer.y);
    }

    /// GROUND-SNAP-4 H5a — in Heartwood (no terrace drawn) the follow snap keeps the deer on the plate.
    #[test]
    fn ground_snap_4_companion_follows_flat_in_heartwood() {
        let t = std::f32::consts::PI / 8.0;
        let at = Vec3::new(40.0 * t.cos(), 0.55, 40.0 * t.sin());
        let mut app = gs_deer(at + Vec3::new(1.0, 0.0, 0.0), at);
        app.world_mut().resource_mut::<SoftPlayerRealm>().current = Some(2);
        let mut inner = shared::local_settings::LocalSettings::default();
        inner.set_graphics_preset(shared::local_settings::GraphicsPreset::Mobile);
        app.insert_resource(crate::local_settings::LocalSettingsState { inner, dirty: false });
        app.update();
        let deer = app.world_mut().query::<(&Name, &Transform)>().iter(app.world()).find(|(n, _)| n.as_str() == "ResonantDeer").unwrap().1.translation;
        assert!((deer.y - crate::living_ecology::DEER_STAND_Y).abs() <= 1e-4, "deer y {}", deer.y);
    }

    // COMPANION-BOND-EDGE-TESTS-1
    use bevy::ecs::system::RunSystemOnce;
    use std::time::Duration;

    const CB1_DEER: &str = "ResonantDeer";

    fn cb1_answer_world(kind: AnswerKind, trust: f32, mounted: bool) -> World {
        let mut world = World::new();
        world.insert_resource(WorldAnswer {
            kind,
            ..Default::default()
        });
        world.insert_resource(CompanionBond {
            trust,
            mounted,
            nearby: false,
        });
        world
    }

    fn cb1_care(kind: AnswerKind, trust: f32, mounted: bool) -> (f32, bool) {
        let mut world = cb1_answer_world(kind, trust, mounted);
        world.run_system_once(note_care).unwrap();
        let bond = world.resource::<CompanionBond>();
        (bond.trust, bond.mounted)
    }

    #[test]
    fn cb1_a_new_bond_neither_follows_nor_lets_you_mount_until_cared_for() {
        let bond = CompanionBond::default();
        assert!(
            bond.trust > 0.0 && bond.trust < FOLLOW_TRUST,
            "a new bond does not follow yet"
        );
        assert!(!bond.mounted && !bond.nearby);
        assert!(FOLLOW_TRUST < MOUNT_TRUST && MOUNT_TRUST < 1.0);
        assert!(MOUNT_REACH > 0.0);
    }

    #[test]
    fn cb1_idle_and_reserve_answers_leave_the_bond_alone() {
        for kind in [AnswerKind::Idle, AnswerKind::Reserve] {
            assert_eq!(cb1_care(kind, 0.6, true), (0.6, true), "{kind:?}");
        }
    }

    #[test]
    fn cb1_tend_and_flow_raise_trust_by_the_same_step_and_cap_at_one() {
        let (tend, _) = cb1_care(AnswerKind::Tend, 0.30, false);
        let (flow, _) = cb1_care(AnswerKind::Flow, 0.30, false);
        assert_eq!(tend, flow, "Tend and Flow are the same care");
        assert!(
            tend > 0.30 && tend - 0.30 < 0.25,
            "a step up, not a leap: {tend}"
        );
        for kind in [AnswerKind::Tend, AnswerKind::Flow] {
            assert_eq!(cb1_care(kind, 0.99, false).0, 1.0, "{kind:?} caps at 1.0");
            assert_eq!(cb1_care(kind, 1.0, false).0, 1.0, "{kind:?} stays at 1.0");
        }
    }

    #[test]
    fn cb1_care_never_dismounts_a_rider() {
        for kind in [AnswerKind::Tend, AnswerKind::Flow] {
            assert!(cb1_care(kind, 0.7, true).1, "{kind:?}");
        }
    }

    #[test]
    fn cb1_take_lowers_trust_and_floors_at_zero() {
        let (after, _) = cb1_care(AnswerKind::Take, 0.9, false);
        assert!(
            after < 0.9 && 0.9 - after < 0.25,
            "a step down, not a drop: {after}"
        );
        assert_eq!(
            cb1_care(AnswerKind::Take, 0.01, false).0,
            0.0,
            "floors at 0.0"
        );
        assert_eq!(cb1_care(AnswerKind::Take, 0.0, false).0, 0.0);
    }

    #[test]
    fn cb1_a_take_that_drops_trust_below_mount_trust_dismounts_but_a_small_one_does_not() {
        let (trust, mounted) = cb1_care(AnswerKind::Take, MOUNT_TRUST, true);
        assert!(trust < MOUNT_TRUST);
        assert!(
            !mounted,
            "trust fell under the mount line, so the rider is set down"
        );
        let (trust, mounted) = cb1_care(AnswerKind::Take, 0.95, true);
        assert!(trust >= MOUNT_TRUST);
        assert!(mounted, "still trusted enough, so still mounted");
        assert!(
            !cb1_care(AnswerKind::Take, 0.0, true).1,
            "zero trust never rides"
        );
    }

    #[test]
    fn cb1_one_tend_outweighs_one_take() {
        let (up, _) = cb1_care(AnswerKind::Tend, 0.5, false);
        let (net, _) = cb1_care(AnswerKind::Take, up, false);
        assert!(net > 0.5, "tend then take still nets up: {net}");
    }

    #[test]
    fn cb1_an_unchanged_answer_is_applied_once_not_every_frame() {
        let mut world = cb1_answer_world(AnswerKind::Tend, 0.30, false);
        let mut schedule = Schedule::default();
        schedule.add_systems(note_care);
        schedule.run(&mut world);
        let once = world.resource::<CompanionBond>().trust;
        assert!(once > 0.30);
        schedule.run(&mut world);
        schedule.run(&mut world);
        assert_eq!(
            world.resource::<CompanionBond>().trust,
            once,
            "no change, no second step"
        );
        world.resource_mut::<WorldAnswer>().kind = AnswerKind::Tend;
        schedule.run(&mut world);
        assert!(
            world.resource::<CompanionBond>().trust > once,
            "a fresh write counts again"
        );
    }

    fn cb1_follow_world(realm: Option<u8>, trust: f32, mounted: bool, dt_secs: u64) -> World {
        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_secs(dt_secs));
        world.insert_resource(time);
        world.insert_resource(crate::human_presence::SoftPresence {
            position: Vec3::new(10.0, 0.9, 10.0),
            ..Default::default()
        });
        world.insert_resource(SoftPlayerRealm { current: realm });
        world.insert_resource(CompanionBond {
            trust,
            mounted,
            nearby: false,
        });
        world
    }

    fn cb1_deer_at(world: &mut World, at: Vec3) -> Entity {
        world
            .spawn((Name::new(CB1_DEER), Transform::from_translation(at)))
            .id()
    }

    fn cb1_at(world: &World, e: Entity) -> Vec3 {
        world.get::<Transform>(e).unwrap().translation
    }

    #[test]
    fn cb1_outside_the_sanctuary_and_the_second_realm_the_bond_lets_go() {
        for realm in [Some(1), Some(3), Some(7)] {
            let mut world = cb1_follow_world(realm, 0.9, true, 1);
            world.resource_mut::<CompanionBond>().nearby = true;
            let deer = cb1_deer_at(&mut world, Vec3::new(10.5, 0.7, 10.5));
            world.run_system_once(follow_or_wait).unwrap();
            let bond = world.resource::<CompanionBond>();
            assert!(!bond.mounted && !bond.nearby, "realm {realm:?}");
            assert_eq!(
                cb1_at(&world, deer),
                Vec3::new(10.5, 0.7, 10.5),
                "the deer is not moved"
            );
        }
        for realm in [None, Some(0), Some(2)] {
            let mut world = cb1_follow_world(realm, 0.9, false, 1);
            cb1_deer_at(&mut world, Vec3::new(10.5, 0.7, 10.5));
            world.run_system_once(follow_or_wait).unwrap();
            assert!(
                world.resource::<CompanionBond>().nearby,
                "realm {realm:?} still runs"
            );
        }
    }

    #[test]
    fn cb1_nearby_is_true_up_to_mount_reach_and_false_beyond() {
        for (gap, want) in [
            (0.0, true),
            (MOUNT_REACH - 0.05, true),
            (MOUNT_REACH + 0.05, false),
        ] {
            let mut world = cb1_follow_world(Some(2), 0.1, false, 0);
            cb1_deer_at(&mut world, Vec3::new(10.0 + gap, 0.9, 10.0));
            world.run_system_once(follow_or_wait).unwrap();
            assert_eq!(world.resource::<CompanionBond>().nearby, want, "gap {gap}");
        }
    }

    #[test]
    fn cb1_only_the_resonant_deer_is_moved() {
        let mut world = cb1_follow_world(Some(2), 0.9, false, 1);
        let other = world
            .spawn((Name::new("Wolf"), Transform::from_xyz(30.0, 0.5, 30.0)))
            .id();
        let unnamed = world.spawn(Transform::from_xyz(-30.0, 0.5, 30.0));
        let unnamed = unnamed.id();
        world.run_system_once(follow_or_wait).unwrap();
        assert_eq!(cb1_at(&world, other), Vec3::new(30.0, 0.5, 30.0));
        assert_eq!(
            world.get::<Transform>(unnamed).unwrap().translation,
            Vec3::new(-30.0, 0.5, 30.0)
        );
        assert!(
            !world.resource::<CompanionBond>().nearby,
            "no deer, never nearby"
        );
    }

    #[test]
    fn cb1_a_deer_below_follow_trust_stays_put() {
        let mut world = cb1_follow_world(Some(2), FOLLOW_TRUST - 0.01, false, 1);
        let deer = cb1_deer_at(&mut world, Vec3::new(30.0, 0.3, 30.0));
        world.run_system_once(follow_or_wait).unwrap();
        assert_eq!(
            cb1_at(&world, deer),
            Vec3::new(30.0, 0.3, 30.0),
            "no follow, no snap"
        );
    }

    #[test]
    fn cb1_a_trusting_deer_far_off_walks_to_the_player_side_and_a_close_one_holds() {
        let mut world = cb1_follow_world(Some(2), FOLLOW_TRUST, false, 1);
        let far = cb1_deer_at(&mut world, Vec3::new(30.0, 0.3, 30.0));
        world.run_system_once(follow_or_wait).unwrap();
        let at = cb1_at(&world, far);
        assert!(
            (at.x - 11.1).abs() < 1e-4 && (at.z - 11.0).abs() < 1e-4,
            "a full-second lerp lands beside the player: {at:?}"
        );
        assert!(
            (at.y - crate::living_ecology::DEER_STAND_Y).abs() < 1e-5,
            "standing height off the terrace"
        );
        let mut world = cb1_follow_world(Some(2), 0.9, false, 1);
        let close = cb1_deer_at(&mut world, Vec3::new(11.0, 0.3, 10.0));
        world.run_system_once(follow_or_wait).unwrap();
        let at = cb1_at(&world, close);
        assert_eq!(
            (at.x, at.z),
            (11.0, 10.0),
            "within 2.4 it stays where it is"
        );
        assert!((at.y - crate::living_ecology::DEER_STAND_Y).abs() < 1e-5);
    }

    #[test]
    fn cb1_a_mounted_deer_is_carried_to_the_seat_under_the_player() {
        let mut world = cb1_follow_world(Some(2), 0.9, true, 1);
        let deer = cb1_deer_at(&mut world, Vec3::new(10.5, 0.2, 10.5));
        world.run_system_once(follow_or_wait).unwrap();
        assert!(
            cb1_at(&world, deer).abs_diff_eq(Vec3::new(10.0, 1.05, 10.0), 1e-4),
            "seat is the player plus 0.15 up"
        );
        assert!(
            world.resource::<CompanionBond>().mounted,
            "following never dismounts"
        );
        let mut half = cb1_follow_world(Some(2), 0.9, true, 0);
        let still = cb1_deer_at(&mut half, Vec3::new(10.5, 0.2, 10.5));
        half.run_system_once(follow_or_wait).unwrap();
        assert_eq!(
            cb1_at(&half, still),
            Vec3::new(10.5, 0.2, 10.5),
            "no time, no motion"
        );
    }

    fn cb1_mount_world(trust: f32, nearby: bool, mounted: bool) -> World {
        let mut world = World::new();
        world.insert_resource(ButtonInput::<KeyCode>::default());
        world.insert_resource(PlayerInput::default());
        world.insert_resource(NearbyMercyNode::default());
        world.insert_resource(CompanionBond {
            trust,
            mounted,
            nearby,
        });
        world
    }

    fn cb1_e(world: &mut World) {
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(soft_play_bindings::INTERACT);
    }

    fn cb1_try(world: &mut World) -> (bool, bool) {
        world.run_system_once(try_mount).unwrap();
        let bond = world.resource::<CompanionBond>();
        (bond.mounted, bond.nearby)
    }

    #[test]
    fn cb1_no_press_no_change() {
        for mounted in [false, true] {
            let mut world = cb1_mount_world(0.9, true, mounted);
            assert_eq!(cb1_try(&mut world).0, mounted);
        }
    }

    #[test]
    fn cb1_the_use_key_or_the_use_flag_each_mount_a_trusted_nearby_deer() {
        let mut keyed = cb1_mount_world(0.9, true, false);
        cb1_e(&mut keyed);
        assert!(cb1_try(&mut keyed).0, "E mounts");
        let mut flagged = cb1_mount_world(0.9, true, false);
        flagged.resource_mut::<PlayerInput>().interact = true;
        assert!(cb1_try(&mut flagged).0, "the pad Use flag mounts");
        let mut other = cb1_mount_world(0.9, true, false);
        other
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyQ);
        assert!(!cb1_try(&mut other).0, "another key does not");
    }

    #[test]
    fn cb1_mounting_needs_mount_trust_and_a_deer_within_reach() {
        for (trust, nearby, want, what) in [
            (MOUNT_TRUST, true, true, "exactly at the line"),
            (MOUNT_TRUST - 0.01, true, false, "just under the line"),
            (1.0, false, false, "trusted but far"),
            (0.0, false, false, "neither"),
        ] {
            let mut world = cb1_mount_world(trust, nearby, false);
            cb1_e(&mut world);
            assert_eq!(cb1_try(&mut world).0, want, "{what}");
        }
    }

    #[test]
    fn cb1_a_press_while_mounted_dismounts_whatever_the_trust_or_distance() {
        let mut world = cb1_mount_world(0.0, false, true);
        cb1_e(&mut world);
        assert!(!cb1_try(&mut world).0);
    }

    #[test]
    fn cb1_a_node_in_range_owns_the_use_key() {
        for mounted in [false, true] {
            let mut world = cb1_mount_world(0.9, true, mounted);
            world.resource_mut::<NearbyMercyNode>().in_range = true;
            cb1_e(&mut world);
            assert_eq!(
                cb1_try(&mut world).0,
                mounted,
                "harvest beats mount, mounted={mounted}"
            );
        }
    }

    #[test]
    fn cb1_a_menu_that_owns_the_keyboard_blocks_mounting_and_dismounting() {
        use crate::title_screen::LaunchDoor;
        for (mounted, what) in [(false, "mount"), (true, "dismount")] {
            let mut title = cb1_mount_world(0.9, true, mounted);
            title.insert_resource(LaunchDoor::Title);
            cb1_e(&mut title);
            assert_eq!(cb1_try(&mut title).0, mounted, "Title door blocks {what}");
            let mut places = cb1_mount_world(0.9, true, mounted);
            let mut plate = crate::hex_travel::PlacesPlate::default();
            plate.open = true;
            places.insert_resource(plate);
            cb1_e(&mut places);
            assert_eq!(cb1_try(&mut places).0, mounted, "open Places blocks {what}");
        }
        let mut yard = cb1_mount_world(0.9, true, false);
        yard.insert_resource(LaunchDoor::InYard);
        yard.insert_resource(crate::hex_travel::PlacesPlate::default());
        cb1_e(&mut yard);
        assert!(
            cb1_try(&mut yard).0,
            "the yard with Places closed lets E through"
        );
    }

    #[test]
    fn cb1_the_plugin_registers_the_bond_and_runs_care_follow_and_mount_in_one_chain() {
        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .init_resource::<NearbyMercyNode>()
            .init_resource::<PlayerInput>()
            .init_resource::<SoftPlayerRealm>()
            .init_resource::<crate::human_presence::SoftPresence>()
            .init_resource::<WorldAnswer>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_plugins(CompanionBondPlugin);
        assert!(
            app.world().get_resource::<CompanionBond>().is_some(),
            "bond registered"
        );
        app.world_mut()
            .spawn((Name::new(CB1_DEER), Transform::default()));
        let before = app.world().resource::<CompanionBond>().trust;
        app.world_mut().resource_mut::<WorldAnswer>().kind = AnswerKind::Tend;
        app.update();
        let bond = app.world().resource::<CompanionBond>();
        assert!(bond.trust > before, "note_care ran");
        assert!(
            bond.nearby,
            "follow_or_wait ran, deer within reach of the origin"
        );
        assert!(!bond.mounted);
        app.world_mut().resource_mut::<CompanionBond>().trust = 1.0;
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(soft_play_bindings::INTERACT);
        app.update();
        assert!(
            app.world().resource::<CompanionBond>().mounted,
            "try_mount ran after follow"
        );
    }
}
