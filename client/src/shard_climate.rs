//! Phase Q + R+ — climate/standing feel (v23.2.38)
//!
//! Hold-E care tend. Fog / ambient / well pulse answer climate stress & harmony.
//! No second HUD. Does not rewrite harvest_feel.
//! H-2026-09-16-HOLD-E-TEND: climate hold-E waits until harvest tend has
//! spoken breathe/harmony (prompt still tap vs hold).
//! Contact: info@Rathor.ai

use bevy::pbr::DistanceFog;
use bevy::prelude::*;

use crate::climate_plane::{configure_fog_write_sets, FogWriteSet};
use crate::lived_hour_bind::LivedHourBind;
use crate::mercy_harvest_nodes::{MercyHarvestNode, NearbyMercyNode};
use crate::soft_play_bindings;

#[derive(Resource, Default)]
struct CareTendHold {
    seconds: f32,
    fired: bool,
}

#[derive(Resource, Default)]
struct ClimateFeelMemory {
    last_stress: f32,
    sting_cooldown: f32,
}

pub struct ShardClimatePlugin;

impl Plugin for ShardClimatePlugin {
    fn build(&self, app: &mut App) {
        // Same chain as ClimatePlanePlugin. Safe when that plugin is absent.
        configure_fog_write_sets(app);
        app.init_resource::<CareTendHold>()
            .init_resource::<ClimateFeelMemory>()
            .add_systems(
                Update,
                (
                    hold_e_care_tend.after(crate::input::InputMapSet).before(crate::feel_move::raise_buffered_use),
                    paint_climate_feel.in_set(FogWriteSet::ClimateFeel),
                    persist_climate_on_escape,
                ),
            )
            .add_systems(PostUpdate, lean_fog_toward_place);
    }
}

fn hold_e_care_tend(
    keyboard: Res<ButtonInput<KeyCode>>,
    input: Option<Res<crate::input::PlayerInput>>,
    nearby: Res<NearbyMercyNode>,
    epiphany: Option<Res<crate::first_harvest_epiphany::FirstHarvestEpiphany>>,
    mut bind: ResMut<LivedHourBind>,
    mut hold: ResMut<CareTendHold>,
    ctx: (Option<Res<crate::title_screen::LaunchDoor>>, Option<Res<crate::title_screen::HouseLabel>>, Option<Res<crate::licences_screen::LicencesScreen>>, Option<Res<crate::hex_travel::PlacesPlate>>),
    time: Res<Time>,
) {
    // At the Threshold pipe or Wards posts the Use belongs to session dress —
    // it must not reach the hex climate ledger or the week file.
    let session_dress_claims_use = epiphany
        .as_ref()
        .map(|e| e.harvest_use_is_claimed())
        .unwrap_or(false);
    let harvest_tends = epiphany
        .as_ref()
        .map(|e| e.tends_this_session)
        .unwrap_or(0);
    let pressing = keyboard.pressed(soft_play_bindings::INTERACT) || input.as_ref().is_some_and(|i| i.interact_held);
    let plate = crate::title_screen::keys_captured(ctx.0.as_deref(), ctx.1.as_deref(), ctx.2.as_deref(), ctx.3.as_deref());
    if session_dress_claims_use || !pressing || !nearby.in_range || plate {
        hold.seconds = 0.0;
        hold.fired = false;
        return;
    }
    if keyboard.just_pressed(soft_play_bindings::INTERACT) || input.as_ref().is_some_and(|i| i.interact) {
        hold.seconds = 0.0;
        hold.fired = false;
        return;
    }
    hold.seconds += time.delta_secs();
    // First-hour hold-E belongs to harvest tend breathe/harmony until that lands.
    if !climate_hold_e_care_waits_for_harvest_tend(harvest_tends) {
        return;
    }
    if hold.seconds >= 0.45 && !hold.fired {
        bind.care_tend();
        hold.fired = true;
    }
}

/// Climate hold-E care tend waits until harvest hold-E tend has landed.
pub fn climate_hold_e_care_waits_for_harvest_tend(tends_this_session: u32) -> bool {
    tends_this_session >= 1
}

