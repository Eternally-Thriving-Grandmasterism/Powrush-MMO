//! Lived-hour Crownstone set-piece — Slice 11 (v23.2.15)
//!
//! After Hour three held (book) + embassy seat, E Witness — read-first, not damage.
//! Path stays Unset. Dies in Peace. Contact: info@Rathor.ai

use bevy::prelude::*;

use shared::crownstone::CrownstoneState;

use crate::coop_voice::VoiceYard;
use crate::embassy::EmbassyYard;
use crate::first_harvest_epiphany::FirstHarvestEpiphany;
use crate::hour_sacred::HourSacred;
use crate::ledger_bind::LedgerYard;
use crate::soft_play_bindings;
use crate::thriving_moments::{fire_thriving, ThrivingKind, ThrivingMoments};

#[derive(Resource, Debug, Clone, Default)]
pub struct CrownstoneYard {
    pub stone: CrownstoneState,
}

#[derive(Component)]
struct CrownstoneSlabRoot;
#[derive(Component)]
struct CrownstoneSlabText;

pub struct CrownstonePlugin;

impl Plugin for CrownstonePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CrownstoneYard>()
            .add_systems(Startup, spawn_crownstone_slab)
            .add_systems(PreUpdate, mark_crownstone_near)
            .add_systems(Update, (handle_crownstone.before(crate::embassy::handle_embassy), update_crownstone_slab).after(crate::input::InputMapSet).before(crate::feel_move::raise_buffered_use));
    }
}

fn spawn_crownstone_slab(mut commands: Commands) {
    commands
        .spawn((
            (
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(164.0),
                    right: Val::Px(16.0),
                    width: Val::Px(420.0),
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                    justify_content: JustifyContent::FlexStart,
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.10, 0.06, 0.14, 0.92)),
                BorderColor::all(Color::srgba(0.78, 0.52, 0.95, 0.55)),
                Visibility::Hidden,
            ),
            CrownstoneSlabRoot,
        ))
        .with_children(|p| {
            p.spawn((
                (
Text::new(""),
TextFont { font_size: FontSize::Px(14.0 / 1.2), ..default() },
TextColor(Color::srgb(0.94, 0.84, 1.0)),
),
                CrownstoneSlabText,
            ));
        });
}

/// HEARTWOOD-LOOK-1 — the slab's one plain line (was "Crownstone · integrity 1 · path Unset · E Witness").
pub const SLAB_LINE: &str = "E · See the Crownstone";

/// HEARTWOOD-LOOK-1 (HUD-QUIET-1) — the slab shows only while it is the next thing to do: the stone is live, not yet seen, and no
/// goal is waiting on the Now card.
pub fn slab_shows(live: bool, witnessed: bool, goal_waiting: bool) -> bool {
    live && !witnessed && !goal_waiting
}

fn stone_live(hour: &HourSacred, embassy: &EmbassyYard) -> bool {
    hour.hour_three_complete && hour.charter_skin_live() && embassy.embassy.seated
}

fn mark_crownstone_near(
    hour: Res<HourSacred>,
    yard: Res<CrownstoneYard>,
    embassy: Res<EmbassyYard>,
    voice: Res<VoiceYard>,
    ledger: Res<LedgerYard>,
    mut epi: ResMut<FirstHarvestEpiphany>,
) {
    epi.crownstone_near = stone_live(&hour, &embassy)
        && !yard.stone.witnessed
        && !voice.sash_open
        && !ledger.sash_open;
}

pub(crate) fn handle_crownstone(
    keyboard: Res<ButtonInput<KeyCode>>,
    input: Option<Res<crate::input::PlayerInput>>,
    hour: Res<HourSacred>,
    embassy: Res<EmbassyYard>,
    voice: Res<VoiceYard>,
    ledger: Res<LedgerYard>,
    mut yard: ResMut<CrownstoneYard>,
    mut moments: ResMut<ThrivingMoments>,
    ctx: (Option<Res<crate::title_screen::LaunchDoor>>, Option<Res<crate::title_screen::HouseLabel>>, Option<Res<crate::licences_screen::LicencesScreen>>, Option<Res<crate::hex_travel::PlacesPlate>>),
    time: Res<Time>,
) {
    if !stone_live(&hour, &embassy) {
        return;
    }
    yard.stone.reveal();
    if voice.sash_open || ledger.sash_open {
        return;
    }
    if crate::title_screen::keys_captured(ctx.0.as_deref(), ctx.1.as_deref(), ctx.2.as_deref(), ctx.3.as_deref()) || !(keyboard.just_pressed(soft_play_bindings::INTERACT) || input.as_ref().is_some_and(|i| i.interact)) {
        return;
    }
    let step = yard.stone.witness();
    if step == "witnessed" {
        fire_thriving(
            &mut moments,
            ThrivingKind::FirstCrownstone,
            time.elapsed_secs_f64(),
        );
    }
}

