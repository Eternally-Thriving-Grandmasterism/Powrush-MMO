/*!
 * First-hour camera glance — sovereignty first (v21.99.1)
 *
 * If the human is idle for a breath and has not harvested yet,
 * the camera eases a few degrees toward the nearest glowing node.
 * Any WASD / look intent cancels instantly. Never hijacks the stick.
 * CARD CAM-FEEL-PASS-1 — an RMB orbit drag or a mouse scroll cancels
 * the glance the same way WASD does, so the hint does not fight the orbit.
 * CARD CAM-MOUSELOOK-1A — mouse motion while mouse-look has the cursor
 * grabbed cancels the glance the same way. A free cursor does not.
 *
 * PATSAGi ruling: camera assist must not steal sovereignty.
 * CARD FLESH-CAMERA-PLACE — glance runs in PostUpdate, before
 * TransformPropagate, and the punch scale wins over the hint.
 * Contact: info@Rathor.ai | Yoi ⚡
 */

use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};

use crate::first_harvest_epiphany::FirstHarvestEpiphany;
use crate::first_session_guidance::{FirstSessionGuidance, GuidanceObjective};
use crate::human_presence::punch_scale_for_graphics;
use crate::local_settings::{LocalFeedbackFeel, LocalLookFeel, LocalMeshLodFeel};
use crate::mercy_harvest_nodes::{MercyHarvestNode, NearbyMercyNode};
use shared::local_settings::GraphicsPreset;

const IDLE_BEFORE_GLANCE: f32 = 1.35;
const GLANCE_BLEND: f32 = 0.045;
const MAX_YAW_HINT: f32 = 0.18; // radians ~10°

#[derive(Resource, Debug)]
pub struct FirstHourGlance {
    pub idle_secs: f32,
    pub active: bool,
}

impl Default for FirstHourGlance {
    fn default() -> Self {
        Self {
            idle_secs: 0.0,
            active: false,
        }
    }
}

pub struct FirstHourCameraPlugin;

impl Plugin for FirstHourCameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FirstHourGlance>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<AccumulatedMouseMotion>()
            .init_resource::<AccumulatedMouseScroll>()
            .add_systems(
                PostUpdate,
                glance_toward_nearest_node.before(TransformSystems::Propagate),
            );
    }
}

/// Slerp weight for one glance. `punch_scale` is already graphics-capped.
fn glance_blend(punch_scale: f32) -> f32 {
    GLANCE_BLEND * punch_scale
}

fn moving(keyboard: &ButtonInput<KeyCode>) -> bool {
    keyboard.pressed(KeyCode::KeyW)
        || keyboard.pressed(KeyCode::KeyA)
        || keyboard.pressed(KeyCode::KeyS)
        || keyboard.pressed(KeyCode::KeyD)
        || keyboard.pressed(KeyCode::ArrowUp)
        || keyboard.pressed(KeyCode::ArrowDown)
        || keyboard.pressed(KeyCode::ArrowLeft)
        || keyboard.pressed(KeyCode::ArrowRight)
        || keyboard.pressed(KeyCode::Space)
}

/// Right button held with mouse motion, or mouse-look grabbed with motion.
/// A bare click, or a grabbed cursor that did not move, is not an orbit drag.
fn orbit_drag(
    buttons: &ButtonInput<MouseButton>,
    motion: &AccumulatedMouseMotion,
    mouse_look_grabbed: bool,
) -> bool {
    if !(buttons.pressed(MouseButton::Right) || mouse_look_grabbed) {
        return false;
    }
    let d = motion.delta;
    d.x.is_finite() && d.y.is_finite() && d.length_squared() > 0.0
}

/// Wheel movement. Zoom uses y; any non-zero wheel delta is a mouse scroll.
fn mouse_scroll(scroll: &AccumulatedMouseScroll) -> bool {
    let d = scroll.delta;
    (d.x.is_finite() && d.x != 0.0) || (d.y.is_finite() && d.y != 0.0)
}

fn look_intent(
    keyboard: &ButtonInput<KeyCode>,
    buttons: &ButtonInput<MouseButton>,
    motion: &AccumulatedMouseMotion,
    scroll: &AccumulatedMouseScroll,
    mouse_look_grabbed: bool,
) -> bool {
    moving(keyboard)
        || orbit_drag(buttons, motion, mouse_look_grabbed)
        || mouse_scroll(scroll)
}

