//! FIND-PICKUP-1 — the find gem's world label, the way an Oblivion or WoW pickup reads: the find's own name floats over the gem, and in
//! reach a second line says the key and the verb ("E Take"). It is the foe plate's pattern (foe_plate.rs): a UI node anchored to a world
//! point through the world camera, so it is not a HUD card (UI-DOCTRINE-1 keeps its <=3 HUD card budget). No new noun: the name is the
//! find's own (NamedFind::name), the same one the "Found {name}" line and the satchel use. E takes the gem in fight_end.rs.
//! HUNT-SKIN-1: the same label floats over a WorldMark (a fallen Prowler's body, "Hold E Skin"; a Sentry's scrap, "E Take"). A find
//! gem in name range comes first, because the gem owns E first.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::ui::UiTargetCamera;
use shared::hex_travel::PlaceId;

use crate::fight_end::{e_goes_to_gem, LootDrop, DROP_GROW, DROP_RADIUS, TAKE_REACH};
use crate::foe_plate::{clear_of_hero, hero_rect, NAME_RANGE};
use crate::hex_travel::HexTravelState;
use crate::human_presence::SoftPresence;
use crate::local_settings::LocalSettingsState;
use crate::mercy_harvest_nodes::NearbyMercyNode;
use crate::ui_above_world::LivedUiCamera;

/// The verb on the second line, after the Use key ("E Take": 2 words, 6 characters; UI-DOCTRINE-1: <=6 words, <=44 characters).
pub const TAKE_WORD: &str = "Take";
pub const NAME_PX: f32 = 18.0;
pub const TAKE_PX: f32 = 15.0;
/// The label column's width: wide enough for the longest find name (24 characters) at its size.
pub const LABEL_W_PX: f32 = 260.0;
/// The label's on-screen height: the name and the take line.
pub const LABEL_H_PX: f32 = (NAME_PX + TAKE_PX) * 1.6;
/// Metres above the gem's centre that the label's bottom sits (just over the gem's top).
pub const LABEL_LIFT: f32 = DROP_RADIUS * 1.4 + 0.3;
const NAME_COLOR: Color = Color::srgb(1.0, 0.86, 0.42);
const BACK: Color = Color::srgba(0.05, 0.03, 0.08, 0.85);

/// "E Take" with the player's Use key.
pub fn take_line(key: &str) -> String { format!("{key} {TAKE_WORD}") }
/// HUNT-SKIN-1 — the verb for a body ("Hold E Skin": 3 words, 11 characters).
pub const SKIN_WORD: &str = "Skin";
pub fn skin_line(key: &str) -> String { format!("Hold {key} {SKIN_WORD}") }
/// ORE-VEIN-1 — the verb for an ore vein ("Hold E Mine": 3 words, 11 characters).
pub const MINE_WORD: &str = "Mine";
pub fn mine_line(key: &str) -> String { format!("Hold {key} {MINE_WORD}") }
/// FORGE-1 — the verb for the Sanctuary Forge ("E Forge": 2 words, 7 characters).
pub const FORGE_WORD: &str = "Forge";
pub fn forge_line(key: &str) -> String { format!("{key} {FORGE_WORD}") }
/// SANCTUARY-GUIDE-SYNC-1: Forge world prompt appends "V Worker Droids" while the Mining Droid
/// is not yet owned, so first-time players standing at the Forge discover the panel naturally.
pub fn forge_world_line(key: &str, droid_owned: bool) -> String {
    if droid_owned {
        forge_line(key)
    } else {
        format!("{key} {FORGE_WORD} · V Worker Droids")
    }
}
/// QUEST-SANCTUARY-1 — the verb for a quest-giver NPC ("E Talk": 2 words, 6 characters).
pub const TALK_WORD: &str = "Talk";
pub fn talk_line(key: &str) -> String { format!("{key} {TALK_WORD}") }

