/*!
 * World Answer — v22.2.0
 *
 * Allocate spends a satchel stack. Sky, fog, ambient, node pulse answer.
 *
 * CARD FOG-OWNER-1 — `paint_world_answer` is [`FogWriteSet::AnswerBeat`]:
 * after the place weather bed, before the arrival beat. The writer body
 * is unchanged, so the beat still wins only while it is live.
 * Contact: info@Rathor.ai | Yoi ⚡
 */

use bevy::pbr::DistanceFog;
use bevy::prelude::*;

use crate::climate_plane::{configure_fog_write_sets, FogWriteSet};
use crate::harvest_feel::SoftRbePool;
use crate::mercy_harvest_nodes::MercyHarvestNode;
use crate::rbe_allocate_choice::{AllocatePath, RbeAllocateChoice};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AnswerKind {
    #[default]
    Idle,
    Take,
    Tend,
    Flow,
    Reserve,
}

#[derive(Resource, Debug)]
pub struct WorldAnswer {
    pub kind: AnswerKind,
    pub until: f64,
    pub warmth: f32,
    pub last_line: String,
}

impl Default for WorldAnswer {
    fn default() -> Self {
        Self {
            kind: AnswerKind::Idle,
            until: 0.0,
            warmth: 0.0,
            last_line: String::new(),
        }
    }
}

impl WorldAnswer {
    pub fn fire(&mut self, kind: AnswerKind, now: f64, line: impl Into<String>) {
        self.kind = kind;
        self.until = now
            + match kind {
                AnswerKind::Flow | AnswerKind::Reserve => 3.4,
                AnswerKind::Tend => 2.2,
                AnswerKind::Take => 1.4,
                AnswerKind::Idle => 0.0,
            };
        self.warmth = match kind {
            AnswerKind::Flow => 0.85,
            AnswerKind::Reserve => 0.45,
            AnswerKind::Tend => 0.55,
            AnswerKind::Take => 0.22,
            AnswerKind::Idle => 0.0,
        };
        self.last_line = line.into();
    }

    pub fn live(&self, now: f64) -> bool {
        now < self.until && self.kind != AnswerKind::Idle
    }
}

pub fn fire_world_answer(answer: &mut WorldAnswer, kind: AnswerKind, now: f64, line: impl Into<String>) {
    answer.fire(kind, now, line);
}

/// R+2 confirm. Never "Reserve −0.0 harmony" — that was the named AMBER.
pub fn reserve_world_line(banked: f32) -> String {
    if banked > 0.05 {
        format!("Reserve {banked:.1} · repair-rights held")
    } else {
        "Reserve not banked".to_string()
    }
}

pub struct WorldAnswerPlugin;

impl Plugin for WorldAnswerPlugin {
    fn build(&self, app: &mut App) {
        // Same chain as ClimatePlanePlugin. Safe when that plugin is absent.
        configure_fog_write_sets(app);
        app.init_resource::<WorldAnswer>()
            .add_systems(
                Update,
                (
                    (notice_allocate, note_place_answers).chain(),
                    paint_world_answer.in_set(FogWriteSet::AnswerBeat),
                ),
            );
    }
}

fn notice_allocate(
    allocate: Res<RbeAllocateChoice>,
    mut pool: ResMut<SoftRbePool>,
    mut answer: ResMut<WorldAnswer>,
    time: Res<Time>,
    mut last: Local<u32>,
) {
    if allocate.choices_made == *last {
        return;
    }
    *last = allocate.choices_made;
    let now = time.elapsed_secs_f64();
    let Some(path) = allocate.last_choice else {
        return;
    };
    match path {
        AllocatePath::FlowOutward => {
            let spent = pool.spend_allocate(path, 1.0);
            fire_world_answer(
                &mut answer,
                AnswerKind::Flow,
                now,
                format!("Flow −{spent:.1} vitality — the climate brightens"),
            );
            info!(target: "powrush::answer", ?path, spent, "allocate spent into the climate");
        }
        AllocatePath::StewardReserve => {
            let _ = pool.spend_allocate(path, 1.0);
            let line = reserve_world_line(allocate.reserve_total);
            fire_world_answer(&mut answer, AnswerKind::Reserve, now, line.clone());
            info!(target: "powrush::answer", ?path, line, "allocate reserve banked");
        }
    }
}

