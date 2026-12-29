//! CELL-RACK-1: the Power Cell Rack on the west outer fringe of the Threshold shelf (Heartwood), away from Rustgate.
//!
//! Sherif t3755u: an energy container players drain after defeating the leader. LEAD DECIDED 8191933051 and 8194128904;
//! Core CUT 8200292404. The rack unlocks on a saved full clear of the Threshold Sentry Vault (leader Sentry Command Unit),
//! read from the Vault's existing saved expedition progress (endgame_loop.rs weekly_cleared / total_clears). It holds
//! RACK_CAP cells. Hold E drains one cell at a time into the existing Materials Power Cell stack. At MATERIAL_CAP the
//! cell stays in the rack and the existing "Inventory full" line shows. It refills (tops up to RACK_CAP, keeping
//! leftovers) at most once per weekly clear: a refill is credited once for the saved weekly clear, and a practice run in
//! the same week changes nothing. No clock, no wall time, no sim_rng.
//!
//! Copy: the only new strings are the name "Power Cell Rack" and the flavour "Spare power cells that kept the Sentries
//! running." Drains reuse "Power Cell added" and "Inventory full". The world label shows the name only (no verb line).

use bevy::prelude::*;

use crate::endgame_loop::{EndgameState, ExpeditionId};
use crate::find_label::{MarkVerb, WorldMark};
use crate::first_harvest_epiphany::FirstHarvestEpiphany;
use crate::hex_travel::HexTravelState;
use crate::human_presence::SoftPresence;
use crate::hunt_skin::{added_line, Materials, INVENTORY_FULL, MATERIAL_CAP, POWER_CELL};
use crate::input::PlayerInput;
use shared::hex_travel::PlaceId;

/// The rack's name (8194128904, unanimous).
pub const RACK_NAME: &str = "Power Cell Rack";
/// The rack's flavour line (amended per Clerk, 8194128904).
pub const RACK_FLAVOUR: &str = "Spare power cells that kept the Sentries running.";
/// Cells the rack holds when full.
pub const RACK_CAP: u32 = 10;
/// Rack centre (x, z): west outer fringe of the Threshold shelf, opposite Rustgate at [17.0, 12.5].
pub const RACK_POS: [f32; 2] = [-20.0, 8.0];
/// Deck top height; the deck runs from y = 0 to DECK_TOP_Y, like the Rustgate yard deck.
pub const DECK_TOP_Y: f32 = 0.12;
/// Ground distance (m) at which the rack takes Hold E.
pub const RACK_REACH: f32 = 2.6;
/// Seconds E is held to drain one cell (the skinning hold, hunt_skin.rs SKIN_SECS).
pub const DRAIN_HOLD_SECS: f32 = crate::hunt_skin::SKIN_SECS;
/// Seconds a rack line stays on the pulse.
pub const LINE_SECS: f64 = 3.0;

/// Cool slate deck and steel frame (Threshold hard-surface palette), never brown or beige.
pub const DECK_COLOR: [f32; 3] = [0.30, 0.31, 0.40];
pub const FRAME_COLOR: [f32; 3] = [0.36, 0.40, 0.48];
/// Power cell bodies: vivid steel blue (hunt_skin.rs SCRAP_COLOR family).
pub const CELL_COLOR: [f32; 3] = [0.16, 0.62, 0.96];
/// Usable glow: cool cyan, on only while the rack is unlocked and holds at least one cell.
pub const GLOW: [f32; 3] = [0.20, 0.85, 1.00];

/// Saved rack state. All fields are additive in the session save (serde(default)).
#[derive(Resource, Debug, Clone, Copy, PartialEq, Default)]
pub struct CellRackState {
    /// True once a saved full clear of the Threshold Sentry Vault has been seen.
    pub unlocked: bool,
    /// Cells left in the rack (0..=RACK_CAP).
    pub cells: u32,
    /// True once the current saved weekly clear has been credited with its one refill.
    pub refill_credited: bool,
    /// Runtime hold progress (not saved).
    pub hold: f32,
    /// Runtime: the last hold completed and E must be released before the next drain.
    pub wait_release: bool,
    /// Runtime: flavour shown once per approach.
    pub flavour_shown: bool,
}

/// What one sync with the Vault's saved progress did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RackSync {
    Unchanged,
    Unlocked,
    Refilled,
    WeekNoted,
}

