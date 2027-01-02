#![cfg(test)]
//! KEYS-NAMEHOUSE-REPRO-1 (K1a). Yard keyboard readers that still fire while the name plate is open. K1b is KEYS-NAMEHOUSE-GATE-1. K1c-a is KEYS-CAPTURE-REPRO-1. K1c-b is KEYS-CAPTURE-GATE-1. K1d-a is KEYS-CAPTURE-REPRO-2. K1d-b is KEYS-CAPTURE-GATE-2. K1e is KEYS-CAPTURE-GATE-3. K1h is KEYS-CAPTURE-TITLE-1.

use bevy::prelude::*;

use crate::hour_sacred::HourSacred;
use crate::title_screen::LaunchDoor;

/// Owning card per reader that still fires on `LaunchDoor::NameHouse`. One row per measured leak.
const KNOWN_LEAKS: &[(&str, &str)] = &[];

const CENSUS_ROWS: &[&str] = &[
    "c01_crownstone_e", "c02_embassy_e", "c03_plaque_e", "c04_ledger_l", "c05_ledger_e", "c06_ledger_1",
    "c07_ledger_3", "c08_war_tab", "c09_companion_e", "c10_climate_e", "c11_mercy_t", "c12_factory_q", "c13_hour_tab",
    "h01_harvest_take", "h02_harvest_hold_tend", "h03_depths_tend", "h04_lip_shelf_tend", "h05_wards_tend",
    "h06_hybrid_attune", "h07_redemption_tend", "h08_well_act",
    "e04_ledger_l", "e06_ledger_1", "e07_ledger_3", "e08_war_tab", "e11_mercy_t", "e13_hour_tab",
    "p01_practice_p_toggle", "p02_practice_shift_p_dismiss", "p03_practice_e_credit", "ep01_practice_p",
];

/// every measured cell is gated by K1d-b
const CTX_LEAKS: &[(&str, &[&str])] = &[];

/// every measured cell is gated by K1d-b
const EDIT_LEAKS: &[&str] = &[];

/// One `(fn name, call needle)` per `census(` / `census_ctx(` / `census_edit(` in this file. The needle's comma keeps the row key exact.
const CENSUS_TESTS: &[(&str, &str)] = &[
    ("k1a_c01_crownstone_e", "census(\"c01_crownstone_e\","),
    ("k1a_c02_embassy_e", "census(\"c02_embassy_e\","),
    ("k1a_c03_plaque_e", "census(\"c03_plaque_e\","),
    ("k1a_c04_ledger_l", "census(\"c04_ledger_l\","),
    ("k1a_c05_ledger_e", "census(\"c05_ledger_e\","),
    ("k1a_c06_ledger_1", "census(\"c06_ledger_1\","),
    ("k1a_c07_ledger_3", "census(\"c07_ledger_3\","),
    ("k1a_c08_war_tab", "census(\"c08_war_tab\","),
    ("k1a_c09_companion_e", "census(\"c09_companion_e\","),
    ("k1a_c10_climate_e", "census(\"c10_climate_e\","),
    ("k1a_c11_mercy_t", "census(\"c11_mercy_t\","),
    ("k1a_c12_factory_q", "census(\"c12_factory_q\","),
    ("k1b_p01_pad_south_does_not_witness_on_the_plate", "census(\"p01_crownstone_south\","),
    ("k1c_c01_crownstone_e", "census_ctx(\"c01_crownstone_e\","),
    ("k1c_c02_embassy_e", "census_ctx(\"c02_embassy_e\","),
    ("k1c_c03_plaque_e", "census_ctx(\"c03_plaque_e\","),
    ("k1c_c04_ledger_l", "census_ctx(\"c04_ledger_l\","),
    ("k1c_c05_ledger_e", "census_ctx(\"c05_ledger_e\","),
    ("k1c_c06_ledger_1", "census_ctx(\"c06_ledger_1\","),
    ("k1c_c07_ledger_3", "census_ctx(\"c07_ledger_3\","),
    ("k1c_c08_war_tab", "census_ctx(\"c08_war_tab\","),
    ("k1c_c09_companion_e", "census_ctx(\"c09_companion_e\","),
    ("k1c_c10_climate_e", "census_ctx(\"c10_climate_e\","),
    ("k1c_c11_mercy_t", "census_ctx(\"c11_mercy_t\","),
    ("k1c_c12_factory_q", "census_ctx(\"c12_factory_q\","),
    ("k1c_c13_hour_tab", "census_ctx(\"c13_hour_tab\","),
    ("k1d_h01_harvest_take", "census_ctx(\"h01_harvest_take\","),
    ("k1d_h02_harvest_hold_tend", "census_ctx(\"h02_harvest_hold_tend\","),
    ("k1d_h03_depths_tend", "census_ctx(\"h03_depths_tend\","),
    ("k1d_h04_lip_shelf_tend", "census_ctx(\"h04_lip_shelf_tend\","),
    ("k1d_h05_wards_tend", "census_ctx(\"h05_wards_tend\","),
    ("k1d_h06_hybrid_attune", "census_ctx(\"h06_hybrid_attune\","),
    ("k1d_h07_redemption_tend", "census_ctx(\"h07_redemption_tend\","),
    ("k1d_h08_well_act", "census_ctx(\"h08_well_act\","),
    ("k1d_e04_ledger_l", "census_edit(\"e04_ledger_l\","),
    ("k1d_e06_ledger_1", "census_edit(\"e06_ledger_1\","),
    ("k1d_e07_ledger_3", "census_edit(\"e07_ledger_3\","),
    ("k1d_e08_war_tab", "census_edit(\"e08_war_tab\","),
    ("k1d_e11_mercy_t", "census_edit(\"e11_mercy_t\","),
    ("k1d_e13_hour_tab", "census_edit(\"e13_hour_tab\","),
    ("k1e_p01_practice_p_toggle", "census_ctx(\"p01_practice_p_toggle\","),
    ("k1e_p02_practice_shift_p_dismiss", "census_ctx(\"p02_practice_shift_p_dismiss\","),
    ("k1e_p03_practice_e_credit", "census_ctx(\"p03_practice_e_credit\","),
    ("k1e_ep01_practice_p", "census_edit(\"ep01_practice_p\","),
];

fn listed(row: &str) -> bool {
    KNOWN_LEAKS.iter().any(|(key, _)| *key == row)
}

/// A census call in code. `trim_start()` begins with the needle, or the needle begins a call later on that code line (`in_user_dir` wrappers). Text after `//` does not count.
fn census_needle_line(line: &str, needle: &str) -> bool {
    let code = line.trim_start().split("//").next().unwrap_or("");
    let Some(at) = code.find(needle) else {
        return false;
    };
    if at == 0 {
        return true;
    }
    let prev = code.as_bytes()[at - 1];
    !prev.is_ascii_alphanumeric() && prev != b'_'
}

/// One string per source line. Line comments and block comments, including spans that cross lines, are blanked to spaces. The line count matches `src.lines()`.
fn census_code(src: &str) -> Vec<String> {
    let mut out = String::with_capacity(src.len());
    let mut chars = src.chars().peekable();
    let mut block = false;
    while let Some(ch) = chars.next() {
        if block {
            if ch == '*' && chars.peek() == Some(&'/') {
                chars.next();
                out.push(' ');
                out.push(' ');
                block = false;
            } else if ch == '\n' {
                out.push('\n');
            } else {
                out.push(' ');
            }
            continue;
        }
        if ch == '/' && chars.peek() == Some(&'/') {
            out.push(' ');
            while let Some(next) = chars.peek().copied() {
                if next == '\n' {
                    break;
                }
                chars.next();
                out.push(' ');
            }
            continue;
        }
        if ch == '/' && chars.peek() == Some(&'*') {
            chars.next();
            out.push(' ');
            out.push(' ');
            block = true;
            continue;
        }
        out.push(ch);
    }
    out.lines().map(str::to_string).collect()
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

#[derive(Clone, Copy)]
enum Ctx { Title, HouseDress, Persona, Pause, Places, Licences, NameHouse }

const CTXS: [Ctx; 7] = [Ctx::Title, Ctx::HouseDress, Ctx::Persona, Ctx::Pause, Ctx::Places, Ctx::Licences, Ctx::NameHouse];

impl Ctx {
    fn name(self) -> &'static str {
        match self {
            Ctx::Title => "title",
            Ctx::HouseDress => "house_dress",
            Ctx::Persona => "persona",
            Ctx::Pause => "pause",
            Ctx::Places => "places",
            Ctx::Licences => "licences",
            Ctx::NameHouse => "name_house",
        }
    }
}

/// Flags only. The row builder has already run with `LaunchDoor::InYard`.
fn arm(app: &mut App, ctx: Ctx) {
    match ctx {
        Ctx::Title => {
            app.insert_resource(LaunchDoor::Title);
        }
        Ctx::HouseDress => {
            app.insert_resource(LaunchDoor::HouseDress);
        }
        Ctx::Persona => {
            app.insert_resource(LaunchDoor::Title);
            let mut persona = crate::title_screen::PersonaCreatorState::default();
            persona.open = true;
            app.insert_resource(persona);
        }
        Ctx::Pause => {
            let mut label = house_label();
            label.settings_open = true;
            app.insert_resource(label);
        }
        Ctx::Places => {
            let mut plate = crate::hex_travel::PlacesPlate::default();
            plate.open = true;
            app.insert_resource(plate);
        }
        Ctx::Licences => {
            let mut screen = crate::licences_screen::LicencesScreen::default();
            screen.open = true;
            app.insert_resource(screen);
        }
        Ctx::NameHouse => {
            app.insert_resource(LaunchDoor::NameHouse);
        }
    }
}

/// HUD edit, the way `k1c` arms a capture flag: `Default`, then the one field.
fn arm_edit(app: &mut App) {
    let mut edit = crate::hud_edit_mode::HudEditMode::default();
    edit.active = true;
    app.insert_resource(edit);
}

fn disarm_edit(app: &mut App) {
    app.world_mut().resource_mut::<crate::hud_edit_mode::HudEditMode>().active = false;
}

