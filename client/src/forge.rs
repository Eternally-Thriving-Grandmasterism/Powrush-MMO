//! FORGE-1 — the Sanctuary Forge and the Smithing skill, turning gathered Ore (ORE-VEIN-1) and Hide (HUNT-SKIN-1) into a
//! crafted weapon ("Forged Blade") that lives in unified Inventory's GEAR section and can be equipped alongside named finds.
//! Sets up GEAR-FELT-1 (crafted gear fight power inside the class kit, per Sherif's Dec 16 1a ruling) and LOOT-PLUS-1 (+1..+9).
//!
//! Walk within E reach of the Forge in Sanctuary when E is free: its world label reads "Forge" over "E Forge".
//! Press E: with 2 Ore and 1 Hide, deducts the materials, grants a "Forged Blade", awards 20 Smithing XP (an eighth skill counted
//! toward Total Level), pulses the hearth embers, and shows "Forged Blade forged" with the find sound.
//! Without enough materials, shows "Need 2 Ore, 1 Hide" and deducts nothing.
//! E keeps HUNT-SKIN-1 / ORE-VEIN-1's one-owner rule: glows, other Use, find gems, bodies/scrap, and ore veins keep E first.
//! Smithing XP and crafted gear persist in powrush_local_session.json; older saves load 0 XP and no crafted gear.

use bevy::prelude::*;
use shared::hex_travel::PlaceId;

use crate::fight_end::{DROP_GROW, TAKE_REACH};
use crate::find_label::{MarkVerb, WorldMark};
use crate::first_harvest_epiphany::FirstHarvestEpiphany;
use crate::hex_travel::HexTravelState;
use crate::human_presence::SoftPresence;
use crate::hunt_skin::{Materials, ADDED_SECS};
use crate::input::PlayerInput;
use crate::mercy_harvest_nodes::NearbyMercyNode;
use crate::skill_xp::{SkillXp, SMITHING};

/// Plain names (Sherif's veto): world label, crafted weapon, and refusal/success lines.
pub const FORGE_NAME: &str = "Forge";
pub const FORGED_BLADE: &str = "Forged Blade";
pub const FORGE_ORE_COST: u32 = 2;
pub const FORGE_HIDE_COST: u32 = 1;
/// Smithing XP for one forge (playtest placeholder).
pub const XP_PER_FORGE: u32 = 20;
/// Seconds the hearth ember pulse stays bright after a successful forge.
pub const FORGE_PULSE_SECS: f32 = 0.9;
/// Metres above the Forge's centre that the world label sits.
pub const FORGE_LIFT: f32 = 1.65;
/// Hearth ember scale at the peak of the forge spark pulse.
pub const PULSE_SCALE_BOOST: f32 = 0.85;

/// Sanctuary Forge placement (x, z): clear of spawn [0, 0], mercy glows, ore veins, and the Sanctuary fight home [0, -17].
pub const SANCTUARY_FORGE_SPOT: [f32; 2] = [-8.5, -1.5];

pub fn forge_spot(place: PlaceId) -> Option<[f32; 2]> {
    match place {
        PlaceId::Sanctuary => Some(SANCTUARY_FORGE_SPOT),
        PlaceId::Heartwood | PlaceId::Depths | PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity => None,
    }
}

/// Crisp success toast: "Forged Blade forged" (3 words, 19 chars; UI-DOCTRINE-1 <=6 words, <=44 chars).
pub fn forged_line(item: &str) -> String {
    format!("{item} forged")
}

/// Exact missing-materials refusal toast: "Need 2 Ore, 1 Hide" (4 words, 18 chars).
pub fn need_materials_line() -> String {
    format!("Need {FORGE_ORE_COST} {}, {FORGE_HIDE_COST} {}", crate::ore_vein::ORE, crate::hunt_skin::HIDE)
}

/// True for any FORGE-1 toast so clean HUD shows both the reward and the refusal.
pub fn pulse_line_is_forge(line: &str) -> bool {
    line == forged_line(FORGED_BLADE) || line == need_materials_line()
}

/// Owned crafted gear items and the currently equipped crafted piece (mutually exclusive with FoundFinds::equipped).
#[derive(Resource, Debug, Default, Clone, PartialEq, Eq)]
pub struct CraftedGear {
    pub items: Vec<String>,
    pub equipped: Option<String>,
}