/// `{place} · the climate brightens` on Flow, `{place} · repair-rights held` on Reserve.
fn world_answer_place_line(kind: AnswerKind, place: &str) -> Option<String> {
    match kind {
        AnswerKind::Flow => Some(format!("{place} · the climate brightens")),
        AnswerKind::Reserve => Some(format!("{place} · repair-rights held")),
        AnswerKind::Tend | AnswerKind::Take | AnswerKind::Idle => None,
    }
}

/// After allocate, name the Place once in the Abundance Journey feed.
/// Tend, Take, Idle, and an unbanked reserve push nothing.
/// No travel or no echo means no line.
fn note_place_answers(
    answer: Res<WorldAnswer>,
    travel: Option<Res<crate::hex_travel::HexTravelState>>,
    mut echo: Option<ResMut<crate::abundance_journey_echo::AbundanceJourneyEcho>>,
) {
    if !answer.is_changed() {
        return;
    }
    if answer.kind != AnswerKind::Flow && answer.kind != AnswerKind::Reserve {
        return;
    }
    if answer.kind == AnswerKind::Reserve && answer.last_line == reserve_world_line(0.0) {
        return;
    }
    let Some(place) = travel.as_ref().map(|state| state.chip_name()) else {
        return;
    };
    let Some(echo) = echo.as_mut() else {
        return;
    };
    let Some(text) = world_answer_place_line(answer.kind, place) else {
        return;
    };
    if echo.lines.iter().any(|existing| existing.text == text) {
        return;
    }
    echo.push(crate::abundance_journey_echo::JourneyKind::Note, text);
}