/// Put the yard back in control: door `InYard`, persona closed, pause / Places / Licences shut.
fn disarm(app: &mut App, ctx: Ctx) {
    match ctx {
        Ctx::Title | Ctx::HouseDress => {
            app.insert_resource(LaunchDoor::InYard);
        }
        Ctx::Persona => {
            app.insert_resource(LaunchDoor::InYard);
            app.world_mut().resource_mut::<crate::title_screen::PersonaCreatorState>().open = false;
        }
        Ctx::Pause => {
            app.world_mut().resource_mut::<crate::title_screen::HouseLabel>().settings_open = false;
        }
        Ctx::Places => {
            app.world_mut().resource_mut::<crate::hex_travel::PlacesPlate>().open = false;
        }
        Ctx::Licences => {
            app.world_mut().resource_mut::<crate::licences_screen::LicencesScreen>().open = false;
        }
        Ctx::NameHouse => {
            app.insert_resource(LaunchDoor::InYard);
        }
    }
}

/// Yard control must fire. Each capture context then records whether that same press still fires.
fn census_ctx(row: &str, mut make: impl FnMut(LaunchDoor) -> App, press: impl Fn(&mut App), fired: impl Fn(&App) -> bool) {
    let mut yard = make(LaunchDoor::InYard);
    press(&mut yard);
    yard.update();
    assert!(fired(&yard), "control");
    let mut got = Vec::new();
    for ctx in CTXS {
        let mut app = make(LaunchDoor::InYard);
        arm(&mut app, ctx);
        press(&mut app);
        app.update();
        if fired(&app) {
            got.push(ctx.name());
        }
    }
    let listed = CTX_LEAKS.iter().find(|(key, _)| *key == row).map(|(_, ctxs)| *ctxs).unwrap_or(&[]);
    let mut bad = Vec::new();
    for ctx in CTXS {
        let name = ctx.name();
        let did = got.iter().any(|got| *got == name);
        let is_listed = listed.iter().any(|got| *got == name);
        if did != is_listed {
            bad.push(if did { format!("leak not listed: {row}@{name}") } else { format!("listed row is shielded: {row}@{name}") });
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("; "));
    assert_eq!(got.as_slice(), listed, "{row}");
}

/// Yard control must fire. HUD edit then records whether that same press still fires.
fn census_edit(row: &str, mut make: impl FnMut(LaunchDoor) -> App, press: impl Fn(&mut App), fired: impl Fn(&App) -> bool) {
    let mut yard = make(LaunchDoor::InYard);
    press(&mut yard);
    yard.update();
    assert!(fired(&yard), "control");
    let mut app = make(LaunchDoor::InYard);
    arm_edit(&mut app);
    press(&mut app);
    app.update();
    let did = fired(&app);
    let is_listed = EDIT_LEAKS.contains(&row);
    assert!(did == is_listed, "{}", if did { format!("leak not listed: {row}@edit") } else { format!("listed row is shielded: {row}@edit") });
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


/// Peace hour, allocation ready. Plugin load is disk-backed, so re-insert Peace after `add_plugins`.
fn hour_tab(door: LaunchDoor) -> App {
    let mut bind = lived_bind();
    bind.hour.allocation.flow = 1;
    let mut app = keys(door);
    app.add_plugins(crate::hour_sacred::HourSacredPlugin);
    app.insert_resource(HourSacred::default());
    app.insert_resource(bind);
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
fn nsq1_c_does_nothing_with_the_lineage_plugin() {
    use crate::human_inventory::HumanInventory;
    use crate::player_lineage::{Lineage, PlayerLineage};

    let all = [Lineage::Human, Lineage::Cydruid, Lineage::Quellorian, Lineage::Draek, Lineage::Ambrosian];
    for start in all {
        for from_character in [false, true] {
            // Yard, the name plate, every capture context, HUD edit and a Peace rebind to C.
            for case in 0..11 {
                let mut app = keys(if case == 1 { LaunchDoor::NameHouse } else { LaunchDoor::InYard });
                app.init_resource::<crate::world_answer::WorldAnswer>()
                    .init_resource::<crate::harvest_feel::SoftRbePool>()
                    .init_resource::<Assets<bevy::pbr::StandardMaterial>>()
                    .add_plugins(crate::player_lineage::PlayerLineagePlugin)
                    .init_resource::<HumanInventory>();
                finish(&mut app);
                {
                    let mut lineage = app.world_mut().resource_mut::<PlayerLineage>();
                    lineage.current = start;
                    lineage.from_character = from_character;
                }
                {
                    let mut inv = app.world_mut().resource_mut::<HumanInventory>();
                    inv.pickup_line = "existing".into();
                    inv.pickup_until = 3.0;
                }
                match case {
                    0 | 1 => {}
                    2..=8 => arm(&mut app, CTXS[case - 2]),
                    9 => arm_edit(&mut app),
                    _ => {
                        let mut settings = shared::local_settings::LocalSettings::peace_defaults();
                        settings.key_use = shared::local_settings::PeaceKey::C;
                        app.insert_resource(crate::local_settings::LocalSettingsState { inner: settings, dirty: false });
                    }
                }
                for _ in 0..2 {
                    {
                        let mut kb = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
                        kb.release_all();
                        kb.clear();
                    }
                    press(&mut app, KeyCode::KeyC);
                    app.update();
                    let lineage = app.world().resource::<PlayerLineage>();
                    assert_eq!((lineage.current, lineage.from_character), (start, from_character), "{start:?} case {case}");
                    let inv = app.world().resource::<HumanInventory>();
                    assert_eq!((inv.pickup_line.as_str(), inv.pickup_until), ("existing", 3.0), "{start:?} case {case}");
                }
                if case == 10 {
                    assert_eq!(
                        app.world().resource::<crate::local_settings::LocalSettingsState>().inner.key_use,
                        shared::local_settings::PeaceKey::C
                    );
                }
            }
        }
    }
}
#[test]
fn k1a_t01_known_leaks_rows_are_real() {
    let mut seen = std::collections::BTreeSet::new();
    for (key, card) in KNOWN_LEAKS {
        assert!(!card.is_empty() && *card == "KEYS-NAMEHOUSE-GATE-1", "{key}");
        assert!(CENSUS_ROWS.contains(key), "{key}");
        assert!(seen.insert(*key), "{key}");
    }
    let ctxs = ["title", "house_dress", "persona", "pause", "places", "licences", "name_house"];
    for (key, listed) in CTX_LEAKS {
        assert!(CENSUS_ROWS.contains(key), "{key}");
        for ctx in *listed {
            assert!(ctxs.contains(ctx), "{key}@{ctx}");
        }
    }
    let mut seen_edit = std::collections::BTreeSet::new();
    for key in EDIT_LEAKS {
        assert!(CENSUS_ROWS.contains(key), "{key}");
        assert!(seen_edit.insert(*key), "{key}");
    }
    let lines: Vec<&str> = include_str!("keys_namehouse_repro.rs").lines().collect();
    let code = census_code(include_str!("keys_namehouse_repro.rs"));
    assert_eq!(code.len(), lines.len());
    for (name, needle) in CENSUS_TESTS {
        let hits: Vec<usize> = lines.iter().enumerate().filter(|(_, line)| line.trim_end() == format!("fn {name}() {{")).map(|(i, _)| i).collect();
        assert_eq!(hits.len(), 1, "{name}");
        let at = hits[0];
        assert!(at > 0 && lines[at - 1] == "#[test]", "{name}");
        let body_end = code[at + 1..].iter().position(|line| line.as_str() == "}").unwrap_or_else(|| panic!("{name}"));
        let body = &code[at + 1..at + 1 + body_end];
        assert_eq!(body.iter().filter(|line| census_needle_line(line, needle)).count(), 1, "{name}");
    }
    let calls = code.iter().filter(|line| census_needle_line(line, "census(\"") || census_needle_line(line, "census_ctx(\"") || census_needle_line(line, "census_edit(\"")).count();
    assert_eq!(calls, CENSUS_TESTS.len());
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
#[test]
fn k1c_c01_crownstone_e() {
    census_ctx("c01_crownstone_e", crown, use_key, |app| app.world().resource::<crate::crownstone::CrownstoneYard>().stone.witnessed);
}
#[test]
fn k1c_c02_embassy_e() {
    census_ctx("c02_embassy_e", embassy, use_key, |app| app.world().resource::<crate::embassy::EmbassyYard>().embassy.seated);
}
#[test]
fn k1c_c03_plaque_e() {
    census_ctx("c03_plaque_e", plaque, use_key, |app| app.world().resource::<crate::heartwood_plaque::PlaqueSession>().open);
}
#[test]
fn k1c_c04_ledger_l() {
    census_ctx("c04_ledger_l", |door| ledger(door, frontier_visitor(), false), |app| press(app, crate::soft_play_bindings::LEDGER), |app| app.world().resource::<crate::ledger_bind::LedgerYard>().sash_open);
}
#[test]
fn k1c_c05_ledger_e() {
    census_ctx("c05_ledger_e", |door| ledger(door, frontier_house(true), true), use_key, board_taken);
}
#[test]
fn k1c_c06_ledger_1() {
    census_ctx("c06_ledger_1", |door| ledger(door, frontier_house(true), true), |app| press(app, KeyCode::Digit1), board_taken);
}
#[test]
fn k1c_c07_ledger_3() {
    crate::loot_drops::tests::in_user_dir("k1c-c07", |_| census_ctx("c07_ledger_3", |door| ledger(door, frontier_house(true), true), |app| press(app, KeyCode::Digit3), hex_signed));
}
#[test]
fn k1c_c08_war_tab() {
    census_ctx("c08_war_tab", war, |app| press(app, crate::soft_play_bindings::CHART), |app| app.world().resource::<crate::war_week::WarYard>().sash_open);
}
#[test]
fn k1c_c09_companion_e() {
    census_ctx("c09_companion_e", companion, use_key, |app| app.world().resource::<crate::companion_bond::CompanionBond>().mounted);
}
#[test]
fn k1c_c10_climate_e() {
    crate::loot_drops::tests::in_user_dir("k1c-c10", |_| census_ctx("c10_climate_e", climate, hold_e, |app| app.world().resource::<crate::lived_hour_bind::LivedHourBind>().climate.harmony >= 0.60));
}
#[test]
fn k1c_c11_mercy_t() {
    census_ctx("c11_mercy_t", mercy, |app| press(app, crate::soft_play_bindings::MERCY_TRANSPORTERS), |app| !app.world().resource::<crate::mercy_transporters::MercyTransporters>().enabled);
}
#[test]
fn k1c_c12_factory_q() {
    census_ctx("c12_factory_q", factory, |app| press(app, crate::soft_play_bindings::BUILD_WHEEL), |app| app.world().resource::<HourSacred>().session.charter_id.is_some());
}
#[test]
fn k1c_c13_hour_tab() {
    crate::loot_drops::tests::in_user_dir("k1c-c13", |_| census_ctx("c13_hour_tab", hour_tab, |app| press(app, crate::soft_play_bindings::CHART), |app| app.world().resource::<HourSacred>().hex() != shared::space_law::HexFlag::Peace));
}
/// Name-plate hex is Frontier, so Tab does not take the ridge. Peace firing is `k1c_c13_hour_tab`'s yard control.
#[test]
fn k1c_c13n_hour_tab_inert_on_name_plate() {
    crate::loot_drops::tests::in_user_dir("k1c-c13n", |_| {
        let mut app = hour_tab(LaunchDoor::NameHouse);
        let plate = frontier_house(true);
        app.insert_resource(plate);
        let before = app.world().resource::<HourSacred>().clone();
        assert_eq!(before.hex(), shared::space_law::HexFlag::Frontier);
        assert!(before.complete && before.charter_skin_live());
        let ready = {
            let bind = app.world().resource::<crate::lived_hour_bind::LivedHourBind>();
            shared::space_law::SpaceSession::hour_two_door_ready(bind.hour.allocation.flow, bind.hour.allocation.reserve)
        };
        assert!(ready);
        assert_eq!(*app.world().resource::<LaunchDoor>(), LaunchDoor::NameHouse);
        press(&mut app, crate::soft_play_bindings::CHART);
        app.update();
        let hour = app.world().resource::<HourSacred>();
        assert_eq!(hour.hex(), before.hex());
        assert_eq!(hour.session, before.session);
    });
}
#[test]
fn k1c_x01_contexts_are_armed() {
    for ctx in CTXS {
        let mut app = App::new();
        arm(&mut app, ctx);
        match ctx {
            Ctx::Title => assert_eq!(*app.world().resource::<LaunchDoor>(), LaunchDoor::Title),
            Ctx::HouseDress => assert_eq!(*app.world().resource::<LaunchDoor>(), LaunchDoor::HouseDress),
            Ctx::Persona => {
                assert_eq!(*app.world().resource::<LaunchDoor>(), LaunchDoor::Title);
                assert!(app.world().resource::<crate::title_screen::PersonaCreatorState>().open);
            }
            Ctx::Pause => assert!(app.world().resource::<crate::title_screen::HouseLabel>().settings_open),
            Ctx::Places => assert!(app.world().resource::<crate::hex_travel::PlacesPlate>().open),
            Ctx::Licences => assert!(app.world().resource::<crate::licences_screen::LicencesScreen>().open),
            Ctx::NameHouse => assert_eq!(*app.world().resource::<LaunchDoor>(), LaunchDoor::NameHouse),
        }
    }
}

#[test]
fn k1c_g02_keys_captured_truth_table() {
    let label = house_label();
    let licences = crate::licences_screen::LicencesScreen::default();
    let places = crate::hex_travel::PlacesPlate::default();
    assert!(!label.settings_open && !licences.open && !places.open);
    assert!(!crate::title_screen::keys_captured(None, None, None, None));
    assert!(!crate::title_screen::keys_captured(Some(&LaunchDoor::InYard), Some(&label), Some(&licences), Some(&places)));
    for door in [LaunchDoor::Title, LaunchDoor::NameHouse, LaunchDoor::HouseDress] {
        assert!(crate::title_screen::keys_captured(Some(&door), Some(&label), Some(&licences), Some(&places)), "{door:?}");
    }
    assert!(!crate::title_screen::name_plate_open(None));
    for door in [LaunchDoor::Title, LaunchDoor::InYard, LaunchDoor::NameHouse, LaunchDoor::HouseDress] {
        assert_eq!(crate::title_screen::name_plate_open(Some(&door)), door == LaunchDoor::NameHouse, "{door:?}");
    }
    let mut pause = label.clone();
    pause.settings_open = true;
    assert!(crate::title_screen::keys_captured(Some(&LaunchDoor::InYard), Some(&pause), Some(&licences), Some(&places)));
    pause.settings_open = false;
    assert!(!crate::title_screen::keys_captured(Some(&LaunchDoor::InYard), Some(&pause), Some(&licences), Some(&places)));
    let mut licences_open = crate::licences_screen::LicencesScreen::default();
    licences_open.open = true;
    assert!(crate::title_screen::keys_captured(Some(&LaunchDoor::InYard), Some(&label), Some(&licences_open), Some(&places)));
    licences_open.open = false;
    assert!(!crate::title_screen::keys_captured(Some(&LaunchDoor::InYard), Some(&label), Some(&licences_open), Some(&places)));
    let mut places_open = places.clone();
    places_open.open = true;
    assert!(crate::title_screen::keys_captured(Some(&LaunchDoor::InYard), Some(&label), Some(&licences), Some(&places_open)));
    places_open.open = false;
    assert!(!crate::title_screen::keys_captured(Some(&LaunchDoor::InYard), Some(&label), Some(&licences), Some(&places_open)));
}

#[test]
fn k1c_r02_readers_resume_when_each_context_closes() {
    for ctx in CTXS {
        let mut app = crown(LaunchDoor::InYard);
        arm(&mut app, ctx);
        press(&mut app, crate::soft_play_bindings::INTERACT);
        app.update();
        assert!(!app.world().resource::<crate::crownstone::CrownstoneYard>().stone.witnessed, "{}", ctx.name());
        disarm(&mut app, ctx);
        {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.release(crate::soft_play_bindings::INTERACT);
            keys.clear();
        }
        press(&mut app, crate::soft_play_bindings::INTERACT);
        app.update();
        assert!(app.world().resource::<crate::crownstone::CrownstoneYard>().stone.witnessed, "resumed {}", ctx.name());
    }
}

fn tap_interact(app: &mut App) {
    app.world_mut().resource_mut::<crate::input::PlayerInput>().interact = true;
}

/// Hold past `TEND_HOLD` the way `player_input_tend_app` tends: held level, no tap. A tap returns before the hold.
fn hold_harvest(app: &mut App) {
    {
        let mut input = app.world_mut().resource_mut::<crate::input::PlayerInput>();
        input.interact = false;
        input.interact_held = true;
    }
    app.update();
    *app.world_mut().resource_mut::<bevy::time::TimeUpdateStrategy>() =
        bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f64(0.5));
}

fn press_use(app: &mut App) {
    press(app, crate::soft_play_bindings::INTERACT);
    app.world_mut().resource_mut::<crate::input::PlayerInput>().interact = true;
}

/// `player_input_tend_app`: in range, no keyboard. `handle_interact_harvest` is `pub(crate)`.
fn harvest(_door: LaunchDoor) -> App {
    let mut app = App::new();
    app.add_plugins(bevy::MinimalPlugins)
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::ZERO))
        .init_resource::<crate::input::PlayerInput>()
        .init_resource::<crate::first_harvest_epiphany::FirstHarvestEpiphany>()
        .init_resource::<crate::first_session_guidance::FirstSessionGuidance>()
        .init_resource::<crate::thriving_moments::ThrivingMoments>()
        .init_resource::<crate::abundance_journey_echo::AbundanceJourneyEcho>()
        .init_resource::<crate::mercy_harvest_nodes::NearbyMercyNode>()
        .init_resource::<crate::harvest_feel::SoftRbePool>()
        .init_resource::<crate::world_answer::WorldAnswer>()
        .add_message::<bevy::input::gamepad::GamepadRumbleRequest>()
        .add_systems(Update, crate::first_harvest_epiphany::handle_interact_harvest);
    app.world_mut().resource_mut::<Time<bevy::time::Virtual>>().set_max_delta(std::time::Duration::from_secs(2));
    {
        let mut nearby = app.world_mut().resource_mut::<crate::mercy_harvest_nodes::NearbyMercyNode>();
        nearby.in_range = true;
        nearby.nodes_exist = true;
        nearby.name = Some("Sanctuary ember");
    }
    finish(&mut app);
    app
}

/// `DepthsLandingPlugin` — `use_depths_peace_node` is private. Body on the Peace node. The tend writes the hex file.
fn depths(door: LaunchDoor) -> App {
    let mut bind = lived_bind();
    bind.climate = shared::hex_travel::depths_stub_climate();
    bind.standing = shared::hex_travel::depths_stub_standing();
    let mut app = App::new();
    app.add_plugins(bevy::MinimalPlugins)
        .insert_resource(door)
        .insert_resource(crate::hex_travel::HexTravelState { current: shared::hex_travel::PlaceId::Depths })
        .insert_resource(crate::human_presence::SoftPresence {
            position: Vec3::new(0.0, 0.52, 0.0),
            velocity: Vec3::ZERO,
            grounded: true,
            ..Default::default()
        })
        .init_resource::<crate::input::PlayerInput>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .insert_resource(bind)
        .add_plugins(crate::depths_landing::DepthsLandingPlugin);
    finish(&mut app);
    app
}

/// `pipe_app` at `THRESHOLD_SHELF_CENTER`, through the public plugin (`use_threshold_shelf` is private).
fn lip(door: LaunchDoor) -> App {
    let center = shared::threshold_shelf::THRESHOLD_SHELF_CENTER;
    let mut app = App::new();
    app.add_plugins(bevy::MinimalPlugins)
        .insert_resource(door)
        .insert_resource(crate::hex_travel::HexTravelState { current: shared::hex_travel::PlaceId::Heartwood })
        .insert_resource(crate::human_presence::SoftPresence {
            position: Vec3::new(center[0], 0.9, center[2]),
            velocity: Vec3::ZERO,
            grounded: true,
            ..Default::default()
        })
        .init_resource::<crate::input::PlayerInput>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .add_plugins(crate::heartwood_lip::HeartwoodLipPlugin);
    finish(&mut app);
    app.update();
    app
}

/// `tend_app` at the first ward post. `use_heartwood_wards` is `pub(crate)`.
fn wards(door: LaunchDoor) -> App {
    let post = shared::heartwood_wards::WARD_POST_CENTERS[0];
    let mut app = App::new();
    app.add_plugins(bevy::MinimalPlugins)
        .insert_resource(door)
        .insert_resource(crate::hex_travel::HexTravelState { current: shared::hex_travel::PlaceId::Heartwood })
        .insert_resource(crate::human_presence::SoftPresence {
            position: Vec3::new(post[0], post[1], post[2]),
            velocity: Vec3::ZERO,
            grounded: true,
            ..Default::default()
        })
        .init_resource::<crate::input::PlayerInput>()
        .init_resource::<crate::heartwood_wards::WardSession>()
        .init_resource::<crate::abundance_journey_echo::AbundanceJourneyEcho>()
        .add_systems(Update, crate::heartwood_wards::use_heartwood_wards);
    finish(&mut app);
    app
}

/// `hybrid_app`: charter live, one grove event, sash shut.
fn hybrid(door: LaunchDoor) -> App {
    let mut hour = HourSacred::default();
    hour.session.charter_id = Some(String::new());
    hour.session.hex = shared::space_law::HexFlag::Frontier;
    let mut red = crate::species_redemption::RedemptionYard::default();
    red.state.events = 1;
    let mut app = crate::heartwood_plaque::kh_sync::app(shared::local_settings::LocalSettings::peace_defaults());
    app.insert_resource(door)
        .insert_resource(hour)
        .insert_resource(red)
        .insert_resource(crate::coop_voice::VoiceYard::default())
        .insert_resource(crate::ledger_bind::LedgerYard { board: shared::ledger_bind::LedgerBoard::default(), sash_open: false })
        .insert_resource(crate::thriving_moments::ThrivingMoments::default())
        .insert_resource(crate::first_harvest_epiphany::FirstHarvestEpiphany::default())
        .add_plugins(crate::hybrid_matrix::HybridMatrixPlugin);
    finish(&mut app);
    app
}

/// `grove_app`: charter live, crownstone witnessed, grove not yet tended.
fn redemption(door: LaunchDoor) -> App {
    let mut hour = HourSacred::default();
    hour.session.charter_id = Some(String::new());
    hour.session.hex = shared::space_law::HexFlag::Frontier;
    let mut app = crate::heartwood_plaque::kh_sync::app(shared::local_settings::LocalSettings::peace_defaults());
    app.insert_resource(door)
        .insert_resource(hour)
        .init_resource::<crate::crownstone::CrownstoneYard>()
        .insert_resource(crate::coop_voice::VoiceYard::default())
        .insert_resource(crate::ledger_bind::LedgerYard { board: shared::ledger_bind::LedgerBoard::default(), sash_open: false })
        .insert_resource(crate::thriving_moments::ThrivingMoments::default())
        .insert_resource(crate::first_harvest_epiphany::FirstHarvestEpiphany::default())
        .add_plugins(crate::species_redemption::SpeciesRedemptionPlugin);
    app.world_mut().resource_mut::<crate::crownstone::CrownstoneYard>().stone.witnessed = true;
    finish(&mut app);
    app
}

/// `well_pad_use_app(true)`: on the first anchor, harvest already lived. `handle_well` is `pub(crate)`.
fn well(door: LaunchDoor) -> App {
    let (x, y, z) = shared::skirmish_well::WELL_ANCHORS[0];
    let mut app = App::new();
    app.add_plugins(bevy::MinimalPlugins)
        .insert_resource(door)
        .insert_resource(crate::human_presence::SoftPresence { position: Vec3::new(x, y, z), ..Default::default() })
        .insert_resource(crate::skirmish_well::WellYard { first_harvest_lived: true, ..Default::default() })
        .init_resource::<crate::coop_voice::VoiceYard>()
        .insert_resource(crate::ledger_bind::LedgerYard { board: shared::ledger_bind::LedgerBoard::default(), sash_open: false })
        .init_resource::<crate::first_harvest_epiphany::FirstHarvestEpiphany>()
        .init_resource::<crate::thriving_moments::ThrivingMoments>()
        .init_resource::<crate::harvest_feel::SoftRbePool>()
        .init_resource::<crate::input::PlayerInput>()
        .init_resource::<ButtonInput<KeyCode>>()
        .add_message::<bevy::input::gamepad::GamepadRumbleRequest>()
        .add_systems(Update, crate::skirmish_well::handle_well);
    finish(&mut app);
    app
}

fn took_harvest(app: &App) -> bool {
    app.world().resource::<crate::first_harvest_epiphany::FirstHarvestEpiphany>().harvests_this_session >= 1
}

fn tended_harvest(app: &App) -> bool {
    app.world().resource::<crate::first_harvest_epiphany::FirstHarvestEpiphany>().tends_this_session >= 1
}

#[test]
fn k1d_h01_harvest_take() {
    census_ctx("h01_harvest_take", harvest, tap_interact, took_harvest);
}
/// A hold that starts in the yard must drop when the h01 door opens, and stay dropped until a fresh press.
#[test]
fn k1d_h01b_hold_started_in_yard_drops_when_menu_opens() {
    let mut app = harvest(LaunchDoor::InYard);
    {
        let mut input = app.world_mut().resource_mut::<crate::input::PlayerInput>();
        input.interact = false;
        input.interact_held = true;
    }
    // Held frames in the yard, under `TEND_HOLD`, until the hold is up. No menu yet.
    app.update();
    assert!(!took_harvest(&app) && !tended_harvest(&app), "hold.holding");
    arm(&mut app, Ctx::Title);
    app.update();
    assert!(!took_harvest(&app), "hold.holding");
    assert!(!tended_harvest(&app), "tended");
    disarm(&mut app, Ctx::Title);
    {
        let mut input = app.world_mut().resource_mut::<crate::input::PlayerInput>();
        input.interact = false;
        input.interact_held = false;
    }
    app.update();
    assert!(!took_harvest(&app), "hold.holding");
    assert!(!tended_harvest(&app), "tended");
    tap_interact(&mut app);
    app.update();
    assert!(took_harvest(&app), "press");
}
#[test]
fn k1d_h02_harvest_hold_tend() {
    census_ctx("h02_harvest_hold_tend", harvest, hold_harvest, tended_harvest);
}
#[test]
fn k1d_h03_depths_tend() {
    crate::loot_drops::tests::in_user_dir("k1d-h03", |_| census_ctx("h03_depths_tend", depths, tap_interact, |app| app.world().resource::<crate::depths_landing::DepthsPeaceTend>().tends >= 1));
}
#[test]
fn k1d_h04_lip_shelf_tend() {
    census_ctx("h04_lip_shelf_tend", lip, tap_interact, |app| app.world().resource::<crate::heartwood_lip::ThresholdShelfSession>().node.tends >= 1);
}
#[test]
fn k1d_h05_wards_tend() {
    census_ctx("h05_wards_tend", wards, tap_interact, |app| {
        let session = app.world().resource::<crate::heartwood_wards::WardSession>();
        session.dress.tends >= 1 && session.last_line == shared::heartwood_wards::WARDS_NOTICE
    });
}
#[test]
fn k1d_h06_hybrid_attune() {
    census_ctx("h06_hybrid_attune", hybrid, press_use, |app| app.world().resource::<crate::hybrid_matrix::HybridYard>().matrix.attuned);
}
#[test]
fn k1d_h07_redemption_tend() {
    census_ctx("h07_redemption_tend", redemption, press_use, |app| app.world().resource::<crate::species_redemption::RedemptionYard>().state.events >= 1);
}
#[test]
fn k1d_h08_well_act() {
    census_ctx("h08_well_act", well, press_use, |app| app.world().resource::<crate::skirmish_well::WellYard>().well.wins >= 1);
}
#[test]
fn k1d_e04_ledger_l() {
    census_edit("e04_ledger_l", |door| ledger(door, frontier_visitor(), false), |app| press(app, crate::soft_play_bindings::LEDGER), |app| app.world().resource::<crate::ledger_bind::LedgerYard>().sash_open);
}
#[test]
fn k1d_e06_ledger_1() {
    census_edit("e06_ledger_1", |door| ledger(door, frontier_house(true), true), |app| press(app, KeyCode::Digit1), board_taken);
}
#[test]
fn k1d_e07_ledger_3() {
    crate::loot_drops::tests::in_user_dir("k1d-e07", |_| census_edit("e07_ledger_3", |door| ledger(door, frontier_house(true), true), |app| press(app, KeyCode::Digit3), hex_signed));
}
#[test]
fn k1d_e08_war_tab() {
    census_edit("e08_war_tab", war, |app| press(app, crate::soft_play_bindings::CHART), |app| app.world().resource::<crate::war_week::WarYard>().sash_open);
}
#[test]
fn k1d_e11_mercy_t() {
    census_edit("e11_mercy_t", mercy, |app| press(app, crate::soft_play_bindings::MERCY_TRANSPORTERS), |app| !app.world().resource::<crate::mercy_transporters::MercyTransporters>().enabled);
}
#[test]
fn k1d_e13_hour_tab() {
    crate::loot_drops::tests::in_user_dir("k1d-e13", |_| census_edit("e13_hour_tab", hour_tab, |app| press(app, crate::soft_play_bindings::CHART), |app| app.world().resource::<HourSacred>().hex() != shared::space_law::HexFlag::Peace));
}
#[test]
fn k1d_x02_edit_is_armed() {
    let mut app = App::new();
    arm_edit(&mut app);
    assert!(app.world().resource::<crate::hud_edit_mode::HudEditMode>().active);
}

#[test]
fn k1d_r03_readers_resume_when_each_context_closes() {
    for ctx in CTXS {
        let mut app = harvest(LaunchDoor::InYard);
        app.init_resource::<ButtonInput<KeyCode>>();
        arm(&mut app, ctx);
        tap_interact(&mut app);
        app.update();
        assert!(!took_harvest(&app), "{}", ctx.name());
        disarm(&mut app, ctx);
        {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.release(crate::soft_play_bindings::INTERACT);
            keys.clear();
        }
        app.world_mut().resource_mut::<crate::input::PlayerInput>().interact = false;
        tap_interact(&mut app);
        app.update();
        assert!(took_harvest(&app), "resumed {}", ctx.name());
    }
}

#[test]
fn k1d_r04_edit_readers_resume_when_edit_closes() {
    crate::loot_drops::tests::in_user_dir("k1d-r04", |_| {
        let rows: [(&str, fn(LaunchDoor) -> App, fn(&mut App), fn(&App) -> bool); 4] = [
            ("e04_ledger_l", |door| ledger(door, frontier_visitor(), false), |app| press(app, crate::soft_play_bindings::LEDGER), |app| app.world().resource::<crate::ledger_bind::LedgerYard>().sash_open),
            ("e08_war_tab", war, |app| press(app, crate::soft_play_bindings::CHART), |app| app.world().resource::<crate::war_week::WarYard>().sash_open),
            ("e11_mercy_t", mercy, |app| press(app, crate::soft_play_bindings::MERCY_TRANSPORTERS), |app| !app.world().resource::<crate::mercy_transporters::MercyTransporters>().enabled),
            ("e13_hour_tab", hour_tab, |app| press(app, crate::soft_play_bindings::CHART), |app| app.world().resource::<HourSacred>().hex() != shared::space_law::HexFlag::Peace),
        ];
        for (name, make, press_row, fired) in rows {
            let mut app = make(LaunchDoor::InYard);
            arm_edit(&mut app);
            press_row(&mut app);
            app.update();
            assert!(!fired(&app), "{name}");
            disarm_edit(&mut app);
            {
                let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
                keys.release(crate::soft_play_bindings::LEDGER);
                keys.release(crate::soft_play_bindings::CHART);
                keys.release(crate::soft_play_bindings::MERCY_TRANSPORTERS);
                keys.clear();
            }
            press_row(&mut app);
            app.update();
            assert!(fired(&app), "resumed {name}");
        }
    });
}

fn comment_open() -> String {
    format!("{}{}", '/', '*')
}

fn comment_close() -> String {
    format!("{}{}", '*', '/')
}

#[test]
fn k1d_t02_census_code_blanks_comments() {
    let open = comment_open();
    let close = comment_close();
    let ctx_needle = "census_ctx(\"c01_crownstone_e\",";
    let census_needle = "census(\"c01_crownstone_e\",";
    let calls = |src: &str, needle: &str| census_code(src).iter().filter(|line| census_needle_line(line, needle)).count();
    let blocked = format!("{open} census_ctx(\"c01_crownstone_e\", {close}");
    assert_eq!(calls(&blocked, ctx_needle), 0);
    let beside = format!("x {open} a {close} census_ctx(\"c01_crownstone_e\",");
    assert_eq!(calls(&beside, ctx_needle), 1);
    let three = format!("{open}\ncensus_ctx(\"c01_crownstone_e\",\n{close}");
    assert_eq!(calls(&three, ctx_needle), 0);
    assert_eq!(census_code(&three).len(), three.lines().count());
    let slashed = format!("// census(\"c01_crownstone_e\",");
    assert_eq!(calls(&slashed, census_needle), 0);
    let wrapped = format!("|_| census_ctx(\"c01_crownstone_e\",");
    assert_eq!(calls(&wrapped, ctx_needle), 1);
    assert_eq!(census_code(&wrapped).len(), wrapped.lines().count());
}

/// `wood_claim_does_not_credit_practice`: both readers are `pub(crate)`. Active, realm 0, the door.
fn practice(door: LaunchDoor) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<crate::living_practice_loop::LivingPracticeLoop>()
        .init_resource::<crate::thriving_moments::ThrivingMoments>()
        .init_resource::<crate::living_practice_loop::SoftPlayerRealm>()
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(door)
        .add_systems(
            Update,
            (
                crate::living_practice_loop::handle_practice_toggle,
                crate::living_practice_loop::soft_interact_harvest_credit,
            ),
        );
    app.world_mut().resource_mut::<crate::living_practice_loop::SoftPlayerRealm>().current = Some(0);
    app.world_mut().resource_mut::<crate::living_practice_loop::LivingPracticeLoop>().active = true;
    app
}