pub(crate) fn glance_toward_nearest_node(
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    mouse_scroll: Res<AccumulatedMouseScroll>,
    time: Res<Time>,
    nearby: Res<NearbyMercyNode>,
    harvest: Res<FirstHarvestEpiphany>,
    guidance: Res<FirstSessionGuidance>,
    feedback: Option<Res<LocalFeedbackFeel>>,
    mesh_lod: Option<Res<LocalMeshLodFeel>>,
    look: Option<Res<LocalLookFeel>>,
    cursors: Query<&CursorOptions, With<PrimaryWindow>>,
    mut glance: ResMut<FirstHourGlance>,
    nodes: Query<&GlobalTransform, With<MercyHarvestNode>>,
    mut cameras: Query<&mut Transform, With<Camera3d>>,
) {
    if harvest.first_harvest_lived || guidance.dismissed {
        glance.active = false;
        glance.idle_secs = 0.0;
        return;
    }
    let approach = matches!(
        guidance.objective,
        GuidanceObjective::MoveAround
            | GuidanceObjective::ApproachGlowingNode
            | GuidanceObjective::HarvestWithInteract
    );
    if !approach || !nearby.nodes_exist {
        glance.active = false;
        return;
    }

    let mouse_look_grabbed = look.as_ref().is_some_and(|feel| feel.mouse_look)
        && cursors
            .iter()
            .any(|cursor| cursor.grab_mode != CursorGrabMode::None);
    if look_intent(
        &keyboard,
        &mouse_buttons,
        &mouse_motion,
        &mouse_scroll,
        mouse_look_grabbed,
    ) {
        glance.idle_secs = 0.0;
        glance.active = false;
        return;
    }

    glance.idle_secs += time.delta_secs();
    if glance.idle_secs < IDLE_BEFORE_GLANCE {
        return;
    }
    glance.active = true;

    let Some(entity) = nearby.entity else {
        return;
    };
    let Ok(node_tf) = nodes.get(entity) else {
        return;
    };
    let target = node_tf.translation();

    // Punch wins. Missing feel, or a scale of 0 (reduced motion), never writes a camera.
    let Some(feedback) = feedback else {
        return;
    };
    let preset = mesh_lod
        .map(|f| f.preset)
        .unwrap_or(GraphicsPreset::Medium);
    let punch_scale = punch_scale_for_graphics(feedback.camera_punch_scale, preset);
    if punch_scale == 0.0 {
        return;
    }
    let blend = glance_blend(punch_scale);

    for mut cam in &mut cameras {
        let to = target - cam.translation;
        if to.length_squared() < 0.01 {
            continue;
        }
        let desired = cam.looking_at(target, Vec3::Y).rotation;
        // Limit how far we pull from current facing. Rotation only.
        let blended = cam.rotation.slerp(desired, blend);
        let delta = cam.rotation.angle_between(blended);
        if delta > MAX_YAW_HINT {
            // already close enough to a strong turn — leave sovereignty
            continue;
        }
        cam.rotation = blended;
    }
}

#[cfg(test)]
mod tests {
    use super::{
        glance_blend, glance_toward_nearest_node, FirstHourGlance, GLANCE_BLEND, IDLE_BEFORE_GLANCE,
    };
    use crate::first_harvest_epiphany::FirstHarvestEpiphany;
    use crate::first_session_guidance::FirstSessionGuidance;
    use crate::human_presence::punch_scale_for_graphics;
    use crate::local_settings::{LocalFeedbackFeel, LocalLookFeel};
    use crate::mercy_harvest_nodes::NearbyMercyNode;
    use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
    use bevy::prelude::*;
    use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
    use shared::local_settings::{GraphicsPreset, LocalSettings};

    #[test]
    fn reduced_motion_on_via_feedback_feel_gives_blend_zero() {
        let mut settings = LocalSettings::peace_defaults();
        settings.toggle_reduced_motion();
        assert!(settings.reduced_motion);
        let feel = LocalFeedbackFeel::from_settings(&settings);
        for preset in [GraphicsPreset::Low, GraphicsPreset::Medium, GraphicsPreset::High] {
            let scale = punch_scale_for_graphics(feel.camera_punch_scale, preset);
            assert_eq!(glance_blend(scale), 0.0);
        }
    }

