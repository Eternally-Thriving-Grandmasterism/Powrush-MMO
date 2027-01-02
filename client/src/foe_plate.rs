//! FIRST-FIGHT-SIGNPOST-1 — the foe's world plate: its short name over its head, a small health bar while engaged, and one plain
//! first-fight prompt until the first hit lands. COMBAT_AND_PVP.md names a world nameplate over a body; this is that plate for the
//! yard's foe. It is anchored to the foe in the world, so it is not a HUD card (UI-DOCTRINE-1 keeps its ≤3 HUD card budget).

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::ui::UiTargetCamera;

use crate::combat_core::{fight_present, foe_name, in_reach, predator_present, CombatState, Predator, HEALTH};
use crate::droid::{droid_alive, droid_in_reach, DROID_NAME};
use crate::human_presence::SoftPresence;
use crate::ui_above_world::LivedUiCamera;
use crate::hex_travel::HexTravelState;

/// The one first-fight prompt (5 words, 20 characters; UI-DOCTRINE-1: ≤6 words, ≤44 characters).
pub const FIRST_FIGHT_PROMPT: &str = "Click or 1 to strike";
/// The name shows from this far away (metres, player to foe).
pub const NAME_RANGE: f32 = 14.0;
/// The prompt shows this far beyond strike reach, so the player reads it while walking in.
pub const PROMPT_LEAD: f32 = 3.0;
/// After a hit, the bar stays up this long even out of reach.
pub const BAR_HOLD_SECS: f64 = 6.0;
pub const BAR_W_PX: f32 = 120.0;
pub const BAR_H_PX: f32 = 10.0;
/// COMBAT-BARS-1 — the plate column's width: wide enough for the 20-character prompt at its size.
pub const PLATE_W_PX: f32 = 170.0;
/// COMBAT-BARS-1 — a plate that would cover the hero's head moves up to this far above it.
const HERO_GAP_PX: f32 = 8.0;
/// COMBAT-BARS-1 — the hero's head top and sole, metres from the body position, for the screen rect the plate keeps clear of.
pub(crate) const HERO_TOP_M: f32 = 0.95;
pub(crate) const HERO_SOLE_M: f32 = 0.9;
/// COMBAT-BARS-1 — the hero's half width as a share of its screen height.
const HERO_HALF_W: f32 = 0.2;
/// Over the head: the mesh top above the transform, plus a gap.
pub(crate) const PLATE_LIFT: f32 = crate::foe_body::BODY_TOP - crate::foe_body::BODY_SEAT_Y + 0.35;
const NAME_PX: f32 = 18.0;
const PROMPT_PX: f32 = 15.0;
const NAME_COLOR: Color = Color::srgb(1.0, 0.92, 0.70);
const BAR_BACK: Color = Color::srgba(0.05, 0.03, 0.08, 0.85);
const BAR_FILL: Color = Color::srgb(0.80, 0.12, 0.16);
/// COMBAT-BARS-1 — the bar's frame is the logo gold, the same as the player's bar.
const BAR_FRAME: Color = crate::combat_bars::YOU_FRAME;

/// What the plate shows this frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PlateShow {
    pub name: bool,
    pub bar: bool,
    pub prompt: bool,
}

/// shown: the foe is up at this place; dist: player to foe body; reach: in strike reach; since_hit: seconds since the last hit
/// landed on it (None before any); hit_once: a hit has landed on this save's current foe.
pub fn plate_show(shown: bool, dist: f32, reach: bool, since_hit: Option<f64>, hit_once: bool) -> PlateShow {
    if !shown || dist > NAME_RANGE {
        return PlateShow::default();
    }
    let engaged = reach || since_hit.is_some_and(|s| s < BAR_HOLD_SECS);
    let near = dist <= crate::combat_core::REACH + PROMPT_LEAD;
    PlateShow { name: true, bar: engaged, prompt: near && !hit_once }
}

/// COMBAT-BARS-1 — a plate that overlaps the hero's head-to-feet screen box moves straight up until its bottom sits HERO_GAP_PX above
/// the box's top (the head top); with no overlap, touching edges included, or no box, it stays where it is.
pub(crate) fn clear_of_hero(plate: Rect, hero: Option<Rect>) -> Rect {
    let Some(h) = hero else { return plate };
    if plate.intersect(h).is_empty() { return plate; }
    let dy = h.min.y - HERO_GAP_PX - plate.max.y;
    Rect::from_corners(plate.min + Vec2::Y * dy, plate.max + Vec2::Y * dy)
}