fn press_shift_p(app: &mut App) {
    press(app, KeyCode::ShiftLeft);
    press(app, KeyCode::KeyP);
}

fn practice_active(app: &App) -> bool {
    app.world().resource::<crate::living_practice_loop::LivingPracticeLoop>().active
}

fn practice_dismissed(app: &App) -> bool {
    app.world().resource::<crate::living_practice_loop::LivingPracticeLoop>().dismissed
}

fn practice_credited(app: &App) -> bool {
    app.world().resource::<crate::living_practice_loop::LivingPracticeLoop>().mercy_harvests_on_surface >= 1
}

#[test]
fn k1e_p01_practice_p_toggle() {
    census_ctx("p01_practice_p_toggle", practice, |app| press(app, KeyCode::KeyP), |app| !practice_active(app));
}
#[test]
fn k1e_p02_practice_shift_p_dismiss() {
    census_ctx("p02_practice_shift_p_dismiss", practice, press_shift_p, practice_dismissed);
}
#[test]
fn k1e_p03_practice_e_credit() {
    census_ctx("p03_practice_e_credit", practice, |app| press(app, crate::soft_play_bindings::INTERACT), practice_credited);
}
#[test]
fn k1e_ep01_practice_p() {
    census_edit("ep01_practice_p", practice, |app| press(app, KeyCode::KeyP), |app| !practice_active(app));
}