impl CraftedGear {
    pub fn add(&mut self, name: &str) {
        self.items.push(name.to_string());
    }

    pub fn count(&self, name: &str) -> usize {
        self.items.iter().filter(|i| i.as_str() == name).count()
    }

    pub fn distinct_names(&self) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::new();
        for item in &self.items {
            if !out.contains(&item.as_str()) {
                out.push(item.as_str());
            }
        }
        out
    }

    pub fn equipped_name(&self) -> Option<&str> {
        let name = self.equipped.as_deref()?;
        if self.items.iter().any(|i| i == name) { Some(name) } else { None }
    }

    fn to_economy_state(&self) -> shared::economy_intent::EconomyState {
        use shared::economy_intent::{EconomyState, GearEntry, ItemId};
        let mut state = EconomyState::default();
        for n in self.distinct_names() {
            let id = ItemId::from_gear_name(n);
            state.crafted_gear.insert(
                id.clone(),
                GearEntry {
                    id,
                    name: n.to_string(),
                    count: self.count(n) as u32,
                },
            );
        }
        if let Some(eq) = self.equipped.as_deref() {
            state.equipped_gear = Some(ItemId::from_gear_name(eq));
        }
        state
    }

    pub fn equip(&mut self, name: &str) -> bool {
        use shared::economy_intent::{apply_intent, EconomyIntent, InventoryOp, ItemId};
        let state = self.to_economy_state();
        let intent = EconomyIntent::InventoryMove(InventoryOp::EquipGear {
            item_id: ItemId::from_gear_name(name),
        });
        match apply_intent(&state, &intent) {
            Ok(_) => {
                self.equipped = Some(name.to_string());
                true
            }
            Err(_) => false,
        }
    }

    pub fn clear_equipped(&mut self) {
        use shared::economy_intent::{apply_intent, EconomyIntent, InventoryOp};
        let state = self.to_economy_state();
        if let Ok(applied) = apply_intent(
            &state,
            &EconomyIntent::InventoryMove(InventoryOp::UnequipGear),
        ) {
            if applied.state.equipped_gear.is_none() {
                self.equipped = None;
            }
        }
    }

    /// Removes one copy of `name` via shared::economy_intent. Clears `equipped` if no copies of it remain.
    pub fn remove_one(&mut self, name: &str) -> bool {
        use shared::economy_intent::{apply_intent, EconomyIntent, InventoryOp, ItemId};
        let state = self.to_economy_state();
        let item_id = ItemId::from_gear_name(name);
        let intent = EconomyIntent::InventoryMove(InventoryOp::RemoveCraftedGear {
            item_id: item_id.clone(),
        });
        match apply_intent(&state, &intent) {
            Ok(applied) => {
                if let Some(pos) = self.items.iter().position(|i| i == name) {
                    self.items.remove(pos);
                }
                if applied.state.equipped_gear.is_none()
                    && self.equipped.as_deref() == Some(name)
                {
                    self.equipped = None;
                }
                true
            }
            Err(_) => false,
        }
    }

    /// Reconstruct from persisted fields, dropping an unknown/unowned equipped name.
    pub fn from_save(items: Option<Vec<String>>, equipped: Option<String>) -> Self {
        let items = items.unwrap_or_default();
        let equipped = equipped.filter(|eq| items.iter().any(|i| i == eq));
        Self { items, equipped }
    }
}

/// True when the player holds at least FORGE_ORE_COST Ore and FORGE_HIDE_COST Hide.
pub fn can_afford_forge(m: &Materials) -> bool {
    m.ore >= FORGE_ORE_COST && m.hide >= FORGE_HIDE_COST
}

/// Deducts the recipe cost and returns true when affordable; deducts nothing and returns false otherwise.
pub fn try_spend_forge(m: &mut Materials) -> bool {
    if !can_afford_forge(m) {
        return false;
    }
    m.ore -= FORGE_ORE_COST;
    m.hide -= FORGE_HIDE_COST;
    true
}

/// E belongs to the Forge when the player is within TAKE_REACH and nothing earlier owns E.
pub fn forge_gets_e(dist: f32, owned_elsewhere: bool) -> bool {
    dist <= TAKE_REACH && !owned_elsewhere
}

/// One frame of the hearth spark pulse timer.
pub fn pulse_step(pulse: f32, dt: f32) -> f32 {
    (pulse - dt).max(0.0)
}

