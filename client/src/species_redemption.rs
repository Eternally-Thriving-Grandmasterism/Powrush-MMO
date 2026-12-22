//! Lived-hour species redemption v0 — Slice 12 (v23.2.16)
//!
//! After Witness, E Offer a tend — read-first mercy, not damage. Dies in Peace.
//! Contact: info@Rathor.ai

use bevy::prelude::*;

use shared::species_redemption::SpeciesRedemptionState;

use crate::coop_voice::VoiceYard;
use crate::title_screen::{TITLE_BORDER, TITLE_PLATE_BG, TITLE_TEXT_PRIMARY};
use crate::crownstone::CrownstoneYard;
use crate::first_harvest_epiphany::FirstHarvestEpiphany;
use crate::hour_sacred::HourSacred;
use crate::hud_anchor_registry::{HudSlab, REDEMPTION};
use crate::ledger_bind::LedgerYard;
use crate::soft_play_bindings;
use crate::thriving_moments::{fire_thriving, ThrivingKind, ThrivingMoments};

#[derive(Resource, Debug, Clone, Default)]
pub struct RedemptionYard {
    pub state: SpeciesRedemptionState,
}

#[derive(Component)]
struct RedemptionSlabRoot;
#[derive(Component)]
struct RedemptionSlabText;

pub struct SpeciesRedemptionPlugin;

impl Plugin for SpeciesRedemptionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RedemptionYard>()
            .add_systems(Startup, spawn_redemption_slab)
            .add_systems(PreUpdate, mark_redemption_near)
            .add_systems(Update, (handle_redemption.before(crate::crownstone::handle_crownstone), update_redemption_slab).after(crate::input::InputMapSet).before(crate::feel_move::raise_buffered_use));
    }
}

