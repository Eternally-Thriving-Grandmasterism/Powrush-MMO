//! SALVAGE-COMPACT-1: the Rustgate outpost of The Salvage Compact and its Salvage Broker, on the
//! outer fringe of the Threshold shelf on PlaceId::Heartwood.
//!
//! Canon: docs/design/UNPLAYABLE_FACTIONS.md section 3 (neutral barter and salvage outpost; outer
//! fringe of the Threshold shelf, which rides the Heartwood hex; offline-honest,
//! material-for-material barter and bench services; no auction house, listing board, Market,
//! mall, RMT or second currency) and section 7 (Sherif locked The Salvage Compact and Rustgate
//! on 2026-12-28, t3711u, 1a). docs/design/STARTING_AREAS_GDD.md:168-169: the Threshold shelf
//! rides the Heartwood hex; PlaceId has no separate Threshold variant. No new PlaceId.
//!
//! Look: a salvage-yard outpost, distinct from the Unbound camp. A long rectangular steel yard
//! deck, offset stacks of salvaged plates, a gantry crane with a hanging hook and crate, a
//! weighed barter bench with a balance scale, and two oxide-teal banners with orange-red bands.
//! "Rust" reads through steel, oxide teal and orange-red, never rust-brown.
//!
//! The Salvage Broker (a role title, listed for Sherif's veto) follows the unbound_camp.rs
//! office pattern: walking within talk reach shows "E talk to Salvage Broker"; E opens the
//! barter card; the card offers two barter deals that use the buttons, or keys 1 and 2. E, Esc,
//! Close, leaving talk reach, opening the World Map, or leaving Heartwood closes it.
//!
//! Barter (real Inventory stores only):
//! - Deal 1: 3 Scrap for 1 Ore (Materials).
//! - Deal 2: a Temper bench service. 4 Scrap tempers the equipped gear by +1 on the existing
//!   Temper +N track (LootPlusState::gear_temper, capped at +9).
//!   When the received material is at its Inventory cap, the deal shows "Inventory full" and
//!   nothing is taken. Copy is ASCII and single-line.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::ui::{Pressed, UiTargetCamera};
use bevy::ui_widgets::Button;
use shared::economy_intent::{
    apply_intent, DealId, EconomyIntent, EconomyState, GearEntry, IntentEffect, IntentReject,
    ItemId, MaterialBag,
};
use shared::hex_travel::PlaceId;

use crate::forge::CraftedGear;
use crate::hex_travel::HexTravelState;
use crate::human_presence::SoftPresence;
use crate::hunt_skin::{Materials, INVENTORY_FULL};
#[cfg(test)]
use crate::hunt_skin::MATERIAL_CAP;
use crate::input::PlayerInput;
use crate::loot_drops::FoundFinds;
use crate::loot_plus::{equipped_gear_name, gear_display_name, LootPlusState, TEMPER_MAX};
use crate::map_minimap::MapState;
use crate::ui_above_world::LivedUiCamera;

/// Yard deck centre (x, z) on the east outer fringe of the Threshold shelf (shelf at [0, 6]).
pub const RUSTGATE_CENTER: [f32; 2] = [17.0, 12.5];
/// Half extents (x, z) of the rectangular yard deck: the outpost footprint.
pub const YARD_HALF: [f32; 2] = [4.6, 3.2];
/// Yard deck thickness; the deck runs from y = 0 to DECK_TOP_Y.
pub const DECK_TOP_Y: f32 = 0.12;
/// Where the Salvage Broker stands, in front of the barter bench.
pub const BROKER_SPOT: [f32; 2] = [15.6, 11.2];
/// Ground distance (m) at which the Salvage Broker offers "E talk".
pub const TALK_REACH: f32 = 4.2;
/// Ground distance (m) past which an open barter card closes on its own.
pub const TALK_LEAVE: f32 = 6.0;

/// Salvaged plate leaning on a stack: full size (x, y, z), local centre and z rotation.
pub const LEAN_PLATE_SIZE: [f32; 3] = [1.5, 0.10, 1.1];
pub const LEAN_PLATE_POS: [f32; 3] = [-3.05, 0.816_859, -1.55];
pub const LEAN_PLATE_TILT: f32 = 1.12;

pub const FACTION: &str = "The Salvage Compact";
pub const OUTPOST: &str = "Rustgate";
/// Role title for the Rustgate NPC. Not a personal name. Listed for Sherif's veto.
pub const OFFICE: &str = "Salvage Broker";
pub const BANNER: &str = "The Salvage Compact - Rustgate, barter and salvage outpost";
pub const LINES: [&str; 2] = [
    "Salvage Broker: Rustgate trades material for material. No coin changes hands.",
    "Bring Scrap and I will weigh it at the barter bench.",
];
pub const DEAL_ORE_LABEL: &str = "[1] Trade 3 Scrap for 1 Ore";
pub const DEAL_TEMPER_LABEL: &str = "[2] Temper equipped gear +1 for 4 Scrap";
pub const DEAL_POWER_CELL_LABEL: &str = "[3] Barter 6 Scrap for 1 Power Cell";
pub const SCRAP_PER_ORE: u32 = 3;
pub const SCRAP_PER_TEMPER: u32 = 4;
pub const SCRAP_PER_POWER_CELL: u32 = shared::economy_intent::RUSTGATE_SCRAP_PER_POWER_CELL;

/// Prompt shown within talk reach.
pub fn talk_prompt() -> String {
    format!("E talk to {OFFICE}")
}

/// Every colour the outpost and the Salvage Broker use (sRGB).
pub const IRON: [f32; 3] = [0.16, 0.18, 0.26];
pub const STEEL: [f32; 3] = [0.56, 0.59, 0.66];
pub const STEEL_LIGHT: [f32; 3] = [0.74, 0.77, 0.84];
pub const OXIDE_TEAL: [f32; 3] = [0.10, 0.50, 0.56];
pub const TEAL_DEEP: [f32; 3] = [0.06, 0.30, 0.36];
pub const ORANGE_RED: [f32; 3] = [0.95, 0.32, 0.08];
/// Salvage Broker cloth: steel-blue, so it stays blue under the warm Heartwood dusk light.
pub const BROKER_CLOTH: [f32; 3] = [0.18, 0.32, 0.72];
pub const AMBER: [f32; 3] = [1.0, 0.62, 0.12];
pub const FACE: [f32; 3] = [0.32, 0.30, 0.38];

pub const PALETTE: [[f32; 3]; 9] = [IRON, STEEL, STEEL_LIGHT, OXIDE_TEAL, TEAL_DEEP, BROKER_CLOTH, ORANGE_RED, AMBER, FACE];

fn ground_dist(a: [f32; 2], x: f32, z: f32) -> f32 {
    ((a[0] - x).powi(2) + (a[1] - z).powi(2)).sqrt()
}

/// True when (x, z) is within talk reach of the Salvage Broker.
pub fn in_talk_reach(x: f32, z: f32) -> bool {
    ground_dist(BROKER_SPOT, x, z) <= TALK_REACH
}

/// Outcome of one barter deal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BarterOutcome {
    /// Deal done; carries the result line.
    Done(String),
    /// Not enough Scrap; nothing changes.
    NotEnoughScrap,
    /// Deal 2 only: no gear equipped; nothing changes.
    NoGearEquipped,
    /// Deal 2 only: the equipped gear is already +9; nothing changes.
    AlreadyMaxTemper,
    /// The received material is at its Inventory cap; nothing changes.
    InventoryFull,
}

impl BarterOutcome {
    /// Player-facing result line for the barter card.
    pub fn line(&self) -> String {
        match self {
            BarterOutcome::Done(s) => s.clone(),
            BarterOutcome::NotEnoughScrap => "Not enough Scrap for this deal.".to_string(),
            BarterOutcome::NoGearEquipped => "Equip a piece of gear to temper it here.".to_string(),
            BarterOutcome::AlreadyMaxTemper => "That gear is already tempered to +9.".to_string(),
            BarterOutcome::InventoryFull => INVENTORY_FULL.to_string(),
        }
    }
}

/// Deal 1: 3 Scrap for 1 Ore. Refuses without taking Scrap when Ore is at MATERIAL_CAP.
pub fn barter_scrap_for_ore(materials: &mut Materials) -> BarterOutcome {
    let state = EconomyState {
        materials: MaterialBag {
            hide: materials.hide,
            scrap: materials.scrap,
            ore: materials.ore,
            bandages: materials.bandages,
            cells: materials.cells,
        },
        ..EconomyState::default()
    };
    let intent = EconomyIntent::BarterDeal {
        deal_id: DealId::rustgate_scrap_for_ore(),
    };
    match apply_intent(&state, &intent) {
        Ok(applied) => {
            materials.scrap = applied.state.materials.scrap;
            materials.ore = applied.state.materials.ore;
            BarterOutcome::Done(format!("Traded {SCRAP_PER_ORE} Scrap for 1 Ore."))
        }
        Err(IntentReject::InsufficientMaterial { .. }) => BarterOutcome::NotEnoughScrap,
        Err(IntentReject::InventoryFull) => BarterOutcome::InventoryFull,
        Err(_) => BarterOutcome::NotEnoughScrap,
    }
}

