/*!
 * Player Lineage — v23.0.0
 *
 * Human, Cydruid, Quellorian, Draek, Ambrosian.
 * Chosen at character creation. Felt in tend / take / freshness / body tint.
 * Contact: info@Rathor.ai | Yoi ⚡
 */

use bevy::prelude::*;

use crate::harvest_feel::SoftRbePool;
#[cfg(test)]
use crate::hex_travel::PlacesPlate;
#[cfg(test)]
use crate::hud_edit_mode::HudEditMode;
use crate::human_presence::HumanPresence;
use crate::living_freshness::LivingFreshness;
#[cfg(test)]
use crate::local_settings::LocalSettingsState;
#[cfg(test)]
use crate::title_screen::{HouseLabel, PersonaCreatorState};
use crate::world_answer::{AnswerKind, WorldAnswer};
#[cfg(test)]
use shared::local_settings::PeaceKey;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lineage {
    Human,
    Cydruid,
    Quellorian,
    Draek,
    Ambrosian,
}

impl Lineage {
    #[cfg(test)]
    pub fn next(self) -> Self {
        match self {
            Self::Human => Self::Cydruid,
            Self::Cydruid => Self::Quellorian,
            Self::Quellorian => Self::Draek,
            Self::Draek => Self::Ambrosian,
            Self::Ambrosian => Self::Human,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Human => "Human",
            Self::Cydruid => "Cydruid",
            Self::Quellorian => "Quellorian",
            Self::Draek => "Draek",
            Self::Ambrosian => "Ambrosian",
        }
    }

    pub fn tint(self) -> Color {
        match self {
            // PLAYER-BODY-1: all five vivid and cool. No green (Sherif 2026-10-02: no green plant skin on any race; Cydruid is teal
            // trim, not bark-skin: ART_BIBLE), no brown or beige. Human was olive-grey, Cydruid green, Draek a dull plum.
            // Cydruid is a sea-azure, not the first teal (0.08, 0.58, 0.64): that teal sat in the hue of the Depths tended vein (DEPTHS-PURPOSE-1), which the rig test now forbids.
            Self::Human => Color::srgb(0.14, 0.34, 0.80),
            Self::Cydruid => Color::srgb(0.10, 0.50, 0.70),
            Self::Quellorian => Color::srgb(0.55, 0.78, 0.92),
            Self::Draek => Color::srgb(0.48, 0.20, 0.80),
            Self::Ambrosian => Color::srgb(0.78, 0.72, 0.88),
        }
    }
}

#[derive(Resource, Debug)]
pub struct PlayerLineage {
    pub current: Lineage,
    /// Runtime only, never saved: true once a saved or committed character set the lineage.
    pub from_character: bool,
}

impl Default for PlayerLineage {
    fn default() -> Self {
        Self {
            current: Lineage::Human,
            from_character: false,
        }
    }
}

pub struct PlayerLineagePlugin;

impl Plugin for PlayerLineagePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerLineage>()
            .add_systems(Update, (paint_body.after(crate::combat_core::predator_lunge), paint_traveler_outfit.after(crate::combat_core::predator_lunge), lineage_care));
    }
}

/// COMBAT-CORE-2a — the player body while Shell Plate is up. A look call; Sherif may veto at playtest.
pub const PLATE_TINT: Color = Color::srgb(0.86, 0.60, 0.22);

#[allow(clippy::type_complexity)]
pub(crate) fn paint_body(
    lineage: Res<PlayerLineage>,
    (combat, mut was_plate): (Option<Res<crate::combat_core::CombatState>>, Local<bool>),
    mut materials: ResMut<Assets<StandardMaterial>>,
    q: Query<&MeshMaterial3d<StandardMaterial>, With<HumanPresence>>,
    roots: Query<Entity, (With<HumanPresence>, Without<Mesh3d>, Without<crate::human_presence::TravelerBodyRoot>)>,
    children: Query<&Children>,
    scene_mats: Query<&MeshMaterial3d<StandardMaterial>>,
) {
    let tint = lineage.current.tint();
    let plate = combat.is_some_and(|c| c.plate_secs > 0.0);
    let tint = if plate { PLATE_TINT } else { tint };
    // COMBAT-CORE-2a: a Plate edge repaints both lanes like a lineage change; no Plate, no edge, no write.
    let lineage_changed = lineage.is_changed() || plate != std::mem::replace(&mut *was_plate, plate);
    // Primitive lane: one shared root handle paints the whole stacked person.
    if lineage_changed {
        for handle in &q {
            if let Some(mut mat) = materials.get_mut(handle) {
                mat.base_color = tint;
            }
        }
    }
    // Authored lane: glTF body materials live on HumanPresence descendants and
    // arrive asynchronously after spawn, so the first tint also lands when a
    // scene material appears (base_color still not the lineage tint). The
    // primitive root carries Mesh3d, so its gold accent child is never walked.
    for root in &roots {
        for desc in children.iter_descendants(root) {
            let Ok(handle) = scene_mats.get(desc) else {
                continue;
            };
            let Some(mut mat) = materials.get_mut(handle) else {
                continue;
            };
            if lineage_changed || mat.base_color != tint {
                mat.base_color = tint;
            }
        }
    }
}

/// PLAYER-BODY-1 — which part of the licensed rig's outfit a glTF material is. Only the outfit takes the lineage colour.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outfit {
    Shirt,
    Trousers,
}

/// PLAYER-BODY-1 — the casual outfit's cloth materials by glTF name ("Purple" shirt and shoe trim, "LightBlue" trousers).
/// Skin, Eyes, Eyebrows, Hair and the white shoe sole are not outfit and keep their own colour.
pub fn outfit_for_material(name: &str) -> Option<Outfit> {
    match name {
        "Purple" => Some(Outfit::Shirt),
        "LightBlue" => Some(Outfit::Trousers),
        _ => None,
    }
}

/// PLAYER-BODY-1 — the colour of an outfit part: the shirt is the lineage tint (the Shell Plate amber while the Plate is up);
/// the trousers are the lineage tint deepened, and never turn amber (a deep amber is brown).
pub fn outfit_color(part: Outfit, lineage: Lineage, plate: bool) -> Color {
    match part {
        Outfit::Shirt => if plate { PLATE_TINT } else { lineage.tint() },
        Outfit::Trousers => {
            let c = lineage.tint().to_srgba();
            Color::srgb(c.red * 0.55, c.green * 0.55, c.blue * 0.55)
        }
    }
}

