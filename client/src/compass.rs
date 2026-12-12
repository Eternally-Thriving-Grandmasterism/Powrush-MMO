//! Lived-hour Compass — Slice 14 (v23.2.18)
//!
//! Tells at live W 20 and 60. Peace silent. No extra key. Contact: info@Rathor.ai

use bevy::prelude::*;

use shared::compass;

use crate::hex_travel::HexTravelState;
use crate::hud_anchor_registry::{HudSlab, COMPASS};
use crate::hour_sacred::HourSacred;
use crate::thriving_moments::{fire_thriving, ThrivingKind, ThrivingMoments};
use crate::title_screen::{TITLE_BORDER, TITLE_PLATE_BG, TITLE_TEXT_PRIMARY};

#[derive(Resource, Debug, Default)]
pub struct CompassYard {
    pub last: Option<&'static str>,
    pub fired: bool,
}

#[derive(Component)]
struct CompassSlabRoot;
#[derive(Component)]
struct CompassSlabText;

pub struct CompassPlugin;

impl Plugin for CompassPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CompassYard>()
            .add_systems(Startup, spawn_compass_slab)
            .add_systems(Update, (update_compass, update_compass_slab));
    }
}

fn spawn_compass_slab(mut commands: Commands) {
    commands
        .spawn((
            (
                Node {
                    position_type: PositionType::Absolute,
                    bottom: COMPASS.bottom(),
                    right: COMPASS.right(),
                    width: Val::Px(420.0),
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                    justify_content: JustifyContent::FlexStart,
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(TITLE_PLATE_BG.with_alpha(1.0)),
                BorderColor::all(TITLE_BORDER.with_alpha(1.0)),
                Visibility::Hidden,
            ),
            CompassSlabRoot,
            HudSlab(COMPASS.id),
        ))
        .with_children(|p| {
            p.spawn((
                (
Text::new(""),
TextFont { font_size: FontSize::Px(14.0 / 1.2), ..default() },
TextColor(TITLE_TEXT_PRIMARY),
),
                CompassSlabText,
            ));
        });
}

fn update_compass(
    hour: Res<HourSacred>,
    mut yard: ResMut<CompassYard>,
    mut moments: ResMut<ThrivingMoments>,
    time: Res<Time>,
) {
    let line = compass::tell(&hour.session.warrant, hour.hex());
    if line.is_some() && yard.last.is_none() && !yard.fired {
        fire_thriving(
            &mut moments,
            ThrivingKind::FirstCompass,
            time.elapsed_secs_f64(),
        );
        yard.fired = true;
    }
    yard.last = line;
}

/// CARD FLESH-COMPASS-LINE — the compass tell may name the Place.
/// Absent travel keeps the tell line byte for byte.
fn compass_line(place: Option<&str>, line: &str) -> String {
    match place {
        Some(place) => format!("{place} · {line}"),
        None => line.to_string(),
    }
}

fn update_compass_slab(
    yard: Res<CompassYard>,
    travel: Option<Res<HexTravelState>>,
    mut root: Query<&mut Visibility, With<CompassSlabRoot>>,
    mut text_q: Query<&mut Text, With<CompassSlabText>>,
) {
    let show = yard.last.is_some();
    for mut vis in &mut root {
        vis.set_if_neq(if show { Visibility::Visible } else { Visibility::Hidden });
    }
    let Some(line) = yard.last else {
        return;
    };
    let painted = compass_line(travel.as_ref().map(|state| state.chip_name()), line);
    for mut text in &mut text_q {
        if text.as_str() != painted {
            **text = painted.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::space_law::HexFlag;

    /// CARD HUD-ANCHOR-REGISTRY-2B — Compass position is the registry, Style is the coded literal.
    #[test]
    fn compass_style_byte_identical_to_coded_place() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_systems(Startup, spawn_compass_slab);
        app.update();
        let mut q = app
            .world_mut()
            .query_filtered::<&Node, With<CompassSlabRoot>>();
        let style = q.single(app.world()).unwrap().clone();
        let coded = Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(92.0),
            right: Val::Px(16.0),
            width: Val::Px(420.0),
            padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
            justify_content: JustifyContent::FlexStart,
            border: UiRect::all(Val::Px(1.0)),
            ..default()
        };
        assert_eq!(style, coded);
        assert_eq!(style.bottom, COMPASS.bottom());
        assert_eq!(style.right, COMPASS.right());
        assert_eq!(style.margin, UiRect::default());
        assert_eq!(style.width, Val::Px(COMPASS.width));
    }

    /// CARD VP-SLABS-REGAL-1 — the compass slab rests on the title palette: opaque
    /// TITLE_PLATE_BG plate, TITLE_BORDER rim at alpha 1, TITLE_TEXT_PRIMARY text.
    #[test]
    fn slabs_regal_compass_slab_rests_on_title_palette() {
        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .add_systems(Startup, spawn_compass_slab);
        app.update();
        let mut q = app
            .world_mut()
            .query_filtered::<(&BorderColor, &BackgroundColor), With<CompassSlabRoot>>();
        let (border, bg) = q.single(app.world()).unwrap();
        let (border, bg) = (({
            assert_eq!(border.top, border.right, "border edges");
            assert_eq!(border.top, border.bottom, "border edges");
            assert_eq!(border.top, border.left, "border edges");
            border.top
        }).to_srgba(), bg.0.to_srgba());
        let mut t = app.world_mut().query_filtered::<&TextColor, With<CompassSlabText>>();
        let txt = t.single(app.world()).unwrap().0.to_srgba();
        for (got, want, what) in [
            (bg, TITLE_PLATE_BG.to_srgba(), "plate"),
            (border, TITLE_BORDER.to_srgba(), "rim"),
            (txt, TITLE_TEXT_PRIMARY.to_srgba(), "text"),
        ] {
            assert!((got.red - want.red).abs() < 1e-6, "{what} red");
            assert!((got.green - want.green).abs() < 1e-6, "{what} green");
            assert!((got.blue - want.blue).abs() < 1e-6, "{what} blue");
            assert_eq!(got.alpha, 1.0, "{what} alpha");
        }
    }

    #[test]
    fn peace_hides_compass() {
        let hour = HourSacred::default();
        assert_eq!(hour.hex(), HexFlag::Peace);
        assert_eq!(compass::tell(&hour.session.warrant, hour.hex()), None);
    }

    /// CARD FLESH-COMPASS-LINE — Place prefixes the tell; no place keeps the line.
    #[test]
    fn compass_line_names_place_or_keeps_line() {
        let line = "Compass · 20 — a cited wind";
        let dressed = compass_line(Some("Heartwood"), line);
        assert_eq!(dressed, "Heartwood · Compass · 20 — a cited wind");
        let bare = compass_line(None, line);
        assert_eq!(bare, line);
        for sample in [&dressed, &bare] {
            let low = sample.to_lowercase();
            assert!(!low.contains("threshold"));
            assert!(!low.contains("gold"));
            assert!(!low.contains("market"));
            assert!(!low.contains("xp"));
        }
    }

    /// COMPASS-NEQ-1 CP1. Real HudLayoutPlugin: a steady slab stays unmarked; the R5 yield and the Classic clean hide still win, and restore wins (M7).
    #[derive(Resource, Default)] struct CpTape(Vec<(Visibility, bool)>);
    fn cp_tape(q: Query<Ref<Visibility>, With<CompassSlabRoot>>, mut t: ResMut<CpTape>) { t.0.extend(q.iter().map(|v| (*v, v.is_changed()))); }
    #[test]
    fn compass_neq_1_cp1_steady_slab_unmarked_yield_clean_and_restore_still_win() {
        use crate::{hex_travel::PlacesPlate, hud_presets::{ActiveHudPreset, HudLayoutPlugin, HudPresetId, HudYielded}, title_screen::LaunchDoor};
        let (v, h) = (Visibility::Visible, Visibility::Hidden);
        // Actions: 0 none, 1 last = Some, 2 last = None, 3 Places open, 4 Places closed.
        let run = |preset: HudPresetId, steps: &[(u8, (Visibility, bool))]| {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, HudLayoutPlugin)).insert_resource(ActiveHudPreset { id: Some(preset) }).insert_resource(LaunchDoor::InYard).init_resource::<CompassYard>().init_resource::<PlacesPlate>().init_resource::<CpTape>().add_systems(Startup, spawn_compass_slab).add_systems(Update, update_compass_slab).add_systems(Last, cp_tape);
            app.update(); app.update(); app.world_mut().resource_mut::<CpTape>().0.clear();
            for (i, (act, want)) in steps.iter().enumerate() {
                match act {
                    1 => app.world_mut().resource_mut::<CompassYard>().last = Some("Compass · 20"),
                    2 => app.world_mut().resource_mut::<CompassYard>().last = None,
                    3 | 4 => app.world_mut().resource_mut::<PlacesPlate>().open = *act == 3,
                    _ => {}
                }
                app.update();
                assert_eq!(*app.world_mut().query_filtered::<&Visibility, With<CompassSlabRoot>>().single(app.world()).unwrap(), want.0, "CP1 {preset:?} final Visibility, step {}", i + 1);
                if preset == HudPresetId::Classic { assert!(app.world().resource::<HudYielded>().0.is_empty(), "CP1 C: the clean hide is not R2, step {}", i + 1); }
            }
            (app.world().resource::<CpTape>().0.clone(), steps.iter().map(|s| s.1).collect::<Vec<_>>())
        };
        let m = run(HudPresetId::Management, &[(0, (h, false)), (0, (h, false)), (1, (v, true)), (0, (v, false)), (3, (h, true)), (0, (h, true)), (4, (v, true)), (0, (v, false)), (2, (h, true)), (3, (h, false)), (4, (h, false))]);
        let c = run(HudPresetId::Classic, &[(0, (h, false)), (1, (h, true)), (0, (h, true)), (2, (h, true)), (0, (h, false))]);
        assert_eq!((m.0, c.0), (m.1, c.1), "CP1 tapes (Case M, Case C): (final Visibility, is_changed) per tick");
    }

    // COMPASS-TELL-EDGE-TESTS-1: the first-compass latch and the slab text, each through the real
    // system. Lines come from `shared::compass::tell`; nothing here changes copy. Tests only.
    use crate::thriving_moments::ThrivingKind;
    use shared::hex_travel::PlaceId;

    const TWENTY: &str = "Compass · 20 — a cited wind";
    const SIXTY: &str = "Compass · 60 — the air thickens";

    fn compass_world(hex: HexFlag, x: f32, now: f64) -> World {
        let mut world = World::new();
        let mut hour = HourSacred::default();
        hour.session.hex = hex;
        hour.session.warrant.x = x;
        world.insert_resource(hour);
        world.insert_resource(CompassYard::default());
        world.insert_resource(ThrivingMoments::default());
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f64(now));
        world.insert_resource(time);
        world
    }

    fn set_x(world: &mut World, x: f32) {
        world.resource_mut::<HourSacred>().session.warrant.x = x;
    }

    fn tick(world: &mut World) -> (Option<&'static str>, bool, Vec<(ThrivingKind, f64)>) {
        world.run_system_once(update_compass).unwrap();
        let yard = world.resource::<CompassYard>();
        (
            yard.last,
            yard.fired,
            world.resource::<ThrivingMoments>().queue.clone(),
        )
    }

    use bevy::ecs::system::RunSystemOnce;

    #[test]
    fn cte1_peace_and_low_warrant_stay_silent_and_unfired() {
        for (hex, x) in [
            (HexFlag::Peace, 40.0),
            (HexFlag::Frontier, 0.0),
            (HexFlag::Frontier, 9.9),
        ] {
            let mut world = compass_world(hex, x, 3.0);
            assert_eq!(tick(&mut world), (None, false, vec![]), "{hex:?} x={x}");
        }
    }

    #[test]
    fn cte1_first_tell_fires_once_at_the_current_time() {
        let mut world = compass_world(HexFlag::Frontier, 10.0, 7.5);
        assert_eq!(
            tick(&mut world),
            (Some(TWENTY), true, vec![(ThrivingKind::FirstCompass, 7.5)])
        );
        // Escalating to 60 updates the line; it is not a second first-compass.
        set_x(&mut world, 30.0);
        assert_eq!(
            tick(&mut world),
            (Some(SIXTY), true, vec![(ThrivingKind::FirstCompass, 7.5)])
        );
        // The tell fades: the line clears, the latch stays.
        set_x(&mut world, 0.0);
        assert_eq!(
            tick(&mut world),
            (None, true, vec![(ThrivingKind::FirstCompass, 7.5)])
        );
    }

    #[test]
    fn cte1_the_yard_latch_holds_even_if_moments_were_reset() {
        let mut world = compass_world(HexFlag::Frontier, 10.0, 1.0);
        tick(&mut world);
        set_x(&mut world, 0.0);
        tick(&mut world);
        // A fresh moments book (e.g. a new toast queue) must not let the compass fire again.
        world.insert_resource(ThrivingMoments::default());
        set_x(&mut world, 10.0);
        assert_eq!(tick(&mut world), (Some(TWENTY), true, vec![]));
    }

    #[test]
    fn cte1_a_tell_already_showing_does_not_fire() {
        // Fires only on the rising edge from no line to a line.
        let mut world = compass_world(HexFlag::Frontier, 10.0, 2.0);
        world.resource_mut::<CompassYard>().last = Some(TWENTY);
        assert_eq!(tick(&mut world), (Some(TWENTY), false, vec![]));
    }

    fn slab_world(
        last: Option<&'static str>,
        place: Option<PlaceId>,
        text: &str,
    ) -> (World, Entity, Entity) {
        let mut world = World::new();
        world.insert_resource(CompassYard { last, fired: true });
        if let Some(current) = place {
            world.insert_resource(HexTravelState { current });
        }
        let root = world.spawn((CompassSlabRoot, Visibility::Hidden)).id();
        let text = world.spawn((CompassSlabText, Text::new(text))).id();
        (world, root, text)
    }

    #[test]
    fn cte1_slab_paints_place_dressed_or_bare_line_and_shows() {
        let (mut world, root, text) = slab_world(Some(TWENTY), Some(PlaceId::Heartwood), "");
        world.run_system_once(update_compass_slab).unwrap();
        let place = HexTravelState {
            current: PlaceId::Heartwood,
        }
        .chip_name();
        assert_eq!(
            world.get::<Text>(text).unwrap().as_str(),
            format!("{place} · {TWENTY}")
        );
        assert_eq!(*world.get::<Visibility>(root).unwrap(), Visibility::Visible);
        let (mut world, root, text) = slab_world(Some(SIXTY), None, "old");
        world.run_system_once(update_compass_slab).unwrap();
        assert_eq!(
            world.get::<Text>(text).unwrap().as_str(),
            SIXTY,
            "no travel keeps the tell byte for byte"
        );
        assert_eq!(*world.get::<Visibility>(root).unwrap(), Visibility::Visible);
    }

    #[test]
    fn cte1_slab_hides_without_a_tell_and_keeps_the_last_text() {
        let (mut world, root, text) = slab_world(None, Some(PlaceId::Heartwood), "Heartwood · old");
        *world.get_mut::<Visibility>(root).unwrap() = Visibility::Visible;
        world.run_system_once(update_compass_slab).unwrap();
        assert_eq!(*world.get::<Visibility>(root).unwrap(), Visibility::Hidden);
        assert_eq!(
            world.get::<Text>(text).unwrap().as_str(),
            "Heartwood · old",
            "hidden slab text is not rewritten"
        );
    }

    #[derive(Resource, Default)]
    struct TextTape(Vec<bool>);
    fn text_tape(q: Query<Ref<Text>, With<CompassSlabText>>, mut tape: ResMut<TextTape>) {
        tape.0.extend(q.iter().map(|t| t.is_changed()));
    }

    #[test]
    fn cte1_slab_text_is_written_only_when_it_differs() {
        let (mut world, _, _) = slab_world(Some(TWENTY), None, "");
        world.init_resource::<TextTape>();
        let mut schedule = Schedule::default();
        schedule.add_systems((update_compass_slab, text_tape).chain());
        schedule.run(&mut world);
        schedule.run(&mut world);
        schedule.run(&mut world);
        world.resource_mut::<CompassYard>().last = Some(SIXTY);
        schedule.run(&mut world);
        schedule.run(&mut world);
        assert_eq!(
            world.resource::<TextTape>().0,
            vec![true, false, false, true, false]
        );
    }
}