#[test]
fn k1e_r05_practice_resumes_when_each_context_closes() {
    for ctx in CTXS {
        let mut app = practice(LaunchDoor::InYard);
        let before = practice_active(&app);
        arm(&mut app, ctx);
        press(&mut app, KeyCode::KeyP);
        app.update();
        assert_eq!(practice_active(&app), before, "{}", ctx.name());
        disarm(&mut app, ctx);
        {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.release(KeyCode::KeyP);
            keys.clear();
        }
        press(&mut app, KeyCode::KeyP);
        app.update();
        assert_ne!(practice_active(&app), before, "resumed {}", ctx.name());
    }
    for ctx in CTXS {
        let mut app = practice(LaunchDoor::InYard);
        arm(&mut app, ctx);
        press(&mut app, crate::soft_play_bindings::INTERACT);
        app.update();
        assert!(!practice_credited(&app), "{}", ctx.name());
        disarm(&mut app, ctx);
        {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.release(crate::soft_play_bindings::INTERACT);
            keys.clear();
        }
        press(&mut app, crate::soft_play_bindings::INTERACT);
        app.update();
        assert!(practice_credited(&app), "resumed {}", ctx.name());
    }
    let mut app = practice(LaunchDoor::InYard);
    let before = practice_active(&app);
    arm_edit(&mut app);
    press(&mut app, KeyCode::KeyP);
    app.update();
    assert_eq!(practice_active(&app), before, "edit");
    disarm_edit(&mut app);
    {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(KeyCode::KeyP);
        keys.clear();
    }
    press(&mut app, KeyCode::KeyP);
    app.update();
    assert_ne!(practice_active(&app), before, "resumed edit");
}

