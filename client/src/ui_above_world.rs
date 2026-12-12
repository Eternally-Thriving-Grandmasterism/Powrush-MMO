//! Soft-GPU UI above the 3D yard (fail beats F2 + F3 — lavapipe / Mesa).
//!
//! Bevy 0.14 draws UI on the default UI camera's graph. When a second Camera3d
//! shares order 0 (climate race vs main), or when UI rides the world camera,
//! soft backends can composite the yard *over* Title / pause / Ledger so only
//! top strings read and Play needs Digit1.
//!
//! F2: one Camera2d (order 10, ClearColorConfig::None, IsDefaultUiCamera) so
//! lived plates draw last; climate never spawns a second Camera3d.
//!
//! F3 (Settled / Continue): after hour-two Settled data + Continue into yard,
//! lavapipe could re-bury Esc pause + L face (HUD strings still readable). Soft
//! MSAA writeback across Camera3d→Camera2d + any lost IsDefaultUiCamera / order
//! stomp re-opens the bury. Fix: Msaa::Off; re-stamp UI+world camera orders
//! every frame; strip IsDefaultUiCamera from world cams; TargetCamera-bind lived
//! plates (pause / Ledger / Title / dress) to LivedUiCamera; respawn UI cam if
//! missing. No new Camera3d.
//!
//! CARD LIGHT-BLOOM-1 — [`copy_lived_ui_hdr_from_world`] runs in the same
//! Update, after [`TierBloomSet`], and copies the world `Camera3d` `hdr` onto
//! this camera. No preset of its own. `ClearColorConfig::None`, order 10,
//! `IsDefaultUiCamera`, and `Msaa::Off` stay. Contact: info@Rathor.ai

use bevy::prelude::*;
use bevy::camera::ClearColorConfig;
use bevy::camera::Hdr;
use bevy::render::view::Msaa;

use crate::climate_plane::TierBloomSet;

/// World / yard Camera3d order (drawn first).
pub const WORLD_CAMERA_ORDER: isize = 0;
/// Lived UI Camera2d order (drawn after world — soft GPU readable).
pub const UI_CAMERA_ORDER: isize = 10;

/// Title / dimmer Global z-index floor (matches title_screen TitleRoot).
pub const LIVED_UI_Z_TITLE: i32 = 120;
/// Ledger sash / I satchel Global z-index (above yard chips, under pause).
pub const LIVED_UI_Z_LEDGER: i32 = 125;
/// Pause / Settings plate Global z-index (matches title_screen SettingsStubRoot).
pub const LIVED_UI_Z_PAUSE: i32 = 130;

/// Marker on the dedicated lived UI camera (not a world Camera3d).
#[derive(Component, Debug, Clone, Copy)]
pub struct LivedUiCamera;

/// CAPTURE-NO-UI-1: `POWRUSH_CAPTURE_NO_UI` set keeps the lived UI camera off (capture only). Read once in `build`.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CaptureNoUi(pub bool);

/// Marker on lived UI plate roots that must stay on the UI camera after Settled.
#[derive(Component, Debug, Clone, Copy)]
pub struct LivedUiPlate;

/// True when UI camera order is strictly above the world camera.
pub fn ui_camera_draws_above_world() -> bool {
    UI_CAMERA_ORDER > WORLD_CAMERA_ORDER
}

/// Pause plate z clears Title dimmer (soft-GPU stack honesty).
pub fn pause_z_above_title() -> bool {
    LIVED_UI_Z_PAUSE > LIVED_UI_Z_TITLE
}

/// Ledger / I face z clears Title dimmer but stays under pause.
pub fn ledger_z_between_title_and_pause() -> bool {
    LIVED_UI_Z_LEDGER > LIVED_UI_Z_TITLE && LIVED_UI_Z_LEDGER < LIVED_UI_Z_PAUSE
}

/// Soft GPU: MSAA writeback across world→UI cameras re-buries plates on lavapipe.
pub fn soft_gpu_msaa_is_off(msaa: Msaa) -> bool {
    matches!(msaa, Msaa::Off)
}

pub struct UiAboveWorldPlugin;