/// Deal 3: 6 Scrap bartered for 1 Power Cell, one-way. Refuses without taking Scrap at MATERIAL_CAP.
pub fn barter_scrap_for_power_cell(materials: &mut Materials) -> BarterOutcome {
    let state = EconomyState {
        materials: MaterialBag {
            hide: materials.hide,
            scrap: materials.scrap,
            ore: materials.ore,
            bandages: materials.bandages,
            cells: materials.cells,
        },
        ..EconomyState::default()
    };
    let intent = EconomyIntent::BarterDeal {
        deal_id: DealId::rustgate_scrap_for_power_cell(),
    };
    match apply_intent(&state, &intent) {
        Ok(applied) => {
            materials.scrap = applied.state.materials.scrap;
            materials.cells = applied.state.materials.cells;
            BarterOutcome::Done(format!("Traded {SCRAP_PER_POWER_CELL} Scrap for 1 Power Cell."))
        }
        Err(IntentReject::InsufficientMaterial { .. }) => BarterOutcome::NotEnoughScrap,
        Err(IntentReject::InventoryFull) => BarterOutcome::InventoryFull,
        Err(_) => BarterOutcome::NotEnoughScrap,
    }
}

/// Deal 2: 4 Scrap tempers the equipped gear by +1, up to +9.
pub fn barter_temper_service(
    materials: &mut Materials,
    finds: Option<&FoundFinds>,
    crafted: Option<&CraftedGear>,
    plus: Option<&mut LootPlusState>,
) -> BarterOutcome {
    let Some(name) = equipped_gear_name(finds, crafted).map(str::to_string) else {
        return BarterOutcome::NoGearEquipped;
    };
    let Some(plus) = plus else {
        return BarterOutcome::NoGearEquipped;
    };
    let item_id = ItemId::from_gear_name(&name);
    let mut state = EconomyState {
        materials: MaterialBag {
            hide: materials.hide,
            scrap: materials.scrap,
            ore: materials.ore,
            bandages: materials.bandages,
            cells: materials.cells,
        },
        equipped_gear: Some(item_id.clone()),
        ..EconomyState::default()
    };
    state.crafted_gear.insert(
        item_id.clone(),
        GearEntry {
            id: item_id.clone(),
            name: name.clone(),
            count: 1,
        },
    );
    let cur = plus.temper_of(&name);
    if cur > 0 {
        state.gear_temper.insert(item_id.clone(), cur);
    }
    let intent = EconomyIntent::TemperItem {
        deal_id: DealId::rustgate_temper_equipped(),
        item_id: Some(item_id),
    };
    match apply_intent(&state, &intent) {
        Ok(applied) => {
            materials.scrap = applied.state.materials.scrap;
            let next = match applied.effect {
                IntentEffect::Tempered { new_level, .. } => new_level,
                _ => cur.saturating_add(1).min(TEMPER_MAX),
            };
            plus.gear_temper.insert(name.clone(), next);
            BarterOutcome::Done(format!(
                "Tempered {} for {SCRAP_PER_TEMPER} Scrap.",
                gear_display_name(&name, next)
            ))
        }
        Err(IntentReject::NoGearEquipped) => BarterOutcome::NoGearEquipped,
        Err(IntentReject::AlreadyMaxTemper { .. }) => BarterOutcome::AlreadyMaxTemper,
        Err(IntentReject::InsufficientMaterial { .. }) => BarterOutcome::NotEnoughScrap,
        Err(_) => BarterOutcome::NoGearEquipped,
    }
}

/// Marker on the spawned Rustgate root.
#[derive(Component, Debug, Clone, Copy)]
pub struct RustgateRoot;

/// Marker on the spawned Salvage Broker root.
#[derive(Component, Debug, Clone, Copy)]
pub struct SalvageBrokerNpc;

#[derive(Component)]
struct BrokerPromptRoot;
#[derive(Component)]
struct BrokerPromptText;
#[derive(Component)]
pub(crate) struct BrokerCardRoot;
#[derive(Component)]
struct BrokerResultText;
#[derive(Component)]
pub(crate) struct BrokerCloseBtn;
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct BrokerDealBtn(pub(crate) u8);

/// Runtime state for the Salvage Broker prompt and barter card.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct SalvageBrokerState {
    /// Salvage Broker within talk reach.
    pub near: bool,
    /// Barter card open.
    pub open: bool,
    /// Last barter result line shown on the card.
    pub result: String,
    opened_frame: bool,
    hold_e_until_release: bool,
}

pub struct SalvageCompactPlugin;

impl Plugin for SalvageCompactPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SalvageBrokerState>()
            .add_systems(
                Update,
                (sync_rustgate, salvage_broker_interact)
                    .chain()
                    .after(crate::input::InputMapSet)
                    .before(crate::combat_core::combat_fire),
            )
            .add_systems(
                Update,
                (salvage_broker_barter, salvage_broker_ui)
                    .chain()
                    .after(salvage_broker_interact)
                    .after(crate::human_inventory::toggle_satchel)
                    .after(crate::rbe_allocate_choice::toggle_allocate_panel)
                    .after(crate::human_soft_panels::toggle_soft_panels)
                    .after(crate::coop_voice::handle_voice)
                    .after(crate::abundance_journey_echo::toggle_echo_panel)
                    .after(crate::ui_modal_esc::modal_escape),
            );
    }
}

fn here_heartwood(travel: Option<&HexTravelState>) -> bool {
    travel.is_some_and(|t| t.current == PlaceId::Heartwood)
}

fn sync_rustgate(
    mut cmd: Commands,
    travel: Option<Res<HexTravelState>>,
    mut meshes: Option<ResMut<Assets<Mesh>>>,
    mut mats: Option<ResMut<Assets<StandardMaterial>>>,
    yards: Query<Entity, With<RustgateRoot>>,
    brokers: Query<Entity, With<SalvageBrokerNpc>>,
    mut state: ResMut<SalvageBrokerState>,
) {
    if !here_heartwood(travel.as_deref()) {
        for e in yards.iter().chain(brokers.iter()) {
            cmd.entity(e).despawn();
        }
        if state.open || state.near {
            state.open = false;
            state.near = false;
        }
        return;
    }
    if !yards.is_empty() {
        return;
    }
    let yard = cmd
        .spawn((
            Name::new("Rustgate"),
            RustgateRoot,
            Transform::from_xyz(RUSTGATE_CENTER[0], 0.0, RUSTGATE_CENTER[1]),
            Visibility::Visible,
        ))
        .id();
    let broker = cmd
        .spawn((
            Name::new("Rustgate Salvage Broker"),
            SalvageBrokerNpc,
            Transform::from_xyz(BROKER_SPOT[0], DECK_TOP_Y, BROKER_SPOT[1])
                .with_rotation(Quat::from_rotation_y(-2.4)),
            Visibility::Visible,
        ))
        .id();
    let (Some(meshes), Some(mats)) = (meshes.as_deref_mut(), mats.as_deref_mut()) else {
        return;
    };
    dress_yard(&mut cmd, yard, meshes, mats);
    dress_broker(&mut cmd, broker, meshes, mats);
}

fn matte(mats: &mut Assets<StandardMaterial>, c: [f32; 3], metallic: f32, rough: f32) -> Handle<StandardMaterial> {
    mats.add(StandardMaterial {
        base_color: Color::srgb(c[0], c[1], c[2]),
        metallic,
        perceptual_roughness: rough,
        // No dim emissive: a darkened orange-red falls into the brown/beige family.
        emissive: LinearRgba::BLACK,
        cull_mode: None,
        ..default()
    })
}

fn glow(mats: &mut Assets<StandardMaterial>, c: [f32; 3], k: f32) -> Handle<StandardMaterial> {
    mats.add(StandardMaterial {
        base_color: Color::srgb(c[0], c[1], c[2]),
        emissive: LinearRgba::from(Color::srgb(c[0], c[1], c[2])) * k,
        metallic: 0.3,
        perceptual_roughness: 0.3,
        ..default()
    })
}

/// SALVAGE-COMPACT-1: single Mesh3d spawn site for this file (entity_policy site guard).
fn part(
    p: &mut ChildSpawnerCommands,
    name: &'static str,
    mesh: Handle<Mesh>,
    mat: Handle<StandardMaterial>,
    tf: Transform,
) {
    p.spawn((Name::new(name), Mesh3d(mesh), MeshMaterial3d(mat), tf));
}

