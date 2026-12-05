#![cfg(test)]
//! KEYS-NAMEHOUSE-REPRO-1 (K1a). Yard keyboard readers that still fire while the name plate is open. K1b is KEYS-NAMEHOUSE-GATE-1.

use bevy::prelude::*;

use crate::hour_sacred::HourSacred;
use crate::title_screen::LaunchDoor;

/// Owning card per reader that still fires on `LaunchDoor::NameHouse`. One row per measured leak.
const KNOWN_LEAKS: &[(&str, &str)] = &[];

const CENSUS_ROWS: &[&str] = &[
    "c01_crownstone_e", "c02_embassy_e", "c03_plaque_e", "c04_ledger_l", "c05_ledger_e", "c06_ledger_1",
    "c07_ledger_3", "c08_war_tab", "c09_companion_e", "c10_climate_e", "c11_mercy_t", "c12_factory_q", "s01_lineage_c",
];

fn listed(row: &str) -> bool {
    KNOWN_LEAKS.iter().any(|(key, _)| *key == row)
}

/// Control must fire in the yard. The plate records whether that same press still fires.
fn census(row: &str, mut make: impl FnMut(LaunchDoor) -> App, press: impl Fn(&mut App), fired: impl Fn(&App) -> bool) {
    let mut yard = make(LaunchDoor::InYard);
    press(&mut yard);
    yard.update();
    assert!(fired(&yard), "control");
    let mut plate = make(LaunchDoor::NameHouse);
    press(&mut plate);
    plate.update();
    let did = fired(&plate);
    assert!(did == listed(row), "{}", if did { "leak not listed" } else { "listed row is shielded" });
}

fn press(app: &mut App, key: KeyCode) {
    app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
}

fn finish(app: &mut App) {
    crate::test_env::single_thread(app);
}

/// `kh_sync::app` — PlayerInput, peace-default keys, no Bevy input pump (a pump would clear `just_pressed`).
fn yard(door: LaunchDoor) -> App {
    let mut app = crate::heartwood_plaque::kh_sync::app(shared::local_settings::LocalSettings::peace_defaults());
    app.insert_resource(door);
    app
}

/// Minimal app with a live `ButtonInput<KeyCode>` and the input-map set the readers order against.
fn keys(door: LaunchDoor) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins).init_resource::<ButtonInput<KeyCode>>().insert_resource(door).configure_sets(Update, crate::input::InputMapSet);
    app
}

fn lived_bind() -> crate::lived_hour_bind::LivedHourBind {
    crate::lived_hour_bind::LivedHourBind {
        hour: shared::climate_node::LivedHour::new_demo(),
        climate: shared::shard_climate::ShardClimate::default(),
        standing: shared::shard_standing::ShardStanding::default(),
        week: shared::week_audit::WeekAudit::default(),
        last_line: String::new(),
        guidance_hidden: false,
        focus_id: None,
        climate_slab: None,
    }
}

fn house_label() -> crate::title_screen::HouseLabel {
    let mut house = shared::house_name::HouseName::default();
    house.skip();
    house.skip_seals();
    house.skip_heritage();
    crate::title_screen::HouseLabel {
        house,
        persist_present: true,
        hour_two_held: true,
        book_held: true,
        settings_open: false,
        draft: String::new(),
        naming_offered: true,
        seals_offered: true,
    }
}

fn frontier_house(hour_three_complete: bool) -> HourSacred {
    use shared::space_law::{CharterKind, HexFlag, SpaceSession};
    HourSacred {
        session: SpaceSession { charter_id: Some("house-local".into()), hex: HexFlag::Frontier, kind: CharterKind::House, ..Default::default() },
        complete: true,
        hour_three_complete,
    }
}

/// crownstone.rs `crown_app` (Frontier House, book, embassy seated) plus the door.
fn crown(door: LaunchDoor) -> App {
    use shared::embassy::Embassy;
    use shared::ledger_bind::LedgerBoard;
    use shared::space_law::{CharterKind, HexFlag, SpaceSession};
    let mut app = yard(door);
    app.insert_resource(HourSacred {
        session: SpaceSession { charter_id: Some("house-local".into()), hex: HexFlag::Frontier, kind: CharterKind::House, ..Default::default() },
        complete: true,
        hour_three_complete: true,
    })
    .insert_resource(crate::embassy::EmbassyYard { embassy: Embassy { seated: true, ..Default::default() } })
    .insert_resource(crate::ledger_bind::LedgerYard { board: LedgerBoard::default(), sash_open: false })
    .insert_resource(crate::coop_voice::VoiceYard::default())
    .insert_resource(crate::thriving_moments::ThrivingMoments::default())
    .insert_resource(crate::first_harvest_epiphany::FirstHarvestEpiphany::default())
    .add_plugins(crate::crownstone::CrownstonePlugin);
    finish(&mut app);
    app
}