/// Reads the Vault's existing saved progress: (total_clears, weekly_cleared).
pub fn vault_progress(endgame: &EndgameState) -> (u32, bool) {
    let p = endgame.expeditions[ExpeditionId::ThresholdSentryVault.index()];
    (p.total_clears, p.weekly_cleared)
}

/// Syncs the rack with the Vault's saved full-clear and weekly-clear state.
pub fn sync_rack(rack: &mut CellRackState, total_clears: u32, weekly_cleared: bool) -> RackSync {
    if total_clears == 0 {
        return RackSync::Unchanged;
    }
    if !rack.unlocked {
        rack.unlocked = true;
        rack.cells = RACK_CAP;
        rack.refill_credited = weekly_cleared;
        return RackSync::Unlocked;
    }
    if !weekly_cleared {
        // The saved weekly clear is no longer set: a later weekly clear may credit one refill.
        if rack.refill_credited {
            rack.refill_credited = false;
            return RackSync::WeekNoted;
        }
        return RackSync::Unchanged;
    }
    if !rack.refill_credited {
        rack.cells = RACK_CAP;
        rack.refill_credited = true;
        return RackSync::Refilled;
    }
    RackSync::Unchanged
}

/// Outcome of one completed Hold E on the rack.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrainOutcome {
    Drained,
    InventoryFull,
    Nothing,
}

/// Moves exactly one cell from the rack into Materials, or nothing. Never uses add_capped.
pub fn drain_one(rack: &mut CellRackState, materials: &mut Materials) -> DrainOutcome {
    if !rack.unlocked || rack.cells == 0 {
        return DrainOutcome::Nothing;
    }
    if materials.cells >= MATERIAL_CAP {
        return DrainOutcome::InventoryFull;
    }
    rack.cells -= 1;
    materials.cells += 1;
    DrainOutcome::Drained
}

/// One frame of the drain hold: new progress and whether this hold completed. Letting go starts over;
/// after a completed hold, E must be released before the next one starts.
pub fn hold_step(progress: f32, held: bool, in_reach: bool, wait_release: bool, dt: f32) -> (f32, bool, bool) {
    if !held {
        return (0.0, false, false);
    }
    if wait_release || !in_reach {
        return (0.0, false, wait_release);
    }
    let p = progress + dt;
    if p >= DRAIN_HOLD_SECS { (0.0, true, true) } else { (p, false, false) }
}

/// Glow marks only a usable rack: unlocked and holding at least one cell.
pub fn rack_glows(rack: &CellRackState) -> bool {
    rack.unlocked && rack.cells > 0
}

#[derive(Component)]
pub struct CellRackRoot;
#[derive(Component)]
pub struct CellRackGlowPart;
#[derive(Component)]
pub struct CellRackCell(pub u32);

fn sync_from_vault(endgame: Option<Res<EndgameState>>, mut rack: ResMut<CellRackState>) {
    let Some(endgame) = endgame else { return };
    if !endgame.is_changed() && rack.unlocked {
        return;
    }
    let (total, weekly) = vault_progress(&endgame);
    let mut next = *rack;
    let did = sync_rack(&mut next, total, weekly);
    if did != RackSync::Unchanged {
        let (h, w, f) = (rack.hold, rack.wait_release, rack.flavour_shown);
        *rack = CellRackState { hold: h, wait_release: w, flavour_shown: f, ..next };
    }
}

fn mat(mats: &mut Assets<StandardMaterial>, c: [f32; 3], metallic: f32) -> Handle<StandardMaterial> {
    mats.add(StandardMaterial { base_color: Color::srgb(c[0], c[1], c[2]), metallic, perceptual_roughness: 0.45, ..default() })
}