/// `TitleScreenPlugin` inserts the private plate resources. Drop its schedules so this row can order one handler `.before` one reader, with no other Update system between them.
fn mount_plate(app: &mut App, door: LaunchDoor) {
    app.add_plugins(crate::title_screen::TitleScreenPlugin);
    {
        let mut schedules = app.world_mut().remove_resource::<bevy::ecs::schedule::Schedules>().unwrap();
        schedules.remove(bevy::app::Startup);
        schedules.remove(PreUpdate);
        schedules.remove(Update);
        schedules.remove(PostUpdate);
        app.world_mut().insert_resource(schedules);
    }
    app.insert_resource(door);
    app.insert_resource(house_label());
    app.init_resource::<ButtonInput<KeyCode>>();
    app.init_resource::<crate::input::PlayerInput>();
}

/// Pad South the way `p01_crownstone_south` spawns it, plus `PlayerInput` the way `input.rs` maps that press (`interact` and `interact_held`).
fn press_south(app: &mut App) -> Entity {
    let pad = crate::heartwood_plaque::kh_sync::south(app);
    let mut input = app.world_mut().resource_mut::<crate::input::PlayerInput>();
    input.interact = true;
    input.interact_held = true;
    pad
}

fn name_crown(before_reader: bool) -> (bool, LaunchDoor) {
    let mut app = crown(LaunchDoor::NameHouse);
    mount_plate(&mut app, LaunchDoor::NameHouse);
    if before_reader {
        app.add_systems(
            Update,
            (
                crate::title_screen::name_house_buttons.before(crate::crownstone::handle_crownstone),
                crate::crownstone::handle_crownstone,
            ),
        );
    } else {
        app.add_systems(
            Update,
            (
                crate::crownstone::handle_crownstone.before(crate::title_screen::name_house_buttons),
                crate::title_screen::name_house_buttons,
            ),
        );
    }
    press_south(&mut app);
    finish(&mut app);
    app.update();
    let fired = app.world().resource::<crate::crownstone::CrownstoneYard>().stone.witnessed;
    (fired, k1f_door(&app))
}

fn k1f_door(app: &App) -> LaunchDoor {
    *app.world().resource::<LaunchDoor>()
}

#[test]
fn k1f_d01_name_house_south_crownstone() {
    crate::loot_drops::tests::in_user_dir("k1f-d01", |_| {
        let (fired, door) = name_crown(true);
        assert!(!fired && door == LaunchDoor::InYard, "d01 fired={fired} door={door:?}");
    });
}

#[test]
fn k1f_d02_name_house_south_harvest() {
    crate::loot_drops::tests::in_user_dir("k1f-d02", |_| {
        let mut app = harvest(LaunchDoor::NameHouse);
        mount_plate(&mut app, LaunchDoor::NameHouse);
        app.add_systems(
            Update,
            (
                crate::title_screen::name_house_buttons.before(crate::first_harvest_epiphany::handle_interact_harvest),
                crate::first_harvest_epiphany::handle_interact_harvest,
            ),
        );
        press_south(&mut app);
        finish(&mut app);
        app.update();
        let fired = took_harvest(&app);
        let door = k1f_door(&app);
        assert!(!fired && door == LaunchDoor::InYard, "d02 fired={fired} door={door:?}");
    });
}