impl Plugin for UiAboveWorldPlugin {
    fn build(&self, app: &mut App) {
        let no_ui = std::env::var_os("POWRUSH_CAPTURE_NO_UI").is_some();
        if no_ui { info!(target: "powrush::capture", "lived UI camera off (POWRUSH_CAPTURE_NO_UI)"); }
        app.insert_resource(CaptureNoUi(no_ui));
        // Sample4 MSAA writeback across Camera3d → Camera2d re-buries mid-screen
        // plates on lavapipe after Settled/Continue (F3). Off keeps UI honest.
        app.add_systems(Startup, spawn_lived_ui_camera)
            .add_systems(
                Update,
                (
                    ensure_lived_ui_camera,
                    stamp_soft_gpu_msaa,
                    stamp_world_camera_order,
                    stamp_lived_ui_camera,
                    strip_world_default_ui_camera,
                    bind_lived_ui_plates,
                )
                    .chain(),
            )
            .add_systems(
                Update,
                copy_lived_ui_hdr_from_world
                    .after(TierBloomSet)
                    .after(stamp_world_camera_order)
                    .after(stamp_lived_ui_camera),
            );
    }
}

fn spawn_lived_ui_camera(mut commands: Commands) {
    spawn_ui_camera_entity(&mut commands);
}

fn spawn_ui_camera_entity(commands: &mut Commands) {
    commands.spawn((
        (
            Camera2d,
            Camera {
                order: UI_CAMERA_ORDER,
                // Keep the 3D yard; only composite Bevy UI on top.
                clear_color: ClearColorConfig::None,
                ..default()
            },
            Msaa::Off,
        ),
        IsDefaultUiCamera,
        LivedUiCamera,
        Name::new("LivedUiCamera"),
    ));
    info!(
        target: "powrush::ui",
        ui_order = UI_CAMERA_ORDER,
        world_order = WORLD_CAMERA_ORDER,
        "lived UI camera above world (soft GPU)"
    );
}

/// Settled / Continue must not leave the yard without a UI camera.
fn ensure_lived_ui_camera(
    existing: Query<Entity, With<LivedUiCamera>>,
    mut commands: Commands,
) {
    if existing.is_empty() {
        warn!(
            target: "powrush::ui",
            "LivedUiCamera missing — respawning (ui-above-world after Settled)"
        );
        spawn_ui_camera_entity(&mut commands);
    }
}

/// Bevy 0.15 moved `Msaa` off the global resource onto each camera.
/// The old resource was `Msaa::Off` for every camera (soft-GPU writeback).
fn stamp_soft_gpu_msaa(mut cameras: Query<&mut Msaa>) {
    for mut msaa in &mut cameras {
        if *msaa != Msaa::Off {
            *msaa = Msaa::Off;
        }
    }
}

/// Keep every Camera3d on the world order so it never races the UI camera.
fn stamp_world_camera_order(
    mut cams: Query<&mut Camera, (With<Camera3d>, Without<LivedUiCamera>)>,
) {
    for mut cam in &mut cams {
        if cam.order != WORLD_CAMERA_ORDER {
            cam.order = WORLD_CAMERA_ORDER;
        }
    }
}

/// Re-assert UI camera order / clear / active after Settled path stomps.
fn stamp_lived_ui_camera(
    mut cams: Query<&mut Camera, With<LivedUiCamera>>,
    missing_marker: Query<Entity, (With<LivedUiCamera>, Without<IsDefaultUiCamera>)>,
    mut commands: Commands,
    no_ui: Res<CaptureNoUi>,
) {
    for mut cam in &mut cams {
        if cam.order != UI_CAMERA_ORDER {
            cam.order = UI_CAMERA_ORDER;
        }
        if !matches!(cam.clear_color, ClearColorConfig::None) {
            cam.clear_color = ClearColorConfig::None;
        }
        if cam.is_active == no_ui.0 {
            cam.is_active = !no_ui.0;
        }
    }
    for entity in &missing_marker {
        commands.entity(entity).insert(IsDefaultUiCamera);
    }
}

/// World Camera3d must never steal IsDefaultUiCamera from LivedUiCamera.
fn strip_world_default_ui_camera(
    worlds: Query<Entity, (With<Camera3d>, With<IsDefaultUiCamera>, Without<LivedUiCamera>)>,
    mut commands: Commands,
) {
    for entity in &worlds {
        commands.entity(entity).remove::<IsDefaultUiCamera>();
    }
}

