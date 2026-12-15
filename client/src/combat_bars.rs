//! COMBAT-BARS-1 — the player's own health bar. COMBAT_AND_PVP.md gives the player 200 health; until now the only readout was the
//! "You 185 / 200" pulse line after a hit. This is a small screen bar, bottom left, that shows while a foe is in range and for a few
//! seconds after you were hurt. The quick H toggle never hides it: health stays readable while "Took 15" lands (Sherif, t3111u: hiding
//! belongs deeper in settings). It is not a HUD card (UI-DOCTRINE-1 keeps its ≤3 card budget): one label and one bar, drawn on the lived
//! UI camera. CAMERA-CO-1: with the touch sticks up the bar sits above the stick zone, and a defeat keeps the refilled bar up for the
//! hold beside the wake line, so the refill is seen.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::ui::UiTargetCamera;

use crate::combat_core::{fight_present, hurt_line, CombatState, Predator, HEALTH};
use crate::difficulty::{hides_cues, AreaDifficulty, DifficultyTier};
use crate::foe_plate::NAME_RANGE;
use crate::hex_travel::HexTravelState;
use crate::touch_controls::{TouchOverlayRoot, STICK_ZONE_BOTTOM_PX, STICK_ZONE_PX};
use crate::human_presence::SoftPresence;
use crate::ui_above_world::LivedUiCamera;

/// After the last hurt the bar stays up this long, even with the foe out of range.
pub const HOLD_SECS: f64 = 6.0;
pub const YOU_W_PX: f32 = 220.0;
pub const YOU_H_PX: f32 = 14.0;
/// The bar's gap from the screen's bottom edge, logical px.
pub const YOU_BOTTOM_PX: f32 = 24.0;
/// CAMERA-CO-1 — the gap kept above the touch stick zone when the sticks are up.
pub const ABOVE_STICKS_PX: f32 = 12.0;
const LABEL_PX: f32 = 15.0;
/// Ruby fill, gold frame, deep royal-purple back (the regal set; ruby only as this small accent).
pub const YOU_FILL: Color = Color::srgb(0.80, 0.12, 0.16);
pub const YOU_FRAME: Color = Color::srgb(1.0, 0.78, 0.16);
pub const YOU_BACK: Color = Color::srgba(0.05, 0.03, 0.08, 0.88);
pub const YOU_LABEL: Color = Color::srgb(1.0, 0.92, 0.70);

/// Whether the bar is up: a foe in range or a recent hurt, never on the tiers that hide cues. H plays no part.
pub fn you_show(engaged: bool, since_hurt: Option<f64>, tier: DifficultyTier) -> bool {
    !hides_cues(tier) && (engaged || since_hurt.is_some_and(|s| s < HOLD_SECS))
}

/// The bar's fill share, 0..=1, from the damage taken out of the 200.
pub fn you_fill(taken: u32) -> f32 {
    HEALTH.saturating_sub(taken) as f32 / HEALTH as f32
}

/// CAMERA-CO-1 — the bar's bottom gap: above the touch stick zone while the sticks are up, so the label never sits under them.
pub fn you_bottom_px(sticks_up: bool) -> f32 {
    if sticks_up { STICK_ZONE_BOTTOM_PX + STICK_ZONE_PX + ABOVE_STICKS_PX } else { YOU_BOTTOM_PX }
}

/// The label: the same words as the hurt pulse, "You 185 / 200".
pub fn you_label(taken: u32) -> String {
    hurt_line(taken)
}

#[derive(Component)]
struct YouBar;
#[derive(Component)]
struct YouBarLabel;
#[derive(Component)]
struct YouBarFill;

/// The last damage seen and when it rose, or when a defeat reseat refilled it.
#[derive(Default)]
struct YouMemory {
    taken: u32,
    hurt_at: Option<f64>,
}

type YouFill<'w, 's> = Query<'w, 's, &'static mut Node, (With<YouBarFill>, Without<YouBar>)>;
type YouLabel<'w, 's> = Query<'w, 's, &'static mut Text, With<YouBarLabel>>;
type YouRoot<'w, 's> = Query<'w, 's, (&'static mut Visibility, &'static mut Node), With<YouBar>>;
type Sticks<'w, 's> = Query<'w, 's, &'static Visibility, (With<TouchOverlayRoot>, Without<YouBar>)>;