/// The bar's fill share, 0..=1, from the shown pool (left, total).
pub fn bar_fill((left, total): (u32, u32)) -> f32 {
    if total == 0 { 0.0 } else { (left as f32 / total as f32).clamp(0.0, 1.0) }
}

#[derive(Component)]
struct FoePlate;
#[derive(Component)]
struct FoePlateName;
#[derive(Component)]
struct FoePlateBar;
#[derive(Component)]
struct FoePlateFill;
#[derive(Component)]
struct FoePlatePrompt;

/// Where the plate sat on screen last frame (None while hidden), so combat floats can stay clear of it.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq)]
pub struct FoePlateRect(pub Option<Rect>);
/// The plate's on-screen height: the name, the bar and the prompt lines.
pub const PLATE_H_PX: f32 = (NAME_PX + BAR_H_PX + PROMPT_PX) * 1.6;
/// COMBAT-BARS-1 — the hero's head-to-feet screen box from the world camera: from the head top (HERO_TOP_M above the body) to the sole
/// (HERO_SOLE_M below), centred on the head point, HERO_HALF_W of its height to each side. None when either point is out of view.
pub(crate) fn hero_rect(cam: &Camera, gt: &GlobalTransform, body: Vec3) -> Option<Rect> {
    let (top, sole) = (cam.world_to_viewport(gt, body + Vec3::Y * HERO_TOP_M).ok()?, cam.world_to_viewport(gt, body - Vec3::Y * HERO_SOLE_M).ok()?);
    let half = (sole.y - top.y).abs() * HERO_HALF_W;
    Some(Rect::from_corners(Vec2::new(top.x - half, top.y), Vec2::new(top.x + half, sole.y)))
}

/// The last predator damage seen and when it rose.
#[derive(Resource, Default)]
struct FoePlateMemory {
    taken: u32,
    hit_at: Option<f64>,
    /// SENTRY-FIGHT-1 — the same pair for the Threshold Sentry.
    sentry_taken: u32,
    sentry_hit_at: Option<f64>,
}

/// The plate's root node, filtered apart from its parts.
type PlateRoot<'w, 's> = Query<'w, 's, (Entity, &'static mut Node, &'static mut Visibility), (With<FoePlate>, Without<FoePlateBar>, Without<FoePlateFill>, Without<FoePlatePrompt>, Without<FoePlateName>)>;
/// The plate's name, bar, fill and prompt parts.
type PlateParts<'w, 's> = ParamSet<'w, 's, (
    Query<'w, 's, (&'static mut Text, &'static mut Visibility), (With<FoePlateName>, Without<FoePlate>)>,
    Query<'w, 's, &'static mut Visibility, (With<FoePlateBar>, Without<FoePlate>)>,
    Query<'w, 's, &'static mut Node, (With<FoePlateFill>, Without<FoePlate>)>,
    Query<'w, 's, &'static mut Visibility, (With<FoePlatePrompt>, Without<FoePlate>)>,
)>;
/// SENTRY-FIGHT-1 — which foe the one plate follows: the Sentry when it is up and in name range, and the Prowler is not up or is farther.
/// The Sentry and the Prowler stand 36 m apart in Heartwood, so in practice the nearer one is the one being fought.
pub fn plate_on_sentry(prowler: Option<f32>, sentry: Option<f32>) -> bool {
    sentry.is_some_and(|s| s <= NAME_RANGE && prowler.is_none_or(|p| p > NAME_RANGE || s < p))
}

/// The fight, the place and the player the plate reads.
type FightState<'w> = (Option<Res<'w, CombatState>>, Option<Res<'w, HexTravelState>>, Option<Res<'w, SoftPresence>>);
/// The world camera, filtered apart from the lived UI camera.
type WorldCam<'w, 's> = Query<'w, 's, (&'static Camera, &'static GlobalTransform), (With<Camera3d>, Without<LivedUiCamera>)>;

