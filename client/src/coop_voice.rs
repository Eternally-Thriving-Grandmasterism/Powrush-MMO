//! Lived-hour Co-op Voice — Slice 4 (v23.2.8)
//!
//! G opens Voice (quorum cards). E on the beacon votes aye; Digit2 nay.
//! Dies in Peace. Contact: info@Rathor.ai

use bevy::prelude::*;

use shared::coop_voice::CoopVoice;

use crate::first_harvest_epiphany::FirstHarvestEpiphany;
use crate::hud_anchor_registry::{HudSlab, ID_VOICE, VOICE};
use crate::hour_sacred::HourSacred;
use crate::soft_play_bindings;
use crate::thriving_moments::{fire_thriving, ThrivingKind, ThrivingMoments};
use crate::title_screen::{TITLE_BORDER, TITLE_PLATE_BG, TITLE_TEXT_PRIMARY};

/// Client wrap. Shared `CoopVoice` stays Bevy-free (HourSacred / FactoryYard pattern).
#[derive(Resource, Debug, Clone, Default)]
pub struct VoiceYard {
    pub voice: CoopVoice,
    pub sash_open: bool,
}

#[derive(Component)]
struct VoiceSlabRoot;
#[derive(Component)]
struct VoiceSlabText;

pub struct CoopVoicePlugin;

impl Plugin for CoopVoicePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<VoiceYard>()
            .add_systems(Startup, spawn_voice_slab)
            .add_systems(PreUpdate, mark_beacon_voice)
            .add_systems(Update, (handle_voice, update_voice_slab));
    }
}