/// Salvage-yard outpost: rectangular steel deck, offset stacks of salvaged plates, a gantry
/// crane with hook and crate, a weighed barter bench with a balance scale, two banner poles.
fn dress_yard(cmd: &mut Commands, root: Entity, meshes: &mut Assets<Mesh>, mats: &mut Assets<StandardMaterial>) {
    let iron = matte(mats, IRON, 0.55, 0.55);
    let steel = matte(mats, STEEL, 0.80, 0.35);
    let light = matte(mats, STEEL_LIGHT, 0.85, 0.28);
    let teal = matte(mats, OXIDE_TEAL, 0.35, 0.60);
    let teal_deep = matte(mats, TEAL_DEEP, 0.35, 0.62);
    let orange = matte(mats, ORANGE_RED, 0.10, 0.70);
    let amber = glow(mats, AMBER, 1.4);

    let deck = meshes.add(Cuboid::new(YARD_HALF[0] * 2.0, DECK_TOP_Y, YARD_HALF[1] * 2.0));
    let edge = meshes.add(Cuboid::new(YARD_HALF[0] * 2.0, 0.03, 0.10));
    let plate_a = meshes.add(Cuboid::new(1.9, 0.26, 1.3));
    let plate_b = meshes.add(Cuboid::new(1.6, 0.26, 1.1));
    let plate_c = meshes.add(Cuboid::new(1.3, 0.26, 0.9));
    let lean = meshes.add(Cuboid::new(LEAN_PLATE_SIZE[0], LEAN_PLATE_SIZE[1], LEAN_PLATE_SIZE[2]));
    let leg = meshes.add(Cuboid::new(0.22, 4.4, 0.22));
    let beam = meshes.add(Cuboid::new(0.30, 0.30, 5.6));
    let trolley = meshes.add(Cuboid::new(0.5, 0.3, 0.5));
    let cable = meshes.add(Cuboid::new(0.05, 1.6, 0.05));
    let hook = meshes.add(Cuboid::new(0.22, 0.26, 0.22));
    let crate_mesh = meshes.add(Cuboid::new(0.9, 0.7, 0.8));
    let bench_top = meshes.add(Cuboid::new(2.6, 0.12, 0.9));
    let bench_leg = meshes.add(Cuboid::new(0.14, 0.86, 0.7));
    let scale_post = meshes.add(Cuboid::new(0.08, 0.9, 0.08));
    let scale_beam = meshes.add(Cuboid::new(1.2, 0.06, 0.06));
    let pan = meshes.add(Cuboid::new(0.36, 0.04, 0.36));
    let pan_drop = 0.87_f32 - 0.57;
    let pan_cord_len = (pan_drop * pan_drop + 0.16 * 0.16).sqrt();
    let pan_cord = meshes.add(Cuboid::new(0.02, pan_cord_len, 0.02));
    let weight = meshes.add(Cuboid::new(0.18, 0.18, 0.18));
    let pole = meshes.add(Cuboid::new(0.12, 4.2, 0.12));
    let banner = meshes.add(crate::prop_shapes::banner_cloth_mesh(1.3, 2.6, 0.8));
    let band = meshes.add(Cuboid::new(1.32, 0.30, 0.06));

    let d = DECK_TOP_Y;
    cmd.entity(root).with_children(|p| {
        // Long rectangular steel yard deck with oxide-teal edge strips.
        part(p, "RustgateDeck", deck, iron.clone(), Transform::from_xyz(0.0, d * 0.5, 0.0));
        for z in [-YARD_HALF[1] + 0.05, YARD_HALF[1] - 0.05] {
            part(p, "RustgateDeckEdge", edge.clone(), teal.clone(), Transform::from_xyz(0.0, d + 0.015, z));
        }
        // Offset stacks of salvaged plates along the back (-z) and west side.
        let stacks: [(&str, f32, f32, u32); 3] = [("RustgateStackA", -3.2, -1.9, 4), ("RustgateStackB", -1.2, -2.2, 3), ("RustgateStackC", -3.6, 0.4, 2)];
        for (i, (name, x, z, n)) in stacks.into_iter().enumerate() {
            for k in 0..n {
                let (mesh, mat) = match (k + i as u32) % 3 {
                    0 => (plate_a.clone(), steel.clone()),
                    1 => (plate_b.clone(), teal_deep.clone()),
                    _ => (plate_c.clone(), light.clone()),
                };
                let y = d + 0.13 + k as f32 * 0.26;
                part(p, name, mesh, mat, Transform::from_xyz(x, y, z).with_rotation(Quat::from_rotation_y(0.12 * k as f32 - 0.1 * i as f32)));
            }
        }
        // One salvaged plate leaning on stack A; its lowest corner rests flush on the deck.
        part(
            p,
            "RustgateLeanPlate",
            lean,
            steel.clone(),
            Transform::from_xyz(LEAN_PLATE_POS[0], LEAN_PLATE_POS[1], LEAN_PLATE_POS[2])
                .with_rotation(Quat::from_rotation_z(LEAN_PLATE_TILT)),
        );
        // Gantry crane over the east side: two legs, a cross beam, trolley, cable, hook, crate.
        for z in [-2.6_f32, 2.6] {
            part(p, "RustgateGantryLeg", leg.clone(), orange.clone(), Transform::from_xyz(3.3, d + 2.2, z));
        }
        part(p, "RustgateGantryBeam", beam, steel.clone(), Transform::from_xyz(3.3, d + 4.45, 0.0));
        part(p, "RustgateGantryTrolley", trolley, teal.clone(), Transform::from_xyz(3.3, d + 4.15, 0.9));
        part(p, "RustgateGantryCable", cable, light.clone(), Transform::from_xyz(3.3, d + 3.2, 0.9));
        part(p, "RustgateGantryHook", hook, amber.clone(), Transform::from_xyz(3.3, d + 2.27, 0.9));
        part(p, "RustgateGantryCrate", crate_mesh, teal_deep.clone(), Transform::from_xyz(3.3, d + 0.35, 0.9));
        // Weighed barter bench at the front, with a balance scale and a weight.
        part(p, "RustgateBenchTop", bench_top, steel.clone(), Transform::from_xyz(0.4, d + 0.92, 1.9));
        for x in [-0.7_f32, 1.5] {
            part(p, "RustgateBenchLeg", bench_leg.clone(), iron.clone(), Transform::from_xyz(x, d + 0.43, 1.9));
        }
        part(p, "RustgateScalePost", scale_post, light.clone(), Transform::from_xyz(0.4, d + 0.98 + 0.45, 1.9));
        part(p, "RustgateScaleBeam", scale_beam, amber.clone(), Transform::from_xyz(0.4, d + 0.98 + 0.9, 1.9));
        for x in [-0.15_f32, 0.95] {
            part(p, "RustgateScalePan", pan.clone(), light.clone(), Transform::from_xyz(x, d + 0.98 + 0.55, 1.9));
            // Two cords hang each pan from the underside of the beam to the pan's front and back edges.
            for side in [-1.0_f32, 1.0] {
                let angle = (-side * 0.16).atan2(pan_drop);
                part(
                    p,
                    "RustgateScaleCord",
                    pan_cord.clone(),
                    iron.clone(),
                    Transform::from_xyz(x, d + 0.98 + (0.87 + 0.57) * 0.5, 1.9 + side * 0.08)
                        .with_rotation(Quat::from_rotation_x(angle)),
                );
            }
        }
        part(p, "RustgateScaleWeight", weight, orange, Transform::from_xyz(-0.15, d + 0.98 + 0.66, 1.9));
        part(p, "RustgateBenchScrap", plate_c, teal.clone(), Transform::from_xyz(1.25, d + 0.98 + 0.13, 1.9));
        // Two banner poles at the front corners: oxide-teal cloth with an orange-red band.
        for x in [-4.2_f32, 4.2] {
            part(p, "RustgateBannerPole", pole.clone(), steel.clone(), Transform::from_xyz(x, d + 2.1, 2.8));
            part(p, "RustgateBanner", banner.clone(), light.clone(), Transform::from_xyz(x, d + 4.1, 2.9).with_rotation(Quat::from_rotation_y(0.55)));
            part(p, "RustgateBannerBand", band.clone(), amber.clone(), Transform::from_xyz(x, d + 3.1, 2.9).with_rotation(Quat::from_rotation_y(0.55)));
        }
    });
}

/// Salvage Broker in the Compact look: steel plate, steel-blue apron and coat, orange-red trim.
fn dress_broker(cmd: &mut Commands, root: Entity, meshes: &mut Assets<Mesh>, mats: &mut Assets<StandardMaterial>) {
    let armour = matte(mats, STEEL, 0.75, 0.38);
    let cloth = matte(mats, BROKER_CLOTH, 0.08, 0.78);
    let trim = glow(mats, ORANGE_RED, 0.8);
    let face = matte(mats, FACE, 0.10, 0.55);
    let iron = matte(mats, IRON, 0.60, 0.45);

    let boot = meshes.add(crate::character_shapes::marshal_boot_mesh(0.44));
    let coat = meshes.add(crate::character_shapes::marshal_coat_skirt_mesh(0.62));
    let hem = meshes.add(crate::prop_shapes::octagonal_ring_mesh(0.30, 0.37, 0.05));
    let cuirass = meshes.add(crate::character_shapes::marshal_cuirass_mesh(0.62));
    let belt = meshes.add(crate::character_shapes::marshal_belt_mesh(0.25, 0.19, 0.11));
    let buckle = meshes.add(crate::prop_shapes::faceted_gem_mesh(0.065, 0.11));
    let pl = meshes.add(crate::character_shapes::marshal_pauldron_mesh(-1.0));
    let pr = meshes.add(crate::character_shapes::marshal_pauldron_mesh(1.0));
    let arm = meshes.add(crate::character_shapes::marshal_arm_mesh(0.52));
    let cape = meshes.add(crate::character_shapes::marshal_cape_mesh(0.56, 1.08));
    let head = meshes.add(crate::character_shapes::marshal_head_mesh());
    let helm = meshes.add(crate::character_shapes::marshal_helm_mesh());
    let brow = meshes.add(crate::character_shapes::marshal_brow_ridge_mesh());

    cmd.entity(root).with_children(|p| {
        for side in [-1.0_f32, 1.0] {
            part(p, "RustgateBrokerBoot", boot.clone(), iron.clone(), Transform::from_xyz(side * 0.14, 0.0, 0.0));
        }
        part(p, "RustgateBrokerCoat", coat, cloth.clone(), Transform::from_xyz(0.0, 0.155, 0.0));
        part(p, "RustgateBrokerCoatHem", hem, trim.clone(), Transform::from_xyz(0.0, 0.155, 0.0));
        part(p, "RustgateBrokerCuirass", cuirass, armour.clone(), Transform::from_xyz(0.0, 0.735, 0.0));
        part(p, "RustgateBrokerBelt", belt, trim.clone(), Transform::from_xyz(0.0, 0.715, 0.0));
        part(p, "RustgateBrokerBuckle", buckle, trim.clone(), Transform::from_xyz(0.0, 0.77, 0.19));
        part(p, "RustgateBrokerPauldronLeft", pl, trim.clone(), Transform::from_xyz(-0.34, 1.245, 0.0));
        part(p, "RustgateBrokerPauldronRight", pr, trim.clone(), Transform::from_xyz(0.34, 1.245, 0.0));
        part(
            p,
            "RustgateBrokerArmLeft",
            arm.clone(),
            armour.clone(),
            Transform::from_xyz(-0.34, 1.185, 0.02).with_rotation(Quat::from_rotation_z(-0.18) * Quat::from_rotation_x(0.10)),
        );
        part(
            p,
            "RustgateBrokerArmRight",
            arm,
            armour.clone(),
            Transform::from_xyz(0.34, 1.185, 0.05).with_rotation(Quat::from_rotation_z(0.24) * Quat::from_rotation_x(-0.34)),
        );
        part(p, "RustgateBrokerApron", cape, cloth, Transform::from_xyz(0.0, 1.285, -0.17));
        part(p, "RustgateBrokerHead", head, face, Transform::from_xyz(0.0, 1.335, 0.0));
        part(p, "RustgateBrokerHelm", helm, armour, Transform::from_xyz(0.0, 1.455, 0.0));
        part(p, "RustgateBrokerBrow", brow, trim, Transform::from_xyz(0.0, 1.56, 0.15));
    });
}