/// The bar's own entities, the camera it is spawned for, and the touch overlay it keeps clear of.
#[derive(SystemParam)]
struct YouUi<'w, 's> {
    root: YouRoot<'w, 's>,
    fill: YouFill<'w, 's>,
    label: YouLabel<'w, 's>,
    cam: Query<'w, 's, Entity, With<LivedUiCamera>>,
    sticks: Sticks<'w, 's>,
}

/// The fight the bar reads: the damage, the place, the body, the foe and the tier.
#[derive(SystemParam)]
struct YouFight<'w, 's> {
    combat: Option<Res<'w, CombatState>>,
    travel: Option<Res<'w, HexTravelState>>,
    presence: Option<Res<'w, SoftPresence>>,
    foe: Query<'w, 's, &'static GlobalTransform, With<Predator>>,
    diff: Option<Res<'w, AreaDifficulty>>,
}

fn you_bar(mut cmd: Commands, time: Res<Time>, mut mem: Local<YouMemory>, fight: YouFight, mut ui: YouUi) {
    let (Some(combat), Some(travel), Some(presence)) = (fight.combat.as_deref(), fight.travel.as_deref(), fight.presence.as_deref()) else { return };
    let now = time.elapsed_secs_f64();
    if combat.player_taken > mem.taken { mem.hurt_at = Some(now); }
    if combat.player_taken == 0 && mem.taken > 0 { mem.hurt_at = Some(now); } // a defeat reseat: the refilled bar stays up for the hold
    mem.taken = combat.player_taken;
    let sticks_up = ui.sticks.iter().any(|v| *v == Visibility::Visible);
    let Ok((mut vis, mut node)) = ui.root.single_mut() else {
        if let Ok(cam) = ui.cam.single() { spawn_bar(&mut cmd, cam); }
        return;
    };
    let place = travel.current;
    let p = presence.position;
    let dist = fight.foe.iter().next().map_or(f32::MAX, |f| Vec2::new(f.translation().x - p.x, f.translation().z - p.z).length());
    let engaged = fight_present(place) && combat.predator_taken < HEALTH && dist <= NAME_RANGE;
    let tier = fight.diff.as_deref().map_or(DifficultyTier::Sheltered, |d| d.tier(place));
    let want = if you_show(engaged, mem.hurt_at.map(|t| now - t), tier) { Visibility::Visible } else { Visibility::Hidden };
    vis.set_if_neq(want);
    let bottom = Val::Px(you_bottom_px(sticks_up));
    if node.bottom != bottom { node.bottom = bottom; }
    if want == Visibility::Hidden { return; }
    if let Ok(mut n) = ui.fill.single_mut() { let w = Val::Percent(you_fill(combat.player_taken) * 100.0); if n.width != w { n.width = w; } }
    if let Ok(mut t) = ui.label.single_mut() { let line = you_label(combat.player_taken); if t.0 != line { t.0 = line; } }
}

fn spawn_bar(cmd: &mut Commands, cam: Entity) {
    cmd.spawn((
        YouBar,
        Node { position_type: PositionType::Absolute, left: Val::Px(20.0), bottom: Val::Px(YOU_BOTTOM_PX), width: Val::Px(YOU_W_PX), flex_direction: FlexDirection::Column, row_gap: Val::Px(3.0), ..default() },
        UiTargetCamera(cam),
        Visibility::Hidden,
    ))
    .with_children(|c| {
        c.spawn((YouBarLabel, Node { align_self: AlignSelf::FlexStart, padding: UiRect::axes(Val::Px(6.0), Val::Px(1.0)), ..default() }, BackgroundColor(YOU_BACK), Text::new(you_label(0)), TextFont { font_size: FontSize::Px(LABEL_PX), ..default() }, TextColor(YOU_LABEL)));
        c.spawn((Node { width: Val::Px(YOU_W_PX), height: Val::Px(YOU_H_PX), border: UiRect::all(Val::Px(2.0)), ..default() }, BackgroundColor(YOU_BACK), BorderColor::all(YOU_FRAME)))
            .with_child((YouBarFill, Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(YOU_FILL)));
    });
}