fn spawn_rack(
    mut cmd: Commands,
    travel: Option<Res<HexTravelState>>,
    roots: Query<Entity, With<CellRackRoot>>,
    meshes: Option<ResMut<Assets<Mesh>>>,
    mats: Option<ResMut<Assets<StandardMaterial>>>,
) {
    let here = travel.is_some_and(|t| t.current == PlaceId::Heartwood);
    if !here {
        for e in &roots { cmd.entity(e).despawn(); }
        return;
    }
    if !roots.is_empty() { return; }
    let (Some(mut meshes), Some(mut mats)) = (meshes, mats) else { return };
    let deck = meshes.add(Cuboid::new(2.4, DECK_TOP_Y, 1.6));
    let base = meshes.add(Cuboid::new(1.8, 0.10, 0.7));
    let post = meshes.add(Cuboid::new(0.10, 1.30, 0.7));
    let shelf = meshes.add(Cuboid::new(1.8, 0.06, 0.7));
    let cell = meshes.add(Cuboid::new(0.22, 0.42, 0.30));
    let strip = meshes.add(Cuboid::new(1.6, 0.05, 0.04));
    let deck_m = mat(&mut mats, DECK_COLOR, 0.6);
    let frame_m = mat(&mut mats, FRAME_COLOR, 0.8);
    let cell_m = mat(&mut mats, CELL_COLOR, 0.5);
    let glow_m = mat(&mut mats, FRAME_COLOR, 0.6);
    let d = DECK_TOP_Y;
    let root = cmd.spawn((
        Name::new("PowerCellRack"),
        CellRackRoot,
        Transform::from_xyz(RACK_POS[0], 0.0, RACK_POS[1]),
        Visibility::Visible,
        WorldMark { place: PlaceId::Heartwood, age: crate::fight_end::DROP_GROW, name: RACK_NAME, verb: MarkVerb::Take, lift: 1.9, claimed: false },
    )).id();
    cmd.entity(root).with_children(|p| {
        // CELL-RACK-1: Mesh3d spawn sites for the rack (entity_policy site guard).
        p.spawn((Name::new("PowerCellRackDeck"), Mesh3d(deck), MeshMaterial3d(deck_m), Transform::from_xyz(0.0, d * 0.5, 0.0)));
        p.spawn((Name::new("PowerCellRackBase"), Mesh3d(base), MeshMaterial3d(frame_m.clone()), Transform::from_xyz(0.0, d + 0.05, 0.0)));
        for x in [-0.85_f32, 0.85] {
            p.spawn((Name::new("PowerCellRackPost"), Mesh3d(post.clone()), MeshMaterial3d(frame_m.clone()), Transform::from_xyz(x, d + 0.10 + 0.65, 0.0)));
        }
        for y in [0.10_f32, 0.66, 1.22] {
            p.spawn((Name::new("PowerCellRackShelf"), Mesh3d(shelf.clone()), MeshMaterial3d(frame_m.clone()), Transform::from_xyz(0.0, d + y + 0.03, 0.0)));
        }
        // Glow strip on the front face: lit only while usable.
        p.spawn((Name::new("PowerCellRackGlow"), CellRackGlowPart, Mesh3d(strip), MeshMaterial3d(glow_m), Transform::from_xyz(0.0, d + 1.31, 0.36)));
        // Ten cells, five per shelf row; cell i is shown while the rack holds more than i cells.
        for i in 0..RACK_CAP {
            let row = i / 5;
            let col = i % 5;
            let x = -0.60 + col as f32 * 0.30;
            let y = d + if row == 0 { 0.16 } else { 0.72 } + 0.21;
            p.spawn((Name::new("PowerCellRackCell"), CellRackCell(i), Mesh3d(cell.clone()), MeshMaterial3d(cell_m.clone()), Transform::from_xyz(x, y, 0.0)));
        }
    });
}

type Look<'w, 's> = (
    Query<'w, 's, &'static MeshMaterial3d<StandardMaterial>, With<CellRackGlowPart>>,
    Query<'w, 's, (&'static CellRackCell, &'static mut Visibility)>,
    Option<ResMut<'w, Assets<StandardMaterial>>>,
);

fn update_rack_look(rack: Res<CellRackState>, (glow, mut cells, mats): Look) {
    if !rack.is_changed() { return; }
    let usable = rack_glows(&rack);
    if let Some(mut mats) = mats {
        for m in &glow {
            if let Some(mut mm) = mats.get_mut(&m.0) {
                let [r, g, b] = if usable { GLOW } else { FRAME_COLOR };
                mm.base_color = Color::srgb(r, g, b);
                mm.emissive = if usable { LinearRgba::rgb(GLOW[0] * 2.2, GLOW[1] * 2.2, GLOW[2] * 2.2) } else { LinearRgba::BLACK };
            }
        }
    }
    for (c, mut v) in &mut cells {
        let want = if rack.unlocked && c.0 < rack.cells { Visibility::Inherited } else { Visibility::Hidden };
        v.set_if_neq(want);
    }
}