/// embassy.rs `pad_app` lamp: ridge, plant, hour two, `craft_next` ×3, not seated.
fn embassy(door: LaunchDoor) -> App {
    use crate::hour_sacred::{try_mark_hour_two_held, try_plant_house, try_ridge_tab};
    use shared::embassy::Embassy;
    use shared::fabricator::Fabricator;
    let mut hour = HourSacred::default();
    let mut factory = shared::vertical_factory::VerticalFactory::default();
    assert!(try_ridge_tab(&mut hour, true) && try_plant_house(&mut hour, &mut factory) && try_mark_hour_two_held(&mut hour, true, true));
    let mut fab = Fabricator::default();
    assert_eq!([fab.craft_next(), fab.craft_next(), fab.craft_next()], ["planted", "crafted", "unlocked"]);
    let mut app = yard(door);
    app.insert_resource(hour)
        .insert_resource(crate::fabricator::FabricatorYard { fab, bench_glow: 0.0 })
        .insert_resource(crate::embassy::EmbassyYard { embassy: Embassy::default() })
        .insert_resource(crate::coop_voice::VoiceYard::default())
        .insert_resource(crate::ledger_bind::LedgerYard { board: shared::ledger_bind::LedgerBoard::default(), sash_open: false })
        .insert_resource(crate::thriving_moments::ThrivingMoments::default())
        .insert_resource(crate::first_harvest_epiphany::FirstHarvestEpiphany::default())
        .insert_resource(crate::hex_travel::HexTravelState { current: shared::hex_travel::PlaceId::Sanctuary })
        .add_plugins(crate::embassy::EmbassyPlugin);
    finish(&mut app);
    app
}

/// heartwood_plaque.rs `app_at` the plaque spot, run through `HeartwoodPlaquePlugin`.
fn plaque(door: LaunchDoor) -> App {
    use crate::heartwood_plaque::{HeartwoodPlaquePlugin, PLAQUE_SPOT};
    let mut app = yard(door);
    app.insert_resource(crate::hex_travel::HexTravelState { current: shared::hex_travel::PlaceId::Heartwood })
        .insert_resource(crate::human_presence::SoftPresence { position: Vec3::new(PLAQUE_SPOT[0], 0.9, PLAQUE_SPOT[1]), ..Default::default() })
        .init_resource::<crate::first_harvest_epiphany::FirstHarvestEpiphany>()
        .add_plugins(HeartwoodPlaquePlugin);
    finish(&mut app);
    app
}

/// ledger_bind.rs `pad_bind_app` resources. `sash` / `book` are the row's live state. No disk `Default`.
fn ledger(door: LaunchDoor, hour: HourSacred, sash_open: bool) -> App {
    let mut app = keys(door);
    app.insert_resource(hour)
        .insert_resource(crate::ledger_bind::LedgerYard { board: shared::ledger_bind::LedgerBoard::default(), sash_open })
        .insert_resource(lived_bind())
        .insert_resource(crate::ledger_bind::HouseWeekBill::default())
        .insert_resource(house_label())
        .insert_resource(crate::infra_spill::EvidenceYard { witness: shared::infra_spill::InfraWitness::default() })
        .insert_resource(crate::input::PlayerInput::default())
        .insert_resource(crate::thriving_moments::ThrivingMoments::default())
        .insert_resource(crate::first_harvest_epiphany::FirstHarvestEpiphany::default())
        .add_plugins(crate::ledger_bind::LedgerBindPlugin);
    finish(&mut app);
    app
}

fn frontier_visitor() -> HourSacred {
    let mut hour = HourSacred::default();
    assert!(crate::hour_sacred::try_ridge_tab(&mut hour, true));
    hour
}

/// war_week.rs `tv_app(true)`: charter live, not Peace.
fn war_hour() -> HourSacred {
    use crate::hour_sacred::{try_mark_hour_two_held, try_plant_house, try_ridge_tab};
    let mut hour = HourSacred::default();
    let mut factory = shared::vertical_factory::VerticalFactory::default();
    assert!(try_ridge_tab(&mut hour, true) && try_plant_house(&mut hour, &mut factory) && try_mark_hour_two_held(&mut hour, true, true) && hour.charter_skin_live());
    hour
}

fn war(door: LaunchDoor) -> App {
    let mut app = keys(door);
    app.insert_resource(war_hour())
        .insert_resource(crate::fabricator::FabricatorYard { fab: shared::fabricator::Fabricator::default(), bench_glow: 0.0 })
        .insert_resource(crate::thriving_moments::ThrivingMoments::default())
        .add_plugins(crate::war_week::WarWeekPlugin);
    finish(&mut app);
    app
}

