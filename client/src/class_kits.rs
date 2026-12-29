//! CLASS-KIT-1 — your class decides your kit on keys 1 to 4 (Sherif Q4 c); finds only add power inside that kit.
//! Legionnaire plays the Bulwark kit (Strike, Plate, Wall); Vaultlance plays the Striker kit (Strike, Line lance, Step).
//! Every other class, and Unset, keeps today's keys (Strike, Plate, Wall) until its own card lands.
//! Readiness (Q3 a): each key's tip line is bright when ready and dim when not. No ring, no timer, no number, no banned word.
use bevy::prelude::*;
use shared::hex_travel::PlaceId;
use shared::persona::{ClassChoice, ClassKit};

use crate::combat_core::{fight_home, fight_present, fire_allowed, CombatState, Predator, HEALTH, LUNGE_TELL_COLOR};
use crate::hex_travel::HexTravelState;
use crate::human_presence::{HumanPresence, SoftPresence};
use crate::input::PlayerInput;

/// What a key does for the live kit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KeyAction { Strike, Plate, Wall, Lance, Step, Empty }

/// The kit a class plays today. Only the two first classes are live (CLASS-KIT-1); the others are follow-up cards.
pub fn live_kit(class: ClassChoice) -> Option<ClassKit> {
    match class {
        ClassChoice::Legionnaire => Some(ClassKit::Bulwark),
        ClassChoice::Vaultlance => Some(ClassKit::Striker),
        _ => None,
    }
}
/// Keys 1 to 4 for a kit. No live kit keeps today's keys, so no class loses Plate or Wall.
pub fn key_actions(kit: Option<ClassKit>) -> [KeyAction; 4] {
    match kit {
        Some(ClassKit::Striker) => [KeyAction::Strike, KeyAction::Lance, KeyAction::Step, KeyAction::Empty],
        _ => [KeyAction::Strike, KeyAction::Plate, KeyAction::Wall, KeyAction::Empty],
    }
}

/// LEVEL-3-GOAL-1 — keys 2 and 3 open at this Combat level (LEVELS_CANON R3: levels unlock access, not raw stats). Below it the kit
/// is the Strike alone, and the tip shows only the strike line. Council placeholder for playtest.
pub const KIT_KEYS_LEVEL: u32 = 3;
pub const fn keys_open(combat_level: u32) -> bool { combat_level >= KIT_KEYS_LEVEL }
/// LEVEL-3-GOAL-1 — the kit's keys with 2 and 3 left empty while they are not open yet. The class still decides what they are.
pub fn open_keys(keys: [KeyAction; 4], open: bool) -> [KeyAction; 4] {
    if open { keys } else { [keys[0], KeyAction::Empty, KeyAction::Empty, keys[3]] }
}
/// LEVEL-3-GOAL-1 — the level-up toast's second line when Level 3 opens keys 2 and 3: "Combat · Plate and Wall learned" (the class's
/// own keys). Only at the Combat level that opens them, and never for a save that kept them (the grandfather rule), so it shows once.
pub fn keys_learned_sub(skill: usize, level: u32, kit: &KitState) -> Option<String> {
    if skill != crate::skill_xp::COMBAT || level != KIT_KEYS_LEVEL || kit.keys_kept { return None; }
    let keys = key_actions(live_kit(kit.class));
    Some(format!("{} · {} and {} learned", crate::level_up::toast_sub(skill), key_name(keys[1]), key_name(keys[2])))
}

/// COMBAT_AND_PVP.md:455 "Line lance, air-true, 0.4 s, 20" (air-true: a jump does not dodge it). The plate says it in plain words.
pub const LANCE_TELL_SECS: f32 = 0.4;
pub const LANCE_HIT: u32 = 20;
/// COUNCIL CHOICE (proposal): the lance line is 8 m long and 1.2 m wide; it rests 2 s after it fires.
pub const LANCE_LEN_M: f32 = 8.0;
pub const LANCE_HALF_W: f32 = 0.6;
pub const LANCE_REST_SECS: f32 = 2.0;
/// COMBAT_AND_PVP.md:455 "Step, 6 m, no damage". COUNCIL CHOICE (proposal): it rests 3 s.
pub const STEP_M: f32 = 6.0;
pub const STEP_REST_SECS: f32 = 3.0;
/// The body the line must touch (the Prowler capsule radius).
pub const TARGET_RADIUS: f32 = 0.35;
/// Q4 c — the Shell find no longer grants a kit; inside a kit with Plate it holds Plate 0.5 s longer (proposal). No damage number changes.
pub const SHELL_PLATE_BONUS_SECS: f32 = 0.5;
/// Only the Bulwark kit (Legionnaire) gets it; classes still on today's keys keep Plate exactly as before.
pub fn shell_plate_bonus(shell: bool, kit: Option<ClassKit>) -> f32 {
    if shell && kit == Some(ClassKit::Bulwark) && key_actions(kit).contains(&KeyAction::Plate) { SHELL_PLATE_BONUS_SECS } else { 0.0 }
}