/// Fog closes when the hex is tired; ambient opens when harmony holds.
/// Pulse sting on a stress spike — ecological, not HP.
fn paint_climate_feel(
    bind: Res<LivedHourBind>,
    time: Res<Time>,
    nearby: Res<NearbyMercyNode>,
    // 0.17→0.18: "AmbientLight split into a component and a resource".
    mut ambient: ResMut<GlobalAmbientLight>,
    mut fogs: Query<&mut DistanceFog>,
    mut nodes: Query<(Entity, &mut MercyHarvestNode)>,
    mut mem: ResMut<ClimateFeelMemory>,
) {
    let stress = bind.climate.stress;
    let harmony = bind.climate.harmony;
    let regen = bind.climate.regen;

    // Ambient rides harmony and stress as a factor on the day-clock base (no new UI).
    ambient.brightness *= 1.0 + 0.15 * harmony - 0.10 * stress;

    let fog_start = 6.0 + (1.0 - stress) * 10.0 + regen * 2.0;
    let fog_end = 28.0 + (1.0 - stress) * 24.0 + harmony * 8.0;
    for mut fog in &mut fogs {
        fog.falloff = bevy::pbr::FogFalloff::Linear {
            start: fog_start,
            end: fog_end.max(fog_start + 8.0),
        };
        // Tired hex cools the fog color slightly.
        let t = stress.clamp(0.0, 1.0);
        fog.color = Color::srgba(
            0.28 + (1.0 - t) * 0.12,
            0.48 - t * 0.18,
            0.42 - t * 0.10,
            1.0,
        );
    }

    mem.sting_cooldown = (mem.sting_cooldown - time.delta_secs()).max(0.0);
    let spike = stress - mem.last_stress;
    mem.last_stress = stress;
    if spike >= 0.08 && mem.sting_cooldown <= 0.0 {
        mem.sting_cooldown = 1.2;
        if let Some(e) = nearby.entity {
            if let Ok((_, mut node)) = nodes.get_mut(e) {
                node.pulse = (node.pulse + 0.45).min(1.0);
            }
        } else if let Some((_, mut node)) = nodes.iter_mut().next() {
            // CLIMATE-STING-FIRST-NODE-1. The first node, read directly instead of a loop that
            // always breaks.
            node.pulse = (node.pulse + 0.25).min(1.0);
        }
    }

    // Quiet thriving pulse when harmony high and stress low.
    if harmony >= 0.65 && stress <= 0.25 {
        let breath = (time.elapsed_secs() * 1.6).sin().abs() * 0.08;
        for (_, mut node) in &mut nodes {
            if node.pulse < 0.2 {
                node.pulse = breath;
            }
        }
    }
}

fn persist_climate_on_escape(keyboard: Res<ButtonInput<KeyCode>>, bind: Res<LivedHourBind>) {
    if keyboard.just_pressed(KeyCode::Escape) {
        bind.persist();
    }
}

/// Mirrors the ambient ease in paint_climate_feel.
const PLACE_FOG_EASE: f32 = 0.08;

/// Move each sRGBA channel from `current` toward `place` by [`PLACE_FOG_EASE`].
/// Nudge, never a replacement of the color the Update writers painted.
fn nudge_fog_toward(current: Color, place: Color) -> Color {
    let c = current.to_srgba();
    let p = place.to_srgba();
    Color::srgba(
        c.red + (p.red - c.red) * PLACE_FOG_EASE,
        c.green + (p.green - c.green) * PLACE_FOG_EASE,
        c.blue + (p.blue - c.blue) * PLACE_FOG_EASE,
        c.alpha + (p.alpha - c.alpha) * PLACE_FOG_EASE,
    )
}

/// Dressed Place fog from the existing weather bed. No new color constant.
fn place_fog_color(
    place: shared::hex_travel::PlaceId,
    fidelity: shared::local_settings::WeatherFidelity,
) -> Color {
    crate::climate_plane::weather_bed_for(
        crate::climate_plane::dress_realm_for_place(place),
        fidelity,
    )
    .fog
}