/// companion_bond.rs `bond_app(false)`: trust 0.6, deer in reach, no wood claim.
fn companion(door: LaunchDoor) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<crate::mercy_harvest_nodes::NearbyMercyNode>()
        .init_resource::<crate::input::PlayerInput>()
        .init_resource::<crate::living_practice_loop::SoftPlayerRealm>()
        .init_resource::<crate::human_presence::SoftPresence>()
        .init_resource::<crate::world_answer::WorldAnswer>()
        .insert_resource(door)
        .add_plugins(crate::companion_bond::CompanionBondPlugin);
    let here = Vec3::new(0.0, 0.9, 0.0);
    app.world_mut().resource_mut::<crate::human_presence::SoftPresence>().position = here;
    app.world_mut().resource_mut::<crate::living_practice_loop::SoftPlayerRealm>().current = Some(0);
    app.world_mut().spawn((Name::new("ResonantDeer"), Transform::from_translation(here + Vec3::new(0.4, 0.55, 0.4))));
    {
        let mut bond = app.world_mut().resource_mut::<crate::companion_bond::CompanionBond>();
        bond.trust = 0.6;
        bond.nearby = true;
    }
    finish(&mut app);
    app
}

/// shard_climate.rs `shard_app`: in range, one harvest tend already landed, 100 ms steps.
/// `CareTendHold` is private, so "fired" is the harmony step `care_tend` writes on the branch that sets `hold.fired`.
fn climate(door: LaunchDoor) -> App {
    let mut app = yard(door);
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(100)))
        .insert_resource(crate::mercy_harvest_nodes::NearbyMercyNode { in_range: true, ..Default::default() })
        .insert_resource(lived_bind())
        .insert_resource(crate::first_harvest_epiphany::FirstHarvestEpiphany { tends_this_session: 1, ..Default::default() })
        .init_resource::<GlobalAmbientLight>()
        .add_plugins(crate::shard_climate::ShardClimatePlugin);
    finish(&mut app);
    app.update();
    app
}

/// Prime the just-pressed frame, then hold E for 0.4 s. `census` adds the fifth 100 ms step (0.5 s ≥ 0.45 s).
fn hold_e(app: &mut App) {
    let key = crate::soft_play_bindings::INTERACT;
    press(app, key);
    app.update();
    app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear_just_pressed(key);
    for _ in 0..4 {
        app.update();
    }
}

fn mercy(door: LaunchDoor) -> App {
    let mut app = keys(door);
    app.init_resource::<crate::abundance_journey_echo::AbundanceJourneyEcho>()
        .init_resource::<crate::rbe_allocate_choice::RbeAllocateChoice>()
        .init_resource::<crate::lattice_flow_share::LatticeFlowShare>()
        .init_resource::<crate::steam_abundance_mirror::SteamAbundanceMirror>()
        .add_plugins(crate::mercy_transporters::MercyTransportersPlugin);
    finish(&mut app);
    app
}

/// vertical_factory.rs `factory_app`: Frontier, no charter.
fn factory(door: LaunchDoor) -> App {
    let hour = frontier_visitor();
    assert!(hour.session.charter_id.is_none());
    let mut app = keys(door);
    app.insert_resource(hour)
        .insert_resource(crate::vertical_factory::FactoryYard { factory: shared::vertical_factory::VerticalFactory::default() })
        .insert_resource(crate::input::PlayerInput::default())
        .insert_resource(crate::thriving_moments::ThrivingMoments::default())
        .add_plugins(crate::vertical_factory::VerticalFactoryPlugin);
    finish(&mut app);
    app
}

fn lineage(door: LaunchDoor) -> App {
    let mut app = keys(door);
    app.init_resource::<crate::world_answer::WorldAnswer>()
        .init_resource::<crate::harvest_feel::SoftRbePool>()
        .init_resource::<Assets<bevy::pbr::StandardMaterial>>()
        .add_plugins(crate::player_lineage::PlayerLineagePlugin);
    finish(&mut app);
    app
}

fn use_key(app: &mut App) {
    press(app, crate::soft_play_bindings::INTERACT);
}

fn board_taken(app: &App) -> bool {
    app.world().resource::<crate::ledger_bind::LedgerYard>().board.open().map(|c| c.state) == Some(shared::ledger_bind::ContractState::Taken)
}

fn hex_signed(app: &App) -> bool {
    let hour = app.world().resource::<HourSacred>();
    let bind = app.world().resource::<crate::lived_hour_bind::LivedHourBind>();
    hour.session.warrant.x >= 10.0 || bind.standing.declared_lethal
}

