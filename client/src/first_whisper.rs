/*!
 * First Whisper — v22.3.0
 *
 * One sentence from the Lattice primer. Then silence.
 * Never a manifesto overlay.
 *
 * Source: content/rbe_onboarding_education.md — "What you nurture, nurtures all."
 * Contact: info@Rathor.ai | Yoi ⚡
 */

use bevy::prelude::*;

use crate::first_harvest_epiphany::FirstHarvestEpiphany;
use crate::hud_anchor_registry::{HudSlab, WHISPER};
use crate::title_screen::{TITLE_BORDER, TITLE_PLATE_BG, TITLE_TEXT_PRIMARY};
use crate::hex_travel::HexTravelState;
use crate::local_session_persist::LocalSessionPersist;

const LINE: &str = "What you nurture, nurtures all.";
pub(crate) const HOLD_SECS: f64 = 5.2;

/// CARD FLESH-WHISPER-PLACE — the one Lattice sentence may name the Place.
/// Absent travel keeps `LINE` byte for byte. One sentence, then silence.
fn whisper_line(place: Option<&str>) -> String {
    match place {
        Some(place) => format!("{place} · {LINE}"),
        None => LINE.to_string(),
    }
}

#[derive(Resource, Debug, Default)]
struct WhisperClock {
    until: f64,
    showing: bool,
}

#[derive(Component)]
struct WhisperRoot;
#[derive(Component)]
struct WhisperText;

pub struct FirstWhisperPlugin;

impl Plugin for FirstWhisperPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WhisperClock>()
            .add_systems(Startup, spawn_whisper)
            .add_systems(Update, (maybe_speak, update_whisper));
    }
}

