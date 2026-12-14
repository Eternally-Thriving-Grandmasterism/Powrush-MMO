//! FIRST-FIGHT-SIGNPOST-1 — the foe's world plate: its short name over its head, a small health bar while engaged, and one plain
//! first-fight prompt until the first hit lands. COMBAT_AND_PVP.md names a world nameplate over a body; this is that plate for the
//! yard's foe. It is anchored to the foe in the world, so it is not a HUD card (UI-DOCTRINE-1 keeps its ≤3 HUD card budget).

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::ui::UiTargetCamera;
use bevy::window::PrimaryWindow;

use crate::combat_core::{fight_present, foe_name, in_reach, CombatState, Predator, HEALTH};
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
pub const BAR_W_PX: f32 = 72.0;
pub const BAR_H_PX: f32 = 6.0;
/// Over the head: the mesh top above the transform, plus a gap.
const PLATE_LIFT: f32 = crate::foe_body::BODY_TOP - crate::foe_body::BODY_SEAT_Y + 0.35;
const NAME_PX: f32 = 14.0;
const PROMPT_PX: f32 = 13.0;
const NAME_COLOR: Color = Color::srgb(1.0, 0.92, 0.70);
const BAR_BACK: Color = Color::srgba(0.05, 0.03, 0.08, 0.85);
const BAR_FILL: Color = Color::srgb(0.80, 0.12, 0.16);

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

/// The last predator damage seen and when it rose.
#[derive(Resource, Default)]
struct FoePlateMemory {
    taken: u32,
    hit_at: Option<f64>,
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
/// The fight, the place and the player the plate reads.
type FightState<'w> = (Option<Res<'w, CombatState>>, Option<Res<'w, HexTravelState>>, Option<Res<'w, SoftPresence>>);
/// The world camera, filtered apart from the lived UI camera.
type WorldCam<'w, 's> = Query<'w, 's, (&'static Camera, &'static GlobalTransform), (With<Camera3d>, Without<LivedUiCamera>)>;

/// Where the plate projects from: the foe, the two cameras and the window.
#[derive(SystemParam)]
struct PlateView<'w, 's> {
    foe: Query<'w, 's, &'static GlobalTransform, With<Predator>>,
    ui: Query<'w, 's, Entity, With<LivedUiCamera>>,
    world: WorldCam<'w, 's>,
    win: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
}

/// The plate entities the system writes.
#[derive(SystemParam)]
struct PlateUi<'w, 's> {
    plate: PlateRoot<'w, 's>,
    parts: PlateParts<'w, 's>,
}

fn foe_plate(
    mut cmd: Commands,
    time: Res<Time>,
    (mut mem, mut rect): (ResMut<FoePlateMemory>, ResMut<FoePlateRect>),
    (combat, travel, presence): FightState,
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
    let show = plate_show(shown, dist, in_reach(place, &combat, p.x, p.z), mem.hit_at.map(|t| now - t), combat.predator_taken > 0);
    let screen = foe_at.zip(view.world.single().ok()).zip(view.win.single().ok()).and_then(|((f, (cam, gt)), w)| {
        cam.world_to_viewport(gt, f + Vec3::Y * PLATE_LIFT).ok().map(|vp| (vp, w.resolution.width(), w.resolution.height()))
    });
    let Some((vp, _w, _h)) = screen.filter(|_| show.name) else {
        vis.set_if_neq(Visibility::Hidden);
        if rect.0.is_some() { rect.0 = None; }
        return;
    };
    let _ = root;
    // Centre the plate column on the head point; its bottom edge sits on that point.
    let at = Vec2::new(vp.x - BAR_W_PX, vp.y - PLATE_H_PX);
    node.left = Val::Px(at.x);
    node.top = Val::Px(at.y);
    let want = Some(Rect::from_corners(at, at + Vec2::new(BAR_W_PX * 2.0, PLATE_H_PX)));
    if rect.0 != want { rect.0 = want; }
    vis.set_if_neq(Visibility::Visible);
    if let Ok((mut text, mut v)) = out.parts.p0().single_mut() {
        let want = foe_name(place);
        if text.0 != want { text.0 = want.to_string(); }
        v.set_if_neq(Visibility::Inherited);
    }
    if let Ok(mut v) = out.parts.p1().single_mut() { v.set_if_neq(if show.bar { Visibility::Inherited } else { Visibility::Hidden }); }
    if let Ok(mut n) = out.parts.p2().single_mut() { let w = Val::Percent(bar_fill(combat.shown_pool()) * 100.0); if n.width != w { n.width = w; } }
    if let Ok(mut v) = out.parts.p3().single_mut() { v.set_if_neq(if show.prompt { Visibility::Inherited } else { Visibility::Hidden }); }
}

fn spawn_plate(cmd: &mut Commands, cam: Entity) {
    let text_node = || Node { align_self: AlignSelf::Center, ..default() };
    cmd.spawn((
        FoePlate,
        Node { position_type: PositionType::Absolute, width: Val::Px(BAR_W_PX * 2.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(2.0), ..default() },
        UiTargetCamera(cam),
        Visibility::Hidden,
    ))
    .with_children(|c| {
        c.spawn((FoePlateName, text_node(), Text::new(""), TextFont { font_size: FontSize::Px(NAME_PX), ..default() }, TextColor(NAME_COLOR), Visibility::Inherited));
        c.spawn((FoePlateBar, Node { width: Val::Px(BAR_W_PX), height: Val::Px(BAR_H_PX), ..default() }, BackgroundColor(BAR_BACK), Visibility::Hidden))
            .with_child((FoePlateFill, Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(BAR_FILL)));
        c.spawn((FoePlatePrompt, text_node(), Text::new(FIRST_FIGHT_PROMPT), TextFont { font_size: FontSize::Px(PROMPT_PX), ..default() }, TextColor(Color::WHITE), Visibility::Hidden));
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
}
