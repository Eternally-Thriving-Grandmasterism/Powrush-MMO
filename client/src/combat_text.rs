use bevy::prelude::*;
use bevy::ui::UiTargetCamera;
use bevy::window::PrimaryWindow;
use shared::hex_travel::PlaceId;
use shared::local_settings::LocalSettings;
use crate::combat_core::{fight_present, foe_name, ground_shot_connects, LUNGE_SECS, PREDATOR_NAME};
use crate::droid::{DROID_NAME, DROID_SHOT_SECS};
use crate::human_presence::SoftPresence;
use crate::local_settings::LocalSettingsState;
use crate::ui_above_world::LivedUiCamera;

// Council copy (COMBAT-TEXT-COPY-1)
pub const PLACEHOLDER_MISSED_FLOAT: &str = "Miss"; pub const PLACEHOLDER_MISSED_LOG: &str = "Miss";
pub const PLACEHOLDER_DEALT_FLOAT: &str = "Hit"; pub const PLACEHOLDER_TAKEN_FLOAT: &str = "Took";
pub const PLACEHOLDER_TIP_FLOAT: &str = "Jump to dodge"; pub const PLACEHOLDER_TIP_LOG: &str = "Watch for the tell, then jump to dodge.";

/// Clerk/council pin (COMBAT-TEXT-1b), not a live source constant before this card.
pub const COMBAT_TEXT_HIVE_R_OF_HEIGHT: f32 = 0.22;
const COMBAT_TEXT_FONT_SMALL_PX: f32 = 10.0;
const COMBAT_TEXT_FONT_NORMAL_PX: f32 = 12.0;
const COMBAT_TEXT_FONT_LARGE_PX: f32 = 16.0;
const COMBAT_TEXT_CONTRAST_COLOR: Color = Color::srgb(1.0, 1.0, 0.75);
const DEFAULT_FLOAT_COLOR: Color = Color::WHITE;

const FLOAT_SECS: f32 = 1.2;
const LOG_CAP: usize = 8;

#[cfg(test)]
static PENDING: std::sync::Mutex<Vec<CombatTextEvent>> = std::sync::Mutex::new(Vec::new());

#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum CombatTextKind { Dealt, Missed, Taken, EnemyMissed, Tip, Counter, Xp }
#[derive(Clone, Copy, PartialEq, Debug)] pub struct CombatTextEvent { pub kind: CombatTextKind, pub amount: u32, pub at: Vec3, pub name: &'static str }
#[derive(Resource, Default, Debug)] pub struct CombatTextQueue { pub events: Vec<CombatTextEvent> }
#[derive(Resource, Default, Debug)] pub struct CombatTextLog { pub rows: Vec<String> }
#[derive(Resource, Default, Debug)] pub struct CombatTextFloaters { pub active: Vec<(String, Vec3, FloatSide)> }
#[derive(Resource, Default, Debug)] pub(crate) struct CombatLogRendered { rows: Vec<String>, visible: bool }
#[derive(Component)] pub(crate) struct CombatFloater { pub(crate) anchor: Vec3, pub(crate) until: f64, #[cfg_attr(not(test), allow(dead_code))] pub(crate) lift_px: f32, pub(crate) lane: u8, pub(crate) side: FloatSide } // lift_px: the kind lift, now the float's lowest lane; tests read it
/// FIRST-FIGHT-SIGNPOST-1 — live floats take separate lanes (screen rows), so a Hit, a Took and a +XP from the same moment never print
/// on one line. A float's kind lift (Counter 2 fonts, +XP 1) becomes its lowest allowed lane, so the Counter still reads above the Hit.
pub(crate) const FLOAT_LANES: u8 = 6;
/// One lane is this many font heights.
pub(crate) const LANE_FONTS: f32 = 1.25;
/// The lowest lane at or above min that no live float holds; with all of them held, the top lane.
pub(crate) fn free_lane(used: &[u8], min: u8) -> u8 {
    (min.min(FLOAT_LANES - 1)..FLOAT_LANES).find(|l| !used.contains(l)).unwrap_or(FLOAT_LANES - 1)
}
/// COMBAT-FEEL-1 — the Counter float sits this many font heights above the Hit float it lands with, so the two never overprint.
pub(crate) const COUNTER_LIFT_FONTS: f32 = 2.0;
/// HIT-XP-1 — the +XP float sits one font height above the Hit float, under the Counter (2), so none of the three overprint.
pub(crate) const XP_LIFT_FONTS: f32 = 1.0;
/// HIT-XP-1 — PROPOSAL for Sherif's veto: the +XP float, e.g. "+11 XP".
pub fn xp_float(amount: u32) -> String { format!("+{amount} XP") }
/// COMBAT-FEEL-1 — screen lift for a float line: the Counter word only; every other float keeps its place.
pub(crate) fn float_lift_px(line: &str, font_px: f32) -> f32 {
    if line == crate::combat_core::COUNTER_WORD { font_px * COUNTER_LIFT_FONTS } else if line.starts_with('+') && line.ends_with(" XP") { font_px * XP_LIFT_FONTS } else { 0.0 }
}
/// FIRST-FIGHT-SIGNPOST-1 — a float whose line would cross the foe plate (name, bar, prompt) moves to just above the plate, keeping
/// its own lift, so floats and the plate never print over each other. The width is the line's estimated screen width.
pub(crate) fn clear_of_plate(at: Vec2, width: f32, font_px: f32, lift_px: f32, plate: Option<Rect>) -> Vec2 {
    let Some(p) = plate else { return at };
    let line = Rect::from_corners(at, at + Vec2::new(width, font_px * LANE_FONTS));
    if line.intersect(p).is_empty() { return at; }
    Vec2::new(at.x, p.min.y - font_px * LANE_FONTS - lift_px)
}
/// Screen y of a float before the plate and hive moves. The lift is subtracted in screen pixels, so it moves the float up on screen.
/// FIRST-FIGHT-SIGNPOST-1: world_to_viewport is already top-left (y down), so the float sits at the viewport y of its anchor and keeps
/// that row for its whole life: nothing in it depends on the float's age, so an older float never drifts into a newer one's row. (The old
/// "window_h - viewport_y" mirrored floats away from the body they belong to, and the old age rise let an older float climb into a newer row.)
pub(crate) fn float_screen_y(viewport_y: f32, lift_px: f32) -> f32 { viewport_y - lift_px }
/// COMBAT-BARS-1 — which body a float belongs to. What you deal (Hit, Miss, Counter) reads beside the foe, on its right; what happens to
/// you (Took, the foe's miss, the dodge tip, +XP) reads beside the hero, on its left. Each float starts at its body's height (the hero's
/// head top, the foe's plate height) and later floats stack upward by lane, so none sits on the hero's chest.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FloatSide { Hero, Foe }
pub fn side_of(kind: CombatTextKind) -> FloatSide {
    match kind {
        CombatTextKind::Dealt | CombatTextKind::Missed | CombatTextKind::Counter => FloatSide::Foe,
        CombatTextKind::Taken | CombatTextKind::EnemyMissed | CombatTextKind::Tip | CombatTextKind::Xp => FloatSide::Hero,
    }
}
/// COMBAT-BARS-1 — the world height above the anchor where a float is drawn: the hero's head top, or the foe's plate height.
pub(crate) const HERO_FLOAT_LIFT_M: f32 = 0.95;
pub(crate) fn float_lift_m(side: FloatSide) -> f32 {
    match side { FloatSide::Hero => HERO_FLOAT_LIFT_M, FloatSide::Foe => crate::foe_plate::PLATE_LIFT }
}
/// COMBAT-BARS-1 — the screen gap between a float column and the body it belongs to.
/// Both columns sit half a plate plus a margin from their body, so with the foe straight ahead of the hero the hero's column ends where
/// the plate begins and no hero float is pushed up over the plate.
pub(crate) const HERO_COLUMN_GAP_PX: f32 = crate::foe_plate::PLATE_W_PX / 2.0 + 6.0;
pub(crate) const FOE_COLUMN_GAP_PX: f32 = crate::foe_plate::PLATE_W_PX / 2.0 + 6.0;
/// COMBAT-BARS-1 — a float's left edge: its line ends a gap left of the hero, or starts a gap right of the foe's plate.
pub(crate) fn float_x(side: FloatSide, anchor_x: f32, width: f32) -> f32 {
    match side { FloatSide::Hero => anchor_x - width - HERO_COLUMN_GAP_PX, FloatSide::Foe => anchor_x + FOE_COLUMN_GAP_PX }
}
/// FIRST-FIGHT-SIGNPOST-1 — one live float as placed on screen: when it ends, its lane, and its left edge, width and top.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RowItem { pub until: f64, pub lane: u8, pub x: f32, pub w: f32, pub y: f32 }
/// FIRST-FIGHT-SIGNPOST-1 — the final tops of live floats so that no two that overlap sideways sit within one row (row_px) of each other.
/// Older floats (earlier end, then lower lane) keep their place; a newer one that would land in an older one's row moves up above it.
/// It runs on the final positions (after the plate and hive moves), so it holds whatever put two floats close, a late spawn included.
/// The foe plate counts as a fixed occupied block: a float whose row (top to top + row_px) would cross it moves up to just above it,
/// so a push never lands a float inside the plate.
pub(crate) fn separate_rows(items: &[RowItem], row_px: f32, plate: Option<Rect>) -> Vec<f32> {
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by(|&a, &b| items[a].until.total_cmp(&items[b].until).then(items[a].lane.cmp(&items[b].lane)).then(a.cmp(&b)));
    let mut ys: Vec<f32> = items.iter().map(|i| i.y).collect();
    for (k, &i) in order.iter().enumerate() {
        // Each push moves i strictly up, past an earlier float whose top no longer changes or past the fixed plate, so this ends.
        loop {
            let next = if let Some(j) = order[..k].iter().copied().find(|&j| items[i].x < items[j].x + items[j].w && items[j].x < items[i].x + items[i].w && (ys[i] - ys[j]).abs() < row_px) {
                ys[j] - row_px
            } else if let Some(p) = plate.filter(|p| row_in_plate(items[i].x, items[i].w, ys[i], row_px, *p)) {
                p.min.y - row_px
            } else {
                break;
            };
            // ENDGAME-ARENA-1: every push must move the float strictly up. When an older float sits
            // just under a newer one, `ys[j] - row_px` can round back to `ys[i]` and the loop never
            // ends (live arena strikes froze the client inside combat_text_post). Step up instead.
            ys[i] = if next < ys[i] { next } else { ys[i] - row_px.max(f32::MIN_POSITIVE) };
            if !ys[i].is_finite() {
                break;
            }
        }
    }
    ys
}
/// FIRST-FIGHT-SIGNPOST-1 — whether a float row (left x, width w, top y, height row_px) crosses the plate; touching edges do not.
fn row_in_plate(x: f32, w: f32, y: f32, row_px: f32, plate: Rect) -> bool {
    !Rect::from_corners(Vec2::new(x, y), Vec2::new(x + w, y + row_px)).intersect(plate).is_empty()
}
#[derive(Component)] pub(crate) struct CombatLogRoot;