#[test]
fn k1f_d03_house_dress_south_crownstone() {
    crate::loot_drops::tests::in_user_dir("k1f-d03", |_| {
        let mut app = crown(LaunchDoor::HouseDress);
        mount_plate(&mut app, LaunchDoor::HouseDress);
        app.add_systems(
            Update,
            (
                crate::title_screen::house_dress_buttons.before(crate::crownstone::handle_crownstone),
                crate::crownstone::handle_crownstone,
            ),
        );
        press_south(&mut app);
        finish(&mut app);
        app.update();
        let fired = app.world().resource::<crate::crownstone::CrownstoneYard>().stone.witnessed;
        let door = k1f_door(&app);
        assert!(!fired && door == LaunchDoor::InYard, "d03 fired={fired} door={door:?}");
    });
}

#[test]
fn k1f_d04_name_house_esc_pause() {
    crate::loot_drops::tests::in_user_dir("k1f-d04", |_| {
        let mut app = keys(LaunchDoor::NameHouse);
        mount_plate(&mut app, LaunchDoor::NameHouse);
        app.add_systems(
            Update,
            (
                crate::title_screen::name_house_buttons.before(crate::title_screen::esc_yard_pause),
                crate::title_screen::esc_yard_pause,
            ),
        );
        press(&mut app, KeyCode::Escape);
        finish(&mut app);
        app.update();
        let open = app.world().resource::<crate::title_screen::HouseLabel>().settings_open;
        let door = k1f_door(&app);
        assert!(!open && door == LaunchDoor::InYard, "d04 open={open} door={door:?}");
    });
}

#[test]
fn k1f_d05_house_dress_esc_pause() {
    crate::loot_drops::tests::in_user_dir("k1f-d05", |_| {
        let mut app = keys(LaunchDoor::HouseDress);
        mount_plate(&mut app, LaunchDoor::HouseDress);
        app.add_systems(
            Update,
            (
                crate::title_screen::house_dress_buttons.before(crate::title_screen::esc_yard_pause),
                crate::title_screen::esc_yard_pause,
            ),
        );
        press(&mut app, KeyCode::Escape);
        finish(&mut app);
        app.update();
        let open = app.world().resource::<crate::title_screen::HouseLabel>().settings_open;
        let door = k1f_door(&app);
        assert!(!open && door == LaunchDoor::InYard, "d05 open={open} door={door:?}");
    });
}

#[test]
fn k1f_d06_fresh_press_after_close_acts() {
    crate::loot_drops::tests::in_user_dir("k1f-d06", |_| {
        let mut app = crown(LaunchDoor::NameHouse);
        mount_plate(&mut app, LaunchDoor::NameHouse);
        app.add_systems(
            Update,
            (
                crate::title_screen::name_house_buttons.before(crate::crownstone::handle_crownstone),
                crate::crownstone::handle_crownstone,
            ),
        );
        let pad = press_south(&mut app);
        finish(&mut app);
        app.update();
        assert!(!app.world().resource::<crate::crownstone::CrownstoneYard>().stone.witnessed, "close");
        assert_eq!(k1f_door(&app), LaunchDoor::InYard, "close");
        {
            let mut gamepad = app.world_mut().get_mut::<Gamepad>(pad).unwrap();
            gamepad.digital_mut().release(GamepadButton::South);
            gamepad.digital_mut().clear();
        }
        {
            let mut input = app.world_mut().resource_mut::<crate::input::PlayerInput>();
            input.interact = false;
            input.interact_held = false;
        }
        {
            let mut gamepad = app.world_mut().get_mut::<Gamepad>(pad).unwrap();
            gamepad.digital_mut().press(GamepadButton::South);
        }
        {
            let mut input = app.world_mut().resource_mut::<crate::input::PlayerInput>();
            input.interact = true;
            input.interact_held = true;
        }
        app.update();
        assert!(app.world().resource::<crate::crownstone::CrownstoneYard>().stone.witnessed, "fresh");
    });
}

#[test]
fn k1f_d07_order_independent() {
    crate::loot_drops::tests::in_user_dir("k1f-d07", |_| {
        for before_reader in [true, false] {
            let (fired, door) = name_crown(before_reader);
            assert!(!fired && door == LaunchDoor::InYard, "before_reader={before_reader} fired={fired} door={door:?}");
        }
    });
}

/// Live order: the door handler, then `handle_player_input`, then crownstone. The pad is the only South source, so `interact` comes from `pad_use_just_pressed`.
fn through_input(dress: bool) -> (bool, LaunchDoor) {
    let door = if dress { LaunchDoor::HouseDress } else { LaunchDoor::NameHouse };
    let mut app = crown(door);
    mount_plate(&mut app, door);
    if dress {
        app.add_systems(
            Update,
            (
                crate::title_screen::house_dress_buttons.before(crate::input::handle_player_input),
                crate::input::handle_player_input.before(crate::crownstone::handle_crownstone),
                crate::crownstone::handle_crownstone,
            ),
        );
    } else {
        app.add_systems(
            Update,
            (
                crate::title_screen::name_house_buttons.before(crate::input::handle_player_input),
                crate::input::handle_player_input.before(crate::crownstone::handle_crownstone),
                crate::crownstone::handle_crownstone,
            ),
        );
    }
    crate::heartwood_plaque::kh_sync::south(&mut app);
    finish(&mut app);
    app.update();
    let fired = app.world().resource::<crate::crownstone::CrownstoneYard>().stone.witnessed;
    (fired, k1f_door(&app))
}

#[test]
fn k1f_d08_name_house_south_through_input() {
    crate::loot_drops::tests::in_user_dir("k1f-d08", |_| {
        let (fired, door) = through_input(false);
        assert!(!fired && door == LaunchDoor::InYard, "d08 fired={fired} door={door:?}");
    });
}

#[test]
fn k1f_d09_house_dress_south_through_input() {
    crate::loot_drops::tests::in_user_dir("k1f-d09", |_| {
        let (fired, door) = through_input(true);
        assert!(!fired && door == LaunchDoor::InYard, "d09 fired={fired} door={door:?}");
    });
}

#[test]
fn k1f_t01_helper_is_the_only_consumer() {
    let src = include_str!("title_screen.rs").replace("\r\n", "\n").replace('\r', "");
    let code = census_code(&src);
    let needle = "consume_closing_press(";
    let hits: Vec<usize> = code.iter().enumerate().filter(|(_, line)| line.contains(needle)).map(|(i, _)| i).collect();
    let span = |name: &str| -> (usize, usize) {
        let start = code.iter().position(|line| {
            let trimmed = line.trim_start();
            trimmed.starts_with(&format!("fn {name}(")) || trimmed.starts_with(&format!("pub(crate) fn {name}("))
        }).unwrap_or_else(|| panic!("missing {name}"));
        let mut depth = 0i32;
        let mut seen = false;
        for (i, line) in code.iter().enumerate().skip(start) {
            for ch in line.chars() {
                if ch == '{' {
                    depth += 1;
                    seen = true;
                } else if ch == '}' {
                    depth -= 1;
                }
            }
            if seen && depth == 0 {
                return (start, i);
            }
        }
        panic!("unclosed {name}");
    };
    let (name_lo, name_hi) = span("name_house_buttons");
    let (dress_lo, dress_hi) = span("house_dress_buttons");
    let inside = |at: usize, lo: usize, hi: usize| (lo..=hi).contains(&at);
    let name_hits = hits.iter().filter(|at| inside(**at, name_lo, name_hi)).count();
    let dress_hits = hits.iter().filter(|at| inside(**at, dress_lo, dress_hi)).count();
    assert_eq!(name_hits, 2, "name body");
    assert_eq!(dress_hits, 2, "dress body");
    assert_eq!(hits.len() - name_hits - dress_hits, 1, "definition");
    assert!(code[name_lo].contains("pub(crate) fn name_house_buttons"));
    assert!(code[dress_lo].contains("pub(crate) fn house_dress_buttons"));
}

enum HoldReader {
    Harvest,
    Climate,
}

fn clear_south(app: &mut App, pad: Entity) {
    app.world_mut().get_mut::<Gamepad>(pad).unwrap().digital_mut().clear();
}

fn release_south(app: &mut App, pad: Entity) {
    let mut gamepad = app.world_mut().get_mut::<Gamepad>(pad).unwrap();
    gamepad.digital_mut().clear();
    gamepad.digital_mut().release(GamepadButton::South);
}

fn press_south_again(app: &mut App, pad: Entity) {
    let mut gamepad = app.world_mut().get_mut::<Gamepad>(pad).unwrap();
    gamepad.digital_mut().clear();
    gamepad.digital_mut().press(GamepadButton::South);
}

fn widen_and_step(app: &mut App, step_secs: f64) {
    app.world_mut().resource_mut::<Time<bevy::time::Virtual>>().set_max_delta(std::time::Duration::from_secs(2));
    *app.world_mut().resource_mut::<bevy::time::TimeUpdateStrategy>() =
        bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f64(step_secs));
}

/// Hold South for `frames` updates, then one release frame. Frame 1 is `press(South)` (`kh_sync::south`). Later frames `clear` first, which drops just-pressed and leaves `pressed`. The release frame `clear`s, then `release(South)`.
/// Harvest re-adds the reader after `mount_plate` wipes Update. Climate keeps the plugin's private `hold_e_care_tend` (already `.after(InputMapSet)`), so the handler is `.before(InputMapSet)`.
fn held_through(dress: bool, frames: usize, step_secs: f64, reader: HoldReader) -> (App, Entity) {
    let door = if dress { LaunchDoor::HouseDress } else { LaunchDoor::NameHouse };
    let mut app = match reader {
        HoldReader::Harvest => {
            let mut app = harvest(door);
            mount_plate(&mut app, door);
            app.insert_resource(crate::local_settings::LocalSettingsState {
                inner: shared::local_settings::LocalSettings::peace_defaults(),
                dirty: false,
            });
            if dress {
                app.add_systems(
                    Update,
                    (
                        crate::title_screen::house_dress_buttons.before(crate::input::handle_player_input),
                        crate::input::handle_player_input.before(crate::first_harvest_epiphany::handle_interact_harvest),
                        crate::first_harvest_epiphany::handle_interact_harvest,
                    ),
                );
            } else {
                app.add_systems(
                    Update,
                    (
                        crate::title_screen::name_house_buttons.before(crate::input::handle_player_input),
                        crate::input::handle_player_input.before(crate::first_harvest_epiphany::handle_interact_harvest),
                        crate::first_harvest_epiphany::handle_interact_harvest,
                    ),
                );
            }
            app
        }
        HoldReader::Climate => {
            let mut app = climate(door);
            app.insert_resource(house_label());
            app.init_resource::<crate::title_screen::NameRiteLine>();
            if dress {
                app.add_systems(Update, crate::title_screen::house_dress_buttons.before(crate::input::InputMapSet));
            } else {
                app.add_systems(Update, crate::title_screen::name_house_buttons.before(crate::input::InputMapSet));
            }
            app
        }
    };
    widen_and_step(&mut app, step_secs);
    let pad = crate::heartwood_plaque::kh_sync::south(&mut app);
    finish(&mut app);
    app.update();
    for _ in 1..frames {
        clear_south(&mut app, pad);
        app.update();
    }
    release_south(&mut app, pad);
    app.update();
    (app, pad)
}

