//! CARD BOOT-SPLASH-1 — a skippable, text-only splash above every boot overlay.
//! Two lines in order, then the usual boot. Any key, mouse click, touch or pad button skips it.
//! No audio, no assets. The strings, size, colours and timing are PLACEHOLDERS reserved to Sherif.
//! While it is open the title and age-gate input are held, like the age gate holds them. Absent resource counts as clear.
//! Off when `POWRUSH_Q2_FRAME`, a `ScriptTimeline` or `POWRUSH_CAPTURE_NO_UI` is set, so scripted and headless boots reach Title as today.
use bevy::prelude::*;
use bevy::ui::FocusPolicy;
use crate::input::ScriptTimeline;
use crate::title_screen::{TITLE_DIM_BG, TITLE_TEXT_PRIMARY};
use crate::ui_above_world::{CaptureNoUi, LivedUiPlate};
/// PLACEHOLDER copy: company, then game.
pub const SPLASH_LINES: [&str; 2] = ["Autonomicity Games Inc.", "Powrush"];
/// PLACEHOLDER: seconds each line shows. 3.0 s in all.
pub const SPLASH_LINE_SECS: f32 = 1.5;
/// Above the loading panel (200) and the age gate (133).
const SPLASH_Z: i32 = 210;
const SPLASH_PX: f32 = 40.0;
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct BootSplash { pub open: bool, pub elapsed: f32, done: bool }
#[derive(Component)] struct SplashRoot;
#[derive(Component)] struct SplashText;
/// Absent resource counts as clear, so a schedule without this plugin plays as today.
pub fn splash_clear(splash: Option<Res<BootSplash>>) -> bool { splash.is_none_or(|splash| !splash.open) }
fn splash_enabled(q2_frame_set: bool, scripted: bool, no_ui: bool) -> bool { !(q2_frame_set || scripted || no_ui) }
/// The line due at `elapsed` seconds, or `None` once both have shown.
pub fn splash_line(elapsed: f32) -> Option<&'static str> { SPLASH_LINES.get((elapsed.max(0.0) / SPLASH_LINE_SECS) as usize).copied() }
pub struct BootSplashPlugin;
impl Plugin for BootSplashPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, boot_splash_open)
            .add_systems(Update, (sync_boot_splash_ui_scale, boot_splash_step).run_if(resource_exists::<BootSplash>))
            .add_systems(PostUpdate, boot_splash_close.run_if(resource_exists::<BootSplash>));
    }
}
fn splash_compensated_px(ui_scale: Option<&UiScale>) -> f32 {
    let eff = crate::hud_scale::sanitized_ui_scale(ui_scale);
    SPLASH_PX / eff
}
fn boot_splash_open(mut commands: Commands, script: Option<Res<ScriptTimeline>>, no_ui: Option<Res<CaptureNoUi>>, ui_scale: Option<Res<UiScale>>) {
    let open = splash_enabled(std::env::var_os("POWRUSH_Q2_FRAME").is_some(), script.is_some(), no_ui.is_some_and(|no_ui| no_ui.0));
    commands.insert_resource(BootSplash { open, ..default() });
    if !open { return; }
    let px = splash_compensated_px(ui_scale.as_deref());
    commands.spawn((
        Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
        BackgroundColor(TITLE_DIM_BG), FocusPolicy::Block, GlobalZIndex(SPLASH_Z), SplashRoot, LivedUiPlate,
    )).with_children(|root| {
        root.spawn((Text::new(SPLASH_LINES[0]), TextFont { font_size: FontSize::Px(px), ..default() }, TextColor(TITLE_TEXT_PRIMARY), SplashText));
    });
}
fn sync_boot_splash_ui_scale(ui_scale: Option<Res<UiScale>>, mut texts: Query<&mut TextFont, With<SplashText>>) {
    let want = splash_compensated_px(ui_scale.as_deref());
    for mut font in &mut texts {
        match font.font_size {
            FontSize::Px(cur) if (cur - want).abs() <= 1e-3 => {}
            _ => font.font_size = FontSize::Px(want),
        }
    }
}
fn boot_splash_step(
    mut splash: ResMut<BootSplash>, time: Res<Time<Real>>, keys: Res<ButtonInput<KeyCode>>, mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>, pads: Query<&Gamepad>, mut texts: Query<&mut Text, With<SplashText>>,
) {
    if !splash.open || splash.done { return; }
    splash.elapsed += time.delta_secs();
    let skip = keys.get_just_pressed().next().is_some() || mouse.get_just_pressed().next().is_some() || touches.any_just_pressed()
        || pads.iter().any(|pad| pad.get_just_pressed().next().is_some());
    match splash_line(splash.elapsed) {
        Some(line) if !skip => for mut text in &mut texts { if text.as_str() != line { **text = line.to_string(); } },
        _ => splash.done = true,
    }
}
/// Closes in PostUpdate, so the press that skips is still held back from Title and the age gate this frame.
fn boot_splash_close(mut commands: Commands, mut splash: ResMut<BootSplash>, roots: Query<Entity, With<SplashRoot>>) {
    if splash.open && splash.done {
        splash.open = false;
        for entity in &roots { commands.entity(entity).despawn(); }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::gamepad::{GamepadConnection, GamepadConnectionEvent, RawGamepadButtonChangedEvent, RawGamepadEvent};
    use bevy::input::keyboard::{Key, KeyboardInput};
    use bevy::input::{mouse::MouseButtonInput, touch::{TouchInput, TouchPhase}, ButtonState};
    use bevy::time::TimeUpdateStrategy;
    #[derive(Resource, Default)] struct Probe(u32);
    fn probe(mut n: ResMut<Probe>) { n.0 += 1; }
    fn splash_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::input::InputPlugin, BootSplashPlugin)).init_resource::<Probe>().add_systems(Update, probe.run_if(crate::age_gate::age_gate_clear));
        app.insert_resource(crate::age_gate::AgeGate { open: false });
        app
    }
    fn tick(app: &mut App, dt: f32) { app.insert_resource(TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f32(dt))); app.update(); }
    fn shown(app: &mut App) -> Vec<String> { app.world_mut().query_filtered::<&Text, With<SplashText>>().iter(app.world()).map(|t| t.as_str().to_string()).collect() }
    fn roots(app: &mut App) -> usize { app.world_mut().query_filtered::<(), With<SplashRoot>>().iter(app.world()).count() }
    fn is_open(app: &App) -> bool { app.world().resource::<BootSplash>().open }
    #[test]
    fn splash_line_runs_company_then_game_then_none() {
        assert_eq!(SPLASH_LINES, ["Autonomicity Games Inc.", "Powrush"]);
        assert_eq!([0.0, 1.49, 1.5, 2.99].map(splash_line), [Some(SPLASH_LINES[0]), Some(SPLASH_LINES[0]), Some(SPLASH_LINES[1]), Some(SPLASH_LINES[1])]);
        assert_eq!((splash_line(3.0), splash_line(99.0), splash_line(-1.0)), (None, None, Some(SPLASH_LINES[0])));
        assert!(SPLASH_Z > 200 && SPLASH_Z > crate::ui_above_world::LIVED_UI_Z_PAUSE + 3, "above the loading panel and the age gate");
        assert!(!splash_enabled(true, false, false) && !splash_enabled(false, true, false) && !splash_enabled(false, false, true) && splash_enabled(false, false, false));
    }
    /// Presence first: one root, one text node, the gate open, before any order or timing is compared.
    #[test]
    fn splash_shows_company_then_game_holds_title_input_then_ends_by_itself() {
        let mut app = splash_app();
        tick(&mut app, 0.0);
        assert_eq!((roots(&mut app), shown(&mut app).len(), app.world().get_resource::<BootSplash>().is_some()), (1, 1, true), "fixture: splash spawned");
        assert!(is_open(&app), "fixture: gate open");
        let before = app.world().resource::<Probe>().0;
        assert_eq!(shown(&mut app), [SPLASH_LINES[0]]);
        for _ in 0..10 { tick(&mut app, 0.1); }
        assert_eq!(shown(&mut app), [SPLASH_LINES[0]], "company line at 1.0 s");
        for _ in 0..10 { tick(&mut app, 0.1); }
        assert_eq!(shown(&mut app), [SPLASH_LINES[1]], "game line at 2.0 s");
        assert!(is_open(&app) && app.world().resource::<Probe>().0 == before, "Title-side systems held while it shows");
        for _ in 0..12 { tick(&mut app, 0.1); }
        assert!(!is_open(&app) && roots(&mut app) == 0 && shown(&mut app).is_empty(), "gone after both lines");
        assert!(app.world().resource::<Probe>().0 > before, "Title-side systems run again");
    }
    /// Each input kind skips, and the press that skips is not also seen by Title-side systems.
    #[test]
    fn any_key_click_touch_or_pad_button_skips_and_is_not_passed_on() {
        for kind in 0..4 {
            let mut app = splash_app();
            tick(&mut app, 0.0);
            tick(&mut app, 0.1);
            assert!(is_open(&app) && roots(&mut app) == 1, "fixture {kind}: splash up and no input yet");
            let before = app.world().resource::<Probe>().0;
            let pad = app.world_mut().spawn_empty().id();
            app.world_mut().write_message(GamepadConnectionEvent::new(pad, GamepadConnection::Connected { name: "pad".into(), vendor_id: None, product_id: None }));
            tick(&mut app, 0.1);
            match kind {
                0 => { app.world_mut().write_message(KeyboardInput { key_code: KeyCode::ArrowUp, logical_key: Key::ArrowUp, state: ButtonState::Pressed, repeat: false, text: None, window: Entity::PLACEHOLDER }); }
                1 => { app.world_mut().write_message(MouseButtonInput { button: MouseButton::Left, state: ButtonState::Pressed, window: Entity::PLACEHOLDER }); }
                2 => { app.world_mut().write_message(TouchInput { phase: TouchPhase::Started, position: Vec2::ZERO, window: Entity::PLACEHOLDER, force: None, id: 1 }); }
                _ => { app.world_mut().write_message(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(pad, GamepadButton::South, 1.0))); }
            }
            tick(&mut app, 0.1);
            assert!(!is_open(&app) && roots(&mut app) == 0, "kind {kind} skips");
            assert_eq!(app.world().resource::<Probe>().0, before, "kind {kind}: the skipping frame is held back from Title");
            tick(&mut app, 0.1);
            assert!(app.world().resource::<Probe>().0 > before, "kind {kind}: Title-side systems run the next frame");
        }
    }
    /// A capture boot (no UI camera) does not open it; the script and `POWRUSH_Q2_FRAME` cases are `splash_enabled` above.
    #[test]
    fn the_no_ui_flag_leaves_the_splash_shut() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::input::InputPlugin, BootSplashPlugin)).insert_resource(CaptureNoUi(true));
        app.update();
        assert_eq!((app.world().get_resource::<BootSplash>().map(|s| s.open), roots(&mut app)), (Some(false), 0));
    }
    /// HUD-SCALE-1: splash text keeps today's rendered size at UiScale 0.7, 1.0 and 2.0.
    #[test]
    fn splash_node_size_is_invariant_across_ui_scale() {
        use bevy::camera::{ComputedCameraValues, RenderTargetInfo};
        let measure = |scale: f32| -> (f32, Vec2) {
            let mut app = App::new();
            app.add_plugins((
                MinimalPlugins,
                bevy::asset::AssetPlugin::default(),
                bevy::image::ImagePlugin::default(),
                bevy::input::InputPlugin,
                bevy::text::TextPlugin,
                bevy::ui::UiPlugin,
                crate::ui_font::UiFontPlugin,
                BootSplashPlugin,
            ))
            .init_asset::<TextureAtlasLayout>()
            .add_message::<bevy::picking::pointer::PointerInput>()
            .add_message::<bevy::picking::backend::PointerHits>()
            .init_resource::<bevy::picking::hover::HoverMap>()
            .init_resource::<bevy::picking::events::PointerState>();
            app.world_mut().spawn((
                Camera2d,
                Camera {
                    computed: ComputedCameraValues {
                        target_info: Some(RenderTargetInfo {
                            physical_size: UVec2::new(1920, 1080),
                            scale_factor: 1.0,
                        }),
                        ..default()
                    },
                    ..default()
                },
            ));
            app.world_mut().resource_mut::<UiScale>().0 = scale;
            app.update();
            app.update();
            let world = app.world_mut();
            let (font, cn) = world.query_filtered::<(&TextFont, &ComputedNode), With<SplashText>>().single(world).expect("SplashText");
            let FontSize::Px(px) = font.font_size else { panic!("expected Px") };
            (px * scale, cn.size())
        };
        let (eff1, size1) = measure(1.0);
        assert!((eff1 - SPLASH_PX).abs() < 1e-3);
        assert!(size1.x > 0.0 && size1.y > 0.0, "expected non-zero splash text layout: {size1:?}");
        for s in [0.7_f32, 2.0] {
            let (eff, size) = measure(s);
            assert!((eff - SPLASH_PX).abs() < 1e-3, "effective font at scale {s}: {eff}");
            assert!((size.x - size1.x).abs() <= 4.0 && (size.y - size1.y).abs() <= 4.0,
                "splash node size drifted at scale {s}: got {size:?} vs baseline {size1:?}");
        }
    }
}
