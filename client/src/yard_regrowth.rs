//! CARD YARD-REGROWTH-1 — the yard tree grows back, sooner when it is tended than when it is
//! only taken from. A take leaves a sapling that grows on its own; a tend (E beside it) moves
//! it along. One tree, one unit per take: nothing here pays more, so there is nothing to farm.
//! No server clock, no streaks, no come-back timers: the growth is a session-local fraction.
//! The saved doc only learns "Standing again" (the existing wood pack); old saves load unchanged.

use bevy::prelude::*;

use crate::wood_expedition::{first_passing_site, yard_open, OwnedSpruceAssets, SpruceCache, WoodFacts, WoodHub};

/// Seconds a take leaves the tree gone when nobody tends it.
pub const REGROW_SECS: f32 = 240.0;
/// Each tend moves the sapling along by this fraction of the whole way.
pub const TEND_STEP: f32 = 0.2;
/// Tends that count per regrowth. More presses change nothing: tending cannot be spammed.
pub const TENDS_MAX: u8 = 3;
/// Seconds between two tends that count.
pub const TEND_GAP_SECS: f32 = 3.0;
/// Flat reach to the sapling, in metres.
pub const TEND_REACH: f32 = 2.4;
/// A new sapling shows at this fraction of the full tree.
pub const SAPLING_MIN: f32 = 0.18;

pub const HINT_LINE: &str = "E tend the sapling · it grows back sooner";
pub const TENDED_LINE: &str = "Tended the sapling · it grows faster";
pub const GROWN_LINE: &str = "Your tree has grown back";

/// CARD YARD-REGROWTH-1 AMEND 2: true for exactly the three sapling lines, word for word.
/// The clean-yard hide lets these through (as TAKE-TEND-VISIBLE-1 did for take and tend lines). No prefix, no pattern.
pub fn pulse_line_is_sapling(line: &str) -> bool {
    line == HINT_LINE || line == TENDED_LINE || line == GROWN_LINE
}

#[derive(Resource, Default, Debug, Clone, PartialEq)]
pub struct YardRegrowth {
    pub active: bool,
    pub secs: f32,
    pub tends: u8,
    pub gap: f32,
    pub hinted: bool,
}

/// How far along the sapling is, 0..=1. A tend counts as a step of the whole way.
pub fn progress(secs: f32, tends: u8) -> f32 {
    let tends = tends.min(TENDS_MAX) as f32;
    ((secs.max(0.0) / REGROW_SECS) + tends * TEND_STEP).clamp(0.0, 1.0)
}
pub fn grown(secs: f32, tends: u8) -> bool {
    progress(secs, tends) >= 1.0
}
/// Whole seconds left at this progress when nothing more is tended.
pub fn secs_left(secs: f32, tends: u8) -> f32 {
    ((1.0 - progress(secs, tends)) * REGROW_SECS).max(0.0)
}
/// Scale of the sapling, from a small shoot to the full tree.
pub fn sapling_scale(progress: f32) -> f32 {
    SAPLING_MIN + (1.0 - SAPLING_MIN) * progress.clamp(0.0, 1.0)
}
pub fn can_tend(state: &YardRegrowth) -> bool {
    state.active && state.tends < TENDS_MAX && state.gap <= 0.0
}
/// Apply one tend. Returns true when it counted.
pub fn apply_tend(state: &mut YardRegrowth) -> bool {
    if !can_tend(state) {
        return false;
    }
    state.tends += 1;
    state.gap = TEND_GAP_SECS;
    true
}

#[derive(Component)]
pub(crate) struct Sapling;

/// What the press and the player's place are read from.
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct Around<'w> {
    facts: Option<Res<'w, WoodFacts>>,
    input: Option<Res<'w, crate::input::PlayerInput>>,
    presence: Option<Res<'w, crate::human_presence::SoftPresence>>,
    door: Option<Res<'w, crate::title_screen::LaunchDoor>>,
    house: Option<Res<'w, crate::title_screen::HouseLabel>>,
}