/// Does a line shot from from along dir touch a body at target? A ground line misses an airborne body unless air-true.
/// (The lance is air-true, so a jump does not dodge it.)
pub fn line_hits(from: Vec2, dir: Vec2, target: Vec2, airborne: bool, air_true: bool) -> bool {
    if airborne && !air_true { return false; }
    let d = dir.normalize_or_zero();
    if d == Vec2::ZERO { return false; }
    let rel = target - from;
    let along = rel.dot(d);
    let across = (rel - d * along).length();
    (0.0..=LANCE_LEN_M + TARGET_RADIUS).contains(&along) && across <= LANCE_HALF_W + TARGET_RADIUS
}
/// The lance adds its 20 (scaled by the area's pool like a strike) but never takes the last point: the Strike finishes a fight,
/// so the defeat, the clear and the loot keep their one path.
pub fn lance_taken(taken: u32, div: u32) -> u32 {
    if taken >= HEALTH - 1 { return taken; }
    taken.saturating_add(LANCE_HIT * div.max(1)).min(HEALTH - 1)
}
/// Where a Step lands, kept inside the play square.
pub fn step_to(pos: Vec2, dir: Vec2) -> Vec2 {
    let lim = crate::terrain::PLAY_HALF - 1.0;
    (pos + dir.normalize_or_zero() * STEP_M).clamp(Vec2::splat(-lim), Vec2::splat(lim))
}

/// The live kit and its key clocks (game time).
#[derive(Resource, Default, Debug, Clone, Copy)]
pub struct KitState {
    pub class: ClassChoice,
    pub lance_fire_at: Option<f64>,
    pub lance_from: Vec2,
    pub lance_dir: Vec2,
    pub lance_ready_at: f64,
    pub step_ready_at: f64,
    pub lances_landed: u32,
    pub steps: u32,
    /// LEVEL-3-GOAL-1: keys 2 and 3 are not open yet (Combat below KIT_KEYS_LEVEL). Default open, so a world with no skills keeps today's keys.
    pub keys_closed: bool,
    /// LEVEL-3-GOAL-1 grandfather rule: a save written before keys 2 and 3 waited for Level 3 keeps them open at any level.
    pub keys_kept: bool,
}
impl KitState {
    pub fn keys(&self) -> [KeyAction; 4] { open_keys(key_actions(live_kit(self.class)), !self.keys_closed) }
}
/// Q3 a — is this key ready now? The Strike is always ready; Plate and Wall while not standing; Lance and Step after their rest.
pub fn key_ready(action: KeyAction, combat: &CombatState, kit: &KitState, now: f64) -> bool {
    match action {
        KeyAction::Strike => true,
        KeyAction::Plate => combat.plate_secs <= 0.0,
        KeyAction::Wall => combat.wall_secs <= 0.0,
        KeyAction::Lance => kit.lance_fire_at.is_none() && shared::sim_step::cooldown_ready(now, kit.lance_ready_at),
        KeyAction::Step => shared::sim_step::cooldown_ready(now, kit.step_ready_at),
        KeyAction::Empty => false,
    }
}
/// The tip line for a key. Plate, Wall, Line lance and Step are COMBAT_AND_PVP.md:455-456 verbatim.
pub fn key_line(action: KeyAction) -> &'static str {
    match action {
        KeyAction::Strike => "Strike: left click, right trigger or 1",
        KeyAction::Plate => "Plate, 3 s, incoming damage reduced by 30%.",
        KeyAction::Wall => "Wall, 4 m, 4 s, blocks shots.",
        KeyAction::Lance => "Line lance, hits the whole line, jumping or not, after 0.4 s, 20.",
        KeyAction::Step => "Step, 6 m, no damage.",
        KeyAction::Empty => "",
    }
}
/// A key's full line: the same as key_line, but Plate states its true length when a Shell adds to it (3.5 s inside Bulwark).
/// FIGHT-HUD-1: the fight tip shows key_name instead, so this full line is no longer on the tip.
pub fn key_text(action: KeyAction, plate_bonus: f32) -> String {
    if action == KeyAction::Plate && plate_bonus > 0.0 {
        return format!("Plate, {:.1} s, incoming damage reduced by 30%.", crate::combat_core::PLATE_SECS + plate_bonus);
    }
    key_line(action).to_string()
}
/// FIGHT-HUD-1: a key's short name for the fight tip's second line (UI-DOCTRINE-1: two lines, 44 characters).
pub fn key_name(action: KeyAction) -> &'static str {
    match action {
        KeyAction::Strike => "Strike",
        KeyAction::Plate => "Plate",
        KeyAction::Wall => "Wall",
        KeyAction::Lance => "Lance",
        KeyAction::Step => "Step",
        KeyAction::Empty => "",
    }
}
/// FIGHT-HUD-1: the tip span for key slot 1 or 2, by its key number: slot 1 opens line two ("2 Plate"),
/// slot 2 follows on that line (" · 3 Wall"). Empty for an empty key.
pub fn tip_span(slot: usize, action: KeyAction) -> String {
    let name = key_name(action);
    if name.is_empty() { return String::new(); }
    format!("{}{} {name}", if slot <= 1 { "\n" } else { " · " }, slot + 1)
}
/// Bright when ready, dim when not (Q3 a).
pub fn ready_tint(base: Color, ready: bool) -> Color { if ready { base } else { base.with_alpha(0.38) } }