#[test]
fn k1a_c01_crownstone_e() {
    census("c01_crownstone_e", crown, use_key, |app| app.world().resource::<crate::crownstone::CrownstoneYard>().stone.witnessed);
}
#[test]
fn k1a_c02_embassy_e() {
    census("c02_embassy_e", embassy, use_key, |app| app.world().resource::<crate::embassy::EmbassyYard>().embassy.seated);
}
#[test]
fn k1a_c03_plaque_e() {
    census("c03_plaque_e", plaque, use_key, |app| app.world().resource::<crate::heartwood_plaque::PlaqueSession>().open);
}
#[test]
fn k1a_c04_ledger_l() {
    census("c04_ledger_l", |door| ledger(door, frontier_visitor(), false), |app| press(app, crate::soft_play_bindings::LEDGER), |app| app.world().resource::<crate::ledger_bind::LedgerYard>().sash_open);
}
#[test]
fn k1a_c05_ledger_e() {
    census("c05_ledger_e", |door| ledger(door, frontier_house(true), true), use_key, board_taken);
}
#[test]
fn k1a_c06_ledger_1() {
    census("c06_ledger_1", |door| ledger(door, frontier_house(true), true), |app| press(app, KeyCode::Digit1), board_taken);
}
#[test]
fn k1a_c07_ledger_3() {
    crate::loot_drops::tests::in_user_dir("k1a-c07", |_| census("c07_ledger_3", |door| ledger(door, frontier_house(true), true), |app| press(app, KeyCode::Digit3), hex_signed));
}
#[test]
fn k1a_c08_war_tab() {
    census("c08_war_tab", war, |app| press(app, crate::soft_play_bindings::CHART), |app| app.world().resource::<crate::war_week::WarYard>().sash_open);
}
#[test]
fn k1a_c09_companion_e() {
    census("c09_companion_e", companion, use_key, |app| app.world().resource::<crate::companion_bond::CompanionBond>().mounted);
}
#[test]
fn k1a_c10_climate_e() {
    crate::loot_drops::tests::in_user_dir("k1a-c10", |_| census("c10_climate_e", climate, hold_e, |app| app.world().resource::<crate::lived_hour_bind::LivedHourBind>().climate.harmony >= 0.60));
}
#[test]
fn k1a_c11_mercy_t() {
    census("c11_mercy_t", mercy, |app| press(app, crate::soft_play_bindings::MERCY_TRANSPORTERS), |app| !app.world().resource::<crate::mercy_transporters::MercyTransporters>().enabled);
}
#[test]
fn k1a_c12_factory_q() {
    census("c12_factory_q", factory, |app| press(app, crate::soft_play_bindings::BUILD_WHEEL), |app| app.world().resource::<HourSacred>().session.charter_id.is_some());
}
#[test]
fn k1a_s01_lineage_c_shielded() {
    assert!(!listed("s01_lineage_c"));
    census("s01_lineage_c", lineage, |app| press(app, KeyCode::KeyC), |app| app.world().resource::<crate::player_lineage::PlayerLineage>().current != crate::player_lineage::Lineage::Human);
}
#[test]
fn k1a_t01_known_leaks_rows_are_real() {
    let mut seen = std::collections::BTreeSet::new();
    for (key, card) in KNOWN_LEAKS {
        assert!(!card.is_empty() && *card == "KEYS-NAMEHOUSE-GATE-1", "{key}");
        assert!(CENSUS_ROWS.contains(key), "{key}");
        assert!(seen.insert(*key), "{key}");
    }
    let src = include_str!("keys_namehouse_repro.rs");
    for row in CENSUS_ROWS {
        assert!(src.contains(&format!("#[test]\nfn k1a_{row}")), "{row}");
        assert!(src.contains(&format!("census(\"{row}\"")), "{row}");
    }
}

#[test]
fn k1b_g01_name_plate_open_only_for_name_house() {
    assert!(!crate::title_screen::name_plate_open(None));
    for door in [LaunchDoor::Title, LaunchDoor::InYard, LaunchDoor::NameHouse, LaunchDoor::HouseDress] {
        assert_eq!(crate::title_screen::name_plate_open(Some(&door)), door == LaunchDoor::NameHouse, "{door:?}");
    }
}

#[test]
fn k1b_p01_pad_south_does_not_witness_on_the_plate() {
    census("p01_crownstone_south", crown, |app| { crate::heartwood_plaque::kh_sync::south(app); }, |app| app.world().resource::<crate::crownstone::CrownstoneYard>().stone.witnessed);
}

#[test]
fn k1b_r01_readers_resume_when_the_plate_closes() {
    let mut app = crown(LaunchDoor::NameHouse);
    press(&mut app, crate::soft_play_bindings::INTERACT);
    app.update();
    assert!(!app.world().resource::<crate::crownstone::CrownstoneYard>().stone.witnessed, "plate");
    app.insert_resource(LaunchDoor::InYard);
    {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(crate::soft_play_bindings::INTERACT);
        keys.clear();
    }
    press(&mut app, crate::soft_play_bindings::INTERACT);
    app.update();
    assert!(app.world().resource::<crate::crownstone::CrownstoneYard>().stone.witnessed, "resumed");
}
