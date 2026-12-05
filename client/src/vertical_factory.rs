//! Lived-hour Charter tutorial — Slice 3 (v23.2.7) + door hint (v23.2.28) + pack (v23.2.29)
//!
//! Q on Frontier: found House, then extractor → depot → hauler → two stops → arrival.
//! After-D3: Q plate shows Seal · … when house seals are dressed (heritage string only).
//! Peace slab speaks Tab only after a first-hour allocate.
//!
//! CARD FLESH-FACTORY-SLAB — the existing factory `slab_line` may name the Place
//! (`HexTravelState::chip_name`). Absent travel keeps each slab byte for byte.
//! No gold. No Market. No second HUD.
//! Peak memory, cited: walked · tended · week was the bill · yard remembered.
//!
//! Contact: info@Rathor.ai

use bevy::prelude::*;

use shared::hour_two::HourTwoPack;
use shared::space_law::{HexFlag, SpaceSession};
use shared::vertical_factory::VerticalFactory;

use crate::hour_sacred::{read_hour_two_json, HourSacred};
use crate::hud_anchor_registry::{HudSlab, FACTORY};
use crate::title_screen::{TITLE_BORDER, TITLE_PLATE_BG, TITLE_TEXT_PRIMARY};
use crate::lived_hour_bind::LivedHourBind;
use crate::soft_play_bindings;
use crate::input::{InputMapSet, PlayerInput};
use crate::thriving_moments::{fire_thriving, ThrivingKind, ThrivingMoments};
use crate::title_screen::HouseLabel;
use shared::pause_ledger_face::{lethal_sign_row, q_plate_seal_line, HEX_ADMITS_HARM};

/// CARD FLESH-FACTORY-SLAB — `{place} · {slab}` when a chip is present.
/// `None` returns the bare slab. One string. No second widget.
fn factory_slab_line(bare: &str, place: Option<&str>) -> String {
    match place {
        Some(place) => format!("{place} · {bare}"),
        None => bare.to_string(),
    }
}

/// Client wrap. Shared `VerticalFactory` stays Bevy-free (same as HourSacred / SpaceSession).
#[derive(Resource, Debug, Clone)]
pub struct FactoryYard {
    pub factory: VerticalFactory,
}

impl Default for FactoryYard {
    fn default() -> Self {
        if let Some(raw) = read_hour_two_json() {
            return Self {
                factory: HourTwoPack::from_json(&raw).factory,
            };
        }
        Self {
            factory: VerticalFactory::default(),
        }
    }
}

#[derive(Component)]
struct FactorySlabRoot;
#[derive(Component)]
struct FactorySlabText;

pub struct VerticalFactoryPlugin;

impl Plugin for VerticalFactoryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FactoryYard>()
            .add_systems(Startup, spawn_factory_slab)
            .add_systems(Update, (handle_factory_q, update_factory_slab).after(InputMapSet));
    }
}