/// Where the plate projects from: the foe and the two cameras.
#[derive(SystemParam)]
struct PlateView<'w, 's> {
    foe: Query<'w, 's, &'static GlobalTransform, With<Predator>>,
    sentry: Query<'w, 's, &'static GlobalTransform, With<crate::droid::Droid>>,
    sentry_state: Option<Res<'w, crate::droid::DroidState>>,
    ui: Query<'w, 's, Entity, With<LivedUiCamera>>,
    world: WorldCam<'w, 's>,
}

/// The plate entities the system writes.
#[derive(SystemParam)]
struct PlateUi<'w, 's> {
    plate: PlateRoot<'w, 's>,
    parts: PlateParts<'w, 's>,
}

fn foe_plate_spot_ui(vp_win: Vec2, hero_win: Option<Rect>, ui_scale: f32) -> Rect {
    let vp = crate::hud_scale::window_vec2_to_ui(vp_win, ui_scale);
    let hero = hero_win.map(|r| crate::hud_scale::window_rect_to_ui(r, ui_scale));
    clear_of_hero(
        Rect::from_corners(Vec2::new(vp.x - PLATE_W_PX / 2.0, vp.y - PLATE_H_PX), Vec2::new(vp.x + PLATE_W_PX / 2.0, vp.y)),
        hero,
    )
}

fn foe_plate(
    mut cmd: Commands,
    time: Res<Time>,
    (mut mem, mut rect): (ResMut<FoePlateMemory>, ResMut<FoePlateRect>),
    (combat, travel, presence): FightState,
    ui_scale: Option<Res<UiScale>>,
    view: PlateView,
    mut out: PlateUi,
) {
    let (Some(combat), Some(travel), Some(presence)) = (combat, travel, presence) else { return };
    let now = time.elapsed_secs_f64();
    if combat.predator_taken < mem.taken { mem.hit_at = None; } // a new foe after a clear or a reseat
    if combat.predator_taken > mem.taken { mem.hit_at = Some(now); }
    mem.taken = combat.predator_taken;
    let Ok((root, mut node, mut vis)) = out.plate.single_mut() else {
        if let Ok(cam) = view.ui.single() { spawn_plate(&mut cmd, cam); }
        return;
    };
    let place = travel.current;
    let p = presence.position;
    let foe_at = view.foe.iter().next().map(|g| g.translation());
    let shown = fight_present(place) && combat.predator_taken < HEALTH && foe_at.is_some();
    let dist = foe_at.map_or(f32::MAX, |f| Vec2::new(f.x - p.x, f.z - p.z).length());
    // SENTRY-FIGHT-1: the same plate follows the Threshold Sentry when it is the foe in range.
    let sentry = view.sentry_state.as_deref().filter(|d| predator_present(place) && droid_alive(d)).zip(view.sentry.iter().next().map(|g| g.translation()));
    if let Some(d) = view.sentry_state.as_deref() {
        if d.taken < mem.sentry_taken { mem.sentry_hit_at = None; }
        if d.taken > mem.sentry_taken { mem.sentry_hit_at = Some(now); }
        mem.sentry_taken = d.taken;
    }
    let sentry_dist = sentry.map(|(_, f)| Vec2::new(f.x - p.x, f.z - p.z).length());
    let on_sentry = plate_on_sentry(shown.then_some(dist), sentry_dist);
    let (foe_at, name, reach, since_hit, hit_once, fill) = match sentry.filter(|_| on_sentry) {
        Some((d, f)) => (Some(f), DROID_NAME, droid_in_reach(place, d, p.x, p.z), mem.sentry_hit_at.map(|t| now - t), d.taken > 0, bar_fill((HEALTH.saturating_sub(d.taken), HEALTH))),
        None => (foe_at, foe_name(place), in_reach(place, &combat, p.x, p.z), mem.hit_at.map(|t| now - t), combat.predator_taken > 0, bar_fill(combat.shown_pool())),
    };
    let shown = on_sentry || shown;
    let dist = foe_at.map_or(f32::MAX, |f| Vec2::new(f.x - p.x, f.z - p.z).length());
    let show = plate_show(shown, dist, reach, since_hit, hit_once);
    let cam = view.world.single().ok();
    let screen = foe_at.zip(cam).and_then(|(f, (cam, gt))| cam.world_to_viewport(gt, f + Vec3::Y * PLATE_LIFT).ok());
    let hero = cam.and_then(|(cam, gt)| hero_rect(cam, gt, presence.render_position(0.0)));
    let Some(vp) = screen.filter(|_| show.name) else {
        vis.set_if_neq(Visibility::Hidden);
        if rect.0.is_some() { rect.0 = None; }
        return;
    };
    let _ = root;
    // Centre the plate column on the head point; its bottom edge sits on that point. COMBAT-BARS-1: over the hero's head it rises clear.
    let eff = crate::hud_scale::sanitized_ui_scale(ui_scale.as_deref());
    let spot = foe_plate_spot_ui(vp, hero, eff);
    node.left = Val::Px(spot.min.x);
    node.top = Val::Px(spot.min.y);
    let want = Some(spot);
    if rect.0 != want { rect.0 = want; }
    vis.set_if_neq(Visibility::Visible);
    if let Ok((mut text, mut v)) = out.parts.p0().single_mut() {
        let want = name;
        if text.0 != want { text.0 = want.to_string(); }
        v.set_if_neq(Visibility::Inherited);
    }
    if let Ok(mut v) = out.parts.p1().single_mut() { v.set_if_neq(if show.bar { Visibility::Inherited } else { Visibility::Hidden }); }
    if let Ok(mut n) = out.parts.p2().single_mut() { let w = Val::Percent(fill * 100.0); if n.width != w { n.width = w; } }
    if let Ok(mut v) = out.parts.p3().single_mut() { v.set_if_neq(if show.prompt { Visibility::Inherited } else { Visibility::Hidden }); }
}