/// CARD FLESH-SHARD-CLIMATE — after Update fog writers, lean `FogSettings.color`
/// toward the current Place. Falloff, ambient, sky, lights, and nodes stay.
/// No `HexTravelState` → write nothing.
fn lean_fog_toward_place(
    travel: Option<Res<crate::hex_travel::HexTravelState>>,
    settings: Option<Res<crate::local_settings::LocalSettingsState>>,
    mut fogs: Query<&mut DistanceFog>,
) {
    let Some(travel) = travel else {
        return;
    };
    let fidelity = settings
        .as_ref()
        .map(|s| s.inner.weather_fidelity())
        .unwrap_or(shared::local_settings::WeatherFidelity::Medium);
    let place = place_fog_color(travel.current, fidelity);
    for mut fog in &mut fogs {
        fog.color = nudge_fog_toward(fog.color, place);
    }
}

#[cfg(test)]
mod tests {
    use shared::hour_two::HourTwoPack;
    use shared::shard_climate::ShardClimate;
    use shared::shard_standing::ShardStanding;

    #[test]
    fn book_climate_standing_paths_are_siblings() {
        assert_eq!(
            crate::lived_hour_bind::SHARD_CLIMATE_PATH,
            "data/powrush_shard_climate.json"
        );
        assert_eq!(
            crate::lived_hour_bind::SHARD_STANDING_PATH,
            "data/powrush_shard_standing.json"
        );
        assert_eq!(crate::hour_sacred::HOUR_TWO_PATH, "data/powrush_hour_two.json");
        let mut pack = HourTwoPack::default();
        pack.hour_three_complete = true;
        assert!(pack.hour_three_complete);
        let _ = ShardStanding::default();
        let mut c = ShardClimate::default();
        c.on_care_tend();
        let raw = c.to_json().unwrap();
        let loaded = ShardClimate::from_json(&raw).unwrap();
        assert!((loaded.stress - c.stress).abs() < 1e-6);
    }

    /// CARD VIS-LIGHT-2B — clock then feel: phase 0.18 gives light 1.0, so the
    /// base is 90 + 200 = 290, and harmony 1 / stress 0 gives 290 * 1.15 = 333.5.
    #[test]
    fn climate_feel_scales_the_day_clock_base() {
        use crate::climate_plane::{configure_fog_write_sets, FogWriteSet};
        use crate::living_day::LivingDayPlugin;
        use crate::living_practice_loop::SoftPlayerRealm;
        use bevy::prelude::*;
        use bevy::time::TimeUpdateStrategy;
        use std::time::Duration;

        let env = crate::test_env::lock();
        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
        configure_fog_write_sets(&mut app);
        app.init_resource::<SoftPlayerRealm>();
        app.init_resource::<GlobalAmbientLight>();
        app.init_resource::<super::ClimateFeelMemory>();
        app.init_resource::<crate::mercy_harvest_nodes::NearbyMercyNode>();
        let mut bind = crate::lived_hour_bind::LivedHourBind::default();
        bind.climate.harmony = 1.0;
        bind.climate.stress = 0.0;
        app.insert_resource(bind);
        app.add_plugins(LivingDayPlugin);
        app.add_systems(Update, super::paint_climate_feel.in_set(FogWriteSet::ClimateFeel));
        app.finish();
        app.cleanup();
        drop(env);
        app.update();
        let brightness = app.world().resource::<GlobalAmbientLight>().brightness;
        assert!((brightness - 333.5).abs() < 1e-3, "{brightness}");
    }