/// One AbilityTip line for key slot (1 or 2); slot 0 is the root text.
#[derive(Component, Debug, Clone, Copy)]
pub struct KitTipLine(pub usize);
/// The lance's ground line, shown only during its tell.
#[derive(Component)]
pub struct LanceTell;

pub struct ClassKitsPlugin;
impl Plugin for ClassKitsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<KitState>()
            .add_systems(Startup, spawn_lance_tell)
            .add_systems(Update, sync_class)
            .add_systems(Update, sync_key_level.before(crate::combat_core::combat_fire)) // LEVEL-3-GOAL-1
            .add_systems(Update, (kit_keys, lance_tell_show, kit_tip_lines).chain().after(crate::combat_core::combat_fire).after(sync_class));
    }
}

fn sync_class(persona: Option<Res<crate::title_screen::PersonaCreatorState>>, mut kit: ResMut<KitState>) {
    let Some(p) = persona else { return };
    if p.is_changed() {
        let class = crate::title_screen::effective_class(&p);
        if kit.class != class { kit.class = class; }
    }
}

/// LEVEL-3-GOAL-1 — keys 2 and 3 follow the Combat level; compare before write. No skills resource, or a kept save, leaves them open.
pub(crate) fn sync_key_level(skills: Option<Res<crate::skill_xp::SkillXp>>, mut kit: ResMut<KitState>) {
    let closed = !kit.keys_kept && skills.is_some_and(|s| !keys_open(crate::skill_xp::level_for_xp(s.xp[crate::skill_xp::COMBAT])));
    if kit.keys_closed != closed { kit.keys_closed = closed; }
}