/// Hearth ember scale: normal 1.0 at rest, flaring up to 1.0 + PULSE_SCALE_BOOST right after a forge.
pub fn hearth_scale(pulse: f32) -> f32 {
    if pulse <= 0.0 { 1.0 } else { 1.0 + PULSE_SCALE_BOOST * (pulse / FORGE_PULSE_SECS).clamp(0.0, 1.0) }
}

/// The Sanctuary Forge entity: pulse counts down the hearth spark flare after a successful forge.
#[derive(Component, Debug, Default)]
pub struct ForgeAnvil {
    pub pulse: f32,
}

/// The Forge's glowing ember cluster child, scaled during the forge pulse.
#[derive(Component, Debug)]
pub struct ForgeHearth;

#[derive(Resource, Default)]
struct ForgePlaced(Option<PlaceId>);

type Assets3d<'w> = (Option<ResMut<'w, Assets<Mesh>>>, Option<ResMut<'w, Assets<StandardMaterial>>>);

/// Spawns the Sanctuary Forge on first frame and swaps cleanly on Place change (none outside Sanctuary).
fn place_forge(
    mut cmd: Commands,
    travel: Option<Res<HexTravelState>>,
    mut placed: ResMut<ForgePlaced>,
    old: Query<Entity, With<ForgeAnvil>>,
    (meshes, mats): Assets3d,
) {
    let Some(travel) = travel else { return };
    let place = travel.current;
    if placed.0 == Some(place) { return; }
    placed.0 = Some(place);
    for e in &old { cmd.entity(e).despawn(); }
    let Some([x, z]) = forge_spot(place) else { return };
    let (Some(mut meshes), Some(mut mats)) = (meshes, mats) else { return };

    let kit = crate::world_props::ForgeKit::build(&mut meshes, &mut mats);

    cmd.spawn((
        ForgeAnvil::default(),
        crate::human_presence::CamSeeThrough,
        WorldMark { place, age: DROP_GROW, name: FORGE_NAME, verb: MarkVerb::Forge, lift: FORGE_LIFT, claimed: false },
        Name::new("SanctuaryForge"),
        Transform::from_xyz(x, 0.0, z),
        Visibility::Visible,
    ))
    .with_children(|c| crate::world_props::spawn_forge(c, &kit));
}

#[derive(bevy::ecs::system::SystemParam)]
struct ForgeCtx<'w> {
    time: Res<'w, Time>,
    sim_clock: Option<Res<'w, crate::sim_tick::SimClockRes>>,
    presence: Option<Res<'w, SoftPresence>>,
    input: Option<Res<'w, PlayerInput>>,
    nearby: Option<Res<'w, NearbyMercyNode>>,
    assets: Option<Res<'w, AssetServer>>,
    mute: Option<Res<'w, crate::local_settings::MasterMuteGain>>,
}

type ForgeRow<'w, 's> = Query<'w, 's, (Entity, &'static mut ForgeAnvil, &'static mut WorldMark, &'static Transform, &'static Children)>;
type HearthQ<'w, 's> = Query<'w, 's, (&'static ChildOf, &'static mut Transform), (With<ForgeHearth>, Without<ForgeAnvil>)>;
type ForgeGains<'w> = (
    Option<ResMut<'w, Materials>>,
    Option<ResMut<'w, CraftedGear>>,
    Option<ResMut<'w, SkillXp>>,
);