    /// CLIMATE-STING-FIRST-NODE-1. One `paint_climate_feel` frame with a stress spike of 0.5 and
    /// harmony 0 (no thriving breath). Returns each node's pulse in spawn order.
    fn csfn1_sting(nodes: usize, nearby: Option<usize>, frames: usize) -> Vec<f32> {
        use bevy::prelude::*;
        let env = crate::test_env::lock();
        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins);
        app.init_resource::<GlobalAmbientLight>();
        app.init_resource::<super::ClimateFeelMemory>();
        app.init_resource::<crate::mercy_harvest_nodes::NearbyMercyNode>();
        let mut bind = crate::lived_hour_bind::LivedHourBind::default();
        bind.climate.harmony = 0.0;
        bind.climate.stress = 0.5;
        app.insert_resource(bind);
        app.add_systems(Update, super::paint_climate_feel);
        let ids: Vec<Entity> = (0..nodes)
            .map(|i| {
                app.world_mut()
                    .spawn(crate::mercy_harvest_nodes::MercyHarvestNode {
                        name: "csfn1",
                        climate_id: i as u32,
                        vitality: 1.0,
                        harvests: 0,
                        pulse: 0.0,
                    })
                    .id()
            })
            .collect();
        app.world_mut().resource_mut::<crate::mercy_harvest_nodes::NearbyMercyNode>().entity = nearby.map(|i| ids[i]);
        drop(env);
        for _ in 0..frames {
            app.update();
        }
        ids.iter()
            .map(|e| app.world().get::<crate::mercy_harvest_nodes::MercyHarvestNode>(*e).unwrap().pulse)
            .collect()
    }

    #[test]
    fn csfn1_spike_with_no_nearby_node_pulses_only_the_first() {
        assert_eq!(csfn1_sting(3, None, 1), [0.25, 0.0, 0.0]);
        assert_eq!(csfn1_sting(3, None, 3), [0.25, 0.0, 0.0], "one spike, one sting: later frames see no new spike");
        assert_eq!(csfn1_sting(0, None, 1), Vec::<f32>::new());
    }

    #[test]
    fn csfn1_spike_near_a_node_pulses_that_node() {
        assert_eq!(csfn1_sting(3, Some(2), 1), [0.0, 0.0, 0.45]);
    }

    #[test]
    fn tired_hex_closes_fog_math() {
        // Document the feel curve used by paint_climate_feel.
        let stress = 0.8_f32;
        let harmony = 0.3_f32;
        let regen = 0.05_f32;
        let fog_start = 6.0 + (1.0 - stress) * 10.0 + regen * 2.0;
        let fog_end = 28.0 + (1.0 - stress) * 24.0 + harmony * 8.0;
        assert!(fog_start < 10.0);
        assert!(fog_end < 40.0);
        assert!(fog_end > fog_start);
    }

    /// CARD H-2026-09-16-HOLD-E-TEND: climate care does not steal hold-E
    /// before harvest tend speaks breathe/harmony (prompt still tap vs hold).
    #[test]
    fn climate_hold_e_waits_for_harvest_tend_breathe() {
        use crate::first_harvest_epiphany::{
            hold_e_tend_blocked, is_hold_e_tend, tap_vs_hold_prompt, tend_breathe_answer,
            tend_harmony_pulse_line, TEND_HOLD,
        };
        use crate::mercy_harvest_nodes::{care_cycle_card_line, care_cycle_may_raise};

        assert!(!super::climate_hold_e_care_waits_for_harvest_tend(0));
        assert!(super::climate_hold_e_care_waits_for_harvest_tend(1));

        assert!(!hold_e_tend_blocked(1, 0, 10.0, 10.0 + TEND_HOLD));
        assert!(is_hold_e_tend(TEND_HOLD));
        let pulse = tend_harmony_pulse_line("Verdant well", 0.4);
        assert!(pulse.contains("harmony"));
        assert!(tend_breathe_answer().contains("breathes"));
        assert_eq!(tap_vs_hold_prompt(), "tap E take  ·  hold E tend");
        assert!(!care_cycle_may_raise(1, 10.5, 14.2, &pulse, true));
        assert!(care_cycle_may_raise(1, 14.3, 14.2, &pulse, true));
        assert!(care_cycle_card_line(false).contains("Care cycle"));
        assert!(!pulse.contains("Temper"));
        assert!(!pulse.contains("Distill Ward"));
    }

    fn assert_srgba_near(got: bevy::prelude::Color, expect: bevy::prelude::Color, eps: f32) {
        let g = got.to_srgba();
        let e = expect.to_srgba();
        assert!((g.red - e.red).abs() < eps, "red {} vs {}", g.red, e.red);
        assert!(
            (g.green - e.green).abs() < eps,
            "green {} vs {}",
            g.green,
            e.green
        );
        assert!(
            (g.blue - e.blue).abs() < eps,
            "blue {} vs {}",
            g.blue,
            e.blue
        );
        assert!(
            (g.alpha - e.alpha).abs() < eps,
            "alpha {} vs {}",
            g.alpha,
            e.alpha
        );
    }

    /// Exact 0.08 channel ease: black toward srgba(1, 0.5, 0.25, 1).
    #[test]
    fn nudge_fog_toward_eases_each_channel_by_point_zero_eight() {
        let current = bevy::prelude::Color::srgba(0.0, 0.0, 0.0, 1.0);
        let place = bevy::prelude::Color::srgba(1.0, 0.5, 0.25, 1.0);
        let got = super::nudge_fog_toward(current, place);
        let expect = bevy::prelude::Color::srgba(0.08, 0.04, 0.02, 1.0);
        assert_srgba_near(got, expect, 1e-5);
    }

    /// Equal inputs stay put. Different inputs land on neither endpoint.
    #[test]
    fn nudge_fog_toward_keeps_equals_and_refuses_either_endpoint() {
        let same = bevy::prelude::Color::srgba(0.44, 0.42, 0.39, 1.0);
        assert_eq!(super::nudge_fog_toward(same, same), same);

        let current = bevy::prelude::Color::srgba(0.0, 0.0, 0.0, 1.0);
        let place = bevy::prelude::Color::srgba(1.0, 0.5, 0.25, 1.0);
        let got = super::nudge_fog_toward(current, place);
        assert_ne!(got, current);
        assert_ne!(got, place);
    }

    /// Place source is the dressed weather-bed fog for each disk PlaceId.
    #[test]
    fn place_fog_color_matches_weather_bed_for_disk_places() {
        use shared::hex_travel::PlaceId;
        use shared::local_settings::WeatherFidelity;

        for place in [PlaceId::Sanctuary, PlaceId::Heartwood, PlaceId::Depths] {
            for fidelity in WeatherFidelity::ALL {
                let got = super::place_fog_color(place, fidelity);
                let expect = crate::climate_plane::weather_bed_for(
                    crate::climate_plane::dress_realm_for_place(place),
                    fidelity,
                )
                .fog;
                assert_eq!(got, expect);
            }
        }
    }

    fn shard_app(inner: shared::local_settings::LocalSettings, epi: crate::first_harvest_epiphany::FirstHarvestEpiphany) -> bevy::prelude::App {
        use bevy::prelude::*;
        let mut app = crate::heartwood_plaque::kh_sync::app(inner);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(100))).insert_resource(super::NearbyMercyNode { in_range: true, ..Default::default() }).insert_resource(crate::lived_hour_bind::LivedHourBind { hour: shared::climate_node::LivedHour::new_demo(), climate: shared::shard_climate::ShardClimate::default(), standing: Default::default(), week: Default::default(), last_line: String::new(), guidance_hidden: false, focus_id: None, climate_slab: None }).insert_resource(epi).init_resource::<GlobalAmbientLight>().add_plugins(super::ShardClimatePlugin);
        crate::test_env::single_thread(&mut app);
        app
    }
    fn harmony(app: &bevy::prelude::App) -> f32 { app.world().resource::<crate::lived_hour_bind::LivedHourBind>().climate.harmony }
    fn held(app: &mut bevy::prelude::App, n: usize) { let e = crate::heartwood_plaque::kh_sync::south(app); app.update(); for _ in 1..n { app.world_mut().get_mut::<bevy::prelude::Gamepad>(e).unwrap().digital_mut().clear(); app.update(); } }
    /// KEY-HINTS-SYNC-1 KH-S. Pad held 0.5 s gives +0.06 harmony. Harvest-tend and remap are guards.
    #[test]
    fn kh_s_pad_held_gives_harmony() {
        use crate::first_harvest_epiphany::FirstHarvestEpiphany;
        use shared::local_settings::{LocalSettings, PeaceKey};
        crate::loot_drops::tests::in_user_dir("kh-s", |_| {
            let near = |h: f32, h0: f32| (h - h0).abs() < 1e-6;
            let mut quiet = shard_app(LocalSettings::peace_defaults(), FirstHarvestEpiphany::default()); quiet.update(); let h0 = harmony(&quiet); held(&mut quiet, 7); assert!(near(harmony(&quiet), h0), "S8 harvest-tend gate");
            let mut dress = shard_app(LocalSettings::peace_defaults(), FirstHarvestEpiphany { threshold_near: true, ..Default::default() }); dress.update(); let h0 = harmony(&dress); held(&mut dress, 7); assert!(near(harmony(&dress), h0), "S9 session dress");
            let mut rebound = LocalSettings::peace_defaults(); rebound.key_use = PeaceKey::F;
            let mut app = shard_app(rebound, FirstHarvestEpiphany { tends_this_session: 1, ..Default::default() }); app.update(); let h0 = harmony(&app); crate::heartwood_plaque::kh_sync::key_f(&mut app); app.update(); for _ in 0..6 { app.update(); } assert!(near(harmony(&app), h0 + 0.06), "S10 remap");
            let mut app = shard_app(LocalSettings::peace_defaults(), FirstHarvestEpiphany { tends_this_session: 1, ..Default::default() }); app.update(); let h0 = harmony(&app); let e = crate::heartwood_plaque::kh_sync::south(&mut app); app.update(); assert!(near(harmony(&app), h0), "S1");
            for _ in 0..4 { app.world_mut().get_mut::<bevy::prelude::Gamepad>(e).unwrap().digital_mut().clear(); app.update(); assert!(near(harmony(&app), h0), "S2-S5"); }
            app.world_mut().get_mut::<bevy::prelude::Gamepad>(e).unwrap().digital_mut().clear(); app.update(); let h = harmony(&app); assert!((h - (h0 + 0.06)).abs() < 1e-6, "KH-S {h} {h0}");
            app.world_mut().get_mut::<bevy::prelude::Gamepad>(e).unwrap().digital_mut().clear(); app.update(); assert!(near(harmony(&app), h0 + 0.06), "S7 latched");
        });
    }
    /// KEY-HINTS-SYNC-1 KH-O. A buffered Use with no new press does not reset the shard hold timer.
    #[test]
    fn kh_o_buffered_use_does_not_reset_shard_hold() {
        use crate::first_harvest_epiphany::FirstHarvestEpiphany;
        use bevy::prelude::*;
        crate::loot_drops::tests::in_user_dir("kh-o", |_| {
            let mut app = shard_app(shared::local_settings::LocalSettings::peace_defaults(), FirstHarvestEpiphany { tends_this_session: 1, ..Default::default() });
            app.update(); app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(crate::soft_play_bindings::INTERACT); app.update(); app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear(); app.update();
            let before = app.world().resource::<super::CareTendHold>().seconds; assert!(before > 0.0, "KH-O primed {before}");
            app.world_mut().resource_mut::<crate::feel_move::SimUsePulse>().fire = true; app.update();
            let after = app.world().resource::<super::CareTendHold>().seconds; assert!(after > before, "KH-O buffered Use reset the shard hold {before} -> {after}");
            use bevy::ecs::system::IntoSystem as Sys;
            let (i, r, b) = (crate::heartwood_plaque::kh_sync::ord(&mut app, Sys::system_type_id(&crate::input::handle_player_input)), crate::heartwood_plaque::kh_sync::ord(&mut app, Sys::system_type_id(&super::hold_e_care_tend)), crate::heartwood_plaque::kh_sync::ord(&mut app, Sys::system_type_id(&crate::feel_move::raise_buffered_use)));
            assert!(i < r && r < b, "KH-O order {i} {r} {b}");
        });
    }
}