#[cfg(test)]
fn pending_push(ev: CombatTextEvent) {
    if let Ok(mut p) = PENDING.lock() { p.push(ev); }
}
#[cfg(test)]
pub(crate) fn take_pending(queue: &mut CombatTextQueue) {
    if let Ok(mut p) = PENDING.lock() { queue.events.append(&mut std::mem::take(&mut *p)); }
}
fn cmd_push(cmd: &mut Commands, mut evs: Vec<CombatTextEvent>) {
    if evs.is_empty() { return; }
    cmd.queue(move |world: &mut World| {
        if let Some(mut q) = world.get_resource_mut::<CombatTextQueue>() { q.events.append(&mut evs); }
    });
}
pub fn wrap_count(timer: f32, dt: f32, on: bool, period: f32) -> u32 {
    if !on { return 0; } let (mut t, mut n) = (timer + dt.max(0.0), 0u32);
    while t >= period { t -= period; n += 1; } n
}
fn ev(kind: CombatTextKind, amount: u32, at: Vec3, name: &'static str) -> CombatTextEvent {
    CombatTextEvent { kind, amount, at, name }
}
fn events_player_strike(place: PlaceId, b: u32, a: u32, hit: bool, at: Vec3) -> Vec<CombatTextEvent> {
    if !fight_present(place) { return Vec::new(); }
    let name = foe_name(place); // FIRST-FIGHT-SIGNPOST-1: "Prowler" in the yard
    if hit { let d = a.saturating_sub(b); return if d > 0 { vec![ev(CombatTextKind::Dealt, d, at, name)] } else { Vec::new() }; }
    vec![ev(CombatTextKind::Missed, 0, at, name)]
}
fn events_lunge_after(b: u32, a: u32, wraps: u32, grounded: bool, at: Vec3, name: &'static str) -> Vec<CombatTextEvent> {
    if wraps == 0 { return Vec::new(); }
    let d = a.saturating_sub(b);
    if d > 0 { vec![ev(CombatTextKind::Taken, d, at, name)] }
    else if !ground_shot_connects(grounded) { vec![ev(CombatTextKind::EnemyMissed, 0, at, name)] }
    else { Vec::new() }
}
fn events_droid_strike(b: u32, a: u32, miss: bool, at: Vec3) -> Vec<CombatTextEvent> {
    let d = a.saturating_sub(b);
    if d > 0 { vec![ev(CombatTextKind::Dealt, d, at, DROID_NAME)] }
    else if miss { vec![ev(CombatTextKind::Missed, 0, at, DROID_NAME)] }
    else { Vec::new() }
}
pub fn hook_player_strike(q: &mut CombatTextQueue, place: PlaceId, b: u32, a: u32, hit: bool, at: Vec3) {
    q.events.extend(events_player_strike(place, b, a, hit, at));
}
pub fn hook_lunge_after(q: &mut CombatTextQueue, b: u32, a: u32, wraps: u32, grounded: bool, at: Vec3, name: &'static str) {
    q.events.extend(events_lunge_after(b, a, wraps, grounded, at, name));
}
pub fn hook_droid_strike(q: &mut CombatTextQueue, b: u32, a: u32, miss: bool, at: Vec3) {
    q.events.extend(events_droid_strike(b, a, miss, at));
}
pub fn hook_combat_tip(s: &mut LocalSettings, _at: Vec3, _name: &'static str) -> bool {
    if s.combat_tip_shown { return false; } s.combat_tip_shown = true; true
}
pub fn hook_after_fire(cmd: &mut Commands, place: PlaceId, b: u32, a: u32, hit: bool, at: Vec3) {
    cmd_push(cmd, events_player_strike(place, b, a, hit, at));
}
/// COMBAT-FEEL-1 — the clean counter's float, pushed by combat_fire on a hit inside the dodge window.
pub fn hook_counter(cmd: &mut Commands, at: Vec3) {
    cmd_push(cmd, vec![ev(CombatTextKind::Counter, 0, at, PREDATOR_NAME)]);
}
/// HIT-XP-1 — the +XP float for the XP a landed hit really paid (after caps and the tier premium). Float only, never a log row.
pub fn hook_xp(cmd: &mut Commands, gained: u32, at: Vec3) {
    if gained > 0 { cmd_push(cmd, vec![ev(CombatTextKind::Xp, gained, at, PREDATOR_NAME)]); }
}
/// FIRST-FIGHT-SIGNPOST-1 — pools is (player pool before, after) and at_name is (float anchor, foe name), so the hook stays under clippy's argument cap.
pub fn hook_after_lunge(cmd: &mut Commands, t0: f32, dt: f32, reach: bool, grounded: bool, (p0, p1): (u32, u32), (at, name): (Vec3, &'static str)) {
    cmd_push(cmd, events_lunge_after(p0, p1, wrap_count(t0, dt, reach, LUNGE_SECS), grounded, at, name));
}
pub fn hook_tip_edge(cmd: &mut Commands, s: Option<&mut LocalSettingsState>, at: Vec3, name: &'static str) {
    if let Some(s) = s {
        if hook_combat_tip(&mut s.inner, at, name) {
            s.dirty = true;
            cmd_push(cmd, vec![ev(CombatTextKind::Tip, 0, at, name)]);
        }
    }
}
pub fn hook_droid_frame(
    cmd: &mut Commands, s: Option<&mut LocalSettingsState>, sb: u32, sa: u32, miss: bool, t0: f32, p0: u32, p1: u32, dt: f32, armed: bool, grounded: bool, tip: bool, at: Vec3,
) {
    let mut evs = events_droid_strike(sb, sa, miss, at);
    evs.extend(events_lunge_after(p0, p1, wrap_count(t0, dt, armed, DROID_SHOT_SECS), grounded, at, DROID_NAME));
    cmd_push(cmd, evs);
    if tip { hook_tip_edge(cmd, s, at, DROID_NAME); }
}
fn line_for(ev: &CombatTextEvent, log: bool) -> String {
    match ev.kind {
        CombatTextKind::Dealt => format!("{PLACEHOLDER_DEALT_FLOAT} {} {}", ev.name, ev.amount),
        CombatTextKind::Taken => format!("{PLACEHOLDER_TAKEN_FLOAT} {}", ev.amount),
        CombatTextKind::Missed | CombatTextKind::EnemyMissed => format!("{} {}", if log { PLACEHOLDER_MISSED_LOG } else { PLACEHOLDER_MISSED_FLOAT }, ev.name),
        CombatTextKind::Tip => if log { PLACEHOLDER_TIP_LOG.into() } else { format!("{PLACEHOLDER_TIP_FLOAT} {}", ev.name) },
        CombatTextKind::Counter => crate::combat_core::COUNTER_WORD.to_string(), // COMBAT-FEEL-1: the word only, never a number
        CombatTextKind::Xp => xp_float(ev.amount),
    }
}
pub fn apply_event(ev: CombatTextEvent, s: &LocalSettings, log: &mut CombatTextLog, float: &mut CombatTextFloaters) {
    let show = match ev.kind {
        CombatTextKind::Dealt => s.combat_show_dealt, CombatTextKind::Taken => s.combat_show_taken,
        CombatTextKind::Missed | CombatTextKind::EnemyMissed => s.combat_show_missed, CombatTextKind::Tip => true,
        CombatTextKind::Counter => s.combat_show_dealt,
        CombatTextKind::Xp => s.combat_show_dealt, // HIT-XP-1: optional, off with the dealt numbers
    };
    if !show { return; }
    if ev.kind == CombatTextKind::Xp { if s.combat_floating_on { float.active.push((line_for(&ev, false), ev.at, side_of(ev.kind))); } return; }
    if s.combat_log_on { log.rows.push(line_for(&ev, true)); if log.rows.len() > LOG_CAP { log.rows.drain(0..log.rows.len() - LOG_CAP); } }
    if s.combat_floating_on { float.active.push((line_for(&ev, false), ev.at, side_of(ev.kind))); }
}

pub(crate) fn combat_text_font_px(s: &LocalSettings) -> f32 {
    match s.combat_text_size.as_str() {
        "small" => COMBAT_TEXT_FONT_SMALL_PX,
        "large" => COMBAT_TEXT_FONT_LARGE_PX,
        _ => COMBAT_TEXT_FONT_NORMAL_PX,
    }
}

pub(crate) fn combat_text_color(s: &LocalSettings) -> Color {
    if s.combat_high_contrast { COMBAT_TEXT_CONTRAST_COLOR } else { DEFAULT_FLOAT_COLOR }
}

pub(crate) fn hive_clamp_screen(center: Vec2, point: Vec2, r: f32) -> Vec2 {
    let d = point - center;
    let len = d.length();
    if len <= r || len < f32::EPSILON { point } else { center + d / len * r }
}

pub(crate) fn hive_radius_px(window_height: f32) -> f32 {
    COMBAT_TEXT_HIVE_R_OF_HEIGHT * window_height
}

type CombatTextPlateFoeScale<'w, 's> = (
    Option<Res<'w, crate::foe_plate::FoePlateRect>>,
    Query<'w, 's, &'static GlobalTransform, With<crate::combat_core::Predator>>,
    Option<Res<'w, UiScale>>,
);
pub(crate) fn combat_text_post(
    mut cmd: Commands, time: Res<Time>, mut queue: ResMut<CombatTextQueue>, mut log: ResMut<CombatTextLog>, mut float: ResMut<CombatTextFloaters>,
    mut rendered: ResMut<CombatLogRendered>,
    settings: Option<Res<LocalSettingsState>>, presence: Option<Res<SoftPresence>>, ui: Query<Entity, With<LivedUiCamera>>, world: Query<(&Camera, &GlobalTransform), (With<Camera3d>, Without<LivedUiCamera>)>,
    win: Query<&Window, With<PrimaryWindow>>, mut floaters: Query<(Entity, &CombatFloater, &mut Node, &mut Visibility, &Text), Without<CombatLogRoot>>,
    mut roots: Query<(Entity, &mut Visibility, &Children), With<CombatLogRoot>>, mut log_root: Local<Option<Entity>>,
    (plate, foe, ui_scale): CombatTextPlateFoeScale,
) {
    let Some(settings) = settings else { queue.events.clear(); return; };
    let (s, now) = (settings.inner.clone(), time.elapsed_secs_f64());
    let (font_px, color) = (combat_text_font_px(&s), combat_text_color(&s));
    float.active.clear();
    for ev in queue.events.drain(..) { apply_event(ev, &s, &mut log, &mut float); }
    let Ok(ui_cam) = ui.single() else { return };
    let mut used: Vec<u8> = floaters.iter().filter(|f| now < f.1.until).map(|f| f.1.lane).collect();
    for (line, at, side) in float.active.drain(..) {
        let at = if side == FloatSide::Foe { foe.iter().next().map_or(at, |g| g.translation()) } else { at }; // COMBAT-BARS-1: the foe's own spot
        let lift_px = float_lift_px(&line, font_px); // COMBAT-FEEL-1: the Counter float reads above the Hit line
        let lane = free_lane(&used, (lift_px / font_px).round() as u8); // FIRST-FIGHT-SIGNPOST-1: its own lane; hidden until placed (no top-left flash)
        used.push(lane);
        cmd.spawn((CombatFloater { anchor: at, until: now + f64::from(FLOAT_SECS), lift_px, lane, side }, Visibility::Hidden, Node { position_type: PositionType::Absolute, ..default() }, UiTargetCamera(ui_cam), Text::new(line), TextFont { font_size: FontSize::Px(font_px), ..default() }, TextColor(color)));
    }
    if let (Ok((cam, gt)), Ok(window)) = (world.single(), win.single()) {
        let eff = crate::hud_scale::sanitized_ui_scale(ui_scale.as_deref());
        let h = crate::hud_scale::window_px_to_ui_px(window.resolution.height(), eff);
        let hive = s.combat_layout == "hive";
        let hive_r = if hive { hive_radius_px(h) } else { 0.0 };
        let hive_center = hive.then(|| presence.as_ref().and_then(|p| cam.world_to_viewport(gt, p.render_position(0.0)).ok().map(|v| crate::hud_scale::window_vec2_to_ui(v, eff)))).flatten();
        let plate = plate.and_then(|p| p.0);
        let mut placed: Vec<(Entity, RowItem)> = Vec::new();
        for (e, f, _, _, text) in &floaters {
            if now >= f.until { cmd.entity(e).despawn(); continue; }
            if let Ok(vp_win) = cam.world_to_viewport(gt, f.anchor + Vec3::Y * float_lift_m(f.side)) {
                let vp = crate::hud_scale::window_vec2_to_ui(vp_win, eff);
                let lift = f32::from(f.lane) * font_px * LANE_FONTS; // the lane holds the kind lift (lowest lane) and the separation
                let width = text.0.chars().count() as f32 * font_px * 0.6;
                let mut screen = Vec2::new(float_x(f.side, vp.x, width), float_screen_y(vp.y, lift));
                screen = clear_of_plate(screen, width, font_px, lift, plate);
                if let Some(center) = hive_center { screen = hive_clamp_screen(center, screen, hive_r); }
                placed.push((e, RowItem { until: f.until, lane: f.lane, x: screen.x, w: width, y: screen.y }));
            }
        }
        // FIRST-FIGHT-SIGNPOST-1: two live floats never share a row, whatever their age or anchor, and a push never lands one in the plate.
        let items: Vec<RowItem> = placed.iter().map(|p| p.1).collect();
        for ((e, item), y) in placed.iter().zip(separate_rows(&items, font_px * LANE_FONTS, plate)) {
            if let Ok((_, _, mut node, mut vis, _)) = floaters.get_mut(*e) {
                node.left = Val::Px(item.x); node.top = Val::Px(y);
                vis.set_if_neq(Visibility::Inherited);
            }
        }
    }
    let root = if let Some(e) = *log_root { e } else if let Ok((e, _, _)) = roots.single() { e } else {
        let e = cmd.spawn((CombatLogRoot, Node { position_type: PositionType::Absolute, right: Val::Px(8.), bottom: Val::Px(72.), flex_direction: FlexDirection::Column, ..default() }, UiTargetCamera(ui_cam), Visibility::Hidden)).id();
        *log_root = Some(e); e
    };
    let Ok((_, mut vis, kids)) = roots.get_mut(root) else { return; };
    if !s.combat_log_on || log.rows.is_empty() { *vis = Visibility::Hidden; rendered.visible = false; rendered.rows.clear(); return; }
    *vis = Visibility::Visible;
    if rendered.visible && rendered.rows == log.rows { return; }
    rendered.rows.clone_from(&log.rows);
    rendered.visible = true;
    for c in kids.iter() { cmd.entity(c).despawn(); }
    for row in &log.rows { cmd.entity(root).with_child((Text::new(row.clone()), TextFont { font_size: FontSize::Px(font_px), ..default() }, TextColor(color))); }
}

fn combat_text_hive_log_anchor(
    settings: Option<Res<LocalSettingsState>>, presence: Option<Res<SoftPresence>>,
    world: Query<(&Camera, &GlobalTransform), (With<Camera3d>, Without<LivedUiCamera>)>, win: Query<&Window, With<PrimaryWindow>>,
    ui_scale: Option<Res<UiScale>>,
    mut log_nodes: Query<&mut Node, With<CombatLogRoot>>,
) {
    let Some(settings) = settings else { return; };
    if settings.inner.combat_layout != "hive" { return; }
    let Ok(window) = win.single() else { return };
    let eff = crate::hud_scale::sanitized_ui_scale(ui_scale.as_deref());
    let h = crate::hud_scale::window_px_to_ui_px(window.resolution.height(), eff);
    let hive_r = hive_radius_px(h);
    let Ok((cam, gt)) = world.single() else { return };
    let char_vp = presence.and_then(|p| cam.world_to_viewport(gt, p.render_position(0.0)).ok().map(|vp| {
        let u = crate::hud_scale::window_vec2_to_ui(vp, eff);
        Vec2::new(u.x, h - u.y)
    }));
    let Some(center) = char_vp else { return };
    for mut node in &mut log_nodes {
        let anchor = hive_clamp_screen(center, center + Vec2::new(0.0, hive_r * 0.4), hive_r);
        node.right = Val::Auto;
        node.left = Val::Px(anchor.x);
        node.bottom = Val::Px(h - anchor.y);
    }
}

pub struct CombatTextPlugin;
impl Plugin for CombatTextPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CombatTextQueue>().init_resource::<CombatTextLog>().init_resource::<CombatTextFloaters>()
            .init_resource::<CombatLogRendered>()
            .add_systems(PostUpdate, (combat_text_post, combat_text_hive_log_anchor).chain());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat_core::HIT;
    use crate::combat_core::{self, CombatState, fire_cue};
    use crate::droid::{DroidState, DROID_HIT, DROID_SHOT_SECS};
    use crate::difficulty::{enemy_hit, DifficultyTier};

    /// COMBAT-TEXT-FLAKE-1 — every test that pushes to or takes from the test-only `PENDING` holds the crate test lock
    /// for its whole body and starts from an empty `PENDING`, so parallel tests can't add or steal each other's events.
    fn pending_lock() -> crate::test_env::UserDirEnvGuard {
        let guard = crate::test_env::lock();
        if let Ok(mut p) = PENDING.lock() { p.clear(); }
        guard
    }

    #[test] fn combat_text_acceptance_t1_defaults() {
        let s = LocalSettings::default();
        assert!(s.combat_floating_on && !s.combat_log_on && !s.combat_tip_shown);
    }
    #[test] fn combat_text_acceptance_t2_visibility_toggles() {
        let ev = CombatTextEvent { kind: CombatTextKind::Dealt, amount: HIT, at: Vec3::ZERO, name: PREDATOR_NAME };
        let (mut log, mut float, mut s) = (CombatTextLog::default(), CombatTextFloaters::default(), LocalSettings::default());
        s.combat_show_dealt = false; apply_event(ev, &s, &mut log, &mut float); assert!(log.rows.is_empty() && float.active.is_empty());
        s.combat_show_dealt = true; s.combat_log_on = true; s.combat_floating_on = false; apply_event(ev, &s, &mut log, &mut float); assert_eq!(log.rows.len(), 1); assert!(float.active.is_empty());
    }
    #[test] fn combat_text_acceptance_t4_sanctuary_miss_apply() {
        let (mut q, c) = (CombatTextQueue::default(), CombatState::default());
        hook_player_strike(&mut q, PlaceId::Sanctuary, 0, 0, false, Vec3::ONE);
        assert!(fire_cue(PlaceId::Sanctuary, &c, false, 0).is_none());
        let (mut log, mut float, mut s) = (CombatTextLog::default(), CombatTextFloaters::default(), LocalSettings::default());
        s.combat_show_missed = true; s.combat_floating_on = true; s.combat_log_on = true;
        for ev in q.events.drain(..) { apply_event(ev, &s, &mut log, &mut float); }
        assert_eq!(float.active.len(), 1); assert_eq!(log.rows.len(), 1);
    }
    #[test] fn combat_text_acceptance_t5_droid_shot_unbroken() {
        let (mut d, mut p) = (DroidState::default(), 0u32); d.shot_timer = DROID_SHOT_SECS; let b = p;
        crate::droid::shot_step(&mut d, &mut p, 0.0, true, true, true, DifficultyTier::Unbroken);
        let mut q = CombatTextQueue::default();
        hook_lunge_after(&mut q, b, p, 1, true, Vec3::ZERO, DROID_NAME);
        assert_eq!(q.events[0].amount, enemy_hit(DifficultyTier::Unbroken, DROID_HIT));
    }
    #[test] fn combat_text_acceptance_t6_tip_reload_and_droid_name() {
        let _guard = pending_lock();
        let mut locked = LocalSettings::from_json(r#"{"schema":"powrush_settings_v1","combat_tip_shown":true}"#).unwrap();
        let mut q = CombatTextQueue::default(); assert!(!hook_combat_tip(&mut locked, Vec3::ZERO, DROID_NAME));
        let mut fresh = LocalSettings::default();
        assert!(hook_combat_tip(&mut fresh, Vec3::ZERO, DROID_NAME));
        pending_push(CombatTextEvent { kind: CombatTextKind::Tip, amount: 0, at: Vec3::ZERO, name: DROID_NAME });
        take_pending(&mut q);
        assert_eq!(q.events[0].name, DROID_NAME);
    }
    #[test] fn combat_text_h1_hook_queue_drains() {
        let (mut q, mut log, mut float) = (CombatTextQueue::default(), CombatTextLog::default(), CombatTextFloaters::default());
        hook_player_strike(&mut q, PlaceId::Heartwood, 0, HIT, true, Vec3::Y);
        for ev in q.events.drain(..) { apply_event(ev, &LocalSettings::default(), &mut log, &mut float); }
        assert!(log.rows.is_empty() && float.active.len() == 1);
    }
    #[test] fn combat_text_acceptance_t4_lunge_dodge_miss() {
        let mut c = CombatState::default(); c.lunge_timer = LUNGE_SECS; let b = c.player_taken;
        combat_core::predator_tick(&mut c, 0.0, true, false, DifficultyTier::Sheltered);
        let mut q = CombatTextQueue::default();
        hook_lunge_after(&mut q, b, c.player_taken, 1, false, Vec3::ZERO, PREDATOR_NAME);
        assert_eq!(q.events[0].kind, CombatTextKind::EnemyMissed);
    }
    #[test] fn combat_text_pending_cross_thread() {
        let _guard = pending_lock();
        let ev = ev(CombatTextKind::Dealt, 1, Vec3::ZERO, PREDATOR_NAME);
        std::thread::spawn(move || pending_push(ev)).join().unwrap();
        let mut q = CombatTextQueue::default();
        take_pending(&mut q);
        assert_eq!(q.events.len(), 1);
    }
    #[test] fn combat_text_cmd_queue_before_post_drain() {
        let _guard = pending_lock();
        let mut app = App::new();
        app.init_resource::<CombatTextQueue>();
        app.add_systems(Update, |mut cmd: Commands| {
            hook_after_fire(&mut cmd, PlaceId::Heartwood, 0, HIT, true, Vec3::ZERO);
        });
        app.add_systems(PostUpdate, |mut q: ResMut<CombatTextQueue>| take_pending(&mut q));
        app.update();
        assert_eq!(app.world().resource::<CombatTextQueue>().events.len(), 1);
    }
    /// FFS1-F1 — floats take the lowest free lane at or above their kind's lane; a full set stacks on the top lane.
    #[test]
    fn ffs1_f1_free_lane() {
        assert_eq!(free_lane(&[], 0), 0);
        assert_eq!(free_lane(&[0], 0), 1);
        assert_eq!(free_lane(&[1], 0), 0);
        assert_eq!(free_lane(&[0, 2], 0), 1);
        assert_eq!(free_lane(&[0, 1, 2], 0), 3);
        assert_eq!(free_lane(&[], 2), 2, "a Counter starts two lanes up");
        assert_eq!(free_lane(&[1], 1), 2, "a +XP over a held lane 1 goes up");
        assert_eq!(free_lane(&[0], 1), 1);
        assert_eq!(free_lane(&[0, 1, 2, 3, 4, 5], 0), FLOAT_LANES - 1);
        assert_eq!(free_lane(&[], 9), FLOAT_LANES - 1, "a lift past the top clamps");
    }

    /// FFS1-F2 — a Hit and a Took from the same frame spawn on different lanes, hidden until a world camera places them
    /// (no top-left flash), and the lane lift puts them at least one font apart on screen.
    #[test]
    fn ffs1_f2_same_frame_floats_take_separate_lanes_and_spawn_hidden() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<CombatTextQueue>().init_resource::<CombatTextLog>().init_resource::<CombatTextFloaters>().init_resource::<CombatLogRendered>()
            .add_systems(Update, combat_text_post);
        crate::test_env::single_thread(&mut app);
        let inner = LocalSettings { combat_floating_on: true, combat_show_dealt: true, combat_show_taken: true, combat_log_on: false, ..LocalSettings::peace_defaults() };
        app.insert_resource(LocalSettingsState { inner: inner.clone(), dirty: false });
        app.world_mut().spawn(LivedUiCamera);
        app.world_mut().resource_mut::<CombatTextQueue>().events.extend([
            ev(CombatTextKind::Dealt, HIT, Vec3::ZERO, "Prowler"),
            ev(CombatTextKind::Taken, 15, Vec3::ZERO, "Prowler"),
        ]);
        app.update();
        let mut q = app.world_mut().query::<(&CombatFloater, &Visibility, &Text)>();
        let mut rows: Vec<(u8, Visibility, String)> = q.iter(app.world()).map(|(f, v, t)| (f.lane, *v, t.0.clone())).collect();
        rows.sort_by_key(|r| r.0);
        assert_eq!(rows, [(0, Visibility::Hidden, "Hit Prowler 8".to_string()), (1, Visibility::Hidden, "Took 15".to_string())]);
        let font = combat_text_font_px(&inner);
        let gap = float_screen_y(300.0, 0.0) - float_screen_y(300.0, f32::from(rows[1].0) * font * LANE_FONTS);
        assert!(gap >= font, "one font apart on screen: {gap}");
        // Next frame, with both still alive: a +XP (kind lane 1, held) takes lane 2 and a Miss takes lane 3.
        app.world_mut().resource_mut::<CombatTextQueue>().events.extend([ev(CombatTextKind::Xp, 10, Vec3::ZERO, "Prowler"), ev(CombatTextKind::Missed, 0, Vec3::ZERO, "Prowler")]);
        app.update();
        let mut lanes: Vec<(u8, String)> = app.world_mut().query::<(&CombatFloater, &Text)>().iter(app.world()).map(|(f, t)| (f.lane, t.0.clone())).collect();
        lanes.sort();
        assert_eq!(lanes.iter().map(|l| l.0).collect::<Vec<_>>(), [0, 1, 2, 3], "{lanes:?}");
        assert_eq!(lanes[2].1, "+10 XP");
    }

    /// FFS1-F4 — a float that would cross the foe plate moves above it, keeping its lift; one clear of it, or with no plate, stays put.
    #[test]
    fn ffs1_f4_floats_stay_clear_of_the_foe_plate() {
        let plate = Some(Rect::from_corners(Vec2::new(500.0, 300.0), Vec2::new(644.0, 350.0)));
        let at = Vec2::new(560.0, 320.0);
        assert_eq!(clear_of_plate(at, 80.0, 12.0, 0.0, None), at, "no plate");
        assert_eq!(clear_of_plate(at, 80.0, 12.0, 0.0, plate), Vec2::new(560.0, 300.0 - 15.0), "lane 0 sits right above the plate");
        assert_eq!(clear_of_plate(at, 80.0, 12.0, 15.0, plate), Vec2::new(560.0, 270.0), "lane 1 keeps one lane more");
        assert_eq!(clear_of_plate(Vec2::new(700.0, 320.0), 80.0, 12.0, 0.0, plate), Vec2::new(700.0, 320.0), "beside the plate: no move");
        assert_eq!(clear_of_plate(Vec2::new(560.0, 200.0), 80.0, 12.0, 0.0, plate), Vec2::new(560.0, 200.0), "above the plate: no move");
        assert_eq!(clear_of_plate(Vec2::new(420.0, 320.0), 79.0, 12.0, 0.0, plate), Vec2::new(420.0, 320.0), "ends just left of it");
        assert_eq!(clear_of_plate(Vec2::new(420.0, 320.0), 81.0, 12.0, 0.0, plate).y, 285.0, "crosses its left edge");
    }

    /// FFS1-F5 — a float's kind lift is its lowest lane on the real spawn path: a lone +XP starts on lane 1, a lone Counter on lane 2.
    #[test]
    fn ffs1_f5_a_lone_xp_or_counter_float_keeps_its_kind_lane() {
        for (kind, want) in [(CombatTextKind::Xp, 1u8), (CombatTextKind::Counter, 2), (CombatTextKind::Dealt, 0)] {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .init_resource::<CombatTextQueue>().init_resource::<CombatTextLog>().init_resource::<CombatTextFloaters>().init_resource::<CombatLogRendered>()
                .add_systems(Update, combat_text_post);
            crate::test_env::single_thread(&mut app);
            let inner = LocalSettings { combat_floating_on: true, combat_show_dealt: true, combat_log_on: false, ..LocalSettings::peace_defaults() };
            app.insert_resource(LocalSettingsState { inner, dirty: false });
            app.world_mut().spawn(LivedUiCamera);
            app.world_mut().resource_mut::<CombatTextQueue>().events.push(ev(kind, 10, Vec3::ZERO, "Prowler"));
            app.update();
            let lanes: Vec<u8> = app.world_mut().query::<&CombatFloater>().iter(app.world()).map(|f| f.lane).collect();
            assert_eq!(lanes, [want], "{kind:?}");
        }
    }

    fn item(until: f64, lane: u8, x: f32, y: f32) -> RowItem { RowItem { until, lane, x, w: 60.0, y } }

    /// FFS1-F6 — the row separator: an older float keeps its place, a newer one that lands in its row moves up above it, floats that do
    /// not overlap sideways never move, and the same-frame order is by lane.
    #[test]
    fn ffs1_f6_separate_rows_moves_only_the_newer_overlapping_float_up() {
        let row = 15.0;
        assert_eq!(separate_rows(&[], row, None), Vec::<f32>::new());
        assert_eq!(separate_rows(&[item(2.0, 0, 100.0, 300.0), item(2.6, 1, 110.0, 305.0)], row, None), [300.0, 285.0], "newer lands 5 px below the older: above it");
        assert_eq!(separate_rows(&[item(2.0, 0, 100.0, 300.0), item(2.6, 1, 110.0, 290.0)], row, None), [300.0, 285.0], "newer lands 10 px above the older: still pushed a full row up");
        assert_eq!(separate_rows(&[item(2.6, 1, 110.0, 305.0), item(2.0, 0, 100.0, 300.0)], row, None), [285.0, 300.0], "input order does not matter");
        assert_eq!(separate_rows(&[item(2.0, 0, 100.0, 300.0), item(2.6, 1, 110.0, 285.0)], row, None), [300.0, 285.0], "exactly a row apart: no move");
        assert_eq!(separate_rows(&[item(2.0, 0, 100.0, 300.0), item(2.6, 1, 160.0, 300.0)], row, None), [300.0, 300.0], "edge to edge sideways: no move");
        assert_eq!(separate_rows(&[item(2.0, 0, 100.0, 300.0), item(2.6, 1, 159.0, 300.0)], row, None), [300.0, 285.0], "one px of overlap sideways: moved");
        assert_eq!(separate_rows(&[item(2.0, 3, 100.0, 300.0), item(2.0, 1, 100.0, 300.0)], row, None), [285.0, 300.0], "the same frame: the lower lane keeps its place");
        assert_eq!(separate_rows(&[item(2.0, 3, 100.0, 300.0), item(2.6, 1, 100.0, 300.0)], row, None), [300.0, 285.0], "an older float keeps its place even on a higher lane");
        assert_eq!(separate_rows(&[item(2.0, 0, 100.0, 300.0), item(2.6, 1, 30.0, 300.0)], row, None), [300.0, 300.0], "a newer float wholly to the left: no move");
        assert_eq!(separate_rows(&[item(2.0, 0, 100.0, 300.0), item(2.6, 1, 41.0, 300.0)], row, None), [300.0, 285.0], "a newer float one px into the older one from the left: moved");
        // Three floats from different times, each landing in the row of one already placed: a chain of pushes.
        assert_eq!(separate_rows(&[item(2.0, 0, 100.0, 300.0), item(2.3, 1, 100.0, 290.0), item(2.6, 2, 100.0, 280.0)], row, None), [300.0, 285.0, 270.0]);
        // The plate: a float stacked under it would be pushed up into it (285..300 crosses 280..295), so it goes above the plate instead.
        let plate = Some(Rect::new(90.0, 280.0, 170.0, 295.0));
        assert_eq!(separate_rows(&[item(2.0, 0, 100.0, 300.0), item(2.6, 1, 110.0, 300.0)], row, plate), [300.0, 265.0], "a push never lands a float in the plate");
        assert_eq!(separate_rows(&[item(2.0, 0, 100.0, 300.0), item(2.6, 1, 110.0, 300.0)], row, Some(Rect::new(90.0, 250.0, 170.0, 265.0))), [300.0, 285.0], "a plate the push does not reach changes nothing");
        assert_eq!(separate_rows(&[item(2.0, 0, 100.0, 300.0), item(2.6, 1, 110.0, 300.0)], row, Some(Rect::new(171.0, 280.0, 240.0, 295.0))), [300.0, 285.0], "a plate off to the side changes nothing");
    }

    /// FFS1-F7 — whatever the spawn times, lanes, positions and count, no two floats that overlap sideways end within a row of each other,
    /// the oldest float never moves, and a float only ever moves up.
    #[test]
    fn ffs1_f7_separate_rows_leaves_no_shared_row_for_any_mix() {
        let mut seed = 0x9E37_79B9_u32;
        let mut next = move || { seed ^= seed << 13; seed ^= seed >> 17; seed ^= seed << 5; (seed % 1000) as f32 / 1000.0 };
        for round in 0..200 {
            let n = 2 + (round % 9) as usize;
            let items: Vec<RowItem> = (0..n).map(|_| RowItem { until: f64::from((next() * 6.0).floor()) * 0.3, lane: (next() * 6.0) as u8, x: next() * 200.0, w: 20.0 + next() * 60.0, y: 200.0 + next() * 60.0 }).collect();
            let plate = (round % 2 == 1).then(|| Rect::new(40.0 + next() * 100.0, 170.0 + next() * 60.0, 120.0 + next() * 120.0, 182.0 + next() * 60.0));
            let ys = separate_rows(&items, 15.0, plate);
            for i in 0..n {
                assert!(ys[i] <= items[i].y, "round {round}: float {i} only moves up");
                if let Some(p) = plate { assert!(ys[i] == items[i].y || !row_in_plate(items[i].x, items[i].w, ys[i], 15.0, p), "round {round}: moved float {i} lands in the plate"); }
                for j in 0..i {
                    let sideways = items[i].x < items[j].x + items[j].w && items[j].x < items[i].x + items[i].w;
                    assert!(!sideways || (ys[i] - ys[j]).abs() >= 15.0 - 1e-3, "round {round}: floats {i} and {j} share a row: {} vs {}", ys[i], ys[j]);
                }
            }
            for i in 0..n {
                let alone = (0..n).all(|j| j == i || !(items[i].x < items[j].x + items[j].w && items[j].x < items[i].x + items[i].w));
                assert!(!alone || plate.is_some() || ys[i] == items[i].y, "round {round}: float {i} overlaps nobody sideways and stays put");
            }
            let oldest = (0..n).min_by(|&a, &b| items[a].until.total_cmp(&items[b].until).then(items[a].lane.cmp(&items[b].lane)).then(a.cmp(&b))).unwrap();
            if plate.is_none() { assert_eq!(ys[oldest], items[oldest].y, "round {round}: the oldest float keeps its place"); }
        }
    }

    /// FFS1-F8 — the real system with a real world camera: the strike floats ("Hit Prowler 8", "+10 XP") spawn first, then "Took 15" lands
    /// 0.6 s later at an anchor beside the foe's, at a sweep of heights. On every frame of their lives, no two visible floats that overlap
    /// sideways sit within a row of each other, and "Took 15" and "+10 XP" are on screen together.
    #[test]
    fn ffs1_f8_floats_of_different_ages_never_share_a_row_on_screen() {
        use bevy::camera::{ComputedCameraValues, RenderTargetInfo};
        let inner = LocalSettings { combat_floating_on: true, combat_show_dealt: true, combat_show_taken: true, combat_log_on: false, ..LocalSettings::peace_defaults() };
        let font = combat_text_font_px(&inner);
        for step in 0..30 {
            let dy = step as f32 * 0.04;
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .init_resource::<CombatTextQueue>().init_resource::<CombatTextLog>().init_resource::<CombatTextFloaters>().init_resource::<CombatLogRendered>()
                .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(100)))
                .add_systems(Update, combat_text_post);
            crate::test_env::single_thread(&mut app);
            app.insert_resource(LocalSettingsState { inner: inner.clone(), dirty: false });
            app.world_mut().spawn(LivedUiCamera);
            app.world_mut().spawn((Window::default(), PrimaryWindow));
            app.world_mut().spawn((
                Camera3d::default(), GlobalTransform::default(),
                Camera { computed: ComputedCameraValues { target_info: Some(RenderTargetInfo { physical_size: UVec2::new(1280, 720), scale_factor: 1.0 }), clip_from_view: Mat4::perspective_infinite_reverse_rh(1.0, 1280.0 / 720.0, 0.1), ..default() }, ..default() },
            ));
            let foe = Vec3::new(0.0, -0.6, -6.0);
            let player = Vec3::new(0.2, -0.6 + dy, -5.6);
            app.update();
            app.world_mut().resource_mut::<CombatTextQueue>().events.extend([ev(CombatTextKind::Dealt, HIT, foe, "Prowler"), ev(CombatTextKind::Xp, 10, foe, "Prowler")]);
            let mut together = 0;
            for frame in 0..22 {
                if frame == 6 { app.world_mut().resource_mut::<CombatTextQueue>().events.push(ev(CombatTextKind::Taken, 15, player, "Prowler")); }
                app.update();
                let mut q = app.world_mut().query::<(&Text, &Node, &Visibility)>();
                let shown: Vec<(String, f32, f32, f32)> = q.iter(app.world()).filter(|(t, _, v)| **v != Visibility::Hidden && !t.0.is_empty()).filter_map(|(t, n, _)| match (n.left, n.top) { (Val::Px(l), Val::Px(top)) => Some((t.0.clone(), l, top, t.0.chars().count() as f32 * font * 0.6)), _ => None }).collect();
                for (i, a) in shown.iter().enumerate() {
                    for b in &shown[..i] {
                        let sideways = a.1 < b.1 + b.3 && b.1 < a.1 + a.3;
                        assert!(!sideways || (a.2 - b.2).abs() >= font * LANE_FONTS - 1e-3, "dy {dy} frame {frame}: {:?} and {:?} share a row", a, b);
                    }
                }
                if shown.iter().any(|s| s.0 == "Took 15") && shown.iter().any(|s| s.0 == "+10 XP") { together += 1; }
            }
            assert!(together >= 3, "dy {dy}: Took 15 and +10 XP were on screen together only {together} frames");
        }
    }

    /// FFS1-F9 — the real system with the foe plate on screen: two floats of different ages at one anchor share a row, so the newer is
    /// pushed up, and the plate sits exactly where that push would land it. It must go above the plate instead, clear of both.
    #[test]
    fn ffs1_f9_a_pushed_float_never_lands_in_the_foe_plate() {
        use bevy::camera::{ComputedCameraValues, RenderTargetInfo};
        let inner = LocalSettings { combat_floating_on: true, combat_show_dealt: true, combat_show_taken: true, combat_log_on: false, ..LocalSettings::peace_defaults() };
        let font = combat_text_font_px(&inner);
        let row = font * LANE_FONTS;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<CombatTextQueue>().init_resource::<CombatTextLog>().init_resource::<CombatTextFloaters>().init_resource::<CombatLogRendered>()
            .add_systems(Update, combat_text_post);
        crate::test_env::single_thread(&mut app);
        app.insert_resource(LocalSettingsState { inner: inner.clone(), dirty: false });
        app.world_mut().spawn(LivedUiCamera);
        app.world_mut().spawn((Window::default(), PrimaryWindow));
        let cam = Camera { computed: ComputedCameraValues { target_info: Some(RenderTargetInfo { physical_size: UVec2::new(1280, 720), scale_factor: 1.0 }), clip_from_view: Mat4::perspective_infinite_reverse_rh(1.0, 1280.0 / 720.0, 0.1), ..default() }, ..default() };
        let anchor = Vec3::new(0.0, -0.6, -6.0);
        let vp = cam.world_to_viewport(&GlobalTransform::default(), anchor + Vec3::Y * HERO_FLOAT_LIFT_M).expect("anchor in view");
        app.world_mut().spawn((Camera3d::default(), GlobalTransform::default(), cam));
        let w = "Took 15".chars().count() as f32 * font * 0.6;
        // The plate covers the row just above the older float (where the push would put the newer one), and not the floats' own row.
        let x0 = float_x(FloatSide::Hero, vp.x, w);
        let plate = Rect::new(x0 - 10.0, vp.y - row - 2.0, x0 + w + 10.0, vp.y - 4.0);
        app.insert_resource(crate::foe_plate::FoePlateRect(Some(plate)));
        for (text, until) in [("Took 15", 10.0), ("Took 12", 11.0)] {
            app.world_mut().spawn((CombatFloater { anchor, until, lift_px: 0.0, lane: 0, side: FloatSide::Hero }, Visibility::Hidden, Node { position_type: PositionType::Absolute, ..default() }, Text::new(text)));
        }
        app.update();
        let mut q = app.world_mut().query::<(&Text, &Node, &Visibility)>();
        let shown: Vec<(String, f32, f32)> = q.iter(app.world()).filter(|(t, _, v)| **v != Visibility::Hidden && t.0.starts_with("Took")).filter_map(|(t, n, _)| match (n.left, n.top) { (Val::Px(l), Val::Px(top)) => Some((t.0.clone(), l, top)), _ => None }).collect();
        assert_eq!(shown.len(), 2, "both floats are placed: {shown:?}");
        let older = shown.iter().find(|s| s.0 == "Took 15").unwrap();
        let newer = shown.iter().find(|s| s.0 == "Took 12").unwrap();
        assert!((older.2 - vp.y).abs() < 1e-3, "the older float keeps its spot: {older:?} vs {}", vp.y);
        for f in [older, newer] { assert!(!row_in_plate(f.1, w, f.2, row, plate), "{f:?} lands in the plate {plate:?}"); }
        assert!((newer.2 - (plate.min.y - row)).abs() < 1e-3, "the newer float goes just above the plate: {newer:?}");
        assert!((older.2 - newer.2).abs() >= row - 1e-3, "and keeps its own row");
    }

    /// FFS1-F3 — the float sits at the viewport y (top-left space), not mirrored: a body low on screen gets its float low on screen.
    #[test]
    fn ffs1_f3_floats_are_not_mirrored() {
        let (low, high) = (float_screen_y(600.0, 0.0), float_screen_y(150.0, 0.0));
        assert_eq!((low, high), (600.0, 150.0), "a float sits on its anchor, whatever its age");
        assert_eq!(float_screen_y(600.0, 10.0), 590.0, "a lift moves it up");
    }
    #[test] fn combat_text_acceptance_t9_hive_radius_resolutions() {
        for (height, expect_r) in [(720.0, 158.4), (1080.0, 237.6)] {
            assert!((hive_radius_px(height) - expect_r).abs() < 0.01);
            let clamped = hive_clamp_screen(Vec2::ZERO, Vec2::new(expect_r * 2.0, 0.0), expect_r);
            assert!((clamped.length() - expect_r).abs() < 0.01);
        }
    }
    #[test] fn combat_text_acceptance_size_contrast_mapping() {
        let mut s = LocalSettings::default();
        assert_eq!(combat_text_font_px(&s), COMBAT_TEXT_FONT_NORMAL_PX);
        s.combat_text_size = "large".into();
        s.combat_high_contrast = true;
        assert_eq!(combat_text_font_px(&s), COMBAT_TEXT_FONT_LARGE_PX);
        assert_eq!(combat_text_color(&s), COMBAT_TEXT_CONTRAST_COLOR);
    }
    #[test] fn combat_text_acceptance_log_stable_without_change() {
        let mut a = CombatLogRendered { rows: vec!["x".into()], visible: true };
        let b = a.rows.clone();
        assert!(a.visible && a.rows == b);
        a.rows.push("y".into());
        assert_ne!(a.rows, b);
    }

    #[test]
    fn combat_text_copy_f1_line_for_no_placeholders() {
        let names = [PREDATOR_NAME, DROID_NAME];
        for log in [false, true] {
            for name in names {
                for (kind, amount) in [
                    (CombatTextKind::Dealt, 7u32),
                    (CombatTextKind::Taken, 3),
                    (CombatTextKind::Missed, 0),
                    (CombatTextKind::EnemyMissed, 0),
                    (CombatTextKind::Tip, 0),
                ] {
                    let ev = CombatTextEvent { kind, amount, at: Vec3::ZERO, name };
                    let line = line_for(&ev, log);
                    assert!(!line.contains("[[") && !line.contains("]]"), "{line}");
                    if matches!(kind, CombatTextKind::Dealt | CombatTextKind::Missed | CombatTextKind::EnemyMissed)
                        || (matches!(kind, CombatTextKind::Tip) && !log)
                    {
                        assert!(line.contains(name), "{line}");
                    }
                    if matches!(kind, CombatTextKind::Dealt | CombatTextKind::Taken) {
                        assert!(line.contains(&amount.to_string()), "{line}");
                    }
                }
            }
        }
    }

    #[test]
    fn combat_text_copy_f4_combat_word_budgets() {
        for w in [PLACEHOLDER_DEALT_FLOAT, PLACEHOLDER_TAKEN_FLOAT, PLACEHOLDER_MISSED_FLOAT, PLACEHOLDER_MISSED_LOG] {
            assert!(w.len() <= 8, "{w}");
        }
        let name_len = PREDATOR_NAME.len().max(DROID_NAME.len());
        assert!(PLACEHOLDER_TIP_FLOAT.len() + 1 + name_len <= 40);
        assert!(PLACEHOLDER_TIP_LOG.len() <= 40);
    }

    /// CTF1 (COMBAT-TEXT-FLAKE-1) — the live `combat_text_post` system never reads the test-only `PENDING`, so a test App
    /// running the plugin in parallel can't take another test's event; only the three locked tests above use it.
    #[test]
    fn ctf1_post_system_leaves_test_pending_alone() {
        let _guard = pending_lock();
        pending_push(ev(CombatTextKind::Dealt, 1, Vec3::ZERO, PREDATOR_NAME));
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<CombatTextQueue>().init_resource::<CombatTextLog>().init_resource::<CombatTextFloaters>().init_resource::<CombatLogRendered>()
            .add_systems(Update, combat_text_post);
        crate::test_env::single_thread(&mut app);
        app.update();
        assert!(app.world().resource::<CombatTextQueue>().events.is_empty());
        let mut q = CombatTextQueue::default();
        take_pending(&mut q);
        assert_eq!(q.events.len(), 1, "the post system left the pending event where it was");
        let prod = include_str!("combat_text.rs").split("#[cfg(test)]\nmod tests {").next().unwrap();
        assert_eq!(prod.matches("take_pending(").count(), 1, "only the take_pending definition, no caller outside tests");
    }

    /// HIT-XP-1 HX6 — the +XP float: one font height up (between Hit and Counter), off with the dealt numbers or floats, never a log row.
    #[test]
    fn hx6_the_xp_float_sits_between_hit_and_counter_and_is_optional() {
        assert_eq!(xp_float(11), "+11 XP");
        assert_eq!((float_lift_px("Hit Heartwood Prowler 8", 20.0), float_lift_px(&xp_float(11), 20.0), float_lift_px(crate::combat_core::COUNTER_WORD, 20.0)), (0.0, 20.0, 40.0));
        let e = CombatTextEvent { kind: CombatTextKind::Xp, amount: 11, at: Vec3::ZERO, name: PREDATOR_NAME };
        let on = LocalSettings { combat_show_dealt: true, combat_floating_on: true, combat_log_on: true, ..LocalSettings::peace_defaults() };
        let (mut log, mut fl) = (CombatTextLog::default(), CombatTextFloaters::default());
        apply_event(e, &on, &mut log, &mut fl);
        assert_eq!((log.rows.len(), fl.active.iter().map(|x| x.0.clone()).collect::<Vec<_>>()), (0, vec!["+11 XP".to_string()]));
        for off in [LocalSettings { combat_show_dealt: false, ..on.clone() }, LocalSettings { combat_floating_on: false, ..on.clone() }] {
            let (mut log, mut fl) = (CombatTextLog::default(), CombatTextFloaters::default());
            apply_event(e, &off, &mut log, &mut fl);
            assert!(log.rows.is_empty() && fl.active.is_empty());
        }
    }
    /// CB1-F1 — what you deal reads on the foe's side and what happens to you on the hero's; the table covers every kind.
    #[test]
    fn cb1_f1_side_by_kind() {
        use CombatTextKind::*;
        for k in [Dealt, Missed, Counter] { assert_eq!(side_of(k), FloatSide::Foe, "{k:?}"); }
        for k in [Taken, EnemyMissed, Tip, Xp] { assert_eq!(side_of(k), FloatSide::Hero, "{k:?}"); }
    }

    /// CB1-F2 — the hero column ends a gap left of the hero; the foe column starts a gap right of the plate's half width, so the two
    /// columns never share a side, and a foe float clears the plate's own rect.
    #[test]
    fn cb1_f2_columns_sit_on_opposite_sides() {
        let (hx, fx, w) = (600.0, 640.0, 90.0);
        let hero = float_x(FloatSide::Hero, hx, w);
        let foe = float_x(FloatSide::Foe, fx, w);
        assert_eq!(hero + w + HERO_COLUMN_GAP_PX, hx, "the hero line ends a gap left of the hero");
        assert!(hero + w < hx && foe > fx, "left of the hero, right of the foe");
        assert!(foe >= fx + crate::foe_plate::PLATE_W_PX / 2.0, "right of the plate's right edge");
        assert!(hero + w < foe, "the columns do not touch when hero and foe line up");
    }

    /// CB1-F3 — through the real system: with a foe in the world, its Hit floats anchor on the foe and sit right of it, the Took and +XP
    /// floats anchor on the hero and sit left of it; none anchors at the hero's chest height any more.
    #[test]
    fn cb1_f3_floats_split_by_body_through_the_real_system() {
        use bevy::camera::{ComputedCameraValues, RenderTargetInfo};
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<CombatTextQueue>().init_resource::<CombatTextLog>().init_resource::<CombatTextFloaters>().init_resource::<CombatLogRendered>()
            .add_systems(Update, combat_text_post);
        crate::test_env::single_thread(&mut app);
        let inner = LocalSettings { combat_floating_on: true, combat_show_dealt: true, combat_show_taken: true, combat_log_on: false, ..LocalSettings::peace_defaults() };
        app.insert_resource(LocalSettingsState { inner, dirty: false });
        app.world_mut().spawn(LivedUiCamera);
        app.world_mut().spawn((Window::default(), PrimaryWindow));
        let cam = Camera { computed: ComputedCameraValues { target_info: Some(RenderTargetInfo { physical_size: UVec2::new(1280, 720), scale_factor: 1.0 }), clip_from_view: bevy::math::proj::perspective_infinite_reverse(1.0, 1280.0 / 720.0, 0.1), ..default() }, ..default() };
        app.world_mut().spawn((Camera3d::default(), GlobalTransform::default(), cam));
        let (hero, foe) = (Vec3::new(0.0, -0.6, -5.0), Vec3::new(1.0, -0.6, -8.0));
        app.world_mut().spawn((crate::combat_core::Predator, GlobalTransform::from_translation(foe)));
        app.world_mut().resource_mut::<CombatTextQueue>().events.extend([
            ev(CombatTextKind::Dealt, HIT, hero, "Prowler"), ev(CombatTextKind::Taken, 15, hero, "Prowler"), ev(CombatTextKind::Xp, 10, hero, "Prowler"),
        ]);
        app.update();
        app.update(); // the floats spawn hidden in the first frame and are placed in the next
        let mut q = app.world_mut().query::<(&CombatFloater, &Text, &Node)>();
        let rows: Vec<(FloatSide, Vec3, String, f32)> = q.iter(app.world()).map(|(f, t, n)| (f.side, f.anchor, t.0.clone(), if let Val::Px(l) = n.left { l } else { f32::NAN })).collect();
        let tops: Vec<(FloatSide, u8, f32)> = q.iter(app.world()).map(|(f, _, n)| (f.side, f.lane, if let Val::Px(t) = n.top { t } else { f32::NAN })).collect();
        assert_eq!(rows.len(), 3, "{rows:?}");
        let (foe_row, hero_rows): (Vec<_>, Vec<_>) = rows.iter().partition(|r| r.0 == FloatSide::Foe);
        assert_eq!((foe_row.len(), hero_rows.len()), (1, 2), "{rows:?}");
        assert_eq!(foe_row[0].1, foe, "the Hit float anchors on the foe");
        assert!(hero_rows.iter().all(|r| r.1 == hero), "Took and +XP anchor on the hero");
        let vp = |p: Vec3| Camera { computed: ComputedCameraValues { target_info: Some(RenderTargetInfo { physical_size: UVec2::new(1280, 720), scale_factor: 1.0 }), clip_from_view: bevy::math::proj::perspective_infinite_reverse(1.0, 1280.0 / 720.0, 0.1), ..default() }, ..default() }.world_to_viewport(&GlobalTransform::default(), p).unwrap();
        let (hx, fx) = (vp(hero + Vec3::Y * HERO_FLOAT_LIFT_M).x, vp(foe).x);
        assert!(foe_row[0].3 > fx, "the Hit float sits right of the foe: {} vs {fx}", foe_row[0].3);
        assert!(hero_rows.iter().all(|r| r.3 + r.2.chars().count() as f32 * 12.0 * 0.6 <= hx), "Took and +XP end left of the hero: {hero_rows:?} vs {hx}");
        // Heights: a hero float rises from the hero's head top and a foe float from the plate height, each by its own lane.
        for (side, lane, top) in tops {
            let at = if side == FloatSide::Hero { hero } else { foe };
            let want = vp(at + Vec3::Y * float_lift_m(side)).y - f32::from(lane) * 12.0 * LANE_FONTS;
            assert!((top - want).abs() < 1e-2, "{side:?} lane {lane}: top {top} vs {want}");
            assert_eq!(float_lift_m(FloatSide::Hero), HERO_FLOAT_LIFT_M);
        }
        assert!(float_lift_m(FloatSide::Hero) > 0.9 && float_lift_m(FloatSide::Foe) == crate::foe_plate::PLATE_LIFT && float_lift_m(FloatSide::Hero) != float_lift_m(FloatSide::Foe));
    }


    #[test]
    fn combat_text_stays_on_target_and_keeps_relative_size_under_ui_scale() {
        // Placement the runtime writes to node.left/node.top: float_x / float_screen_y on the UI-space anchor.
        let place = |vp_win: Vec2, side: FloatSide, lane: u8, font_px: f32, scale: f32| {
            let vp = crate::hud_scale::window_vec2_to_ui(vp_win, scale);
            let width = 6.0 * font_px * 0.6;
            let lift = f32::from(lane) * font_px * LANE_FONTS;
            Vec2::new(float_x(side, vp.x, width), float_screen_y(vp.y, lift))
        };
        let vp_win = Vec2::new(960.0, 540.0);
        let mut s_small = shared::local_settings::LocalSettings::default();
        s_small.combat_text_size = "small".into();
        let mut s_large = shared::local_settings::LocalSettings::default();
        s_large.combat_text_size = "large".into();
        let base_ratio = combat_text_font_px(&s_large) / combat_text_font_px(&s_small);
        for side in [FloatSide::Hero, FloatSide::Foe] {
            let font_px = combat_text_font_px(&s_small);
            let at_one = place(vp_win, side, 1, font_px, 1.0);
            let off_one = at_one - vp_win;
            for scale in [0.7_f32, 2.0] {
                let at = place(vp_win, side, 1, font_px, scale);
                // Drawn on screen at at * scale. The target anchor lands on the same window spot as at UiScale 1,
                // and the column gap and lane lift, which are UI px, scale with it, so the float stays beside its body.
                let drawn = at * scale;
                let anchor_drawn = crate::hud_scale::window_vec2_to_ui(vp_win, scale) * scale;
                assert!((anchor_drawn - vp_win).length() < 1e-3, "{side:?} anchor drift at {scale}");
                let off = drawn - anchor_drawn;
                assert!((off - off_one * scale).length() < 1e-3, "{side:?} placement drift at {scale}: {off:?} vs {:?}", off_one * scale);
                // The float keeps its side of the body.
                if side == FloatSide::Hero { assert!(off.x < 0.0); } else { assert!(off.x > 0.0); }
                assert!(off.y < 0.0, "lane lift moves the float up");
            }
        }
        for scale in [0.7_f32, 2.0] {
            let scaled_ratio = (combat_text_font_px(&s_large) * scale) / (combat_text_font_px(&s_small) * scale);
            assert!((scaled_ratio - base_ratio).abs() < 1e-5);
        }
    }
}