type DrainCtx<'w> = (
    Option<Res<'w, HexTravelState>>,
    Option<Res<'w, SoftPresence>>,
    Option<Res<'w, PlayerInput>>,
    Option<ResMut<'w, Materials>>,
    Option<ResMut<'w, FirstHarvestEpiphany>>,
    Res<'w, Time>,
);

fn drain_hold(mut rack: ResMut<CellRackState>, (travel, presence, input, materials, mut epi, time): DrainCtx, roots: Query<(), With<CellRackRoot>>) {
    if roots.is_empty() { return; }
    let here = travel.is_some_and(|t| t.current == PlaceId::Heartwood);
    let dist = presence.as_ref().map_or(f32::MAX, |p| p.position.xz().distance(Vec2::from_array(RACK_POS)));
    let in_reach = here && dist <= RACK_REACH;
    let held = input.is_some_and(|i| i.interact_held);
    let now = time.elapsed_secs_f64();
    let mut line: Option<String> = None;
    if in_reach && rack.unlocked && !rack.flavour_shown {
        rack.flavour_shown = true;
        line = Some(RACK_FLAVOUR.to_string());
    } else if !in_reach && rack.flavour_shown {
        rack.flavour_shown = false;
    }
    let (h, w) = (rack.hold, rack.wait_release);
    let (p, done, wait) = hold_step(h, held, in_reach && rack.unlocked, w, time.delta_secs());
    if rack.hold != p { rack.hold = p; }
    if rack.wait_release != wait { rack.wait_release = wait; }
    if done {
        if let Some(mut m) = materials {
            let mut next = *rack;
            match drain_one(&mut next, &mut m) {
                DrainOutcome::Drained => {
                    rack.cells = next.cells;
                    line = Some(added_line(POWER_CELL));
                }
                DrainOutcome::InventoryFull => line = Some(INVENTORY_FULL.to_string()),
                DrainOutcome::Nothing => {}
            }
        }
    }
    if let (Some(text), Some(epi)) = (line, epi.as_mut()) {
        crate::combat_core::set_pulse(epi, text, now + LINE_SECS);
    }
}

/// Marks the local session save dirty when the saved rack fields change.
pub fn mark_rack_dirty(
    rack: Option<Res<CellRackState>>,
    mut persist: ResMut<crate::local_session_persist::LocalSessionPersist>,
    mut seen: Local<Option<(bool, u32, bool)>>,
) {
    let Some(rack) = rack else { return };
    let now = (rack.unlocked, rack.cells, rack.refill_credited);
    // Runtime hold progress also changes the resource; only the saved fields dirty the save.
    if seen.is_some_and(|prev| prev != now) {
        persist.dirty = true;
    }
    *seen = Some(now);
}

/// Loads the saved rack fields (absent = an older save: locked, 0 cells).
pub fn loaded_rack(unlocked: Option<bool>, cells: Option<u32>, credited: Option<bool>) -> (bool, u32, bool) {
    (unlocked.unwrap_or(false), cells.unwrap_or(0).min(RACK_CAP), credited.unwrap_or(false))
}