    #[test]
    fn scale_one_medium_is_exactly_glance_blend() {
        let scale = punch_scale_for_graphics(1.0, GraphicsPreset::Medium);
        assert_eq!(glance_blend(scale), GLANCE_BLEND);
    }

    #[test]
    fn low_at_one_is_positive_and_within_glance_blend() {
        let scale = punch_scale_for_graphics(1.0, GraphicsPreset::Low);
        let blend = glance_blend(scale);
        assert!(blend > 0.0);
        assert!(blend <= GLANCE_BLEND);
    }

    #[test]
    fn helper_never_returns_more_than_glance_blend() {
        let samples = [
            0.0,
            0.45,
            1.0,
            -1.0,
            2.0,
            8.0,
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
        ];
        for preset in GraphicsPreset::ALL {
            for raw in samples {
                let blend = glance_blend(punch_scale_for_graphics(raw, preset));
                assert!(
                    blend <= GLANCE_BLEND,
                    "preset {preset:?} raw {raw} blend {blend}"
                );
                assert!(blend.is_finite() && blend >= 0.0);
            }
        }
        assert!(glance_blend(0.0) <= GLANCE_BLEND);
        assert_eq!(glance_blend(1.0), GLANCE_BLEND);
    }

    fn armed_glance() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<AccumulatedMouseMotion>()
            .init_resource::<AccumulatedMouseScroll>()
            .init_resource::<FirstHarvestEpiphany>()
            .init_resource::<FirstSessionGuidance>()
            .init_resource::<NearbyMercyNode>()
            .init_resource::<FirstHourGlance>()
            .add_systems(Update, glance_toward_nearest_node);
        {
            let mut nearby = app.world_mut().resource_mut::<NearbyMercyNode>();
            nearby.nodes_exist = true;
            let mut glance = app.world_mut().resource_mut::<FirstHourGlance>();
            glance.idle_secs = IDLE_BEFORE_GLANCE + 0.5;
            glance.active = true;
        }
        app
    }

    fn assert_cancelled(app: &App) {
        let glance = app.world().resource::<FirstHourGlance>();
        assert!(!glance.active, "glance stayed active");
        assert_eq!(glance.idle_secs, 0.0);
    }

    fn assert_held(app: &App) {
        let glance = app.world().resource::<FirstHourGlance>();
        assert!(glance.active, "glance dropped without look intent");
        assert!(glance.idle_secs >= IDLE_BEFORE_GLANCE);
    }

    /// An RMB drag clears the glance. A bare right-button hold does not.
    #[test]
    fn glance_cancels_on_rmb_drag() {
        let mut drag = armed_glance();
        {
            let world = drag.world_mut();
            world
                .resource_mut::<ButtonInput<MouseButton>>()
                .press(MouseButton::Right);
            world.resource_mut::<AccumulatedMouseMotion>().delta = Vec2::new(12.0, -4.0);
        }
        drag.update();
        assert_cancelled(&drag);

        let mut held = armed_glance();
        held.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Right);
        held.update();
        assert_held(&held);
    }

    /// A mouse scroll (zoom) clears the glance the same way a drag does.
    #[test]
    fn glance_cancels_on_mouse_scroll() {
        let mut app = armed_glance();
        {
            let mut scroll = app.world_mut().resource_mut::<AccumulatedMouseScroll>();
            scroll.unit = MouseScrollUnit::Line;
            scroll.delta = Vec2::new(0.0, 1.0);
        }
        app.update();
        assert_cancelled(&app);
    }

    /// Mouse motion counts as an orbit drag while mouse-look has the cursor.
    /// A free cursor, and a grabbed cursor that did not move, do not.
    #[test]
    fn orbit_drag_counts_motion_while_mouse_look_is_grabbed() {
        let mut buttons = ButtonInput::default();
        let moved = AccumulatedMouseMotion {
            delta: Vec2::new(6.0, -2.0),
        };
        let still = AccumulatedMouseMotion { delta: Vec2::ZERO };
        assert!(!super::orbit_drag(&buttons, &moved, false));
        assert!(super::orbit_drag(&buttons, &moved, true));
        assert!(!super::orbit_drag(&buttons, &still, true));
        buttons.press(MouseButton::Right);
        assert!(super::orbit_drag(&buttons, &moved, false));
        assert!(!super::orbit_drag(&buttons, &still, false));
    }

    /// A grabbed mouse-look drag clears the glance. Motion with the cursor free does not.
    #[test]
    fn glance_cancels_on_mouse_look_grab_drag() {
        let mut grabbed = armed_glance();
        grabbed.insert_resource(LocalLookFeel {
            sensitivity: 1.0,
            invert_y: false,
            mouse_look: true,
            raw_look: false,
        });
        grabbed.world_mut().spawn((
            Window::default(),
            PrimaryWindow,
            CursorOptions {
                visible: false,
                grab_mode: CursorGrabMode::Locked,
                hit_test: true,
            },
        ));
        grabbed
            .world_mut()
            .resource_mut::<AccumulatedMouseMotion>()
            .delta = Vec2::new(8.0, -2.0);
        grabbed.update();
        assert_cancelled(&grabbed);

        let mut free = armed_glance();
        free.insert_resource(LocalLookFeel {
            sensitivity: 1.0,
            invert_y: false,
            mouse_look: true,
            raw_look: false,
        });
        free.world_mut().spawn((
            Window::default(),
            PrimaryWindow,
            CursorOptions {
                visible: true,
                grab_mode: CursorGrabMode::None,
                hit_test: true,
            },
        ));
        free.world_mut().resource_mut::<AccumulatedMouseMotion>().delta = Vec2::new(8.0, -2.0);
        free.update();
        assert_held(&free);
    }

    // FIRST-HOUR-CAMERA-EDGE-TESTS-1: the nine keys of `moving`, the look-intent mix, the
    // early-return gates of `glance_toward_nearest_node`, the idle clock, and what the glance
    // writes to the camera (and when it must not). Tests only.
    use super::{look_intent, mouse_scroll, moving, FirstHourCameraPlugin, MAX_YAW_HINT};
    use crate::first_session_guidance::GuidanceObjective;
    use crate::local_settings::LocalMeshLodFeel;
    use crate::mercy_harvest_nodes::MercyHarvestNode;
    use bevy::ecs::system::RunSystemOnce;
    use std::time::Duration;

    fn fhc1_keys(keys: &[KeyCode]) -> ButtonInput<KeyCode> {
        let mut input = ButtonInput::default();
        for key in keys {
            input.press(*key);
        }
        input
    }

    fn fhc1_scroll(x: f32, y: f32) -> AccumulatedMouseScroll {
        AccumulatedMouseScroll {
            unit: MouseScrollUnit::Line,
            delta: Vec2::new(x, y),
        }
    }

    /// A world that has the glance armed and, optionally, a node and a camera to turn.
    fn fhc1_world() -> World {
        let mut world = World::new();
        world.insert_resource(Time::<()>::default());
        world.init_resource::<ButtonInput<KeyCode>>();
        world.init_resource::<ButtonInput<MouseButton>>();
        world.init_resource::<AccumulatedMouseMotion>();
        world.init_resource::<AccumulatedMouseScroll>();
        world.init_resource::<FirstHarvestEpiphany>();
        world.init_resource::<FirstSessionGuidance>();
        world.init_resource::<NearbyMercyNode>();
        world.init_resource::<FirstHourGlance>();
        world.resource_mut::<NearbyMercyNode>().nodes_exist = true;
        world.resource_mut::<FirstSessionGuidance>().objective = GuidanceObjective::MoveAround;
        world
    }

    fn fhc1_step(world: &mut World, dt: f32) {
        world
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs_f32(dt));
        world.run_system_once(glance_toward_nearest_node).unwrap();
    }

    fn fhc1_glance(world: &World) -> (f32, bool) {
        let g = world.resource::<FirstHourGlance>();
        (g.idle_secs, g.active)
    }

    const FHC1_TARGET: Vec3 = Vec3::new(4.0, 0.0, -6.0);

    /// Adds a node at `FHC1_TARGET`, the feel resources, and one camera at the origin facing -Z.
    fn fhc1_with_camera(world: &mut World) -> Entity {
        let node = world
            .spawn((
                MercyHarvestNode {
                    name: "n",
                    climate_id: 1,
                    vitality: 1.0,
                    harvests: 0,
                    pulse: 0.0,
                },
                GlobalTransform::from_translation(FHC1_TARGET),
            ))
            .id();
        world.resource_mut::<NearbyMercyNode>().entity = Some(node);
        world.insert_resource(LocalFeedbackFeel::default());
        world.spawn((Camera3d::default(), Transform::from_xyz(0.0, 0.0, 0.0)));
        node
    }

    fn fhc1_cameras(world: &mut World) -> Vec<Transform> {
        world
            .query_filtered::<&Transform, With<Camera3d>>()
            .iter(world)
            .copied()
            .collect()
    }

    #[test]
    fn fhc1_every_move_key_counts_and_nothing_else_does() {
        let moves = [
            KeyCode::KeyW,
            KeyCode::KeyA,
            KeyCode::KeyS,
            KeyCode::KeyD,
            KeyCode::ArrowUp,
            KeyCode::ArrowDown,
            KeyCode::ArrowLeft,
            KeyCode::ArrowRight,
            KeyCode::Space,
        ];
        for key in moves {
            assert!(moving(&fhc1_keys(&[key])), "{key:?}");
        }
        for key in [
            KeyCode::KeyE,
            KeyCode::KeyQ,
            KeyCode::ShiftLeft,
            KeyCode::Tab,
            KeyCode::KeyC,
            KeyCode::Escape,
        ] {
            assert!(!moving(&fhc1_keys(&[key])), "{key:?}");
        }
        assert!(!moving(&fhc1_keys(&[])));
    }

    #[test]
    fn fhc1_look_intent_is_any_one_of_keys_drag_or_scroll() {
        let (none_k, none_b) = (fhc1_keys(&[]), ButtonInput::<MouseButton>::default());
        let (still, moved) = (
            AccumulatedMouseMotion { delta: Vec2::ZERO },
            AccumulatedMouseMotion {
                delta: Vec2::new(3.0, 1.0),
            },
        );
        let (quiet, wheel) = (fhc1_scroll(0.0, 0.0), fhc1_scroll(0.0, -1.0));
        assert!(!look_intent(&none_k, &none_b, &still, &quiet, false));
        assert!(
            look_intent(&fhc1_keys(&[KeyCode::KeyW]), &none_b, &still, &quiet, false),
            "keys"
        );
        assert!(
            look_intent(&none_k, &none_b, &moved, &quiet, true),
            "grabbed mouse-look drag"
        );
        assert!(
            look_intent(&none_k, &none_b, &still, &wheel, false),
            "scroll"
        );
        // A moved mouse with a free cursor and no button is not intent.
        assert!(!look_intent(&none_k, &none_b, &moved, &quiet, false));
        // Scroll on either axis counts; zero and non-finite values do not.
        assert!(
            mouse_scroll(&fhc1_scroll(1.0, 0.0))
                && mouse_scroll(&fhc1_scroll(0.0, 1.0))
                && mouse_scroll(&fhc1_scroll(-0.5, 0.0))
        );
        assert!(!mouse_scroll(&fhc1_scroll(0.0, 0.0)));
        assert!(
            !mouse_scroll(&fhc1_scroll(f32::NAN, f32::INFINITY))
                && !mouse_scroll(&fhc1_scroll(f32::NAN, 0.0))
        );
        // A non-finite mouse delta is not a drag.
        let mut right = ButtonInput::<MouseButton>::default();
        right.press(MouseButton::Right);
        assert!(!super::orbit_drag(
            &right,
            &AccumulatedMouseMotion {
                delta: Vec2::new(f32::NAN, 1.0)
            },
            false
        ));
        assert!(!super::orbit_drag(
            &right,
            &AccumulatedMouseMotion {
                delta: Vec2::new(1.0, f32::INFINITY)
            },
            false
        ));
    }

    #[test]
    fn fhc1_a_lived_harvest_or_a_dismissed_guide_switches_the_glance_off_and_resets_the_clock() {
        for which in 0..2 {
            let mut world = fhc1_world();
            *world.resource_mut::<FirstHourGlance>() = FirstHourGlance {
                idle_secs: 5.0,
                active: true,
            };
            if which == 0 {
                world
                    .resource_mut::<FirstHarvestEpiphany>()
                    .first_harvest_lived = true;
            } else {
                world.resource_mut::<FirstSessionGuidance>().dismissed = true;
            }
            fhc1_step(&mut world, 0.1);
            assert_eq!(fhc1_glance(&world), (0.0, false), "gate {which}");
        }
    }

    #[test]
    fn fhc1_only_the_three_approach_objectives_with_nodes_present_let_the_glance_run() {
        use GuidanceObjective::*;
        let all = [
            MoveAround,
            ApproachGlowingNode,
            HarvestWithInteract,
            OpenInventory,
            ShareAbundance,
            StepCharter,
            PlantHouse,
            OpenLedger,
            BindEscort,
            HourTwoHeld,
            PlantFabricator,
            EmbassySeat,
            HourThreeHeld,
            FeelFirstEpiphany,
        ];
        for objective in all {
            let approach = matches!(
                objective,
                MoveAround | ApproachGlowingNode | HarvestWithInteract
            );
            let mut world = fhc1_world();
            world.resource_mut::<FirstSessionGuidance>().objective = objective.clone();
            *world.resource_mut::<FirstHourGlance>() = FirstHourGlance {
                idle_secs: 0.5,
                active: true,
            };
            fhc1_step(&mut world, 0.25);
            if approach {
                assert_eq!(
                    fhc1_glance(&world),
                    (0.75, true),
                    "{objective:?}: the clock runs, the glance stays"
                );
            } else {
                assert_eq!(
                    fhc1_glance(&world),
                    (0.5, false),
                    "{objective:?}: off, and the clock is left where it was"
                );
            }
        }
        // No nodes in the yard: off, clock untouched.
        let mut world = fhc1_world();
        world.resource_mut::<NearbyMercyNode>().nodes_exist = false;
        *world.resource_mut::<FirstHourGlance>() = FirstHourGlance {
            idle_secs: 0.5,
            active: true,
        };
        fhc1_step(&mut world, 0.25);
        assert_eq!(fhc1_glance(&world), (0.5, false));
    }

    #[test]
    fn fhc1_the_idle_clock_runs_only_while_still_and_arms_the_glance_after_the_wait() {
        let mut world = fhc1_world();
        fhc1_step(&mut world, 1.0);
        assert_eq!(
            fhc1_glance(&world),
            (1.0, false),
            "short of the wait: counting, not armed"
        );
        fhc1_step(&mut world, 0.5);
        assert_eq!(fhc1_glance(&world), (1.5, true), "past the wait: armed");
        // A key resets it at once; letting go starts it again from zero.
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyD);
        fhc1_step(&mut world, 0.5);
        assert_eq!(fhc1_glance(&world), (0.0, false));
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::KeyD);
        fhc1_step(&mut world, 0.5);
        assert_eq!(fhc1_glance(&world), (0.5, false));
    }

    #[test]
    fn fhc1_an_armed_glance_eases_every_camera_toward_the_node_and_nothing_else() {
        let mut world = fhc1_world();
        fhc1_with_camera(&mut world);
        world.spawn((Camera3d::default(), Transform::from_xyz(1.0, 2.0, 0.0)));
        *world.resource_mut::<FirstHourGlance>() = FirstHourGlance {
            idle_secs: 2.0,
            active: true,
        };
        let before = fhc1_cameras(&mut world);
        fhc1_step(&mut world, 0.1);
        let after = fhc1_cameras(&mut world);
        let scale = punch_scale_for_graphics(
            LocalFeedbackFeel::default().camera_punch_scale,
            GraphicsPreset::Medium,
        );
        assert!(scale > 0.0);
        for (b, a) in before.iter().zip(&after) {
            let desired = b.looking_at(FHC1_TARGET, Vec3::Y).rotation;
            let want = b.rotation.slerp(desired, GLANCE_BLEND * scale);
            assert!(
                a.rotation.abs_diff_eq(want, 1e-5),
                "eased by exactly one blend step"
            );
            assert!(a.rotation.angle_between(b.rotation) > 1e-4, "it did turn");
            assert!(
                a.rotation.angle_between(desired) < b.rotation.angle_between(desired),
                "toward the node"
            );
            assert!(a.rotation.angle_between(b.rotation) <= MAX_YAW_HINT);
            assert_eq!(a.translation, b.translation, "rotation only");
        }
        // A second step goes further, not back.
        let mid = fhc1_cameras(&mut world)[0];
        fhc1_step(&mut world, 0.1);
        let desired = before[0].looking_at(FHC1_TARGET, Vec3::Y).rotation;
        assert!(
            fhc1_cameras(&mut world)[0].rotation.angle_between(desired)
                < mid.rotation.angle_between(desired)
        );
    }

    #[test]
    fn fhc1_a_lower_graphics_preset_eases_less_and_a_missing_mesh_feel_means_medium() {
        let turn = |preset: Option<GraphicsPreset>| {
            let mut world = fhc1_world();
            fhc1_with_camera(&mut world);
            if let Some(preset) = preset {
                world.insert_resource(LocalMeshLodFeel { preset });
            }
            *world.resource_mut::<FirstHourGlance>() = FirstHourGlance {
                idle_secs: 2.0,
                active: true,
            };
            let before = fhc1_cameras(&mut world)[0];
            fhc1_step(&mut world, 0.1);
            fhc1_cameras(&mut world)[0]
                .rotation
                .angle_between(before.rotation)
        };
        let (medium, low, none) = (
            turn(Some(GraphicsPreset::Medium)),
            turn(Some(GraphicsPreset::Low)),
            turn(None),
        );
        assert!(low > 0.0 && low < medium, "{low} {medium}");
        assert!((none - medium).abs() < 1e-6, "no mesh feel reads as Medium");
    }

    #[test]
    fn fhc1_the_glance_stays_armed_but_never_writes_a_camera_without_a_reason_to() {
        let still = |setup: &dyn Fn(&mut World)| {
            let mut world = fhc1_world();
            fhc1_with_camera(&mut world);
            setup(&mut world);
            *world.resource_mut::<FirstHourGlance>() = FirstHourGlance {
                idle_secs: 2.0,
                active: false,
            };
            let before = fhc1_cameras(&mut world);
            fhc1_step(&mut world, 0.1);
            assert!(fhc1_glance(&world).1, "armed");
            before == fhc1_cameras(&mut world)
        };
        assert!(
            still(&|w| {
                w.remove_resource::<LocalFeedbackFeel>();
            }),
            "no feedback feel"
        );
        assert!(
            still(&|w| {
                w.insert_resource(LocalFeedbackFeel {
                    camera_punch_scale: 0.0,
                    ..Default::default()
                });
            }),
            "reduced motion"
        );
        assert!(
            still(&|w| {
                w.insert_resource(LocalFeedbackFeel {
                    camera_punch_scale: f32::NAN,
                    ..Default::default()
                });
            }),
            "non-finite punch"
        );
        assert!(
            still(&|w| {
                w.resource_mut::<NearbyMercyNode>().entity = None;
            }),
            "no nearest node"
        );
        assert!(
            still(&|w| {
                let e = w.spawn_empty().id();
                w.resource_mut::<NearbyMercyNode>().entity = Some(e);
            }),
            "entity is not a node"
        );
        // A camera standing on the node has nothing to turn toward.
        let mut world = fhc1_world();
        fhc1_with_camera(&mut world);
        let mut q = world.query_filtered::<&mut Transform, With<Camera3d>>();
        for mut tf in q.iter_mut(&mut world) {
            tf.translation = FHC1_TARGET + Vec3::new(0.05, 0.0, 0.0);
        }
        *world.resource_mut::<FirstHourGlance>() = FirstHourGlance {
            idle_secs: 2.0,
            active: false,
        };
        let before = fhc1_cameras(&mut world);
        fhc1_step(&mut world, 0.1);
        assert_eq!(before, fhc1_cameras(&mut world), "inside 0.1 m: skipped");
    }

    #[test]
    fn fhc1_the_plugin_registers_its_resources_and_runs_the_glance_in_post_update() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<FirstHarvestEpiphany>()
            .init_resource::<FirstSessionGuidance>()
            .init_resource::<NearbyMercyNode>()
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(500),
            ))
            .add_plugins(FirstHourCameraPlugin);
        let world = app.world();
        assert!(
            world.contains_resource::<FirstHourGlance>()
                && world.contains_resource::<ButtonInput<MouseButton>>()
        );
        assert!(
            world.contains_resource::<AccumulatedMouseMotion>()
                && world.contains_resource::<AccumulatedMouseScroll>()
        );
        app.world_mut()
            .resource_mut::<NearbyMercyNode>()
            .nodes_exist = true;
        app.world_mut()
            .resource_mut::<FirstSessionGuidance>()
            .objective = GuidanceObjective::MoveAround;
        for _ in 0..4 {
            app.update();
        }
        assert!(
            app.world().resource::<FirstHourGlance>().idle_secs > 0.0,
            "the system ran"
        );
    }
}