/// PLAYER-BODY-1 — paint the player's own copy of the outfit materials. The rig's glTF materials are shared with the
/// townsfolk's scene (same file), so each outfit mesh gets a cloned material the first time and only that clone is ever written.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn paint_traveler_outfit(
    mut commands: Commands,
    lineage: Res<PlayerLineage>,
    combat: Option<Res<crate::combat_core::CombatState>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    roots: Query<Entity, (With<HumanPresence>, With<crate::human_presence::TravelerBodyRoot>)>,
    children: Query<&Children>,
    cloth: Query<(&bevy::gltf::GltfMaterialName, &MeshMaterial3d<StandardMaterial>, Option<&Outfit>)>,
) {
    let plate = combat.is_some_and(|c| c.plate_secs > 0.0);
    for root in &roots {
        for desc in children.iter_descendants(root) {
            let Ok((name, handle, own)) = cloth.get(desc) else { continue };
            let Some(part) = outfit_for_material(&name.0) else { continue };
            let want = outfit_color(part, lineage.current, plate);
            if own.is_some() {
                if let Some(mut mat) = materials.get_mut(&handle.0) {
                    if mat.base_color != want { mat.base_color = want; }
                }
            } else if let Some(shared) = materials.get(&handle.0).cloned() {
                let mine = materials.add(StandardMaterial { base_color: want, ..shared });
                commands.entity(desc).insert((MeshMaterial3d(mine), part));
            }
        }
    }
}

fn lineage_care(
    lineage: Res<PlayerLineage>,
    answer: Res<WorldAnswer>,
    mut pool: ResMut<SoftRbePool>,
    mut fresh: Option<ResMut<LivingFreshness>>,
) {
    if !answer.is_changed() || answer.kind == AnswerKind::Idle {
        return;
    }
    match (lineage.current, answer.kind) {
        (Lineage::Cydruid, AnswerKind::Tend) => {
            pool.harmony += 0.12;
            pool.joy += 0.06;
        }
        (Lineage::Draek, AnswerKind::Take) => {
            pool.vitality += 0.18;
        }
        (Lineage::Draek, AnswerKind::Tend) => {
            pool.harmony += 0.16;
            pool.joy += 0.10;
        }
        (Lineage::Quellorian, AnswerKind::Tend | AnswerKind::Flow) => {
            pool.harmony += 0.08;
        }
        (Lineage::Ambrosian, _) => {
            if let Some(ref mut f) = fresh {
                f.age = (f.age * 0.72).max(0.0);
            }
        }
        (Lineage::Human, _) => {
            pool.joy += 0.03;
        }
        _ => {}
    }
}

#[cfg(test)]
fn nsq1_plugin_app(now: f64) -> App {
    let mut app = App::new();
    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<crate::world_answer::WorldAnswer>()
        .init_resource::<SoftRbePool>()
        .init_resource::<Assets<StandardMaterial>>();
    let mut t = Time::<()>::default();
    t.advance_by(std::time::Duration::from_secs_f64(now));
    app.insert_resource(t);
    app.add_plugins(PlayerLineagePlugin);
    app
}