fn spawn_lance_tell(mut commands: Commands, (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>)) {
    // Reuses the lunge tell's colour and unlit style: no new colour.
    let mesh = meshes.add(Cuboid::new(LANCE_HALF_W * 2.0, 0.02, LANCE_LEN_M));
    let material = materials.add(StandardMaterial { base_color: LUNGE_TELL_COLOR, unlit: true, ..default() });
    commands.spawn((Mesh3d(mesh), MeshMaterial3d(material), Transform::default(), Visibility::Hidden, LanceTell));
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn kit_keys(
    time: Res<Time>,
    mut kit: ResMut<KitState>,
    mut combat: ResMut<CombatState>,
    input: Option<Res<PlayerInput>>,
    travel: Option<Res<HexTravelState>>,
    mut presence: Option<ResMut<SoftPresence>>,
    body: Query<&Transform, (With<HumanPresence>, Without<Predator>)>,
    pred: Query<&Transform, With<Predator>>,
    mut cmd: Commands,
    (mut skills, diff, runs): (Option<ResMut<crate::skill_xp::SkillXp>>, Option<Res<crate::difficulty::AreaDifficulty>>, Option<Res<crate::run_ledger::RunLedger>>),
    mut aim: Option<ResMut<crate::aim_assist::AimAssistState>>, // AIM-ASSIST-1
) {
    let now = time.elapsed_secs_f64();
    let keys = kit.keys();
    let place = travel.as_deref().map_or(PlaceId::Heartwood, |t| t.current);
    let allowed = !combat.digits_blocked && combat.strike_terms.is_some_and(|t| fire_allowed(t.0, t.1, t.2, t.3)); // panels open: the digits are theirs
    let slot = input.as_deref().and_then(|i| i.ability_slot).map(|s| s as usize);
    let Some(p) = presence.as_deref_mut() else { return };
    let at = Vec2::new(p.position.x, p.position.z);
    let facing = body.iter().next().map(|t| { let f = t.rotation * Vec3::Z; Vec2::new(f.x, f.z) }).unwrap_or(Vec2::Y);
    let home = pred.iter().next().map(|t| Vec2::new(t.translation.x, t.translation.z)).unwrap_or(Vec2::from_array(fight_home(place)));
    if let (true, Some(s)) = (allowed, slot) {
        match keys.get(s) {
            Some(KeyAction::Lance) if key_ready(KeyAction::Lance, &combat, &kit, now) => {
                // AIM-ASSIST-1: the Line lance is an AssistedSkillshot. With aim assist on, a
                // locked target inside the bounded cone gets the cast-time snap; with no lock it
                // flies along the body's facing.
                // With aim assist Off it is a pure manual skill shot along the body's facing.
                // The direction is fixed here at cast time; the lance flies straight afterwards.
                let assisted = aim
                    .as_deref()
                    .is_none_or(|a| a.level() != crate::aim_assist::AimAssistLevel::Off);
                let lock = aim.as_deref().and_then(|a| a.lock);
                let dir = if !assisted {
                    facing
                } else if let Some(l) = lock {
                    let d = crate::aim_assist::resolve_cast_dir(
                        crate::aim_assist::CastClass::AssistedSkillshot,
                        at,
                        facing,
                        Some(l),
                    );
                    if let Some(a) = aim.as_deref_mut() {
                        a.snaps = a.snaps.wrapping_add(1);
                    }
                    d
                } else {
                    facing
                };
                kit.lance_fire_at = Some(now + f64::from(LANCE_TELL_SECS));
                (kit.lance_from, kit.lance_dir) = (at, dir.normalize_or_zero());
                kit.lance_ready_at = now + f64::from(LANCE_TELL_SECS + LANCE_REST_SECS);
            }
            Some(KeyAction::Step) if key_ready(KeyAction::Step, &combat, &kit, now) => {
                let to = step_to(at, facing); // along the body's facing (it turns with movement)
                (p.position.x, p.position.z) = (to.x, to.y);
                kit.step_ready_at = now + f64::from(STEP_REST_SECS);
                kit.steps = kit.steps.wrapping_add(1);
            }
            _ => {}
        }
    }
    if let Some(t) = kit.lance_fire_at.filter(|t| now >= *t) {
        kit.lance_fire_at = None;
        let alive = fight_present(place) && combat.predator_taken < HEALTH;
        if alive && line_hits(kit.lance_from, kit.lance_dir, home, false, true) {
            let before = combat.predator_taken;
            combat.predator_taken = lance_taken(before, combat.div());
            if combat.predator_taken > before {
                kit.lances_landed = kit.lances_landed.wrapping_add(1);
                crate::combat_text::hook_after_fire(&mut cmd, place, before / combat.div(), combat.predator_taken / combat.div(), true, p.position);
                // HIT-XP-1 (Core RETURN 7677214222): the lance pays every foe on its line through the same hit-XP book as a strike.
                if let Some(skills) = skills.as_deref_mut() {
                    let div = combat.div();
                    if before == 0 { combat.hit_xp.new_foe(); }
                    let tier = diff.as_deref().map_or(crate::difficulty::DifficultyTier::Sheltered, |d| d.tier(place));
                    let row = runs.as_deref().and_then(|r| r.row(place, tier));
                    combat.hit_clock = now;
                    let mut paid = combat.hit_xp.foe_paid;
                    let prowler = crate::combat_core::LineFoe { kind: crate::hit_xp::FoeKind::Hostile, paid: &mut paid, dealt: LANCE_HIT * div, max: HEALTH, worth: crate::hit_xp::foe_worth(HEALTH / div) };
                    let (gained, level) = crate::combat_core::line_hits_paid(&mut combat.hit_xp, skills, &mut [prowler], now, tier, row);
                    combat.hit_xp.foe_paid = paid;
                    crate::combat_text::hook_xp(&mut cmd, gained, p.position);
                    if let Some(l) = level { crate::level_up::push_level_up(&mut cmd, crate::skill_xp::COMBAT, l); }
                }
            }
        }
        let _ = t;
    }
}

fn lance_tell_show(kit: Res<KitState>, mut tell: Query<(&mut Transform, &mut Visibility), With<LanceTell>>) {
    for (mut t, mut vis) in &mut tell {
        let on = kit.lance_fire_at.is_some();
        if on {
            let mid = kit.lance_from + kit.lance_dir * (LANCE_LEN_M * 0.5);
            let want = Transform::from_xyz(mid.x, 0.03, mid.y).with_rotation(Quat::from_rotation_y(kit.lance_dir.x.atan2(kit.lance_dir.y)));
            if *t != want { *t = want; }
        }
        vis.set_if_neq(if on { Visibility::Visible } else { Visibility::Hidden });
    }
}

fn kit_tip_lines(time: Res<Time>, kit: Res<KitState>, combat: Res<CombatState>, mut lines: Query<(&KitTipLine, &mut TextSpan, &mut TextColor)>) {
    let (keys, now) = (kit.keys(), time.elapsed_secs_f64());
    for (line, mut span, mut color) in &mut lines {
        let action = keys[line.0.min(3)];
        let want = tip_span(line.0, action);
        if span.0 != want { span.0 = want; }
        let tint = ready_tint(crate::ui_kit::TITLE_TEXT_PRIMARY, key_ready(action, &combat, &kit, now));
        if color.0 != tint { color.0 = tint; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [ClassChoice; 7] = [ClassChoice::Unset, ClassChoice::Legionnaire, ClassChoice::Arcblade, ClassChoice::Vaultlance, ClassChoice::Resonator, ClassChoice::Harrier, ClassChoice::Hearthkeeper];

    /// LEVEL-3-GOAL-1 L3G-K1 — keys 2 and 3 open at Combat Level 3 for every class; below it the kit is the Strike alone, the class still
    /// decides what 2 and 3 are, and an unopened key leaves no tip span (no greyed key).
    #[test]
    fn l3g_k1_keys_two_and_three_open_at_level_three_for_every_class() {
        assert_eq!([0, 1, 2, 3, 4, 50].map(keys_open), [false, false, false, true, true, true]);
        for class in ALL {
            let full = key_actions(live_kit(class));
            assert_eq!(open_keys(full, true), full, "{class:?}");
            assert_eq!(open_keys(full, false), [KeyAction::Strike, KeyAction::Empty, KeyAction::Empty, full[3]], "{class:?}");
            let shut = KitState { class, keys_closed: true, ..Default::default() };
            assert_eq!(shut.keys(), open_keys(full, false), "{class:?}");
            assert_eq!(KitState { class, ..Default::default() }.keys(), full, "{class:?}: default open");
            assert_eq!((tip_span(1, shut.keys()[1]), tip_span(2, shut.keys()[2])), (String::new(), String::new()), "{class:?}: nothing to grey");
            assert!(!key_ready(shut.keys()[1], &CombatState::default(), &shut, 0.0));
        }
    }

    /// LEVEL-3-GOAL-1 L3G-K2 — the live kit follows the Combat level: shut at Level 1 and 2, open from Level 3, open with no skills.
    #[test]
    fn l3g_k2_the_kit_follows_the_combat_level() {
        use bevy::ecs::system::RunSystemOnce;
        let mut app = App::new();
        app.init_resource::<KitState>();
        let at = |app: &mut App, xp: Option<u32>| {
            match xp {
                Some(x) => { let mut s = crate::skill_xp::SkillXp::default(); s.xp[crate::skill_xp::COMBAT] = x; app.insert_resource(s); }
                None => { app.world_mut().remove_resource::<crate::skill_xp::SkillXp>(); }
            }
            app.world_mut().run_system_once(sync_key_level).unwrap();
            app.world().resource::<KitState>().keys_closed
        };
        let l3 = crate::skill_xp::xp_for_level(KIT_KEYS_LEVEL);
        assert!(at(&mut app, Some(0)) && at(&mut app, Some(crate::skill_xp::xp_for_level(2))) && at(&mut app, Some(l3 - 1)), "shut below Level 3");
        assert!(!at(&mut app, Some(l3)) && !at(&mut app, Some(crate::skill_xp::XP_CAP)), "open from Level 3");
        assert!(at(&mut app, Some(0)), "shut again on a Level 1 save");
        assert!(!at(&mut app, None), "no skills: today's keys");
    }

    /// LEVEL-3-GOAL-1 L3G-K3 — the grandfather rule: a kept save has keys 2 and 3 at Level 2. The learned line shows only at the Combat
    /// level that opens them, names the class's own keys, never shows for a kept save, and stays inside the doctrine.
    #[test]
    fn l3g_k3_a_kept_save_keeps_the_keys_and_the_learned_line_shows_once() {
        use bevy::ecs::system::RunSystemOnce;
        let combat = crate::skill_xp::COMBAT;
        for kept in [false, true] {
            let mut app = App::new();
            app.insert_resource(KitState { keys_kept: kept, ..Default::default() });
            let mut s = crate::skill_xp::SkillXp::default();
            s.xp[combat] = crate::skill_xp::xp_for_level(2);
            app.insert_resource(s);
            app.world_mut().run_system_once(sync_key_level).unwrap();
            let keys = app.world().resource::<KitState>().keys();
            let want = if kept { [KeyAction::Plate, KeyAction::Wall] } else { [KeyAction::Empty, KeyAction::Empty] };
            assert_eq!([keys[1], keys[2]], want, "kept {kept}");
        }
        let unset = KitState::default();
        let vault = KitState { class: ClassChoice::Vaultlance, ..Default::default() };
        assert_eq!(keys_learned_sub(combat, 3, &unset).as_deref(), Some("Combat · Plate and Wall learned"));
        assert_eq!(keys_learned_sub(combat, 3, &vault).as_deref(), Some("Combat · Lance and Step learned"));
        for class in ALL {
            let line = keys_learned_sub(combat, KIT_KEYS_LEVEL, &KitState { class, ..Default::default() }).unwrap();
            assert!(line.chars().count() <= 44 && line.split_whitespace().count() <= 6, "{line}");
        }
        assert_eq!([2, 4].map(|l| keys_learned_sub(combat, l, &unset)), [None, None], "only the level that opens them");
        assert_eq!(keys_learned_sub(combat, 3, &KitState { keys_kept: true, ..Default::default() }), None, "a kept save learned nothing new");
        assert_eq!(keys_learned_sub(0, 3, &unset), None, "another skill's Level 3");
    }

    /// LEVEL-3-GOAL-1 L3G-F1 — the Threshold Sentry stays fair at Level 2 with no Wall: keys 2 and 3 are empty, a jump still dodges every
    /// shot, it takes 8 grounded shots (20 s in its reach) to fall, and the wake spot is outside its reach.
    #[test]
    fn l3g_f1_the_sentry_is_fair_at_level_two_without_the_wall() {
        use crate::droid::{shot_step, DroidState, DROID_HOME, DROID_REACH, DROID_SHOT_SECS};
        let shut = KitState { keys_closed: true, ..Default::default() };
        assert!(!shut.keys().contains(&KeyAction::Wall) && !shut.keys().contains(&KeyAction::Plate));
        let fall = |grounded: bool| {
            let (mut s, mut taken, mut t) = (DroidState::default(), 0u32, 0.0f32);
            while taken < HEALTH && t < 120.0 { shot_step(&mut s, &mut taken, 0.05, true, true, grounded, crate::difficulty::DifficultyTier::Sheltered); t += 0.05; }
            (taken, t)
        };
        let (taken, secs) = fall(true);
        assert!(taken >= HEALTH && secs >= 8.0 * DROID_SHOT_SECS - 0.1, "grounded: {secs} s to fall");
        assert_eq!(fall(false).0, 0, "a jump dodges every shot");
        let wake = Vec2::from_array(crate::combat_core::HEARTWOOD_ENTRANCE);
        assert!(wake.distance(Vec2::from_array(DROID_HOME)) > DROID_REACH, "the wake is out of its reach");
    }

    #[test]
    fn ck1_class_decides_the_keys_and_other_classes_keep_todays() {
        assert_eq!(key_actions(live_kit(ClassChoice::Legionnaire)), [KeyAction::Strike, KeyAction::Plate, KeyAction::Wall, KeyAction::Empty]);
        assert_eq!(key_actions(live_kit(ClassChoice::Vaultlance)), [KeyAction::Strike, KeyAction::Lance, KeyAction::Step, KeyAction::Empty]);
        assert_eq!(live_kit(ClassChoice::Unset), None, "class Unset has no kit");
        for c in ALL {
            let k = key_actions(live_kit(c));
            assert_eq!(k[0], KeyAction::Strike, "{c:?}: key 1 is always the strike");
            if !matches!(c, ClassChoice::Vaultlance) { assert_eq!(k, key_actions(None), "{c:?} keeps today's keys"); }
            assert_eq!(live_kit(c).is_some(), matches!(c, ClassChoice::Legionnaire | ClassChoice::Vaultlance));
            if let Some(kit) = live_kit(c) { assert_eq!(c.kit(), Some(kit), "{c:?}: the live kit is the persona's own"); }
        }
        assert_ne!(key_actions(live_kit(ClassChoice::Legionnaire)), key_actions(live_kit(ClassChoice::Vaultlance)), "two classes, two kits");
    }

    /// FIGHT-HUD-1 T1: the fight tip fits UI-DOCTRINE-1 for every class: two lines, 44 characters and 6 words a line at most.
    #[test]
    fn fhud1_t1_the_fight_tip_is_two_short_lines_for_every_class() {
        for c in ALL {
            let k = key_actions(live_kit(c));
            let tip = format!("{}{}{}", crate::combat_core::slot_tooltip(0).unwrap(), tip_span(1, k[1]), tip_span(2, k[2]));
            let lines: Vec<&str> = tip.lines().collect();
            assert_eq!(lines.len(), 2, "{c:?}: {tip:?}");
            for l in &lines {
                assert!(l.chars().count() <= 44 && l.split_whitespace().filter(|w| *w != "·").count() <= 6, "{c:?}: {l:?}");
            }
            assert_eq!(lines[1], format!("2 {} · 3 {}", key_name(k[1]), key_name(k[2])), "{c:?}");
        }
        assert_eq!((tip_span(1, KeyAction::Plate), tip_span(2, KeyAction::Wall), tip_span(2, KeyAction::Empty)), ("\n2 Plate".to_string(), " · 3 Wall".to_string(), String::new()));
        let all = [KeyAction::Strike, KeyAction::Plate, KeyAction::Wall, KeyAction::Lance, KeyAction::Step, KeyAction::Empty];
        assert_eq!(all.map(key_name), ["Strike", "Plate", "Wall", "Lance", "Step", ""]);
    }

    #[test]
    fn ck1_every_kit_shot_telegraphs_at_least_0_35_s() {
        assert!(LANCE_TELL_SECS >= 0.35);
        assert!((LANCE_TELL_SECS - 0.4).abs() < 1e-6 && LANCE_HIT == 20 && (STEP_M - 6.0).abs() < 1e-6, "COMBAT_AND_PVP.md:455");
    }

    #[test]
    fn ck1_a_ground_line_misses_a_jumping_body_unless_air_true() {
        let (from, dir, tgt) = (Vec2::ZERO, Vec2::Y, Vec2::new(0.2, 5.0));
        assert!(line_hits(from, dir, tgt, false, false) && line_hits(from, dir, tgt, false, true));
        assert!(!line_hits(from, dir, tgt, true, false), "ground line vs airborne");
        assert!(line_hits(from, dir, tgt, true, true), "air-true lands in the air");
        assert!(!line_hits(from, dir, Vec2::new(0.0, -1.0), false, true), "behind");
        assert!(!line_hits(from, dir, Vec2::new(0.0, LANCE_LEN_M + 1.0), false, true), "past the end");
        assert!(!line_hits(from, dir, Vec2::new(LANCE_HALF_W + TARGET_RADIUS + 0.05, 3.0), false, true), "beside the line");
        assert!(line_hits(from, dir, Vec2::new(LANCE_HALF_W + TARGET_RADIUS - 0.05, 3.0), false, true), "edge");
        assert!(!line_hits(from, Vec2::ZERO, tgt, false, true), "no direction");
    }

    #[test]
    fn ck1_no_kit_changes_the_8_or_the_200_and_the_lance_never_takes_the_last_point() {
        assert_eq!((crate::combat_core::HIT, HEALTH), (8, 200));
        assert_eq!(lance_taken(0, 1), 20);
        assert_eq!(lance_taken(0, 2), 40, "scaled like a strike on a halved pool");
        assert_eq!(lance_taken(190, 1), 199);
        assert_eq!(lance_taken(199, 1), 199);
        assert_eq!(lance_taken(200, 1), 200);
    }

    #[test]
    fn ck1_step_moves_6_m_and_stays_in_the_square() {
        assert!((step_to(Vec2::ZERO, Vec2::new(0.0, 2.0)) - Vec2::new(0.0, 6.0)).length() < 1e-5);
        let lim = crate::terrain::PLAY_HALF - 1.0;
        assert_eq!(step_to(Vec2::new(lim - 1.0, 0.0), Vec2::X), Vec2::new(lim, 0.0));
        assert_eq!(step_to(Vec2::new(1.0, 1.0), Vec2::ZERO), Vec2::new(1.0, 1.0));
    }

    #[test]
    fn ck1_shell_adds_power_inside_the_kit_only() {
        let stk = key_actions(Some(ClassKit::Striker));
        assert_eq!(shell_plate_bonus(true, Some(ClassKit::Bulwark)), SHELL_PLATE_BONUS_SECS);
        assert_eq!(shell_plate_bonus(false, Some(ClassKit::Bulwark)), 0.0);
        assert_eq!(shell_plate_bonus(true, Some(ClassKit::Striker)), 0.0, "no Plate in the Striker kit, so no Plate added");
        assert_eq!(shell_plate_bonus(true, None), 0.0, "classes on today's keys: Plate unchanged for Shell equippers");
        assert!(!stk.contains(&KeyAction::Plate) && !stk.contains(&KeyAction::Wall), "a find never grants keys outside the kit");
    }

    #[test]
    fn ck1_readiness_is_bright_or_dim_with_no_number_or_banned_word() {
        let (mut c, mut k) = (CombatState::default(), KitState { class: ClassChoice::Vaultlance, ..default() });
        assert!(key_ready(KeyAction::Strike, &c, &k, 0.0) && key_ready(KeyAction::Lance, &c, &k, 0.0) && key_ready(KeyAction::Step, &c, &k, 0.0));
        k.lance_fire_at = Some(1.0);
        assert!(!key_ready(KeyAction::Lance, &c, &k, 0.5), "dim during its own tell");
        k.lance_fire_at = None; k.lance_ready_at = 3.0; k.step_ready_at = 2.0;
        assert!(!key_ready(KeyAction::Lance, &c, &k, 2.9) && key_ready(KeyAction::Lance, &c, &k, 3.0));
        assert!(!key_ready(KeyAction::Step, &c, &k, 1.9) && key_ready(KeyAction::Step, &c, &k, 2.0));
        c.plate_secs = 1.0; c.wall_secs = 1.0;
        assert!(!key_ready(KeyAction::Plate, &c, &k, 0.0) && !key_ready(KeyAction::Wall, &c, &k, 0.0));
        let base = Color::WHITE;
        assert_eq!(ready_tint(base, true), base);
        assert!(ready_tint(base, false).alpha() < 0.5);
        for a in [KeyAction::Strike, KeyAction::Plate, KeyAction::Wall, KeyAction::Lance, KeyAction::Step] {
            let l = key_line(a).to_lowercase();
            for banned in ["cooldown", "unlock", "class", "soon", "coming soon", "ready", "air-true"] { assert!(!l.contains(banned), "{a:?}: {banned}"); }
        }
        assert_eq!(key_line(KeyAction::Plate), "Plate, 3 s, incoming damage reduced by 30%.");
        assert_eq!(key_text(KeyAction::Plate, 0.5), "Plate, 3.5 s, incoming damage reduced by 30%.", "the tip states the Shell's true length");
        assert_eq!(key_text(KeyAction::Plate, 0.0), key_line(KeyAction::Plate));
        assert_eq!(key_text(KeyAction::Wall, 0.5), key_line(KeyAction::Wall));
        assert_eq!(key_line(KeyAction::Wall), "Wall, 4 m, 4 s, blocks shots.");
    }

    #[test]
    fn sim_shared_1_golden_key_ready_cooldown_matches_base() {
        fn base_key_ready(action: KeyAction, combat: &CombatState, kit: &KitState, now: f64) -> bool {
            match action {
                KeyAction::Strike => true,
                KeyAction::Plate => combat.plate_secs <= 0.0,
                KeyAction::Wall => combat.wall_secs <= 0.0,
                KeyAction::Lance => kit.lance_fire_at.is_none() && now >= kit.lance_ready_at,
                KeyAction::Step => now >= kit.step_ready_at,
                KeyAction::Empty => false,
            }
        }
        let mut combat = CombatState::default();
        let mut kit = KitState {
            class: ClassChoice::Vaultlance,
            lance_ready_at: 3.4,
            step_ready_at: 4.0,
            ..Default::default()
        };
        for &(now, expected_lance, expected_step, rem_lance, rem_step) in &[
            (1.0, false, false, 2.4, 3.0),
            (3.39, false, false, 0.01, 0.61),
            (3.4, true, false, 0.0, 0.6),
            (4.0, true, true, 0.0, 0.0),
        ] {
            assert_eq!(key_ready(KeyAction::Lance, &combat, &kit, now), base_key_ready(KeyAction::Lance, &combat, &kit, now));
            assert_eq!(key_ready(KeyAction::Step, &combat, &kit, now), base_key_ready(KeyAction::Step, &combat, &kit, now));
            assert_eq!(key_ready(KeyAction::Lance, &combat, &kit, now), expected_lance);
            assert_eq!(key_ready(KeyAction::Step, &combat, &kit, now), expected_step);
            assert!((shared::sim_step::cooldown_remaining(now, kit.lance_ready_at) - rem_lance).abs() < 1e-9);
            assert!((shared::sim_step::cooldown_remaining(now, kit.step_ready_at) - rem_step).abs() < 1e-9);
        }
        kit.lance_fire_at = Some(1.4);
        assert_eq!(key_ready(KeyAction::Lance, &combat, &kit, 5.0), base_key_ready(KeyAction::Lance, &combat, &kit, 5.0));
        assert!(!key_ready(KeyAction::Lance, &combat, &kit, 5.0));
        combat.plate_secs = 1.5;
        combat.wall_secs = 2.0;
        assert!(!key_ready(KeyAction::Plate, &combat, &kit, 5.0));
        assert!(!key_ready(KeyAction::Wall, &combat, &kit, 5.0));
    }
}