fn paint_world_answer(
    answer: Res<WorldAnswer>,
    time: Res<Time>,
    // 0.17→0.18: "AmbientLight split into a component and a resource".
    mut ambient: ResMut<GlobalAmbientLight>,
    mut fogs: Query<&mut DistanceFog>,
    mut nodes: Query<&mut MercyHarvestNode>,
    mut last_kind: Local<AnswerKind>,
) {
    let now = time.elapsed_secs_f64();
    let live = answer.live(now);
    let fade = if live {
        ((answer.until - now) / 3.4).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };
    let extra = answer.warmth * fade;
    if live {
        ambient.brightness = 280.0 + extra * 220.0;
    }

    for mut fog in &mut fogs {
        if live && matches!(answer.kind, AnswerKind::Flow) {
            fog.falloff = bevy::pbr::FogFalloff::Linear {
                start: 14.0,
                end: 52.0,
            };
        } else if live && matches!(answer.kind, AnswerKind::Reserve) {
            fog.falloff = bevy::pbr::FogFalloff::Linear {
                start: 8.0,
                end: 34.0,
            };
        }
    }

    if live && *last_kind != answer.kind {
        for mut node in &mut nodes {
            node.pulse = (node.pulse + 0.35).min(1.0);
            if matches!(answer.kind, AnswerKind::Tend | AnswerKind::Flow) {
                node.vitality = (node.vitality + 0.04).min(1.0);
            }
        }
    }
    *last_kind = if live {
        answer.kind
    } else {
        AnswerKind::Idle
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::living_day::{ambient_light_factor, LivingDay, LivingDayPlugin};
    use crate::living_practice_loop::SoftPlayerRealm;
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    fn light_app() -> App {
        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
        configure_fog_write_sets(&mut app);
        app.init_resource::<SoftPlayerRealm>();
        app.init_resource::<GlobalAmbientLight>();
        app.init_resource::<WorldAnswer>();
        app.add_plugins(LivingDayPlugin);
        app.add_systems(Update, paint_world_answer.in_set(FogWriteSet::AnswerBeat));
        app
    }

    #[test]
    fn idle_answer_leaves_the_day_clock_brightness() {
        let mut app = light_app();
        app.update();
        let phase = app.world().resource::<LivingDay>().phase;
        let want = 90.0 + 200.0 * ambient_light_factor(phase, false);
        let brightness = app.world().resource::<GlobalAmbientLight>().brightness;
        assert!((brightness - want).abs() < 1e-3, "{brightness} vs {want}");
    }

    #[test]
    fn live_answer_overrides_the_day_clock_brightness() {
        let mut app = light_app();
        app.world_mut()
            .resource_mut::<WorldAnswer>()
            .fire(AnswerKind::Flow, 0.0, "");
        app.update();
        let brightness = app.world().resource::<GlobalAmbientLight>().brightness;
        assert!((brightness - 467.0).abs() < 1e-3, "{brightness}");
    }

    #[test]
    fn reserve_confirm_is_a_bank_not_zero_spend() {
        let banked = reserve_world_line(1.0);
        assert!(banked.contains("Reserve 1.0"));
        assert!(banked.contains("repair-rights"));
        assert!(!banked.contains("−"));
        assert!(!banked.contains("-0.0"));
        assert!(!banked.contains("0.0 harmony"));
        assert_eq!(reserve_world_line(0.0), "Reserve not banked");
    }

    #[test]
    fn world_answer_place_line_names_the_place() {
        assert_eq!(
            world_answer_place_line(AnswerKind::Flow, "Heartwood"),
            Some("Heartwood · the climate brightens".to_string())
        );
        assert_eq!(
            world_answer_place_line(AnswerKind::Reserve, "Heartwood"),
            Some("Heartwood · repair-rights held".to_string())
        );
    }

    #[test]
    fn world_answer_place_line_is_none_for_tend_take_idle() {
        assert_eq!(world_answer_place_line(AnswerKind::Tend, "Heartwood"), None);
        assert_eq!(world_answer_place_line(AnswerKind::Take, "Heartwood"), None);
        assert_eq!(world_answer_place_line(AnswerKind::Idle, "Heartwood"), None);
    }

    #[test]
    fn world_answer_place_copy_skips_digits_market_words_and_peace_well_words() {
        for line in [
            world_answer_place_line(AnswerKind::Flow, "Heartwood").expect("flow"),
            world_answer_place_line(AnswerKind::Reserve, "Heartwood").expect("reserve"),
        ] {
            assert!(
                !line.chars().any(|c| c.is_ascii_digit()),
                "ascii digit in {line}"
            );
            let low = line.to_lowercase();
            for banned in ["threshold", "gold", "market", "xp", "level"] {
                assert!(!low.contains(banned), "{banned} in {line}");
            }
            // Peace well slab words (`skirmish_well_word`): Idle, Glowing, Tended, Resting, Stressed.
            for well in ["Idle", "Glowing", "Tended", "Resting", "Stressed"] {
                assert!(!low.contains(&well.to_lowercase()), "{well} in {line}");
            }
        }
    }

    /// CARD WORLD-ANSWER-EDGE-TESTS-1 — `WorldAnswer` fire/live, `reserve_world_line`,
    /// `notice_allocate`, `note_place_answers` and `paint_world_answer` through a real `App`.
    /// Timing and warmth are pinned by order, not by value.
    mod wa1 {
        use super::super::*;
        use crate::abundance_journey_echo::{AbundanceJourneyEcho, JourneyKind};
        use crate::hex_travel::HexTravelState;
        use shared::hex_travel::PlaceId;
        use std::time::Duration;

        const KINDS: [AnswerKind; 5] = [AnswerKind::Idle, AnswerKind::Take, AnswerKind::Tend, AnswerKind::Flow, AnswerKind::Reserve];

        fn set_now(app: &mut App, secs: f64) {
            let mut t = Time::<()>::default();
            t.advance_by(Duration::from_secs_f64(secs));
            app.insert_resource(t);
        }
        fn fired(kind: AnswerKind, now: f64) -> WorldAnswer {
            let mut a = WorldAnswer::default();
            a.fire(kind, now, "line");
            a
        }
        fn notice_app(now: f64) -> App {
            let mut app = App::new();
            app.init_resource::<RbeAllocateChoice>().init_resource::<SoftRbePool>().init_resource::<WorldAnswer>();
            set_now(&mut app, now);
            app.add_systems(Update, notice_allocate);
            app
        }
        fn choose(app: &mut App, path: AllocatePath, made: u32) {
            let mut a = app.world_mut().resource_mut::<RbeAllocateChoice>();
            a.last_choice = Some(path);
            a.choices_made = made;
        }
        fn answer(app: &App) -> &WorldAnswer { app.world().resource::<WorldAnswer>() }
        fn pool(app: &App) -> &SoftRbePool { app.world().resource::<SoftRbePool>() }
        fn place_app(place: Option<PlaceId>, echo: bool) -> App {
            let mut app = App::new();
            app.init_resource::<WorldAnswer>();
            if let Some(p) = place { app.insert_resource(HexTravelState { current: p }); }
            if echo { app.init_resource::<AbundanceJourneyEcho>(); }
            app.add_systems(Update, note_place_answers);
            app
        }
        fn lines(app: &App) -> Vec<(String, JourneyKind)> {
            app.world().resource::<AbundanceJourneyEcho>().lines.iter().map(|l| (l.text.clone(), l.kind)).collect()
        }
        fn fire_in(app: &mut App, kind: AnswerKind, line: &str) { app.world_mut().resource_mut::<WorldAnswer>().fire(kind, 0.0, line); }
        fn paint_app(now: f64) -> (App, Entity, Entity) {
            let mut app = App::new();
            app.init_resource::<WorldAnswer>().init_resource::<GlobalAmbientLight>();
            set_now(&mut app, now);
            let fog = app.world_mut().spawn(DistanceFog::default()).id();
            let node = app.world_mut().spawn(MercyHarvestNode { name: "n", climate_id: 1, vitality: 0.5, harvests: 0, pulse: 0.0 }).id();
            app.add_systems(Update, paint_world_answer);
            (app, fog, node)
        }
        fn falloff(app: &App, fog: Entity) -> bevy::pbr::FogFalloff { app.world().get::<DistanceFog>(fog).unwrap().falloff.clone() }
        fn linear(app: &App, fog: Entity) -> Option<(f32, f32)> {
            match falloff(app, fog) { bevy::pbr::FogFalloff::Linear { start, end } => Some((start, end)), _ => None }
        }
        fn node(app: &App, e: Entity) -> (f32, f32) { let n = app.world().get::<MercyHarvestNode>(e).unwrap(); (n.pulse, n.vitality) }

        #[test]
        fn wa1_default_is_idle_and_not_live() {
            let a = WorldAnswer::default();
            assert_eq!((a.kind, a.until, a.warmth, a.last_line.as_str()), (AnswerKind::Idle, 0.0, 0.0, ""));
            assert!(!a.live(-5.0), "an idle answer is never live, even before its deadline");
        }

        #[test]
        fn wa1_fire_sets_kind_line_and_deadline_after_now() {
            for kind in KINDS {
                let a = fired(kind, 10.0);
                assert_eq!(a.kind, kind);
                assert_eq!(a.last_line, "line");
                if kind == AnswerKind::Idle {
                    assert_eq!((a.until, a.warmth), (10.0, 0.0), "idle fires nothing");
                } else {
                    assert!(a.until > 10.0 && a.warmth > 0.0, "{kind:?} has a window and warmth");
                }
            }
            let mut a = fired(AnswerKind::Flow, 1.0);
            a.fire(AnswerKind::Take, 2.0, String::from("second"));
            assert_eq!((a.kind, a.last_line.as_str()), (AnswerKind::Take, "second"), "a later fire replaces the earlier one");
        }

        #[test]
        fn wa1_windows_and_warmth_keep_their_order() {
            let w = |k| fired(k, 0.0).until;
            assert!(w(AnswerKind::Take) < w(AnswerKind::Tend) && w(AnswerKind::Tend) < w(AnswerKind::Flow), "take < tend < flow");
            assert_eq!(w(AnswerKind::Flow), w(AnswerKind::Reserve), "flow and reserve share the long window");
            let m = |k| fired(k, 0.0).warmth;
            assert!(m(AnswerKind::Take) < m(AnswerKind::Reserve) && m(AnswerKind::Reserve) < m(AnswerKind::Tend) && m(AnswerKind::Tend) < m(AnswerKind::Flow), "take < reserve < tend < flow warmth");
            assert!(m(AnswerKind::Take) > 0.0);
        }

        #[test]
        fn wa1_live_ends_exactly_at_the_deadline() {
            let a = fired(AnswerKind::Tend, 4.0);
            assert!(a.live(4.0) && a.live(a.until - 0.001), "live inside the window, including its first instant");
            assert!(!a.live(a.until), "the deadline itself is already over");
            assert!(!a.live(a.until + 5.0));
            let mut idle = fired(AnswerKind::Idle, 4.0);
            idle.until = 99.0;
            assert!(!idle.live(5.0), "idle is not live whatever the deadline");
        }

        #[test]
        fn wa1_fire_world_answer_is_fire() {
            let (mut a, mut b) = (WorldAnswer::default(), WorldAnswer::default());
            fire_world_answer(&mut a, AnswerKind::Reserve, 3.0, "x");
            b.fire(AnswerKind::Reserve, 3.0, "x");
            assert_eq!((a.kind, a.until, a.warmth, a.last_line), (b.kind, b.until, b.warmth, b.last_line));
        }

        #[test]
        fn wa1_reserve_line_cut_is_just_above_five_hundredths() {
            assert_eq!(reserve_world_line(0.05), "Reserve not banked", "0.05 is not above the cut");
            assert_eq!(reserve_world_line(0.0), "Reserve not banked");
            assert_eq!(reserve_world_line(-2.0), "Reserve not banked");
            assert_eq!(reserve_world_line(0.06), "Reserve 0.1 · repair-rights held");
            assert_eq!(reserve_world_line(2.0), "Reserve 2.0 · repair-rights held");
        }

        #[test]
        fn wa1_notice_ignores_an_unchanged_choice_count() {
            let mut app = notice_app(5.0);
            app.world_mut().resource_mut::<RbeAllocateChoice>().last_choice = Some(AllocatePath::FlowOutward);
            app.world_mut().resource_mut::<SoftRbePool>().vitality = 3.0;
            app.update();
            assert_eq!(answer(&app).kind, AnswerKind::Idle, "count still 0: nothing fires");
            assert_eq!(pool(&app).vitality, 3.0, "and nothing is spent");
        }

        #[test]
        fn wa1_notice_flow_spends_vitality_and_names_the_spend() {
            let mut app = notice_app(5.0);
            app.world_mut().resource_mut::<SoftRbePool>().vitality = 3.0;
            app.world_mut().resource_mut::<SoftRbePool>().harmony = 2.0;
            choose(&mut app, AllocatePath::FlowOutward, 1);
            app.update();
            assert_eq!(answer(&app).kind, AnswerKind::Flow);
            assert_eq!(answer(&app).last_line, "Flow −1.0 vitality — the climate brightens");
            assert_eq!(answer(&app).until, fired(AnswerKind::Flow, 5.0).until, "the window opens at the frame time");
            assert_eq!((pool(&app).vitality, pool(&app).harmony), (2.0, 2.0), "one vitality spent, harmony untouched");
        }

        #[test]
        fn wa1_notice_flow_spends_only_what_the_pool_holds() {
            let mut app = notice_app(0.0);
            app.world_mut().resource_mut::<SoftRbePool>().vitality = 0.4;
            choose(&mut app, AllocatePath::FlowOutward, 1);
            app.update();
            assert_eq!(answer(&app).last_line, "Flow −0.4 vitality — the climate brightens");
            assert_eq!(pool(&app).vitality, 0.0);
        }

        #[test]
        fn wa1_notice_reserve_spends_harmony_and_reports_the_bank() {
            let mut app = notice_app(2.0);
            app.world_mut().resource_mut::<SoftRbePool>().vitality = 3.0;
            app.world_mut().resource_mut::<SoftRbePool>().harmony = 2.0;
            app.world_mut().resource_mut::<RbeAllocateChoice>().reserve_total = 1.0;
            choose(&mut app, AllocatePath::StewardReserve, 1);
            app.update();
            assert_eq!(answer(&app).kind, AnswerKind::Reserve);
            assert_eq!(answer(&app).last_line, reserve_world_line(1.0));
            assert_eq!(answer(&app).until, fired(AnswerKind::Reserve, 2.0).until);
            assert_eq!((pool(&app).vitality, pool(&app).harmony), (3.0, 1.0), "one harmony spent, vitality untouched");
        }

        #[test]
        fn wa1_notice_reserve_with_nothing_banked_says_so() {
            let mut app = notice_app(0.0);
            choose(&mut app, AllocatePath::StewardReserve, 1);
            app.update();
            assert_eq!((answer(&app).kind, answer(&app).last_line.as_str()), (AnswerKind::Reserve, "Reserve not banked"));
        }

        #[test]
        fn wa1_notice_fires_once_per_new_choice() {
            let mut app = notice_app(0.0);
            app.world_mut().resource_mut::<SoftRbePool>().vitality = 5.0;
            choose(&mut app, AllocatePath::FlowOutward, 1);
            app.update();
            fire_in(&mut app, AnswerKind::Idle, "cleared");
            app.update();
            assert_eq!((answer(&app).kind, pool(&app).vitality), (AnswerKind::Idle, 4.0), "same count: no second fire, no second spend");
            choose(&mut app, AllocatePath::FlowOutward, 2);
            app.update();
            assert_eq!((answer(&app).kind, pool(&app).vitality), (AnswerKind::Flow, 3.0), "a new count fires again");
        }

        #[test]
        fn wa1_notice_with_no_last_choice_still_takes_the_count() {
            let mut app = notice_app(0.0);
            app.world_mut().resource_mut::<SoftRbePool>().vitality = 5.0;
            app.world_mut().resource_mut::<RbeAllocateChoice>().choices_made = 3;
            app.update();
            assert_eq!((answer(&app).kind, pool(&app).vitality), (AnswerKind::Idle, 5.0), "no path: nothing fires or spends");
            app.world_mut().resource_mut::<RbeAllocateChoice>().last_choice = Some(AllocatePath::FlowOutward);
            app.update();
            assert_eq!(answer(&app).kind, AnswerKind::Idle, "the count was already taken, so the late path does not fire");
        }

        #[test]
        fn wa1_place_line_goes_to_the_journey_for_flow_and_banked_reserve() {
            let mut app = place_app(Some(PlaceId::Heartwood), true);
            fire_in(&mut app, AnswerKind::Flow, "f");
            app.update();
            assert_eq!(lines(&app), vec![("Heartwood · the climate brightens".to_string(), JourneyKind::Note)]);
            fire_in(&mut app, AnswerKind::Reserve, &reserve_world_line(1.0));
            app.update();
            assert_eq!(lines(&app).last().cloned(), Some(("Heartwood · repair-rights held".to_string(), JourneyKind::Note)));
            assert_eq!(lines(&app).len(), 2);
        }

        #[test]
        fn wa1_place_line_skips_unbanked_reserve_tend_take_and_idle() {
            for (kind, line) in [(AnswerKind::Reserve, reserve_world_line(0.0)), (AnswerKind::Tend, "t".to_string()), (AnswerKind::Take, "k".to_string()), (AnswerKind::Idle, String::new())] {
                let mut app = place_app(Some(PlaceId::Depths), true);
                fire_in(&mut app, kind, &line);
                app.update();
                assert!(lines(&app).is_empty(), "{kind:?} pushes nothing");
            }
        }

        #[test]
        fn wa1_place_line_is_not_repeated_and_waits_for_a_change() {
            let mut app = place_app(Some(PlaceId::Sanctuary), true);
            fire_in(&mut app, AnswerKind::Flow, "f");
            app.update();
            fire_in(&mut app, AnswerKind::Flow, "again");
            app.update();
            assert_eq!(lines(&app).len(), 1, "the same place line is not pushed twice");
            app.world_mut().resource_mut::<AbundanceJourneyEcho>().lines.clear();
            app.update();
            assert!(lines(&app).is_empty(), "an unchanged answer pushes nothing, even into an empty feed");
        }

        #[test]
        fn wa1_place_line_names_the_current_place() {
            for place in [PlaceId::Sanctuary, PlaceId::Heartwood, PlaceId::Depths] {
                let mut app = place_app(Some(place), true);
                fire_in(&mut app, AnswerKind::Flow, "f");
                app.update();
                assert_eq!(lines(&app)[0].0, format!("{} · the climate brightens", place.chip_name()));
            }
        }

        #[test]
        fn wa1_place_line_needs_travel_and_echo() {
            let mut app = place_app(None, true);
            fire_in(&mut app, AnswerKind::Flow, "f");
            app.update();
            assert!(lines(&app).is_empty(), "no travel state: no line");
            let mut app = place_app(Some(PlaceId::Heartwood), false);
            fire_in(&mut app, AnswerKind::Flow, "f");
            app.update();
            assert!(app.world().get_resource::<AbundanceJourneyEcho>().is_none(), "no echo: nothing to write, nothing made");
        }

        #[test]
        fn wa1_paint_idle_or_expired_answer_changes_nothing() {
            let (mut app, fog, node_e) = paint_app(10.0);
            let before = (app.world().resource::<GlobalAmbientLight>().brightness, linear(&app, fog));
            app.update();
            assert_eq!(app.world().resource::<GlobalAmbientLight>().brightness, before.0);
            assert_eq!(linear(&app, fog), before.1);
            assert_eq!(node(&app, node_e), (0.0, 0.5));
            fire_in(&mut app, AnswerKind::Flow, "f");
            let until = answer(&app).until;
            set_now(&mut app, until + 1.0);
            app.update();
            assert_eq!(app.world().resource::<GlobalAmbientLight>().brightness, before.0, "an expired answer paints nothing");
            assert_eq!(node(&app, node_e), (0.0, 0.5), "and pulses nothing");
        }

        #[test]
        fn wa1_paint_flow_and_reserve_set_their_own_fog() {
            let (mut app, fog, _) = paint_app(0.0);
            fire_in(&mut app, AnswerKind::Flow, "f");
            app.update();
            let flow = linear(&app, fog).expect("flow writes a linear fog");
            fire_in(&mut app, AnswerKind::Reserve, "r");
            app.update();
            let reserve = linear(&app, fog).expect("reserve writes a linear fog");
            assert!(flow.0 < flow.1 && reserve.0 < reserve.1);
            assert!(flow.0 > reserve.0 && flow.1 > reserve.1, "flow clears the air further out than reserve");
        }

        #[test]
        fn wa1_paint_tend_and_take_leave_the_fog_alone() {
            for kind in [AnswerKind::Tend, AnswerKind::Take] {
                let (mut app, fog, _) = paint_app(0.0);
                let before = linear(&app, fog);
                fire_in(&mut app, kind, "x");
                app.update();
                assert_eq!(linear(&app, fog), before, "{kind:?} does not write fog");
            }
        }

        #[test]
        fn wa1_paint_ambient_follows_warmth_and_fade() {
            let (mut app, _, _) = paint_app(0.0);
            fire_in(&mut app, AnswerKind::Flow, "f");
            app.update();
            let full = app.world().resource::<GlobalAmbientLight>().brightness;
            assert!(full > 280.0, "a live flow lifts ambient above its 280 base");
            let w = answer(&app).warmth;
            assert!((full - (280.0 + w * 220.0)).abs() < 1e-3, "fresh answer: full fade");
            let until = answer(&app).until;
            set_now(&mut app, until - 1.7);
            app.update();
            let half = app.world().resource::<GlobalAmbientLight>().brightness;
            assert!((half - (280.0 + w * 0.5 * 220.0)).abs() < 1e-3, "1.7 s left of a 3.4 s fade is half warmth, got {half}");
            set_now(&mut app, until - 0.001);
            app.update();
            assert!(app.world().resource::<GlobalAmbientLight>().brightness < half, "the lift keeps fading to the end");
        }

        #[test]
        fn wa1_paint_pulses_nodes_once_per_new_kind_and_tend_flow_feed_vitality() {
            let (mut app, _, n) = paint_app(0.0);
            fire_in(&mut app, AnswerKind::Take, "k");
            app.update();
            let (pulse, vit) = node(&app, n);
            assert!(pulse > 0.0 && vit == 0.5, "take pulses but does not feed vitality");
            app.update();
            assert_eq!(node(&app, n), (pulse, vit), "the same live kind does not pulse again");
            fire_in(&mut app, AnswerKind::Tend, "t");
            app.update();
            let (pulse2, vit2) = node(&app, n);
            assert!(pulse2 > pulse && vit2 > 0.5, "a new kind pulses again and tend feeds vitality");
            fire_in(&mut app, AnswerKind::Flow, "f");
            app.update();
            assert!(node(&app, n).1 > vit2, "flow feeds vitality too");
            fire_in(&mut app, AnswerKind::Reserve, "r");
            let before = node(&app, n).1;
            app.update();
            assert_eq!(node(&app, n).1, before, "reserve pulses but does not feed vitality");
        }

        #[test]
        fn wa1_paint_pulse_and_vitality_are_capped_at_one() {
            let (mut app, _, n) = paint_app(0.0);
            { let mut node = app.world_mut().get_mut::<MercyHarvestNode>(n).unwrap(); node.pulse = 0.9; node.vitality = 0.99; }
            fire_in(&mut app, AnswerKind::Flow, "f");
            app.update();
            assert_eq!(node(&app, n), (1.0, 1.0));
        }

        #[test]
        fn wa1_paint_same_kind_pulses_again_after_it_lapses() {
            let (mut app, _, n) = paint_app(0.0);
            fire_in(&mut app, AnswerKind::Tend, "t");
            app.update();
            let first = node(&app, n).0;
            let until = answer(&app).until;
            set_now(&mut app, until + 1.0);
            app.update();
            set_now(&mut app, 0.0);
            fire_in(&mut app, AnswerKind::Tend, "t");
            app.update();
            assert!(node(&app, n).0 > first, "after a lapse the same kind counts as new");
        }

        #[test]
        fn wa1_plugin_registers_the_answer_and_its_systems() {
            let mut app = App::new();
            app.init_resource::<RbeAllocateChoice>().init_resource::<SoftRbePool>().init_resource::<GlobalAmbientLight>();
            set_now(&mut app, 1.0);
            app.add_plugins(WorldAnswerPlugin);
            assert!(app.world().get_resource::<WorldAnswer>().is_some());
            app.world_mut().resource_mut::<SoftRbePool>().vitality = 2.0;
            choose(&mut app, AllocatePath::FlowOutward, 1);
            app.update();
            assert_eq!(answer(&app).kind, AnswerKind::Flow, "the plugin schedules notice_allocate");
            assert!(app.world().resource::<GlobalAmbientLight>().brightness > 280.0, "and paint_world_answer");
        }
    }
}