/// HUNT-SKIN-1 — what a marked object asks of E.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// ORE-VEIN-1: an ore vein asks for the held Mine.
pub enum MarkVerb { Take, Skin, Mine, Forge, Talk }
/// HUNT-SKIN-1 — a world object that floats this label: its plain name, and its verb line while E is its own (claimed, written by
/// hunt_skin.rs each frame). lift: metres above the object's centre.
#[derive(Component, Debug, Clone)]
pub struct WorldMark { pub place: PlaceId, pub age: f32, pub name: &'static str, pub verb: MarkVerb, pub lift: f32, pub claimed: bool }
/// The verb line for a mark with the player's Use key.
pub fn mark_line(verb: MarkVerb, key: &str) -> String { match verb { MarkVerb::Take => take_line(key), MarkVerb::Skin => skin_line(key), MarkVerb::Mine => mine_line(key), MarkVerb::Forge => forge_line(key), MarkVerb::Talk => talk_line(key) } }

/// What the label shows this frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LabelShow {
    pub name: bool,
    pub take: bool,
}

/// dist: ground distance from the player to the gem; age: the gem's age; glow_in_reach: E belongs to a glow. The name shows from NAME_RANGE once
/// the gem has grown in; "E Take" only where E really takes it (within TAKE_REACH with no glow in reach).
pub fn label_show(dist: f32, age: f32, glow_in_reach: bool) -> LabelShow {
    if age < DROP_GROW || dist > NAME_RANGE { return LabelShow::default(); }
    LabelShow { name: true, take: e_goes_to_gem(dist <= TAKE_REACH, glow_in_reach) }
}

#[derive(Component)]
struct FindLabel;
#[derive(Component)]
struct FindLabelName;
#[derive(Component)]
struct FindLabelTake;

type LabelRoot<'w, 's> = Query<'w, 's, (&'static mut Node, &'static mut Visibility), (With<FindLabel>, Without<FindLabelName>, Without<FindLabelTake>)>;
type LabelParts<'w, 's> = ParamSet<'w, 's, (
    Query<'w, 's, (&'static mut Text, &'static mut Visibility), (With<FindLabelName>, Without<FindLabel>)>,
    Query<'w, 's, (&'static mut Text, &'static mut Visibility), (With<FindLabelTake>, Without<FindLabel>)>,
)>;
type WorldCam<'w, 's> = Query<'w, 's, (&'static Camera, &'static GlobalTransform), (With<Camera3d>, Without<LivedUiCamera>)>;

#[derive(SystemParam)]
struct LabelView<'w, 's> {
    drops: Query<'w, 's, (&'static LootDrop, &'static GlobalTransform)>,
    marks: Query<'w, 's, (&'static WorldMark, &'static GlobalTransform)>,
    ui: Query<'w, 's, Entity, With<LivedUiCamera>>,
    world: WorldCam<'w, 's>,
    pads: Query<'w, 's, (), With<Gamepad>>,
}

/// The screens and panels that can hold the keys (title_screen::keys_captured reads the same four).
type KeyCapture<'w> = (Option<Res<'w, crate::title_screen::LaunchDoor>>, Option<Res<'w, crate::title_screen::HouseLabel>>, Option<Res<'w, crate::licences_screen::LicencesScreen>>, Option<Res<'w, crate::hex_travel::PlacesPlate>>);

#[derive(SystemParam)]
struct LabelWorld<'w> {
    travel: Option<Res<'w, HexTravelState>>,
    presence: Option<Res<'w, SoftPresence>>,
    nearby: Option<Res<'w, NearbyMercyNode>>,
    settings: Option<Res<'w, LocalSettingsState>>,
    epi: Option<Res<'w, crate::first_harvest_epiphany::FirstHarvestEpiphany>>,
    worker_droid: Option<Res<'w, crate::worker_droid::WorkerDroidState>>,
    /// A panel or screen that has the keys (title door, house name, licences, Places plate): E does not reach the world, so no "E Take".
    captured: KeyCapture<'w>,
}

#[derive(SystemParam)]
struct LabelUi<'w, 's> {
    root: LabelRoot<'w, 's>,
    parts: LabelParts<'w, 's>,
}