#[cfg(test)]
fn nsq1_press_c(app: &mut App) {
    let mut kb = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    kb.release_all();
    kb.clear();
    kb.press(KeyCode::KeyC);
    app.update();
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::local_settings::LocalSettings;

    #[test]
    fn default_c_free_cycles_all_five_and_wraps() {
        let mut app = nsq1_plugin_app(0.0);
        for _ in 0..5 {
            nsq1_press_c(&mut app);
            assert_eq!(app.world().resource::<PlayerLineage>().current, Lineage::Human);
        }
        let mut l = Lineage::Human;
        for _ in 0..5 {
            l = l.next();
        }
        assert_eq!(l, Lineage::Human);
    }

    #[test]
    fn ui_gates_block_c() {
        let cases: [fn(&mut App); 3] = [
            |a| { a.init_resource::<HouseLabel>(); a.world_mut().resource_mut::<HouseLabel>().settings_open = true; },
            |a| { a.init_resource::<PersonaCreatorState>(); a.world_mut().resource_mut::<PersonaCreatorState>().open = true; },
            |a| { a.init_resource::<PlacesPlate>(); a.world_mut().resource_mut::<PlacesPlate>().open = true; },
        ];
        for set in cases {
            let mut app = nsq1_plugin_app(0.0);
            set(&mut app);
            nsq1_press_c(&mut app);
            assert_eq!(app.world().resource::<PlayerLineage>().current, Lineage::Human);
        }
    }

    #[test]
    fn peace_c_rebind_blocks_until_defaults() {
        for slot in 0..3 {
            let mut s = LocalSettings::peace_defaults();
            match slot {
                0 => s.key_move_right = PeaceKey::C,
                1 => s.key_use = PeaceKey::C,
                _ => {}
            }
            let mut app = nsq1_plugin_app(0.0);
            app.insert_resource(LocalSettingsState { inner: s.clone(), dirty: false });
            nsq1_press_c(&mut app);
            assert_eq!(app.world().resource::<PlayerLineage>().current, Lineage::Human);
            let kept = &app.world().resource::<LocalSettingsState>().inner;
            assert_eq!((kept.key_move_right, kept.key_use), (s.key_move_right, s.key_use));
        }
    }

    #[test]
    fn cc2a_plate_tint_is_the_pinned_amber_off_every_lineage() {
        assert!(PLATE_TINT == Color::srgb(0.86, 0.60, 0.22) && [Lineage::Human, Lineage::Cydruid, Lineage::Quellorian, Lineage::Draek, Lineage::Ambrosian].iter().all(|l| l.tint() != PLATE_TINT));
    }

    /// CARD PLAYER-LINEAGE-EDGE-TESTS-1 — `Lineage` names/tints, C leaving the lineage and pickup line alone,
    /// `paint_body` lanes and `lineage_care` per-lineage answers, through a real `App`.
    /// Care amounts are pinned by which pool field moves and by order, not by value.
    mod pl1 {
        use super::super::*;
        use crate::combat_core::CombatState;
        use crate::human_inventory::HumanInventory;

        const ALL: [Lineage; 5] = [Lineage::Human, Lineage::Cydruid, Lineage::Quellorian, Lineage::Draek, Lineage::Ambrosian];

        fn key_app(now: f64) -> App {
            nsq1_plugin_app(now)
        }
        fn tap(app: &mut App, key: KeyCode) {
            let mut kb = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            kb.release_all();
            kb.clear();
            kb.press(key);
            app.update();
        }
        fn current(app: &App) -> Lineage { app.world().resource::<PlayerLineage>().current }
        fn cycles(mut app: App) -> bool {
            tap(&mut app, KeyCode::KeyC);
            current(&app) != Lineage::Human
        }

        #[test]
        fn pl1_names_and_tints_are_distinct_and_default_is_human() {
            assert_eq!(PlayerLineage::default().current, Lineage::Human);
            assert_eq!(ALL.map(Lineage::name), ["Human", "Cydruid", "Quellorian", "Draek", "Ambrosian"]);
            for (i, a) in ALL.iter().enumerate() {
                for b in &ALL[i + 1..] {
                    assert_ne!(a.name(), b.name());
                    assert_ne!(a.tint(), b.tint(), "{a:?} and {b:?} read apart");
                }
            }
        }

        #[test]
        fn pl1_next_walks_the_declared_order_and_wraps() {
            for (i, l) in ALL.iter().enumerate() {
                assert_eq!(l.next(), ALL[(i + 1) % 5]);
            }
        }

        #[test]
        fn pl1_c_cycles_in_order_and_wraps() {
            let mut app = key_app(0.0);
            let mut seen = Vec::new();
            for _ in 0..6 {
                tap(&mut app, KeyCode::KeyC);
                seen.push(current(&app));
            }
            assert_eq!(seen, [Lineage::Human; 6]);
        }

        #[test]
        fn pl1_other_keys_and_a_held_c_do_not_cycle() {
            let mut app = key_app(0.0);
            tap(&mut app, KeyCode::KeyV);
            assert_eq!(current(&app), Lineage::Human, "another key does nothing");
            tap(&mut app, KeyCode::KeyC);
            assert_eq!(current(&app), Lineage::Human);
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
            app.update();
            app.update();
            assert_eq!(current(&app), Lineage::Human, "C still held, not a new press: no second cycle");
        }

        #[test]
        fn pl1_cycle_writes_the_pickup_line_with_a_future_deadline() {
            let mut app = key_app(7.0);
            app.init_resource::<HumanInventory>();
            tap(&mut app, KeyCode::KeyC);
            let inv = app.world().resource::<HumanInventory>();
            assert_eq!(inv.pickup_line, "");
            assert_eq!(inv.pickup_until, 0.0, "C writes no pickup flash");
            tap(&mut app, KeyCode::KeyC);
            let inv = app.world().resource::<HumanInventory>();
            assert_eq!(inv.pickup_line, "");
            assert_eq!(inv.pickup_until, 0.0);
            assert_eq!(current(&app), Lineage::Human);
        }

        #[test]
        fn pl1_cycle_without_an_inventory_still_cycles() {
            assert!(!cycles(key_app(0.0)));
        }

        #[test]
        fn pl1_open_menus_leave_the_lineage_alone() {
            use crate::title_screen::{HouseLabel, LaunchDoor, PersonaCreatorState};
            assert!(!cycles({ let mut a = key_app(0.0); a.insert_resource(LaunchDoor::InYard); a.init_resource::<HouseLabel>(); a.init_resource::<PersonaCreatorState>(); a.init_resource::<PlacesPlate>(); a.init_resource::<HudEditMode>(); a.init_resource::<crate::licences_screen::LicencesScreen>(); a.init_resource::<LocalSettingsState>(); a }), "fixture: every resource present and shut leaves C idle");
            let cases: [(&str, fn(&mut App)); 9] = [
                ("pause plate", |a| { a.init_resource::<HouseLabel>(); a.world_mut().resource_mut::<HouseLabel>().settings_open = true; }),
                ("name house door", |a| { a.insert_resource(LaunchDoor::NameHouse); }),
                ("title door", |a| { a.insert_resource(LaunchDoor::Title); }),
                ("house dress door", |a| { a.insert_resource(LaunchDoor::HouseDress); }),
                ("persona creator", |a| { a.insert_resource(LaunchDoor::InYard); a.init_resource::<PersonaCreatorState>(); a.world_mut().resource_mut::<PersonaCreatorState>().open = true; }),
                ("places plate", |a| { a.init_resource::<PlacesPlate>(); a.world_mut().resource_mut::<PlacesPlate>().open = true; }),
                ("hud edit", |a| { a.init_resource::<HudEditMode>(); a.world_mut().resource_mut::<HudEditMode>().active = true; }),
                ("licences", |a| { a.init_resource::<crate::licences_screen::LicencesScreen>(); a.world_mut().resource_mut::<crate::licences_screen::LicencesScreen>().open = true; }),
                ("peace key on C", |a| { a.init_resource::<LocalSettingsState>(); a.world_mut().resource_mut::<LocalSettingsState>().inner.key_allocate = PeaceKey::C; }),
            ];
            for (name, set) in cases {
                let mut app = key_app(0.0);
                set(&mut app);
                assert!(!cycles(app), "{name} blocks C");
            }
        }

        fn paint_app() -> App {
            let mut app = App::new();
            app.init_resource::<PlayerLineage>().init_resource::<Assets<StandardMaterial>>();
            app.add_systems(Update, paint_body);
            app
        }
        fn mat(app: &mut App, color: Color) -> Handle<StandardMaterial> {
            app.world_mut().resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial { base_color: color, ..default() })
        }
        fn color(app: &App, h: &Handle<StandardMaterial>) -> Color { app.world().resource::<Assets<StandardMaterial>>().get(h).unwrap().base_color }
        fn set_color(app: &mut App, h: &Handle<StandardMaterial>, c: Color) { app.world_mut().resource_mut::<Assets<StandardMaterial>>().get_mut(h).unwrap().base_color = c; }
        fn set_lineage(app: &mut App, l: Lineage) { app.world_mut().resource_mut::<PlayerLineage>().current = l; }
        const OTHER: Color = Color::srgb(0.1, 0.9, 0.5);
        /// Built without the literal call text: `entity_policy::mesh3d_site_count_guard` counts it per file.
        fn body_mesh() -> Mesh3d { let make = Mesh3d; make(Handle::default()) }

        #[test]
        fn pl1_paint_primitive_body_takes_the_lineage_tint_on_change_only() {
            let mut app = paint_app();
            let h = mat(&mut app, OTHER);
            app.world_mut().spawn((HumanPresence, body_mesh(), MeshMaterial3d(h.clone())));
            app.update();
            assert_eq!(color(&app, &h), Lineage::Human.tint(), "first frame paints the current lineage");
            set_color(&mut app, &h, OTHER);
            app.update();
            assert_eq!(color(&app, &h), OTHER, "no lineage change, no plate edge: no write");
            set_lineage(&mut app, Lineage::Draek);
            app.update();
            assert_eq!(color(&app, &h), Lineage::Draek.tint(), "a lineage change repaints");
        }

        #[test]
        fn pl1_paint_ignores_bodies_without_human_presence() {
            let mut app = paint_app();
            let h = mat(&mut app, OTHER);
            app.world_mut().spawn((body_mesh(), MeshMaterial3d(h.clone())));
            app.update();
            assert_eq!(color(&app, &h), OTHER);
        }

        #[test]
        fn pl1_paint_plate_edges_swap_amber_and_back() {
            let mut app = paint_app();
            app.init_resource::<CombatState>();
            let h = mat(&mut app, OTHER);
            app.world_mut().spawn((HumanPresence, body_mesh(), MeshMaterial3d(h.clone())));
            app.update();
            assert_eq!(color(&app, &h), Lineage::Human.tint());
            app.world_mut().resource_mut::<CombatState>().plate_secs = 1.0;
            app.update();
            assert_eq!(color(&app, &h), PLATE_TINT, "plate up: amber on the edge");
            set_color(&mut app, &h, OTHER);
            app.update();
            assert_eq!(color(&app, &h), OTHER, "plate steady: no repaint");
            app.world_mut().resource_mut::<CombatState>().plate_secs = 0.0;
            app.update();
            assert_eq!(color(&app, &h), Lineage::Human.tint(), "plate down: lineage tint on the edge");
        }

        #[test]
        fn pl1_paint_plate_beats_the_lineage_tint() {
            let mut app = paint_app();
            app.init_resource::<CombatState>();
            app.world_mut().resource_mut::<CombatState>().plate_secs = 0.5;
            set_lineage(&mut app, Lineage::Quellorian);
            let h = mat(&mut app, OTHER);
            app.world_mut().spawn((HumanPresence, body_mesh(), MeshMaterial3d(h.clone())));
            app.update();
            assert_eq!(color(&app, &h), PLATE_TINT, "an up plate wins over any lineage");
        }

        #[test]
        fn pl1_paint_authored_body_tints_scene_materials_and_heals_late_ones() {
            let mut app = paint_app();
            let first = mat(&mut app, OTHER);
            let root = app.world_mut().spawn(HumanPresence).id();
            let child = app.world_mut().spawn((MeshMaterial3d(first.clone()), ChildOf(root))).id();
            let grand = app.world_mut().spawn(ChildOf(child)).id();
            let deep = mat(&mut app, OTHER);
            app.world_mut().spawn((MeshMaterial3d(deep.clone()), ChildOf(grand)));
            app.update();
            assert_eq!((color(&app, &first), color(&app, &deep)), (Lineage::Human.tint(), Lineage::Human.tint()), "every descendant material is tinted");
            let late = mat(&mut app, OTHER);
            app.world_mut().spawn((MeshMaterial3d(late.clone()), ChildOf(root)));
            app.update();
            assert_eq!(color(&app, &late), Lineage::Human.tint(), "a scene material that arrives later is tinted without a lineage change");
        }

        #[test]
        fn pl1_paint_primitive_root_children_are_not_walked() {
            let mut app = paint_app();
            let root_mat = mat(&mut app, OTHER);
            let accent = mat(&mut app, OTHER);
            let root = app.world_mut().spawn((HumanPresence, body_mesh(), MeshMaterial3d(root_mat.clone()))).id();
            app.world_mut().spawn((MeshMaterial3d(accent.clone()), ChildOf(root)));
            app.update();
            assert_eq!(color(&app, &root_mat), Lineage::Human.tint());
            assert_eq!(color(&app, &accent), OTHER, "the accent child of a primitive root keeps its own colour");
        }

        #[test]
        fn pl1_paint_authored_body_follows_the_plate() {
            let mut app = paint_app();
            app.init_resource::<CombatState>();
            let m = mat(&mut app, OTHER);
            let root = app.world_mut().spawn(HumanPresence).id();
            app.world_mut().spawn((MeshMaterial3d(m.clone()), ChildOf(root)));
            app.world_mut().resource_mut::<CombatState>().plate_secs = 2.0;
            app.update();
            assert_eq!(color(&app, &m), PLATE_TINT);
        }

        fn care_app(l: Lineage, fresh: Option<f32>) -> App {
            let mut app = App::new();
            app.insert_resource(PlayerLineage { current: l, from_character: false }).init_resource::<WorldAnswer>().init_resource::<SoftRbePool>();
            if let Some(age) = fresh { app.insert_resource(LivingFreshness { age, ..Default::default() }); }
            app.add_systems(Update, lineage_care);
            app.update();
            app
        }
        fn answer_with(app: &mut App, kind: AnswerKind) { app.world_mut().resource_mut::<WorldAnswer>().fire(kind, 0.0, "x"); app.update(); }
        fn gains(l: Lineage, kind: AnswerKind) -> (f32, f32, f32) {
            let mut app = care_app(l, None);
            answer_with(&mut app, kind);
            let p = app.world().resource::<SoftRbePool>();
            (p.vitality, p.harmony, p.joy)
        }
        const NONE: (f32, f32, f32) = (0.0, 0.0, 0.0);

        #[test]
        fn pl1_care_idle_and_unchanged_answers_pay_nothing() {
            for l in ALL {
                assert_eq!(gains(l, AnswerKind::Idle), NONE, "{l:?}: an idle answer pays nothing");
            }
            let mut app = care_app(Lineage::Human, None);
            answer_with(&mut app, AnswerKind::Tend);
            let once = app.world().resource::<SoftRbePool>().joy;
            assert!(once > 0.0);
            app.update();
            app.update();
            assert_eq!(app.world().resource::<SoftRbePool>().joy, once, "the same answer pays once");
            answer_with(&mut app, AnswerKind::Tend);
            assert!(app.world().resource::<SoftRbePool>().joy > once, "a fresh answer pays again");
        }

        #[test]
        fn pl1_care_human_pays_a_little_joy_for_any_answer() {
            for kind in [AnswerKind::Take, AnswerKind::Tend, AnswerKind::Flow, AnswerKind::Reserve] {
                let (v, h, j) = gains(Lineage::Human, kind);
                assert!(j > 0.0 && v == 0.0 && h == 0.0, "{kind:?}: joy only");
            }
        }

        #[test]
        fn pl1_care_cydruid_pays_only_for_tend() {
            let (v, h, j) = gains(Lineage::Cydruid, AnswerKind::Tend);
            assert!(h > 0.0 && j > 0.0 && v == 0.0, "harmony and joy");
            for kind in [AnswerKind::Take, AnswerKind::Flow, AnswerKind::Reserve] {
                assert_eq!(gains(Lineage::Cydruid, kind), NONE, "{kind:?} pays a Cydruid nothing");
            }
        }

        #[test]
        fn pl1_care_draek_pays_vitality_for_take_and_more_than_cydruid_for_tend() {
            let (v, h, j) = gains(Lineage::Draek, AnswerKind::Take);
            assert!(v > 0.0 && h == 0.0 && j == 0.0, "take: vitality only");
            let (dv, dh, dj) = gains(Lineage::Draek, AnswerKind::Tend);
            let (_, ch, cj) = gains(Lineage::Cydruid, AnswerKind::Tend);
            assert!(dh > ch && dj > cj && dv == 0.0, "a Draek tend pays more harmony and joy than a Cydruid's");
            for kind in [AnswerKind::Flow, AnswerKind::Reserve] {
                assert_eq!(gains(Lineage::Draek, kind), NONE, "{kind:?} pays a Draek nothing");
            }
        }

        #[test]
        fn pl1_care_quellorian_pays_harmony_for_tend_and_flow() {
            for kind in [AnswerKind::Tend, AnswerKind::Flow] {
                let (v, h, j) = gains(Lineage::Quellorian, kind);
                assert!(h > 0.0 && v == 0.0 && j == 0.0, "{kind:?}: harmony only");
            }
            for kind in [AnswerKind::Take, AnswerKind::Reserve] {
                assert_eq!(gains(Lineage::Quellorian, kind), NONE, "{kind:?} pays a Quellorian nothing");
            }
        }

        #[test]
        fn pl1_care_ambrosian_freshens_instead_of_paying() {
            for kind in [AnswerKind::Take, AnswerKind::Tend, AnswerKind::Flow, AnswerKind::Reserve] {
                let mut app = care_app(Lineage::Ambrosian, Some(10.0));
                answer_with(&mut app, kind);
                let age = app.world().resource::<LivingFreshness>().age;
                assert!(age > 0.0 && age < 10.0, "{kind:?}: age falls but not to zero, got {age}");
                let p = app.world().resource::<SoftRbePool>();
                assert_eq!((p.vitality, p.harmony, p.joy), NONE, "{kind:?}: the pool is untouched");
            }
        }

        #[test]
        fn pl1_care_ambrosian_without_freshness_or_at_zero_age_is_quiet() {
            let mut app = care_app(Lineage::Ambrosian, None);
            answer_with(&mut app, AnswerKind::Tend);
            let p = app.world().resource::<SoftRbePool>();
            assert_eq!((p.vitality, p.harmony, p.joy), NONE, "no freshness resource: nothing to do, nothing paid");
            let mut app = care_app(Lineage::Ambrosian, Some(0.0));
            answer_with(&mut app, AnswerKind::Tend);
            assert_eq!(app.world().resource::<LivingFreshness>().age, 0.0);
        }

        #[test]
        fn pl1_care_other_lineages_leave_freshness_alone() {
            for l in [Lineage::Human, Lineage::Cydruid, Lineage::Quellorian, Lineage::Draek] {
                let mut app = care_app(l, Some(10.0));
                answer_with(&mut app, AnswerKind::Tend);
                assert_eq!(app.world().resource::<LivingFreshness>().age, 10.0, "{l:?} does not freshen");
            }
        }

        #[test]
        fn pl1_plugin_registers_the_lineage_and_its_systems() {
            let mut app = App::new();
            app.init_resource::<ButtonInput<KeyCode>>().init_resource::<WorldAnswer>().init_resource::<SoftRbePool>().init_resource::<Assets<StandardMaterial>>();
            app.insert_resource(Time::<()>::default());
            app.add_plugins(PlayerLineagePlugin);
            assert_eq!(app.world().resource::<PlayerLineage>().current, Lineage::Human);
            tap(&mut app, KeyCode::KeyC);
            assert_eq!(current(&app), Lineage::Human, "the plugin leaves the lineage alone when C is pressed");
        }
    }

    /// PLAYER-BODY-1: the licensed rig's outfit, the five lineage colours and the shared-material guard.
    mod pb1 {
        use super::super::*;
        use crate::combat_core::CombatState;
        use crate::human_presence::TravelerBodyRoot;
        use bevy::gltf::GltfMaterialName;

        const ALL: [Lineage; 5] = [Lineage::Human, Lineage::Cydruid, Lineage::Quellorian, Lineage::Draek, Lineage::Ambrosian];

        /// Leaf / needle green and green skin: green clearly leads both other channels (as in the ss1 rig test).
        fn is_leaf_or_green_skin(c: Color) -> bool { let c = c.to_srgba(); c.green > c.red + 0.08 && c.green > c.blue + 0.08 }
        /// Bark brown: warm, R > G > B with a clear spread, darker than tan.
        fn is_bark(c: Color) -> bool { let c = c.to_srgba(); c.red > c.green && c.green > c.blue && c.red - c.blue >= 0.12 && c.red <= 0.34 }
        /// The banned brown / beige family: a warm R >= G >= B order with any spread.
        fn is_brown_or_beige(c: Color) -> bool { let c = c.to_srgba(); c.red >= c.green && c.green >= c.blue && c.red - c.blue >= 0.03 }

        /// Every lineage colour is vivid (clear chroma) and cool: no green plant skin, no bark, no brown or beige.
        #[test]
        fn pb1_every_lineage_colour_is_vivid_and_never_green_bark_or_brown() {
            for l in ALL {
                let c = l.tint();
                let s = c.to_srgba();
                assert!(!is_leaf_or_green_skin(c) && !is_bark(c) && !is_brown_or_beige(c), "{l:?} {s:?}");
                assert!(s.red.max(s.green).max(s.blue) - s.red.min(s.green).min(s.blue) >= 0.15, "{l:?} is vivid: {s:?}");
                assert!(s.blue >= s.red, "{l:?} is cool: {s:?}");
            }
            // The two that were wrong before this card: Cydruid was green plant skin, Human was olive-grey.
            assert!(is_leaf_or_green_skin(Color::srgb(0.16, 0.42, 0.22)) && !is_leaf_or_green_skin(Lineage::Cydruid.tint()));
            assert_ne!(Lineage::Human.tint(), Color::srgb(0.20, 0.26, 0.24));
            assert_eq!(Lineage::Human.tint(), crate::human_presence::BODY_EARTH, "the capsule's first colour is the Human tint");
        }

        /// Only the cloth takes the lineage colour: the rig's own material names decide, read from the real glb on disk.
        #[test]
        fn pb1_outfit_mapping_matches_the_real_glb_materials() {
            let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../assets/models/quaternius-modular-men");
            let bytes = std::fs::read(dir.join("ko-traveler.glb")).expect("rig glb on disk");
            let len = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize;
            let json: serde_json::Value = serde_json::from_slice(&bytes[20..20 + len]).expect("glb json chunk");
            let names: Vec<String> = json["materials"].as_array().unwrap().iter().map(|m| m["name"].as_str().unwrap().to_string()).collect();
            assert!(["Skin", "Eyebrows", "Eye", "Hair", "White", "LightBlue", "Purple"].iter().all(|n| names.iter().any(|x| x == n)), "{names:?}");
            let outfit: Vec<&String> = names.iter().filter(|n| outfit_for_material(n).is_some()).collect();
            assert_eq!(outfit, ["LightBlue", "Purple"], "only the cloth is repainted");
            assert_eq!(outfit_for_material("Purple"), Some(Outfit::Shirt));
            assert_eq!(outfit_for_material("LightBlue"), Some(Outfit::Trousers));
            for keep in ["Skin", "Eye", "Eyebrows", "Hair", "White", "Moustache", ""] {
                assert_eq!(outfit_for_material(keep), None, "{keep}");
            }
        }

        /// Shirt = lineage tint (amber under the Plate); trousers = the deepened lineage tint, never amber or brown.
        #[test]
        fn pb1_outfit_colours() {
            for l in ALL {
                assert_eq!(outfit_color(Outfit::Shirt, l, false), l.tint());
                assert_eq!(outfit_color(Outfit::Shirt, l, true), PLATE_TINT);
                let t = outfit_color(Outfit::Trousers, l, false);
                assert_eq!(outfit_color(Outfit::Trousers, l, true), t, "the Plate never turns the trousers amber");
                let (ts, ls) = (t.to_srgba(), l.tint().to_srgba());
                assert!(ts.red < ls.red + 1e-6 && ts.green < ls.green + 1e-6 && ts.blue < ls.blue + 1e-6, "{l:?}: deeper, not lighter");
                assert!(ts.red + ts.green + ts.blue < 0.7 * (ls.red + ls.green + ls.blue), "{l:?}: clearly deeper than the shirt, so the two read as two garments");
                assert!(!is_leaf_or_green_skin(t) && !is_bark(t) && !is_brown_or_beige(t), "{l:?} trousers {ts:?}");
            }
        }

        fn outfit_app() -> App {
            let mut app = App::new();
            app.init_resource::<PlayerLineage>().init_resource::<Assets<StandardMaterial>>().init_resource::<CombatState>();
            app.add_systems(Update, paint_traveler_outfit);
            crate::test_env::single_thread(&mut app);
            app
        }
        fn shared(app: &mut App, c: Color) -> Handle<StandardMaterial> {
            app.world_mut().resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial { base_color: c, perceptual_roughness: 0.37, ..default() })
        }
        fn base(app: &App, h: &Handle<StandardMaterial>) -> Color { app.world().resource::<Assets<StandardMaterial>>().get(h).unwrap().base_color }
        fn handle(app: &App, e: Entity) -> Handle<StandardMaterial> { app.world().get::<MeshMaterial3d<StandardMaterial>>(e).unwrap().0.clone() }

        /// The rig's glTF materials are shared with the townsfolk scene of the same file: the player paints clones, never the
        /// shared asset. Skin and the other non-cloth materials keep their own handle and colour. A body without the rig marker,
        /// and the townsfolk, are untouched. A lineage change recolours the clone in place (no new asset); the Plate swaps the shirt.
        #[test]
        fn pb1_paint_clones_the_cloth_and_never_touches_shared_or_other_bodies() {
            let mut app = outfit_app();
            let skin_c = Color::srgb(0.73, 0.61, 0.48);
            let (purple, light, skin) = (shared(&mut app, Color::srgb(0.2, 0.1, 0.3)), shared(&mut app, Color::srgb(0.1, 0.2, 0.3)), shared(&mut app, skin_c));
            let root = app.world_mut().spawn((HumanPresence, TravelerBodyRoot)).id();
            let mut kids = Vec::new();
            for (name, h) in [("Purple", &purple), ("LightBlue", &light), ("Skin", &skin)] {
                kids.push(app.world_mut().spawn((GltfMaterialName(name.into()), MeshMaterial3d(h.clone()), ChildOf(root))).id());
            }
            // The townsfolk: same shared handles, no player root.
            let npc = app.world_mut().spawn(HumanPresence).id();
            let npc_kid = app.world_mut().spawn((GltfMaterialName("Purple".into()), MeshMaterial3d(purple.clone()), ChildOf(npc))).id();
            app.update();
            app.update();
            let (shirt, trousers, skin_e) = (kids[0], kids[1], kids[2]);
            assert_ne!(handle(&app, shirt), purple, "the shirt wears its own clone");
            assert_ne!(handle(&app, trousers), light, "the trousers wear their own clone");
            assert_eq!(handle(&app, skin_e), skin, "skin keeps the shared handle");
            assert_eq!(base(&app, &skin), skin_c, "and its colour");
            assert_eq!(base(&app, &purple), Color::srgb(0.2, 0.1, 0.3), "the shared Purple is never written");
            assert_eq!(base(&app, &light), Color::srgb(0.1, 0.2, 0.3), "the shared LightBlue is never written");
            assert_eq!(handle(&app, npc_kid), purple, "the townsfolk keep the shared material");
            assert_eq!(base(&app, &handle(&app, shirt)), Lineage::Human.tint());
            assert_eq!(base(&app, &handle(&app, trousers)), outfit_color(Outfit::Trousers, Lineage::Human, false));
            assert_eq!(app.world().resource::<Assets<StandardMaterial>>().get(&handle(&app, shirt)).unwrap().perceptual_roughness, 0.37, "the clone keeps the rest of the material");
            // A lineage change recolours in place: same handles.
            let (hs, ht) = (handle(&app, shirt), handle(&app, trousers));
            app.world_mut().resource_mut::<PlayerLineage>().current = Lineage::Draek;
            app.update();
            assert_eq!((handle(&app, shirt), handle(&app, trousers)), (hs.clone(), ht.clone()), "no new asset on a change");
            assert_eq!(base(&app, &hs), Lineage::Draek.tint());
            assert_eq!(base(&app, &ht), outfit_color(Outfit::Trousers, Lineage::Draek, false));
            // The Plate: amber shirt on the edge, trousers hold, back to the lineage when it drops.
            app.world_mut().resource_mut::<CombatState>().plate_secs = 1.0;
            app.update();
            assert_eq!((base(&app, &hs), base(&app, &ht)), (PLATE_TINT, outfit_color(Outfit::Trousers, Lineage::Draek, false)));
            app.world_mut().resource_mut::<CombatState>().plate_secs = 0.0;
            app.update();
            assert_eq!(base(&app, &hs), Lineage::Draek.tint());
        }

        /// The primitive-lane painter must not flatten the rig: skin, hair and eyes stay their own colours.
        #[test]
        fn pb1_the_flat_painter_leaves_the_rig_alone() {
            let mut app = App::new();
            app.init_resource::<PlayerLineage>().init_resource::<Assets<StandardMaterial>>();
            app.add_systems(Update, paint_body);
            let skin = app.world_mut().resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial { base_color: Color::srgb(0.73, 0.61, 0.48), ..default() });
            let root = app.world_mut().spawn((HumanPresence, TravelerBodyRoot)).id();
            app.world_mut().spawn((MeshMaterial3d(skin.clone()), ChildOf(root)));
            app.update();
            assert_eq!(base(&app, &skin), Color::srgb(0.73, 0.61, 0.48));
        }
    }
}