fn spawn_plate(cmd: &mut Commands, cam: Entity) {
    let text_node = || Node { align_self: AlignSelf::Center, padding: UiRect::axes(Val::Px(6.0), Val::Px(1.0)), ..default() };
    cmd.spawn((
        FoePlate,
        Node { position_type: PositionType::Absolute, width: Val::Px(PLATE_W_PX), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(2.0), ..default() },
        UiTargetCamera(cam),
        Visibility::Hidden,
    ))
    .with_children(|c| {
        c.spawn((FoePlateName, text_node(), BackgroundColor(BAR_BACK), Text::new(""), TextFont { font_size: FontSize::Px(NAME_PX), ..default() }, TextColor(NAME_COLOR), Visibility::Inherited));
        c.spawn((FoePlateBar, Node { width: Val::Px(BAR_W_PX), height: Val::Px(BAR_H_PX), border: UiRect::all(Val::Px(2.0)), ..default() }, BackgroundColor(BAR_BACK), BorderColor::all(BAR_FRAME), Visibility::Hidden))
            .with_child((FoePlateFill, Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(BAR_FILL)));
        c.spawn((FoePlatePrompt, text_node(), BackgroundColor(BAR_BACK), Text::new(FIRST_FIGHT_PROMPT), TextFont { font_size: FontSize::Px(PROMPT_PX), ..default() }, TextColor(Color::WHITE), Visibility::Hidden));
    });
}