pub(crate) fn step_regrowth(
    time: Res<Time>,
    mut state: ResMut<YardRegrowth>,
    hub: Option<ResMut<WoodHub>>,
    around: Around,
    epiphany: Option<ResMut<crate::first_harvest_epiphany::FirstHarvestEpiphany>>,
) {
    let Some(mut hub) = hub else { return };
    if !hub.is_depleted() {
        if state.active {
            *state = YardRegrowth::default();
        }
        return;
    }
    let dt = time.delta_secs();
    let now = time.elapsed_secs_f64();
    if !state.active {
        *state = YardRegrowth { active: true, ..default() };
    }
    state.secs += dt;
    state.gap = (state.gap - dt).max(0.0);
    let mut line: Option<&str> = None;
    let near = match (
        first_passing_site(),
        around.presence.as_deref(),
        around.facts.as_deref(),
    ) {
        (Some(site), Some(body), Some(facts)) => {
            facts.tend_ok()
                && yard_open(around.door.as_deref(), around.house.as_deref())
                && Vec2::new(body.position.x, body.position.z).distance(site) <= TEND_REACH
        }
        _ => false,
    };
    if near {
        if around.input.as_deref().is_some_and(|i| i.interact) && apply_tend(&mut state) {
            line = Some(TENDED_LINE);
        } else if !state.hinted && state.tends < TENDS_MAX {
            state.hinted = true;
            line = Some(HINT_LINE);
        }
    }
    if grown(state.secs, state.tends) && hub.regrow_tree() {
        *state = YardRegrowth::default();
        line = Some(GROWN_LINE);
    }
    if let (Some(line), Some(mut epiphany)) = (line, epiphany) {
        epiphany.pulse_until = now + 2.4;
        epiphany.pulse_line = line.into();
    }
}

/// The sapling stands where the tree stood and grows with the fraction.
pub(crate) fn draw_sapling(
    mut commands: Commands,
    state: Res<YardRegrowth>,
    facts: Option<Res<WoodFacts>>,
    mut spruce: OwnedSpruceAssets,
    mut cache: Local<SpruceCache>,
    mut saplings: Query<(Entity, &mut Transform), With<Sapling>>,
) {
    // The sapling stands only where the tree stood: the Sanctuary yard.
    if !state.active || !facts.as_deref().is_some_and(WoodFacts::is_live) {
        for (entity, _) in &saplings {
            commands.entity(entity).despawn();
        }
        return;
    }
    let scale = Vec3::splat(sapling_scale(progress(state.secs, state.tends)));
    if let Some((_, mut tf)) = saplings.iter_mut().next() {
        tf.scale = scale;
        return;
    }
    let Some(site) = first_passing_site() else {
        return;
    };
    // CARD YARD-TREES-2 — the sapling is the owned tree's spruce (same meshes, wine wood and foliage) at the growth fraction: a young tree of the same species.
    // NITS-1: the handles live in this system's cache, so a sapling that comes and goes adds no assets.
    spruce.spawn(&mut commands, &mut cache, site, scale.x, Sapling);
}