fn find_label_spot_ui(vp_win: Vec2, hero_win: Option<Rect>, ui_scale: f32) -> Rect {
    let vp = crate::hud_scale::window_vec2_to_ui(vp_win, ui_scale);
    let hero = hero_win.map(|r| crate::hud_scale::window_rect_to_ui(r, ui_scale));
    clear_of_hero(
        Rect::from_corners(Vec2::new(vp.x - LABEL_W_PX / 2.0, vp.y - LABEL_H_PX), Vec2::new(vp.x + LABEL_W_PX / 2.0, vp.y)),
        hero,
    )
}

fn find_label(mut cmd: Commands, world: LabelWorld, view: LabelView, ui_scale: Option<Res<UiScale>>, mut out: LabelUi) {
    let (Some(travel), Some(presence)) = (world.travel, world.presence) else { return };
    let Ok((mut node, mut vis)) = out.root.single_mut() else {
        if let Ok(cam) = view.ui.single() { spawn_label(&mut cmd, cam); }
        return;
    };
    let p = presence.position;
    let glow = world.nearby.as_ref().is_some_and(|n| n.in_range) || world.epi.as_ref().is_some_and(|e| e.use_owned_elsewhere());
    // The nearest gem lying in this Place (at most one lies).
    let gem = view.drops.iter().filter(|(d, _)| d.place == travel.current)
        .map(|(d, g)| (d, g.translation(), Vec2::new(g.translation().x - p.x, g.translation().z - p.z).length()))
        .min_by(|a, b| a.2.total_cmp(&b.2));
    let gem_show = gem.map(|(d, _, dist)| label_show(dist, d.age, glow)).unwrap_or_default();
    // A pad player sees the pad's Use button, as the care prompt does; otherwise the keyboard Use key.
    let key = crate::first_harvest_epiphany::connected_use_label(!view.pads.is_empty(), world.settings.as_deref())
        .unwrap_or_else(|| crate::climate_visible::use_key_label(world.settings.as_deref()));
    // HUNT-SKIN-1: the label names what E does. A body or scrap that owns E (hunt_skin.rs claims it only when the gem cannot) is named
    // with its verb line; else the gem's name; else the nearest grown-in mark in name range, its verb line only while E is its own.
    let near_mark = |claimed_only: bool| view.marks.iter().filter(|(m, _)| m.place == travel.current && m.age >= DROP_GROW && (m.claimed || !claimed_only))
        .map(|(m, g)| (m, g.translation(), Vec2::new(g.translation().x - p.x, g.translation().z - p.z).length()))
        .filter(|(_, _, dist)| *dist <= NAME_RANGE)
        .min_by(|a, b| a.2.total_cmp(&b.2))
        .map(|(m, at, _)| {
            let line = match m.verb {
                MarkVerb::Forge => match world.worker_droid.as_deref() {
                    Some(wd) => forge_world_line(key, wd.owned),
                    None => forge_line(key),
                },
                _ => mark_line(m.verb, key),
            };
            (m.name, at + Vec3::Y * m.lift, m.claimed, line)
        });
    let target = near_mark(true).or_else(|| if gem_show.name {
        gem.map(|(d, at, _)| (d.name, at + Vec3::Y * LABEL_LIFT, gem_show.take, take_line(key)))
    } else {
        near_mark(false)
    });
    let mut show = LabelShow { name: target.is_some(), take: target.as_ref().is_some_and(|t| t.2) };
    let (door, house, licences, places) = &world.captured;
    if crate::title_screen::keys_captured(door.as_deref(), house.as_deref(), licences.as_deref(), places.as_deref()) { show.take = false; }
    let cam = view.world.single().ok();
    let screen = target.as_ref().zip(cam).and_then(|((_, at, _, _), (cam, gt))| cam.world_to_viewport(gt, *at).ok());
    let (Some(vp), Some((name, _, _, line))) = (screen.filter(|_| show.name), target) else {
        vis.set_if_neq(Visibility::Hidden);
        return;
    };
    let hero = cam.and_then(|(cam, gt)| hero_rect(cam, gt, presence.render_position(0.0)));
    let eff = crate::hud_scale::sanitized_ui_scale(ui_scale.as_deref());
    let spot = find_label_spot_ui(vp, hero, eff);
    node.left = Val::Px(spot.min.x);
    node.top = Val::Px(spot.min.y);
    vis.set_if_neq(Visibility::Visible);
    if let Ok((mut text, mut v)) = out.parts.p0().single_mut() {
        if text.0 != name { text.0 = name.to_string(); }
        v.set_if_neq(Visibility::Inherited);
    }
    if let Ok((mut text, mut v)) = out.parts.p1().single_mut() {
        if text.0 != line { text.0 = line; }
        v.set_if_neq(if show.take { Visibility::Inherited } else { Visibility::Hidden });
    }
}