/// Updates Forge E-ownership, handles E tap to forge a Forged Blade (or refuse with exact cost), pulses the hearth, and awards Smithing XP.
fn tend_forge(
    ctx: ForgeCtx,
    mut epi: Option<ResMut<FirstHarvestEpiphany>>,
    (mut materials, mut crafted, mut skills): ForgeGains,
    mut cmd: Commands,
    mut rows: ForgeRow,
    mut hearths: HearthQ,
) {
    let dt = ctx
        .sim_clock
        .as_deref()
        .map_or_else(|| ctx.time.delta_secs(), crate::sim_tick::SimClockRes::last_step_secs);
    let now = ctx.time.elapsed_secs_f64();
    let here = ctx.presence.as_ref().map(|p| p.position.xz());
    let owned = ctx.nearby.is_some_and(|n| n.in_range)
        || epi.as_ref().is_some_and(|e| e.use_owned_elsewhere() || e.find_claims_e || e.hunt_claims_e);
    let pressed = ctx.input.is_some_and(|i| i.interact);

    let mut claimed_any = false;
    let mut forged = false;
    let mut refused = false;
    let mut level = None;

    for (_, mut anvil, mut mark, t, kids) in &mut rows {
        anvil.pulse = pulse_step(anvil.pulse, dt);
        let dist = here.map_or(f32::MAX, |p| t.translation.xz().distance(p));
        let claimed = forge_gets_e(dist, owned);
        if mark.claimed != claimed { mark.claimed = claimed; }
        if claimed {
            claimed_any = true;
            if pressed {
                let spent = materials.as_mut().is_some_and(|m| try_spend_forge(m));
                if spent {
                    if let Some(g) = crafted.as_mut() { g.add(FORGED_BLADE); }
                    level = skills.as_mut().and_then(|s| s.gain(SMITHING, XP_PER_FORGE));
                    anvil.pulse = FORGE_PULSE_SECS;
                    forged = true;
                } else {
                    refused = true;
                }
            }
        }
        let want = Vec3::splat(hearth_scale(anvil.pulse));
        for k in kids.iter() {
            if let Ok((_, mut ht)) = hearths.get_mut(k) {
                if ht.scale != want { ht.scale = want; }
            }
        }
    }

    if let Some(epi) = epi.as_mut() {
        if forged {
            crate::combat_core::set_pulse(epi, forged_line(FORGED_BLADE), now + ADDED_SECS);
            crate::combat_core::play_find(&mut cmd, ctx.assets.as_deref(), ctx.mute.as_deref());
            if let Some(l) = level { crate::level_up::push_level_up(&mut cmd, SMITHING, l); }
        } else if refused {
            crate::combat_core::set_pulse(epi, need_materials_line(), now + ADDED_SECS);
        }
        if claimed_any && !epi.hunt_claims_e {
            epi.hunt_claims_e = true;
        }
    }
}