fn harmony_of(app: &App) -> f32 {
    app.world().resource::<crate::lived_hour_bind::LivedHourBind>().climate.harmony
}

fn tends_of(app: &App) -> u32 {
    app.world().resource::<crate::first_harvest_epiphany::FirstHarvestEpiphany>().tends_this_session
}

fn harvests_of(app: &App) -> u32 {
    app.world().resource::<crate::first_harvest_epiphany::FirstHarvestEpiphany>().harvests_this_session
}

#[test]
fn k1g_g01_name_house_held_release_does_not_take() {
    crate::loot_drops::tests::in_user_dir("k1g-g01", |_| {
        let (app, _) = held_through(false, 3, 0.0, HoldReader::Harvest);
        let took = took_harvest(&app);
        let door = k1f_door(&app);
        assert!(!took && door == LaunchDoor::InYard, "g01 took={took} door={door:?}");
    });
}

#[test]
fn k1g_g02_name_house_held_does_not_tend() {
    crate::loot_drops::tests::in_user_dir("k1g-g02", |_| {
        let (app, _) = held_through(false, 4, 0.15, HoldReader::Harvest);
        let tends = tends_of(&app);
        let took = took_harvest(&app);
        let door = k1f_door(&app);
        assert!(tends == 0 && door == LaunchDoor::InYard, "g02 tends={tends} took={took} door={door:?}");
    });
}

#[test]
fn k1g_g03_house_dress_held_release_does_not_take() {
    crate::loot_drops::tests::in_user_dir("k1g-g03", |_| {
        let (app, _) = held_through(true, 3, 0.0, HoldReader::Harvest);
        let took = took_harvest(&app);
        let door = k1f_door(&app);
        assert!(!took && door == LaunchDoor::InYard, "g03 took={took} door={door:?}");
    });
}

#[test]
fn k1g_g04_name_house_held_does_not_care_tend() {
    crate::loot_drops::tests::in_user_dir("k1g-g04", |_| {
        let (app, _) = held_through(false, 4, 0.15, HoldReader::Climate);
        let harmony = harmony_of(&app);
        let door = k1f_door(&app);
        assert!(harmony < 0.60 && door == LaunchDoor::InYard, "g04 harmony={harmony} door={door:?}");
    });
}

#[test]
fn k1g_g05_fresh_press_takes_once() {
    crate::loot_drops::tests::in_user_dir("k1g-g05", |_| {
        let (mut app, pad) = held_through(false, 3, 0.0, HoldReader::Harvest);
        let after_close = harvests_of(&app);
        press_south_again(&mut app, pad);
        app.update();
        release_south(&mut app, pad);
        app.update();
        let after_fresh = harvests_of(&app);
        let door = k1f_door(&app);
        assert!(
            after_close == 0 && after_fresh == 1 && door == LaunchDoor::InYard,
            "g05 close={after_close} fresh={after_fresh} door={door:?}"
        );
    });
}

#[test]
fn k1g_g06_held_south_reads_up_from_frame_two() {
    crate::loot_drops::tests::in_user_dir("k1g-g06", |_| {
        let door = LaunchDoor::NameHouse;
        let mut app = harvest(door);
        mount_plate(&mut app, door);
        app.insert_resource(crate::local_settings::LocalSettingsState {
            inner: shared::local_settings::LocalSettings::peace_defaults(),
            dirty: false,
        });
        app.add_systems(
            Update,
            (
                crate::title_screen::name_house_buttons.before(crate::input::handle_player_input),
                crate::input::handle_player_input,
            ),
        );
        let pad = crate::heartwood_plaque::kh_sync::south(&mut app);
        finish(&mut app);
        let mut trace = Vec::new();
        let mut leaked = Vec::new();
        let sample = |app: &App, tag: &str, trace: &mut Vec<String>, leaked: &mut Vec<String>, check: bool| {
            let input = app.world().resource::<crate::input::PlayerInput>();
            trace.push(format!("{tag} interact={} held={}", input.interact, input.interact_held));
            if check && (input.interact || input.interact_held) {
                leaked.push(format!("{tag} interact={} held={}", input.interact, input.interact_held));
            }
        };
        app.update();
        sample(&app, "f1", &mut trace, &mut leaked, false);
        for frame in 2..=5 {
            clear_south(&mut app, pad);
            app.update();
            sample(&app, &format!("f{frame}"), &mut trace, &mut leaked, true);
        }
        release_south(&mut app, pad);
        app.update();
        sample(&app, "release", &mut trace, &mut leaked, true);
        let door_now = k1f_door(&app);
        assert!(leaked.is_empty() && door_now == LaunchDoor::InYard, "g06 leaked={leaked:?} trace={trace:?} door={door_now:?}");
    });
}

/// Title + Launch + the reader plugins from the K1h order scratch. Startup has already run.
fn k1h_base() -> App {
    let mut app = App::new();
    app.set_error_handler(bevy::ecs::error::ignore);
    app.insert_resource(crate::lived_hour_bind::LivedHourBind::default())
        .insert_resource(crate::hud_presets::ActiveHudPreset::default())
        .insert_resource(crate::net_mode::SessionNetMode::from_powrush_net(shared::hex_listen::PowrushNet::Off))
        .add_message::<bevy::input::gamepad::GamepadRumbleRequest>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .add_plugins((
            MinimalPlugins,
            crate::input::InputPlugin,
            crate::title_screen::TitleScreenPlugin,
            crate::launch_menu::LaunchMenuPlugin,
            crate::first_harvest_epiphany::FirstHarvestEpiphanyPlugin,
            crate::shard_climate::ShardClimatePlugin,
            crate::ledger_bind::LedgerBindPlugin,
            crate::heartwood_lip::HeartwoodLipPlugin,
            crate::heartwood_wards::HeartwoodWardsPlugin,
            crate::depths_landing::DepthsLandingPlugin,
            crate::crownstone::CrownstonePlugin,
            crate::embassy::EmbassyPlugin,
            crate::combat_core::CombatCorePlugin,
            crate::feel_move::FeelMovePlugin,
        ))
        .init_resource::<crate::first_session_guidance::FirstSessionGuidance>()
        .init_resource::<crate::thriving_moments::ThrivingMoments>()
        .init_resource::<crate::abundance_journey_echo::AbundanceJourneyEcho>()
        .init_resource::<crate::mercy_harvest_nodes::NearbyMercyNode>()
        .init_resource::<crate::harvest_feel::SoftRbePool>()
        .init_resource::<crate::world_answer::WorldAnswer>();
    finish(&mut app);
    app.world_mut().resource_mut::<Time<bevy::time::Virtual>>().set_max_delta(std::time::Duration::from_secs(2));
    app.update();
    {
        let mut persona = app.world_mut().resource_mut::<crate::title_screen::PersonaCreatorState>();
        persona.open = false;
        persona.kept_local = true;
        persona.draft.presentation.class = shared::persona::ClassChoice::Legionnaire;
    }
    {
        let mut nearby = app.world_mut().resource_mut::<crate::mercy_harvest_nodes::NearbyMercyNode>();
        nearby.in_range = true;
        nearby.nodes_exist = true;
        nearby.name = Some("Sanctuary ember");
    }
    app.world_mut().resource_mut::<crate::local_settings::LocalSettingsState>().inner.gamepad_south_use = true;
    app
}

fn k1h_step(app: &mut App, step_secs: f64) {
    widen_and_step(app, step_secs);
}

fn k1h_continue(app: &mut App) {
    app.world_mut().resource_mut::<crate::title_screen::HouseLabel>().persist_present = true;
    app.world_mut().resource_mut::<crate::launch_menu::LaunchFocus>().0 = crate::launch_menu::LaunchRow::Continue;
}

fn k1h_press_play(app: &mut App) -> Entity {
    crate::heartwood_plaque::kh_sync::south(app)
}

/// `frames` held updates, then the release update. Same pad steps as `held_through`.
fn k1h_hold(app: &mut App, pad: Entity, frames: usize) {
    app.update();
    for _ in 1..frames {
        clear_south(app, pad);
        app.update();
    }
    release_south(app, pad);
    app.update();
}

fn k1h_digit1(app: &mut App) {
    press(app, KeyCode::Digit1);
}

fn k1h_slot(app: &App) -> Option<u32> {
    app.world().resource::<crate::input::PlayerInput>().ability_slot
}

fn k1h_ward_tends(app: &App) -> u32 {
    app.world().resource::<crate::heartwood_wards::WardSession>().dress.tends
}

/// Play, South. Harvest sits before `title_button_clicks` in the measured schedule, so the press frame is not the leak.
#[test]
fn k1h_t01_play_south_does_not_act() {
    crate::loot_drops::tests::in_user_dir("k1h-t01", |_| {
        let mut app = k1h_base();
        k1h_step(&mut app, 0.0);
        let _pad = k1h_press_play(&mut app);
        app.update();
        let (harvests, door) = (harvests_of(&app), k1f_door(&app));
        let (interact, held) = {
            let input = app.world().resource::<crate::input::PlayerInput>();
            (input.interact, input.interact_held)
        };
        let rows = {
            let mut q = app.world_mut().query::<(&crate::launch_menu::LaunchRow, &Interaction)>();
            let world = app.world();
            q.iter(world).map(|(r, i)| format!("{r:?}:{i:?}")).collect::<Vec<_>>().join(",")
        };
        eprintln!("t01 harvests={harvests} door={door:?} interact={interact} held={held} rows={rows}");
        assert!(harvests == 0 && door == LaunchDoor::InYard, "t01 harvests={harvests} door={door:?} interact={interact} held={held} rows={rows}");
    });
}