pub struct CombatBarsPlugin;
impl Plugin for CombatBarsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, you_bar);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat_core::{Predator, REACH};
    use crate::lived_hour_bind::LivedHourBind;
    use shared::hex_travel::PlaceId;

    /// CB1-B1 — the bar shows while engaged or just after a hurt, never on a tier that hides cues.
    #[test]
    fn cb1_b1_show_table() {
        use DifficultyTier::*;
        assert!(you_show(true, None, Sheltered), "foe in range");
        assert!(you_show(false, Some(HOLD_SECS - 0.01), Sheltered), "just hurt");
        assert!(!you_show(false, Some(HOLD_SECS), Sheltered), "the hold ran out");
        assert!(!you_show(false, None, Sheltered), "no foe, no hurt");
        assert!(!you_show(true, Some(0.0), Sworn) && !you_show(true, Some(0.0), Unbroken), "cue-hiding tiers stay quiet");
        assert!(you_show(true, None, Steady));
    }

    /// CB1-B2 — the fill and the label follow the damage out of 200 and stay inside the bar.
    #[test]
    fn cb1_b2_fill_and_label() {
        assert_eq!(you_fill(0), 1.0);
        assert_eq!(you_fill(100), 0.5);
        assert_eq!(you_fill(HEALTH), 0.0);
        assert_eq!(you_fill(HEALTH + 50), 0.0);
        assert_eq!(you_label(0), "You 200 / 200");
        assert_eq!(you_label(15), "You 185 / 200");
        assert_eq!(you_label(HEALTH + 5), "You 0 / 200");
        assert!(you_label(15).chars().count() <= 44 && crate::player_words::is_player_text(&you_label(15)));
    }

    /// CB1-B3 — the colours are the regal set: a vivid ruby fill, the logo gold frame, a deep purple-black back, a warm cream label,
    /// and none of them in the banned brown or beige family.
    #[test]
    fn cb1_b3_colours_are_vivid_regal_never_brown_or_beige() {
        use crate::climate_plane::is_brown_beige_family;
        for c in [YOU_FILL, YOU_FRAME, YOU_BACK, YOU_LABEL] {
            assert!(!is_brown_beige_family(c), "{c:?} sits in the brown or beige family");
        }
        let Srgba { red, green, blue, .. } = YOU_FILL.to_srgba();
        assert!(red >= 0.7 && green <= 0.2 && blue <= 0.25, "ruby: red leads and green and blue stay low: {red} {green} {blue}");
        let g = YOU_FRAME.to_srgba();
        assert_eq!([g.red, g.green, g.blue], crate::level_up::GOLD, "the frame is the one logo gold");
        let b = YOU_BACK.to_srgba();
        assert!(b.red < 0.1 && b.green < 0.1 && b.blue >= b.green, "deep purple-black back: {b:?}");
    }

    fn bar_app(place: PlaceId, foe_at: Option<Vec3>) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_plugins(CombatBarsPlugin);
        app.insert_resource(CombatState::default());
        app.insert_resource(HexTravelState { current: place });
        app.insert_resource(SoftPresence { position: Vec3::ZERO, velocity: Vec3::ZERO, grounded: true, prev_tick: None, curr_tick: None });
        app.insert_resource(LivedHourBind::default());
        app.world_mut().spawn(LivedUiCamera);
        if let Some(at) = foe_at { app.world_mut().spawn((Predator, GlobalTransform::from_translation(at))); }
        app.update();
        app
    }
    fn bar_vis(app: &mut App) -> Visibility { *app.world_mut().query_filtered::<&Visibility, With<YouBar>>().single(app.world()).unwrap() }
    fn bar_label(app: &mut App) -> String { app.world_mut().query_filtered::<&Text, With<YouBarLabel>>().single(app.world()).unwrap().0.clone() }
    fn bar_fill(app: &mut App) -> Val { app.world_mut().query_filtered::<&Node, With<YouBarFill>>().single(app.world()).unwrap().width }

    /// CB1-B4 — the bar spawns once for the UI camera, hidden; a foe in range shows it with the true label; a hurt moves the fill and
    /// the label; the quick H state (guidance_hidden) never hides it; far from the foe and unhurt it is hidden.
    #[test]
    fn cb1_b4_bar_spawns_shows_follows_damage_and_ignores_h() {
        let mut app = bar_app(PlaceId::Sanctuary, Some(Vec3::new(0.0, 0.0, REACH)));
        assert_eq!(app.world_mut().query_filtered::<(), With<YouBar>>().iter(app.world()).count(), 1, "one bar");
        app.update();
        assert_eq!(bar_vis(&mut app), Visibility::Visible, "foe in range");
        assert_eq!((bar_label(&mut app), bar_fill(&mut app)), ("You 200 / 200".to_string(), Val::Percent(100.0)));
        app.world_mut().resource_mut::<CombatState>().player_taken = 50;
        app.update();
        assert_eq!((bar_label(&mut app), bar_fill(&mut app)), ("You 150 / 200".to_string(), Val::Percent(75.0)));
        app.world_mut().resource_mut::<LivedHourBind>().guidance_hidden = true;
        app.update();
        assert_eq!(bar_vis(&mut app), Visibility::Visible, "H does not hide the bar");
        assert_eq!(bar_label(&mut app), "You 150 / 200", "and it keeps following the damage");
        let mut far = bar_app(PlaceId::Sanctuary, Some(Vec3::new(0.0, 0.0, NAME_RANGE + 1.0)));
        far.update();
        assert_eq!(bar_vis(&mut far), Visibility::Hidden, "foe out of range, never hurt");
        far.world_mut().resource_mut::<CombatState>().player_taken = 10;
        far.update();
        assert_eq!(bar_vis(&mut far), Visibility::Visible, "just hurt");
    }

    /// CB1-B5 — on a cue-hiding tier in the wood the bar stays hidden even with the foe in range.
    #[test]
    fn cb1_b5_cue_hiding_tier_keeps_the_bar_hidden() {
        let mut app = bar_app(PlaceId::Heartwood, Some(Vec3::new(0.0, 0.0, REACH)));
        app.insert_resource(AreaDifficulty { default: DifficultyTier::Sworn, ..Default::default() });
        app.update();
        app.update();
        assert_eq!(bar_vis(&mut app), Visibility::Hidden);
    }
    /// CB1-B6 — the bar's hold: just after a hurt it stays for HOLD_SECS with the foe out of range, then goes; a reseat to full health
    /// restarts the hold (CAMERA-CO-1, see cc1_d1); a foe on the edge of the range counts as in range; a dead foe does not.
    #[test]
    fn cb1_b6_hold_reseat_range_edge_and_dead_foe() {
        // Virtual time clamps one frame to 0.25 s, so a longer wait is several 0.2 s frames.
        let step = |app: &mut App, secs: f32| { app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f32(0.2))); (0..(secs / 0.2).round() as usize).for_each(|_| app.update()); };
        let mut far = bar_app(PlaceId::Sanctuary, Some(Vec3::new(0.0, 0.0, NAME_RANGE + 5.0)));
        step(&mut far, 0.2);
        far.world_mut().resource_mut::<CombatState>().player_taken = 10;
        step(&mut far, 0.2);
        assert_eq!(bar_vis(&mut far), Visibility::Visible, "just hurt");
        step(&mut far, HOLD_SECS as f32 - 1.2);
        assert_eq!(bar_vis(&mut far), Visibility::Visible, "still inside the hold");
        step(&mut far, 2.0);
        assert_eq!(bar_vis(&mut far), Visibility::Hidden, "the hold ran out, taken still 10");
        assert_eq!(bar_label(&mut far), "You 190 / 200");
        far.world_mut().resource_mut::<CombatState>().player_taken = 20;
        step(&mut far, 0.2);
        assert_eq!(bar_vis(&mut far), Visibility::Visible, "hurt again");
        far.world_mut().resource_mut::<CombatState>().player_taken = 0;
        step(&mut far, 0.2);
        assert_eq!(bar_vis(&mut far), Visibility::Visible, "a reseat to full health keeps the refilled bar up");
        let mut edge = bar_app(PlaceId::Sanctuary, Some(Vec3::new(0.0, 0.0, NAME_RANGE)));
        edge.update();
        assert_eq!(bar_vis(&mut edge), Visibility::Visible, "exactly at the range edge");
        let mut none = bar_app(PlaceId::Sanctuary, None);
        none.update();
        none.update();
        assert_eq!(bar_vis(&mut none), Visibility::Hidden, "no foe in the world, never hurt: no bar");
        let mut dead = bar_app(PlaceId::Sanctuary, Some(Vec3::new(0.0, 0.0, REACH)));
        dead.world_mut().resource_mut::<CombatState>().predator_taken = HEALTH;
        dead.update();
        dead.update();
        assert_eq!(bar_vis(&mut dead), Visibility::Hidden, "a defeated foe is not a fight");
    }

    fn bar_bottom(app: &mut App) -> Val { app.world_mut().query_filtered::<&Node, With<YouBar>>().single(app.world()).unwrap().bottom }

    /// CAMERA-CO-1 T1 — the bar's bottom gap: 24 px without the touch sticks, above the stick zone with them, and the raised bar's
    /// label clears the zone's top edge.
    #[test]
    fn cc1_t1_bar_bottom_clears_the_stick_zone() {
        assert_eq!(you_bottom_px(false), YOU_BOTTOM_PX);
        assert_eq!(you_bottom_px(true), STICK_ZONE_BOTTOM_PX + STICK_ZONE_PX + ABOVE_STICKS_PX);
        assert!(you_bottom_px(true) > STICK_ZONE_BOTTOM_PX + STICK_ZONE_PX, "the raised bar sits above the zone");
    }

    /// CAMERA-CO-1 T2 — in the app, a visible touch overlay lifts the bar above the stick zone; hiding the overlay drops it back.
    #[test]
    fn cc1_t2_touch_overlay_lifts_the_bar() {
        let mut app = bar_app(PlaceId::Sanctuary, Some(Vec3::new(0.0, 0.0, REACH)));
        let sticks = app.world_mut().spawn((TouchOverlayRoot, Visibility::Hidden)).id();
        app.update();
        assert_eq!((bar_vis(&mut app), bar_bottom(&mut app)), (Visibility::Visible, Val::Px(YOU_BOTTOM_PX)), "no sticks: the old place");
        *app.world_mut().get_mut::<Visibility>(sticks).unwrap() = Visibility::Visible;
        app.update();
        assert_eq!(bar_bottom(&mut app), Val::Px(you_bottom_px(true)), "sticks up: above the zone");
        *app.world_mut().get_mut::<Visibility>(sticks).unwrap() = Visibility::Hidden;
        app.update();
        assert_eq!(bar_bottom(&mut app), Val::Px(YOU_BOTTOM_PX), "sticks down: back to the old place");
    }

    /// CAMERA-CO-1 D1 — a defeat reseat (the damage drops to 0) keeps the bar up, full, for the hold with the foe out of range, then
    /// it goes; the refill is seen, not silent.
    #[test]
    fn cc1_d1_defeat_reseat_shows_the_refilled_bar_for_the_hold() {
        let step = |app: &mut App, secs: f32| { app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f32(0.2))); (0..(secs / 0.2).round() as usize).for_each(|_| app.update()); };
        let mut app = bar_app(PlaceId::Sanctuary, Some(Vec3::new(0.0, 0.0, NAME_RANGE + 5.0)));
        step(&mut app, 0.2);
        app.world_mut().resource_mut::<CombatState>().player_taken = HEALTH - 15;
        step(&mut app, HOLD_SECS as f32 + 1.0);
        assert_eq!(bar_vis(&mut app), Visibility::Hidden, "the hurt hold ran out");
        app.world_mut().resource_mut::<CombatState>().player_taken = 0;
        step(&mut app, 0.2);
        assert_eq!(bar_vis(&mut app), Visibility::Visible, "the reseat shows the bar");
        assert_eq!((bar_label(&mut app), bar_fill(&mut app)), ("You 200 / 200".to_string(), Val::Percent(100.0)), "full");
        step(&mut app, HOLD_SECS as f32 - 1.2);
        assert_eq!(bar_vis(&mut app), Visibility::Visible, "still inside the hold");
        step(&mut app, 2.0);
        assert_eq!(bar_vis(&mut app), Visibility::Hidden, "the hold ran out");
    }

}