fn spawn_redemption_slab(mut commands: Commands) {
    commands
        .spawn((
            (
                Node {
                    position_type: PositionType::Absolute,
                    top: REDEMPTION.top(),
                    right: REDEMPTION.right(),
                    width: Val::Px(420.0),
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                    justify_content: JustifyContent::FlexStart,
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(TITLE_PLATE_BG),
                BorderColor::all(TITLE_BORDER),
                Visibility::Hidden,
            ),
            RedemptionSlabRoot,
            HudSlab(REDEMPTION.id),
        ))
        .with_children(|p| {
            p.spawn((
                (
Text::new(""),
TextFont { font_size: FontSize::Px(14.0 / 1.2), ..default() },
TextColor(TITLE_TEXT_PRIMARY),
),
                RedemptionSlabText,
            ));
        });
}

fn grove_live(hour: &HourSacred, stone: &CrownstoneYard) -> bool {
    hour.charter_skin_live() && stone.stone.witnessed
}

fn mark_redemption_near(
    hour: Res<HourSacred>,
    stone: Res<CrownstoneYard>,
    yard: Res<RedemptionYard>,
    voice: Res<VoiceYard>,
    ledger: Res<LedgerYard>,
    mut epi: ResMut<FirstHarvestEpiphany>,
) {
    epi.redemption_near = grove_live(&hour, &stone)
        && yard.state.events == 0
        && !voice.sash_open
        && !ledger.sash_open;
}

pub(crate) fn handle_redemption(
    keyboard: Res<ButtonInput<KeyCode>>,
    input: Option<Res<crate::input::PlayerInput>>,
    hour: Res<HourSacred>,
    stone: Res<CrownstoneYard>,
    voice: Res<VoiceYard>,
    ledger: Res<LedgerYard>,
    mut yard: ResMut<RedemptionYard>,
    mut moments: ResMut<ThrivingMoments>,
    time: Res<Time>,
    ctx: (Option<Res<crate::title_screen::LaunchDoor>>, Option<Res<crate::title_screen::HouseLabel>>, Option<Res<crate::licences_screen::LicencesScreen>>, Option<Res<crate::hex_travel::PlacesPlate>>),
) {
    if !grove_live(&hour, &stone) {
        return;
    }
    yard.state.reveal();
    if voice.sash_open || ledger.sash_open {
        return;
    }
    if crate::title_screen::keys_captured(ctx.0.as_deref(), ctx.1.as_deref(), ctx.2.as_deref(), ctx.3.as_deref()) || !(keyboard.just_pressed(soft_play_bindings::INTERACT) || input.as_ref().is_some_and(|i| i.interact)) {
        return;
    }
    let step = yard.state.offer_tend();
    if step == "tended" {
        fire_thriving(
            &mut moments,
            ThrivingKind::FirstRedemption,
            time.elapsed_secs_f64(),
        );
    }
}

fn update_redemption_slab(
    hour: Res<HourSacred>,
    stone: Res<CrownstoneYard>,
    yard: Res<RedemptionYard>,
    mut root: Query<&mut Visibility, With<RedemptionSlabRoot>>,
    mut text_q: Query<&mut Text, With<RedemptionSlabText>>,
) {
    let show = grove_live(&hour, &stone);
    for mut vis in &mut root {
        vis.set_if_neq(if show { Visibility::Visible } else { Visibility::Hidden });
    }
    if !show {
        return;
    }
    let line = yard.state.slab_line();
    for mut text in &mut text_q {
        if text.as_str() != line {
            **text = line.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::space_law::HexFlag;

    /// CARD HUD-ANCHOR-REGISTRY-2B — Redemption position is the registry. Style is the coded literal.
    #[test]
    fn redemption_style_byte_identical_to_coded_place() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_systems(Startup, spawn_redemption_slab);
        app.update();
        let mut q = app
            .world_mut()
            .query_filtered::<&Node, With<RedemptionSlabRoot>>();
        let style = q.single(app.world()).unwrap().clone();
        let coded = Node {
            position_type: PositionType::Absolute,
            top: Val::Px(204.0),
            right: Val::Px(16.0),
            width: Val::Px(420.0),
            padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
            justify_content: JustifyContent::FlexStart,
            border: UiRect::all(Val::Px(1.0)),
            ..default()
        };
        assert_eq!(style, coded);
        assert_eq!(style.top, REDEMPTION.top());
        assert_eq!(style.right, REDEMPTION.right());
        assert_eq!(style.margin, UiRect::default());
        assert_eq!(style.width, Val::Px(420.0));
    }

    #[test]
    fn peace_hides_grove() {
        let hour = HourSacred::default();
        assert_eq!(hour.hex(), HexFlag::Peace);
        let stone = CrownstoneYard::default();
        assert!(!grove_live(&hour, &stone));
    }

    /// YARD-SLAB-VIS-NEQ-1 YS1–YS6. Last tape of (Visibility, changed) on RedemptionSlabRoot over a MinimalPlugins app with update_redemption_slab only
    /// (plus HudLayoutPlugin, Classic and InYard for YS5/YS6); settle 2 then clear. Values and ticks only.
    #[derive(Resource, Default)]
    struct YsTape(Vec<(Visibility, bool)>);
    fn ys_tape(q: Query<Ref<Visibility>, With<RedemptionSlabRoot>>, mut t: ResMut<YsTape>) { t.0.extend(q.iter().map(|v| (*v, v.is_changed()))); }
    fn ys_run(app: &mut App, n: usize) -> Vec<(Visibility, bool)> { for _ in 0..n { app.update(); } std::mem::take(&mut app.world_mut().resource_mut::<YsTape>().0) }
    /// Live is charter live and witnessed = true; not live is the Peace default.
    fn ys_live(app: &mut App, live: bool) {
        let mut hour = HourSacred::default();
        if live { hour.session.charter_id = Some(String::new()); hour.session.hex = HexFlag::Frontier; }
        app.insert_resource(hour);
        app.world_mut().resource_mut::<CrownstoneYard>().stone.witnessed = live;
    }
    fn ys_app(live: bool, hud: bool) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).init_resource::<CrownstoneYard>().init_resource::<RedemptionYard>().init_resource::<YsTape>()
            .add_systems(Startup, spawn_redemption_slab).add_systems(Update, update_redemption_slab).add_systems(Last, ys_tape);
        if hud { app.add_plugins(crate::hud_presets::HudLayoutPlugin).insert_resource(crate::hud_presets::ActiveHudPreset { id: Some(crate::hud_presets::HudPresetId::Classic) }).insert_resource(crate::title_screen::LaunchDoor::InYard); }
        ys_live(&mut app, live);
        app.update(); app.update(); ys_run(&mut app, 0); app
    }
    const YS_H: (Visibility, bool) = (Visibility::Hidden, false);
    const YS_V: (Visibility, bool) = (Visibility::Visible, false);
    #[test] fn yard_slab_vis_neq_1_ys1_redemption_steady_hidden_in_peace() {
        let mut app = ys_app(false, false);
        assert_eq!(ys_run(&mut app, 3), vec![YS_H; 3], "YS1 Peace: slab steady Hidden, quiet");
    }
    #[test] fn yard_slab_vis_neq_1_ys2_redemption_steady_visible_when_live() {
        let mut app = ys_app(true, false);
        assert_eq!(ys_run(&mut app, 3), vec![YS_V; 3], "YS2 live: slab steady Visible, quiet");
    }
    #[test] fn yard_slab_vis_neq_1_ys3_redemption_flips_once_each_way() {
        let mut app = ys_app(false, false); ys_live(&mut app, true);
        assert_eq!(ys_run(&mut app, 2), vec![(Visibility::Visible, true), YS_V], "YS3 goes live: shows once, then quiet");
        ys_live(&mut app, false);
        assert_eq!(ys_run(&mut app, 2), vec![(Visibility::Hidden, true), YS_H], "YS3 back to Peace: hides once, then quiet");
    }
    #[test] fn yard_slab_vis_neq_1_ys4_redemption_direct_poke_restored_once() {
        let mut app = ys_app(false, false);
        let e = app.world_mut().query_filtered::<Entity, With<RedemptionSlabRoot>>().single(app.world()).unwrap();
        *app.world_mut().get_mut::<Visibility>(e).unwrap() = Visibility::Visible;
        assert_eq!(ys_run(&mut app, 2), vec![(Visibility::Hidden, true), YS_H], "YS4 direct Visible poke in Peace: restored once, then quiet");
    }
    #[test] fn yard_slab_vis_neq_1_ys5_redemption_classic_in_yard_live_ends_hidden() {
        let mut app = ys_app(true, true); let t = ys_run(&mut app, 3);
        assert!(t.len() == 3 && t.iter().all(|r| r.0 == Visibility::Hidden), "YS5 Classic InYard live: clean-suppressed slab ends Hidden every frame (values only, nil): {t:?}");
    }
    #[test] fn yard_slab_vis_neq_1_ys6_redemption_classic_in_yard_not_live_quiet() {
        let mut app = ys_app(false, true);
        assert_eq!(ys_run(&mut app, 3), vec![YS_H; 3], "YS6 Classic InYard not live: slab steady Hidden, quiet");
    }

    fn grove_app(inner: shared::local_settings::LocalSettings) -> App {
        let mut hour = HourSacred::default();
        hour.session.charter_id = Some(String::new());
        hour.session.hex = HexFlag::Frontier;
        let mut app = crate::heartwood_plaque::kh_sync::app(inner);
        app.insert_resource(hour).init_resource::<CrownstoneYard>().insert_resource(VoiceYard::default()).insert_resource(LedgerYard { board: shared::ledger_bind::LedgerBoard::default(), sash_open: false }).insert_resource(ThrivingMoments::default()).insert_resource(FirstHarvestEpiphany::default()).add_plugins(SpeciesRedemptionPlugin);
        app.world_mut().resource_mut::<CrownstoneYard>().stone.witnessed = true;
        app
    }
    fn grove_events(app: &App) -> u32 { app.world().resource::<RedemptionYard>().state.events }
    /// AMEND-88 PAD-USE-GROVE-1 G1. Pad South tends; no press, default E, rebound F, sash, South-off, and edit mode are the guards.
    #[test]
    fn grove_pad_1_g1_pad_south_tends() {
        use shared::local_settings::{LocalSettings, PeaceKey};
        let mut none = grove_app(LocalSettings::peace_defaults());
        none.update();
        assert_eq!(grove_events(&none), 0, "no press");
        let mut app = grove_app(LocalSettings::peace_defaults());
        crate::heartwood_plaque::kh_sync::south(&mut app);
        app.update();
        let state = &app.world().resource::<RedemptionYard>().state;
        assert_eq!((state.events, state.sylvaris), (1, 0.25), "pad South");
        let mut app = grove_app(LocalSettings::peace_defaults());
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(soft_play_bindings::INTERACT);
        app.update();
        assert_eq!(grove_events(&app), 1, "default E");
        let mut rebound = LocalSettings::peace_defaults();
        rebound.key_use = PeaceKey::F;
        let mut app = grove_app(rebound);
        crate::heartwood_plaque::kh_sync::key_f(&mut app);
        app.update();
        assert_eq!(grove_events(&app), 1, "rebound F");
        let mut sash = grove_app(LocalSettings::peace_defaults());
        sash.world_mut().resource_mut::<VoiceYard>().sash_open = true;
        crate::heartwood_plaque::kh_sync::south(&mut sash);
        sash.update();
        assert_eq!(grove_events(&sash), 0, "sash");
        let mut off = LocalSettings::peace_defaults();
        off.gamepad_south_use = false;
        let mut app = grove_app(off);
        crate::heartwood_plaque::kh_sync::south(&mut app);
        app.update();
        assert_eq!(grove_events(&app), 0, "South off");
        let mut app = grove_app(LocalSettings::peace_defaults());
        let mut edit = crate::hud_edit_mode::HudEditMode::default();
        edit.active = true;
        app.insert_resource(edit);
        crate::heartwood_plaque::kh_sync::south(&mut app);
        app.update();
        assert_eq!(grove_events(&app), 0, "edit mode");
    }
    /// G3 only. Same pieces as `kh_sync::app`, in client order: grove plugins, then `FeelMovePlugin` (lib.rs :271-273 before :315).
    fn grove_pad_1_g3_app(inner: shared::local_settings::LocalSettings) -> App {
        let mut hour = HourSacred::default();
        hour.session.charter_id = Some(String::new());
        hour.session.hex = HexFlag::Frontier;
        let mut stone = CrownstoneYard::default();
        stone.stone.witnessed = true;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<bevy::input::keyboard::KeyboardInput>()
            .add_message::<bevy::input::mouse::MouseButtonInput>()
            .add_message::<bevy::input::touch::TouchInput>()
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(crate::local_settings::LocalSettingsState { inner, dirty: false })
            .add_plugins(crate::input::InputPlugin)
            .insert_resource(hour)
            .insert_resource(stone)
            .insert_resource(VoiceYard::default())
            .insert_resource(LedgerYard { board: shared::ledger_bind::LedgerBoard::default(), sash_open: false })
            .insert_resource(ThrivingMoments::default())
            .insert_resource(FirstHarvestEpiphany::default())
            .add_plugins(SpeciesRedemptionPlugin)
            .add_plugins(crate::hybrid_matrix::HybridMatrixPlugin)
            .add_plugins(crate::feel_move::FeelMovePlugin)
            .edit_schedule(Update, |s| { s.set_executor(bevy::ecs::schedule::SingleThreadedExecutor::new()); });
        app
    }
    /// AMEND-88 PAD-USE-GROVE-1 G3. Both grove reads sit after input and before the Use buffer. A buffered pulse fires no beat.
    #[test]
    fn grove_pad_1_g3_reads_after_input_before_buffer() {
        use bevy::ecs::schedule::{IntoSystemSet, NodeId, Schedules};
        use bevy::ecs::system::{IntoSystem, System};
        let mut app = grove_pad_1_g3_app(shared::local_settings::LocalSettings::peace_defaults());
        let graph = app.world().resource::<Schedules>().get(Update).expect("Update").graph();
        let (map, raise) = (graph.system_sets.get_key(crate::input::InputMapSet.intern()), graph.system_sets.get_key(IntoSystemSet::into_system_set(crate::feel_move::raise_buffered_use).intern()));
        let dep = graph.dependency().graph();
        let redemption = graph.systems.iter().find_map(|(k, s, _)| (System::system_type(&**s) == IntoSystem::system_type_id(&handle_redemption)).then_some(k)).expect("handle_redemption");
        assert!(map.is_some_and(|set| dep.contains_edge(NodeId::Set(set), NodeId::System(redemption))), "G3 redemption after");
        assert!(raise.is_some_and(|set| dep.contains_edge(NodeId::System(redemption), NodeId::Set(set))), "G3 redemption before");
        let hybrid = graph.systems.iter().find_map(|(k, s, _)| (System::system_type(&**s) == IntoSystem::system_type_id(&crate::hybrid_matrix::handle_hybrid)).then_some(k)).expect("handle_hybrid");
        assert!(map.is_some_and(|set| dep.contains_edge(NodeId::Set(set), NodeId::System(hybrid))), "G3 hybrid after");
        assert!(raise.is_some_and(|set| dep.contains_edge(NodeId::System(hybrid), NodeId::Set(set))), "G3 hybrid before");
        app.update();
        let i = crate::heartwood_plaque::kh_sync::ord(&mut app, IntoSystem::system_type_id(&crate::input::handle_player_input));
        let r = crate::heartwood_plaque::kh_sync::ord(&mut app, IntoSystem::system_type_id(&handle_redemption));
        let h = crate::heartwood_plaque::kh_sync::ord(&mut app, IntoSystem::system_type_id(&crate::hybrid_matrix::handle_hybrid));
        let b = crate::heartwood_plaque::kh_sync::ord(&mut app, IntoSystem::system_type_id(&crate::feel_move::raise_buffered_use));
        assert!(i < r && r < b, "G3 redemption order {i} {r} {b}");
        assert!(i < h && h < b, "G3 hybrid order {i} {h} {b}");
        app.world_mut().resource_mut::<crate::feel_move::SimUsePulse>().fire = true;
        app.update();
        assert_eq!(grove_events(&app), 0, "G3 buffered Use fires no beat");
    }

    /// CROWNSTONE-ONE-PRESS-1. Client order: input, crownstone, grove, hybrid, then feel. Seat is already taken; the stone is not.
    fn one_press_1_app(inner: shared::local_settings::LocalSettings) -> App {
        use shared::embassy::Embassy;
        use shared::ledger_bind::LedgerBoard;
        use shared::space_law::{CharterKind, SpaceSession};
        let hour = HourSacred {
            session: SpaceSession { charter_id: Some("house-local".into()), hex: HexFlag::Frontier, kind: CharterKind::House, ..Default::default() },
            complete: true,
            hour_three_complete: true,
        };
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<bevy::input::keyboard::KeyboardInput>()
            .add_message::<bevy::input::mouse::MouseButtonInput>()
            .add_message::<bevy::input::touch::TouchInput>()
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(crate::local_settings::LocalSettingsState { inner, dirty: false })
            .add_plugins(crate::input::InputPlugin)
            .insert_resource(hour)
            .insert_resource(crate::embassy::EmbassyYard { embassy: Embassy { seated: true, ..Default::default() } })
            .insert_resource(CrownstoneYard::default())
            .insert_resource(VoiceYard::default())
            .insert_resource(LedgerYard { board: LedgerBoard::default(), sash_open: false })
            .insert_resource(ThrivingMoments::default())
            .insert_resource(FirstHarvestEpiphany::default())
            .add_plugins(crate::crownstone::CrownstonePlugin)
            .add_plugins(SpeciesRedemptionPlugin)
            .add_plugins(crate::hybrid_matrix::HybridMatrixPlugin)
            .add_plugins(crate::feel_move::FeelMovePlugin)
            .edit_schedule(Update, |s| { s.set_executor(bevy::ecs::schedule::SingleThreadedExecutor::new()); });
        app
    }
    fn one_press_1_flags(app: &App) -> (bool, u32, bool) {
        (
            app.world().resource::<CrownstoneYard>().stone.witnessed,
            app.world().resource::<RedemptionYard>().state.events,
            app.world().resource::<crate::hybrid_matrix::HybridYard>().matrix.attuned,
        )
    }
    fn one_press_1_release_e(app: &mut App) {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(soft_play_bindings::INTERACT);
        keys.clear();
    }
    /// One keyboard E advances one beat: witness, then tend, then attune.
    #[test]
    fn one_press_1_p1_keyboard_e_one_beat_per_press() {
        use shared::local_settings::LocalSettings;
        let mut app = one_press_1_app(LocalSettings::peace_defaults());
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(soft_play_bindings::INTERACT);
        app.update();
        let (witnessed, events, attuned) = one_press_1_flags(&app);
        assert!(witnessed && events == 0 && !attuned, "press 1");
        one_press_1_release_e(&mut app);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(soft_play_bindings::INTERACT);
        app.update();
        let (_, events, attuned) = one_press_1_flags(&app);
        assert!(events == 1 && !attuned, "press 2");
        one_press_1_release_e(&mut app);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(soft_play_bindings::INTERACT);
        app.update();
        assert!(one_press_1_flags(&app).2, "press 3");
    }
    fn one_press_1_repress_south(app: &mut App, pad: Entity) {
        {
            let mut gamepad = app.world_mut().get_mut::<Gamepad>(pad).unwrap();
            gamepad.digital_mut().release(GamepadButton::South);
            gamepad.digital_mut().clear();
            gamepad.digital_mut().press(GamepadButton::South);
        }
        app.update();
    }
    /// One pad South advances one beat: witness, then tend, then attune.
    #[test]
    fn one_press_1_p2_pad_south_one_beat_per_press() {
        use shared::local_settings::LocalSettings;
        let mut app = one_press_1_app(LocalSettings::peace_defaults());
        let pad = crate::heartwood_plaque::kh_sync::south(&mut app);
        app.update();
        let (witnessed, events, attuned) = one_press_1_flags(&app);
        assert!(witnessed && events == 0 && !attuned, "press 1");
        one_press_1_repress_south(&mut app, pad);
        let (_, events, attuned) = one_press_1_flags(&app);
        assert!(events == 1 && !attuned, "press 2");
        one_press_1_repress_south(&mut app, pad);
        assert!(one_press_1_flags(&app).2, "press 3");
    }
    /// hybrid → redemption → crownstone → embassy, read from the graph before any update.
    #[test]
    fn one_press_1_p3_chain_edges_in_graph() {
        use bevy::ecs::schedule::{IntoSystemSet, NodeId, Schedules};
        use bevy::ecs::system::{IntoSystem, System};
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(crate::input::InputPlugin)
            .add_plugins(crate::embassy::EmbassyPlugin)
            .add_plugins(crate::crownstone::CrownstonePlugin)
            .add_plugins(SpeciesRedemptionPlugin)
            .add_plugins(crate::hybrid_matrix::HybridMatrixPlugin)
            .add_plugins(crate::feel_move::FeelMovePlugin);
        let graph = app.world().resource::<Schedules>().get(Update).expect("Update").graph();
        let dep = graph.dependency().graph();
        let hybrid = graph.systems.iter().find_map(|(k, s, _)| (System::system_type(&**s) == IntoSystem::system_type_id(&crate::hybrid_matrix::handle_hybrid)).then_some(k)).expect("handle_hybrid");
        let redemption_set = graph.system_sets.get_key(IntoSystemSet::into_system_set(handle_redemption).intern());
        assert!(redemption_set.is_some_and(|set| dep.contains_edge(NodeId::System(hybrid), NodeId::Set(set))), "hybrid → redemption");
        let redemption = graph.systems.iter().find_map(|(k, s, _)| (System::system_type(&**s) == IntoSystem::system_type_id(&handle_redemption)).then_some(k)).expect("handle_redemption");
        let crown_set = graph.system_sets.get_key(IntoSystemSet::into_system_set(crate::crownstone::handle_crownstone).intern());
        assert!(crown_set.is_some_and(|set| dep.contains_edge(NodeId::System(redemption), NodeId::Set(set))), "redemption → crownstone");
        let crown = graph.systems.iter().find_map(|(k, s, _)| (System::system_type(&**s) == IntoSystem::system_type_id(&crate::crownstone::handle_crownstone)).then_some(k)).expect("handle_crownstone");
        let embassy_set = graph.system_sets.get_key(IntoSystemSet::into_system_set(crate::embassy::handle_embassy).intern());
        assert!(embassy_set.is_some_and(|set| dep.contains_edge(NodeId::System(crown), NodeId::Set(set))), "crownstone → embassy");
    }
    /// One E on a lamp-live Proof Pack seats the embassy and does not witness.
    #[test]
    fn one_press_1_p4_seat_does_not_witness() {
        use crate::hour_sacred::{try_mark_hour_two_held, try_plant_house, try_ridge_tab};
        use shared::fabricator::Fabricator;
        use shared::local_settings::LocalSettings;
        use shared::vertical_factory::VerticalFactory;
        let mut hour = HourSacred { session: shared::space_law::SpaceSession::default(), complete: false, hour_three_complete: false };
        let mut vf = VerticalFactory::default();
        assert!(try_ridge_tab(&mut hour, true) && try_plant_house(&mut hour, &mut vf) && try_mark_hour_two_held(&mut hour, true, true));
        hour.hour_three_complete = true;
        let mut fab = Fabricator::default();
        for step in ["planted", "crafted", "unlocked"] { assert_eq!(fab.craft_next(), step); }
        let mut app = one_press_1_app(LocalSettings::peace_defaults());
        app.insert_resource(hour)
            .insert_resource(crate::fabricator::FabricatorYard { fab, bench_glow: 0.0 })
            .insert_resource(crate::embassy::EmbassyYard { embassy: shared::embassy::Embassy { seated: false, ..Default::default() } })
            .add_plugins(crate::embassy::EmbassyPlugin);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(soft_play_bindings::INTERACT);
        app.update();
        let seated = app.world().resource::<crate::embassy::EmbassyYard>().embassy.seated;
        assert!(seated && !one_press_1_flags(&app).0, "p4 seat does not witness");
    }
}