#[derive(SystemParam)]
pub(crate) struct BrokerInput<'w> {
    travel: Option<Res<'w, HexTravelState>>,
    presence: Option<Res<'w, SoftPresence>>,
    input: Option<Res<'w, PlayerInput>>,
    keys: Option<ResMut<'w, ButtonInput<KeyCode>>>,
    map: Option<Res<'w, MapState>>,
    epi: Option<ResMut<'w, crate::first_harvest_epiphany::FirstHarvestEpiphany>>,
}

pub(crate) fn salvage_broker_interact(
    mut state: ResMut<SalvageBrokerState>,
    mut ctx: BrokerInput,
    close_clicks: Query<(), (Added<Pressed>, With<BrokerCloseBtn>)>,
    brokers: Query<(), With<SalvageBrokerNpc>>,
) {
    let here = here_heartwood(ctx.travel.as_deref());
    if !here || brokers.is_empty() {
        if state.open || state.near {
            state.open = false;
            state.near = false;
        }
        return;
    }
    let dist = ctx
        .presence
        .as_deref()
        .map_or(f32::MAX, |p| ground_dist(BROKER_SPOT, p.position.x, p.position.z));
    state.near = dist <= TALK_REACH;

    let pressed = ctx.input.as_deref().is_some_and(|i| i.interact);
    let held = ctx.input.as_deref().is_some_and(|i| i.interact_held || i.interact);
    let esc = ctx.keys.as_deref().is_some_and(|k| k.just_pressed(KeyCode::Escape));
    let map_open = ctx.map.as_deref().is_some_and(|m| m.world_open);
    let clicked = !close_clicks.is_empty();

    if state.open {
        let leave = dist > TALK_LEAVE || map_open;
        if leave || clicked || (esc && !state.opened_frame) || (pressed && !state.opened_frame) {
            state.open = false;
            state.hold_e_until_release = held;
            if esc {
                if let Some(k) = ctx.keys.as_deref_mut() {
                    k.clear_just_pressed(KeyCode::Escape);
                }
            }
        }
    } else if pressed && state.near && !map_open && !state.hold_e_until_release {
        state.open = true;
        state.opened_frame = true;
        state.hold_e_until_release = true;
        state.result.clear();
    }
    if state.opened_frame && state.open && !pressed {
        state.opened_frame = false;
    }
    if !state.open && !held {
        state.hold_e_until_release = false;
    }
    // While the card is open, or until E is released after it closes, E stays with the
    // Salvage Broker and never reaches harvest / tend handlers.
    if state.open || state.hold_e_until_release {
        if let Some(epi) = ctx.epi.as_deref_mut() {
            epi.hunt_claims_e = true;
        }
    }
}

#[derive(SystemParam)]
pub(crate) struct BarterStores<'w> {
    materials: Option<ResMut<'w, Materials>>,
    finds: Option<Res<'w, FoundFinds>>,
    crafted: Option<Res<'w, CraftedGear>>,
    plus: Option<ResMut<'w, LootPlusState>>,
    keys: Option<Res<'w, ButtonInput<KeyCode>>>,
}

#[derive(SystemParam)]
pub(crate) struct BarterOverlays<'w> {
    modals: crate::ui_modal_esc::ModalPanels<'w>,
    allocate: Option<Res<'w, crate::rbe_allocate_choice::RbeAllocateChoice>>,
    voice: Option<Res<'w, crate::coop_voice::VoiceYard>>,
    ledger: Option<Res<'w, crate::ledger_bind::LedgerYard>>,
    soft: Option<Res<'w, crate::human_soft_panels::HumanSoftPanels>>,
    journey: Option<Res<'w, crate::abundance_journey_echo::AbundanceJourneyEcho>>,
    door: Option<Res<'w, crate::title_screen::LaunchDoor>>,
    licences: Option<Res<'w, crate::licences_screen::LicencesScreen>>,
    places: Option<Res<'w, crate::hex_travel::PlacesPlate>>,
    edit: Option<Res<'w, crate::hud_edit_mode::HudEditMode>>,
    care: Option<Res<'w, crate::mercy_harvest_nodes::CareCycleOffer>>,
    salvage: Option<Res<'w, crate::salvage::SalvageConfirmState>>,
    extra: BarterOtherOverlays<'w>,
}

#[derive(SystemParam)]
pub(crate) struct BarterOtherOverlays<'w> {
    droid: Option<Res<'w, crate::worker_droid::WorkerDroidState>>,
    lattice: Option<Res<'w, crate::foundation_lattice::FoundationLattice>>,
    war: Option<Res<'w, crate::war_week::WarYard>>,
    liaison: Option<Res<'w, crate::hub_liaisons::HubLiaisonState>>,
    keeper: Option<Res<'w, crate::unbound_camp::CampKeeperState>>,
    persona: Option<Res<'w, crate::title_screen::PersonaCreatorState>>,
}

impl BarterOverlays<'_> {
    /// True while another overlay panel sits over the Salvage Broker card.
    fn any_open(&self) -> bool {
        use crate::ui_modal_esc::{Modal, MODALS};
        let digit_panel = !crate::combat_core::skill_gate_allows(
            self.allocate.as_deref().is_some_and(|a| a.panel_open),
            self.voice.as_deref().is_some_and(|v| v.sash_open),
            self.ledger.as_deref().is_some_and(|l| l.sash_open),
            self.modals.is_open(Modal::Inventory),
            self.soft.as_deref().is_some_and(|p| p.realm_open),
        );
        let BarterOtherOverlays { droid, lattice, war, liaison, keeper, persona } = &self.extra;
        digit_panel
            || MODALS.iter().any(|m| self.modals.is_open(*m))
            || crate::title_screen::keys_captured(
                self.door.as_deref(),
                None,
                self.licences.as_deref(),
                self.places.as_deref(),
            )
            || self.soft.as_deref().is_some_and(|p| p.mercy_open)
            || self.journey.as_deref().is_some_and(|j| j.panel_open)
            || self.edit.as_deref().is_some_and(|e| e.active)
            || self.care.as_deref().is_some_and(|c| c.active)
            || self.salvage.as_deref().is_some_and(|s| s.is_open())
            || droid.as_deref().is_some_and(|d| d.panel_open)
            || lattice.as_deref().is_some_and(|l| l.panel_open)
            || war.as_deref().is_some_and(|w| w.sash_open)
            || liaison.as_deref().is_some_and(|l| l.open.is_some())
            || keeper.as_deref().is_some_and(|k| k.open)
            || persona.as_deref().is_some_and(|p| p.open)
    }
}

/// Deal buttons, or keys 1 and 2, run a barter deal while the card is the active top panel.
pub(crate) fn salvage_broker_barter(
    mut state: ResMut<SalvageBrokerState>,
    mut stores: BarterStores,
    overlays: BarterOverlays,
    deal_clicks: Query<(&BrokerDealBtn, Has<Pressed>)>,
    mut was_pressed: Local<Vec<u8>>,
) {
    let mut clicked: Vec<u8> = Vec::new();
    let mut now_pressed: Vec<u8> = Vec::new();
    for (btn, pressed) in &deal_clicks {
        if pressed {
            now_pressed.push(btn.0);
            if !was_pressed.contains(&btn.0) {
                clicked.push(btn.0);
            }
        }
    }
    *was_pressed = now_pressed;
    if !state.open || overlays.any_open() {
        return;
    }
    if let Some(k) = stores.keys.as_deref() {
        if k.just_pressed(KeyCode::Digit1) || k.just_pressed(KeyCode::Numpad1) {
            clicked.push(1);
        }
        if k.just_pressed(KeyCode::Digit2) || k.just_pressed(KeyCode::Numpad2) {
            clicked.push(2);
        }
        if k.just_pressed(KeyCode::Digit3) || k.just_pressed(KeyCode::Numpad3) {
            clicked.push(3);
        }
    }
    let Some(deal) = clicked.first().copied() else {
        return;
    };
    let Some(materials) = stores.materials.as_deref_mut() else {
        return;
    };
    let outcome = match deal {
        1 => barter_scrap_for_ore(materials),
        2 => barter_temper_service(materials, stores.finds.as_deref(), stores.crafted.as_deref(), stores.plus.as_deref_mut()),
        3 => barter_scrap_for_power_cell(materials),
        _ => return,
    };
    state.result = outcome.line();
}

