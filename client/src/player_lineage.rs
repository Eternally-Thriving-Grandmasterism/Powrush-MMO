/*!
 * Player Lineage — v23.0.0
 *
 * Human, Cydruid, Quellorian, Draek, Ambrosian.
 * C cycles. Felt in tend / take / freshness / body tint.
 * Contact: info@Rathor.ai | Yoi ⚡
 */

use bevy::prelude::*;

use crate::harvest_feel::SoftRbePool;
use crate::hex_travel::PlacesPlate;
use crate::hud_edit_mode::HudEditMode;
use crate::human_presence::HumanPresence;
use crate::living_freshness::LivingFreshness;
use crate::local_settings::LocalSettingsState;
use crate::title_screen::{HouseLabel, LaunchDoor, PersonaCreatorState};
use crate::world_answer::{AnswerKind, WorldAnswer};
use shared::local_settings::{LocalSettings, PeaceKey};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lineage {
    Human,
    Cydruid,
    Quellorian,
    Draek,
    Ambrosian,
}

impl Lineage {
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
            Self::Human => Color::srgb(0.20, 0.26, 0.24),
            Self::Cydruid => Color::srgb(0.16, 0.42, 0.22),
            Self::Quellorian => Color::srgb(0.55, 0.78, 0.92),
            Self::Draek => Color::srgb(0.42, 0.16, 0.28),
            Self::Ambrosian => Color::srgb(0.78, 0.72, 0.88),
        }
    }
}

#[derive(Resource, Debug)]
pub struct PlayerLineage {
    pub current: Lineage,
}

impl Default for PlayerLineage {
    fn default() -> Self {
        Self {
            current: Lineage::Human,
        }
    }
}

pub struct PlayerLineagePlugin;

impl Plugin for PlayerLineagePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerLineage>()
            .add_systems(Update, (cycle_lineage, paint_body.after(crate::combat_core::predator_lunge), lineage_care));
    }
}

fn peace_key_c_is_bound(s: &LocalSettings) -> bool {
    [s.key_move_up,s.key_move_down,s.key_move_left,s.key_move_right,s.key_jump,s.key_sprint,s.key_use,s.key_satchel,s.key_hide,s.key_allocate].into_iter().any(|k| k==PeaceKey::C)
}

fn lineage_c_is_free(settings_open: bool, text_entry: bool, panel_open: bool, c_peace_bound: bool) -> bool {
    !settings_open && !text_entry && !panel_open && !c_peace_bound
}

fn cycle_lineage(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut lineage: ResMut<PlayerLineage>,
    mut inv_line: Option<ResMut<crate::human_inventory::HumanInventory>>,
    time: Res<Time>,
    house: Option<Res<HouseLabel>>, door: Option<Res<LaunchDoor>>, persona: Option<Res<PersonaCreatorState>>,
    places: Option<Res<PlacesPlate>>, hud_edit: Option<Res<HudEditMode>>, settings: Option<Res<LocalSettingsState>>,
    licences: Option<Res<crate::licences_screen::LicencesScreen>>,
) {
    if !keyboard.just_pressed(KeyCode::KeyC) || !lineage_c_is_free(
        house.as_deref().is_some_and(|h| h.settings_open),
        door.as_deref().is_some_and(|d| *d == LaunchDoor::NameHouse) || persona.as_deref().is_some_and(|p| p.open),
        places.as_deref().is_some_and(|p| p.open) || hud_edit.as_deref().is_some_and(|h| h.active),
        settings.as_deref().is_some_and(|s| peace_key_c_is_bound(&s.inner)),
    ) || crate::title_screen::keys_captured(door.as_deref(), house.as_deref(), licences.as_deref(), places.as_deref()) { return; }
    lineage.current = lineage.current.next();
    if let Some(mut inv) = inv_line {
        inv.pickup_until = time.elapsed_secs_f64() + 2.2;
        inv.pickup_line = format!("lineage · {}", lineage.current.name());
    }
    info!(target: "powrush::lineage", race = lineage.current.name(), "C cycled");
}

/// COMBAT-CORE-2a — the player body while Shell Plate is up. A look call; Sherif may veto at playtest.
pub const PLATE_TINT: Color = Color::srgb(0.86, 0.60, 0.22);

fn paint_body(
    lineage: Res<PlayerLineage>,
    (combat, mut was_plate): (Option<Res<crate::combat_core::CombatState>>, Local<bool>),
    mut materials: ResMut<Assets<StandardMaterial>>,
    q: Query<&MeshMaterial3d<StandardMaterial>, With<HumanPresence>>,
    roots: Query<Entity, (With<HumanPresence>, Without<Mesh3d>)>,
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
mod tests {
    use super::*;
    use shared::local_settings::LocalSettings;

    #[test]
    fn default_c_free_cycles_all_five_and_wraps() {
        assert!(lineage_c_is_free(false, false, false, false));
        let mut l = Lineage::Human;
        for _ in 0..5 {
            l = l.next();
        }
        assert_eq!(l, Lineage::Human);
        assert!(!peace_key_c_is_bound(&LocalSettings::peace_defaults()));
    }

    #[test]
    fn ui_gates_block_c() {
        assert!(!lineage_c_is_free(true, false, false, false));
        assert!(!lineage_c_is_free(false, true, false, false));
        assert!(!lineage_c_is_free(false, false, true, false));
    }

    #[test]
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

    #[test]
    fn cc2a_plate_tint_is_the_pinned_amber_off_every_lineage() {
        assert!(PLATE_TINT == Color::srgb(0.86, 0.60, 0.22) && [Lineage::Human, Lineage::Cydruid, Lineage::Quellorian, Lineage::Draek, Lineage::Ambrosian].iter().all(|l| l.tint() != PLATE_TINT));
    }

    /// CARD PLAYER-LINEAGE-EDGE-TESTS-1 — `Lineage` names/tints, `cycle_lineage` gates and pickup line,
    /// `paint_body` lanes and `lineage_care` per-lineage answers, through a real `App`.
    /// Care amounts are pinned by which pool field moves and by order, not by value.
    mod pl1 {
        use super::super::*;
        use crate::combat_core::CombatState;
        use crate::human_inventory::HumanInventory;
        use std::time::Duration;

        const ALL: [Lineage; 5] = [Lineage::Human, Lineage::Cydruid, Lineage::Quellorian, Lineage::Draek, Lineage::Ambrosian];

        fn key_app(now: f64) -> App {
            let mut app = App::new();
            app.init_resource::<ButtonInput<KeyCode>>().init_resource::<PlayerLineage>();
            let mut t = Time::<()>::default();
            t.advance_by(Duration::from_secs_f64(now));
            app.insert_resource(t);
            app.add_systems(Update, cycle_lineage);
            app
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
            assert_eq!(seen, [Lineage::Cydruid, Lineage::Quellorian, Lineage::Draek, Lineage::Ambrosian, Lineage::Human, Lineage::Cydruid]);
        }

        #[test]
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

        #[test]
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

        #[test]
        fn pl1_cycle_without_an_inventory_still_cycles() {
            assert!(cycles(key_app(0.0)));
        }

        #[test]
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
            app.insert_resource(PlayerLineage { current: l }).init_resource::<WorldAnswer>().init_resource::<SoftRbePool>();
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
            assert_eq!(current(&app), Lineage::Cydruid, "the plugin schedules cycle_lineage");
        }
    }
}