pub struct CellRackPlugin;
impl Plugin for CellRackPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CellRackState>().add_systems(
            Update,
            (sync_from_vault, spawn_rack, drain_hold, update_rack_look).chain(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::endgame_loop::EndgameState;
    use crate::guild_group::GroupState;

    fn vault(eg: &EndgameState) -> (u32, bool) { vault_progress(eg) }

    fn clear_vault(eg: &mut EndgameState, g: &mut GroupState) {
        assert!(eg.complete_expedition(ExpeditionId::ThresholdSentryVault, g, 1_700_000_000));
    }

    fn synced(rack: &mut CellRackState, eg: &EndgameState) -> RackSync {
        let (t, w) = vault(eg);
        sync_rack(rack, t, w)
    }

    fn drain(rack: &mut CellRackState, m: &mut Materials) -> DrainOutcome {
        // One completed hold.
        let (p, done, wait) = hold_step(0.0, true, true, false, DRAIN_HOLD_SECS);
        assert_eq!((p, done, wait), (0.0, true, true));
        drain_one(rack, m)
    }

    #[test]
    fn cr1_fresh_save_stays_locked() {
        let eg = EndgameState::default();
        let mut rack = CellRackState::default();
        assert_eq!(synced(&mut rack, &eg), RackSync::Unchanged);
        assert_eq!((rack.unlocked, rack.cells, rack.refill_credited), (false, 0, false));
        assert!(!rack_glows(&rack));
        let mut m = Materials::default();
        assert_eq!(drain_one(&mut rack, &mut m), DrainOutcome::Nothing);
        assert_eq!((rack.cells, m.cells), (0, 0));
    }

    #[test]
    fn cr1_first_unlock_gives_10() {
        let mut eg = EndgameState::default();
        let mut g = GroupState::default();
        clear_vault(&mut eg, &mut g);
        assert_eq!(vault(&eg), (1, true));
        let mut rack = CellRackState::default();
        assert_eq!(synced(&mut rack, &eg), RackSync::Unlocked);
        assert_eq!((rack.unlocked, rack.cells, rack.refill_credited), (true, 10, true));
        assert!(rack_glows(&rack));
        assert_eq!(synced(&mut rack, &eg), RackSync::Unchanged);
        assert_eq!(rack.cells, 10);
    }

    #[test]
    fn cr1_same_week_repeat_clear_changes_nothing() {
        let mut eg = EndgameState::default();
        let mut g = GroupState::default();
        clear_vault(&mut eg, &mut g);
        let mut rack = CellRackState::default();
        synced(&mut rack, &eg);
        let mut m = Materials::default();
        for _ in 0..3 { assert_eq!(drain(&mut rack, &mut m), DrainOutcome::Drained); }
        assert_eq!((rack.cells, m.cells), (7, 3));
        clear_vault(&mut eg, &mut g); // practice run, same week
        assert_eq!(vault(&eg), (2, true));
        assert_eq!(synced(&mut rack, &eg), RackSync::Unchanged);
        assert_eq!((rack.cells, m.cells), (7, 3));
    }

    #[test]
    fn cr1_drain_3_then_new_weekly_clear_refills_to_10_keeping_leftovers() {
        let mut eg = EndgameState::default();
        let mut g = GroupState::default();
        clear_vault(&mut eg, &mut g);
        let mut rack = CellRackState::default();
        synced(&mut rack, &eg);
        let mut m = Materials::default();
        for _ in 0..3 { assert_eq!(drain(&mut rack, &mut m), DrainOutcome::Drained); }
        assert_eq!(rack.cells, 7);
        // A new week: the Vault's saved weekly clear resets (the saved weekly state is the only week signal).
        eg.expeditions[ExpeditionId::ThresholdSentryVault.index()].weekly_cleared = false;
        assert_eq!(synced(&mut rack, &eg), RackSync::WeekNoted);
        assert_eq!(rack.cells, 7, "leftovers kept between weeks");
        clear_vault(&mut eg, &mut g);
        assert_eq!(vault(&eg), (2, true));
        assert_eq!(synced(&mut rack, &eg), RackSync::Refilled);
        assert_eq!((rack.cells, m.cells), (10, 3));
        // Never exceeds 10.
        assert!(rack.cells <= RACK_CAP);
    }

    #[test]
    fn cr1_drain_to_empty_then_empty_hold_moves_nothing() {
        let mut rack = CellRackState { unlocked: true, cells: RACK_CAP, refill_credited: true, ..default() };
        let mut m = Materials::default();
        for i in 1..=10 {
            assert_eq!(drain(&mut rack, &mut m), DrainOutcome::Drained);
            assert_eq!((rack.cells, m.cells), (10 - i, i));
        }
        assert!(!rack_glows(&rack), "empty rack does not glow");
        assert_eq!(drain(&mut rack, &mut m), DrainOutcome::Nothing);
        assert_eq!((rack.cells, m.cells), (0, 10));
    }

    #[test]
    fn cr1_cap_refusal_keeps_cell_in_rack_at_50() {
        let mut rack = CellRackState { unlocked: true, cells: 6, refill_credited: true, ..default() };
        let mut m = Materials { cells: MATERIAL_CAP, ..default() };
        assert_eq!(drain(&mut rack, &mut m), DrainOutcome::InventoryFull);
        assert_eq!((rack.cells, m.cells), (6, 50));
        assert_eq!(INVENTORY_FULL, "Inventory full");
        assert_eq!(added_line(POWER_CELL), "Power Cell added");
    }

    #[test]
    fn cr1_hold_cancel_moves_nothing_and_release_is_needed_between_drains() {
        // Held part way, then released: progress resets, not done.
        let (p, done, _) = hold_step(0.0, true, true, false, DRAIN_HOLD_SECS * 0.5);
        assert!(!done && p > 0.0);
        let (p, done, wait) = hold_step(p, false, true, false, 0.1);
        assert_eq!((p, done, wait), (0.0, false, false));
        // A completed hold waits for release before the next drain can start.
        let (_, done, wait) = hold_step(0.0, true, true, false, DRAIN_HOLD_SECS);
        assert!(done && wait);
        let (p, done, wait) = hold_step(0.0, true, true, wait, DRAIN_HOLD_SECS * 3.0);
        assert_eq!((p, done), (0.0, false));
        assert!(wait);
        let (_, _, wait) = hold_step(0.0, false, true, wait, 0.1);
        assert!(!wait);
        // Out of reach never completes.
        assert_eq!(hold_step(0.0, true, false, false, DRAIN_HOLD_SECS * 2.0).1, false);
    }

    #[test]
    fn cr1_locked_rack_does_not_glow_and_copy_is_exact() {
        assert!(!rack_glows(&CellRackState { unlocked: false, cells: 10, ..default() }));
        assert!(!rack_glows(&CellRackState { unlocked: true, cells: 0, ..default() }));
        assert!(rack_glows(&CellRackState { unlocked: true, cells: 1, ..default() }));
        assert_eq!(RACK_NAME, "Power Cell Rack");
        assert_eq!(RACK_FLAVOUR, "Spare power cells that kept the Sentries running.");
        assert!(crate::hud_presets::pulse_passes_clean_hide(RACK_FLAVOUR));
        assert_eq!(loaded_rack(None, None, None), (false, 0, false));
    }

    #[test]
    fn cr1_rack_is_away_from_rustgate_and_clear_of_landmarks() {
        let rack = Vec2::from_array(RACK_POS);
        let rustgate = Vec2::from_array(crate::salvage_compact::RUSTGATE_CENTER);
        let d = rack.distance(rustgate);
        assert!(d > 30.0, "rack is {d} m from Rustgate");
        let shelf = Vec2::new(shared::threshold_shelf::THRESHOLD_SHELF_CENTER[0], shared::threshold_shelf::THRESHOLD_SHELF_CENTER[2]);
        for (name, at, clear) in [
            ("Heartwood spawn", Vec2::ZERO, 8.0),
            ("Threshold shelf", shelf, shared::threshold_shelf::THRESHOLD_SHELF_FOOTPRINT_RADIUS + 4.0),
            ("Threshold Sentry", Vec2::from_array(crate::droid::DROID_HOME), 6.0),
            ("Grazer", Vec2::from_array(crate::grazer::GRAZER_HOME), 6.0),
            ("Rustgate", rustgate, 12.0),
        ] {
            assert!(rack.distance(at) > clear, "{name} too close: {}", rack.distance(at));
        }
        assert!(rack.x.abs() < crate::terrain::PLAY_HALF - 2.0 && rack.y.abs() < crate::terrain::PLAY_HALF - 2.0);
        // Palette is never brown or beige: blue is at least red for deck, frame and cells.
        for c in [DECK_COLOR, FRAME_COLOR, CELL_COLOR, GLOW] { assert!(c[2] >= c[0], "{c:?}"); }
    }
}

#[cfg(test)]
mod spawn_tests {
    use super::*;
    #[test]
    fn cr1_rack_spawns_in_heartwood_only() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .insert_resource(HexTravelState { current: PlaceId::Heartwood })
            .add_plugins(CellRackPlugin);
        app.update();
        app.update();
        let world = app.world_mut();
        let roots = world.query_filtered::<Entity, With<CellRackRoot>>().iter(world).count();
        let meshes = world.query_filtered::<&Name, With<Mesh3d>>().iter(world).filter(|n| n.as_str().starts_with("PowerCellRack")).count();
        println!("roots {roots} meshes {meshes}");
        assert_eq!(roots, 1);
        assert!(meshes >= 6);
    }
}