fn salvage_broker_ui(
    mut cmd: Commands,
    state: Res<SalvageBrokerState>,
    cams: Query<Entity, With<LivedUiCamera>>,
    prompt_roots: Query<Entity, With<BrokerPromptRoot>>,
    mut prompt_texts: Query<&mut Text, With<BrokerPromptText>>,
    cards: Query<Entity, With<BrokerCardRoot>>,
    mut results: Query<&mut Text, (With<BrokerResultText>, Without<BrokerPromptText>)>,
) {
    let Ok(cam) = cams.single() else { return };
    let teal = Color::srgb(0.45, 0.86, 0.90);

    let want_prompt = state.near && !state.open;
    match (want_prompt, prompt_roots.iter().next()) {
        (true, None) => {
            cmd.spawn((
                BrokerPromptRoot,
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(150.0),
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                UiTargetCamera(cam),
                GlobalZIndex(60),
            ))
            .with_children(|c| {
                c.spawn((
                    BrokerPromptText,
                    Node { padding: UiRect::axes(Val::Px(12.0), Val::Px(5.0)), ..default() },
                    BackgroundColor(Color::srgba(0.03, 0.05, 0.07, 0.82)),
                    Text::new(talk_prompt()),
                    TextFont { font_size: FontSize::Px(18.0), ..default() },
                    TextColor(teal),
                ));
            });
        }
        (true, Some(_)) => {
            let want = talk_prompt();
            for mut t in &mut prompt_texts {
                if t.0 != want {
                    t.0 = want.clone();
                }
            }
        }
        (false, Some(_)) => {
            for e in &prompt_roots {
                cmd.entity(e).despawn();
            }
        }
        (false, None) => {}
    }

    match (state.open, cards.iter().next()) {
        (true, None) => spawn_card(&mut cmd, cam, &state.result),
        (true, Some(_)) => {
            for mut t in &mut results {
                if t.0 != state.result {
                    t.0 = state.result.clone();
                }
            }
        }
        (false, Some(_)) => {
            for e in &cards {
                cmd.entity(e).despawn();
            }
        }
        (false, None) => {}
    }
}

fn deal_button(c: &mut ChildSpawnerCommands, deal: u8, label: &str, trim: Color) {
    c.spawn((
        Button,
        BrokerDealBtn(deal),
        Node {
            align_self: AlignSelf::FlexStart,
            padding: UiRect::axes(Val::Px(12.0), Val::Px(5.0)),
            border: UiRect::all(Val::Px(1.0)),
            ..default()
        },
        BackgroundColor(Color::srgb(0.05, 0.22, 0.26)),
        BorderColor::all(trim),
    ))
    .with_children(|b| {
        b.spawn((
            Text::new(label),
            TextFont { font_size: FontSize::Px(15.0), ..default() },
            TextColor(Color::srgb(0.95, 0.96, 0.99)),
        ));
    });
}