pub struct ForgePlugin;
impl Plugin for ForgePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ForgePlaced>()
            .init_resource::<CraftedGear>()
            .add_systems(
                Update,
                (place_forge, tend_forge).chain()
                    .after(crate::ore_vein::tend_veins)
                    .before(crate::first_harvest_epiphany::handle_interact_harvest)
                    .before(crate::companion_bond::try_mount)
                    .before(crate::living_practice_loop::soft_interact_harvest_credit),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::find_label::forge_line;
    use crate::hunt_skin::HuntSkinPlugin;
    use crate::ore_vein::{OreVeinPlugin, SANCTUARY_VEINS};

    fn tick(app: &mut App, dt: f32) {
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f32(dt)));
        app.update();
    }

    fn forge_app(place: PlaceId) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<bevy::audio::AudioSource>()
            .insert_resource(crate::combat_core::CombatState::default())
            .insert_resource(crate::droid::DroidState::default())
            .insert_resource(HexTravelState { current: place })
            .insert_resource(SoftPresence { position: Vec3::new(0.0, 0.9, 40.0), ..Default::default() })
            .init_resource::<PlayerInput>()
            .init_resource::<FirstHarvestEpiphany>()
            .init_resource::<NearbyMercyNode>()
            .init_resource::<SkillXp>()
            .add_plugins((HuntSkinPlugin, OreVeinPlugin, ForgePlugin));
        crate::test_env::single_thread(&mut app);
        tick(&mut app, 0.016);
        app
    }

    fn stand_at_forge(app: &mut App, dist: f32) {
        let [fx, fz] = SANCTUARY_FORGE_SPOT;
        app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(fx, 0.9, fz + dist);
    }

    fn press_e(app: &mut App) {
        app.world_mut().resource_mut::<PlayerInput>().interact = true;
        tick(app, 0.016);
        app.world_mut().resource_mut::<PlayerInput>().interact = false;
    }

    fn pulse(app: &App) -> String {
        app.world().resource::<FirstHarvestEpiphany>().pulse_line.clone()
    }

    /// FG1-R1 — words, recipe numbers, clean-HUD visibility, and pulse curve.
    #[test]
    fn fg1_r1_words_recipe_and_pulse() {
        assert_eq!((FORGE_NAME, FORGED_BLADE, forge_line("E").as_str()), ("Forge", "Forged Blade", "E Forge"));
        assert_eq!(forged_line(FORGED_BLADE), "Forged Blade forged");
        assert_eq!(need_materials_line(), "Need 2 Ore, 1 Hide");
        for line in [forge_line("E"), forge_line("Space"), forged_line(FORGED_BLADE), need_materials_line()] {
            assert!(line.split_whitespace().count() <= 6 && line.chars().count() <= 44, "{line}");
        }
        assert!(crate::hud_presets::pulse_passes_clean_hide(&forged_line(FORGED_BLADE)));
        assert!(crate::hud_presets::pulse_passes_clean_hide(&need_materials_line()));
        assert_eq!(crate::skill_xp::SKILL_NAMES[SMITHING], "Smithing");
        assert_eq!(crate::skill_xp::level_up_line(SMITHING, 2), "Smithing · level 2");
        assert!((hearth_scale(0.0) - 1.0).abs() < 1e-5);
        assert!(hearth_scale(FORGE_PULSE_SECS) > 1.5);
        assert_eq!(pulse_step(0.5, 0.2), 0.3);
        assert_eq!(pulse_step(0.1, 0.4), 0.0);
    }

    /// FG1-P1 — Sanctuary placement clearance: well clear of spawn, mercy glows, ore veins, and Sanctuary fight home.
    #[test]
    fn fg1_p1_sanctuary_placement_clearance() {
        let f = Vec2::from_array(SANCTUARY_FORGE_SPOT);
        assert!(f.distance(Vec2::ZERO) > TAKE_REACH + 2.0, "clear of spawn seat");
        let glows = [Vec2::new(3.6, 0.0), Vec2::new(-2.4, 3.1), Vec2::new(1.2, -3.4)];
        for g in glows {
            assert!(f.distance(g) > TAKE_REACH + 1.5, "clear of mercy glow {g:?}");
        }
        for [vx, vz] in SANCTUARY_VEINS {
            assert!(f.distance(Vec2::new(vx, vz)) > TAKE_REACH + 2.0, "clear of ore vein [{vx}, {vz}]");
        }
        let fight = Vec2::from_array(crate::combat_core::STAVEHOLD_FIGHT_HOME);
        assert!(f.distance(fight) > TAKE_REACH + 5.0, "clear of Sanctuary fight home");
    }

    /// FG1-V1 — Forge spawns in Sanctuary only (none in Heartwood or Depths) with WorldMark and swaps cleanly on Place change.
    #[test]
    fn fg1_v1_spawns_in_sanctuary_and_swaps_by_place() {
        let mut app = forge_app(PlaceId::Sanctuary);
        let marks: Vec<(&str, MarkVerb)> = app.world_mut().query_filtered::<&WorldMark, With<ForgeAnvil>>().iter(app.world()).map(|m| (m.name, m.verb)).collect();
        assert_eq!(marks, vec![(FORGE_NAME, MarkVerb::Forge)]);

        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Heartwood;
        tick(&mut app, 0.016);
        assert_eq!(app.world_mut().query::<&ForgeAnvil>().iter(app.world()).count(), 0);

        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Depths;
        tick(&mut app, 0.016);
        assert_eq!(app.world_mut().query::<&ForgeAnvil>().iter(app.world()).count(), 0);

        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary;
        tick(&mut app, 0.016);
        assert_eq!(app.world_mut().query::<&ForgeAnvil>().iter(app.world()).count(), 1);
    }

    /// FG1-F1 — Forging with enough materials deducts 2 Ore + 1 Hide, grants Forged Blade, awards Smithing XP, pulses hearth, and shows toast.
    #[test]
    fn fg1_f1_forge_success_deducts_grants_xp_and_pulses() {
        let mut app = forge_app(PlaceId::Sanctuary);
        {
            let mut m = app.world_mut().resource_mut::<Materials>();
            m.ore = 3;
            m.hide = 2;
        }
        stand_at_forge(&mut app, 1.0);
        tick(&mut app, 0.016);
        let claimed = app.world_mut().query_filtered::<&WorldMark, With<ForgeAnvil>>().iter(app.world()).next().unwrap().claimed;
        assert!(claimed, "Forge owns E within reach");

        press_e(&mut app);
        let m = app.world().resource::<Materials>();
        assert_eq!((m.ore, m.hide), (1, 1), "deducted 2 Ore and 1 Hide");
        let g = app.world().resource::<CraftedGear>();
        assert_eq!(g.items, vec![FORGED_BLADE.to_string()]);
        assert_eq!(app.world().resource::<SkillXp>().xp[SMITHING], XP_PER_FORGE);
        assert_eq!(pulse(&app), forged_line(FORGED_BLADE));
        let hearth_s = app.world_mut().query_filtered::<&Transform, With<ForgeHearth>>().iter(app.world()).next().unwrap().scale.x;
        assert!(hearth_s > 1.5, "hearth embers flared on forge");
    }

    /// FG1-M1 — Missing materials shows exact refusal toast and deducts nothing, grants no item, awards no XP.
    #[test]
    fn fg1_m1_missing_materials_refuses_cleanly() {
        let mut app = forge_app(PlaceId::Sanctuary);
        {
            let mut m = app.world_mut().resource_mut::<Materials>();
            m.ore = 1;
            m.hide = 1;
        }
        stand_at_forge(&mut app, 1.0);
        press_e(&mut app);
        let m = app.world().resource::<Materials>();
        assert_eq!((m.ore, m.hide), (1, 1), "nothing deducted on refusal");
        assert!(app.world().resource::<CraftedGear>().items.is_empty());
        assert_eq!(app.world().resource::<SkillXp>().xp[SMITHING], 0);
        assert_eq!(pulse(&app), need_materials_line());
    }

    /// FG1-E1 — E-ownership gating: nearby mercy glow or use_owned_elsewhere() keeps E from the Forge.
    #[test]
    fn fg1_e1_e_ownership_gating() {
        let mut app = forge_app(PlaceId::Sanctuary);
        {
            let mut m = app.world_mut().resource_mut::<Materials>();
            m.ore = 4;
            m.hide = 2;
        }
        stand_at_forge(&mut app, 1.0);

        // Nearby mercy node owns E
        app.world_mut().resource_mut::<NearbyMercyNode>().in_range = true;
        press_e(&mut app);
        assert!(app.world().resource::<CraftedGear>().items.is_empty(), "mercy glow keeps E");
        let claimed = app.world_mut().query_filtered::<&WorldMark, With<ForgeAnvil>>().iter(app.world()).next().unwrap().claimed;
        assert!(!claimed);

        // Another Use (e.g. find_claims_e) owns E
        app.world_mut().resource_mut::<NearbyMercyNode>().in_range = false;
        app.world_mut().resource_mut::<FirstHarvestEpiphany>().find_claims_e = true;
        press_e(&mut app);
        assert!(app.world().resource::<CraftedGear>().items.is_empty(), "find gem keeps E");

        // Free E -> Forge takes it and sets hunt_claims_e
        app.world_mut().resource_mut::<FirstHarvestEpiphany>().find_claims_e = false;
        press_e(&mut app);
        assert_eq!(app.world().resource::<CraftedGear>().items.len(), 1);
        assert!(app.world().resource::<FirstHarvestEpiphany>().hunt_claims_e, "Forge spends E press");
    }

    /// FG1-S1 — Smithing counts toward Total Level (8 skills -> starts at Total Lv 8) and levels up cleanly.
    #[test]
    fn fg1_s1_smithing_total_level_and_level_up() {
        let mut s = SkillXp::default();
        assert_eq!(crate::skill_xp::total_level(&s.xp), 8, "eight skills start at Total Lv 8");
        let need = crate::skill_xp::xp_for_level(2);
        let lv = s.gain(SMITHING, need);
        assert_eq!(lv, Some(2));
        assert_eq!(crate::skill_xp::total_level(&s.xp), 9);
    }

    /// FG1-G1 — CraftedGear equips, clears, counts duplicates, and validates on load.
    #[test]
    fn fg1_g1_crafted_gear_helpers() {
        let mut g = CraftedGear::default();
        assert!(!g.equip(FORGED_BLADE));
        g.add(FORGED_BLADE);
        g.add(FORGED_BLADE);
        assert_eq!(g.count(FORGED_BLADE), 2);
        assert_eq!(g.distinct_names(), vec![FORGED_BLADE]);
        assert!(g.equip(FORGED_BLADE));
        assert_eq!(g.equipped_name(), Some(FORGED_BLADE));
        g.clear_equipped();
        assert_eq!(g.equipped_name(), None);

        let bad = CraftedGear::from_save(Some(vec![FORGED_BLADE.into()]), Some("Ghost Sword".into()));
        assert_eq!(bad.equipped_name(), None, "unowned equipped name dropped on load");
    }

    /// SIM-TICK-1 proof: when SimTickPlugin is active, Forge hearth pulse decays on fixed sim ticks.
    #[test]
    fn st1_forge_hearth_pulse_uses_sim_clock_fixed_ticks() {
        let mut app = forge_app(PlaceId::Sanctuary);
        app.add_plugins(crate::sim_tick::SimTickPlugin);
        {
            let mut m = app.world_mut().resource_mut::<Materials>();
            m.ore = 2;
            m.hide = 1;
        }
        stand_at_forge(&mut app, 1.0);
        press_e(&mut app);
        let start_pulse = app
            .world_mut()
            .query::<&ForgeAnvil>()
            .iter(app.world())
            .next()
            .expect("forge anvil")
            .pulse;
        assert!((start_pulse - FORGE_PULSE_SECS).abs() < 1e-6);

        // Sub-tick frame (20ms < 50ms) emits 0 sim ticks -> pulse stays unchanged.
        tick(&mut app, 0.020);
        let after_sub = app
            .world_mut()
            .query::<&ForgeAnvil>()
            .iter(app.world())
            .next()
            .expect("forge anvil")
            .pulse;
        assert!((after_sub - start_pulse).abs() < 1e-6);

        // Completing the 50ms tick (30ms more) emits 1 sim tick -> pulse drops by exactly 0.05s.
        tick(&mut app, 0.030);
        let after_tick = app
            .world_mut()
            .query::<&ForgeAnvil>()
            .iter(app.world())
            .next()
            .expect("forge anvil")
            .pulse;
        assert!((after_tick - (start_pulse - 0.05)).abs() < 1e-5);
    }

    fn base_crafted_equip(g: &mut CraftedGear, name: &str) -> bool {
        if g.items.iter().any(|i| i == name) {
            g.equipped = Some(name.to_string());
            true
        } else {
            false
        }
    }

    fn base_crafted_clear_equipped(g: &mut CraftedGear) {
        g.equipped = None;
    }

    fn base_crafted_remove_one(g: &mut CraftedGear, name: &str) -> bool {
        let Some(pos) = g.items.iter().position(|i| i == name) else {
            return false;
        };
        g.items.remove(pos);
        if g.equipped.as_deref() == Some(name) && !g.items.iter().any(|i| i == name) {
            g.equipped = None;
        }
        true
    }

    #[test]
    fn intent_seam_2_golden_crafted_gear_moves_match_base() {
        let mut old = CraftedGear::default();
        let mut new = old.clone();

        // Refusal: equip unowned returns false and leaves state byte-identical.
        assert_eq!(new.equip(FORGED_BLADE), base_crafted_equip(&mut old, FORGED_BLADE));
        assert!(!new.equip(FORGED_BLADE));
        assert_eq!(new, old);
        assert_eq!(new.equipped_name(), None);

        // Refusal: remove_one missing returns false and leaves state byte-identical.
        assert_eq!(new.remove_one(FORGED_BLADE), base_crafted_remove_one(&mut old, FORGED_BLADE));
        assert_eq!(new, old);
        assert!(new.items.is_empty());

        // Equip owned, clear, re-equip, remove 1 of 2 (keeps equipped), remove last (clears equipped).
        old.add(FORGED_BLADE);
        old.add(FORGED_BLADE);
        new.add(FORGED_BLADE);
        new.add(FORGED_BLADE);

        assert!(new.equip(FORGED_BLADE) && base_crafted_equip(&mut old, FORGED_BLADE));
        assert_eq!(new, old);
        assert_eq!(new.equipped_name(), Some(FORGED_BLADE));

        new.clear_equipped();
        base_crafted_clear_equipped(&mut old);
        assert_eq!(new, old);
        assert_eq!(new.equipped_name(), None);

        assert!(new.equip(FORGED_BLADE) && base_crafted_equip(&mut old, FORGED_BLADE));
        assert!(new.remove_one(FORGED_BLADE) && base_crafted_remove_one(&mut old, FORGED_BLADE));
        assert_eq!(new, old);
        assert_eq!(new.count(FORGED_BLADE), 1);
        assert_eq!(new.equipped_name(), Some(FORGED_BLADE));

        assert!(new.remove_one(FORGED_BLADE) && base_crafted_remove_one(&mut old, FORGED_BLADE));
        assert_eq!(new, old);
        assert_eq!(new.count(FORGED_BLADE), 0);
        assert_eq!(new.equipped_name(), None);
    }
}