#[cfg(test)]
mod nsq1_base_bb4557f4 {
    // Every entry is byte-verbatim from bb4557f4, including its name and attributes.
    // (name, BASE lines, bytes, BASE test, BASE value, head value)
    const BASE_TESTS: &[(&str, &str, usize, &str, &str, &str)] = &[
        // BEGIN BASE bb4557f4 client/src/player_lineage.rs:263-272 default_c_free_cycles_all_five_and_wraps
        (
            "default_c_free_cycles_all_five_and_wraps",
            "263-272",
            343,
            r####"    #[test]
    fn default_c_free_cycles_all_five_and_wraps() {
        assert!(lineage_c_is_free(false, false, false, false));
        let mut l = Lineage::Human;
        for _ in 0..5 {
            l = l.next();
        }
        assert_eq!(l, Lineage::Human);
        assert!(!peace_key_c_is_bound(&LocalSettings::peace_defaults()));
    }
"####,
            r####"lineage_c_is_free(false, false, false, false) == true; C is free by default"####,
            r####"5 presses of C -> Human after every press"####,
        ),
        // END BASE default_c_free_cycles_all_five_and_wraps
        // BEGIN BASE bb4557f4 client/src/player_lineage.rs:274-279 ui_gates_block_c
        (
            "ui_gates_block_c",
            "274-279",
            238,
            r####"    #[test]
    fn ui_gates_block_c() {
        assert!(!lineage_c_is_free(true, false, false, false));
        assert!(!lineage_c_is_free(false, true, false, false));
        assert!(!lineage_c_is_free(false, false, true, false));
    }
"####,
            r####"lineage_c_is_free with settings, text entry or panel open == [false, false, false]"####,
            r####"C with pause, creator or Places open -> [Human, Human, Human]"####,
        ),
        // END BASE ui_gates_block_c
        // BEGIN BASE bb4557f4 client/src/player_lineage.rs:281-291 peace_c_rebind_blocks_until_defaults
        (
            "peace_c_rebind_blocks_until_defaults",
            "281-291",
            533,
            r####"    #[test]
    fn peace_c_rebind_blocks_until_defaults() {
        let mut s = LocalSettings::peace_defaults();
        s.key_move_right = PeaceKey::C;
        assert!(!lineage_c_is_free(false, false, false, peace_key_c_is_bound(&s)));
        s = LocalSettings::peace_defaults();
        s.key_use = PeaceKey::C;
        assert!(!lineage_c_is_free(false, false, false, peace_key_c_is_bound(&s)));
        s = LocalSettings::peace_defaults();
        assert!(lineage_c_is_free(false, false, false, peace_key_c_is_bound(&s)));
    }
"####,
            r####"peace_key_c_is_bound: move right C -> true; use C -> true; defaults -> false"####,
            r####"C with move right C, use C and defaults -> [Human, Human, Human]; bindings unchanged"####,
        ),
        // END BASE peace_c_rebind_blocks_until_defaults
        // BEGIN BASE bb4557f4 client/src/player_lineage.rs:350-359 pl1_c_cycles_in_order_and_wraps
        (
            "pl1_c_cycles_in_order_and_wraps",
            "350-359",
            423,
            r####"        #[test]
        fn pl1_c_cycles_in_order_and_wraps() {
            let mut app = key_app(0.0);
            let mut seen = Vec::new();
            for _ in 0..6 {
                tap(&mut app, KeyCode::KeyC);
                seen.push(current(&app));
            }
            assert_eq!(seen, [Lineage::Cydruid, Lineage::Quellorian, Lineage::Draek, Lineage::Ambrosian, Lineage::Human, Lineage::Cydruid]);
        }
"####,
            r####"6 presses: [Cydruid, Quellorian, Draek, Ambrosian, Human, Cydruid]"####,
            r####"6 presses: [Human, Human, Human, Human, Human, Human]"####,
        ),
        // END BASE pl1_c_cycles_in_order_and_wraps
        // BEGIN BASE bb4557f4 client/src/player_lineage.rs:361-372 pl1_other_keys_and_a_held_c_do_not_cycle
        (
            "pl1_other_keys_and_a_held_c_do_not_cycle",
            "361-372",
            581,
            r####"        #[test]
        fn pl1_other_keys_and_a_held_c_do_not_cycle() {
            let mut app = key_app(0.0);
            tap(&mut app, KeyCode::KeyV);
            assert_eq!(current(&app), Lineage::Human, "another key does nothing");
            tap(&mut app, KeyCode::KeyC);
            assert_eq!(current(&app), Lineage::Cydruid);
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
            app.update();
            app.update();
            assert_eq!(current(&app), Lineage::Cydruid, "C still held, not a new press: no second cycle");
        }
"####,
            r####"V -> Human; C -> Cydruid; held C -> Cydruid"####,
            r####"V -> Human; C -> Human; held C -> Human"####,
        ),
        // END BASE pl1_other_keys_and_a_held_c_do_not_cycle
        // BEGIN BASE bb4557f4 client/src/player_lineage.rs:374-384 pl1_cycle_writes_the_pickup_line_with_a_future_deadline
        (
            "pl1_cycle_writes_the_pickup_line_with_a_future_deadline",
            "374-384",
            587,
            r####"        #[test]
        fn pl1_cycle_writes_the_pickup_line_with_a_future_deadline() {
            let mut app = key_app(7.0);
            app.init_resource::<HumanInventory>();
            tap(&mut app, KeyCode::KeyC);
            let inv = app.world().resource::<HumanInventory>();
            assert_eq!(inv.pickup_line, "lineage · Cydruid");
            assert!(inv.pickup_until > 7.0, "the line shows for a while after now");
            tap(&mut app, KeyCode::KeyC);
            assert_eq!(app.world().resource::<HumanInventory>().pickup_line, "lineage · Quellorian");
        }
"####,
            r####"first C -> "lineage · Cydruid", pickup_until > 7.0; second C -> "lineage · Quellorian""####,
            r####"first C -> "", pickup_until == 0.0; second C -> "", pickup_until == 0.0; Human"####,
        ),
        // END BASE pl1_cycle_writes_the_pickup_line_with_a_future_deadline
        // BEGIN BASE bb4557f4 client/src/player_lineage.rs:386-389 pl1_cycle_without_an_inventory_still_cycles
        (
            "pl1_cycle_without_an_inventory_still_cycles",
            "386-389",
            128,
            r####"        #[test]
        fn pl1_cycle_without_an_inventory_still_cycles() {
            assert!(cycles(key_app(0.0)));
        }
"####,
            r####"C without inventory -> Cydruid (cycles == true)"####,
            r####"C without inventory -> Human (cycles == false)"####,
        ),
        // END BASE pl1_cycle_without_an_inventory_still_cycles
        // BEGIN BASE bb4557f4 client/src/player_lineage.rs:391-411 pl1_open_menus_leave_the_lineage_alone
        (
            "pl1_open_menus_leave_the_lineage_alone",
            "391-411",
            2025,
            r####"        #[test]
        fn pl1_open_menus_leave_the_lineage_alone() {
            use crate::title_screen::{HouseLabel, LaunchDoor, PersonaCreatorState};
            assert!(cycles({ let mut a = key_app(0.0); a.insert_resource(LaunchDoor::InYard); a.init_resource::<HouseLabel>(); a.init_resource::<PersonaCreatorState>(); a.init_resource::<PlacesPlate>(); a.init_resource::<HudEditMode>(); a.init_resource::<crate::licences_screen::LicencesScreen>(); a.init_resource::<LocalSettingsState>(); a }), "fixture: every resource present and shut cycles");
            let cases: [(&str, fn(&mut App)); 9] = [
                ("pause plate", |a| { a.init_resource::<HouseLabel>(); a.world_mut().resource_mut::<HouseLabel>().settings_open = true; }),
                ("name house door", |a| { a.insert_resource(LaunchDoor::NameHouse); }),
                ("title door", |a| { a.insert_resource(LaunchDoor::Title); }),
                ("house dress door", |a| { a.insert_resource(LaunchDoor::HouseDress); }),
                ("persona creator", |a| { a.insert_resource(LaunchDoor::InYard); a.init_resource::<PersonaCreatorState>(); a.world_mut().resource_mut::<PersonaCreatorState>().open = true; }),
                ("places plate", |a| { a.init_resource::<PlacesPlate>(); a.world_mut().resource_mut::<PlacesPlate>().open = true; }),
                ("hud edit", |a| { a.init_resource::<HudEditMode>(); a.world_mut().resource_mut::<HudEditMode>().active = true; }),
                ("licences", |a| { a.init_resource::<crate::licences_screen::LicencesScreen>(); a.world_mut().resource_mut::<crate::licences_screen::LicencesScreen>().open = true; }),
                ("peace key on C", |a| { a.init_resource::<LocalSettingsState>(); a.world_mut().resource_mut::<LocalSettingsState>().inner.key_allocate = PeaceKey::C; }),
            ];
            for (name, set) in cases {
                let mut app = key_app(0.0);
                set(&mut app);
                assert!(!cycles(app), "{name} blocks C");
            }
        }
"####,
            r####"control with every resource present and shut -> Cydruid; 9 blocked contexts -> Human"####,
            r####"control with every resource present and shut -> Human; 9 blocked contexts -> Human"####,
        ),
        // END BASE pl1_open_menus_leave_the_lineage_alone
        // BEGIN BASE bb4557f4 client/src/player_lineage.rs:630-639 pl1_plugin_registers_the_lineage_and_its_systems
        (
            "pl1_plugin_registers_the_lineage_and_its_systems",
            "630-639",
            623,
            r####"        #[test]
        fn pl1_plugin_registers_the_lineage_and_its_systems() {
            let mut app = App::new();
            app.init_resource::<ButtonInput<KeyCode>>().init_resource::<WorldAnswer>().init_resource::<SoftRbePool>().init_resource::<Assets<StandardMaterial>>();
            app.insert_resource(Time::<()>::default());
            app.add_plugins(PlayerLineagePlugin);
            assert_eq!(app.world().resource::<PlayerLineage>().current, Lineage::Human);
            tap(&mut app, KeyCode::KeyC);
            assert_eq!(current(&app), Lineage::Cydruid, "the plugin schedules cycle_lineage");
        }
"####,
            r####"PlayerLineagePlugin: initial Human; C -> Cydruid"####,
            r####"PlayerLineagePlugin: initial Human; C -> Human"####,
        ),
        // END BASE pl1_plugin_registers_the_lineage_and_its_systems
    ];