fn spawn_card(cmd: &mut Commands, cam: Entity, result: &str) {
    let trim = Color::srgb(OXIDE_TEAL[0] + 0.2, OXIDE_TEAL[1] + 0.25, OXIDE_TEAL[2] + 0.25);
    cmd.spawn((
        BrokerCardRoot,
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(64.0),
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            padding: UiRect::right(Val::Px(300.0)),
            ..default()
        },
        UiTargetCamera(cam),
        GlobalZIndex(70),
    ))
    .with_children(|wrap| {
        wrap.spawn((
            Node {
                width: Val::Px(640.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(18.0)),
                border: UiRect::all(Val::Px(2.0)),
                row_gap: Val::Px(8.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.035, 0.045, 0.065, 0.95)),
            BorderColor::all(trim),
        ))
        .with_children(|c| {
            c.spawn((
                Text::new(OFFICE),
                TextFont { font_size: FontSize::Px(24.0), ..default() },
                TextColor(Color::srgb(0.45, 0.86, 0.90)),
            ));
            c.spawn((
                Text::new(BANNER),
                TextFont { font_size: FontSize::Px(15.0), ..default() },
                TextColor(Color::srgb(1.0, 0.56, 0.30)),
            ));
            for line in LINES {
                c.spawn((
                    Text::new(line),
                    TextFont { font_size: FontSize::Px(15.0), ..default() },
                    TextColor(Color::srgb(0.86, 0.88, 0.94)),
                ));
            }
            deal_button(c, 1, DEAL_ORE_LABEL, trim);
            deal_button(c, 2, DEAL_TEMPER_LABEL, trim);
            deal_button(c, 3, DEAL_POWER_CELL_LABEL, trim);
            c.spawn((
                BrokerResultText,
                Text::new(result),
                TextFont { font_size: FontSize::Px(15.0), ..default() },
                TextColor(Color::srgb(1.0, 0.72, 0.30)),
            ));
            c.spawn((
                Button,
                BrokerCloseBtn,
                Node {
                    align_self: AlignSelf::FlexEnd,
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(5.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.05, 0.22, 0.26)),
                BorderColor::all(trim),
            ))
            .with_children(|b| {
                b.spawn((
                    Text::new("Close (E / Esc)"),
                    TextFont { font_size: FontSize::Px(14.0), ..default() },
                    TextColor(Color::srgb(0.95, 0.96, 0.99)),
                ));
            });
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::hex_travel::ALL_PLACES;

    fn test_app(place: PlaceId) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .insert_resource(HexTravelState { current: place })
            .insert_resource(SoftPresence::default())
            .insert_resource(PlayerInput::default())
            .insert_resource(MapState::default())
            .insert_resource(ButtonInput::<KeyCode>::default())
            .insert_resource(Materials { hide: 0, scrap: 0, ore: 0, bandages: 0, cells: 0 })
            .insert_resource(CraftedGear { items: Vec::new(), equipped: None })
            .insert_resource(LootPlusState::default())
            .add_plugins(SalvageCompactPlugin);
        app
    }

    fn set_place(app: &mut App, place: PlaceId) {
        app.world_mut().resource_mut::<HexTravelState>().current = place;
    }

    fn stand(app: &mut App, x: f32, z: f32) {
        app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(x, 0.9, z);
    }

    fn press_e(app: &mut App) {
        {
            let mut i = app.world_mut().resource_mut::<PlayerInput>();
            i.interact = true;
            i.interact_held = true;
        }
        app.update();
        let mut i = app.world_mut().resource_mut::<PlayerInput>();
        i.interact = false;
        i.interact_held = false;
        app.update();
    }

    fn counts(app: &mut App) -> (usize, usize) {
        let yards = app.world_mut().query::<&RustgateRoot>().iter(app.world()).count();
        let brokers = app.world_mut().query::<&SalvageBrokerNpc>().iter(app.world()).count();
        (yards, brokers)
    }

    fn descendants(world: &World, root: Entity) -> Vec<Entity> {
        let mut out = Vec::new();
        let mut stack = vec![root];
        while let Some(e) = stack.pop() {
            out.push(e);
            if let Some(children) = world.get::<Children>(e) {
                stack.extend(children.iter());
            }
        }
        out
    }

    fn mats(scrap: u32, ore: u32) -> Materials {
        Materials { hide: 0, scrap, ore, bandages: 0, cells: 0 }
    }

    #[test]
    fn sc1_rustgate_spawns_only_in_heartwood_and_cleans_up_on_leave() {
        assert_eq!(ALL_PLACES.len(), 7);
        let mut app = test_app(PlaceId::Sanctuary);
        for from in ALL_PLACES {
            for to in ALL_PLACES {
                set_place(&mut app, from);
                app.update();
                set_place(&mut app, to);
                app.update();
                app.update();
                let want = if to == PlaceId::Heartwood { (1, 1) } else { (0, 0) };
                assert_eq!(counts(&mut app), want, "{from:?} -> {to:?}");
            }
        }
        set_place(&mut app, PlaceId::Heartwood);
        app.update();
        let named = |app: &mut App| {
            app.world_mut()
                .query::<&Name>()
                .iter(app.world())
                .filter(|n| n.as_str().starts_with("Rustgate"))
                .count()
        };
        assert!(named(&mut app) > 30, "outpost and broker parts spawned");
        set_place(&mut app, PlaceId::Depths);
        app.update();
        assert_eq!(named(&mut app), 0, "no Rustgate entity survives leaving Heartwood");
    }

    #[test]
    fn sc1_rustgate_clears_spawn_shelf_quest_npcs_veins_and_props() {
        let center = Vec2::from_array(RUSTGATE_CENTER);
        let broker = Vec2::from_array(BROKER_SPOT);
        let foot = Vec2::from_array(YARD_HALF).length();
        let shelf = Vec2::new(
            shared::threshold_shelf::THRESHOLD_SHELF_CENTER[0],
            shared::threshold_shelf::THRESHOLD_SHELF_CENTER[2],
        );
        let mut spots: Vec<(&str, Vec2, f32)> = vec![
            ("Heartwood spawn", Vec2::ZERO, 8.0),
            ("Threshold shelf", shelf, shared::threshold_shelf::THRESHOLD_SHELF_FOOTPRINT_RADIUS + 4.0),
            ("Heartwood quest giver", Vec2::from_array(crate::starting_quests::HEARTWOOD_QUEST_GIVER_SPOT), 6.0),
            ("Threshold Sentry", Vec2::from_array(crate::droid::DROID_HOME), 6.0),
            ("Grazer", Vec2::from_array(crate::grazer::GRAZER_HOME), 6.0),
            ("Heartwood plaque", Vec2::from_array(crate::heartwood_plaque::PLAQUE_SPOT), 4.0),
            ("water pond", Vec2::from_array(shared::heartwood_lamp::WATER_POND_CENTER), 4.0),
        ];
        for v in crate::ore_vein::HEARTWOOD_VEINS {
            spots.push(("ore vein", Vec2::from_array(v), 5.0));
        }
        for w in shared::heartwood_wards::WARD_POST_CENTERS {
            spots.push(("ward post", Vec2::new(w[0], w[2]), 4.0));
        }
        for lip in shared::heartwood_lamp::HEARTWOOD_LIP_INSTANCES {
            spots.push(("lip prop", Vec2::new(lip.center[0], lip.center[2]), lip.footprint_radius + 2.0));
        }
        for (name, at, clear) in spots {
            let d = center.distance(at);
            assert!(d > foot + clear, "{name} at {at}: Rustgate too close ({d})");
            assert!(broker.distance(at) > TALK_LEAVE + 1.0, "{name} at {at}: broker talk reach too close");
        }
        // Inside the Heartwood plate rail with the whole footprint.
        let rail = crate::terrain::PLAY_HALF - 1.0;
        for s in [-1.0_f32, 1.0] {
            assert!((RUSTGATE_CENTER[0] + s * YARD_HALF[0]).abs() < rail);
            assert!((RUSTGATE_CENTER[1] + s * YARD_HALF[1]).abs() < rail);
        }
        // Outer fringe of the Threshold shelf: well away from the shelf and the spawn.
        assert!(center.distance(shelf) > 15.0, "Rustgate sits on the outer fringe of the shelf");
        // The broker stands on the yard deck.
        assert!((broker.x - center.x).abs() < YARD_HALF[0] && (broker.y - center.y).abs() < YARD_HALF[1]);
        let mut app = test_app(PlaceId::Heartwood);
        app.update();
        let world = app.world_mut();
        let yard = world.query_filtered::<&Transform, With<RustgateRoot>>().single(world).copied().unwrap();
        let npc = world.query_filtered::<&Transform, With<SalvageBrokerNpc>>().single(world).copied().unwrap();
        assert!((yard.translation.xz() - center).length() < 1e-4);
        assert!((npc.translation.xz() - broker).length() < 1e-4);
        assert!((npc.translation.y - DECK_TOP_Y).abs() < 1e-4);
    }

    #[test]
    fn sc1_rustgate_props_rest_flush_on_ground_and_deck() {
        let mut app = test_app(PlaceId::Heartwood);
        app.update();
        let world = app.world_mut();
        let (root_e, root) = world
            .query_filtered::<(Entity, &Transform), With<RustgateRoot>>()
            .single(world)
            .map(|(e, t)| (e, *t))
            .expect("Rustgate root");
        assert!(root.translation.y.abs() < 1e-6, "root on the ground");
        let half_h: [(&str, f32); 19] = [
            ("RustgateDeck", DECK_TOP_Y * 0.5),
            ("RustgateDeckEdge", 0.015),
            ("RustgateStackA", 0.13),
            ("RustgateStackB", 0.13),
            ("RustgateStackC", 0.13),
            ("RustgateLeanPlate", 0.05),
            ("RustgateGantryLeg", 2.2),
            ("RustgateGantryBeam", 0.15),
            ("RustgateGantryTrolley", 0.15),
            ("RustgateGantryCable", 0.8),
            ("RustgateGantryHook", 0.13),
            ("RustgateGantryCrate", 0.35),
            ("RustgateBenchTop", 0.06),
            ("RustgateBenchLeg", 0.43),
            ("RustgateScalePost", 0.45),
            ("RustgateScaleBeam", 0.03),
            ("RustgateScalePan", 0.02),
            ("RustgateScaleWeight", 0.09),
            ("RustgateBannerPole", 2.1),
        ];
        let mut deck_bottom = None;
        let mut stack_lows: Vec<f32> = Vec::new();
        let mut checked = 0;
        for e in descendants(world, root_e) {
            let Some(name) = world.get::<Name>(e).map(|n| n.as_str().to_string()) else { continue };
            let tf = *world.get::<Transform>(e).unwrap();
            let lean = name == "RustgateLeanPlate";
            let Some((_, hh)) = half_h.iter().find(|(n, _)| *n == name) else { continue };
            let half = Vec3::from_array(LEAN_PLATE_SIZE) * 0.5;
            let mut min_y = f32::INFINITY;
            for sx in [-1.0_f32, 1.0] {
                for sy in [-1.0_f32, 1.0] {
                    for sz in [-1.0_f32, 1.0] {
                        let local = if lean { tf.transform_point(Vec3::new(sx * half.x, sy * half.y, sz * half.z)) } else { tf.translation + Vec3::new(0.0, sy * *hh, 0.0) };
                        min_y = min_y.min(root.transform_point(local).y);
                    }
                }
            }
            assert!(min_y >= -1e-3, "{name} sinks into the ground: {min_y}");
            if name == "RustgateDeck" {
                deck_bottom = Some(min_y);
            }
            let on_deck = [
                "RustgateGantryLeg",
                "RustgateGantryCrate",
                "RustgateBenchLeg",
                "RustgateBannerPole",
                "RustgateDeckEdge",
                "RustgateLeanPlate",
            ];
            if on_deck.contains(&name.as_str()) {
                assert!((min_y - DECK_TOP_Y).abs() < 0.003, "{name} not flush on the deck: {min_y}");
            }
            if name.starts_with("RustgateStack") {
                stack_lows.push(min_y);
            }
            checked += 1;
        }
        assert!(stack_lows.iter().filter(|y| (**y - DECK_TOP_Y).abs() < 0.003).count() >= 3, "each stack starts on the deck: {stack_lows:?}");
        for y in &stack_lows {
            let k = ((*y - DECK_TOP_Y) / 0.26).round();
            assert!((*y - (DECK_TOP_Y + k * 0.26)).abs() < 0.003, "stack plate floats: {y}");
        }
        assert!(checked >= 30, "only {checked} meshes checked");
        assert!(deck_bottom.is_some_and(|b| b.abs() < 1e-3), "deck rests on the ground: {deck_bottom:?}");
        // Scale pans hang from cords joined to the beam; the weight and the bench scrap rest flush.
        {
            let meshes = world.resource::<Assets<Mesh>>();
            let parts: Vec<(String, Transform, Vec3, Vec3)> = descendants(world, root_e)
                .into_iter()
                .filter_map(|e| {
                    let name = world.get::<Name>(e)?.as_str().to_string();
                    let tf = *world.get::<Transform>(e)?;
                    let mesh = meshes.get(&world.get::<Mesh3d>(e)?.0)?;
                    let Some(bevy::mesh::VertexAttributeValues::Float32x3(v)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else { return None };
                    let mut lo = Vec3::splat(f32::INFINITY);
                    let mut hi = Vec3::splat(f32::NEG_INFINITY);
                    for q in v {
                        lo = lo.min(Vec3::from_array(*q));
                        hi = hi.max(Vec3::from_array(*q));
                    }
                    Some((name, tf, lo, hi))
                })
                .collect();
            let one = |n: &str| parts.iter().find(|q| q.0 == n).unwrap_or_else(|| panic!("{n} missing"));
            let near = |a: f32, b: f32| (a - b).abs() < 0.001;
            let top = one("RustgateBenchTop");
            let bench_top = top.1.translation.y + top.3.y;
            let scrap = one("RustgateBenchScrap");
            assert!(near(scrap.1.translation.y + scrap.2.y, bench_top), "bench scrap sits flush on the bench");
            let post = one("RustgateScalePost");
            assert!(near(post.1.translation.y + post.2.y, bench_top), "scale post sits flush on the bench");
            let beam = one("RustgateScaleBeam");
            let beam_bottom = beam.1.translation.y + beam.2.y;
            assert!(near(post.1.translation.y + post.3.y, beam.1.translation.y), "scale post meets the beam");
            let pans: Vec<_> = parts.iter().filter(|q| q.0 == "RustgateScalePan").collect();
            let cords: Vec<_> = parts.iter().filter(|q| q.0 == "RustgateScaleCord").collect();
            assert_eq!(pans.len(), 2);
            assert_eq!(cords.len(), 4);
            for pan in &pans {
                let pan_top = pan.1.translation.y + pan.3.y;
                let mut joined = 0;
                for cord in cords.iter().filter(|c| near(c.1.translation.x, pan.1.translation.x)) {
                    let upper = cord.1.transform_point(Vec3::new(0.0, cord.3.y, 0.0));
                    let lower = cord.1.transform_point(Vec3::new(0.0, cord.2.y, 0.0));
                    assert!(near(upper.y, beam_bottom), "cord top meets the beam underside: {upper:?}");
                    assert!((upper.x - beam.1.translation.x).abs() <= beam.3.x && (upper.z - beam.1.translation.z).abs() <= beam.3.z, "cord meets the beam end: {upper:?}");
                    assert!(near(lower.y, pan_top), "cord bottom meets the pan: {lower:?}");
                    assert!((lower.x - pan.1.translation.x).abs() <= pan.3.x && (lower.z - pan.1.translation.z).abs() <= pan.3.z, "cord lands on the pan: {lower:?}");
                    joined += 1;
                }
                assert_eq!(joined, 2, "each pan hangs from two cords");
            }
            let weight = one("RustgateScaleWeight");
            assert!(
                pans.iter().any(|pan| near(pan.1.translation.x, weight.1.translation.x)
                    && near(weight.1.translation.y + weight.2.y, pan.1.translation.y + pan.3.y)),
                "weight rests flush on a scale pan"
            );
        }
        // Lowest stack plate of each stack rests on the deck.
        let broker = world.query_filtered::<(Entity, &Transform), With<SalvageBrokerNpc>>().single(world).map(|(e, t)| (e, *t)).unwrap();
        assert!((broker.1.translation.y - DECK_TOP_Y).abs() < 1e-4, "broker stands on the deck");
    }

    #[test]
    fn sc1_rustgate_carries_no_world_mark_so_hunt_cleanup_leaves_it() {
        let mut app = test_app(PlaceId::Heartwood);
        app.update();
        app.update();
        let world = app.world_mut();
        let roots: Vec<Entity> = world
            .query_filtered::<Entity, Or<(With<RustgateRoot>, With<SalvageBrokerNpc>)>>()
            .iter(world)
            .collect();
        assert_eq!(roots.len(), 2);
        for r in roots {
            for e in descendants(world, r) {
                assert!(world.get::<crate::find_label::WorldMark>(e).is_none(), "Rustgate part carries a WorldMark");
            }
        }
    }

    #[test]
    fn sc1_rustgate_colours_pass_not_brown_beige_and_rig_rules() {
        for c in PALETTE {
            assert!(!crate::climate_plane::is_brown_beige_family(Color::srgb(c[0], c[1], c[2])), "palette {c:?}");
        }
        let mut app = test_app(PlaceId::Heartwood);
        app.update();
        let world = app.world_mut();
        let roots: Vec<Entity> = world
            .query_filtered::<Entity, Or<(With<RustgateRoot>, With<SalvageBrokerNpc>)>>()
            .iter(world)
            .collect();
        let mut checked = 0u32;
        for root in roots {
            for e in descendants(world, root) {
                if let Some(mat) = world.get::<MeshMaterial3d<StandardMaterial>>(e) {
                    let m = world.resource::<Assets<StandardMaterial>>().get(&mat.0).expect("material");
                    for c in [m.base_color, Color::LinearRgba(m.emissive)] {
                        let s = c.to_srgba();
                        assert!(!crate::climate_plane::is_brown_beige_family(c), "brown/beige {s:?}");
                        assert!(!(s.green > s.red + 0.08 && s.green > s.blue + 0.08), "leaf/green {s:?}");
                        checked += 1;
                    }
                }
            }
        }
        assert!(checked >= 60, "only {checked} colours walked");
        let broker_root = world.query_filtered::<Entity, With<SalvageBrokerNpc>>().single(world).unwrap();
        let mut cloth_parts = 0;
        for e in descendants(world, broker_root) {
            let name = world.get::<Name>(e).map(|n| n.as_str()).unwrap_or("");
            if name == "RustgateBrokerCoat" || name == "RustgateBrokerApron" {
                let mat = world.get::<MeshMaterial3d<StandardMaterial>>(e).unwrap();
                let c = world.resource::<Assets<StandardMaterial>>().get(&mat.0).unwrap().base_color;
                assert_eq!(c, Color::srgb(BROKER_CLOTH[0], BROKER_CLOTH[1], BROKER_CLOTH[2]), "{name}");
                let s = c.to_srgba();
                assert!(s.blue > s.green + 0.25 && s.blue > s.red + 0.25, "{name} is steel-blue: {s:?}");
                assert!(!crate::climate_plane::is_brown_beige_family(c));
                cloth_parts += 1;
            }
        }
        assert_eq!(cloth_parts, 2, "broker coat and apron checked");
        for c in [[0.45, 0.86, 0.90], [1.0, 0.56, 0.30], [0.05, 0.22, 0.26], [1.0, 0.72, 0.30], [0.86, 0.88, 0.94]] {
            assert!(!crate::climate_plane::is_brown_beige_family(Color::srgb(c[0], c[1], c[2])), "ui {c:?}");
        }
    }

    #[test]
    fn sc1_broker_prompt_and_card_open_on_e_and_close() {
        let mut app = test_app(PlaceId::Heartwood);
        app.update();
        stand(&mut app, BROKER_SPOT[0] + 1.0, BROKER_SPOT[1]);
        app.update();
        assert!(app.world().resource::<SalvageBrokerState>().near);
        assert_eq!(talk_prompt(), "E talk to Salvage Broker");
        press_e(&mut app);
        assert!(app.world().resource::<SalvageBrokerState>().open, "E opens the barter card");
        press_e(&mut app);
        assert!(!app.world().resource::<SalvageBrokerState>().open, "E closes the barter card");
        // Out of reach: no prompt.
        stand(&mut app, 0.0, 0.0);
        app.update();
        assert!(!app.world().resource::<SalvageBrokerState>().near);
    }

    #[test]
    fn sc1_barter_scrap_for_ore_moves_real_inventory_materials() {
        let mut m = mats(7, 1);
        assert_eq!(barter_scrap_for_ore(&mut m), BarterOutcome::Done("Traded 3 Scrap for 1 Ore.".to_string()));
        assert_eq!((m.scrap, m.ore), (4, 2));
        assert!(matches!(barter_scrap_for_ore(&mut m), BarterOutcome::Done(_)));
        assert_eq!((m.scrap, m.ore), (1, 3));
        assert_eq!(barter_scrap_for_ore(&mut m), BarterOutcome::NotEnoughScrap);
        assert_eq!((m.scrap, m.ore), (1, 3));
    }

    #[test]
    fn sc1_barter_inventory_full_takes_nothing() {
        let mut m = mats(9, MATERIAL_CAP);
        let out = barter_scrap_for_ore(&mut m);
        assert_eq!(out, BarterOutcome::InventoryFull);
        assert_eq!(out.line(), "Inventory full");
        assert_eq!((m.scrap, m.ore), (9, MATERIAL_CAP));
        assert_eq!(INVENTORY_FULL, "Inventory full");
    }

    #[test]
    fn sc1_temper_service_raises_equipped_gear_on_the_temper_track() {
        let mut m = mats(8, 0);
        let mut gear = CraftedGear { items: vec!["Unbound Salvage Blade".to_string()], equipped: Some("Unbound Salvage Blade".to_string()) };
        let mut plus = LootPlusState::default();
        let out = barter_temper_service(&mut m, None, Some(&gear), Some(&mut plus));
        assert!(matches!(out, BarterOutcome::Done(_)), "{out:?}");
        assert!(out.line().starts_with("Tempered "), "{}", out.line());
        assert!(out.line().contains("+1"), "{}", out.line());
        assert_eq!(m.scrap, 4);
        assert_eq!(plus.temper_of("Unbound Salvage Blade"), 1);
        // No gear equipped: nothing changes.
        gear.equipped = None;
        assert_eq!(barter_temper_service(&mut m, None, Some(&gear), Some(&mut plus)), BarterOutcome::NoGearEquipped);
        assert_eq!(m.scrap, 4);
        // Already +9: nothing changes.
        gear.equipped = Some("Unbound Salvage Blade".to_string());
        plus.gear_temper.insert("Unbound Salvage Blade".to_string(), TEMPER_MAX);
        assert_eq!(barter_temper_service(&mut m, None, Some(&gear), Some(&mut plus)), BarterOutcome::AlreadyMaxTemper);
        assert_eq!(m.scrap, 4);
        // Not enough Scrap.
        plus.gear_temper.insert("Unbound Salvage Blade".to_string(), 2);
        m.scrap = 3;
        assert_eq!(barter_temper_service(&mut m, None, Some(&gear), Some(&mut plus)), BarterOutcome::NotEnoughScrap);
        assert_eq!(plus.temper_of("Unbound Salvage Blade"), 2);
    }

    #[test]
    fn sc1_barter_keys_do_nothing_while_an_overlay_covers_the_card() {
        let mut app = test_app(PlaceId::Heartwood);
        app.insert_resource(mats(30, 0))
            .insert_resource(CraftedGear { items: vec!["Unbound Salvage Blade".to_string()], equipped: Some("Unbound Salvage Blade".to_string()) })
            .init_resource::<crate::human_inventory::HumanInventory>()
            .init_resource::<crate::rbe_allocate_choice::RbeAllocateChoice>()
            .init_resource::<crate::human_soft_panels::HumanSoftPanels>()
            .init_resource::<crate::codex_bestiary::CodexState>()
            .init_resource::<crate::hex_travel::PlacesPlate>()
            .init_resource::<crate::mercy_harvest_nodes::CareCycleOffer>();
        app.update();
        stand(&mut app, BROKER_SPOT[0] + 1.0, BROKER_SPOT[1]);
        app.update();
        press_e(&mut app);
        assert!(app.world().resource::<SalvageBrokerState>().open);

        fn tap(app: &mut App, key: KeyCode) {
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
            app.update();
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset(key);
            app.update();
        }
        fn overlay(app: &mut App, panel: usize, on: bool) {
            let w = app.world_mut();
            match panel {
                0 => w.resource_mut::<crate::human_inventory::HumanInventory>().open = on,
                1 => w.resource_mut::<crate::rbe_allocate_choice::RbeAllocateChoice>().panel_open = on,
                2 => w.resource_mut::<crate::human_soft_panels::HumanSoftPanels>().realm_open = on,
                3 => w.resource_mut::<crate::human_soft_panels::HumanSoftPanels>().mercy_open = on,
                4 => w.resource_mut::<crate::codex_bestiary::CodexState>().open = on,
                5 => w.resource_mut::<crate::hex_travel::PlacesPlate>().open = on,
                _ => w.resource_mut::<crate::mercy_harvest_nodes::CareCycleOffer>().active = on,
            }
        }
        for panel in 0..7 {
            overlay(&mut app, panel, true);
            for key in [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Numpad1, KeyCode::Numpad2] {
                tap(&mut app, key);
            }
            assert!(app.world().resource::<SalvageBrokerState>().open, "overlay {panel}: broker card remains underneath");
            assert_eq!(*app.world().resource::<Materials>(), mats(30, 0), "overlay {panel}: no Scrap spent");
            assert_eq!(app.world().resource::<LootPlusState>().temper_of("Unbound Salvage Blade"), 0);
            assert!(app.world().resource::<SalvageBrokerState>().result.is_empty());
            overlay(&mut app, panel, false);
        }
        // Overlay opened on the same frame as the digit press also blocks the deal.
        overlay(&mut app, 0, true);
        tap(&mut app, KeyCode::Digit1);
        assert_eq!(app.world().resource::<Materials>().scrap, 30);
        overlay(&mut app, 0, false);

        tap(&mut app, KeyCode::Digit1);
        assert_eq!(*app.world().resource::<Materials>(), mats(27, 1), "broker card on top again: 1 trades");
        tap(&mut app, KeyCode::Digit2);
        assert_eq!(*app.world().resource::<Materials>(), mats(23, 1), "broker card on top again: 2 tempers");

        press_e(&mut app);
        assert!(!app.world().resource::<SalvageBrokerState>().open);
        tap(&mut app, KeyCode::Digit1);
        tap(&mut app, KeyCode::Digit2);
        assert_eq!(*app.world().resource::<Materials>(), mats(23, 1), "closed card: no barter");
    }

    #[test]
    fn sc1_copy_is_ascii_canon_locked_names_and_no_dropped_names() {
        let mut all: Vec<String> = vec![
            FACTION.to_string(),
            OUTPOST.to_string(),
            OFFICE.to_string(),
            BANNER.to_string(),
            talk_prompt(),
            DEAL_ORE_LABEL.to_string(),
            DEAL_TEMPER_LABEL.to_string(),
            DEAL_POWER_CELL_LABEL.to_string(),
        ];
        all.extend(LINES.iter().map(|s| s.to_string()));
        for o in [
            BarterOutcome::Done("Traded 3 Scrap for 1 Ore.".to_string()),
            BarterOutcome::Done("Traded 6 Scrap for 1 Power Cell.".to_string()),
            BarterOutcome::NotEnoughScrap,
            BarterOutcome::NoGearEquipped,
            BarterOutcome::AlreadyMaxTemper,
            BarterOutcome::InventoryFull,
        ] {
            all.push(o.line());
        }
        for s in &all {
            assert!(s.is_ascii(), "non-ASCII: {s}");
            assert!(!s.contains("\\n"), "literal newline escape: {s}");
            assert!(!s.contains("Severed Signal"), "dropped name: {s}");
            for bad in ["auction", "Auction", "Market", "listing", "sell", "Sell", "price", "Price", "Online"] {
                assert!(!s.contains(bad), "{bad} in {s}");
            }
        }
        assert!(BANNER.contains("The Salvage Compact") && BANNER.contains("Rustgate"));
        let docs = include_str!("../../docs/design/UNPLAYABLE_FACTIONS.md");
        assert!(docs.contains("locked by Sherif 2026-12-28 (t3711u, 1a)"));
        assert!(docs.contains("dropped by Sherif 2026-12-28 (t3711u, 3b)"));
        assert!(!docs.to_lowercase().contains("held for sherif"));
    }

    #[test]
    fn pc1_deal_3_barters_6_scrap_for_1_power_cell_and_enforces_short_and_cap() {
        let mut m = Materials { hide: 0, scrap: 6, ore: 0, bandages: 0, cells: 0 };
        let ok = barter_scrap_for_power_cell(&mut m);
        assert_eq!(ok, BarterOutcome::Done("Traded 6 Scrap for 1 Power Cell.".to_string()));
        assert_eq!((m.scrap, m.cells), (0, 1));

        let mut short = Materials { hide: 0, scrap: 5, ore: 0, bandages: 0, cells: 2 };
        assert_eq!(barter_scrap_for_power_cell(&mut short), BarterOutcome::NotEnoughScrap);
        assert_eq!((short.scrap, short.cells), (5, 2));

        let mut full = Materials { hide: 0, scrap: 12, ore: 0, bandages: 0, cells: MATERIAL_CAP };
        assert_eq!(barter_scrap_for_power_cell(&mut full), BarterOutcome::InventoryFull);
        assert_eq!((full.scrap, full.cells), (12, MATERIAL_CAP));

        // Key 3 on an open card runs Deal 3.
        let mut app = test_app(PlaceId::Heartwood);
        stand(&mut app, BROKER_SPOT[0], BROKER_SPOT[1]);
        app.world_mut().resource_mut::<Materials>().scrap = 6;
        app.world_mut().resource_mut::<SalvageBrokerState>().open = true;
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Digit3);
        app.update();
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().release(KeyCode::Digit3);
        let m_after = *app.world().resource::<Materials>();
        assert_eq!((m_after.scrap, m_after.cells), (0, 1));
        assert_eq!(app.world().resource::<SalvageBrokerState>().result, "Traded 6 Scrap for 1 Power Cell.");
    }

    /// INTENT-SEAM-1 pre/post golden reference for legacy Deal 1 behaviour.
    fn legacy_barter_scrap_for_ore(materials: &mut Materials) -> BarterOutcome {
        if materials.scrap < SCRAP_PER_ORE {
            return BarterOutcome::NotEnoughScrap;
        }
        if materials.ore.saturating_add(1) > MATERIAL_CAP {
            return BarterOutcome::InventoryFull;
        }
        materials.scrap -= SCRAP_PER_ORE;
        materials.ore += 1;
        BarterOutcome::Done(format!("Traded {SCRAP_PER_ORE} Scrap for 1 Ore."))
    }

    /// INTENT-SEAM-1 pre/post golden reference for legacy Deal 2 behaviour.
    fn legacy_barter_temper_service(
        materials: &mut Materials,
        finds: Option<&FoundFinds>,
        crafted: Option<&CraftedGear>,
        plus: Option<&mut LootPlusState>,
    ) -> BarterOutcome {
        let Some(name) = equipped_gear_name(finds, crafted).map(str::to_string) else {
            return BarterOutcome::NoGearEquipped;
        };
        let Some(plus) = plus else {
            return BarterOutcome::NoGearEquipped;
        };
        let cur = plus.temper_of(&name);
        if cur >= TEMPER_MAX {
            return BarterOutcome::AlreadyMaxTemper;
        }
        if materials.scrap < SCRAP_PER_TEMPER {
            return BarterOutcome::NotEnoughScrap;
        }
        materials.scrap -= SCRAP_PER_TEMPER;
        let next = cur + 1;
        plus.gear_temper.insert(name.clone(), next);
        BarterOutcome::Done(format!(
            "Tempered {} for {SCRAP_PER_TEMPER} Scrap.",
            gear_display_name(&name, next)
        ))
    }

    #[test]
    fn intent_seam_1_golden_barter_scrap_for_ore() {
        let cases = [
            (0, 0),
            (2, 0),
            (3, 0),
            (7, 10),
            (9, MATERIAL_CAP - 1),
            (9, MATERIAL_CAP),
            (2, MATERIAL_CAP),
        ];
        for (scrap, ore) in cases {
            let mut old_m = mats(scrap, ore);
            let mut new_m = mats(scrap, ore);
            let old_out = legacy_barter_scrap_for_ore(&mut old_m);
            let new_out = barter_scrap_for_ore(&mut new_m);
            assert_eq!(new_out, old_out, "outcome mismatch for ({scrap}, {ore})");
            assert_eq!(new_out.line(), old_out.line());
            assert_eq!(new_m, old_m, "state mismatch for ({scrap}, {ore})");
        }
    }

    #[test]
    fn intent_seam_1_golden_barter_temper_service() {
        let blade = "Unbound Salvage Blade";
        for (scrap, initial_temper, equipped, has_plus) in [
            (8, 0, true, true),
            (4, 5, true, true),
            (4, TEMPER_MAX, true, true),
            (0, TEMPER_MAX, true, true),
            (3, 2, true, true),
            (8, 0, false, true),
            (8, 0, true, false),
        ] {
            let gear = CraftedGear {
                items: vec![blade.to_string()],
                equipped: equipped.then(|| blade.to_string()),
            };
            let mut old_m = mats(scrap, 0);
            let mut new_m = mats(scrap, 0);
            let mut old_plus = LootPlusState::default();
            let mut new_plus = LootPlusState::default();
            if initial_temper > 0 {
                old_plus.gear_temper.insert(blade.to_string(), initial_temper);
                new_plus.gear_temper.insert(blade.to_string(), initial_temper);
            }
            let old_out = legacy_barter_temper_service(
                &mut old_m,
                None,
                Some(&gear),
                has_plus.then_some(&mut old_plus),
            );
            let new_out = barter_temper_service(
                &mut new_m,
                None,
                Some(&gear),
                has_plus.then_some(&mut new_plus),
            );
            assert_eq!(new_out, old_out);
            assert_eq!(new_out.line(), old_out.line());
            assert_eq!(new_m, old_m);
            assert_eq!(new_plus.gear_temper, old_plus.gear_temper);
        }
    }
}