/// CARD LIGHT-BLOOM-1 — same Update as [`TierBloomSet`], ordered after it.
/// The lived UI camera takes the world `Camera3d` `hdr` and nothing else.
/// No graphics preset. Order, clear, and `IsDefaultUiCamera` stay on the
/// stamp systems.
fn copy_lived_ui_hdr_from_world(
    mut commands: Commands,
    world_cams: Query<Has<Hdr>, (With<Camera3d>, Without<LivedUiCamera>)>,
    ui_cams: Query<(Entity, Has<Hdr>), With<LivedUiCamera>>,
) {
    let Ok(world_hdr) = world_cams.single() else {
        return;
    };
    for (entity, ui_hdr) in &ui_cams {
        if world_hdr && !ui_hdr {
            commands.entity(entity).insert(Hdr);
        } else if !world_hdr && ui_hdr {
            commands.entity(entity).remove::<Hdr>();
        }
    }
}

/// Parent lived plates to the UI camera so Settled HUD chips cannot retarget them.
fn bind_lived_ui_plates(
    ui_cam: Query<Entity, With<LivedUiCamera>>,
    roots: Query<Entity, (With<LivedUiPlate>, Without<UiTargetCamera>)>,
    mut commands: Commands,
) {
    let Ok(cam) = ui_cam.single() else {
        return;
    };
    for entity in &roots {
        commands.entity(entity).insert(UiTargetCamera(cam));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ui_order_above_world() {
        assert!(ui_camera_draws_above_world());
        assert_eq!(WORLD_CAMERA_ORDER, 0);
        assert_eq!(UI_CAMERA_ORDER, 10);
    }

    #[test]
    fn lived_z_stack_title_ledger_pause() {
        assert!(pause_z_above_title());
        assert!(ledger_z_between_title_and_pause());
        assert_eq!(LIVED_UI_Z_TITLE, 120);
        assert_eq!(LIVED_UI_Z_LEDGER, 125);
        assert_eq!(LIVED_UI_Z_PAUSE, 130);
    }

    #[test]
    fn soft_gpu_msaa_off_for_multi_camera() {
        assert!(soft_gpu_msaa_is_off(Msaa::Off));
        assert!(!soft_gpu_msaa_is_off(Msaa::Sample4));
    }

    #[test]
    fn plugin_stamps_msaa_off_and_ui_order() {
        use bevy::MinimalPlugins;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(UiAboveWorldPlugin);
        app.update();
        let mut msaa = app.world_mut().query_filtered::<&Msaa, With<LivedUiCamera>>();
        assert!(soft_gpu_msaa_is_off(*msaa.single(app.world()).unwrap()));
        assert!(ui_camera_draws_above_world());
    }

    /// CARD LIGHT-BLOOM-1 — UI `hdr` matches the world camera on the first
    /// frame and on the frame a tier changes. Real plugins. Msaa stays Off.
    /// Clear and order stay.
    #[test]
    fn lived_ui_hdr_matches_world_camera_on_every_tier() {
        use crate::climate_plane::ClimatePlanePlugin;
        use crate::living_practice_loop::SoftPlayerRealm;
        use crate::local_settings::LocalSettingsState;
        use shared::local_settings::{GraphicsPreset, LocalSettings};

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<SoftPlayerRealm>()
            .insert_resource(LocalSettingsState {
                inner: {
                    let mut settings = LocalSettings::default();
                    settings.set_graphics_preset(GraphicsPreset::High);
                    settings
                },
                dirty: false,
            })
            .add_plugins((UiAboveWorldPlugin, ClimatePlanePlugin));
        let world_cam = app
            .world_mut()
            .spawn((
                Camera3d::default(),
                Camera {
                    order: WORLD_CAMERA_ORDER,
                    ..default()
                },
                Msaa::Off,
            ))
            .id();

        app.update();
        assert_hdr_pair(&mut app, world_cam, true, "High first frame");

        for preset in GraphicsPreset::ALL {
            app.world_mut()
                .resource_mut::<LocalSettingsState>()
                .inner
                .set_graphics_preset(preset);
            app.update();
            // CARD VP-BLOOM-MED-1 — Medium joins High / Ultra: hdr on, world
            // bloom on (gentle), UI camera still no BloomSettings.
            let expect = preset == GraphicsPreset::Medium
                || preset == GraphicsPreset::High
                || preset == GraphicsPreset::Ultra;
            assert_hdr_pair(&mut app, world_cam, expect, preset.label());
        }
    }

    /// CARD VP-GRADE-1 — the lived UI camera stays bare: no tonemapping
    /// other than `Tonemapping::None`, no `ColorGrading`, on every tier.
    /// The world camera, spawned as `main.rs` does, keeps AgX + the grade.
    /// `hdr` is not pinned here: it follows the world camera (Medium / High / Ultra).
    #[test]
    fn vp_grade_lived_ui_camera_has_no_tonemapping_or_grade() {
        use crate::climate_plane::{world_color_grading, ClimatePlanePlugin, WORLD_TONEMAPPING};
        use crate::living_practice_loop::SoftPlayerRealm;
        use crate::local_settings::LocalSettingsState;
        use bevy::core_pipeline::tonemapping::Tonemapping;
        use bevy::render::view::ColorGrading;
        use shared::local_settings::{GraphicsPreset, LocalSettings};

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<SoftPlayerRealm>()
            .insert_resource(LocalSettingsState {
                inner: LocalSettings::default(),
                dirty: false,
            })
            .add_plugins((UiAboveWorldPlugin, ClimatePlanePlugin));
        let world_cam = app
            .world_mut()
            .spawn((
                Camera3d::default(),
                Camera {
                    order: WORLD_CAMERA_ORDER,
                    ..default()
                },
                WORLD_TONEMAPPING,
                world_color_grading(),
                Msaa::Off,
            ))
            .id();

        for preset in GraphicsPreset::ALL {
            app.world_mut()
                .resource_mut::<LocalSettingsState>()
                .inner
                .set_graphics_preset(preset);
            app.update();
            // compiler-forced: removed World::iter_entities (deprecated since 0.17.0; the 0.17→0.18 guide does not name it).
            let mut ui_cams = app.world_mut().query_filtered::<
                (Option<&Tonemapping>, Has<ColorGrading>),
                With<LivedUiCamera>,
            >();
            let ui_rows: Vec<(Option<Tonemapping>, bool)> = ui_cams
                .iter(app.world())
                .map(|(tonemapping, has_grade)| (tonemapping.copied(), has_grade))
                .collect();
            assert_eq!(ui_rows.len(), 1, "{} one lived UI camera", preset.label());
            let (tonemapping, has_grade) = ui_rows[0];
            assert!(
                matches!(tonemapping, None | Some(Tonemapping::None)),
                "{} ui tonemapping {tonemapping:?}",
                preset.label()
            );
            assert!(!has_grade, "{} ui has ColorGrading", preset.label());
            let world_ref = app.world();
            assert_eq!(
                world_ref.get::<Tonemapping>(world_cam).copied(),
                Some(Tonemapping::AgX),
                "{} world tonemapping",
                preset.label()
            );
            let grade = world_ref.get::<ColorGrading>(world_cam).expect("world grade");
            assert_eq!(
                grade.global.post_saturation,
                world_color_grading().global.post_saturation
            );
            assert_eq!(grade.midtones.saturation, world_color_grading().midtones.saturation);
        }
    }

    fn assert_hdr_pair(app: &mut App, world_cam: Entity, expect_hdr: bool, label: &str) {
        use bevy::post_process::bloom::Bloom;
        use bevy::camera::ClearColorConfig;

        // compiler-forced: removed World::iter_entities (deprecated since 0.17.0; the 0.17→0.18 guide does not name it).
        let world_hdr = {
            let world_ref = app.world();
            assert!(world_ref.get::<Camera>(world_cam).is_some(), "{label} world camera");
            world_ref.get::<Hdr>(world_cam).is_some()
        };
        assert_eq!(world_hdr, expect_hdr, "{label} world hdr");
        let mut ui_cams = app
            .world_mut()
            .query_filtered::<(&Camera, Has<Hdr>, Has<Bloom>), With<LivedUiCamera>>();
        let ui_rows: Vec<_> = ui_cams
            .iter(app.world())
            .map(|(cam, hdr, bloom)| {
                (
                    hdr,
                    cam.order,
                    matches!(cam.clear_color, ClearColorConfig::None),
                    bloom,
                )
            })
            .collect();
        let (ui_hdr, ui_order, ui_clear_none, bloom_on_ui) = ui_rows.first().copied().expect("ui camera");
        assert_eq!(ui_hdr, world_hdr, "{label} ui hdr");
        assert_eq!(ui_order, UI_CAMERA_ORDER, "{label}");
        assert!(ui_clear_none, "{label} clear");
        let mut msaa = app.world_mut().query::<&Msaa>();
        let samples: Vec<Msaa> = msaa.iter(app.world()).copied().collect();
        assert!(!samples.is_empty(), "{label} msaa");
        for sample in samples {
            assert!(soft_gpu_msaa_is_off(sample), "{label}");
        }
        assert!(!bloom_on_ui, "{label} bloom on ui");
        let world_bloom = app.world().get::<Bloom>(world_cam).is_some();
        assert_eq!(world_bloom, expect_hdr, "{label} world bloom");
    }

    /// CAPTURE-NO-UI-1 CN1–CN4. MinimalPlugins + UiAboveWorldPlugin, with CaptureNoUi inserted after the plugin (build inserts it from the env; no test sets the env).
    fn cn_app(no_ui: bool) -> App { let mut app = App::new(); app.add_plugins(MinimalPlugins).add_plugins(UiAboveWorldPlugin).insert_resource(CaptureNoUi(no_ui)); app }
    fn cn_cam(app: &mut App) -> (Entity, bool, isize, bool, bool) {
        let w = app.world_mut(); let e = w.query_filtered::<Entity, With<LivedUiCamera>>().single(w).unwrap(); let c = w.get::<Camera>(e).unwrap();
        (e, c.is_active, c.order, matches!(c.clear_color, ClearColorConfig::None), w.get::<IsDefaultUiCamera>(e).is_some())
    }
    #[test] fn capture_no_ui_1_cn1_flag_keeps_lived_camera_off_then_back_on() {
        let mut app = cn_app(true); (app.update(), app.update()); let (_, active, order, clear_none, marker) = cn_cam(&mut app);
        assert!(!active && order == UI_CAMERA_ORDER && clear_none && marker, "CN1 flag on: lived camera inactive, order 10, clear None, marker kept (active={active})");
        app.insert_resource(CaptureNoUi(false)); app.update(); assert!(cn_cam(&mut app).1, "CN1 flag off again: lived camera active");
    }
    #[test] fn capture_no_ui_1_cn2_flag_off_restores_planted_inactive() {
        let mut app = cn_app(false); (app.update(), app.update()); let e = cn_cam(&mut app).0;
        app.world_mut().get_mut::<Camera>(e).unwrap().is_active = false; app.update();
        assert!(cn_cam(&mut app).1, "CN2 flag off: planted inactive lived camera restored");
    }
    #[derive(Resource, Default)] struct CnTape(Vec<bool>);
    fn cn_tape(q: Query<Ref<Camera>, With<LivedUiCamera>>, mut t: ResMut<CnTape>) { t.0.extend(q.iter().map(|c| c.is_changed())); }
    #[test] fn capture_no_ui_1_cn3_lived_camera_quiet_under_both_flags() {
        for no_ui in [false, true] {
            let mut app = cn_app(no_ui); app.init_resource::<CnTape>().add_systems(Last, cn_tape); (app.update(), app.update());
            app.world_mut().resource_mut::<CnTape>().0.clear(); (app.update(), app.update(), app.update());
            assert_eq!(app.world().resource::<CnTape>().0, vec![false; 3], "CN3 no_ui={no_ui}: no per-frame Camera write");
        }
    }
    #[test] fn capture_no_ui_1_cn4_ui_routes_to_lived_camera_with_flag_on() {
        let mut app = cn_app(true);
        let world_cam = app.world_mut().spawn((Camera3d::default(), Camera { order: WORLD_CAMERA_ORDER, ..default() }, IsDefaultUiCamera)).id();
        let (root, plate) = (app.world_mut().spawn(Node::default()).id(), app.world_mut().spawn((Node::default(), LivedUiPlate)).id());
        (app.update(), app.update()); let lived = cn_cam(&mut app).0;
        let marked: Vec<Entity> = app.world_mut().query_filtered::<Entity, With<IsDefaultUiCamera>>().iter(app.world()).collect();
        let default_ui = bevy::ecs::system::RunSystemOnce::run_system_once(app.world_mut(), |d: bevy::ui::DefaultUiCamera| d.get()).unwrap();
        let targets = (app.world().get::<UiTargetCamera>(plate).map(|t| t.0), app.world().get::<UiTargetCamera>(root).is_none());
        assert!(world_cam != lived && marked == vec![lived] && default_ui == Some(lived) && targets == (Some(lived), true), "CN4 one IsDefaultUiCamera on the lived camera, DefaultUiCamera::get() is it, plate targets it, untargeted root stays untargeted");
    }

    // UI-ABOVE-WORLD-EDGE-TESTS-1
    use bevy::ecs::system::RunSystemOnce;

    fn uw1_count<F: bevy::ecs::query::QueryFilter>(world: &mut World) -> usize {
        world.query_filtered::<Entity, F>().iter(world).count()
    }

    fn uw1_ui_cam(world: &mut World) -> Entity {
        world
            .query_filtered::<Entity, With<LivedUiCamera>>()
            .single(world)
            .unwrap()
    }

    #[test]
    fn uw1_startup_spawns_one_lived_camera_above_the_yard_that_keeps_the_3d_clear() {
        let mut world = World::new();
        world.run_system_once(spawn_lived_ui_camera).unwrap();
        assert_eq!(uw1_count::<With<LivedUiCamera>>(&mut world), 1);
        let cam = uw1_ui_cam(&mut world);
        let camera = world.get::<Camera>(cam).unwrap();
        assert_eq!(camera.order, UI_CAMERA_ORDER);
        assert!(
            matches!(camera.clear_color, ClearColorConfig::None),
            "keeps the yard under it"
        );
        assert!(camera.is_active);
        assert!(
            world.get::<Camera2d>(cam).is_some(),
            "a 2D camera, not a second Camera3d"
        );
        assert!(world.get::<Camera3d>(cam).is_none());
        assert_eq!(*world.get::<Msaa>(cam).unwrap(), Msaa::Off);
        assert!(world.get::<IsDefaultUiCamera>(cam).is_some());
        assert_eq!(world.get::<Name>(cam).unwrap().as_str(), "LivedUiCamera");
    }

    #[test]
    fn uw1_a_missing_lived_camera_is_respawned_once_and_a_present_one_is_left_alone() {
        let mut world = World::new();
        world.run_system_once(ensure_lived_ui_camera).unwrap();
        assert_eq!(
            uw1_count::<With<LivedUiCamera>>(&mut world),
            1,
            "respawned after a Settled stomp"
        );
        let first = uw1_ui_cam(&mut world);
        assert_eq!(world.get::<Camera>(first).unwrap().order, UI_CAMERA_ORDER);
        assert!(world.get::<IsDefaultUiCamera>(first).is_some());
        world.run_system_once(ensure_lived_ui_camera).unwrap();
        world.run_system_once(ensure_lived_ui_camera).unwrap();
        assert_eq!(
            uw1_count::<With<LivedUiCamera>>(&mut world),
            1,
            "never a second one"
        );
        assert_eq!(uw1_ui_cam(&mut world), first, "the same camera");
        world.despawn(first);
        world.run_system_once(ensure_lived_ui_camera).unwrap();
        assert_eq!(
            uw1_count::<With<LivedUiCamera>>(&mut world),
            1,
            "and again after a despawn"
        );
    }

    #[test]
    fn uw1_every_camera_with_an_msaa_is_stamped_off_and_the_rest_are_left_be() {
        let mut world = World::new();
        let a = world.spawn(Msaa::Sample4).id();
        let b = world.spawn((Camera3d::default(), Msaa::Sample8)).id();
        let c = world.spawn(Msaa::Sample2).id();
        let d = world.spawn(Msaa::Off).id();
        let bare = world.spawn(Camera3d::default()).id();
        world.run_system_once(stamp_soft_gpu_msaa).unwrap();
        for e in [a, b, c, d] {
            assert_eq!(*world.get::<Msaa>(e).unwrap(), Msaa::Off, "{e:?}");
        }
        assert!(
            world.get::<Msaa>(bare).is_none() || *world.get::<Msaa>(bare).unwrap() == Msaa::Off
        );
    }

    #[test]
    fn uw1_msaa_that_is_already_off_is_not_written_again() {
        #[derive(Resource, Default)]
        struct Tape(Vec<bool>);
        fn probe(q: Query<Ref<Msaa>>, mut tape: ResMut<Tape>) {
            tape.0.extend(q.iter().map(|m| m.is_changed()));
        }
        let mut world = World::new();
        world.insert_resource(Tape::default());
        world.spawn(Msaa::Off);
        let mut schedule = Schedule::default();
        schedule.add_systems((stamp_soft_gpu_msaa, probe).chain());
        schedule.run(&mut world);
        schedule.run(&mut world);
        assert_eq!(
            world.resource::<Tape>().0,
            vec![true, false],
            "quiet once it is off"
        );
    }

    #[test]
    fn uw1_only_world_camera3ds_are_restamped_to_the_world_order() {
        let mut world = World::new();
        let high = world
            .spawn((
                Camera3d::default(),
                Camera {
                    order: 5,
                    ..default()
                },
            ))
            .id();
        let low = world
            .spawn((
                Camera3d::default(),
                Camera {
                    order: -3,
                    ..default()
                },
            ))
            .id();
        let right = world
            .spawn((
                Camera3d::default(),
                Camera {
                    order: WORLD_CAMERA_ORDER,
                    ..default()
                },
            ))
            .id();
        let flat = world
            .spawn((
                Camera2d,
                Camera {
                    order: 7,
                    ..default()
                },
            ))
            .id();
        let lived = world
            .spawn((
                Camera3d::default(),
                LivedUiCamera,
                Camera {
                    order: 9,
                    ..default()
                },
            ))
            .id();
        world.run_system_once(stamp_world_camera_order).unwrap();
        for e in [high, low, right] {
            assert_eq!(world.get::<Camera>(e).unwrap().order, WORLD_CAMERA_ORDER);
        }
        assert_eq!(
            world.get::<Camera>(flat).unwrap().order,
            7,
            "a 2D camera is not a world camera"
        );
        assert_eq!(
            world.get::<Camera>(lived).unwrap().order,
            9,
            "the lived camera is not touched here"
        );
    }

    #[test]
    fn uw1_the_lived_camera_is_restored_to_order_clear_and_active_and_gets_its_marker_back() {
        for (no_ui, want_active) in [(false, true), (true, false)] {
            let mut world = World::new();
            world.insert_resource(CaptureNoUi(no_ui));
            let cam = world
                .spawn((
                    LivedUiCamera,
                    Camera {
                        order: 99,
                        clear_color: ClearColorConfig::Default,
                        is_active: no_ui,
                        ..default()
                    },
                ))
                .id();
            let world_cam = world
                .spawn((
                    Camera3d::default(),
                    Camera {
                        order: 99,
                        ..default()
                    },
                ))
                .id();
            world.run_system_once(stamp_lived_ui_camera).unwrap();
            let camera = world.get::<Camera>(cam).unwrap();
            assert_eq!(camera.order, UI_CAMERA_ORDER, "no_ui={no_ui}");
            assert!(
                matches!(camera.clear_color, ClearColorConfig::None),
                "no_ui={no_ui}"
            );
            assert_eq!(camera.is_active, want_active, "no_ui={no_ui}");
            assert!(
                world.get::<IsDefaultUiCamera>(cam).is_some(),
                "marker restored, no_ui={no_ui}"
            );
            assert_eq!(
                world.get::<Camera>(world_cam).unwrap().order,
                99,
                "world camera untouched"
            );
            assert!(world.get::<IsDefaultUiCamera>(world_cam).is_none());
        }
    }

    #[test]
    fn uw1_a_world_camera_loses_the_default_ui_marker_and_the_lived_camera_keeps_it() {
        let mut world = World::new();
        let a = world.spawn((Camera3d::default(), IsDefaultUiCamera)).id();
        let b = world.spawn((Camera3d::default(), IsDefaultUiCamera)).id();
        let quiet = world.spawn(Camera3d::default()).id();
        let lived = world
            .spawn((Camera3d::default(), LivedUiCamera, IsDefaultUiCamera))
            .id();
        let flat = world.spawn((Camera2d, IsDefaultUiCamera)).id();
        world
            .run_system_once(strip_world_default_ui_camera)
            .unwrap();
        for e in [a, b, quiet] {
            assert!(world.get::<IsDefaultUiCamera>(e).is_none(), "{e:?}");
        }
        assert!(
            world.get::<IsDefaultUiCamera>(lived).is_some(),
            "the lived camera keeps it"
        );
        assert!(
            world.get::<IsDefaultUiCamera>(flat).is_some(),
            "a 2D camera is not a world Camera3d"
        );
    }

    fn uw1_hdr_world(world_hdrs: &[bool], ui_hdrs: &[bool]) -> (World, Vec<Entity>) {
        let mut world = World::new();
        for hdr in world_hdrs {
            let mut e = world.spawn(Camera3d::default());
            if *hdr {
                e.insert(Hdr);
            }
        }
        let uis = ui_hdrs
            .iter()
            .map(|hdr| {
                let mut e = world.spawn((Camera2d, LivedUiCamera));
                if *hdr {
                    e.insert(Hdr);
                }
                e.id()
            })
            .collect();
        (world, uis)
    }

    #[test]
    fn uw1_the_lived_camera_copies_hdr_on_and_off_from_the_one_world_camera() {
        for (world_hdr, ui_hdr) in [(true, false), (false, true), (true, true), (false, false)] {
            let (mut world, uis) = uw1_hdr_world(&[world_hdr], &[ui_hdr]);
            world.run_system_once(copy_lived_ui_hdr_from_world).unwrap();
            assert_eq!(
                world.get::<Hdr>(uis[0]).is_some(),
                world_hdr,
                "world {world_hdr} ui {ui_hdr}"
            );
        }
        let (mut world, uis) = uw1_hdr_world(&[true], &[false, false]);
        world.run_system_once(copy_lived_ui_hdr_from_world).unwrap();
        assert!(
            uis.iter().all(|e| world.get::<Hdr>(*e).is_some()),
            "every lived camera follows"
        );
    }

    #[test]
    fn uw1_without_exactly_one_world_camera_the_lived_hdr_is_left_alone() {
        for (world_hdrs, what) in [
            (vec![], "no world camera"),
            (vec![true, true], "two world cameras"),
        ] {
            let (mut world, uis) = uw1_hdr_world(&world_hdrs, &[false]);
            world.run_system_once(copy_lived_ui_hdr_from_world).unwrap();
            assert!(
                world.get::<Hdr>(uis[0]).is_none(),
                "{what}: not switched on"
            );
            let (mut world, uis) = uw1_hdr_world(&world_hdrs, &[true]);
            world.run_system_once(copy_lived_ui_hdr_from_world).unwrap();
            assert!(
                world.get::<Hdr>(uis[0]).is_some(),
                "{what}: not switched off"
            );
        }
    }

    #[test]
    fn uw1_lived_plates_are_bound_to_the_lived_camera_and_nothing_else_is() {
        let mut world = World::new();
        let ui = world.spawn((Camera2d, LivedUiCamera)).id();
        let other = world.spawn(Camera2d).id();
        let fresh = world.spawn((Node::default(), LivedUiPlate)).id();
        let second = world.spawn((Node::default(), LivedUiPlate)).id();
        let pinned = world
            .spawn((Node::default(), LivedUiPlate, UiTargetCamera(other)))
            .id();
        let plain = world.spawn(Node::default()).id();
        world.run_system_once(bind_lived_ui_plates).unwrap();
        assert_eq!(world.get::<UiTargetCamera>(fresh).unwrap().0, ui);
        assert_eq!(world.get::<UiTargetCamera>(second).unwrap().0, ui);
        assert_eq!(
            world.get::<UiTargetCamera>(pinned).unwrap().0,
            other,
            "an existing target is kept"
        );
        assert!(
            world.get::<UiTargetCamera>(plain).is_none(),
            "a non-plate node is not bound"
        );
    }

    #[test]
    fn uw1_plates_stay_unbound_without_exactly_one_lived_camera() {
        for cams in [0usize, 2] {
            let mut world = World::new();
            for _ in 0..cams {
                world.spawn((Camera2d, LivedUiCamera));
            }
            let plate = world.spawn((Node::default(), LivedUiPlate)).id();
            world.run_system_once(bind_lived_ui_plates).unwrap();
            assert!(
                world.get::<UiTargetCamera>(plate).is_none(),
                "{cams} lived cameras"
            );
        }
    }

    #[test]
    fn uw1_the_plugin_chain_repairs_a_stomped_yard_in_one_frame() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(UiAboveWorldPlugin)
            .insert_resource(CaptureNoUi(false));
        let world_cam = app
            .world_mut()
            .spawn((
                Camera3d::default(),
                Camera {
                    order: 4,
                    ..default()
                },
                Msaa::Sample4,
                IsDefaultUiCamera,
            ))
            .id();
        let plate = app.world_mut().spawn((Node::default(), LivedUiPlate)).id();
        app.update();
        app.update();
        let lived = uw1_ui_cam(app.world_mut());
        let w = app.world();
        assert_eq!(
            w.get::<Camera>(world_cam).unwrap().order,
            WORLD_CAMERA_ORDER
        );
        assert_eq!(*w.get::<Msaa>(world_cam).unwrap(), Msaa::Off);
        assert!(w.get::<IsDefaultUiCamera>(world_cam).is_none());
        assert!(w.get::<IsDefaultUiCamera>(lived).is_some());
        assert_eq!(w.get::<UiTargetCamera>(plate).unwrap().0, lived);
        app.world_mut().despawn(lived);
        app.update();
        app.update();
        let again = uw1_ui_cam(app.world_mut());
        assert_ne!(again, lived, "a new camera replaced the lost one");
        assert_eq!(
            app.world().get::<Camera>(again).unwrap().order,
            UI_CAMERA_ORDER
        );
    }
}