fn spawn_label(cmd: &mut Commands, cam: Entity) {
    let text_node = || Node { align_self: AlignSelf::Center, padding: UiRect::axes(Val::Px(6.0), Val::Px(1.0)), ..default() };
    cmd.spawn((
        FindLabel,
        Node { position_type: PositionType::Absolute, width: Val::Px(LABEL_W_PX), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(2.0), ..default() },
        UiTargetCamera(cam),
        Visibility::Hidden,
    ))
    .with_children(|c| {
        c.spawn((FindLabelName, text_node(), BackgroundColor(BACK), Text::new(""), TextFont { font_size: FontSize::Px(NAME_PX), ..default() }, TextColor(NAME_COLOR), Visibility::Inherited));
        c.spawn((FindLabelTake, text_node(), BackgroundColor(BACK), Text::new(""), TextFont { font_size: FontSize::Px(TAKE_PX), ..default() }, TextColor(Color::WHITE), Visibility::Hidden));
    });
}

pub struct FindLabelPlugin;
impl Plugin for FindLabelPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, find_label.after(TransformSystems::Propagate));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::camera::{ComputedCameraValues, RenderTargetInfo};
    use shared::hex_travel::PlaceId;

    /// FP1-L1 — the label's table: no name while the gem is still growing in or beyond NAME_RANGE; the name alone in the range; "E Take" only
    /// within TAKE_REACH and only when no glow is in reach (E belongs to the glow then, so the label never promises an E that goes elsewhere).
    #[test]
    fn fp1_l1_the_label_table_name_in_range_take_in_reach_and_no_take_over_a_glow() {
        let s = |name, take| LabelShow { name, take };
        assert_eq!(label_show(1.0, DROP_GROW - 0.01, false), LabelShow::default(), "a gem still growing in shows nothing");
        assert_eq!(label_show(NAME_RANGE + 0.1, 5.0, false), LabelShow::default(), "beyond the name range shows nothing");
        assert_eq!(label_show(NAME_RANGE, 5.0, false), s(true, false), "at the name range the name shows, not the take");
        assert_eq!(label_show(TAKE_REACH + 0.01, 5.0, false), s(true, false), "just out of reach: name only");
        assert_eq!(label_show(TAKE_REACH, 5.0, false), s(true, true), "at the reach: E Take");
        assert_eq!(label_show(0.0, DROP_GROW, false), s(true, true), "on top of it, grown in: E Take");
        assert_eq!(label_show(1.0, 5.0, true), s(true, false), "a glow in reach keeps E: the name stays, the take goes");
        assert_eq!(take_line("E"), "E Take");
        assert!(take_line("Space").chars().count() <= 44 && take_line("E").split_whitespace().count() <= 6);
    }

    fn view_app(hero: Vec3, gem: Vec3, age: f32, name: &'static str) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_plugins(FindLabelPlugin);
        app.insert_resource(HexTravelState { current: PlaceId::Sanctuary });
        app.insert_resource(SoftPresence { position: hero, velocity: Vec3::ZERO, grounded: true, prev_tick: None, curr_tick: None });
        app.insert_resource(NearbyMercyNode::default());
        app.world_mut().spawn(LivedUiCamera);
        let cam = Camera { computed: ComputedCameraValues { target_info: Some(RenderTargetInfo { physical_size: UVec2::new(1280, 720), scale_factor: 1.0 }), clip_from_view: bevy::math::proj::perspective_infinite_reverse(1.0, 1280.0 / 720.0, 0.1), ..default() }, ..default() };
        app.world_mut().spawn((Camera3d::default(), GlobalTransform::default(), cam));
        app.world_mut().spawn((LootDrop { place: PlaceId::Sanctuary, age, name }, GlobalTransform::from_translation(gem)));
        app
    }
    /// (root visibility, name text + visibility, take text + visibility)
    fn parts(app: &mut App) -> (Visibility, (String, Visibility), (String, Visibility)) {
        let root = *app.world_mut().query_filtered::<&Visibility, With<FindLabel>>().single(app.world()).unwrap();
        let name = app.world_mut().query_filtered::<(&Text, &Visibility), With<FindLabelName>>().single(app.world()).map(|(t, v)| (t.0.clone(), *v)).unwrap();
        let take = app.world_mut().query_filtered::<(&Text, &Visibility), With<FindLabelTake>>().single(app.world()).map(|(t, v)| (t.0.clone(), *v)).unwrap();
        (root, name, take)
    }
    fn run(app: &mut App) { for _ in 0..3 { app.update(); } }

    /// FP1-L2 — through the real system: the find's own name floats over the gem (centred on the point just above it, clear of the hero), and
    /// "E Take" shows only in reach with no glow in reach; with the gem gone, in another Place, or still growing in, the label is hidden.
    #[test]
    fn fp1_l2_the_name_floats_over_the_gem_and_e_take_shows_in_reach_through_the_real_system() {
        let (hero, gem) = (Vec3::new(-4.0, -0.6, -5.0), Vec3::new(3.0, -0.6, -9.0));
        let mut app = view_app(hero, gem, 2.0, "Ember Blade");
        run(&mut app);
        let (root, name, take) = parts(&mut app);
        assert_eq!((root, name.clone(), take.1), (Visibility::Visible, ("Ember Blade".to_string(), Visibility::Inherited), Visibility::Hidden), "in range: the name, no take");
        let cam = app.world_mut().query_filtered::<(&Camera, &GlobalTransform), With<Camera3d>>().single(app.world()).map(|(c, g)| (c.clone(), *g)).unwrap();
        let head = cam.0.world_to_viewport(&cam.1, gem + Vec3::Y * LABEL_LIFT).unwrap();
        let node = app.world_mut().query_filtered::<&Node, With<FindLabel>>().single(app.world()).map(|n| (n.left, n.top)).unwrap();
        assert_eq!(node, (Val::Px(head.x - LABEL_W_PX / 2.0), Val::Px(head.y - LABEL_H_PX)), "the label is centred over the gem's top, its bottom on that point");
        // Walk into reach: the take line shows with the Use key.
        app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(3.0, -0.6, -7.5);
        run(&mut app);
        let (root, name, take) = parts(&mut app);
        assert_eq!((root, name.0.as_str(), take), (Visibility::Visible, "Ember Blade", ("E Take".to_string(), Visibility::Inherited)), "in reach: E Take");
        // A glow in reach keeps E: no take line, the name stays.
        app.world_mut().resource_mut::<NearbyMercyNode>().in_range = true;
        run(&mut app);
        let (root, name, take) = parts(&mut app);
        assert_eq!((root, name.1, take.1), (Visibility::Visible, Visibility::Inherited, Visibility::Hidden), "a glow in reach: the take line goes");
        app.world_mut().resource_mut::<NearbyMercyNode>().in_range = false;
        // Another Use that owns E here (a crownstone, say) drops the take line the same way.
        app.init_resource::<crate::first_harvest_epiphany::FirstHarvestEpiphany>();
        app.world_mut().resource_mut::<crate::first_harvest_epiphany::FirstHarvestEpiphany>().crownstone_near = true;
        run(&mut app);
        assert_eq!(parts(&mut app).2.1, Visibility::Hidden, "another Use owns E: no take line");
        app.world_mut().resource_mut::<crate::first_harvest_epiphany::FirstHarvestEpiphany>().crownstone_near = false;
        run(&mut app);
        assert_eq!(parts(&mut app).2.1, Visibility::Inherited, "and it returns when that Use is gone");
        // Another Place: hidden.
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Heartwood;
        run(&mut app);
        assert_eq!(parts(&mut app).0, Visibility::Hidden, "a gem in another Place shows no label");
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary;
        run(&mut app);
        assert_eq!(parts(&mut app).0, Visibility::Visible);
        // Gone (picked up): hidden.
        let e = app.world_mut().query_filtered::<Entity, With<LootDrop>>().single(app.world()).unwrap();
        app.world_mut().despawn(e);
        run(&mut app);
        assert_eq!(parts(&mut app).0, Visibility::Hidden, "the gem is gone: the label goes with it");
        // Growing in: hidden.
        let mut app = view_app(hero, gem, 0.0, "Ember Blade");
        run(&mut app);
        assert_eq!(parts(&mut app).0, Visibility::Hidden, "a gem still growing in has no label yet");
    }

    /// FP1-L3 — the label never sits on the hero: with the gem right behind the hero on screen, the label is lifted clear of the hero's box.
    #[test]
    fn fp1_l3_the_label_sits_clear_of_the_hero() {
        let (hero, gem) = (Vec3::new(0.0, -0.6, -5.0), Vec3::new(0.0, -0.6, -5.9));
        let mut app = view_app(hero, gem, 2.0, "Ember Blade");
        run(&mut app);
        let n = app.world_mut().query_filtered::<&Node, With<FindLabel>>().single(app.world()).map(|n| (n.left, n.top)).unwrap();
        let (Val::Px(l), Val::Px(t)) = n else { panic!("px") };
        let rect = Rect::from_corners(Vec2::new(l, t), Vec2::new(l + LABEL_W_PX, t + LABEL_H_PX));
        let cam = app.world_mut().query_filtered::<(&Camera, &GlobalTransform), With<Camera3d>>().single(app.world()).map(|(c, g)| (c.clone(), *g)).unwrap();
        let hero_px = hero_rect(&cam.0, &cam.1, hero).expect("hero projects");
        assert!(rect.intersect(hero_px).is_empty(), "the label {rect:?} sits clear of the hero {hero_px:?}");
    }

    /// FP1-L4 (Clerk RETURN 7781160630 nits) — through the real system: while a panel or screen has the keys the take line hides (the
    /// HUNT-SKIN-1 HS1-L1 — the same label over a WorldMark: a body shows "Prowler" and, only while E is its own (claimed), "Hold E Skin";
    /// scrap shows "E Take"; a mark in another Place or still growing in shows nothing; a named gem wins over a nearer mark.
    #[test]
    fn hs1_l1_a_body_shows_its_name_and_hold_e_skin_and_a_gem_wins() {
        let (hero, gem) = (Vec3::new(-4.0, -0.6, -5.0), Vec3::new(3.0, -0.6, -9.0));
        let mark = |verb, claimed, place, age| WorldMark { place, age, name: if verb == MarkVerb::Skin { "Prowler" } else { "Scrap" }, verb, lift: 0.9, claimed };
        let mut app = view_app(hero, gem, 2.0, "Ember Blade");
        let gems: Vec<Entity> = app.world_mut().query_filtered::<Entity, With<LootDrop>>().iter(app.world()).collect();
        for g in gems { app.world_mut().despawn(g); }
        let body = app.world_mut().spawn((mark(MarkVerb::Skin, false, PlaceId::Sanctuary, 2.0), GlobalTransform::from_translation(Vec3::new(-3.0, -0.6, -6.0)))).id();
        run(&mut app);
        let (root, name, take) = parts(&mut app);
        assert_eq!((root, name.0.as_str(), take.1), (Visibility::Visible, "Prowler", Visibility::Hidden), "not claimed: the name alone");
        app.world_mut().entity_mut(body).insert(mark(MarkVerb::Skin, true, PlaceId::Sanctuary, 2.0));
        run(&mut app);
        assert_eq!(parts(&mut app).2, ("Hold E Skin".to_string(), Visibility::Inherited), "claimed: Hold E Skin");
        app.world_mut().entity_mut(body).insert(mark(MarkVerb::Take, true, PlaceId::Sanctuary, 2.0));
        run(&mut app);
        let (_, name, take) = parts(&mut app);
        assert_eq!((name.0.as_str(), take.0.as_str()), ("Scrap", "E Take"), "scrap: E Take");
        app.world_mut().entity_mut(body).insert(mark(MarkVerb::Skin, true, PlaceId::Heartwood, 2.0));
        run(&mut app);
        assert_eq!(parts(&mut app).0, Visibility::Hidden, "another Place: hidden");
        app.world_mut().entity_mut(body).insert(mark(MarkVerb::Skin, true, PlaceId::Sanctuary, 0.0));
        run(&mut app);
        assert_eq!(parts(&mut app).0, Visibility::Hidden, "still growing in: hidden");
        app.world_mut().entity_mut(body).insert(mark(MarkVerb::Skin, false, PlaceId::Sanctuary, 2.0));
        app.world_mut().spawn((LootDrop { place: PlaceId::Sanctuary, age: 2.0, name: "Ember Blade" }, GlobalTransform::from_translation(gem)));
        run(&mut app);
        assert_eq!(parts(&mut app).1.0, "Ember Blade", "a named gem wins over a nearer body that does not own E");
        app.world_mut().entity_mut(body).insert(mark(MarkVerb::Skin, true, PlaceId::Sanctuary, 2.0));
        run(&mut app);
        let (_, name, take) = parts(&mut app);
        assert_eq!((name.0.as_str(), take), ("Prowler", ("Hold E Skin".to_string(), Visibility::Inherited)), "the body that owns E is named over a gem out of reach");
        let gems: Vec<Entity> = app.world_mut().query_filtered::<Entity, With<LootDrop>>().iter(app.world()).collect();
        for g in gems { app.world_mut().despawn(g); }
        app.world_mut().entity_mut(body).insert((mark(MarkVerb::Skin, false, PlaceId::Sanctuary, 2.0), GlobalTransform::from_translation(hero + Vec3::new(NAME_RANGE + 5.0, 0.0, 0.0))));
        run(&mut app);
        assert_eq!(parts(&mut app).0, Visibility::Hidden, "a body beyond the name range is not named");
        assert!(skin_line("Space").chars().count() <= 44 && skin_line("E").split_whitespace().count() <= 6);
    }

    /// name stays), and a pad player with South as Use sees the pad's button ("A Take").
    #[test]
    fn fp1_l4_no_take_line_while_keys_are_captured_and_the_pad_button_for_pad_players() {
        let (hero, gem) = (Vec3::new(-4.0, -0.6, -5.0), Vec3::new(3.0, -0.6, -9.0));
        let mut app = view_app(hero, gem, 2.0, "Ember Blade");
        app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(3.0, -0.6, -7.5);
        run(&mut app);
        assert_eq!(parts(&mut app).2, ("E Take".to_string(), Visibility::Inherited), "in reach: E Take");
        app.insert_resource(crate::title_screen::LaunchDoor::Title);
        run(&mut app);
        let (_, name, take) = parts(&mut app);
        assert_eq!((name.1, take.1), (Visibility::Inherited, Visibility::Hidden), "keys captured: the name stays, the take line goes");
        app.world_mut().remove_resource::<crate::title_screen::LaunchDoor>();
        run(&mut app);
        assert_eq!(parts(&mut app).2.1, Visibility::Inherited, "keys free again: the take line returns");
        app.insert_resource(LocalSettingsState { inner: shared::local_settings::LocalSettings { gamepad_south_use: true, ..shared::local_settings::LocalSettings::peace_defaults() }, dirty: false });
        run(&mut app);
        assert_eq!(parts(&mut app).2.0, "E Take", "no pad connected: the keyboard key");
        app.world_mut().spawn(Gamepad::default());
        run(&mut app);
        assert_eq!(parts(&mut app).2, ("A Take".to_string(), Visibility::Inherited), "a pad connected: the pad's Use button");
    }

    #[test]
    fn find_label_stays_anchored_on_target_under_ui_scale() {
        let vp_win = Vec2::new(640.0, 380.0);
        for scale in [0.7_f32, 2.0] {
            let spot = find_label_spot_ui(vp_win, None, scale);
            let center_x_win = (spot.min.x + LABEL_W_PX * 0.5) * scale;
            let bottom_y_win = (spot.min.y + LABEL_H_PX) * scale;
            assert!((center_x_win - vp_win.x).abs() < 1e-3, "x drift at {scale}");
            assert!((bottom_y_win - vp_win.y).abs() < 1e-3, "y drift at {scale}");
        }
    }
}