fn spawn_voice_slab(mut commands: Commands) {
    commands
        .spawn((
            (
                Node {
                    position_type: PositionType::Absolute,
                    bottom: VOICE.bottom(),
                    right: VOICE.right(),
                    width: Val::Px(560.0),
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(TITLE_PLATE_BG.with_alpha(1.0)),
                BorderColor::all(TITLE_BORDER.with_alpha(1.0)),
                Visibility::Hidden,
            ),
            VoiceSlabRoot,
            HudSlab(ID_VOICE),
        ))
        .with_children(|p| {
            p.spawn((
                (
Text::new(""),
TextFont { font_size: FontSize::Px(14.0 / 1.2), ..default() },
TextColor(TITLE_TEXT_PRIMARY),
),
                VoiceSlabText,
            ));
        });
}

fn mark_beacon_voice(
    hour: Res<HourSacred>,
    yard: Res<VoiceYard>,
    mut epi: ResMut<FirstHarvestEpiphany>,
) {
    epi.beacon_voice = hour.charter_skin_live()
        && yard.sash_open
        && yard.voice.open_card().is_some();
}

pub(crate) fn handle_voice(
    keyboard: Res<ButtonInput<KeyCode>>,
    hour: Res<HourSacred>,
    mut yard: ResMut<VoiceYard>,
    mut moments: ResMut<ThrivingMoments>,
    time: Res<Time>,
) {
    if hour.hex() == shared::space_law::HexFlag::Peace {
        yard.sash_open = false;
        return;
    }
    if !hour.charter_skin_live() {
        yard.sash_open = false;
        return;
    }
    yard.voice.ensure_tutorial();
    if keyboard.just_pressed(soft_play_bindings::SASH) {
        yard.sash_open = !yard.sash_open;
        return;
    }
    if !yard.sash_open {
        return;
    }
    let aye = keyboard.just_pressed(soft_play_bindings::INTERACT)
        || keyboard.just_pressed(KeyCode::Digit1);
    let nay = keyboard.just_pressed(KeyCode::Digit2);
    if !aye && !nay {
        return;
    }
    let step = yard.voice.vote_local(aye);
    if step == "carried" {
        fire_thriving(
            &mut moments,
            ThrivingKind::FirstVoice,
            time.elapsed_secs_f64(),
        );
    }
}

fn update_voice_slab(
    hour: Res<HourSacred>,
    yard: Res<VoiceYard>,
    mut root: Query<&mut Visibility, With<VoiceSlabRoot>>,
    mut text_q: Query<&mut Text, With<VoiceSlabText>>,
) {
    let show = hour.charter_skin_live() && yard.sash_open;
    for mut vis in &mut root {
        *vis = if show {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if !show {
        return;
    }
    let line = yard.voice.beacon_line();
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

    /// CARD VP-SLABS-REGAL-3 — the co-op voice slab rests on the title palette:
    /// opaque TITLE_PLATE_BG plate, TITLE_BORDER rim at alpha 1, TITLE_TEXT_PRIMARY text.
    #[test]
    fn slabs_regal3_voice_slab_rests_on_title_palette() {
        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .add_systems(Startup, spawn_voice_slab);
        app.update();
        let mut q = app
            .world_mut()
            .query_filtered::<(&BorderColor, &BackgroundColor), With<VoiceSlabRoot>>();
        let (border, bg) = q.single(app.world()).unwrap();
        let (border, bg) = (({
            assert_eq!(border.top, border.right, "border edges");
            assert_eq!(border.top, border.bottom, "border edges");
            assert_eq!(border.top, border.left, "border edges");
            border.top
        }).to_srgba(), bg.0.to_srgba());
        let mut t = app.world_mut().query_filtered::<&TextColor, With<VoiceSlabText>>();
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

    /// CARD VOICE-ABOVE-LEDGER-1 — voice slab bottom clears the ledger
    /// (ledger bottom 16 + Model B height 119 = 135, plus an 86 px gap).
    #[test]
    fn voice_above_ledger1_slab_bottom_clears_ledger() {
        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .add_systems(Startup, spawn_voice_slab);
        app.update();
        let mut q = app
            .world_mut()
            .query_filtered::<&Node, With<VoiceSlabRoot>>();
        let style = q.single(app.world()).unwrap();
        let bottom = style.bottom;
        assert_eq!(bottom, crate::hud_anchor_registry::VOICE.bottom());
        assert_eq!(style.right, crate::hud_anchor_registry::VOICE.right());
        assert_eq!(style.left, Val::Auto);
        assert_eq!(style.width, Val::Px(560.0));
        assert_eq!(style.margin, UiRect::default());
        let Val::Px(px) = bottom else {
            panic!("voice slab bottom is not Val::Px");
        };
        assert!(
            px > 135.0,
            "voice slab bottom {px} must clear ledger top 135"
        );
    }

    /// ID_VOICE-HUD-AUDIT-1: live charter plus open sash wants Voice Visible. Title (R5) and the Classic clean yard keep it Hidden. Management shows it.
    #[test]
    fn voice_slab_final_hidden_on_title_and_clean_yard_under_real_hud_layout() {
        use crate::{hud_presets::{ActiveHudPreset, HudLayoutPlugin, HudPresetId}, title_screen::LaunchDoor};
        use shared::space_law::{CharterKind, SpaceSession};
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, HudLayoutPlugin)).insert_resource(ActiveHudPreset { id: Some(HudPresetId::Classic) })
            .init_resource::<crate::hex_travel::PlacesPlate>().insert_resource(LaunchDoor::Title)
            .insert_resource(HourSacred { session: SpaceSession { charter_id: Some("house-local".into()), hex: HexFlag::Frontier, kind: CharterKind::House, ..Default::default() }, complete: true, hour_three_complete: true })
            .insert_resource(VoiceYard { sash_open: true, ..default() })
            .add_systems(Startup, spawn_voice_slab).add_systems(Update, update_voice_slab);
        let vis = |app: &mut App| *app.world_mut().query_filtered::<&Visibility, With<VoiceSlabRoot>>().single(app.world()).unwrap();
        (app.update(), app.update()); assert_eq!(vis(&mut app), Visibility::Hidden, "Title: R5 yields Voice");
        app.insert_resource(LaunchDoor::InYard); (app.update(), app.update()); assert_eq!(vis(&mut app), Visibility::Hidden, "Classic clean yard hides Voice");
        app.insert_resource(ActiveHudPreset { id: Some(HudPresetId::Management) }); (app.update(), app.update());
        assert_eq!(vis(&mut app), Visibility::Visible, "control: Management WINDOW shows the open sash");
    }

    #[test]
    fn peace_keeps_sash_closed() {
        let hour = HourSacred::default();
        assert_eq!(hour.hex(), HexFlag::Peace);
        let yard = VoiceYard::default();
        assert!(!yard.sash_open);
        assert!(yard.voice.cards.is_empty());
    }

    // COOP-VOICE-EDGE-TESTS-1
    use bevy::ecs::system::RunSystemOnce;
    use shared::space_law::{CharterKind, SpaceSession};
    use std::time::Duration;

    fn cv1_hour(charter: bool, hex: HexFlag) -> HourSacred {
        HourSacred {
            session: SpaceSession {
                charter_id: charter.then(|| "house-local".to_string()),
                hex,
                kind: CharterKind::House,
                ..Default::default()
            },
            complete: true,
            hour_three_complete: true,
        }
    }

    fn cv1_live() -> HourSacred {
        cv1_hour(true, HexFlag::Frontier)
    }

    fn cv1_world(hour: HourSacred, sash_open: bool, now_secs: u64) -> World {
        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_secs(now_secs));
        world.insert_resource(time);
        world.insert_resource(ButtonInput::<KeyCode>::default());
        world.insert_resource(hour);
        world.insert_resource(VoiceYard {
            sash_open,
            ..default()
        });
        world.insert_resource(ThrivingMoments::default());
        world.insert_resource(FirstHarvestEpiphany::default());
        world
    }

    fn cv1_press(world: &mut World, keys: &[KeyCode]) {
        let mut kb = world.resource_mut::<ButtonInput<KeyCode>>();
        kb.release_all();
        kb.clear();
        for key in keys {
            kb.press(*key);
        }
    }

    fn cv1_step(world: &mut World) {
        world.run_system_once(handle_voice).unwrap();
    }

    fn cv1_yard(world: &World) -> &VoiceYard {
        world.resource::<VoiceYard>()
    }

    #[test]
    fn cv1_peace_or_no_charter_closes_the_sash_and_never_seeds_a_card() {
        for (what, hour) in [
            ("Peace, no charter", cv1_hour(false, HexFlag::Peace)),
            ("Peace with a charter id", cv1_hour(true, HexFlag::Peace)),
            (
                "Frontier without a charter",
                cv1_hour(false, HexFlag::Frontier),
            ),
            ("War without a charter", cv1_hour(false, HexFlag::War)),
        ] {
            let mut world = cv1_world(hour, true, 0);
            cv1_press(&mut world, &[soft_play_bindings::SASH]);
            cv1_step(&mut world);
            let yard = cv1_yard(&world);
            assert!(!yard.sash_open, "{what}: the sash closes");
            assert!(yard.voice.cards.is_empty(), "{what}: no card is seeded");
            assert!(
                yard.voice.last_line.is_empty(),
                "{what}: no line is written"
            );
        }
    }

    #[test]
    fn cv1_a_live_hour_seeds_the_tutorial_once_and_g_toggles_the_sash_without_voting() {
        let mut world = cv1_world(cv1_live(), false, 0);
        cv1_press(&mut world, &[]);
        cv1_step(&mut world);
        assert_eq!(
            cv1_yard(&world).voice.cards.len(),
            1,
            "one tutorial card seeded"
        );
        assert!(!cv1_yard(&world).sash_open, "no key leaves the sash shut");
        for want in [true, false, true] {
            cv1_press(&mut world, &[soft_play_bindings::SASH]);
            cv1_step(&mut world);
            assert_eq!(cv1_yard(&world).sash_open, want, "G toggles");
            assert_eq!(
                cv1_yard(&world).voice.cards.len(),
                1,
                "seeded once, never again"
            );
            assert!(
                cv1_yard(&world).voice.cards[0].voters.is_empty(),
                "G is not a vote"
            );
        }
        assert!(world.resource::<ThrivingMoments>().fired.is_empty());
    }

    #[test]
    fn cv1_a_closed_sash_ignores_every_vote_key() {
        let mut world = cv1_world(cv1_live(), false, 0);
        for key in [
            soft_play_bindings::INTERACT,
            KeyCode::Digit1,
            KeyCode::Digit2,
        ] {
            cv1_press(&mut world, &[key]);
            cv1_step(&mut world);
            let card = &cv1_yard(&world).voice.cards[0];
            assert!(
                card.voters.is_empty(),
                "{key:?} with the sash shut casts nothing"
            );
            assert_eq!(card.settled, None);
        }
        assert!(world.resource::<ThrivingMoments>().fired.is_empty());
    }

    #[test]
    fn cv1_e_and_digit_one_both_carry_and_fire_the_first_voice_moment_at_now() {
        for key in [soft_play_bindings::INTERACT, KeyCode::Digit1] {
            let mut world = cv1_world(cv1_live(), true, 7);
            cv1_press(&mut world, &[key]);
            cv1_step(&mut world);
            let yard = cv1_yard(&world);
            assert_eq!(
                yard.voice.cards[0].settled,
                Some(true),
                "{key:?} carries the one-seat card"
            );
            assert_eq!(yard.voice.cards[0].aye, 1);
            assert_eq!(yard.voice.cards[0].nay, 0);
            assert!(yard.sash_open, "voting leaves the sash open");
            let moments = world.resource::<ThrivingMoments>();
            assert_eq!(moments.fired, vec![ThrivingKind::FirstVoice]);
            assert_eq!(moments.queue, vec![(ThrivingKind::FirstVoice, 7.0)]);
        }
    }

    #[test]
    fn cv1_digit_two_fails_the_card_and_fires_nothing() {
        let mut world = cv1_world(cv1_live(), true, 3);
        cv1_press(&mut world, &[KeyCode::Digit2]);
        cv1_step(&mut world);
        let card = &cv1_yard(&world).voice.cards[0];
        assert_eq!(card.settled, Some(false));
        assert_eq!((card.aye, card.nay), (0, 1));
        assert_eq!(cv1_yard(&world).voice.last_line, card.line());
        assert!(
            world.resource::<ThrivingMoments>().fired.is_empty(),
            "only a carried card fires"
        );
        assert!(world.resource::<ThrivingMoments>().queue.is_empty());
    }

    #[test]
    fn cv1_a_settled_card_takes_no_second_vote_and_the_moment_fires_once() {
        let mut world = cv1_world(cv1_live(), true, 2);
        cv1_press(&mut world, &[soft_play_bindings::INTERACT]);
        cv1_step(&mut world);
        let settled_line = cv1_yard(&world).voice.last_line.clone();
        assert!(
            settled_line.starts_with("Carried"),
            "the carried line is kept: {settled_line}"
        );
        cv1_press(&mut world, &[soft_play_bindings::INTERACT]);
        cv1_step(&mut world);
        let yard = cv1_yard(&world);
        assert_eq!(yard.voice.cards.len(), 1, "no new card appears");
        assert_eq!(yard.voice.cards[0].aye, 1, "no second aye");
        assert_eq!(yard.voice.last_line, "No Voice card on the beacon");
        assert_eq!(
            world.resource::<ThrivingMoments>().queue.len(),
            1,
            "one moment only"
        );
    }

    #[test]
    fn cv1_g_wins_over_a_vote_key_pressed_on_the_same_frame() {
        for start_open in [true, false] {
            let mut world = cv1_world(cv1_live(), start_open, 0);
            cv1_press(
                &mut world,
                &[soft_play_bindings::SASH, soft_play_bindings::INTERACT],
            );
            cv1_step(&mut world);
            let yard = cv1_yard(&world);
            assert_eq!(yard.sash_open, !start_open, "G toggled the sash");
            assert!(
                yard.voice.cards[0].voters.is_empty(),
                "and the same-frame E cast nothing"
            );
            assert!(world.resource::<ThrivingMoments>().fired.is_empty());
        }
    }

    #[test]
    fn cv1_the_beacon_voice_flag_needs_live_charter_open_sash_and_an_open_card() {
        let mut settled = CoopVoice::default();
        settled.ensure_tutorial();
        settled.vote_local(true);
        let mut fresh = CoopVoice::default();
        fresh.ensure_tutorial();
        for (live, sash, voice, want, what) in [
            (true, true, fresh.clone(), true, "all three"),
            (false, true, fresh.clone(), false, "no live charter"),
            (true, false, fresh.clone(), false, "sash shut"),
            (true, true, CoopVoice::default(), false, "no card at all"),
            (true, true, settled.clone(), false, "only a settled card"),
        ] {
            let hour = if live {
                cv1_live()
            } else {
                cv1_hour(true, HexFlag::Peace)
            };
            let mut world = cv1_world(hour, sash, 0);
            world.resource_mut::<VoiceYard>().voice = voice;
            world.resource_mut::<FirstHarvestEpiphany>().beacon_voice = !want;
            world.run_system_once(mark_beacon_voice).unwrap();
            assert_eq!(
                world.resource::<FirstHarvestEpiphany>().beacon_voice,
                want,
                "{what}"
            );
        }
    }

    #[derive(Resource, Default)]
    struct Cv1Tape(Vec<bool>);

    fn cv1_probe(text: Query<Ref<Text>, With<VoiceSlabText>>, mut tape: ResMut<Cv1Tape>) {
        tape.0.push(text.single().unwrap().is_changed());
    }

    #[test]
    fn cv1_the_slab_shows_only_for_a_live_open_sash_and_tracks_the_beacon_line() {
        let mut world = cv1_world(cv1_live(), false, 0);
        world.run_system_once(spawn_voice_slab).unwrap();
        world.resource_mut::<VoiceYard>().voice.ensure_tutorial();
        let vis = |w: &mut World| {
            *w.query_filtered::<&Visibility, With<VoiceSlabRoot>>()
                .single(w)
                .unwrap()
        };
        let text = |w: &mut World| {
            w.query_filtered::<&Text, With<VoiceSlabText>>()
                .single(w)
                .unwrap()
                .0
                .clone()
        };
        world.run_system_once(update_voice_slab).unwrap();
        assert_eq!(vis(&mut world), Visibility::Hidden, "sash shut");
        assert_eq!(text(&mut world), "", "a hidden slab leaves its text alone");
        world.resource_mut::<VoiceYard>().sash_open = true;
        world.run_system_once(update_voice_slab).unwrap();
        assert_eq!(vis(&mut world), Visibility::Visible);
        let open_line = cv1_yard(&world).voice.beacon_line();
        assert_eq!(text(&mut world), open_line);
        assert!(
            open_line.contains("seats"),
            "the open line is the seats line: {open_line}"
        );
        world.resource_mut::<VoiceYard>().voice.vote_local(true);
        world.run_system_once(update_voice_slab).unwrap();
        let carried = cv1_yard(&world).voice.beacon_line();
        assert!(carried.starts_with("Carried"), "{carried}");
        assert_eq!(
            text(&mut world),
            carried,
            "the slab follows the settled card"
        );
        *world.resource_mut::<HourSacred>() = cv1_hour(true, HexFlag::Peace);
        world.run_system_once(update_voice_slab).unwrap();
        assert_eq!(
            vis(&mut world),
            Visibility::Hidden,
            "Peace hides an open sash"
        );
        assert_eq!(text(&mut world), carried, "and leaves the last line");
    }

    #[test]
    fn cv1_the_slab_text_is_written_only_when_the_line_changes() {
        let mut world = cv1_world(cv1_live(), true, 0);
        world.run_system_once(spawn_voice_slab).unwrap();
        world.resource_mut::<VoiceYard>().voice.ensure_tutorial();
        world.insert_resource(Cv1Tape::default());
        let mut schedule = Schedule::default();
        schedule.add_systems((update_voice_slab, cv1_probe).chain());
        schedule.run(&mut world);
        schedule.run(&mut world);
        world.resource_mut::<VoiceYard>().voice.vote_local(true);
        schedule.run(&mut world);
        schedule.run(&mut world);
        assert_eq!(
            world.resource::<Cv1Tape>().0,
            vec![true, false, true, false],
            "written on the first show and on the settle, never on an unchanged line"
        );
    }

    #[test]
    fn cv1_the_plugin_registers_the_yard_the_slab_and_the_voice_systems() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(ButtonInput::<KeyCode>::default())
            .insert_resource(cv1_live())
            .insert_resource(ThrivingMoments::default())
            .insert_resource(FirstHarvestEpiphany::default())
            .add_plugins(CoopVoicePlugin);
        assert!(
            app.world().get_resource::<VoiceYard>().is_some(),
            "VoiceYard registered"
        );
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(soft_play_bindings::SASH);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release_all();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear();
        app.update();
        let slabs: Vec<_> = app
            .world_mut()
            .query_filtered::<(&HudSlab, &Visibility), With<VoiceSlabRoot>>()
            .iter(app.world())
            .map(|(slab, vis)| (slab.0, *vis))
            .collect();
        assert_eq!(
            slabs,
            vec![(ID_VOICE, Visibility::Visible)],
            "one Voice slab, shown after G"
        );
        assert!(cv1_yard(app.world()).sash_open, "handle_voice ran");
        assert!(
            app.world().resource::<FirstHarvestEpiphany>().beacon_voice,
            "mark_beacon_voice ran in PreUpdate"
        );
    }
}