/// Continue, South. Same reader/writer order as t01.
#[test]
fn k1h_t02_continue_south_does_not_act() {
    crate::loot_drops::tests::in_user_dir("k1h-t02", |_| {
        let mut app = k1h_base();
        k1h_continue(&mut app);
        k1h_step(&mut app, 0.0);
        let _pad = k1h_press_play(&mut app);
        app.update();
        let (harvests, door) = (harvests_of(&app), k1f_door(&app));
        eprintln!("t02 harvests={harvests} door={door:?}");
        assert!(harvests == 0 && door == LaunchDoor::InYard, "t02 harvests={harvests} door={door:?}");
    });
}

/// South held 3 frames, then released. The release take is the leak when the press frame is not.
#[test]
fn k1h_t03_play_south_held_release_does_not_take() {
    crate::loot_drops::tests::in_user_dir("k1h-t03", |_| {
        let mut app = k1h_base();
        k1h_step(&mut app, 0.0);
        let pad = k1h_press_play(&mut app);
        k1h_hold(&mut app, pad, 3);
        let (harvests, door) = (harvests_of(&app), k1f_door(&app));
        eprintln!("t03 harvests={harvests} door={door:?}");
        assert!(harvests == 0 && door == LaunchDoor::InYard, "t03 harvests={harvests} door={door:?}");
    });
}

/// South held 4 frames of 0.15 s. Tend is the leak when the hold clock passes `TEND_HOLD`.
#[test]
fn k1h_t04_play_south_held_does_not_tend() {
    crate::loot_drops::tests::in_user_dir("k1h-t04", |_| {
        let mut app = k1h_base();
        k1h_step(&mut app, 0.15);
        let pad = k1h_press_play(&mut app);
        k1h_hold(&mut app, pad, 4);
        let (tends, harvests, door) = (tends_of(&app), harvests_of(&app), k1f_door(&app));
        eprintln!("t04 tends={tends} harvests={harvests} door={door:?}");
        assert!(tends == 0 && door == LaunchDoor::InYard, "t04 tends={tends} harvests={harvests} door={door:?}");
    });
}

/// `wards` builder shape: body on the post, `use_heartwood_wards` added with no edge, no lip teleport.
fn k1h_wards() -> App {
    let post = shared::heartwood_wards::WARD_POST_CENTERS[0];
    let mut app = App::new();
    app.set_error_handler(bevy::ecs::error::ignore);
    app.insert_resource(crate::lived_hour_bind::LivedHourBind::default())
        .insert_resource(crate::hud_presets::ActiveHudPreset::default())
        .insert_resource(crate::net_mode::SessionNetMode::from_powrush_net(shared::hex_listen::PowrushNet::Off))
        .add_message::<bevy::input::gamepad::GamepadRumbleRequest>()
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(crate::hex_travel::HexTravelState { current: shared::hex_travel::PlaceId::Heartwood })
        .insert_resource(crate::human_presence::SoftPresence {
            position: Vec3::new(post[0], post[1], post[2]),
            velocity: Vec3::ZERO,
            grounded: true,
            ..Default::default()
        })
        .init_resource::<crate::heartwood_wards::WardSession>()
        .init_resource::<crate::abundance_journey_echo::AbundanceJourneyEcho>()
        .add_systems(Update, crate::heartwood_wards::use_heartwood_wards)
        .add_plugins((
            MinimalPlugins,
            crate::input::InputPlugin,
            crate::title_screen::TitleScreenPlugin,
            crate::launch_menu::LaunchMenuPlugin,
        ));
    finish(&mut app);
    app.update();
    {
        let mut persona = app.world_mut().resource_mut::<crate::title_screen::PersonaCreatorState>();
        persona.open = false;
        persona.kept_local = true;
        persona.draft.presentation.class = shared::persona::ClassChoice::Legionnaire;
    }
    app.world_mut().resource_mut::<crate::local_settings::LocalSettingsState>().inner.gamepad_south_use = true;
    app
}

/// Next frame must not tend from the Play press. The builder adds the reader with no schedule edge.
#[test]
fn k1h_t05_play_south_next_frame_stale_does_not_act() {
    crate::loot_drops::tests::in_user_dir("k1h-t05", |_| {
        let mut app = k1h_wards();
        k1h_step(&mut app, 0.0);
        let _pad = k1h_press_play(&mut app);
        app.update();
        let press_tends = k1h_ward_tends(&app);
        let press_interact = app.world().resource::<crate::input::PlayerInput>().interact;
        app.update();
        let (tends, interact, door) = (k1h_ward_tends(&app), app.world().resource::<crate::input::PlayerInput>().interact, k1f_door(&app));
        eprintln!("t05 press_tends={press_tends} press_interact={press_interact} next_tends={tends} next_interact={interact} door={door:?}");
        assert!(tends == 0 && door == LaunchDoor::InYard, "t05 press_tends={press_tends} next_tends={tends} door={door:?}");
    });
}

/// After the closing hold is released, one fresh press and release takes once.
#[test]
fn k1h_t06_fresh_press_after_play_takes_once() {
    crate::loot_drops::tests::in_user_dir("k1h-t06", |_| {
        let mut app = k1h_base();
        k1h_step(&mut app, 0.0);
        let pad = k1h_press_play(&mut app);
        k1h_hold(&mut app, pad, 3);
        let after_close = harvests_of(&app);
        press_south_again(&mut app, pad);
        app.update();
        release_south(&mut app, pad);
        app.update();
        let (after_fresh, door) = (harvests_of(&app), k1f_door(&app));
        eprintln!("t06 close={after_close} fresh={after_fresh} door={door:?}");
        assert!(
            after_close == 0 && after_fresh == 1 && door == LaunchDoor::InYard,
            "t06 close={after_close} fresh={after_fresh} door={door:?}"
        );
    });
}

/// Digit1 on Title. `handle_ledger` sits after `title_keyboard_shortcuts`, so `go` can fire once the door is `InYard`.
#[test]
fn k1h_k01_digit1_play_does_not_open_ledger() {
    crate::loot_drops::tests::in_user_dir("k1h-k01", |_| {
        let mut app = k1h_base();
        app.insert_resource(frontier_house(true))
            .insert_resource(crate::infra_spill::EvidenceYard { witness: shared::infra_spill::InfraWitness::default() });
        app.world_mut().resource_mut::<crate::ledger_bind::LedgerYard>().sash_open = true;
        k1h_digit1(&mut app);
        app.update();
        let (taken, door) = (board_taken(&app), k1f_door(&app));
        eprintln!("k01 taken={taken} door={door:?}");
        assert!(!taken && door == LaunchDoor::InYard, "k01 taken={taken} door={door:?}");
    });
}

/// Digit1. `title_keyboard_shortcuts` is before `handle_player_input` in the measured schedule; the slot after that frame is still the contract.
#[test]
fn k1h_k02_digit1_play_clears_ability_slot() {
    crate::loot_drops::tests::in_user_dir("k1h-k02", |_| {
        let mut app = k1h_base();
        k1h_digit1(&mut app);
        app.update();
        let (slot, door) = (k1h_slot(&app), k1f_door(&app));
        eprintln!("k02 slot={slot:?} door={door:?}");
        assert!(slot.is_none() && door == LaunchDoor::InYard, "k02 slot={slot:?} door={door:?}");
    });
}

/// The two helpers are called only from the two Title writers, twice each, and not from the shared boot fns.
#[test]
fn k1h_s01_helpers_only_at_title_writers() {
    let src = include_str!("title_screen.rs").replace("\r\n", "\n").replace('\r', "");
    let code = census_code(&src);
    let span = |name: &str| -> (usize, usize) {
        let start = code.iter().position(|line| {
            let trimmed = line.trim_start();
            trimmed.starts_with(&format!("fn {name}(")) || trimmed.starts_with(&format!("pub(crate) fn {name}("))
        }).unwrap_or_else(|| panic!("missing {name}"));
        let mut depth = 0i32;
        let mut seen = false;
        for (i, line) in code.iter().enumerate().skip(start) {
            for ch in line.chars() {
                if ch == '{' { depth += 1; seen = true; } else if ch == '}' { depth -= 1; }
            }
            if seen && depth == 0 { return (start, i); }
        }
        panic!("unclosed {name}");
    };
    let hits = |needle: &str| -> Vec<usize> {
        code.iter().enumerate().filter(|(_, line)| line.contains(needle)).map(|(i, _)| i).collect()
    };
    let inside = |at: usize, lo: usize, hi: usize| (lo..=hi).contains(&at);
    let (play_lo, play_hi) = span("title_button_clicks");
    let (key_lo, key_hi) = span("title_keyboard_shortcuts");
    let (boot_lo, boot_hi) = span("play_and_enter_yard");
    let (enter_lo, enter_hi) = span("enter_yard");
    let (script_lo, script_hi) = span("scripted_title_play");
    let pad_hits = hits("consume_title_pad_press(");
    let key_hits = hits("consume_title_key_press(");
    let pad_body = pad_hits.iter().filter(|at| inside(**at, play_lo, play_hi)).count();
    let key_body = key_hits.iter().filter(|at| inside(**at, key_lo, key_hi)).count();
    assert_eq!(pad_body, 2, "pad body");
    assert_eq!(pad_hits.len() - pad_body, 1, "pad definition");
    assert_eq!(key_body, 2, "key body");
    assert_eq!(key_hits.len() - key_body, 1, "key definition");
    for (name, lo, hi) in [("play_and_enter_yard", boot_lo, boot_hi), ("enter_yard", enter_lo, enter_hi), ("scripted_title_play", script_lo, script_hi)] {
        let pad = pad_hits.iter().filter(|at| inside(**at, lo, hi)).count();
        let key = key_hits.iter().filter(|at| inside(**at, lo, hi)).count();
        assert!(pad == 0 && key == 0, "{name} pad={pad} key={key}");
    }
}
