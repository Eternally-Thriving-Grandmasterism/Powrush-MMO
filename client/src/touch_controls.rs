//! Touch / on-screen sticks overlay (I0 — INPUT_CANON).
//!
//! Left virtual stick + right Use + top-right Pause / Settings / Q / L.
//! Hit targets ≥ 44 logical px. Shown only when `on_screen_sticks` resolves on
//! (`on`, or `auto` + last pointer Touch). **Hidden on pure mouse Title.**
//! Entire overlay culls when Title / pause / Settings / L / Q / I plates open
//! (same spirit as light_gen cull). Buttons consume press (no camera look).
//! No second Camera3d — LivedUiPlate + ui_order law. Soft GPU first-class.
//! Contact: info@Rathor.ai

use bevy::prelude::*;

use crate::input::{overlay_sticks_visible, InputMapSet, LastPointerKind, PlayerInput};
use crate::local_settings::LocalSettingsState;
use crate::title_screen::{HouseLabel, LaunchDoor, TITLE_BORDER, TITLE_BTN_ACTIVE_BG, TITLE_BTN_BG, TITLE_BTN_FG, TITLE_PLATE_BG, TITLE_TEXT_PRIMARY};
use crate::ui_above_world::{LivedUiPlate, LIVED_UI_Z_LEDGER};

/// Minimum touch target (logical px) — INPUT_CANON ≥44dp.
pub const TOUCH_HIT_MIN: f32 = 44.0;

#[derive(Component)]
pub(crate) struct TouchOverlayRoot;

/// The left stick zone's gap from the screen's bottom edge and its square size, logical px.
pub(crate) const STICK_ZONE_BOTTOM_PX: f32 = 24.0;
pub(crate) const STICK_ZONE_PX: f32 = 120.0;

#[derive(Component)]
struct TouchUseBtn;

#[derive(Component)]
struct TouchPauseBtn;

#[derive(Component)]
struct TouchQBtn;

#[derive(Component)]
struct TouchLBtn;

#[derive(Component)]
struct TouchStickZone;

/// Virtual left-stick state (normalized −1..1).
#[derive(Resource, Debug, Default, Clone, Copy)]
pub struct TouchStickState {
    pub axis: Vec2,
    pub active: bool,
}

pub struct TouchControlsPlugin;

impl Plugin for TouchControlsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TouchStickState>()
            .add_systems(Startup, spawn_touch_overlay)
            .add_systems(
                Update,
                (
                    sync_touch_overlay_visibility,
                    touch_overlay_button_clicks.run_if(crate::age_gate::age_gate_clear),
                    touch_stick_drag,
                )
                    .after(InputMapSet),
            );
    }
}