fn update_crownstone_slab(
    hour: Res<HourSacred>,
    embassy: Res<EmbassyYard>,
    yard: Res<CrownstoneYard>,
    goal: Option<Res<crate::first_session_guidance::GoalLine>>,
    mut root: Query<&mut Visibility, With<CrownstoneSlabRoot>>,
    mut text_q: Query<&mut Text, With<CrownstoneSlabText>>,
) {
    let goal_waiting = goal.is_some_and(|g| !g.0.is_empty());
    let show = slab_shows(stone_live(&hour, &embassy), yard.stone.witnessed, goal_waiting);
    for mut vis in &mut root {
        vis.set_if_neq(if show { Visibility::Visible } else { Visibility::Hidden });
    }
    if !show {
        return;
    }
    for mut text in &mut text_q {
        if text.as_str() != SLAB_LINE {
            **text = SLAB_LINE.to_string();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::embassy::EmbassyYard;
    use shared::space_law::HexFlag;

    #[test]
    fn hour_three_gates_witness() {
        let _env = crate::test_env::lock();
        let hour = HourSacred {
            session: shared::space_law::SpaceSession::default(),
            complete: true,
            hour_three_complete: false,
        };
        let embassy = EmbassyYard { embassy: shared::embassy::Embassy::default() };
        assert!(!stone_live(&hour, &embassy));
    }

    #[test]
    fn peace_hides_stone() {
        let _env = crate::test_env::lock();
        let hour = HourSacred::default();
        assert_eq!(hour.hex(), HexFlag::Peace);
        let embassy = EmbassyYard { embassy: shared::embassy::Embassy::default() };
        assert!(!stone_live(&hour, &embassy));
    }

    fn crown_app(inner: shared::local_settings::LocalSettings) -> App {
        use shared::embassy::Embassy;
        use shared::ledger_bind::LedgerBoard;
        use shared::space_law::{CharterKind, SpaceSession};
        let mut app = crate::heartwood_plaque::kh_sync::app(inner);
        app.insert_resource(HourSacred { session: SpaceSession { charter_id: Some("house-local".into()), hex: HexFlag::Frontier, kind: CharterKind::House, ..Default::default() }, complete: true, hour_three_complete: true }).insert_resource(EmbassyYard { embassy: Embassy { seated: true, ..Default::default() } }).insert_resource(LedgerYard { board: LedgerBoard::default(), sash_open: false }).insert_resource(VoiceYard::default()).insert_resource(ThrivingMoments::default()).insert_resource(FirstHarvestEpiphany::default()).add_plugins(CrownstonePlugin);
        app
    }
    fn witnessed(app: &App) -> bool { app.world().resource::<CrownstoneYard>().stone.witnessed }
    /// KEY-HINTS-SYNC-1 KH-C. Pad South witnesses; sash, rebound F, and default E are guards.
    #[test]
    fn kh_c_pad_south_sets_witnessed() {
        use shared::local_settings::{LocalSettings, PeaceKey};
        let mut sash = crown_app(LocalSettings::peace_defaults());
        sash.world_mut().resource_mut::<VoiceYard>().sash_open = true; crate::heartwood_plaque::kh_sync::south(&mut sash); sash.update(); assert!(!witnessed(&sash), "C2 sash");
        let mut rebound = LocalSettings::peace_defaults(); rebound.key_use = PeaceKey::F;
        let mut app = crown_app(rebound); crate::heartwood_plaque::kh_sync::key_f(&mut app); app.update(); assert!(witnessed(&app), "C3 rebound F");
        let mut app = crown_app(LocalSettings::peace_defaults());
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(soft_play_bindings::INTERACT); app.update(); assert!(witnessed(&app), "C4 default E");
        let mut app = crown_app(LocalSettings::peace_defaults()); app.update();
        let stone = &app.world().resource::<CrownstoneYard>().stone; assert!(!stone.witnessed && !stone.last_line.is_empty(), "C0");
        crate::heartwood_plaque::kh_sync::south(&mut app); app.update(); assert!(witnessed(&app), "KH-C");
    }
    /// KEY-HINTS-SYNC-1 KH-O. Crownstone reads after input and before the Use buffer.
    #[test]
    fn kh_o_crownstone_reads_between_input_and_buffer() {
        use bevy::ecs::system::IntoSystem as Sys;
        let mut app = crown_app(shared::local_settings::LocalSettings::peace_defaults()); app.update();
        let i = crate::heartwood_plaque::kh_sync::ord(&mut app, Sys::system_type_id(&crate::input::handle_player_input));
        let r = crate::heartwood_plaque::kh_sync::ord(&mut app, Sys::system_type_id(&handle_crownstone));
        let b = crate::heartwood_plaque::kh_sync::ord(&mut app, Sys::system_type_id(&crate::feel_move::raise_buffered_use));
        assert!(i < r && r < b, "KH-O order {i} {r} {b}");
    }

    /// CLIMATE-CROWN-VIS-NEQ-1 CS1–CS2. crown_app (stone live) with a Last (Visibility, is_changed) tape on the Crownstone slab root.
    #[derive(Resource, Default)] struct CsTape(Vec<(Visibility, bool)>);
    fn cs_tape(q: Query<Ref<Visibility>, With<CrownstoneSlabRoot>>, mut t: ResMut<CsTape>) { t.0.extend(q.iter().map(|v| (*v, v.is_changed()))); }
    fn cs_app() -> App {
        let mut app = crown_app(shared::local_settings::LocalSettings::peace_defaults()); app.init_resource::<CsTape>().add_systems(Last, cs_tape);
        app.update(); app.update(); app.world_mut().resource_mut::<CsTape>().0.clear(); app
    }
    fn cs_run(app: &mut App, n: usize) -> Vec<(Visibility, bool)> {
        let mut out = Vec::new();
        for _ in 0..n { app.update(); let v = *app.world_mut().query_filtered::<&Visibility, With<CrownstoneSlabRoot>>().single(app.world()).unwrap(); let e = *app.world().resource::<CsTape>().0.last().unwrap(); assert_eq!(v, e.0, "final Visibility each step"); out.push(e); }
        app.world_mut().resource_mut::<CsTape>().0.clear(); out
    }
    #[test] fn climate_crown_vis_neq_1_cs1_live_stone_slab_steady_unmarked() {
        let mut app = cs_app();
        assert_eq!(cs_run(&mut app, 3), vec![(Visibility::Visible, false); 3], "CS1 live steady: Visible, no is_changed after settle");
    }
    #[test] fn climate_crown_vis_neq_1_cs2_embassy_unseat_then_reseat_marks_once_each() {
        let (mut app, v, h) = (cs_app(), Visibility::Visible, Visibility::Hidden);
        let env = crate::test_env::lock();
        app.insert_resource(EmbassyYard { embassy: shared::embassy::Embassy::default() });
        drop(env);
        assert_eq!(cs_run(&mut app, 3), vec![(h, true), (h, false), (h, false)], "CS2 unseat: Hidden changed once, then quiet");
        app.world_mut().resource_mut::<EmbassyYard>().embassy.seated = true;
        assert_eq!(cs_run(&mut app, 2), vec![(v, true), (v, false)], "CS2 reseat: Visible changed once, then quiet");
    }

    /// CARD CROWNSTONE-SLAB-EDGE-TESTS-1 — `stone_live` gates, `mark_crownstone_near`, `handle_crownstone`
    /// reveal/witness/menus and `update_crownstone_slab`, through a real `App`. Yards are built directly,
    /// so no hour-two file is read.
    mod cs1 {
        use super::super::*;
        use shared::embassy::Embassy;
        use shared::ledger_bind::LedgerBoard;
        use shared::space_law::{CharterKind, HexFlag, SpaceSession};
        use std::time::Duration;

        fn hour(three: bool, charter: bool) -> HourSacred {
            let session = if charter {
                SpaceSession { charter_id: Some("house-local".into()), hex: HexFlag::Frontier, kind: CharterKind::House, ..Default::default() }
            } else {
                SpaceSession::default()
            };
            HourSacred { session, complete: true, hour_three_complete: three }
        }
        fn embassy(seated: bool) -> EmbassyYard { EmbassyYard { embassy: Embassy { seated, ..Default::default() } } }
        fn voice(open: bool) -> VoiceYard { VoiceYard { voice: Default::default(), sash_open: open } }
        fn ledger(open: bool) -> LedgerYard { LedgerYard { board: LedgerBoard::default(), sash_open: open } }
        fn base(live: bool) -> App {
            let mut app = App::new();
            app.insert_resource(hour(live, live)).insert_resource(embassy(live)).insert_resource(voice(false)).insert_resource(ledger(false));
            app.init_resource::<CrownstoneYard>().init_resource::<FirstHarvestEpiphany>().init_resource::<ThrivingMoments>().init_resource::<ButtonInput<KeyCode>>();
            let mut t = Time::<()>::default();
            t.advance_by(Duration::from_secs_f64(8.5));
            app.insert_resource(t);
            app
        }
        fn near_app(live: bool) -> App { let mut app = base(live); app.add_systems(Update, mark_crownstone_near); app }
        fn press_app(live: bool) -> App { let mut app = base(live); app.add_systems(Update, handle_crownstone); app }
        fn near(app: &App) -> bool { app.world().resource::<FirstHarvestEpiphany>().crownstone_near }
        fn stone(app: &App) -> &CrownstoneState { &app.world().resource::<CrownstoneYard>().stone }
        fn press_e(app: &mut App) {
            let mut kb = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            kb.release_all();
            kb.clear();
            kb.press(soft_play_bindings::INTERACT);
            app.update();
        }
        fn revealed() -> String { let mut s = CrownstoneState::default(); s.reveal(); s.last_line }
        fn seen() -> String { let mut s = CrownstoneState::default(); s.witness(); s.last_line }

        #[test]
        fn cs1_stone_needs_hour_three_charter_and_a_seat() {
            let _env = crate::test_env::lock();
            assert!(stone_live(&hour(true, true), &embassy(true)), "all three: live");
            assert!(!stone_live(&hour(false, true), &embassy(true)), "no hour three");
            assert!(!stone_live(&hour(true, false), &embassy(true)), "no charter skin (Peace)");
            assert!(!stone_live(&hour(true, true), &embassy(false)), "no embassy seat");
        }

        #[test]
        fn cs1_near_only_while_live_unwitnessed_and_no_sash() {
            let _env = crate::test_env::lock();
            let mut app = near_app(true);
            app.update();
            assert!(near(&app), "live, unwitnessed, sashes shut: near");
            app.world_mut().resource_mut::<CrownstoneYard>().stone.witnessed = true;
            app.update();
            assert!(!near(&app), "a witnessed stone is no longer near");
            app.world_mut().resource_mut::<CrownstoneYard>().stone.witnessed = false;
            app.world_mut().resource_mut::<VoiceYard>().sash_open = true;
            app.update();
            assert!(!near(&app), "voice sash open");
            app.world_mut().resource_mut::<VoiceYard>().sash_open = false;
            app.world_mut().resource_mut::<LedgerYard>().sash_open = true;
            app.update();
            assert!(!near(&app), "ledger sash open");
        }

        #[test]
        fn cs1_near_is_cleared_when_the_stone_is_not_live() {
            let _env = crate::test_env::lock();
            let mut app = near_app(false);
            app.world_mut().resource_mut::<FirstHarvestEpiphany>().crownstone_near = true;
            app.update();
            assert!(!near(&app), "a stale near is written back to false");
        }

        #[test]
        fn cs1_dead_stone_neither_reveals_nor_witnesses() {
            let _env = crate::test_env::lock();
            let mut app = press_app(false);
            press_e(&mut app);
            assert!(stone(&app).last_line.is_empty() && !stone(&app).witnessed);
            assert!(app.world().resource::<ThrivingMoments>().fired.is_empty());
        }

        #[test]
        fn cs1_live_stone_reveals_without_a_press() {
            let _env = crate::test_env::lock();
            let mut app = press_app(true);
            app.update();
            assert_eq!(stone(&app).last_line, revealed());
            assert!(!stone(&app).witnessed, "revealing is not witnessing");
        }

        #[test]
        fn cs1_e_witnesses_and_fires_the_first_crownstone_moment() {
            let _env = crate::test_env::lock();
            let mut app = press_app(true);
            press_e(&mut app);
            assert!(stone(&app).witnessed);
            assert_eq!(stone(&app).last_line, seen());
            let m = app.world().resource::<ThrivingMoments>();
            assert_eq!(m.fired, vec![ThrivingKind::FirstCrownstone]);
            assert_eq!(m.queue, vec![(ThrivingKind::FirstCrownstone, 8.5)], "queued at the frame time");
        }

        #[test]
        fn cs1_pad_or_buffered_use_witnesses_too() {
            let _env = crate::test_env::lock();
            let mut app = press_app(true);
            app.insert_resource(crate::input::PlayerInput { interact: true, ..Default::default() });
            app.update();
            assert!(stone(&app).witnessed, "PlayerInput.interact witnesses without a key");
        }

        #[test]
        fn cs1_no_press_and_other_keys_do_not_witness() {
            let _env = crate::test_env::lock();
            let mut app = press_app(true);
            app.insert_resource(crate::input::PlayerInput::default());
            app.update();
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyQ);
            app.update();
            assert!(!stone(&app).witnessed);
        }

        #[test]
        fn cs1_a_second_press_fires_nothing_new() {
            let _env = crate::test_env::lock();
            let mut app = press_app(true);
            press_e(&mut app);
            app.world_mut().resource_mut::<ThrivingMoments>().fired.clear();
            press_e(&mut app);
            assert!(app.world().resource::<ThrivingMoments>().fired.is_empty(), "witness is idle once seen, so no second moment");
            assert_eq!(stone(&app).last_line, seen());
        }

        #[test]
        fn cs1_open_sashes_reveal_but_block_the_witness() {
            let _env = crate::test_env::lock();
            for which in 0..2 {
                let mut app = press_app(true);
                if which == 0 { app.world_mut().resource_mut::<VoiceYard>().sash_open = true; } else { app.world_mut().resource_mut::<LedgerYard>().sash_open = true; }
                press_e(&mut app);
                assert_eq!(stone(&app).last_line, revealed(), "sash {which}: the stone still reveals");
                assert!(!stone(&app).witnessed, "sash {which}: E belongs to the sash");
            }
        }

        #[test]
        fn cs1_open_menus_block_the_witness() {
            use crate::title_screen::{HouseLabel, LaunchDoor};
            let _env = crate::test_env::lock();
            let cases: [(&str, fn(&mut App)); 5] = [
                ("title door", |a| { a.insert_resource(LaunchDoor::Title); }),
                ("name house door", |a| { a.insert_resource(LaunchDoor::NameHouse); }),
                ("pause plate", |a| { a.init_resource::<HouseLabel>(); a.world_mut().resource_mut::<HouseLabel>().settings_open = true; }),
                ("licences", |a| { a.init_resource::<crate::licences_screen::LicencesScreen>(); a.world_mut().resource_mut::<crate::licences_screen::LicencesScreen>().open = true; }),
                ("places plate", |a| { a.init_resource::<crate::hex_travel::PlacesPlate>(); a.world_mut().resource_mut::<crate::hex_travel::PlacesPlate>().open = true; }),
            ];
            for (name, set) in cases {
                let mut app = press_app(true);
                set(&mut app);
                press_e(&mut app);
                assert!(!stone(&app).witnessed, "{name} keeps E");
            }
            let mut app = press_app(true);
            app.insert_resource(LaunchDoor::InYard);
            press_e(&mut app);
            assert!(stone(&app).witnessed, "fixture: in the yard with menus shut, E witnesses");
        }

        fn slab_app(live: bool) -> (App, Entity, Entity) {
            let mut app = base(live);
            app.add_systems(Startup, spawn_crownstone_slab).add_systems(Update, update_crownstone_slab);
            app.update();
            let root = app.world_mut().query_filtered::<Entity, With<CrownstoneSlabRoot>>().single(app.world()).unwrap();
            let text = app.world_mut().query_filtered::<Entity, With<CrownstoneSlabText>>().single(app.world()).unwrap();
            (app, root, text)
        }
        fn shown(app: &App, e: Entity) -> Visibility { *app.world().get::<Visibility>(e).unwrap() }
        fn line(app: &App, e: Entity) -> String { app.world().get::<Text>(e).unwrap().as_str().to_string() }

        #[test]
        fn cs1_slab_hidden_and_blank_while_the_stone_is_dead() {
            let _env = crate::test_env::lock();
            let (mut app, root, text) = slab_app(false);
            app.update();
            assert_eq!(shown(&app, root), Visibility::Hidden);
            assert_eq!(line(&app, text), "", "a dead stone writes no line");
        }

        #[test]
        fn cs1_slab_shows_the_stone_line_and_follows_the_witness() {
            let _env = crate::test_env::lock();
            let (mut app, root, text) = slab_app(true);
            assert_eq!(shown(&app, root), Visibility::Visible);
            assert_eq!(line(&app, text), SLAB_LINE, "HEARTWOOD-LOOK-1: an unseen stone shows the plain line");
            app.world_mut().resource_mut::<CrownstoneYard>().stone.witness();
            app.update();
            assert_eq!(shown(&app, root), Visibility::Hidden, "HEARTWOOD-LOOK-1: once seen, the slab goes");
        }

        #[test]
        fn cs1_slab_hides_again_when_the_seat_is_lost() {
            let _env = crate::test_env::lock();
            let (mut app, root, text) = slab_app(true);
            app.world_mut().resource_mut::<EmbassyYard>().embassy.seated = false;
            app.world_mut().resource_mut::<CrownstoneYard>().stone.witness();
            app.update();
            assert_eq!(shown(&app, root), Visibility::Hidden);
            assert_eq!(line(&app, text), SLAB_LINE, "hidden: the text is left as it was");
        }

        /// HEARTWOOD-LOOK-1 C1 — the slab's rule as a table: live, unseen and no goal waiting; and the plain line passes the word budget.
        #[test]
        fn hwl1_c1_slab_shows_only_when_it_is_next() {
            assert!(slab_shows(true, false, false));
            assert!(!slab_shows(false, false, false), "dead stone");
            assert!(!slab_shows(true, true, false), "already seen");
            assert!(!slab_shows(true, false, true), "a goal is waiting");
            assert!(SLAB_LINE.split_whitespace().filter(|w| *w != "·").count() <= 6 && SLAB_LINE.chars().count() <= 44);
            for jargon in ["integrity", "path", "Unset", "Witness"] { assert!(!SLAB_LINE.contains(jargon), "{jargon}"); }
        }

        /// HEARTWOOD-LOOK-1 C2 — in the app, a waiting goal hides the live slab and clearing the goal shows it again.
        #[test]
        fn hwl1_c2_a_waiting_goal_hides_the_slab() {
            let _env = crate::test_env::lock();
            let (mut app, root, text) = slab_app(true);
            assert_eq!(shown(&app, root), Visibility::Visible, "no goal resource: shows");
            app.insert_resource(crate::first_session_guidance::GoalLine("Answer the muster beacon".into()));
            app.update();
            assert_eq!(shown(&app, root), Visibility::Hidden, "a goal is waiting");
            app.insert_resource(crate::first_session_guidance::GoalLine(String::new()));
            app.update();
            assert_eq!((shown(&app, root), line(&app, text)), (Visibility::Visible, SLAB_LINE.to_string()), "no goal: shows the plain line");
        }

        #[test]
        fn cs1_plugin_inits_the_yard_and_spawns_a_hidden_slab() {
            let _env = crate::test_env::lock();
            let mut app = base(false);
            app.world_mut().remove_resource::<CrownstoneYard>();
            app.add_plugins(CrownstonePlugin);
            app.update();
            assert!(app.world().get_resource::<CrownstoneYard>().is_some());
            let root = app.world_mut().query_filtered::<Entity, With<CrownstoneSlabRoot>>().single(app.world()).unwrap();
            assert_eq!(shown(&app, root), Visibility::Hidden);
            app.insert_resource(hour(true, true)).insert_resource(embassy(true));
            app.update();
            assert!(near(&app) && shown(&app, root) == Visibility::Visible, "the plugin schedules near, handle and slab");
        }
    }
}