fn spawn_factory_slab(mut commands: Commands) {
    commands
        .spawn((
            (
                Node {
                    position_type: PositionType::Absolute,
                    top: FACTORY.top(),
                    left: FACTORY.left(),
                    width: Val::Px(520.0),
                    margin: FACTORY.margin(),
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(TITLE_PLATE_BG),
                BorderColor::all(TITLE_BORDER),
                Visibility::Hidden,
            ),
            FactorySlabRoot,
            HudSlab(FACTORY.id),
        ))
        .with_children(|p| {
            p.spawn((
                (
Text::new(""),
TextFont { font_size: FontSize::Px(14.0 / 1.2), ..default() },
TextColor(TITLE_TEXT_PRIMARY),
),
                FactorySlabText,
            ));
        });
}

fn handle_factory_q(
    keyboard: Res<ButtonInput<KeyCode>>,
    player_input: Res<PlayerInput>,
    mut hour: ResMut<HourSacred>,
    mut yard: ResMut<FactoryYard>,
    mut moments: ResMut<ThrivingMoments>,
    ctx: (Option<Res<crate::title_screen::LaunchDoor>>, Option<Res<crate::title_screen::HouseLabel>>, Option<Res<crate::licences_screen::LicencesScreen>>, Option<Res<crate::hex_travel::PlacesPlate>>),
    time: Res<Time>,
) {
    // Q / pad West — house / factory face (INPUT_CANON sheets).
    if crate::title_screen::keys_captured(ctx.0.as_deref(), ctx.1.as_deref(), ctx.2.as_deref(), ctx.3.as_deref()) || !(keyboard.just_pressed(soft_play_bindings::BUILD_WHEEL) || player_input.sheet_q) {
        return;
    }
    if crate::hour_sacred::try_plant_house(&mut hour, &mut yard.factory) {
        return;
    }
    if hour.hex() == HexFlag::Peace || !hour.charter_skin_live() {
        return;
    }
    // Slice 7: after the crate arrives, Q is the fabricator wheel.
    if yard.factory.tutorial_complete() {
        return;
    }
    let step = yard.factory.advance();
    if step == "arrived" {
        fire_thriving(
            &mut moments,
            ThrivingKind::FirstArrival,
            time.elapsed_secs_f64(),
        );
    }
}

fn update_factory_slab(
    hour: Res<HourSacred>,
    yard: Res<FactoryYard>,
    evidence: Option<Res<crate::infra_spill::EvidenceYard>>,
    ledger: Option<Res<crate::ledger_bind::LedgerYard>>,
    bind: Option<Res<LivedHourBind>>,
    house_label: Option<Res<HouseLabel>>,
    travel: Option<Res<crate::hex_travel::HexTravelState>>,
    mut root: Query<&mut Visibility, With<FactorySlabRoot>>,
    mut text_q: Query<&mut Text, With<FactorySlabText>>,
) {
    let ready = bind
        .as_ref()
        .map(|b| {
            SpaceSession::hour_two_door_ready(b.hour.allocation.flow, b.hour.allocation.reserve)
        })
        .unwrap_or(false);
    let settled = hour.complete
        || ledger
            .as_ref()
            .and_then(|l| l.board.open())
            .map(|c| c.state == shared::ledger_bind::ContractState::Settled)
            .unwrap_or(false);
    let declared = bind
        .as_ref()
        .map(|b| b.standing.declared_lethal)
        .unwrap_or(false);
    let pack = HourTwoPack {
        v: shared::hour_two::HOUR_TWO_V,
        session: hour.session.clone(),
        factory: yard.factory.clone(),
        witness: evidence
            .map(|e| e.witness.clone())
            .unwrap_or_default(),
        board: ledger.map(|l| l.board.clone()).unwrap_or_default(),
        fabricator: Default::default(),
        embassy: Default::default(),
        complete: hour.complete,
        hour_three_complete: hour.hour_three_complete,
    };
    let show = hour.hex() != HexFlag::Peace || ready || pack.complete;
    for mut vis in &mut root {
        vis.set_if_neq(if show { Visibility::Visible } else { Visibility::Hidden });
    }
    if !show {
        return;
    }
    let mut line = if (pack.complete && (yard.factory.tutorial_complete()
        || !hour.charter_skin_live()))
        || hour.hex() == HexFlag::Peace || hour.session.peace_visitor_on_frontier()
    {
        pack.line(ready).to_string()
    } else {
        factory_slab_line(
            &yard.factory.slab_line(),
            travel.as_ref().map(|state| state.chip_name()),
        )
    };
    // After-D3 comfort: show current seal on Q plate when dressed.
    if let Some(hl) = house_label.as_ref() {
        if let Some(seal) = q_plate_seal_line(&hl.house) {
            if !line.contains("Seal ·") {
                line = format!("{line} · {seal}");
            }
        }
    }
    // L1 hex sign — Settled + book only. Wait copy stays on Ledger/Settings, not Q.
    if settled && hour.hour_three_complete {
        let sign = lethal_sign_row(true, true, true, declared);
        if !line.contains(HEX_ADMITS_HARM) {
            line = format!("{line} · {sign}");
        }
    }
    for mut text in &mut text_q {
        if text.as_str() != line {
            **text = line.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// CARD HUD-ANCHOR-REGISTRY-2B — Factory position is the registry, Style is the coded literal.
    #[test]
    fn factory_style_byte_identical_to_coded_place() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_systems(Startup, spawn_factory_slab);
        app.update();
        let mut q = app
            .world_mut()
            .query_filtered::<&Node, With<FactorySlabRoot>>();
        let style = q.single(app.world()).unwrap().clone();
        let coded = Node {
            position_type: PositionType::Absolute,
            top: Val::Px(16.0),
            left: Val::Percent(50.0),
            width: Val::Px(520.0),
            margin: UiRect::left(Val::Px(-260.0)),
            padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
            justify_content: JustifyContent::Center,
            border: UiRect::all(Val::Px(1.0)),
            ..default()
        };
        assert_eq!(style, coded);
        assert_eq!(style.top, FACTORY.top());
        assert_eq!(style.left, FACTORY.left());
        assert_eq!(style.margin, FACTORY.margin());
        assert_eq!(style.width, Val::Px(FACTORY.width));
    }

    #[test]
    fn peace_does_not_found() {
        let hour = HourSacred {
            session: SpaceSession::default(),
            complete: false,
            hour_three_complete: false,
        };
        assert_eq!(hour.hex(), HexFlag::Peace);
        let yard = FactoryYard {
            factory: VerticalFactory::default(),
        };
        assert!(!yard.factory.founded);
    }

    /// Playtest H2-Q: the Q key in Peace is a no-op for founding.
    #[test]
    fn q_key_on_peace_does_not_found() {
        use bevy::input::keyboard::{Key, KeyboardInput};
        use bevy::input::ButtonState;
        use bevy::input::InputPlugin as BevyInputPlugin;
        use crate::input::PlayerInput;
        use crate::thriving_moments::ThrivingMoments;

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(BevyInputPlugin);
        app.insert_resource(HourSacred {
            session: SpaceSession::default(),
            complete: false,
            hour_three_complete: false,
        });
        app.insert_resource(FactoryYard {
            factory: VerticalFactory::default(),
        });
        app.insert_resource(PlayerInput::default());
        app.insert_resource(ThrivingMoments::default());
        app.add_systems(Update, handle_factory_q);
        app.update();

        let window = Entity::PLACEHOLDER;
        app.world_mut().write_message(KeyboardInput {
            key_code: soft_play_bindings::BUILD_WHEEL,
            logical_key: Key::Character("q".into()),
            state: ButtonState::Pressed,
            repeat: false,
            text: None,
            window,
        });
        app.update();

        assert_eq!(app.world().resource::<HourSacred>().hex(), HexFlag::Peace);
        assert!(!app.world().resource::<FactoryYard>().factory.founded);
        assert!(!app.world().resource::<HourSacred>().charter_skin_live());
    }

    /// Playtest H2-Q: Q on the visitor ridge plants house-local.
    #[test]
    fn q_key_off_peace_plants_house() {
        use bevy::input::keyboard::{Key, KeyboardInput};
        use bevy::input::ButtonState;
        use bevy::input::InputPlugin as BevyInputPlugin;
        use crate::hour_sacred::try_ridge_tab;
        use crate::input::PlayerInput;
        use crate::thriving_moments::ThrivingMoments;

        let mut hour = HourSacred {
            session: SpaceSession::default(),
            complete: false,
            hour_three_complete: false,
        };
        assert!(try_ridge_tab(&mut hour, true));

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(BevyInputPlugin);
        app.insert_resource(hour);
        app.insert_resource(FactoryYard {
            factory: VerticalFactory::default(),
        });
        app.insert_resource(PlayerInput::default());
        app.insert_resource(ThrivingMoments::default());
        app.add_systems(Update, handle_factory_q);
        app.update();

        let window = Entity::PLACEHOLDER;
        app.world_mut().write_message(KeyboardInput {
            key_code: soft_play_bindings::BUILD_WHEEL,
            logical_key: Key::Character("q".into()),
            state: ButtonState::Pressed,
            repeat: false,
            text: None,
            window,
        });
        app.update();

        let hour = app.world().resource::<HourSacred>();
        assert!(hour.charter_skin_live());
        assert_eq!(hour.session.charter_id.as_deref(), Some("house-local"));
        assert!(app.world().resource::<FactoryYard>().factory.founded);
    }

    #[test]
    fn q_plate_seal_line_when_dressed() {
        use shared::house_name::{HouseName, SEAL_WELL};
        let mut house = HouseName::default();
        house.skip();
        assert!(q_plate_seal_line(&house).is_none());
        house.set_seals(&[SEAL_WELL]);
        house.confirm_seals();
        assert_eq!(q_plate_seal_line(&house).as_deref(), Some("Seal · Well"));
    }

    #[test]
    fn q_plate_hex_sign_only_after_settled_and_book() {
        use shared::pause_ledger_face::{HEX_ADMITS_HARM_OFF, LEDGER_WAITS};
        assert_eq!(
            lethal_sign_row(false, false, false, false),
            shared::pause_ledger_face::NOT_YOUR_CHARTER
        );
        assert_eq!(lethal_sign_row(true, false, true, false), LEDGER_WAITS);
        assert_eq!(
            lethal_sign_row(true, true, true, false),
            HEX_ADMITS_HARM_OFF
        );
        assert_eq!(lethal_sign_row(true, true, true, true), HEX_ADMITS_HARM);
    }

    /// CARD FLESH-FACTORY-SLAB — Place prefixes the Q slab; no travel keeps it exact.
    #[test]
    fn flesh_factory_slab_names_chip_or_keeps_slab() {
        use shared::hex_travel::PlaceId;

        let plant = "Q plant a House stake (Frontier)";
        let unfounded = VerticalFactory::default();
        assert_eq!(unfounded.slab_line(), plant);
        assert_eq!(factory_slab_line(&unfounded.slab_line(), None), plant);

        let mut founded = VerticalFactory::default();
        founded.found_house();
        let next = "Q next · reserve 3 · nodes 0 · stops 0";
        assert_eq!(founded.slab_line(), next);
        assert_eq!(factory_slab_line(&founded.slab_line(), None), next);

        let cases = [
            (PlaceId::Sanctuary, "Sanctuary Prime"),
            (PlaceId::Heartwood, "Heartwood"),
            (PlaceId::Depths, "Depths"),
        ];
        for (id, name) in cases {
            assert_eq!(id.chip_name(), name);
            let travel = crate::hex_travel::HexTravelState { current: id };
            assert_eq!(travel.chip_name(), id.chip_name());
            let chip = travel.chip_name();
            assert_eq!(
                factory_slab_line(plant, Some(chip)),
                format!("{name} · {plant}")
            );
            assert_eq!(
                factory_slab_line(next, Some(chip)),
                format!("{name} · {next}")
            );
        }

        for sample in [
            factory_slab_line(plant, Some(PlaceId::Sanctuary.chip_name())),
            factory_slab_line(next, Some(PlaceId::Heartwood.chip_name())),
            factory_slab_line(plant, Some(PlaceId::Depths.chip_name())),
            factory_slab_line(plant, None),
            factory_slab_line(next, None),
        ] {
            let low = sample.to_lowercase();
            assert!(!low.contains("gold"), "{sample}");
            assert!(!low.contains("market"), "{sample}");
            assert!(!low.contains("xp"), "{sample}");
            assert!(!low.contains("hud"), "{sample}");
            assert!(!low.contains("online"), "{sample}");
            assert!(!sample.contains("Threshold"), "{sample}");
        }
    }

    fn held_hour(plant: bool) -> (HourSacred, VerticalFactory) {
        use crate::hour_sacred::{try_mark_hour_two_held, try_plant_house, try_ridge_tab};
        let mut hour = HourSacred::default();
        assert!(try_ridge_tab(&mut hour, true));
        let mut factory = VerticalFactory::default();
        if plant {
            assert!(try_plant_house(&mut hour, &mut factory) && try_mark_hour_two_held(&mut hour, true, true));
        }
        (hour, factory)
    }

    fn factory_app(hour: HourSacred, factory: VerticalFactory) -> App {
        use bevy::input::InputPlugin as BevyInputPlugin;
        let mut app = App::new();
        app.insert_resource(hour)
            .insert_resource(FactoryYard { factory })
            .insert_resource(PlayerInput::default())
            .insert_resource(ThrivingMoments::default())
            .add_plugins((MinimalPlugins, BevyInputPlugin, VerticalFactoryPlugin));
        app.update();
        app
    }

    fn slab_text(app: &mut App) -> String {
        let mut q = app.world_mut().query_filtered::<&Text, With<FactorySlabText>>();
        q.single(app.world()).unwrap().as_str().to_string()
    }

    fn tap_q(app: &mut App) {
        use bevy::input::{keyboard::{Key, KeyboardInput}, ButtonState};
        let window = Entity::PLACEHOLDER;
        for state in [ButtonState::Pressed, ButtonState::Released] {
            app.world_mut().write_message(KeyboardInput {
                key_code: soft_play_bindings::BUILD_WHEEL,
                logical_key: Key::Character("q".into()),
                state, repeat: false, text: None, window,
            });
            app.update();
            app.update();
        }
    }

    /// CARD MISSION-RESPONSE-1 — after hour two, each real Q names the unfinished factory.
    #[test]
    fn mission_response_1_q_after_hour_two_names_each_factory_step() {
        let (hour, factory) = held_hour(true);
        let mut app = factory_app(hour, factory);
        tap_q(&mut app);
        assert_eq!(app.world().resource::<FactoryYard>().factory.nodes.len(), 1);
        assert_eq!(slab_text(&mut app), "Q next · reserve 2 · nodes 1 · stops 0");
        let mut prev = slab_text(&mut app);
        for _ in 2..=5 {
            tap_q(&mut app);
            let now = slab_text(&mut app);
            assert_ne!(now, prev);
            assert_eq!(now, app.world().resource::<FactoryYard>().factory.slab_line());
            prev = now;
        }
        tap_q(&mut app);
        assert!(app.world().resource::<ThrivingMoments>().fired.contains(&ThrivingKind::FirstArrival));
        assert!(app.world().resource::<FactoryYard>().factory.tutorial_complete());
        assert_eq!(slab_text(&mut app), "Hour two held · the yard remembers");
    }

    /// CARD MISSION-RESPONSE-1 — peace visitor keeps the pack line; planting still names the factory.
    #[test]
    fn mission_response_1_peace_path_keeps_pack_line() {
        let (hour, factory) = held_hour(false);
        let mut app = factory_app(hour, factory);
        assert_eq!(slab_text(&mut app), "Not your charter · Q plant a House stake");
        tap_q(&mut app);
        assert!(app.world().resource::<HourSacred>().charter_skin_live());
        assert!(!app.world().resource::<HourSacred>().complete);
        assert_eq!(slab_text(&mut app), "Q next · reserve 3 · nodes 0 · stops 0");
    }

    /// TRAVEL-VIS-NEQ-1 TR6–TR10. Last tape of (Visibility, changed) on FactorySlabRoot; settle 2 then clear.
    #[derive(Resource, Default)] struct TrTape(Vec<(Visibility, bool)>);
    fn tr_tape(q: Query<Ref<Visibility>, With<FactorySlabRoot>>, mut t: ResMut<TrTape>) { t.0.extend(q.iter().map(|v| (*v, v.is_changed()))); }
    fn tr_run(app: &mut App, n: usize) -> Vec<(Visibility, bool)> { for _ in 0..n { app.update(); } std::mem::take(&mut app.world_mut().resource_mut::<TrTape>().0) }
    /// factory_app's world (MinimalPlugins + VerticalFactoryPlugin); `hud` adds the real HudLayoutPlugin at InYard.
    fn tr_app(hour: HourSacred, factory: VerticalFactory, hud: Option<crate::hud_presets::HudPresetId>) -> App {
        let mut app = App::new();
        app.insert_resource(hour).insert_resource(FactoryYard { factory }).insert_resource(PlayerInput::default()).insert_resource(ThrivingMoments::default()).init_resource::<TrTape>()
            .add_plugins((MinimalPlugins, bevy::input::InputPlugin, VerticalFactoryPlugin)).add_systems(Last, tr_tape);
        if let Some(id) = hud { app.add_plugins(crate::hud_presets::HudLayoutPlugin).insert_resource(crate::hud_presets::ActiveHudPreset { id: Some(id) }).insert_resource(crate::title_screen::LaunchDoor::InYard).init_resource::<crate::hex_travel::PlacesPlate>(); }
        app.update(); app.update(); app.world_mut().resource_mut::<TrTape>().0.clear(); app
    }
    fn tr_off_peace(hud: Option<crate::hud_presets::HudPresetId>) -> App { let (hour, factory) = held_hour(false); tr_app(hour, factory, hud) }
    fn tr_hide(app: &mut App) { let e = app.world_mut().query_filtered::<Entity, With<FactorySlabRoot>>().single(app.world()).unwrap(); *app.world_mut().get_mut::<Visibility>(e).unwrap() = Visibility::Hidden; }
    const TV: Visibility = Visibility::Visible;
    const TH: Visibility = Visibility::Hidden;
    #[test] fn travel_vis_neq_1_tr6_factory_peace_steady_hidden_unmarked() { let mut app = tr_app(HourSacred::default(), VerticalFactory::default(), None); assert_eq!(tr_run(&mut app, 3), vec![(TH, false); 3], "TR6 factory Peace steady hidden"); }
    #[test] fn travel_vis_neq_1_tr7_factory_off_peace_steady_visible_unmarked() { let mut app = tr_off_peace(None); assert_eq!(tr_run(&mut app, 3), vec![(TV, false); 3], "TR7 factory off Peace steady visible"); }
    #[test] fn travel_vis_neq_1_tr8_factory_peace_and_back_once_each() {
        let mut app = tr_off_peace(None); app.insert_resource(HourSacred::default());
        assert_eq!(tr_run(&mut app, 2), vec![(TH, true), (TH, false)], "TR8 factory back to Peace: Hidden once, then quiet");
        app.insert_resource(held_hour(false).0);
        assert_eq!(tr_run(&mut app, 2), vec![(TV, true), (TV, false)], "TR8 factory off Peace again: Visible once, then quiet");
    }
    #[test] fn travel_vis_neq_1_tr9_factory_direct_hidden_restored_once() { let mut app = tr_off_peace(None); tr_hide(&mut app); assert_eq!(tr_run(&mut app, 2), vec![(TV, true), (TV, false)], "TR9 factory direct Hidden write while shown: restored once, then quiet"); }
    #[test] fn travel_vis_neq_1_tr10_factory_real_hud_layout() {
        let mut app = tr_off_peace(Some(crate::hud_presets::HudPresetId::Classic));
        assert_eq!(tr_run(&mut app, 2), vec![(TH, true); 2], "TR10 Classic InYard off Peace: clean-hidden, changed every frame on main and branch alike");
        let mut app = tr_off_peace(Some(crate::hud_presets::HudPresetId::Management));
        let t = tr_run(&mut app, 2); let yielded = app.world().resource::<crate::hud_presets::HudYielded>().0.contains(&crate::hud_anchor_registry::ID_FACTORY);
        assert_eq!((t, yielded), (vec![(TV, false); 2], false), "TR10 Management InYard: steady Visible, quiet, not yielded (rank 1)");
        app.world_mut().resource_mut::<crate::hex_travel::PlacesPlate>().open = true;
        assert_eq!(tr_run(&mut app, 2), vec![(TH, true); 2], "TR10 Places open (R5): Hidden, changed every frame on main and branch alike");
        app.world_mut().resource_mut::<crate::hex_travel::PlacesPlate>().open = false;
        assert_eq!(tr_run(&mut app, 2), vec![(TV, true), (TV, false)], "TR10 Places closed: restored once, then quiet");
    }
}