fn spawn_touch_overlay(mut commands: Commands) {
    commands
        .spawn((
            (
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                // state: fully transparent full-screen hit root — no plate drawn.
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
                Visibility::Hidden,
            ),
GlobalZIndex(LIVED_UI_Z_LEDGER - 1),
            TouchOverlayRoot,
            LivedUiPlate,
            Name::new("TouchOverlay"),
        ))
        .with_children(|root| {
            // Left stick zone (bottom-left)
            root.spawn((
                (
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(24.0),
                        bottom: Val::Px(STICK_ZONE_BOTTOM_PX),
                        width: Val::Px(STICK_ZONE_PX),
                        height: Val::Px(STICK_ZONE_PX),
                        border: UiRect::all(Val::Px(2.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    // state: overlay stays see-through over play
                    BackgroundColor(TITLE_PLATE_BG.with_alpha(0.45)),
                    BorderColor::all(TITLE_BORDER.with_alpha(0.55)),
                ),
                TouchStickZone,
                Interaction::default(),
            ))
            .with_children(|z| {
                z.spawn((
Text::new("+"),
TextFont { font_size: FontSize::Px(22.0 / 1.2), ..default() },
TextColor(TITLE_TEXT_PRIMARY),
));
            });

            // Right Use (≥44px)
            spawn_overlay_btn(
                root,
                "Use",
                TouchUseBtn,
                UiRect {
                    right: Val::Px(28.0),
                    bottom: Val::Px(36.0),
                    ..default()
                },
                // state: overlay stays see-through over play
                TITLE_BTN_ACTIVE_BG.with_alpha(0.72),
            );

            // Top-right cluster: Pause / Q / L
            spawn_overlay_btn(
                root,
                "‖",
                TouchPauseBtn,
                UiRect {
                    right: Val::Px(24.0),
                    top: Val::Px(24.0),
                    ..default()
                },
                // state: overlay stays see-through over play
                TITLE_BTN_BG.with_alpha(0.75),
            );
            spawn_overlay_btn(
                root,
                "Q",
                TouchQBtn,
                UiRect {
                    right: Val::Px(24.0),
                    top: Val::Px(24.0 + TOUCH_HIT_MIN + 8.0),
                    ..default()
                },
                // state: overlay stays see-through over play
                TITLE_BTN_BG.with_alpha(0.75),
            );
            spawn_overlay_btn(
                root,
                "L",
                TouchLBtn,
                UiRect {
                    right: Val::Px(24.0),
                    top: Val::Px(24.0 + 2.0 * (TOUCH_HIT_MIN + 8.0)),
                    ..default()
                },
                // state: overlay stays see-through over play
                TITLE_BTN_BG.with_alpha(0.75),
            );
        });
}

fn spawn_overlay_btn<B: Component>(
    p: &mut ChildSpawnerCommands,
    label: &str,
    marker: B,
    inset: UiRect,
    bg: Color,
) {
    p.spawn((
        (
            bevy::ui_widgets::Button, Interaction::default(),
            Node {
                position_type: PositionType::Absolute,
                left: inset.left,
                right: inset.right,
                top: inset.top,
                bottom: inset.bottom,
                width: Val::Px(TOUCH_HIT_MIN),
                height: Val::Px(TOUCH_HIT_MIN),
                min_width: Val::Px(TOUCH_HIT_MIN),
                min_height: Val::Px(TOUCH_HIT_MIN),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.5)),
                ..default()
            },
            // state: overlay stays see-through over play
            BorderColor::all(TITLE_BORDER.with_alpha(0.65)),
            BackgroundColor(bg),
        ),
        marker,
        crate::peace_audio::NoUiClick,
    ))
    .with_children(|b| {
        b.spawn((
Text::new(label),
TextFont { font_size: FontSize::Px(15.0 / 1.2), ..default() },
TextColor(TITLE_BTN_FG),
));
    });
}

/// Same cull spirit as light_gen: hide overlay when any lived plate is open.
pub fn overlay_should_cull(
    title_open: bool,
    pause_or_settings: bool,
    ledger_open: bool,
    q_hint: bool,
    inventory_open: bool,
) -> bool {
    title_open || pause_or_settings || ledger_open || q_hint || inventory_open
}