fn spawn_whisper(mut commands: Commands) {
    commands
        .spawn((
            (
                Node {
                    position_type: PositionType::Absolute,
                    top: WHISPER.top(),
                    left: WHISPER.left(),
                    width: Val::Px(420.0),
                    margin: WHISPER.margin(),
                    padding: UiRect::axes(Val::Px(18.0), Val::Px(12.0)),
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(TITLE_PLATE_BG),
                BorderColor::all(TITLE_BORDER),
                Visibility::Hidden,
            ),
            WhisperRoot,
            HudSlab(WHISPER.id),
        ))
        .with_children(|p| {
            p.spawn((
                (
Text::new(LINE),
TextFont { font_size: FontSize::Px(18.0 / 1.2), ..default() },
TextColor(TITLE_TEXT_PRIMARY),
),
                WhisperText,
            ));
        });
}

fn maybe_speak(
    harvest: Res<FirstHarvestEpiphany>,
    mut persist: ResMut<LocalSessionPersist>,
    mut clock: ResMut<WhisperClock>,
    time: Res<Time>,
    travel: Option<Res<HexTravelState>>,
    mut whisper: Query<&mut Text, With<WhisperText>>,
) {
    if persist.whisper_lived || clock.showing {
        return;
    }
    if !harvest.first_harvest_lived {
        return;
    }
    persist.whisper_lived = true;
    persist.dirty = true;
    clock.showing = true;
    clock.until = time.elapsed_secs_f64() + HOLD_SECS;
    if let Some(state) = travel.as_ref() {
        let dressed = whisper_line(Some(state.chip_name()));
        for mut text in &mut whisper {
            **text = dressed.clone();
        }
    }
    info!(target: "powrush::whisper", "one Lattice sentence — then silence");
}

fn update_whisper(
    clock: Res<WhisperClock>,
    time: Res<Time>,
    mut root: Query<&mut Visibility, With<WhisperRoot>>,
    calm: Option<Res<crate::first_harvest_epiphany::CalmQueue>>,
) {
    let now = time.elapsed_secs_f64(); // UI-CALM-1: in the burst, queue time holds the whisper (CL-U1)
    let show = clock.showing && calm.as_deref().filter(|c| !c.done(now)).map_or(now < clock.until, |c| c.live(crate::first_harvest_epiphany::CalmStep::Whisper, now));
    for mut vis in &mut root {
        vis.set_if_neq(if show { Visibility::Visible } else { Visibility::Hidden });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::hex_travel::PlaceId;

    /// CARD HUD-ANCHOR-REGISTRY-2B — Whisper position is the registry, Style is the coded literal.
    #[test]
    fn whisper_style_byte_identical_to_coded_place() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_systems(Startup, spawn_whisper);
        app.update();
        let mut q = app
            .world_mut()
            .query_filtered::<&Node, With<WhisperRoot>>();
        let style = q.single(app.world()).unwrap().clone();
        let coded = Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(28.0),
            left: Val::Percent(50.0),
            width: Val::Px(420.0),
            margin: UiRect::left(Val::Px(-210.0)),
            padding: UiRect::axes(Val::Px(18.0), Val::Px(12.0)),
            justify_content: JustifyContent::Center,
            border: UiRect::all(Val::Px(1.0)),
            ..default()
        };
        assert_eq!(style, coded);
        assert_eq!(style.top, WHISPER.top());
        assert_eq!(style.left, WHISPER.left());
        assert_eq!(style.margin, WHISPER.margin());
        assert_eq!(style.width, Val::Px(WHISPER.width));
    }

    /// CARD FLESH-WHISPER-PLACE — Place prefixes the sentence; no travel keeps LINE.
    #[test]
    fn flesh_whisper_place_names_chip_or_keeps_line() {
        assert_eq!(whisper_line(None), LINE);
        assert_eq!(whisper_line(None), "What you nurture, nurtures all.");

        let travel = HexTravelState {
            current: PlaceId::Sanctuary,
        };
        let dressed = whisper_line(Some(travel.chip_name()));
        assert_eq!(dressed, "Sanctuary Prime · What you nurture, nurtures all.");
        assert!(dressed.ends_with(LINE));
        let low = dressed.to_lowercase();
        assert!(!low.contains("threshold"));
        assert!(!low.contains("gold"));
        assert!(!low.contains("market"));
        assert!(!low.contains("xp"));
    }

    /// TOAST-VIS-NEQ-1 TV1–TV4. Last tape of (Visibility, changed) on WhisperRoot; settle 2 then clear; 100 ms manual steps.
    #[derive(Resource, Default)] struct TvTape(Vec<(Visibility, bool)>);
    fn tv_tape(q: Query<Ref<Visibility>, With<WhisperRoot>>, mut t: ResMut<TvTape>) { t.0.extend(q.iter().map(|v| (*v, v.is_changed()))); }
    fn tv_run(app: &mut App, n: usize) -> Vec<(Visibility, bool)> { for _ in 0..n { app.update(); } std::mem::take(&mut app.world_mut().resource_mut::<TvTape>().0) }
    fn tv_settle(mut app: App) -> App { app.update(); app.update(); app.world_mut().resource_mut::<TvTape>().0.clear(); app }
    fn tv_hide(app: &mut App) { let e = app.world_mut().query_filtered::<Entity, With<WhisperRoot>>().single(app.world()).unwrap(); *app.world_mut().get_mut::<Visibility>(e).unwrap() = Visibility::Hidden; }
    const TV: Visibility = Visibility::Visible;
    const TH: Visibility = Visibility::Hidden;
    fn tv_app(hud: Option<crate::hud_presets::HudPresetId>) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).init_resource::<WhisperClock>().init_resource::<TvTape>().insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(100))).add_systems(Startup, spawn_whisper).add_systems(Update, update_whisper).add_systems(Last, tv_tape);
        if let Some(id) = hud { app.add_plugins(crate::hud_presets::HudLayoutPlugin).insert_resource(crate::hud_presets::ActiveHudPreset { id: Some(id) }).insert_resource(crate::title_screen::LaunchDoor::InYard).init_resource::<crate::hex_travel::PlacesPlate>(); }
        tv_settle(app)
    }
    fn tv_show(app: &mut App) { let until = app.world().resource::<Time>().elapsed_secs_f64() + HOLD_SECS; *app.world_mut().resource_mut::<WhisperClock>() = WhisperClock { until, showing: true }; }
    #[test] fn toast_vis_neq_1_tv1_whisper_steady_hidden_unmarked() { let mut app = tv_app(None); assert_eq!(tv_run(&mut app, 3), vec![(TH, false); 3], "TV1 whisper steady hidden"); }
    #[test] fn toast_vis_neq_1_tv2_whisper_show_then_expire_once_each() {
        let mut app = tv_app(None); tv_show(&mut app);
        assert_eq!(tv_run(&mut app, 2), vec![(TV, true), (TV, false)], "TV2 whisper shows: Visible once, then quiet");
        let t = tv_run(&mut app, 60); let k = t.iter().position(|r| r.0 == TH).expect("TV2 whisper expires");
        assert_eq!(t, [vec![(TV, false); k], vec![(TH, true)], vec![(TH, false); 59 - k]].concat(), "TV2 whisper expires: Hidden once, then quiet");
    }
    #[test] fn toast_vis_neq_1_tv3_whisper_direct_hidden_restored_once() { let mut app = tv_app(None); tv_show(&mut app); tv_run(&mut app, 2); tv_hide(&mut app); assert_eq!(tv_run(&mut app, 2), vec![(TV, true), (TV, false)], "TV3 whisper direct Hidden write: restored once, then quiet"); }
    #[test] fn toast_vis_neq_1_tv4_whisper_real_hud_layout() {
        let mut app = tv_app(Some(crate::hud_presets::HudPresetId::Classic)); tv_show(&mut app);
        assert_eq!(tv_run(&mut app, 2), vec![(TH, true); 2], "TV4 Classic InYard showing: clean-hidden, changed every frame on main and branch alike");
        let mut app = tv_app(Some(crate::hud_presets::HudPresetId::Management));
        assert_eq!(tv_run(&mut app, 2), vec![(TH, false); 2], "TV4 Management not showing: quiet");
        tv_show(&mut app); tv_run(&mut app, 1);
        assert_eq!(tv_run(&mut app, 2), vec![(TV, false); 2], "TV4 Management showing: steady Visible, quiet");
        app.world_mut().spawn((Node::default(), Visibility::Visible, HudSlab(crate::hud_anchor_registry::ID_THRIVING)));
        let t = tv_run(&mut app, 2); let yielded = app.world().resource::<crate::hud_presets::HudYielded>().0.contains(&WHISPER.id);
        assert_eq!((t.last().unwrap().0, yielded), (TH, true), "TV4 Management with a Thriving sentinel: Whisper yields by R2 into HudYielded");
    }

    /// CARD FIRST-WHISPER-EDGE-TESTS-1 — `maybe_speak` one-shot and place dress, `update_whisper`
    /// window and calm-queue gate, and the plugin, through a real `App`.
    mod fw1 {
        use super::super::*;
        use crate::first_harvest_epiphany::{CalmQueue, CALM_PULSE_SECS, CALM_THRIVING_SECS, CALM_WHISPER_SECS};
        use shared::hex_travel::PlaceId;
        use std::time::Duration;

        fn set_now(app: &mut App, secs: f64) {
            let mut t = Time::<()>::default();
            t.advance_by(Duration::from_secs_f64(secs));
            app.insert_resource(t);
        }
        fn speak_app(now: f64, lived_harvest: bool) -> App {
            let mut app = App::new();
            app.init_resource::<FirstHarvestEpiphany>().init_resource::<LocalSessionPersist>().init_resource::<WhisperClock>();
            app.world_mut().resource_mut::<FirstHarvestEpiphany>().first_harvest_lived = lived_harvest;
            set_now(&mut app, now);
            app.world_mut().spawn((Text::new(LINE), WhisperText));
            app.add_systems(Update, maybe_speak);
            app
        }
        fn clock(app: &App) -> &WhisperClock { app.world().resource::<WhisperClock>() }
        fn persist(app: &App) -> &LocalSessionPersist { app.world().resource::<LocalSessionPersist>() }
        fn texts(app: &mut App) -> Vec<String> { app.world_mut().query_filtered::<&Text, With<WhisperText>>().iter(app.world()).map(|t| t.as_str().to_string()).collect() }
        fn untouched(app: &App) -> bool { !persist(app).whisper_lived && !persist(app).dirty && !clock(app).showing && clock(app).until == 0.0 }

        #[test]
        fn fw1_no_first_harvest_stays_silent() {
            let mut app = speak_app(4.0, false);
            app.update();
            assert!(untouched(&app), "no harvest lived: no whisper, nothing marked");
            assert_eq!(texts(&mut app), [LINE]);
        }

        #[test]
        fn fw1_first_harvest_speaks_once_and_marks_the_session() {
            let mut app = speak_app(3.0, true);
            app.update();
            assert!(persist(&app).whisper_lived && persist(&app).dirty, "the whisper is lived and queued for save");
            assert!(clock(&app).showing);
            assert_eq!(clock(&app).until, 3.0 + HOLD_SECS, "it holds HOLD_SECS from now");
        }

        #[test]
        fn fw1_a_later_frame_does_not_rearm_or_extend() {
            let mut app = speak_app(3.0, true);
            app.update();
            set_now(&mut app, 6.0);
            app.update();
            assert_eq!(clock(&app).until, 3.0 + HOLD_SECS, "still the first window");
            app.world_mut().resource_mut::<WhisperClock>().showing = false;
            app.update();
            assert!(!clock(&app).showing, "a lived whisper never speaks again, even once the clock ran out");
        }

        #[test]
        fn fw1_an_already_lived_whisper_stays_silent() {
            let mut app = speak_app(4.0, true);
            app.world_mut().resource_mut::<LocalSessionPersist>().whisper_lived = true;
            app.update();
            assert!(!persist(&app).dirty && !clock(&app).showing && clock(&app).until == 0.0, "loaded as lived: no replay");
        }

        #[test]
        fn fw1_a_showing_clock_is_left_alone() {
            let mut app = speak_app(4.0, true);
            *app.world_mut().resource_mut::<WhisperClock>() = WhisperClock { until: 99.0, showing: true };
            app.update();
            assert_eq!(clock(&app).until, 99.0, "an open window is not restarted");
            assert!(!persist(&app).whisper_lived && !persist(&app).dirty, "and nothing is re-marked");
        }

        #[test]
        fn fw1_no_travel_keeps_the_bare_line() {
            let mut app = speak_app(1.0, true);
            app.update();
            assert_eq!(texts(&mut app), [LINE]);
        }

        #[test]
        fn fw1_travel_dresses_the_line_with_each_place() {
            for place in [PlaceId::Sanctuary, PlaceId::Heartwood, PlaceId::Depths] {
                let mut app = speak_app(1.0, true);
                app.insert_resource(HexTravelState { current: place });
                app.update();
                assert_eq!(texts(&mut app), [format!("{} · {LINE}", place.chip_name())]);
            }
        }

        #[test]
        fn fw1_dress_reaches_every_whisper_text_and_no_other_text() {
            let mut app = speak_app(1.0, true);
            app.world_mut().spawn((Text::new(LINE), WhisperText));
            let other = app.world_mut().spawn(Text::new("unrelated")).id();
            app.insert_resource(HexTravelState { current: PlaceId::Heartwood });
            app.update();
            assert_eq!(texts(&mut app), vec![format!("Heartwood · {LINE}"); 2]);
            assert_eq!(app.world().get::<Text>(other).unwrap().as_str(), "unrelated");
        }

        #[test]
        fn fw1_the_dress_is_written_once_not_every_frame() {
            let mut app = speak_app(1.0, true);
            app.insert_resource(HexTravelState { current: PlaceId::Depths });
            app.update();
            let e = app.world_mut().query_filtered::<Entity, With<WhisperText>>().single(app.world()).unwrap();
            **app.world_mut().get_mut::<Text>(e).unwrap() = "edited".to_string();
            app.update();
            app.update();
            assert_eq!(texts(&mut app), ["edited"], "the one-shot does not rewrite the text");
        }

        fn show_app(now: f64, showing: bool, until: f64) -> (App, Entity) {
            let mut app = App::new();
            app.insert_resource(WhisperClock { until, showing });
            set_now(&mut app, now);
            let root = app.world_mut().spawn((WhisperRoot, Visibility::Hidden)).id();
            app.add_systems(Update, update_whisper);
            (app, root)
        }
        fn vis(app: &App, e: Entity) -> Visibility { *app.world().get::<Visibility>(e).unwrap() }
        fn calm_at(start: f64) -> CalmQueue { let mut c = CalmQueue::default(); c.seed(start, None, String::new()); c }

        #[test]
        fn fw1_not_showing_stays_hidden_inside_the_window() {
            let (mut app, root) = show_app(1.0, false, 50.0);
            app.update();
            assert_eq!(vis(&app, root), Visibility::Hidden);
        }

        #[test]
        fn fw1_window_is_visible_until_exactly_the_deadline() {
            let (mut app, root) = show_app(5.0, true, 10.0);
            app.update();
            assert_eq!(vis(&app, root), Visibility::Visible, "inside the window");
            set_now(&mut app, 10.0);
            app.update();
            assert_eq!(vis(&app, root), Visibility::Hidden, "the deadline itself is already over");
            set_now(&mut app, 12.0);
            app.update();
            assert_eq!(vis(&app, root), Visibility::Hidden);
        }

        #[test]
        fn fw1_calm_whisper_step_shows_and_other_steps_hold_it_back() {
            let (mut app, root) = show_app(1.0, true, 500.0);
            app.insert_resource(calm_at(0.0));
            app.update();
            assert_eq!(vis(&app, root), Visibility::Visible, "calm in its whisper step: shown");
            set_now(&mut app, CALM_WHISPER_SECS + 0.1);
            app.update();
            assert_eq!(vis(&app, root), Visibility::Hidden, "calm in its thriving step: held back though the clock still runs");
            set_now(&mut app, CALM_WHISPER_SECS + CALM_THRIVING_SECS + 0.1);
            app.update();
            assert_eq!(vis(&app, root), Visibility::Hidden, "calm in its pulse step: held back");
        }

        #[test]
        fn fw1_calm_done_hands_back_to_the_clock() {
            let done = CALM_WHISPER_SECS + CALM_THRIVING_SECS + CALM_PULSE_SECS + 0.5;
            let (mut app, root) = show_app(done, true, done + 10.0);
            app.insert_resource(calm_at(0.0));
            app.update();
            assert_eq!(vis(&app, root), Visibility::Visible, "calm done and the clock still open: shown");
            set_now(&mut app, done + 10.0);
            app.update();
            assert_eq!(vis(&app, root), Visibility::Hidden, "calm done and the clock out: hidden");
        }

        #[test]
        fn fw1_unseeded_calm_does_not_gate() {
            let (mut app, root) = show_app(2.0, true, 9.0);
            app.init_resource::<CalmQueue>();
            app.update();
            assert_eq!(vis(&app, root), Visibility::Visible, "an unseeded queue is already done, so the clock rules");
        }

        #[test]
        fn fw1_calm_hold_hides_the_whisper_even_in_its_step() {
            let (mut app, root) = show_app(1.0, true, 500.0);
            let mut calm = calm_at(0.0);
            calm.holding = true;
            app.insert_resource(calm);
            app.update();
            assert_eq!(vis(&app, root), Visibility::Hidden, "a held calm queue pauses the whisper");
        }

        #[test]
        fn fw1_plugin_runs_the_whole_whisper() {
            let mut app = App::new();
            app.init_resource::<FirstHarvestEpiphany>().init_resource::<LocalSessionPersist>();
            set_now(&mut app, 2.0);
            app.add_plugins(FirstWhisperPlugin);
            app.update();
            let root = app.world_mut().query_filtered::<Entity, With<WhisperRoot>>().single(app.world()).unwrap();
            assert_eq!(vis(&app, root), Visibility::Hidden, "spawned hidden");
            assert_eq!(texts(&mut app), [LINE]);
            app.world_mut().resource_mut::<FirstHarvestEpiphany>().first_harvest_lived = true;
            app.update();
            app.update();
            assert_eq!(vis(&app, root), Visibility::Visible, "first harvest: speak, then show");
            set_now(&mut app, 2.0 + HOLD_SECS + 0.5);
            app.update();
            assert_eq!(vis(&app, root), Visibility::Hidden, "then silence");
        }
    }
}