pub(crate) fn add_regrowth_state(app: &mut App) {
    app.init_resource::<YardRegrowth>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::first_harvest_epiphany::FirstHarvestEpiphany;
    use crate::wood_expedition::tests::{open_hub, tune_hub};
    use std::time::Duration;

    #[test]
    fn yr1_a_take_leaves_the_tree_gone_a_tend_brings_it_back_sooner() {
        let mut tended = YardRegrowth { active: true, ..default() };
        for _ in 0..TENDS_MAX {
            tended.gap = 0.0;
            assert!(apply_tend(&mut tended));
        }
        assert!(secs_left(0.0, TENDS_MAX) < secs_left(0.0, 0));
        assert!((secs_left(0.0, 0) - REGROW_SECS).abs() < 1e-3);
        assert!((secs_left(0.0, TENDS_MAX) - REGROW_SECS * (1.0 - TEND_STEP * 3.0)).abs() < 1e-3);
        assert!(!grown(REGROW_SECS - 1.0, 0) && grown(REGROW_SECS, 0));
        assert!(grown(secs_left(0.0, 0) * 0.4, TENDS_MAX), "three tends: 60% of the way at once");
    }

    #[test]
    fn yr1_tending_cannot_be_spammed_or_farmed() {
        let mut s = YardRegrowth { active: true, ..default() };
        assert!(apply_tend(&mut s));
        assert!(!apply_tend(&mut s), "inside the gap a press does nothing");
        for _ in 0..50 {
            s.gap = 0.0;
            apply_tend(&mut s);
        }
        assert_eq!(s.tends, TENDS_MAX, "more presses change nothing");
        assert!((progress(0.0, 200) - progress(0.0, TENDS_MAX)).abs() < 1e-6);
        assert!(progress(0.0, TENDS_MAX) < 1.0, "tending alone never finishes the growth");
        assert!(!apply_tend(&mut YardRegrowth::default()), "nothing to tend when no sapling stands");
    }

    #[test]
    fn yr1_sapling_grows_from_a_shoot_to_the_full_tree() {
        assert!((sapling_scale(0.0) - SAPLING_MIN).abs() < 1e-6 && (sapling_scale(1.0) - 1.0).abs() < 1e-6);
        let mut last = 0.0;
        for i in 0..=20 {
            let v = sapling_scale(i as f32 / 20.0);
            assert!(v >= last);
            last = v;
        }
        assert!((sapling_scale(7.0) - 1.0).abs() < 1e-6 && (sapling_scale(-3.0) - SAPLING_MIN).abs() < 1e-6);
    }

    fn app_with(depleted: bool, carried: bool, near: bool) -> App {
        let mut app = App::new();
        let mut hub = open_hub();
        tune_hub(&mut hub, true, false, false, depleted);
        if depleted && !carried {
            assert_eq!(hub.take_unit(), 1);
        }
        let site = first_passing_site().expect("a yard site");
        let spot = if near { Vec3::new(site.x, 0.0, site.y) } else { Vec3::new(site.x + 20.0, 0.0, site.y) };
        let body = crate::human_presence::SoftPresence { position: spot, ..default() };
        app.insert_resource(Time::<()>::default())
            .insert_resource(hub)
            .insert_resource(body)
            .insert_resource(WoodFacts::live_for_test())
            .init_resource::<crate::input::PlayerInput>()
            .init_resource::<FirstHarvestEpiphany>();
        app.init_resource::<YardRegrowth>().add_systems(Update, step_regrowth);
        app
    }
    fn tick(app: &mut App, secs: f32, press: bool) {
        app.world_mut().resource_mut::<Time>().advance_by(Duration::from_secs_f32(secs));
        app.world_mut().resource_mut::<crate::input::PlayerInput>().interact = press;
        app.update();
    }
    fn line(app: &App) -> String {
        app.world().resource::<FirstHarvestEpiphany>().pulse_line.clone()
    }

    #[test]
    fn yr1_step_hints_tends_and_regrows_the_saved_tree() {
        let mut app = app_with(true, false, true);
        tick(&mut app, 1.0, false);
        assert_eq!(line(&app), HINT_LINE);
        assert!(crate::hud_presets::pulse_passes_clean_hide(&line(&app)), "the hint the system wrote shows in the clean yard");
        assert!(app.world().resource::<YardRegrowth>().active);
        tick(&mut app, 0.1, true);
        assert_eq!((app.world().resource::<YardRegrowth>().tends, line(&app)), (1, TENDED_LINE.to_string()));
        assert!(crate::hud_presets::pulse_passes_clean_hide(&line(&app)), "the tended line the system wrote shows in the clean yard");
        tick(&mut app, 0.1, true);
        assert_eq!(app.world().resource::<YardRegrowth>().tends, 1, "inside the gap");
        tick(&mut app, 100.0, false);
        assert!(app.world().resource::<WoodHub>().is_depleted(), "not grown yet");
        tick(&mut app, 100.0, false);
        assert!(!app.world().resource::<WoodHub>().is_depleted(), "grown back");
        assert_eq!(line(&app), GROWN_LINE);
        assert!(crate::hud_presets::pulse_passes_clean_hide(&line(&app)), "the grown line the system wrote shows in the clean yard");
        assert_eq!(*app.world().resource::<YardRegrowth>(), YardRegrowth::default());
        app.world_mut().resource_mut::<WoodHub>().shutdown();
    }

    #[test]
    fn yr1_far_from_the_sapling_nothing_is_tended_but_it_still_grows() {
        let mut app = app_with(true, false, false);
        tick(&mut app, 1.0, true);
        assert_eq!((app.world().resource::<YardRegrowth>().tends, line(&app)), (0, String::new()));
        tick(&mut app, REGROW_SECS, false);
        assert!(!app.world().resource::<WoodHub>().is_depleted());
        app.world_mut().resource_mut::<WoodHub>().shutdown();
    }

    #[test]
    fn yr1_a_carried_unit_holds_the_tree_down_until_it_is_taken() {
        let mut app = app_with(true, true, true);
        tick(&mut app, REGROW_SECS * 2.0, false);
        assert!(app.world().resource::<WoodHub>().is_depleted(), "still carried");
        assert_eq!(app.world_mut().resource_mut::<WoodHub>().take_unit(), 1);
        tick(&mut app, 0.1, false);
        assert!(!app.world().resource::<WoodHub>().is_depleted());
        app.world_mut().resource_mut::<WoodHub>().shutdown();
    }

    #[test]
    fn yr1_a_standing_tree_has_no_sapling_state() {
        let mut app = app_with(false, false, true);
        *app.world_mut().resource_mut::<YardRegrowth>() = YardRegrowth { active: true, secs: 99.0, tends: 2, gap: 1.0, hinted: true };
        tick(&mut app, 50.0, true);
        assert_eq!(*app.world().resource::<YardRegrowth>(), YardRegrowth::default());
        assert_eq!(line(&app), "");
        app.world_mut().resource_mut::<WoodHub>().shutdown();
    }

    #[test]
    fn yr1_outside_the_yard_nothing_is_tended_and_no_hint_shows() {
        let mut app = app_with(true, false, true);
        app.insert_resource(WoodFacts::default());
        tick(&mut app, 1.0, true);
        assert_eq!((app.world().resource::<YardRegrowth>().tends, line(&app)), (0, String::new()));
        app.world_mut().resource_mut::<WoodHub>().shutdown();
    }

    #[test]
    fn yr2_only_the_three_sapling_lines_pass_the_clean_yard_hide() {
        for l in [HINT_LINE, TENDED_LINE, GROWN_LINE] {
            assert!(pulse_line_is_sapling(l) && crate::hud_presets::pulse_passes_clean_hide(l), "{l}");
        }
        for l in [
            "", "E tend the sapling", "E tend the sapling · it grows back sooner ", " E tend the sapling · it grows back sooner",
            "e tend the sapling · it grows back sooner", "A tend the sapling · it grows back sooner", "Tended the sapling", "Tended the sapling · it grows faster!",
            "Tended the sapling · it grows faster · Tended North Well", "Your tree has grown back.", "Your tree has grown", "your tree has grown back",
            "Your tree is a sapling", "E tend the sapling · it grows back sooner · Your tree has grown back",
        ] {
            assert!(!pulse_line_is_sapling(l) && !crate::hud_presets::pulse_passes_clean_hide(l), "{l:?}");
        }
        let hud = include_str!("hud_presets.rs");
        let prod = &hud[..hud.find("#[cfg(test)]").expect("test mod")];
        assert_eq!(prod.matches("crate::yard_regrowth::pulse_line_is_sapling(pulse_line)").count(), 1, "one call, in the clean-hide list");
        let me = include_str!("yard_regrowth.rs");
        let me_prod = &me[..me.find("#[cfg(test)]").expect("test mod")];
        assert_eq!(me_prod.matches("line == ").count(), 3, "three exact comparisons, no pattern");
    }

    fn draw_app(active: bool, live: bool) -> App {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<crate::painterly_shader::PainterlyMaterial>>()
            .insert_resource(YardRegrowth { active, ..default() })
            .insert_resource(if live { WoodFacts::live_for_test() } else { WoodFacts::default() })
            .add_systems(Update, draw_sapling);
        app
    }
    fn saplings(app: &mut App) -> Vec<f32> {
        app.world_mut().query_filtered::<&Transform, With<Sapling>>().iter(app.world()).map(|t| t.scale.x).collect()
    }

    #[test]
    fn yr1_the_sapling_is_drawn_only_while_growing_in_the_yard_and_grows_on_screen() {
        let mut app = draw_app(true, true);
        app.update();
        let start = saplings(&mut app);
        assert_eq!(start.len(), 1);
        assert!((start[0] - SAPLING_MIN).abs() < 1e-6);
        app.update();
        assert_eq!(saplings(&mut app).len(), 1, "one sapling, not one per frame");
        app.world_mut().resource_mut::<YardRegrowth>().secs = REGROW_SECS * 0.5;
        app.update();
        let half = saplings(&mut app)[0];
        assert!(half > start[0] + 0.3 && half < 1.0, "half-grown on screen: {half}");
        app.world_mut().resource_mut::<YardRegrowth>().tends = TENDS_MAX;
        app.update();
        assert!(saplings(&mut app)[0] > half, "a tend shows at once");
        *app.world_mut().resource_mut::<YardRegrowth>() = YardRegrowth::default();
        app.update();
        assert!(saplings(&mut app).is_empty(), "the tree is back: the sapling goes");
        let mut off = draw_app(true, false);
        off.update();
        assert!(saplings(&mut off).is_empty(), "no sapling outside the yard");
    }

    /// NITS-1 — a sapling that goes and comes back five times reuses the meshes and materials of the first one: the asset counts stay flat
    /// (2 meshes, the trunk and the crown; 1 wine-wood material; 1 painterly foliage material) and every respawn wears the same handles.
    #[test]
    fn nits_1_sapling_respawns_add_no_assets() {
        let mut app = draw_app(true, true);
        app.update();
        let count = |app: &App| {
            let w = app.world();
            (w.resource::<Assets<Mesh>>().len(), w.resource::<Assets<StandardMaterial>>().len(), w.resource::<Assets<crate::painterly_shader::PainterlyMaterial>>().len())
        };
        let trunk = |app: &mut App| app.world_mut().query_filtered::<&Mesh3d, With<Sapling>>().single(app.world()).unwrap().0.clone();
        let first = count(&app);
        assert_eq!(first, (2, 1, 1), "trunk and crown meshes, the wine wood, the foliage");
        let first_trunk = trunk(&mut app);
        for round in 0..5 {
            app.world_mut().resource_mut::<YardRegrowth>().active = false;
            app.update();
            assert!(saplings(&mut app).is_empty(), "round {round}: the sapling goes");
            app.world_mut().resource_mut::<YardRegrowth>().active = true;
            app.update();
            assert_eq!(saplings(&mut app).len(), 1, "round {round}: the sapling is back");
            assert_eq!(count(&app), first, "round {round}: no new assets");
            assert_eq!(trunk(&mut app), first_trunk, "round {round}: the same trunk mesh");
        }
    }
}