pub struct FoePlatePlugin;
impl Plugin for FoePlatePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FoePlateMemory>().init_resource::<FoePlateRect>().add_systems(PostUpdate, foe_plate.after(TransformSystems::Propagate));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lived_hour_bind::LivedHourBind;
    use bevy::window::PrimaryWindow;
    use crate::combat_core::REACH;

    /// FFS1-P1 — the one first-fight prompt fits UI-DOCTRINE-1 (≤6 words, ≤44 characters) and reads as player text.
    #[test]
    fn ffs1_p1_the_prompt_fits_the_word_budget() {
        assert!(FIRST_FIGHT_PROMPT.split_whitespace().count() <= 6 && FIRST_FIGHT_PROMPT.chars().count() <= 44);
        assert!(crate::player_words::is_player_text(FIRST_FIGHT_PROMPT));
        let name = crate::combat_core::YARD_FOE_NAME;
        assert!(name.split_whitespace().count() == 1 && !name.contains("Heartwood"), "a short yard name: {name}");
    }

    /// FFS1-P2 — what shows when: the name in range, the bar only while engaged, the prompt only near and before the first hit.
    #[test]
    fn ffs1_p2_plate_show_table() {
        let none = PlateShow::default();
        assert_eq!(plate_show(false, 1.0, true, Some(0.0), false), none, "no foe, no plate");
        assert_eq!(plate_show(true, NAME_RANGE + 0.01, true, Some(0.0), false), none, "too far");
        assert_eq!(plate_show(true, NAME_RANGE, false, None, false), PlateShow { name: true, bar: false, prompt: false }, "name at the edge of range");
        assert_eq!(plate_show(true, REACH + PROMPT_LEAD, false, None, false), PlateShow { name: true, bar: false, prompt: true }, "prompt from just outside reach");
        assert!(!plate_show(true, REACH + PROMPT_LEAD + 0.01, false, None, false).prompt);
        assert_eq!(plate_show(true, 1.0, true, None, false), PlateShow { name: true, bar: true, prompt: true }, "in reach: bar and prompt");
        assert_eq!(plate_show(true, 1.0, true, Some(1.0), true), PlateShow { name: true, bar: true, prompt: false }, "after the first hit: no prompt");
        assert!(plate_show(true, 6.0, false, Some(BAR_HOLD_SECS - 0.01), true).bar, "bar held after a hit");
        assert!(!plate_show(true, 6.0, false, Some(BAR_HOLD_SECS), true).bar, "bar drops after the hold");
    }

    /// FFS1-P3 — the bar fill follows the shown pool and stays inside 0..=1.
    #[test]
    fn ffs1_p3_bar_fill() {
        assert_eq!(bar_fill((0, 0)), 0.0);
        assert_eq!(bar_fill((50, 100)), 0.5);
        assert_eq!(bar_fill((100, 100)), 1.0);
        assert_eq!(bar_fill((150, 100)), 1.0);
        assert_eq!(bar_fill((0, 100)), 0.0);
    }

    /// CB1-P1 — a plate over the hero's head-to-feet box rises to just above it; one that clears the box, or has no box rect, stays.
    #[test]
    fn cb1_p1_the_plate_rises_clear_of_the_hero_and_otherwise_stays() {
        let plate = Rect::from_corners(Vec2::new(100.0, 300.0), Vec2::new(270.0, 370.0));
        let hero = Rect::from_corners(Vec2::new(150.0, 340.0), Vec2::new(210.0, 600.0));
        let moved = clear_of_hero(plate, Some(hero));
        assert_eq!(moved.max.y, hero.min.y - HERO_GAP_PX, "its bottom sits just above the head");
        assert_eq!((moved.min.x, moved.size()), (plate.min.x, plate.size()), "straight up, same size");
        assert!(moved.intersect(hero).is_empty());
        assert_eq!(clear_of_hero(plate, None), plate);
        let beside = Rect::from_corners(Vec2::new(300.0, 340.0), Vec2::new(360.0, 600.0));
        assert_eq!(clear_of_hero(plate, Some(beside)), plate, "no overlap, no move");
        let touching = Rect::from_corners(Vec2::new(150.0, 370.0), Vec2::new(210.0, 600.0));
        assert_eq!(clear_of_hero(plate, Some(touching)), plate, "touching edges do not count");
    }

    /// CB1-P2 — the plate is legible: the name reads at 18 px or more, the bar at 100 px by 8 or more, the column fits the prompt, the
    /// bar frame is the logo gold and the fill is ruby, neither brown nor beige.
    #[test]
    fn cb1_p2_the_plate_is_big_enough_to_read() {
        const { assert!(NAME_PX >= 18.0 && PROMPT_PX >= 15.0 && BAR_W_PX >= 100.0 && BAR_H_PX >= 8.0) };
        assert!(PLATE_W_PX >= FIRST_FIGHT_PROMPT.chars().count() as f32 * PROMPT_PX * 0.55, "the column fits the prompt");
        const { assert!(PLATE_W_PX >= BAR_W_PX) };
        assert_eq!(BAR_FRAME, crate::combat_bars::YOU_FRAME);
        assert!(!crate::climate_plane::is_brown_beige_family(BAR_FILL) && !crate::climate_plane::is_brown_beige_family(BAR_BACK));
    }

    /// FFS1-P4 — the plate spawns once, for the UI camera, hidden, with the name, a bar and the prompt as its parts; with no world camera
    /// it stays hidden, and after it spawns a frame writes the yard name.
    #[test]
    fn ffs1_p4_plate_spawns_hidden_for_the_ui_camera() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_plugins(FoePlatePlugin);
        app.insert_resource(CombatState::default());
        app.insert_resource(HexTravelState { current: shared::hex_travel::PlaceId::Sanctuary });
        app.insert_resource(SoftPresence { position: Vec3::ZERO, velocity: Vec3::ZERO, grounded: true, prev_tick: None, curr_tick: None });
        let cam = app.world_mut().spawn(LivedUiCamera).id();
        app.update();
        app.update();
        let mut q = app.world_mut().query_filtered::<(&UiTargetCamera, &Visibility), With<FoePlate>>();
        let rows: Vec<(Entity, Visibility)> = q.iter(app.world()).map(|(c, v)| (c.0, *v)).collect();
        assert_eq!(rows, [(cam, Visibility::Hidden)], "one plate, for the UI camera, hidden with no foe in view");
        let prompt: Vec<String> = app.world_mut().query_filtered::<&Text, With<FoePlatePrompt>>().iter(app.world()).map(|t| t.0.clone()).collect();
        assert_eq!(prompt, [FIRST_FIGHT_PROMPT]);
        assert_eq!(app.world_mut().query_filtered::<(), With<FoePlateFill>>().iter(app.world()).count(), 1);
    }
    fn view_app(hero: Vec3, foe: Vec3) -> App {
        use bevy::camera::{ComputedCameraValues, RenderTargetInfo};
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_plugins(FoePlatePlugin);
        app.insert_resource(CombatState::default());
        app.insert_resource(HexTravelState { current: shared::hex_travel::PlaceId::Sanctuary });
        app.insert_resource(SoftPresence { position: hero, velocity: Vec3::ZERO, grounded: true, prev_tick: None, curr_tick: None });
        app.insert_resource(LivedHourBind::default());
        app.world_mut().spawn(LivedUiCamera);
        app.world_mut().spawn((Window::default(), PrimaryWindow));
        let cam = Camera { computed: ComputedCameraValues { target_info: Some(RenderTargetInfo { physical_size: UVec2::new(1280, 720), scale_factor: 1.0 }), clip_from_view: bevy::math::proj::perspective_infinite_reverse(1.0, 1280.0 / 720.0, 0.1), ..default() }, ..default() };
        app.world_mut().spawn((Camera3d::default(), GlobalTransform::default(), cam));
        app.world_mut().spawn((Predator, GlobalTransform::from_translation(foe)));
        app
    }
    fn plate_parts(app: &mut App) -> (Visibility, Visibility, Visibility) {
        let vis = |app: &mut App, f: u8| -> Visibility {
            match f {
                0 => *app.world_mut().query_filtered::<&Visibility, With<FoePlate>>().single(app.world()).unwrap(),
                1 => *app.world_mut().query_filtered::<&Visibility, With<FoePlateBar>>().single(app.world()).unwrap(),
                _ => *app.world_mut().query_filtered::<&Visibility, With<FoePlatePrompt>>().single(app.world()).unwrap(),
            }
        };
        (vis(app, 0), vis(app, 1), vis(app, 2))
    }

    /// CB1-P3 — through the real system: after a hit the plate and its bar show; the quick H state (guidance_hidden) leaves the bar up;
    /// the plate is centred on the foe's head point and sits clear of the hero's head-to-feet box.
    #[test]
    fn cb1_p3_the_plate_bar_ignores_h_and_clears_the_hero_through_the_real_system() {
        let (hero, foe) = (Vec3::new(0.0, -0.6, -5.0), Vec3::new(0.0, -0.6, -6.0));
        let mut app = view_app(hero, foe);
        app.world_mut().resource_mut::<CombatState>().predator_taken = 8; // a hit has landed: the bar is up (the foe's reach point is its own home, not this foe)
        for _ in 0..3 { app.update(); }
        let on = (Visibility::Visible, Visibility::Inherited, Visibility::Hidden);
        assert_eq!(plate_parts(&mut app), on, "the plate and its bar up after a hit; no prompt after the first hit");
        app.world_mut().resource_mut::<LivedHourBind>().guidance_hidden = true;
        app.update();
        assert_eq!(plate_parts(&mut app), on, "H does not hide the plate's bar");
        let rect = app.world().resource::<FoePlateRect>().0.expect("the plate has a screen rect");
        let cam = app.world_mut().query_filtered::<(&Camera, &GlobalTransform), With<Camera3d>>().single(app.world()).map(|(c, g)| (c.clone(), *g)).unwrap();
        let hero_px = hero_rect(&cam.0, &cam.1, hero).expect("hero projects");
        assert!(rect.intersect(hero_px).is_empty(), "the plate {rect:?} sits clear of the hero {hero_px:?}");
        assert!(rect.max.y <= hero_px.min.y - HERO_GAP_PX + 1e-2 || rect.min.x >= hero_px.max.x || rect.max.x <= hero_px.min.x);
        let head = cam.0.world_to_viewport(&cam.1, foe + Vec3::Y * PLATE_LIFT).unwrap();
        assert!((rect.center().x - head.x).abs() < 1e-2, "the plate is centred on the foe's head point: {} vs {}", rect.center().x, head.x);
        assert!(rect.max.y <= head.y + 1e-2 && (rect.width() - PLATE_W_PX).abs() < 1e-3 && (rect.height() - PLATE_H_PX).abs() < 1e-3);
    }

    /// CB1-P4 — the hero's head-to-feet screen box runs from the head top to the sole, centred on the body, and its width is a fixed share of its height.
    #[test]
    fn cb1_p4_hero_rect_spans_head_to_sole() {
        use bevy::camera::{ComputedCameraValues, RenderTargetInfo};
        let cam = Camera { computed: ComputedCameraValues { target_info: Some(RenderTargetInfo { physical_size: UVec2::new(1280, 720), scale_factor: 1.0 }), clip_from_view: bevy::math::proj::perspective_infinite_reverse(1.0, 1280.0 / 720.0, 0.1), ..default() }, ..default() };
        let gt = GlobalTransform::default();
        let body = Vec3::new(0.0, -0.6, -5.0);
        let r = hero_rect(&cam, &gt, body).expect("in view");
        let (top, sole) = (cam.world_to_viewport(&gt, body + Vec3::Y * HERO_TOP_M).unwrap(), cam.world_to_viewport(&gt, body - Vec3::Y * HERO_SOLE_M).unwrap());
        assert_eq!((r.min.y, r.max.y), (top.y, sole.y));
        assert!((r.center().x - top.x).abs() < 1e-3);
        assert!((r.width() - 2.0 * HERO_HALF_W * r.height()).abs() < 1e-2);
        assert!(hero_rect(&cam, &gt, Vec3::new(0.0, 0.0, 5.0)).is_none(), "behind the camera there is no rect");
    }

    /// SENTRY-FIGHT-1 SF1-F1 — which foe the plate follows: the Sentry when it is in name range and the Prowler is not up or is farther; the
    /// Prowler otherwise (ties go to the Prowler); neither with the Sentry out of range or down.
    #[test]
    fn sf1_f1_the_plate_follows_the_nearer_foe() {
        assert!(plate_on_sentry(None, Some(3.0)), "no Prowler up");
        assert!(plate_on_sentry(Some(36.0), Some(3.0)), "the Prowler is out of range");
        assert!(plate_on_sentry(Some(10.0), Some(3.0)), "the Sentry is nearer");
        assert!(!plate_on_sentry(Some(3.0), Some(10.0)) && !plate_on_sentry(Some(3.0), Some(3.0)), "the Prowler is nearer, or tied");
        assert!(!plate_on_sentry(Some(3.0), None) && !plate_on_sentry(None, None), "no Sentry");
        assert!(plate_on_sentry(None, Some(NAME_RANGE)) && !plate_on_sentry(None, Some(NAME_RANGE + 0.01)), "name range");
    }

    /// SENTRY-FIGHT-1 SF1-F2 — through the real system, in Heartwood: near the Sentry the plate shows its own name "Threshold Sentry" (the Prowler's
    /// plate code, no new plate), with the strike prompt before the first hit; after a hit the bar shows its share and the prompt is gone;
    /// away from it the plate is gone; a down Sentry shows none; and the Prowler's own plate is unchanged.
    #[test]
    fn sf1_f2_the_sentry_gets_the_prowlers_plate() {
        use crate::droid::{Droid, DroidState, DROID_HOME};
        let text = |app: &mut App| app.world_mut().query_filtered::<&Text, With<FoePlateName>>().single(app.world()).unwrap().0.clone();
        let fill = |app: &mut App| app.world_mut().query_filtered::<&Node, With<FoePlateFill>>().single(app.world()).unwrap().width;
        let [hx, hz] = DROID_HOME;
        let mut app = view_app(Vec3::new(hx, -0.6, hz + 1.0), Vec3::new(hx, -0.6, hz));
        let look = |app: &mut App, x: f32, z: f32| { let mut q = app.world_mut().query_filtered::<&mut GlobalTransform, With<Camera3d>>(); *q.single_mut(app.world_mut()).unwrap() = GlobalTransform::from_translation(Vec3::new(x, 0.0, z)); };
        look(&mut app, hx, hz + 5.0);
        app.world_mut().resource_mut::<HexTravelState>().current = shared::hex_travel::PlaceId::Heartwood;
        app.insert_resource(DroidState::default());
        let pred: Vec<Entity> = app.world_mut().query_filtered::<Entity, With<Predator>>().iter(app.world()).collect();
        for e in pred { app.world_mut().entity_mut(e).insert(GlobalTransform::from_translation(Vec3::new(-18.0, -0.6, -18.0))); }
        app.world_mut().spawn((Droid, GlobalTransform::from_translation(Vec3::new(hx, -0.6, hz))));
        for _ in 0..3 { app.update(); }
        assert_eq!(plate_parts(&mut app), (Visibility::Visible, Visibility::Inherited, Visibility::Inherited), "plate, bar and prompt at the Sentry");
        assert_eq!(text(&mut app), crate::droid::DROID_NAME);
        assert_eq!(fill(&mut app), Val::Percent(100.0));
        app.world_mut().resource_mut::<DroidState>().taken = 2 * crate::combat_core::HIT;
        for _ in 0..3 { app.update(); }
        assert_eq!(plate_parts(&mut app), (Visibility::Visible, Visibility::Inherited, Visibility::Hidden), "after a hit: the bar, no prompt");
        assert_eq!(fill(&mut app), Val::Percent((HEALTH - 2 * crate::combat_core::HIT) as f32 / HEALTH as f32 * 100.0));
        app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(hx, -0.6, hz + crate::combat_core::REACH + 3.0);
        app.update();
        assert_eq!(plate_parts(&mut app), (Visibility::Visible, Visibility::Inherited, Visibility::Hidden), "just out of reach after a hit: the plate and bar linger");
        app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(hx, -0.6, hz + 4.0 * NAME_RANGE);
        app.update();
        assert_eq!(plate_parts(&mut app).0, Visibility::Hidden, "far from both foes: no plate");
        app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(hx, -0.6, hz + 1.0);
        app.world_mut().resource_mut::<DroidState>().taken = HEALTH;
        app.update();
        assert_eq!(plate_parts(&mut app).0, Visibility::Hidden, "a down Sentry has no plate");
        app.world_mut().resource_mut::<DroidState>().taken = 0;
        app.world_mut().resource_mut::<HexTravelState>().current = shared::hex_travel::PlaceId::Sanctuary;
        app.update();
        assert_eq!(plate_parts(&mut app).0, Visibility::Hidden, "the yard has no Sentry: no plate there");
        app.world_mut().resource_mut::<HexTravelState>().current = shared::hex_travel::PlaceId::Heartwood;
        app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(-18.0, -0.6, -17.0);
        look(&mut app, -18.0, -13.0);
        for _ in 0..3 { app.update(); }
        assert_eq!(text(&mut app), crate::combat_core::PREDATOR_NAME, "at the Prowler the plate still reads its name");
        assert_eq!(plate_parts(&mut app).0, Visibility::Visible);
    }

    #[test]
    fn foe_plate_stays_anchored_on_target_under_ui_scale() {
        let vp_win = Vec2::new(800.0, 420.0);
        for scale in [0.7_f32, 2.0] {
            let spot = foe_plate_spot_ui(vp_win, None, scale);
            let center_x_win = (spot.min.x + PLATE_W_PX * 0.5) * scale;
            let bottom_y_win = (spot.min.y + PLATE_H_PX) * scale;
            assert!((center_x_win - vp_win.x).abs() < 1e-3, "x drift at {scale}");
            assert!((bottom_y_win - vp_win.y).abs() < 1e-3, "y drift at {scale}");
        }
    }
}