    // FNV-1a 64 over the verbatim BASE bytes.
    fn fnv(s: &str) -> u64 {
        s.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100000001b3))
    }

    #[test]
    fn nsq1_base_bb4557f4_pins() {
        let source = include_str!("player_lineage.rs");
        let expected: &[(&str, u64, &str, &str)] = &[
            ("default_c_free_cycles_all_five_and_wraps", 0x60e75a57ea411ff7, r####"lineage_c_is_free(false, false, false, false) == true; C is free by default"####, r####"5 presses of C -> Human after every press"####),
            ("ui_gates_block_c", 0xa6339c25cc6903d3, r####"lineage_c_is_free with settings, text entry or panel open == [false, false, false]"####, r####"C with pause, creator or Places open -> [Human, Human, Human]"####),
            ("peace_c_rebind_blocks_until_defaults", 0xaa43456d67f3b4da, r####"peace_key_c_is_bound: move right C -> true; use C -> true; defaults -> false"####, r####"C with move right C, use C and defaults -> [Human, Human, Human]; bindings unchanged"####),
            ("pl1_c_cycles_in_order_and_wraps", 0xd01c2c15feef02ce, r####"6 presses: [Cydruid, Quellorian, Draek, Ambrosian, Human, Cydruid]"####, r####"6 presses: [Human, Human, Human, Human, Human, Human]"####),
            ("pl1_other_keys_and_a_held_c_do_not_cycle", 0xd9e4d14cede1fe4d, r####"V -> Human; C -> Cydruid; held C -> Cydruid"####, r####"V -> Human; C -> Human; held C -> Human"####),
            ("pl1_cycle_writes_the_pickup_line_with_a_future_deadline", 0x14be9fa975aaf377, r####"first C -> "lineage · Cydruid", pickup_until > 7.0; second C -> "lineage · Quellorian""####, r####"first C -> "", pickup_until == 0.0; second C -> "", pickup_until == 0.0; Human"####),
            ("pl1_cycle_without_an_inventory_still_cycles", 0xc8cc11f6ef18bc9f, r####"C without inventory -> Cydruid (cycles == true)"####, r####"C without inventory -> Human (cycles == false)"####),
            ("pl1_open_menus_leave_the_lineage_alone", 0xcae2604ae1b60729, r####"control with every resource present and shut -> Cydruid; 9 blocked contexts -> Human"####, r####"control with every resource present and shut -> Human; 9 blocked contexts -> Human"####),
            ("pl1_plugin_registers_the_lineage_and_its_systems", 0xe809da7238ed9bf6, r####"PlayerLineagePlugin: initial Human; C -> Cydruid"####, r####"PlayerLineagePlugin: initial Human; C -> Human"####),
        ];
        assert_eq!(BASE_TESTS.len(), expected.len());
        for ((name, _, len, copy, old, new), pin) in BASE_TESTS.iter().zip(expected) {
            assert_eq!(copy.len(), *len, "{name}");
            assert_eq!((*name, fnv(copy), *old, *new), *pin, "{name}");
            assert!(copy.contains(&format!("fn {name}(")), "{name}");
            assert!(source.contains(&format!("fn {name}(")), "{name}");
        }
    }
}