fn sync_touch_overlay_visibility(
    settings: Res<LocalSettingsState>,
    last: Res<LastPointerKind>,
    door: Res<LaunchDoor>,
    house: Res<HouseLabel>,
    places: Option<Res<crate::hex_travel::PlacesPlate>>,
    ledger: Option<Res<crate::ledger_bind::LedgerYard>>,
    inv: Option<Res<crate::human_inventory::HumanInventory>>,
    factory: Option<Res<crate::vertical_factory::FactoryYard>>,
    edit: Option<Res<crate::hud_edit_mode::HudEditMode>>,
    mut roots: Query<&mut Visibility, With<TouchOverlayRoot>>,
    mut stick: ResMut<TouchStickState>,
) {
    let title_open = matches!(
        *door,
        LaunchDoor::Title | LaunchDoor::NameHouse | LaunchDoor::HouseDress
    );
    let pause = house.settings_open
        || places.map(|p| crate::hex_travel::places_culls_sticks(&p)).unwrap_or(false)
        || edit.as_ref().is_some_and(|mode| mode.active);
    let ledger_open = ledger.map(|l| l.sash_open).unwrap_or(false);
    let inv_open = inv.map(|i| i.open).unwrap_or(false);
    let q_hint = factory
        .map(|f| f.factory.founded && !f.factory.tutorial_complete())
        .unwrap_or(false);
    let cull = overlay_should_cull(title_open, pause, ledger_open, q_hint, inv_open);
    let want = !cull && overlay_sticks_visible(&settings.inner, *last);

    let vis = if want {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    for mut v in &mut roots {
        if *v != vis {
            *v = vis;
        }
    }
    if !want {
        stick.axis = Vec2::ZERO;
        stick.active = false;
    }
}

fn touch_overlay_button_clicks(
    mut player_input: ResMut<PlayerInput>,
    mut house: ResMut<HouseLabel>,
    door: Res<LaunchDoor>,
    mut places: Option<ResMut<crate::hex_travel::PlacesPlate>>,
    use_q: Query<&Interaction, (Changed<Interaction>, With<TouchUseBtn>)>,
    pause_q: Query<&Interaction, (Changed<Interaction>, With<TouchPauseBtn>)>,
    q_q: Query<&Interaction, (Changed<Interaction>, With<TouchQBtn>)>,
    l_q: Query<&Interaction, (Changed<Interaction>, With<TouchLBtn>)>,
) {
    for i in &use_q {
        if *i == Interaction::Pressed {
            // Same Use verb as E / South — one edge this frame.
            player_input.interact = true;
        }
    }
    for i in &pause_q {
        if *i == Interaction::Pressed {
            // Same as Esc / Start when InYard; on Title also toggles settings plate.
            if crate::title_screen::apply_yard_pause_press(
                *door,
                &mut house,
                places.as_deref_mut(),
            ) {
                continue;
            }
            if *door == LaunchDoor::Title {
                house.settings_open = !house.settings_open;
            }
        }
    }
    for i in &q_q {
        if *i == Interaction::Pressed {
            player_input.sheet_q = true;
        }
    }
    for i in &l_q {
        if *i == Interaction::Pressed {
            player_input.sheet_l = true;
        }
    }
}

fn touch_stick_drag(
    roots: Query<&Visibility, With<TouchOverlayRoot>>,
    zones: Query<(&Interaction, &ComputedNode, &bevy::ui::UiGlobalTransform), With<TouchStickZone>>,
    windows: Query<&Window>,
    touches: Res<Touches>,
    mut stick: ResMut<TouchStickState>,
    mut player_input: ResMut<PlayerInput>,
) {
    let visible = roots.iter().any(|v| *v == Visibility::Visible);
    if !visible {
        stick.axis = Vec2::ZERO;
        stick.active = false;
        return;
    }

    let Ok(window) = windows.single() else {
        return;
    };
    // TOUCH-STICK-ZONE-1. UI nodes carry `UiGlobalTransform` (physical px, node centre), not
    // `GlobalTransform`, so the old query matched no zone and the stick never moved. Cursor and
    // touch positions are logical px; scale them to physical before the zone test.
    let scale = window.scale_factor();
    let cursor = window.physical_cursor_position();

    for (interaction, node, gt) in &zones {
        let mut pointer: Option<Vec2> = None;
        // STICK-HOVER-1. A mouse that only hovers the zone does not steer: only a pressed button
        // (or a touch, below) does.
        if *interaction == Interaction::Pressed {
            pointer = cursor;
        }
        // Only a touch that started on this zone drives it; a press on a button elsewhere does not.
        let zone_touch = touches.iter().find(|t| node.contains_point(*gt, t.start_position() * scale));
        if let Some(touch) = zone_touch {
            pointer = Some(touch.position() * scale);
        }

        if let Some(pos) = pointer {
            if *interaction != Interaction::None || zone_touch.is_some() {
                let Some(local) = node.normalize_point(*gt, pos) else { continue };
                let delta = local * 2.0;
                // UI Y grows down; movement Y grows up.
                let axis = Vec2::new(delta.x, -delta.y).clamp(Vec2::splat(-1.0), Vec2::splat(1.0));
                let dead = 0.18;
                let axis = if axis.length() < dead {
                    Vec2::ZERO
                } else {
                    axis
                };
                stick.axis = axis;
                stick.active = axis != Vec2::ZERO;
                if stick.active {
                    let mut m = player_input.movement + axis;
                    if m.length_squared() > 1.0 {
                        m = m.normalize();
                    }
                    player_input.movement = m;
                }
                return;
            }
        }
    }
    stick.axis = Vec2::ZERO;
    stick.active = false;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::LastPointerKind;
    use shared::local_settings::LocalSettings;

    #[test]
    fn hit_targets_meet_44dp() {
        assert!(TOUCH_HIT_MIN >= 44.0);
    }

    #[test]
    fn cull_hides_on_any_plate() {
        assert!(!overlay_should_cull(false, false, false, false, false));
        assert!(overlay_should_cull(true, false, false, false, false));
        assert!(overlay_should_cull(false, true, false, false, false));
        assert!(overlay_should_cull(false, false, true, false, false));
        assert!(overlay_should_cull(false, false, false, true, false));
        assert!(overlay_should_cull(false, false, false, false, true));
    }

    #[test]
    fn mouse_title_keeps_overlay_off_by_default() {
        let s = LocalSettings::peace_defaults();
        assert!(!overlay_sticks_visible(&s, LastPointerKind::Mouse));
        // Even if not culled, auto+mouse ⇒ hidden (Title click-clean).
        assert!(
            overlay_should_cull(true, false, false, false, false)
                || !overlay_sticks_visible(&s, LastPointerKind::Mouse)
        );
    }

    fn quiet_house(settings_open: bool) -> crate::title_screen::HouseLabel {
        crate::title_screen::HouseLabel {
            house: shared::house_name::HouseName::default(),
            persist_present: false,
            hour_two_held: false,
            book_held: false,
            settings_open,
            draft: String::new(),
            naming_offered: false,
            seals_offered: false,
        }
    }

    fn touch_app(editing: bool) -> App {
        let mut settings = LocalSettings::peace_defaults();
        settings.on_screen_sticks = "on".into();
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(bevy::input::InputPlugin)
            .add_plugins(crate::input::InputPlugin)
            .insert_resource(LocalSettingsState {
                inner: settings,
                dirty: false,
            })
            .insert_resource(LastPointerKind::Touch)
            .insert_resource(LaunchDoor::InYard)
            .insert_resource(quiet_house(false))
            .add_plugins(TouchControlsPlugin);
        let mut mode = crate::hud_edit_mode::HudEditMode::default();
        mode.active = editing;
        app.insert_resource(mode);
        app
    }

    /// Q14. Edit mode culls the touch overlay the same way a pause plate does.
    #[test]
    fn edit_mode_culls_the_touch_overlay() {
        let mut shown = touch_app(false);
        shown.update();
        let mut vis = shown
            .world_mut()
            .query_filtered::<&Visibility, With<TouchOverlayRoot>>();
        assert_eq!(
            vis.iter(shown.world()).copied().next(),
            Some(Visibility::Visible)
        );

        let mut app = touch_app(true);
        app.update();
        let mut hidden = app
            .world_mut()
            .query_filtered::<&Visibility, With<TouchOverlayRoot>>();
        assert_eq!(
            hidden.iter(app.world()).copied().next(),
            Some(Visibility::Hidden)
        );
    }

    /// TOUCH-STICK-ZONE-1. A visible overlay, one window, and the stick zone laid out by hand
    /// (MinimalPlugins runs no UI layout): 120 px square, centre at (100, 700), scale 1.
    fn stick_app() -> (App, Entity) {
        let mut app = touch_app(false);
        let win = app.world_mut().spawn(Window::default()).id();
        app.update();
        let mut zones = app.world_mut().query_filtered::<Entity, With<TouchStickZone>>();
        let zone = zones.single(app.world()).unwrap();
        app.world_mut().entity_mut(zone).insert((
            ComputedNode { size: Vec2::splat(120.0), inverse_scale_factor: 1.0, ..default() },
            bevy::ui::UiGlobalTransform::from_translation(Vec2::new(100.0, 700.0)),
        ));
        (app, win)
    }

    fn touch_down(app: &mut App, win: Entity, at: Vec2) {
        app.world_mut().write_message(bevy::input::touch::TouchInput {
            phase: bevy::input::touch::TouchPhase::Started,
            position: at,
            window: win,
            force: None,
            id: 7,
        });
        app.update();
    }

    /// TOUCH-STICK-ZONE-1. A touch on the right half of the stick zone pushes the stick right.
    #[test]
    fn tsz1_a_touch_on_the_zone_moves_the_stick() {
        let (mut app, win) = stick_app();
        touch_down(&mut app, win, Vec2::new(150.0, 700.0));
        let stick = *app.world().resource::<TouchStickState>();
        assert!(stick.active, "a touch on the stick zone did not move the stick: {stick:?}");
        assert!(stick.axis.x > 0.5 && stick.axis.y.abs() < 0.01, "axis {:?}", stick.axis);
    }

    /// TOUCH-STICK-ZONE-1. A touch that starts off the zone (a button, the sky) leaves the stick still.
    #[test]
    fn tsz1_a_touch_off_the_zone_leaves_the_stick_still() {
        let (mut app, win) = stick_app();
        touch_down(&mut app, win, Vec2::new(1000.0, 300.0));
        let stick = *app.world().resource::<TouchStickState>();
        assert!(!stick.active && stick.axis == Vec2::ZERO, "a touch off the zone moved the stick: {stick:?}");
    }

    /// TOUCH-STICK-SCALE-1. A phone-like window at scale 2.0. The stick zone is laid out in physical
    /// px the way bevy_ui lays it out: 240 px square, centre at (200, 1400) physical, which is
    /// (100, 700) logical. Touch and cursor positions arrive in logical px.
    fn stick_app_at_scale_2() -> (App, Entity) {
        let mut app = touch_app(false);
        let window = Window {
            resolution: bevy::window::WindowResolution::new(1280, 1600).with_scale_factor_override(2.0),
            ..default()
        };
        let win = app.world_mut().spawn(window).id();
        app.update();
        let mut zones = app.world_mut().query_filtered::<Entity, With<TouchStickZone>>();
        let zone = zones.single(app.world()).unwrap();
        app.world_mut().entity_mut(zone).insert((
            ComputedNode { size: Vec2::splat(240.0), inverse_scale_factor: 0.5, ..default() },
            bevy::ui::UiGlobalTransform::from_translation(Vec2::new(200.0, 1400.0)),
        ));
        (app, win)
    }

    fn touch_phase(app: &mut App, win: Entity, phase: bevy::input::touch::TouchPhase, at: Vec2) {
        app.world_mut().write_message(bevy::input::touch::TouchInput { phase, position: at, window: win, force: None, id: 9 });
        app.update();
    }

    /// TOUCH-STICK-SCALE-1. At scale 2.0 a touch on the right half of the zone (logical (150, 700),
    /// physical (300, 1400)) pushes the stick right. Unscaled, (150, 700) is off the zone.
    #[test]
    fn tss1_scale_2_touch_on_the_zone_moves_the_stick() {
        let (mut app, win) = stick_app_at_scale_2();
        touch_phase(&mut app, win, bevy::input::touch::TouchPhase::Started, Vec2::new(150.0, 700.0));
        let stick = *app.world().resource::<TouchStickState>();
        assert!(stick.active, "a scale-2 touch on the zone did not move the stick: {stick:?}");
        assert!((stick.axis.x - 100.0 / 120.0).abs() < 0.01 && stick.axis.y.abs() < 0.01, "axis {:?}", stick.axis);
    }

    /// TOUCH-STICK-SCALE-1. At scale 2.0 a touch that started on the zone and slid off it keeps
    /// steering; the start is judged in physical px too.
    #[test]
    fn tss1_scale_2_drag_off_the_zone_keeps_steering() {
        let (mut app, win) = stick_app_at_scale_2();
        touch_phase(&mut app, win, bevy::input::touch::TouchPhase::Started, Vec2::new(100.0, 700.0));
        touch_phase(&mut app, win, bevy::input::touch::TouchPhase::Moved, Vec2::new(100.0, 600.0));
        let stick = *app.world().resource::<TouchStickState>();
        assert!(stick.active, "a scale-2 drag that left the zone stopped the stick: {stick:?}");
        assert!(stick.axis.x.abs() < 0.01 && (stick.axis.y - 1.0).abs() < 0.01, "axis {:?}", stick.axis);
    }

    /// TOUCH-STICK-SCALE-1. At scale 2.0 the mouse path reads the physical cursor: a press on the
    /// zone's left half (logical (60, 700)) pushes the stick left.
    #[test]
    fn tss1_scale_2_cursor_press_reads_physical_px() {
        let (mut app, _win) = stick_app_at_scale_2();
        {
            let mut windows = app.world_mut().query::<&mut Window>();
            windows.single_mut(app.world_mut()).unwrap().set_cursor_position(Some(Vec2::new(60.0, 700.0)));
            let mut zones = app.world_mut().query_filtered::<&mut Interaction, With<TouchStickZone>>();
            *zones.single_mut(app.world_mut()).unwrap() = Interaction::Pressed;
        }
        app.update();
        let stick = *app.world().resource::<TouchStickState>();
        assert!(stick.active, "a scale-2 cursor press on the zone did not move the stick: {stick:?}");
        assert!((stick.axis.x + 80.0 / 120.0).abs() < 0.01 && stick.axis.y.abs() < 0.01, "axis {:?}", stick.axis);
    }

    /// Q17. A touch sheet-Q or Use press does not survive the edit-mode clear.
    #[test]
    fn edit_mode_clears_touch_sheet_q_and_use() {
        let _dir = crate::hud_edit_mode::DirGuard::new();
        let mut app = App::new();
        let mut settings = LocalSettings::peace_defaults();
        settings.on_screen_sticks = "on".into();
        app.add_plugins(MinimalPlugins)
            .add_plugins(bevy::input::InputPlugin)
            .add_plugins(crate::input::InputPlugin)
            .add_plugins(TouchControlsPlugin)
            .add_plugins(crate::hud_edit_mode::HudEditModePlugin)
            .insert_resource(LocalSettingsState {
                inner: settings,
                dirty: false,
            })
            .insert_resource(LastPointerKind::Touch)
            .insert_resource(LaunchDoor::InYard)
            .insert_resource(quiet_house(false));
        app.world_mut().resource_mut::<crate::hud_edit_mode::HudEditMode>().active = true;
        crate::test_env::single_thread(&mut app);
        app.update();
        {
            let mut use_btn = app
                .world_mut()
                .query_filtered::<&mut Interaction, With<TouchUseBtn>>();
            *use_btn.single_mut(app.world_mut()).unwrap() = Interaction::Pressed;
            let mut sheet = app
                .world_mut()
                .query_filtered::<&mut Interaction, With<TouchQBtn>>();
            *sheet.single_mut(app.world_mut()).unwrap() = Interaction::Pressed;
        }
        app.update();
        let input = app.world().resource::<PlayerInput>();
        assert!(!input.sheet_q);
        assert!(!input.interact);
        assert!(!input.pause_toggle);
        let mut roots = app
            .world_mut()
            .query_filtered::<&Visibility, With<TouchOverlayRoot>>();
        assert_eq!(
            roots.iter(app.world()).copied().next(),
            Some(Visibility::Hidden)
        );
    }

    fn press_touch_pause(app: &mut App) {
        for state in [Interaction::None, Interaction::Pressed] {
            let mut btn = app
                .world_mut()
                .query_filtered::<&mut Interaction, With<TouchPauseBtn>>();
            *btn.single_mut(app.world_mut()).unwrap() = state;
        }
        app.update();
    }

    /// Touch pause toggles yard settings again once `AgeGate.open` is false.
    #[test]
    fn touch_overlay_pause_works_again_once_age_gate_closes() {
        let mut app = touch_app(false);
        app.insert_resource(crate::age_gate::AgeGate { open: true });
        app.update();
        press_touch_pause(&mut app);
        assert!(!app.world().resource::<HouseLabel>().settings_open);
        app.world_mut()
            .resource_mut::<crate::age_gate::AgeGate>()
            .open = false;
        press_touch_pause(&mut app);
        assert!(app.world().resource::<HouseLabel>().settings_open);
    }

    /// STICK-HOVER-1. The stick zone with the mouse state set by hand: the zone's `Interaction`
    /// and the window cursor (logical px, scale 1; the zone's centre is (100, 700)).
    fn set_zone_mouse(app: &mut App, interaction: Interaction, cursor: Vec2) {
        {
            let mut windows = app.world_mut().query::<&mut Window>();
            windows.single_mut(app.world_mut()).unwrap().set_cursor_position(Some(cursor));
        }
        let mut zones = app.world_mut().query_filtered::<&mut Interaction, With<TouchStickZone>>();
        *zones.single_mut(app.world_mut()).unwrap() = interaction;
    }

    /// STICK-HOVER-1. A mouse that only hovers the right half of the zone leaves the stick still.
    #[test]
    fn sh1_a_hovering_mouse_does_not_steer_the_stick() {
        let (mut app, _win) = stick_app();
        set_zone_mouse(&mut app, Interaction::Hovered, Vec2::new(150.0, 700.0));
        app.update();
        let stick = *app.world().resource::<TouchStickState>();
        assert!(!stick.active && stick.axis == Vec2::ZERO, "a hovering mouse steered the stick: {stick:?}");
    }

    /// STICK-HOVER-1. A pressed mouse button on the right half pushes the stick right, and when the
    /// button comes up (the zone is only hovered again) the stick stops.
    #[test]
    fn sh1_a_pressed_mouse_button_steers_until_it_is_released() {
        let (mut app, _win) = stick_app();
        set_zone_mouse(&mut app, Interaction::Pressed, Vec2::new(150.0, 700.0));
        app.update();
        let stick = *app.world().resource::<TouchStickState>();
        assert!(stick.active, "a pressed mouse button on the zone did not move the stick: {stick:?}");
        assert!(stick.axis.x > 0.5 && stick.axis.y.abs() < 0.01, "axis {:?}", stick.axis);
        set_zone_mouse(&mut app, Interaction::Hovered, Vec2::new(150.0, 700.0));
        app.update();
        let stick = *app.world().resource::<TouchStickState>();
        assert!(!stick.active && stick.axis == Vec2::ZERO, "the stick kept steering after the release: {stick:?}");
    }

    /// STICK-HOVER-1. A touch that started off the zone, with the mouse hovering the zone, does not steer.
    #[test]
    fn sh1_hover_plus_a_touch_elsewhere_leaves_the_stick_still() {
        let (mut app, win) = stick_app();
        set_zone_mouse(&mut app, Interaction::Hovered, Vec2::new(150.0, 700.0));
        touch_down(&mut app, win, Vec2::new(1000.0, 300.0));
        let stick = *app.world().resource::<TouchStickState>();
        assert!(!stick.active && stick.axis == Vec2::ZERO, "hover plus a touch elsewhere steered the stick: {stick:?}");
    }

    /// STICK-HOVER-1. A touch that started on the zone still steers, from the touch position and not
    /// the cursor, whatever the mouse is doing.
    #[test]
    fn sh1_a_zone_touch_steers_from_the_touch_not_the_cursor() {
        let (mut app, win) = stick_app();
        set_zone_mouse(&mut app, Interaction::Hovered, Vec2::new(50.0, 700.0));
        touch_down(&mut app, win, Vec2::new(150.0, 700.0));
        let stick = *app.world().resource::<TouchStickState>();
        assert!(stick.active, "a zone touch did not move the stick: {stick:?}");
        assert!(stick.axis.x > 0.5 && stick.axis.y.abs() < 0.01, "axis {:?}", stick.axis);
    }
}
