//! BLADEHOLD-1 (Merge 164): Bladehold stronghold of the Korrath Broken-Blade Warband
//! on the outer north-east fringe of PlaceId::Depths, opposite the Unbound Camp.
//!
//! Sherif locked the faction and stronghold names on 2026-12-28 (t3711u, 2a):
//! Korrath Broken-Blade Warband and Bladehold.
//! Canon: docs/design/UNPLAYABLE_FACTIONS.md section 4, docs/ENSLAVED_MINION_SPECIES.md
//! section 2.2, docs/LEGACY_GDD_RECONCILIATION.md line 76.
//!
//! Rules:
//! - Contested rogue/breakaway warband keep, never a whole-species burn list.
//! - Distinct, non-circular Korrath architecture: stepped iron-slate bastion deck,
//!   broken-blade palisade, framed honor duel ring, war banner, and forge-pit.
//! - Every colour passes !climate_plane::is_brown_beige_family and rig rules.
//! - No foliage on stone or deck. Every prop sits flush on ground or deck.
//! - No WorldMark on any Bladehold prop or NPC, so hunt cleanup leaves Bladehold intact.
//! - No new PlaceId, no AH/Market/RMT/second currency, Online stays grey.
//! - INPUT_CANON K1: while the Duel Warden card is open, key 1 runs only the card action
//!   and never leaks into combat; overlays over the card block card key 1.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::Button;
use shared::hex_travel::PlaceId;

use crate::combat_core::{
    combat_fire, flash_strength, ground_shot_connects, hit_pulse_scale, hurt_edge, hurt_pulse,
    play_defeat, play_hit, play_hurt, play_tell, set_pulse, strike_gates, tell_arm, CombatState,
    HIT, LUNGE_TELL_DOTS, LUNGE_TELL_DOT_HEIGHT,
    LUNGE_TELL_DOT_RADIUS, REACH,
};
use crate::difficulty::{cue_line, enemy_hit, hides_cues, AreaDifficulty, DifficultyTier};
use crate::first_harvest_epiphany::FirstHarvestEpiphany;
use crate::forge::CraftedGear;
use crate::hex_travel::HexTravelState;
use crate::human_presence::SoftPresence;
use crate::hunt_skin::MATERIAL_CAP;
use crate::input::PlayerInput;
use crate::loot_drops::FoundFinds;
use crate::loot_plus::LootPlusState;
use crate::quest_unbound::gear_inventory_full;
use crate::title_screen::{LaunchDoor, TITLE_PLATE_BG};
use crate::ui_above_world::LivedUiCamera;

/// Bladehold keep centre on the outer north-east fringe of PlaceId::Depths,
/// opposite the Unbound Camp at [-16.0, 15.0] and clear of all Depths landmarks and caches.
pub const KEEP_CENTER: [f32; 2] = [21.5, -21.5];
/// Half-extents of the main iron-slate bastion deck (width 8.4 m, depth 7.6 m).
pub const KEEP_HALF: [f32; 2] = [4.2, 3.8];
/// Top height of the main bastion deck above the Depths floor (y = 0).
pub const KEEP_TOP_Y: f32 = 0.16;
/// Height of the raised rear parapet slab along the north (-z) edge of the keep.
pub const PARAPET_H: f32 = 0.20;
/// Top of the raised rear parapet (KEEP_TOP_Y + PARAPET_H).
pub const PARAPET_TOP_Y: f32 = KEEP_TOP_Y + PARAPET_H;

/// World position of the Duel Warden on the south-east approach of the deck.
pub const WARDEN_SPOT: [f32; 2] = [23.2, -18.8];
/// World position of the Korrath Champion at the centre of the honor duel ring.
pub const CHAMPION_SPOT: [f32; 2] = [21.5, -21.3];
/// Half-width of the framed square honor duel ring.
pub const RING_HALF: f32 = 1.9;

/// Talk reach to open the Duel Warden card and leave reach to auto-close it.
pub const TALK_REACH: f32 = 2.6;
pub const TALK_LEAVE: f32 = 3.2;
/// Combat reach for the Korrath Champion honor duel.
pub const DUEL_REACH: f32 = REACH;
/// Stepping beyond this distance from the ring yields an active duel cleanly.
pub const DUEL_ABANDON_DIST: f32 = 12.0;

/// Korrath Champion honor-duel health pool (10 basic strikes of 8, faster with tempered gear).
pub const CHAMPION_HEALTH: u32 = 80;
/// Base cleave damage per telegraphed strike (scaled by AreaDifficulty, mitigated by Plate/Wall).
pub const CHAMPION_HIT: u32 = 18;
/// Maximum damage of one Champion cleave: a tenth of the player's 200 health.
pub const CHAMPION_HIT_CAP: u32 = 20;
/// Cleave cycle: 2.0 s quiet, 0.5 s red ground telegraph, then cleave.
pub const CLEAVE_SECS: f32 = 2.5;
pub const CLEAVE_TELL_SECS: f32 = 0.5;
const CUE_SECS: f64 = 4.2;

/// Canon names locked by Sherif on 2026-12-28 (t3711u, 2a).
pub const FACTION_NAME: &str = "Korrath Broken-Blade Warband";
pub const KEEP_NAME: &str = "Bladehold";
pub const WARDEN_ROLE: &str = "Duel Warden";
pub const CHAMPION_NAME: &str = "Korrath Champion";
/// Unique Temper/Forge/Salvage-eligible drop granted on first honor duel victory.
pub const REWARD_ITEM: &str = "Korrath Oathbreaker Blade";
/// Repeatable honor-duel keepsake (UNPLAYABLE_FACTIONS.md section 4); not a token or currency.
pub const HONOR_FRAGMENT_NAME: &str = "Korrath Honor Fragment";

/// Player-visible copy (ASCII only, no literal \n in HUD Now cards).
pub const CARD_HEADER: &str = "Korrath Broken-Blade Warband - Bladehold";
pub const WARDEN_IDLE_LINE: &str =
    "Step into the Bladehold ring and test your edge in single combat. No slaughter here, only oath and steel.";
pub const WARDEN_REDEMPTION_LINE: &str =
    "Oath-breakers who shatter their Crownstone chains can still return to Korrath honor.";
pub const WARDEN_ACTIVE_LINE: &str =
    "The Korrath Champion awaits your steel inside the ring.";
pub const DUEL_START_BTN: &str = "[1] Begin Honor Duel";
pub const DUEL_YIELD_BTN: &str = "[1] Yield Honor Duel";
pub const DUEL_STARTED_PULSE: &str =
    "Honor duel begun - face the Korrath Champion in the ring";
pub const DUEL_YIELDED_PULSE: &str = "Honor duel yielded";
pub const DUEL_LOST_PULSE: &str =
    "Honor duel lost - the Korrath Champion spares you. Rest and try again.";
pub const DUEL_TELL_TEXT: &str = "Look out, the Korrath Champion raises a heavy cleave";
pub const DUEL_WIN_UNIQUE_PULSE: &str =
    "Honor duel won - Korrath Oathbreaker Blade and Korrath Honor Fragment";
pub const DUEL_WIN_REPEAT_PULSE: &str = "Honor duel won - Korrath Honor Fragment";
pub const DUEL_WIN_CAP_PULSE: &str = "Honor duel won - honor proven";
pub const DUEL_WIN_INV_FULL_PULSE: &str =
    "Inventory full - free a gear slot for Korrath Oathbreaker Blade";

/// Bladehold palette: canon Korrath tarnished gold and purple.
/// Deep crimson is kept from main as the accent and remains open to Sherif's veto.
/// Sherif chose tarnished gold and purple on 2026-12-29 (t3740u, 1b), replacing cool steel and slate.
/// Tarnished gold is aged metallic gold (red > green > blue, wide red-blue gap), never tan or brown.
/// Every colour passes !climate_plane::is_brown_beige_family and ART_BIBLE rig rules.
/// Darker, slightly greener aged brass for recessed trim and lower accents.
pub const GOLD_DEEP: [f32; 3] = [0.725, 0.615, 0.215];
pub const PURPLE_DEEP: [f32; 3] = [0.235, 0.157, 0.314];
pub const GOLD_TARNISHED: [f32; 3] = [0.770, 0.655, 0.255];
pub const CRIMSON_DEEP: [f32; 3] = [0.58, 0.05, 0.12];
pub const EMBER_RED: [f32; 3] = [0.78, 0.08, 0.16];
pub const GOLD_PALE: [f32; 3] = [0.775, 0.665, 0.260];
/// Brighter tarnished gold for the lower pair of Korrath arms so all four arms separate visually.
const ARM_LIGHT: [f32; 3] = [0.750, 0.638, 0.235];
/// Bright gold hit flash for the Korrath Champion.
const CHAMPION_FLASH: [f32; 3] = [0.830, 0.715, 0.300];
/// Sickly purple trim for the Korrath figures, clearly purple rather than grey.
pub const PURPLE_TRIM: [f32; 3] = [0.39, 0.255, 0.49];
/// Darkest purple for the bastion base, parapet and figure underlayers.
pub const PURPLE_SHADOW: [f32; 3] = [0.216, 0.137, 0.286];
/// Deep purple duel mat, one step lighter than the surrounding deck.
pub const PURPLE_MAT: [f32; 3] = [0.267, 0.176, 0.353];
pub const PALETTE: [[f32; 3]; 7] = [
    GOLD_DEEP,
    PURPLE_DEEP,
    GOLD_TARNISHED,
    CRIMSON_DEEP,
    EMBER_RED,
    GOLD_PALE,
    PURPLE_TRIM,
];

/// Text colours used by the Duel Warden prompt and card.
const UI_PROMPT_TEXT: [f32; 3] = [0.92, 0.36, 0.38];
const UI_CARD_CRIMSON: [f32; 3] = [0.78, 0.20, 0.24];
/// Light gold for the Warden's name and buttons, readable on the dark card.
const UI_GOLD_TEXT: [f32; 3] = [0.96, 0.87, 0.44];
const UI_DIM_TEXT: [f32; 3] = [0.76, 0.68, 0.84];
const UI_BODY_TEXT: [f32; 3] = [0.92, 0.94, 0.97];
const UI_STATUS_TEXT: [f32; 3] = [0.96, 0.72, 0.72];
#[cfg(test)]
const UI_TEXT_COLOURS: [(&str, [f32; 3]); 6] = [
    ("UI_PROMPT_TEXT", UI_PROMPT_TEXT),
    ("UI_CARD_CRIMSON", UI_CARD_CRIMSON),
    ("UI_GOLD_TEXT", UI_GOLD_TEXT),
    ("UI_DIM_TEXT", UI_DIM_TEXT),
    ("UI_BODY_TEXT", UI_BODY_TEXT),
    ("UI_STATUS_TEXT", UI_STATUS_TEXT),
];

/// Prompt shown when standing within talk reach of the Duel Warden.
pub fn talk_prompt() -> String {
    format!("E talk to {WARDEN_ROLE}")
}

/// Outcome of resolving an honor duel victory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DuelReward {
    /// First victory: granted both the unique Korrath Oathbreaker Blade and a Korrath Honor Fragment.
    UniqueAndFragment,
    /// First victory held because gear inventory is full: no reward granted until a slot is free.
    InventoryFull,
    /// Repeat victory (unique blade already claimed): granted a Korrath Honor Fragment.
    FragmentOnly,
    /// Repeat victory when fragments are already at MATERIAL_CAP.
    FragmentCap,
}

impl DuelReward {
    pub fn pulse_line(self) -> &'static str {
        match self {
            Self::UniqueAndFragment => DUEL_WIN_UNIQUE_PULSE,
            Self::InventoryFull => DUEL_WIN_INV_FULL_PULSE,
            Self::FragmentOnly => DUEL_WIN_REPEAT_PULSE,
            Self::FragmentCap => DUEL_WIN_CAP_PULSE,
        }
    }
}

/// Root marker for the Bladehold keep architecture. No WorldMark.
#[derive(Component)]
pub struct BladeholdKeepRoot;
/// Root marker for the Duel Warden NPC. No WorldMark.
#[derive(Component)]
pub struct DuelWardenNpc;
/// Root marker for the Korrath Champion duel NPC. No WorldMark.
#[derive(Component)]
pub struct KorrathChampionNpc;
/// One crimson ground telegraph dot around the duel ring.
#[derive(Component)]
struct BladeholdTell;
/// Body torso mesh used for hit-flash feedback during the duel.
#[derive(Component)]
struct ChampionBodyMesh;

#[derive(Component)]
struct WardenPromptRoot;
#[derive(Component)]
struct WardenPromptText;
#[derive(Component)]
struct WardenCardRoot;
#[derive(Component)]
struct WardenStatusText;
#[derive(Component)]
struct WardenActionBtn;
#[derive(Component)]
struct WardenActionBtnText;
#[derive(Component)]
struct WardenCloseBtn;

/// Runtime and persisted state for Bladehold's Duel Warden and Korrath Champion honor duel.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct BladeholdState {
    pub near: bool,
    pub open: bool,
    pub duel_active: bool,
    pub champion_taken: u32,
    pub cleave_timer: f32,
    pub hit_flash: f32,
    pub blade_claimed: bool,
    pub honor_fragments: u32,
    pub wins: u32,
    pub status_line: String,
    hold_e_until_release: bool,
    opened_frame: bool,
    /// The Warden card owned combat digits at some point this frame.
    digits_held_frame: bool,
    overlay_blocked: bool,
    /// A first victory waiting for a free gear slot; persisted across sessions.
    pub pending_reward: bool,
}

impl BladeholdState {
    /// Combat digits stay blocked for the whole frame in which the Warden card handled input.
    pub fn blocks_combat_digits(&self) -> bool {
        self.open || self.digits_held_frame
    }

    pub(crate) fn digits_held_this_frame(&self) -> bool {
        self.digits_held_frame
    }

    fn reset_duel(&mut self) {
        self.duel_active = false;
        self.champion_taken = 0;
        self.cleave_timer = 0.0;
        self.hit_flash = 0.0;
    }

    pub fn champion_alive(&self) -> bool {
        self.duel_active && self.champion_taken < CHAMPION_HEALTH
    }

    pub fn to_save(&self) -> (Option<u32>, Option<bool>) {
        (
            Some(self.honor_fragments.min(MATERIAL_CAP)),
            Some(self.blade_claimed),
        )
    }

    pub fn restore(&mut self, fragments: Option<u32>, blade_claimed: Option<bool>) {
        self.honor_fragments = fragments.unwrap_or(0).min(MATERIAL_CAP);
        self.blade_claimed = blade_claimed.unwrap_or(false);
        self.pending_reward = false;
    }

    pub fn status_summary(&self) -> String {
        if self.pending_reward {
            return DUEL_WIN_INV_FULL_PULSE.to_string();
        }
        if !self.status_line.is_empty() {
            return self.status_line.clone();
        }
        let blade_note = if self.blade_claimed {
            format!("Unique blade claimed: {REWARD_ITEM}")
        } else {
            format!("First victory grants: {REWARD_ITEM}")
        };
        if self.honor_fragments > 0 {
            format!("{blade_note} | {HONOR_FRAGMENT_NAME}s: {}", self.honor_fragments)
        } else {
            blade_note
        }
    }
}

/// True when the player is in Depths, an honor duel is active, the Champion stands,
/// and the player is within DUEL_REACH of CHAMPION_SPOT.
pub fn bladehold_in_reach(place: PlaceId, state: &BladeholdState, x: f32, z: f32) -> bool {
    place == PlaceId::Depths
        && state.champion_alive()
        && Vec2::new(x, z).distance(Vec2::from_array(CHAMPION_SPOT)) <= DUEL_REACH
}

/// True while the Champion is telegraphing a cleave and the player stands in duel reach.
pub fn cleave_telling(place: PlaceId, state: &BladeholdState, x: f32, z: f32) -> bool {
    bladehold_in_reach(place, state, x, z)
        && state.cleave_timer >= CLEAVE_SECS - CLEAVE_TELL_SECS
}

/// Resolve honor duel victory: grants Korrath Oathbreaker Blade once (with Inventory full
/// protection and no double-claim) and increments Korrath Honor Fragments up to MATERIAL_CAP.
pub fn resolve_duel_victory(
    state: &mut BladeholdState,
    crafted: Option<&mut CraftedGear>,
    finds: Option<&FoundFinds>,
    plus: Option<&LootPlusState>,
) -> DuelReward {
    state.duel_active = false;
    state.champion_taken = 0;
    state.cleave_timer = 0.0;

    let already_owned = state.blade_claimed
        || crafted.as_deref().is_some_and(|g| g.count(REWARD_ITEM) > 0);
    if already_owned {
        state.blade_claimed = true;
    }

    if !already_owned {
        let has_room = crafted
            .as_deref()
            .is_some_and(|gear| !gear_inventory_full(finds, Some(gear), plus));
        if !has_room {
            // Keep the whole victory pending: no win counted and no fragment granted twice later.
            state.pending_reward = true;
            state.status_line = DUEL_WIN_INV_FULL_PULSE.to_string();
            return DuelReward::InventoryFull;
        }
    }
    state.pending_reward = false;
    state.wins = state.wins.saturating_add(1);

    let mut fragment_added = false;
    if state.honor_fragments < MATERIAL_CAP {
        state.honor_fragments += 1;
        fragment_added = true;
    }

    let reward = if !already_owned {
        match crafted {
            Some(gear) if !gear_inventory_full(finds, Some(gear), plus) => {
                gear.add(REWARD_ITEM);
                state.blade_claimed = true;
                DuelReward::UniqueAndFragment
            }
            _ => DuelReward::InventoryFull,
        }
    } else if fragment_added {
        DuelReward::FragmentOnly
    } else {
        DuelReward::FragmentCap
    };

    state.status_line = reward.pulse_line().to_string();
    reward
}

/// Ground telegraph dot positions around CHAMPION_SPOT.
pub fn duel_tell_ring(home: [f32; 2]) -> [Vec3; LUNGE_TELL_DOTS] {
    // RING-DOTS-1: keep each dot, including its radius, inside the square ring inset.
    let limit = RING_HALF - 0.16 - LUNGE_TELL_DOT_RADIUS * 1.6;
    std::array::from_fn(|i| {
        let a = std::f32::consts::TAU * i as f32 / LUNGE_TELL_DOTS as f32;
        Vec3::new(
            home[0] + (DUEL_REACH * a.cos()).clamp(-limit, limit),
            // Ring mat top is KEEP_TOP_Y + 0.03; lift dots above it so the inset ring stays visible.
            KEEP_TOP_Y + 0.045,
            home[1] + (DUEL_REACH * a.sin()).clamp(-limit, limit),
        )
    })
}

pub struct BladeholdPlugin;

impl Plugin for BladeholdPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BladeholdState>()
            .init_resource::<BladeholdGoldWear>()
            .add_systems(
                Update,
                (
                    sync_bladehold_keep,
                    bladehold_read_overlays,
                    bladehold_warden_interact,
                    bladehold_card_action,
                    bladehold_warden_ui,
                )
                    .chain()
                    .after(crate::input::InputMapSet)
                    .after(crate::human_inventory::toggle_satchel)
                    .after(crate::rbe_allocate_choice::toggle_allocate_panel)
                    .after(crate::human_soft_panels::toggle_soft_panels)
                    .before(combat_fire),
            )
            .add_systems(Update, bladehold_pending_reward.after(bladehold_duel_tick))
            .add_systems(Update, bladehold_duel_tick.after(combat_fire))
            .add_systems(Update, bladehold_champion_flash.after(bladehold_duel_tick))
            .add_systems(Update, bladehold_apply_gold_wear.after(sync_bladehold_keep));
    }
}

fn col(rgb: [f32; 3]) -> Color {
    Color::srgb(rgb[0], rgb[1], rgb[2])
}

/// A small cool fill in the material's own colour keeps Bladehold's neutral surfaces from
/// picking up the warm Depths light. Bladehold-local; global lighting is unchanged.
fn cool(rgb: [f32; 3], k: f32) -> LinearRgba {
    LinearRgba::from(col(rgb)) * k
}

/// A dim emissive lift is only one additive term of the rendered colour.
/// Judge a subtle gold lift together with its base colour; the base itself must pass unchanged.
#[cfg(test)]
fn bladehold_emission_check_color(m: &StandardMaterial) -> Color {
    let base = LinearRgba::from(m.base_color);
    let e = m.emissive;
    let gold = [GOLD_DEEP, GOLD_TARNISHED, GOLD_PALE, ARM_LIGHT]
        .iter()
        .any(|c| m.base_color == col(*c));
    if gold && m.metallic >= 0.85 && e.red <= base.red * 1.20
        && (e.red / base.red - e.green / base.green).abs() < 1e-3
        && (e.red / base.red - e.blue / base.blue).abs() < 1e-3
    {
        return Color::LinearRgba(LinearRgba::new(
            base.red + e.red,
            base.green + e.green,
            base.blue + e.blue,
            1.0,
        ));
    }
    Color::LinearRgba(e)
}

#[derive(Resource, Default)]
struct BladeholdGoldWear {
    shine: Option<Handle<Image>>,
}

/// Procedural worn-metal variation: broad reflected bands, darker tarnished edges,
/// and a little surface wear. No external texture asset is needed.
fn bladehold_wear_images() -> Image {
    use bevy::asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    const N: u32 = 64;
    let mut shine = Vec::with_capacity((N * N * 4) as usize);
    for y in 0..N {
        for x in 0..N {
            let u = (x as f32 + 0.5) / N as f32;
            let v = (y as f32 + 0.5) / N as f32;
            let edge = u.min(1.0 - u).min(v.min(1.0 - v));
            let bevel = (edge / 0.12).clamp(0.0, 1.0);
            let diagonal = u * 0.35 + v * 0.65;
            let band = (-((diagonal - 0.38) / 0.13).powi(2)).exp();
            let secondary = (-((diagonal - 0.78) / 0.08).powi(2)).exp();
            let wear = ((x * 17 + y * 31 + (x * y) % 13) % 23) as f32 / 22.0;
            let lift = ((0.76 + 0.16 * band + 0.08 * secondary) * (0.86 + 0.14 * bevel)
                * (0.94 + 0.06 * wear)).clamp(0.0, 1.0);
            // Reflected bands are slightly paler, like light on aged brass.
            shine.extend_from_slice(&[
                (lift * 255.0).round() as u8,
                (lift * 255.0).round() as u8,
                ((lift + 0.18 * band * lift) * 255.0).round() as u8,
                255,
            ]);
        }
    }
    let make = |data| {
        Image::new(
            Extent3d { width: N, height: N, depth_or_array_layers: 1 },
            TextureDimension::D2,
            data,
            TextureFormat::Rgba8Unorm,
            RenderAssetUsages::RENDER_WORLD,
        )
    };
    make(shine)
}

fn bladehold_apply_gold_wear(
    mut wear: ResMut<BladeholdGoldWear>,
    images: Option<ResMut<Assets<Image>>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    parts: Query<(&Name, &MeshMaterial3d<StandardMaterial>), Added<MeshMaterial3d<StandardMaterial>>>,
) {
    let Some(mut images) = images else { return };
    let gold = [GOLD_DEEP, GOLD_TARNISHED, GOLD_PALE, ARM_LIGHT];
    for (name, handle) in &parts {
        if !name.as_str().starts_with("Bladehold") {
            continue;
        }
        let is_gold = mats.get(&handle.0).is_some_and(|m| {
            m.metallic >= 0.85 && gold.iter().any(|c| m.base_color == col(*c))
        });
        if !is_gold {
            continue;
        }
        if wear.shine.is_none() {
            wear.shine = Some(images.add(bladehold_wear_images()));
        }
        if let Some(mut m) = mats.get_mut(&handle.0) {
            m.emissive_texture = wear.shine.clone();
        }
    }
}

fn part(
    p: &mut ChildSpawnerCommands,
    name: &'static str,
    mesh: Handle<Mesh>,
    mat: Handle<StandardMaterial>,
    tf: Transform,
) {
    p.spawn((Name::new(name), Mesh3d(mesh), MeshMaterial3d(mat), tf));
}

/// Deliver a held first victory, blade and fragment together, once a gear slot is free.
fn bladehold_pending_reward(
    time: Res<Time>,
    mut state: ResMut<BladeholdState>,
    mut crafted: Option<ResMut<CraftedGear>>,
    finds: Option<Res<FoundFinds>>,
    plus: Option<Res<LootPlusState>>,
    mut epi: Option<ResMut<FirstHarvestEpiphany>>,
) {
    if !state.pending_reward || state.duel_active {
        return;
    }
    let Some(gear) = crafted.as_deref_mut() else { return };
    if gear.count(REWARD_ITEM) == 0 && gear_inventory_full(finds.as_deref(), Some(gear), plus.as_deref()) {
        return;
    }
    let reward = resolve_duel_victory(&mut state, Some(gear), finds.as_deref(), plus.as_deref());
    if let Some(epi) = epi.as_mut() {
        set_pulse(epi, reward.pulse_line().to_string(), time.elapsed_secs_f64() + CUE_SECS);
    }
}

#[allow(clippy::too_many_arguments)]
fn sync_bladehold_keep(
    mut cmd: Commands,
    travel: Option<Res<HexTravelState>>,
    keeps: Query<Entity, With<BladeholdKeepRoot>>,
    wardens: Query<Entity, With<DuelWardenNpc>>,
    champions: Query<Entity, With<KorrathChampionNpc>>,
    tells: Query<Entity, With<BladeholdTell>>,
    mut state: ResMut<BladeholdState>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    state.digits_held_frame = state.open;
    let here = travel.as_deref().is_some_and(|t| t.current == PlaceId::Depths);
    if !here {
        for e in keeps.iter().chain(wardens.iter()).chain(champions.iter()).chain(tells.iter()) {
            cmd.entity(e).despawn();
        }
        state.near = false;
        state.open = false;
        state.duel_active = false;
        state.champion_taken = 0;
        state.cleave_timer = 0.0;
        state.hit_flash = 0.0;
        state.hold_e_until_release = false;
        state.opened_frame = false;
        return;
    }

    if keeps.is_empty() {
        spawn_keep(&mut cmd, &mut meshes, &mut mats);
    }
    if wardens.is_empty() {
        spawn_korrath_figure(
            &mut cmd,
            &mut meshes,
            &mut mats,
            WARDEN_SPOT,
            2.45,
            false,
        );
    }
    if champions.is_empty() {
        spawn_korrath_figure(
            &mut cmd,
            &mut meshes,
            &mut mats,
            CHAMPION_SPOT,
            0.0,
            true,
        );
    }
    if tells.is_empty() {
        let dot_mesh = meshes.add(Cylinder::new(LUNGE_TELL_DOT_RADIUS * 1.6, LUNGE_TELL_DOT_HEIGHT));
        let dot_mat = mats.add(StandardMaterial {
            base_color: Color::srgb(0.95, 0.12, 0.32),
            unlit: true,
            ..default()
        });
        for at in duel_tell_ring(CHAMPION_SPOT) {
            cmd.spawn((
                Name::new("VP-BladeholdDuelTell"),
                BladeholdTell,
                Mesh3d(dot_mesh.clone()),
                MeshMaterial3d(dot_mat.clone()),
                Transform::from_translation(at),
                Visibility::Hidden,
            ));
        }
    }
}

fn spawn_keep(
    cmd: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &mut Assets<StandardMaterial>,
) {
    let iron = mats.add(StandardMaterial { base_color: col(GOLD_DEEP), emissive: cool(GOLD_DEEP, 0.90), perceptual_roughness: 0.52, metallic: 0.90, reflectance: 0.60, ..default() });
    let shadow = mats.add(StandardMaterial { base_color: col(PURPLE_SHADOW), emissive: cool(PURPLE_SHADOW, 0.65), perceptual_roughness: 0.86, metallic: 0.05, reflectance: 0.25, ..default() });
    let mat = mats.add(StandardMaterial { base_color: col(PURPLE_MAT), emissive: cool(PURPLE_MAT, 0.65), perceptual_roughness: 0.86, metallic: 0.05, reflectance: 0.25, ..default() });
    let slate = mats.add(StandardMaterial { base_color: col(PURPLE_DEEP), emissive: cool(PURPLE_DEEP, 0.65), perceptual_roughness: 0.86, metallic: 0.05, reflectance: 0.25, ..default() });
    let steel = mats.add(StandardMaterial { base_color: col(GOLD_TARNISHED), emissive: cool(GOLD_TARNISHED, 1.15), perceptual_roughness: 0.44, metallic: 0.90, reflectance: 0.60, ..default() });
    let crimson = mats.add(StandardMaterial { base_color: col(CRIMSON_DEEP), emissive: cool(CRIMSON_DEEP, 0.45), perceptual_roughness: 0.70, ..default() });
    let bone = mats.add(StandardMaterial { base_color: col(GOLD_PALE), emissive: cool(GOLD_PALE, 1.15), perceptual_roughness: 0.42, metallic: 0.90, reflectance: 0.60, ..default() });
    let ember = mats.add(StandardMaterial {
        base_color: col(EMBER_RED),
        emissive: LinearRgba::new(1.2, 0.06, 0.12, 1.0),
        perceptual_roughness: 0.6,
        ..default()
    });

    // Stepped bastion deck + rear north parapet.
    let deck_mesh = meshes.add(Cuboid::new(KEEP_HALF[0] * 2.0, KEEP_TOP_Y, KEEP_HALF[1] * 2.0));
    let parapet_mesh = meshes.add(Cuboid::new(KEEP_HALF[0] * 2.0, PARAPET_H, 1.4));
    let plinth_mesh = meshes.add(Cuboid::new(0.70, 0.44, 0.70));
    let blade_stake_mesh = meshes.add(Cuboid::new(0.24, 2.10, 0.12));
    let blade_band_mesh = meshes.add(Cuboid::new(0.28, 0.16, 0.16));
    let blade_notch_mesh = meshes.add(Cuboid::new(0.16, 0.50, 0.10));

    // Framed square honor duel ring: inset mat, 4 iron curbs, 4 bone-white corner oath-pillars.
    let ring_mat_mesh = meshes.add(Cuboid::new(RING_HALF * 2.0, 0.03, RING_HALF * 2.0));
    let curb_x_mesh = meshes.add(Cuboid::new(RING_HALF * 2.0 + 0.24, 0.14, 0.16));
    let curb_z_mesh = meshes.add(Cuboid::new(0.16, 0.14, RING_HALF * 2.0 + 0.24));
    let pillar_mesh = meshes.add(Cuboid::new(0.28, 1.05, 0.28));
    let pillar_cap_mesh = meshes.add(Cuboid::new(0.36, 0.12, 0.36));

    // War banner: iron mast, cross-bar, crimson cloth, bone-white broken-blade emblem.
    let mast_mesh = meshes.add(Cylinder::new(0.06, 3.80));
    let crossbar_mesh = meshes.add(Cuboid::new(1.30, 0.08, 0.08));
    let cloth_mesh = meshes.add(Cuboid::new(1.10, 1.85, 0.05));
    let emblem_mesh = meshes.add(Cuboid::new(0.22, 1.25, 0.07));

    // War forge-pit on the east flank: slate walls, ember coal bed, anvil, crossed blade rack.
    let pit_wall_x = meshes.add(Cuboid::new(1.50, 0.52, 0.18));
    let pit_wall_z = meshes.add(Cuboid::new(0.18, 0.52, 1.30));
    let coal_mesh = meshes.add(Cuboid::new(1.14, 0.22, 0.94));
    let anvil_base = meshes.add(Cuboid::new(0.68, 0.44, 0.44));
    let anvil_top = meshes.add(Cuboid::new(0.92, 0.20, 0.36));

    let d = KEEP_TOP_Y;
    let p_top = PARAPET_TOP_Y;
    let root = cmd
        .spawn((
            Name::new("BladeholdKeep"),
            BladeholdKeepRoot,
            Transform::from_xyz(KEEP_CENTER[0], 0.0, KEEP_CENTER[1]),
            Visibility::Visible,
        ))
        .id();

    cmd.entity(root).with_children(|p| {
        // 1. Main iron-slate bastion deck, flush with y = 0.
        part(p, "BladeholdDeck", deck_mesh, slate.clone(), Transform::from_xyz(0.0, d * 0.5, 0.0));
        // 2. Stepped north rear parapet, flush on top of main deck.
        part(p, "BladeholdParapet", parapet_mesh, shadow.clone(), Transform::from_xyz(0.0, d + PARAPET_H * 0.5, -KEEP_HALF[1] + 0.7));

        // 3. Broken-blade palisade along north parapet and east/west flanks (south approach open).
        let north_stakes: [f32; 5] = [-3.4, -1.7, 0.0, 1.7, 3.4];
        for (i, x) in north_stakes.into_iter().enumerate() {
            let z = -KEEP_HALF[1] + 0.45;
            part(p, "BladeholdPlinth", plinth_mesh.clone(), shadow.clone(), Transform::from_xyz(x, p_top + 0.22, z));
            let tilt = if i % 2 == 0 { 0.14 } else { -0.12 };
            part(
                p,
                "BladeholdPalisadeBlade",
                blade_stake_mesh.clone(),
                steel.clone(),
                Transform::from_xyz(x, p_top + 0.44 + 1.00, z).with_rotation(Quat::from_rotation_z(tilt)),
            );
            part(
                p,
                "BladeholdPalisadeBand",
                blade_band_mesh.clone(),
                crimson.clone(),
                Transform::from_xyz(x, p_top + 0.44 + 0.55, z),
            );
            part(
                p,
                "BladeholdPalisadeTip",
                blade_notch_mesh.clone(),
                iron.clone(),
                Transform::from_xyz(x - tilt * 0.95, p_top + 0.44 + 2.02, z).with_rotation(Quat::from_rotation_z(tilt)),
            );
        }
        // West and east broken-blade palisade flanks.
        for side in [-1.0_f32, 1.0] {
            let x = side * (KEEP_HALF[0] - 0.45);
            for z in [-2.3_f32, 0.4, 2.4] {
                part(p, "BladeholdFlankPlinth", plinth_mesh.clone(), shadow.clone(), Transform::from_xyz(x, d + 0.22, z));
                part(
                    p,
                    "BladeholdFlankBlade",
                    blade_stake_mesh.clone(),
                    steel.clone(),
                    Transform::from_xyz(x, d + 0.44 + 1.00, z).with_rotation(Quat::from_rotation_z(-side * 0.12)),
                );
                part(
                    p,
                    "BladeholdFlankBand",
                    blade_band_mesh.clone(),
                    crimson.clone(),
                    Transform::from_xyz(x, d + 0.44 + 0.55, z),
                );
            }
        }

        // 4. Framed square honor duel ring at local (0.0, 0.2) = world CHAMPION_SPOT.
        let rz = 0.2_f32;
        part(p, "BladeholdDuelRingMat", ring_mat_mesh, mat, Transform::from_xyz(0.0, d + 0.015, rz));
        for sz in [-1.0_f32, 1.0] {
            part(p, "BladeholdRingCurbX", curb_x_mesh.clone(), iron.clone(), Transform::from_xyz(0.0, d + 0.07, rz + sz * RING_HALF));
        }
        for sx in [-1.0_f32, 1.0] {
            part(p, "BladeholdRingCurbZ", curb_z_mesh.clone(), iron.clone(), Transform::from_xyz(sx * RING_HALF, d + 0.07, rz));
        }
        for sx in [-1.0_f32, 1.0] {
            for sz in [-1.0_f32, 1.0] {
                let px = sx * RING_HALF;
                let pz = rz + sz * RING_HALF;
                part(p, "BladeholdOathPillar", pillar_mesh.clone(), bone.clone(), Transform::from_xyz(px, d + 0.525, pz));
                part(p, "BladeholdOathCap", pillar_cap_mesh.clone(), crimson.clone(), Transform::from_xyz(px, d + 1.05 + 0.06, pz));
            }
        }

        // 5. War banner on the north-west parapet.
        let bx = -2.85_f32;
        let bz = -KEEP_HALF[1] + 0.95;
        part(p, "BladeholdBannerMast", mast_mesh, iron.clone(), Transform::from_xyz(bx, p_top + 1.90, bz));
        part(p, "BladeholdBannerBar", crossbar_mesh, steel.clone(), Transform::from_xyz(bx, p_top + 3.55, bz + 0.14));
        part(p, "BladeholdBannerCloth", cloth_mesh, crimson.clone(), Transform::from_xyz(bx, p_top + 2.60, bz + 0.14));
        part(p, "BladeholdBannerEmblem", emblem_mesh, bone.clone(), Transform::from_xyz(bx, p_top + 2.62, bz + 0.18));

        // 6. War forge-pit on the east flank, clear of flank palisade plinths.
        let fx = 2.45_f32;
        let fz = -1.05_f32;
        for sz in [-0.56_f32, 0.56] {
            part(p, "BladeholdForgeWallX", pit_wall_x.clone(), slate.clone(), Transform::from_xyz(fx, d + 0.26, fz + sz));
        }
        for sx in [-0.66_f32, 0.66] {
            part(p, "BladeholdForgeWallZ", pit_wall_z.clone(), slate.clone(), Transform::from_xyz(fx + sx, d + 0.26, fz));
        }
        part(p, "BladeholdForgeCoals", coal_mesh, ember, Transform::from_xyz(fx, d + 0.11, fz));
        part(p, "BladeholdAnvilBase", anvil_base, shadow, Transform::from_xyz(fx, d + 0.22, fz + 1.25));
        part(p, "BladeholdAnvilTop", anvil_top, steel, Transform::from_xyz(fx, d + 0.44 + 0.10, fz + 1.25));
        p.spawn((
            Name::new("BladeholdForgeLight"),
            PointLight {
                color: Color::srgb(0.92, 0.14, 0.24),
                intensity: 2_500.0,
                range: 3.5,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(fx, d + 1.10, fz),
        ));
        // Bladehold-local warm fill keeps tarnished gold reading as gold under the Depths light.
        p.spawn((
            Name::new("BladeholdWarmFillLight"),
            PointLight {
                color: Color::srgb(1.0, 0.98, 0.89),
                intensity: 180_000.0,
                range: 14.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(0.0, d + 4.0, 0.5),
        ));
        // Low front light picks out highlights on the south-facing gold trim and armour.
        p.spawn((
            Name::new("BladeholdWarmFillLight"),
            PointLight {
                color: Color::srgb(1.0, 0.98, 0.89),
                intensity: 150_000.0,
                radius: 0.5,
                range: 12.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(-1.5, d + 2.6, 4.6),
        ));
    });
}

/// Spawn a tall four-armed Korrath warrior figure (either Duel Warden or Korrath Champion).
/// Seated flush on KEEP_TOP_Y, strictly non-brown and ART_BIBLE-compliant.
fn spawn_korrath_figure(
    cmd: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &mut Assets<StandardMaterial>,
    spot: [f32; 2],
    yaw: f32,
    is_champion: bool,
) {
    let armour = mats.add(StandardMaterial { base_color: col(GOLD_TARNISHED), emissive: cool(GOLD_TARNISHED, 1.15), perceptual_roughness: 0.48, metallic: 0.90, reflectance: 0.60, ..default() });
    let plate = mats.add(StandardMaterial { base_color: col(PURPLE_SHADOW), emissive: cool(PURPLE_SHADOW, 0.65), perceptual_roughness: 0.86, metallic: 0.05, reflectance: 0.25, ..default() });
    let crimson = mats.add(StandardMaterial { base_color: col(CRIMSON_DEEP), emissive: cool(CRIMSON_DEEP, 0.45), perceptual_roughness: 0.60, ..default() });
    let bone = mats.add(StandardMaterial { base_color: col(GOLD_PALE), emissive: cool(GOLD_PALE, 1.15), perceptual_roughness: 0.42, metallic: 0.90, reflectance: 0.60, ..default() });
    let steel = mats.add(StandardMaterial { base_color: col(GOLD_TARNISHED), emissive: cool(GOLD_TARNISHED, 1.15), perceptual_roughness: 0.44, metallic: 0.90, reflectance: 0.60, ..default() });
    let accent = mats.add(StandardMaterial { base_color: col(PURPLE_TRIM), emissive: cool(PURPLE_TRIM, 0.10), perceptual_roughness: 0.72, metallic: 0.05, reflectance: 0.30, ..default() });
    let arm_light = mats.add(StandardMaterial { base_color: col(ARM_LIGHT), emissive: cool(ARM_LIGHT, 1.15), perceptual_roughness: 0.40, metallic: 0.90, reflectance: 0.60, ..default() });

    let scale = if is_champion { 1.12 } else { 1.04 };
    let boot = meshes.add(Cuboid::new(0.20, 0.34, 0.28));
    let leg = meshes.add(Cuboid::new(0.20, 0.52, 0.22));
    let torso = meshes.add(Cuboid::new(0.68, 0.78, 0.42));
    let pauldron = meshes.add(Cuboid::new(0.28, 0.24, 0.36));
    let arm_upper = meshes.add(Cuboid::new(0.20, 0.72, 0.20));
    let arm_lower = meshes.add(Cuboid::new(0.18, 0.62, 0.18));
    let head = meshes.add(Cuboid::new(0.32, 0.34, 0.32));
    let crest = meshes.add(Cuboid::new(0.10, 0.26, 0.42));
    let weapon = meshes.add(Cuboid::new(0.10, if is_champion { 0.70 } else { 1.35 }, 0.16));

    let root = if is_champion {
        cmd.spawn((
            Name::new(CHAMPION_NAME),
            KorrathChampionNpc,
            Transform::from_xyz(spot[0], KEEP_TOP_Y, spot[1])
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(scale)),
            Visibility::Visible,
        ))
        .id()
    } else {
        cmd.spawn((
            Name::new(WARDEN_ROLE),
            DuelWardenNpc,
            Transform::from_xyz(spot[0], KEEP_TOP_Y, spot[1])
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(scale)),
            Visibility::Visible,
        ))
        .id()
    };

    // The Champion wears a tarnished-gold helm; the Duel Warden keeps a pale gold face.
    let champion_helm = armour.clone();
    cmd.entity(root).with_children(|p| {
        for side in [-1.0_f32, 1.0] {
            part(p, "BladeholdKorrathBoot", boot.clone(), plate.clone(), Transform::from_xyz(side * 0.19, 0.17, 0.0));
            part(p, "BladeholdKorrathLeg", leg.clone(), plate.clone(), Transform::from_xyz(side * 0.19, 0.60, 0.0));
            part(p, "BladeholdKorrathPauldron", pauldron.clone(), crimson.clone(), Transform::from_xyz(side * 0.46, 1.44, 0.0));
            // Four-armed Korrath canon silhouette (ENSLAVED_MINION_SPECIES.md section 2.2).
            // Upper pair reaches up and out; lower pair reaches out and down, with a clear gap.
            part(p, "BladeholdKorrathUpperArm", arm_upper.clone(), arm_light.clone(),
                Transform::from_xyz(side * 0.60, 1.65, 0.02).with_rotation(Quat::from_rotation_z(-side * 0.85)));
            part(p, "BladeholdKorrathLowerArm", arm_lower.clone(), steel.clone(),
                Transform::from_xyz(side * 0.60, 1.00, 0.08).with_rotation(Quat::from_rotation_z(side * 0.95)));
        }
        if is_champion {
            p.spawn((
                Name::new("BladeholdChampionTorso"),
                ChampionBodyMesh,
                Mesh3d(torso),
                MeshMaterial3d(armour.clone()),
                Transform::from_xyz(0.0, 1.24, 0.0),
            ));
            // Twin broken-blade cleavers held by the Champion's upper arms, clear of the lower pair.
            for side in [-1.0_f32, 1.0] {
                part(p, "BladeholdChampionBlade", weapon.clone(), bone.clone(), Transform::from_xyz(side * 0.98, 2.10, 0.02).with_rotation(Quat::from_rotation_z(-side * 0.30)));
            }
            part(p, "BladeholdChampionCrest", crest, crimson.clone(), Transform::from_xyz(0.0, 1.94, 0.0));
            // Deep-red waist sash and chest band contrast with the gunmetal body armour.
            part(p, "BladeholdChampionChestBand", pauldron.clone(), crimson.clone(), Transform::from_xyz(0.0, 1.40, 0.22).with_scale(Vec3::new(2.2, 0.55, 0.15)));
            part(p, "BladeholdChampionSash", pauldron.clone(), crimson, Transform::from_xyz(0.0, 0.94, 0.0).with_scale(Vec3::new(2.5, 0.50, 1.25)));
        } else {
            part(p, "BladeholdWardenTorso", torso, plate.clone(), Transform::from_xyz(0.0, 1.24, 0.0));
            // Duel Warden's grounded broken-blade standard seated flush on the deck.
            part(p, "BladeholdWardenStandard", weapon, steel, Transform::from_xyz(0.56, 0.675, 0.18));
            part(p, "BladeholdWardenCrest", crest, accent, Transform::from_xyz(0.0, 1.94, 0.0));
        }
        let helm = if is_champion { champion_helm } else { bone };
        part(p, "BladeholdKorrathHead", head, helm, Transform::from_xyz(0.0, 1.78, 0.0));
    });
}

#[derive(SystemParam)]
struct BladeholdOverlays<'w> {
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
    extra: BladeholdOtherOverlays<'w>,
}

#[derive(SystemParam)]
struct BladeholdOtherOverlays<'w> {
    droid: Option<Res<'w, crate::worker_droid::WorkerDroidState>>,
    lattice: Option<Res<'w, crate::foundation_lattice::FoundationLattice>>,
    war: Option<Res<'w, crate::war_week::WarYard>>,
    liaison: Option<Res<'w, crate::hub_liaisons::HubLiaisonState>>,
    keeper: Option<Res<'w, crate::unbound_camp::CampKeeperState>>,
    persona: Option<Res<'w, crate::title_screen::PersonaCreatorState>>,
}

impl BladeholdOverlays<'_> {
    fn any_open(&self) -> bool {
        use crate::ui_modal_esc::{Modal, MODALS};
        let digit_panel = !crate::combat_core::skill_gate_allows(
            self.allocate.as_deref().is_some_and(|a| a.panel_open),
            self.voice.as_deref().is_some_and(|v| v.sash_open),
            self.ledger.as_deref().is_some_and(|l| l.sash_open),
            self.modals.is_open(Modal::Inventory),
            self.soft.as_deref().is_some_and(|p| p.realm_open),
        );
        let BladeholdOtherOverlays { droid, lattice, war, liaison, keeper, persona } = &self.extra;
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

#[allow(clippy::too_many_arguments)]
fn bladehold_warden_interact(
    travel: Option<Res<HexTravelState>>,
    presence: Option<Res<SoftPresence>>,
    input: Option<Res<PlayerInput>>,
    mut keys: Option<ResMut<ButtonInput<KeyCode>>>,
    map: Option<Res<crate::map_minimap::MapState>>,
    mut epi: Option<ResMut<FirstHarvestEpiphany>>,
    mut state: ResMut<BladeholdState>,
    wardens: Query<(), With<DuelWardenNpc>>,
    close_clicks: Query<Has<Pressed>, With<WardenCloseBtn>>,
    mut was_close_pressed: Local<bool>,
) {
    let blocked = state.overlay_blocked;
    let close_now = close_clicks.iter().any(|p| p);
    let close_clicked = close_now && !*was_close_pressed;
    *was_close_pressed = close_now;

    let here = travel.as_deref().is_some_and(|t| t.current == PlaceId::Depths)
        && !wardens.is_empty();
    let dist = presence
        .as_deref()
        .map(|p| Vec2::new(p.position.x, p.position.z).distance(Vec2::from_array(WARDEN_SPOT)))
        .unwrap_or(f32::INFINITY);

    state.near = here && dist <= TALK_REACH;
    if !here || dist > TALK_LEAVE {
        state.open = false;
        state.hold_e_until_release = false;
        state.opened_frame = false;
        return;
    }

    let map_open = map.as_deref().is_some_and(|m| m.world_open);
    let esc = keys.as_deref().is_some_and(|k| k.just_pressed(KeyCode::Escape));
    let pressed = input.as_deref().is_some_and(|i| i.interact)
        || keys.as_deref().is_some_and(|k| k.just_pressed(KeyCode::KeyE));
    let held = input.as_deref().is_some_and(|i| i.interact_held || i.interact)
        || keys.as_deref().is_some_and(|k| k.pressed(KeyCode::KeyE));

    if state.open {
        let leave = map_open || close_clicked || (esc && !state.opened_frame)
            || (pressed && !state.opened_frame && !state.hold_e_until_release);
        if leave {
            state.open = false;
            state.hold_e_until_release = held;
            if esc {
                if let Some(k) = keys.as_deref_mut() {
                    k.clear_just_pressed(KeyCode::Escape);
                }
            }
        }
    } else if pressed && state.near && !map_open && !state.hold_e_until_release {
        if blocked {
            // Releasing an overlay must not turn the same held E into a new interaction.
            state.hold_e_until_release = true;
        } else {
            state.open = true;
            state.opened_frame = true;
            state.hold_e_until_release = true;
        }
    }
    if state.open {
        state.digits_held_frame = true;
    }
    if state.opened_frame && state.open && !pressed {
        state.opened_frame = false;
    }
    if !held {
        state.hold_e_until_release = false;
    }
    if state.open || state.hold_e_until_release {
        if let Some(epi) = epi.as_deref_mut() {
            epi.hunt_claims_e = true;
        }
    }
}

/// Key 1 or the card button begins (or yields) an honor duel while the card is the active top panel.
fn bladehold_read_overlays(overlays: BladeholdOverlays, mut state: ResMut<BladeholdState>) {
    let blocked = overlays.any_open();
    if state.overlay_blocked != blocked {
        state.overlay_blocked = blocked;
    }
}

fn bladehold_card_action(
    time: Res<Time>,
    mut state: ResMut<BladeholdState>,
    mut keys: Option<ResMut<ButtonInput<KeyCode>>>,
    overlays: BladeholdOverlays,
    mut epi: Option<ResMut<FirstHarvestEpiphany>>,
    action_clicks: Query<Has<Pressed>, With<WardenActionBtn>>,
    mut was_pressed: Local<bool>,
) {
    let now_pressed = action_clicks.iter().any(|p| p);
    let mut trigger = now_pressed && !*was_pressed;
    *was_pressed = now_pressed;

    if state.open {
        state.digits_held_frame = true;
    }
    if !state.open || overlays.any_open() {
        return;
    }
    if let Some(k) = keys.as_deref_mut() {
        if k.just_pressed(KeyCode::Digit1) || k.just_pressed(KeyCode::Numpad1) {
            trigger = true;
            k.clear_just_pressed(KeyCode::Digit1);
            k.clear_just_pressed(KeyCode::Numpad1);
        }
    }
    if !trigger {
        return;
    }
    let now = time.elapsed_secs_f64();
    if state.duel_active {
        state.duel_active = false;
        state.champion_taken = 0;
        state.cleave_timer = 0.0;
        state.status_line = DUEL_YIELDED_PULSE.to_string();
        state.open = false;
        if let Some(epi) = epi.as_mut() {
            set_pulse(epi, DUEL_YIELDED_PULSE.to_string(), now + CUE_SECS);
        }
    } else if state.pending_reward {
        if let Some(epi) = epi.as_mut() {
            set_pulse(epi, DUEL_WIN_INV_FULL_PULSE.to_string(), now + CUE_SECS);
        }
    } else {
        state.duel_active = true;
        state.champion_taken = 0;
        state.cleave_timer = 0.0;
        state.status_line = WARDEN_ACTIVE_LINE.to_string();
        state.open = false;
        if let Some(epi) = epi.as_mut() {
            set_pulse(epi, DUEL_STARTED_PULSE.to_string(), now + CUE_SECS);
        }
    }
}

/// An honor duel is not to the death: the Champion spares the player, who recovers at Bladehold.
/// A loss gives no reward and keeps everything already earned.
fn lose_duel(state: &mut BladeholdState, combat: &mut CombatState) {
    state.reset_duel();
    state.open = false;
    state.status_line = DUEL_LOST_PULSE.to_string();
    combat.player_taken = 0;
    combat.plate_secs = 0.0;
    combat.plate_armed = false;
    combat.wall_secs = 0.0;
    combat.wall_armed = false;
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn bladehold_duel_tick(
    time: Res<Time>,
    mut last_strikes: Local<u32>,
    mut was_telling: Local<bool>,
    (door, travel, presence): (
        Option<Res<LaunchDoor>>,
        Option<Res<HexTravelState>>,
        Option<Res<SoftPresence>>,
    ),
    mut combat: ResMut<CombatState>,
    mut state: ResMut<BladeholdState>,
    mut epi: Option<ResMut<FirstHarvestEpiphany>>,
    mut dots: Query<&mut Visibility, With<BladeholdTell>>,
    (mut cmd, assets, diff, mute): (
        Commands,
        Option<Res<AssetServer>>,
        Option<Res<AreaDifficulty>>,
        Option<Res<crate::local_settings::MasterMuteGain>>,
    ),
    (finds, mut crafted, loot_plus): (
        Option<Res<FoundFinds>>,
        Option<ResMut<CraftedGear>>,
        Option<Res<LootPlusState>>,
    ),
    mut hero_turn: Query<&mut Transform, With<crate::human_presence::HumanPresence>>,
    (mut rumble, pads, mut pool): (
        Option<MessageWriter<bevy::input::gamepad::GamepadRumbleRequest>>,
        Query<Entity, With<Gamepad>>,
        Option<ResMut<crate::harvest_feel::SoftRbePool>>,
    ),
) {
    let place = travel.as_deref().map(|t| t.current);
    let in_depths = place == Some(PlaceId::Depths)
        && door.as_deref().copied() == Some(LaunchDoor::InYard);
    let at = presence.as_deref().map(|p| p.position);

    // Sync strike baseline whenever no duel is active so stale strikes never fire on duel start.
    if !in_depths || !state.duel_active {
        *last_strikes = combat.strikes;
        *was_telling = false;
        for mut v in &mut dots {
            _ = v.set_if_neq(Visibility::Hidden);
        }
        return;
    }

    // Another foe may have defeated the player since the previous duel tick.
    if combat.player_taken >= crate::combat_core::HEALTH {
        lose_duel(&mut state, &mut combat);
        *last_strikes = combat.strikes;
        *was_telling = false;
        for mut v in &mut dots {
            _ = v.set_if_neq(Visibility::Hidden);
        }
        if let Some(epi) = epi.as_mut() {
            set_pulse(epi, DUEL_LOST_PULSE.to_string(), time.elapsed_secs_f64() + CUE_SECS);
        }
        return;
    }

    // Abandon duel cleanly if the player leaves the keep area.
    if let Some(p) = at {
        let dist = Vec2::new(p.x, p.z).distance(Vec2::from_array(CHAMPION_SPOT));
        if dist > DUEL_ABANDON_DIST {
            state.duel_active = false;
            state.champion_taken = 0;
            state.cleave_timer = 0.0;
            *last_strikes = combat.strikes;
            *was_telling = false;
            for mut v in &mut dots {
                _ = v.set_if_neq(Visibility::Hidden);
            }
            return;
        }
    }

    let tier = place
        .zip(diff.as_deref())
        .map_or(DifficultyTier::Sheltered, |(pl, d)| d.tier(pl));
    let gate = combat
        .strike_terms
        .is_none_or(|t| strike_gates(t.0, t.1, t.2, t.3));
    let reach = gate
        && place
            .zip(at)
            .is_some_and(|(pl, p)| bladehold_in_reach(pl, &state, p.x, p.z));
    let now = time.elapsed_secs_f64();

    // Player strikes via existing combat_fire -> CombatState::strikes path.
    if combat.strikes != *last_strikes {
        *last_strikes = combat.strikes;
        if gate && reach && state.champion_alive() {
            let bonus = crate::gear_power::active_strike_bonus_with_plus(
                finds.as_deref(),
                crafted.as_deref(),
                loot_plus.as_deref(),
            );
            let dmg = HIT.saturating_add(bonus);
            state.champion_taken = state.champion_taken.saturating_add(dmg).min(CHAMPION_HEALTH);
            state.hit_flash = 1.0;

            if let Some(p) = at {
                let to = Vec2::new(CHAMPION_SPOT[0] - p.x, CHAMPION_SPOT[1] - p.z);
                if to.length_squared() > 1e-4 {
                    let yaw = to.x.atan2(to.y);
                    for mut t in &mut hero_turn {
                        t.rotation = Quat::from_rotation_y(yaw);
                    }
                }
            }
            let down_preview = state.champion_taken >= CHAMPION_HEALTH;
            if let Some(p) = pool.as_mut() {
                p.kick = p.kick.max(crate::combat_core::hit_kick(down_preview));
            }
            if let Some(r) = rumble.as_mut() {
                for pad in &pads {
                    r.write(bevy::input::gamepad::GamepadRumbleRequest::Add {
                        duration: std::time::Duration::from_millis(70),
                        intensity: bevy::input::gamepad::GamepadRumbleIntensity::weak_motor(0.35),
                        gamepad: pad,
                    });
                }
            }

            let down = state.champion_taken >= CHAMPION_HEALTH;
            play_hit(&mut cmd, assets.as_deref(), mute.as_deref(), !down);
            play_defeat(&mut cmd, assets.as_deref(), mute.as_deref(), down);
            if down {
                let reward = resolve_duel_victory(
                    &mut state,
                    crafted.as_deref_mut(),
                    finds.as_deref(),
                    loot_plus.as_deref(),
                );
                if let Some(epi) = epi.as_mut() {
                    set_pulse(epi, reward.pulse_line().to_string(), now + CUE_SECS);
                }
                *was_telling = false;
                for mut v in &mut dots {
                    _ = v.set_if_neq(Visibility::Hidden);
                }
                return;
            }
        }
    }

    // Korrath Champion telegraphed cleave cycle.
    let dt = time.delta_secs();
    let telling = if reach {
        state.cleave_timer += dt;
        let tell_start = CLEAVE_SECS - CLEAVE_TELL_SECS;
        if state.cleave_timer >= CLEAVE_SECS {
            state.cleave_timer -= CLEAVE_SECS;
            let grounded = presence.as_deref().is_none_or(|p| p.grounded);
            let blocked = crate::combat_core::wall_blocks(&combat, at);
            if ground_shot_connects(grounded) && !blocked {
                let raw = enemy_hit(tier, CHAMPION_HIT).min(CHAMPION_HIT_CAP);
                let hit = if combat.plate_secs > 0.0 { crate::combat_core::plate_hit(raw) } else { raw };
                let before = combat.player_taken;
                combat.player_taken = combat.player_taken.saturating_add(hit).min(crate::combat_core::HEALTH);
                if combat.player_taken >= crate::combat_core::HEALTH {
                    lose_duel(&mut state, &mut combat);
                    *last_strikes = combat.strikes;
                    *was_telling = false;
                    for mut v in &mut dots {
                        _ = v.set_if_neq(Visibility::Hidden);
                    }
                    if let Some(epi) = epi.as_mut() {
                        set_pulse(epi, DUEL_LOST_PULSE.to_string(), now + CUE_SECS);
                    }
                    return;
                }
                if hurt_edge(before, combat.player_taken) {
                    combat.hurt = combat.hurt.wrapping_add(1);
                    play_hurt(&mut cmd, assets.as_deref(), mute.as_deref());
                    if let Some(epi) = epi.as_mut() {
                        if let Some(line) = hurt_pulse(tier, &epi.pulse_line, epi.pulse_until, now, combat.player_taken) {
                            set_pulse(epi, line, now + CUE_SECS);
                        }
                    }
                }
            }
            false
        } else {
            state.cleave_timer >= tell_start
        }
    } else {
        state.cleave_timer = 0.0;
        false
    };

    if tell_arm(&mut was_telling, reach, telling) {
        play_tell(&mut cmd, assets.as_deref(), mute.as_deref());
        if let Some(epi) = epi.as_mut() {
            let line = cue_line(tier, DUEL_TELL_TEXT.to_string(), CHAMPION_HEALTH.saturating_sub(state.champion_taken), CHAMPION_HEALTH);
            set_pulse(epi, line, now + CUE_SECS);
        }
    }

    let dot_vis = if telling && !hides_cues(tier) {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    for mut v in &mut dots {
        _ = v.set_if_neq(dot_vis);
    }
}

fn bladehold_champion_flash(
    time: Res<Time>,
    mut state: ResMut<BladeholdState>,
    mut body: Query<(&MeshMaterial3d<StandardMaterial>, &mut Transform), With<ChampionBodyMesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    if state.hit_flash > 0.0 {
        state.hit_flash = (state.hit_flash - time.delta_secs() * 5.0).max(0.0);
    }
    // flash_strength reads elapsed seconds since the hit (0 = full flash). hit_flash here is
    // the remaining fraction, so zero remaining means no flash and the armour keeps its colour.
    let f = if state.hit_flash > 0.0 {
        flash_strength((1.0 - state.hit_flash.min(1.0)) * crate::combat_core::FLASH_SECS)
    } else {
        0.0
    };
    let s = hit_pulse_scale(f);
    let base = col(GOLD_TARNISHED).to_srgba();
    let flash = col(CHAMPION_FLASH).to_srgba();
    let blended = Color::srgb(
        base.red + (flash.red - base.red) * f,
        base.green + (flash.green - base.green) * f,
        base.blue + (flash.blue - base.blue) * f,
    );
    for (mat_h, mut tf) in &mut body {
        if let Some(mut m) = mats.get_mut(&mat_h.0) {
            m.base_color = blended;
        }
        tf.scale = Vec3::splat(s);
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn bladehold_warden_ui(
    mut cmd: Commands,
    state: Res<BladeholdState>,
    cams: Query<Entity, With<LivedUiCamera>>,
    prompt_roots: Query<Entity, With<WardenPromptRoot>>,
    mut prompt_texts: Query<&mut Text, With<WardenPromptText>>,
    cards: Query<Entity, With<WardenCardRoot>>,
    mut status_texts: Query<
        &mut Text,
        (
            With<WardenStatusText>,
            Without<WardenPromptText>,
            Without<WardenActionBtnText>,
        ),
    >,
    mut action_texts: Query<
        &mut Text,
        (
            With<WardenActionBtnText>,
            Without<WardenPromptText>,
            Without<WardenStatusText>,
        ),
    >,
) {
    let Ok(cam) = cams.single() else { return };
    let crimson_hi = col(UI_PROMPT_TEXT);

    let want_prompt = state.near && !state.open;
    match (want_prompt, prompt_roots.iter().next()) {
        (true, None) => {
            cmd.spawn((
                WardenPromptRoot,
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
                    WardenPromptText,
                    Node {
                        padding: UiRect::axes(Val::Px(12.0), Val::Px(5.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.05, 0.04, 0.06, 0.85)),
                    Text::new(talk_prompt()),
                    TextFont { font_size: FontSize::Px(18.0), ..default() },
                    TextColor(crimson_hi),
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

    let status = state.status_summary();
    let btn_label = if state.duel_active {
        DUEL_YIELD_BTN
    } else {
        DUEL_START_BTN
    };
    match (state.open, cards.iter().next()) {
        (true, None) => spawn_warden_card(&mut cmd, cam, &status, btn_label),
        (true, Some(_)) => {
            for mut t in &mut status_texts {
                if t.0 != status {
                    t.0 = status.clone();
                }
            }
            for mut t in &mut action_texts {
                if t.0 != btn_label {
                    t.0 = btn_label.to_string();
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

fn spawn_warden_card(cmd: &mut Commands, cam: Entity, status: &str, btn_label: &str) {
    let trim = col(UI_CARD_CRIMSON);
    let bone = col(UI_GOLD_TEXT);
    let text_dim = col(UI_DIM_TEXT);
    cmd.spawn((
        WardenCardRoot,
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
                max_width: Val::Px(540.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(7.0),
                padding: UiRect::axes(Val::Px(16.0), Val::Px(12.0)),
                border: UiRect::all(Val::Px(1.5)),
                ..default()
            },
            BackgroundColor(TITLE_PLATE_BG),
            BorderColor::all(trim),
        ))
        .with_children(|c| {
            c.spawn((
                Text::new(CARD_HEADER),
                TextFont { font_size: FontSize::Px(13.0), ..default() },
                TextColor(trim),
            ));
            c.spawn((
                Text::new(WARDEN_ROLE),
                TextFont { font_size: FontSize::Px(19.0), ..default() },
                TextColor(bone),
            ));
            c.spawn((
                Text::new(WARDEN_IDLE_LINE),
                TextFont { font_size: FontSize::Px(15.0), ..default() },
                TextColor(col(UI_BODY_TEXT)),
            ));
            c.spawn((
                Text::new(WARDEN_REDEMPTION_LINE),
                TextFont { font_size: FontSize::Px(14.0), ..default() },
                TextColor(text_dim),
            ));
            c.spawn((
                WardenStatusText,
                Text::new(status),
                TextFont { font_size: FontSize::Px(14.0), ..default() },
                TextColor(col(UI_STATUS_TEXT)),
            ));
            c.spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(10.0),
                    margin: UiRect::top(Val::Px(4.0)),
                    ..default()
                },
            ))
            .with_children(|row| {
                row.spawn((
                    Button,
                    WardenActionBtn,
                    Node {
                        padding: UiRect::axes(Val::Px(12.0), Val::Px(5.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.32, 0.08, 0.11)),
                    BorderColor::all(trim),
                ))
                .with_children(|b| {
                    b.spawn((
                        WardenActionBtnText,
                        Text::new(btn_label),
                        TextFont { font_size: FontSize::Px(15.0), ..default() },
                        TextColor(bone),
                    ));
                });
                row.spawn((
                    Button,
                    WardenCloseBtn,
                    Node {
                        padding: UiRect::axes(Val::Px(12.0), Val::Px(5.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.16, 0.07, 0.26)),
                    BorderColor::all(col(PURPLE_TRIM)),
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new("Close"),
                        TextFont { font_size: FontSize::Px(15.0), ..default() },
                        TextColor(bone),
                    ));
                });
            });
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat_core::CombatState;
    use crate::find_label::WorldMark;
    use crate::forge::CraftedGear;
    use crate::human_inventory::HumanInventory;
    use crate::loot_drops::FoundFinds;
    use crate::loot_plus::LootPlusState;
    use shared::hex_travel::ALL_PLACES;

    fn test_app(place: PlaceId) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Assets::<Mesh>::default())
            .insert_resource(Assets::<StandardMaterial>::default())
            .insert_resource(HexTravelState { current: place, ..default() })
            .insert_resource(SoftPresence::default())
            .insert_resource(PlayerInput::default())
            .insert_resource(ButtonInput::<KeyCode>::default())
            .insert_resource(CombatState::default())
            .insert_resource(CraftedGear::default())
            .insert_resource(FoundFinds::default())
            .insert_resource(LootPlusState::default())
            .insert_resource(FirstHarvestEpiphany::default())
            .insert_resource(LaunchDoor::InYard)
            .add_plugins(BladeholdPlugin);
        app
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

    #[test]
    fn bh1_spawns_only_in_depths_and_cleans_up_on_leave() {
        assert_eq!(ALL_PLACES.len(), 7);
        let mut app = test_app(PlaceId::Sanctuary);
        for p in ALL_PLACES {
            app.world_mut().resource_mut::<HexTravelState>().current = p;
            app.update();
            let keeps = app.world_mut().query::<&BladeholdKeepRoot>().iter(app.world()).count();
            let wardens = app.world_mut().query::<&DuelWardenNpc>().iter(app.world()).count();
            let champs = app.world_mut().query::<&KorrathChampionNpc>().iter(app.world()).count();
            let want = usize::from(p == PlaceId::Depths);
            assert_eq!((keeps, wardens, champs), (want, want, want), "place {p:?}");
        }
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary;
        app.update();
        let remaining = app
            .world_mut()
            .query::<&Name>()
            .iter(app.world())
            .filter(|n| n.as_str().starts_with("Bladehold"))
            .count();
        assert_eq!(remaining, 0, "no Bladehold entity survives leaving Depths");
    }

    #[test]
    fn bh1_placement_clearance_and_contact_are_flush() {
        let center = Vec2::from_array(KEEP_CENTER);
        let warden = Vec2::from_array(WARDEN_SPOT);
        let champ = Vec2::from_array(CHAMPION_SPOT);
        let foot = Vec2::from_array(KEEP_HALF).length();

        // Inside Depths rail with margin.
        let rail = crate::terrain::PLAY_HALF - 1.0;
        for s in [-1.0_f32, 1.0] {
            assert!((KEEP_CENTER[0] + s * KEEP_HALF[0]).abs() < rail);
            assert!((KEEP_CENTER[1] + s * KEEP_HALF[1]).abs() < rail);
        }
        // Outer NE fringe (+x, -z), opposite Unbound Camp at [-16.0, 15.0].
        assert!(center.x > 16.0 && center.y < -16.0);
        assert!(center.distance(Vec2::from_array(crate::unbound_camp::CAMP_CENTER)) > 40.0);

        // Clear of spawn, Peace node, Dominion Commander, Deep Lantern, veins, and Merge 162 caches.
        let landmarks: [(&str, Vec2, f32); 4] = [
            ("spawn", Vec2::new(0.0, 1.1), 6.0),
            ("Peace node", Vec2::ZERO, 6.0),
            ("Dominion Commander", Vec2::from_array(crate::starting_quests::DEPTHS_QUEST_GIVER_SPOT), 6.0),
            ("Deep Lantern", Vec2::new(0.0, -7.4), 6.0),
        ];
        for (name, at, clear) in landmarks {
            assert!(center.distance(at) > foot + clear, "{name} too close");
            assert!(warden.distance(at) > TALK_LEAVE + 3.0, "{name} warden too close");
        }
        for v in crate::depths_landing::VEIN_SPOTS {
            let v = Vec2::from_array(v);
            assert!(center.distance(v) > foot + crate::depths_landing::VEIN_USE_RADIUS + 3.0);
        }
        for c in crate::quest_unbound::CACHE_SPOTS {
            let c = Vec2::from_array(c);
            assert!(center.distance(c) > foot + 3.0, "salvage cache {c} too close to keep");
            assert!(warden.distance(c) > TALK_LEAVE + crate::quest_unbound::CACHE_REACH, "salvage cache {c} too close to warden");
        }

        // Warden and Champion stand on the deck and sit flush on KEEP_TOP_Y.
        assert!((warden.x - center.x).abs() < KEEP_HALF[0] && (warden.y - center.y).abs() < KEEP_HALF[1]);
        assert!((champ.x - center.x).abs() < KEEP_HALF[0] && (champ.y - center.y).abs() < KEEP_HALF[1]);

        let mut app = test_app(PlaceId::Depths);
        app.update();
        let w = app.world_mut();
        let keep_tf = w.query_filtered::<&Transform, With<BladeholdKeepRoot>>().single(w).copied().unwrap();
        let warden_tf = w.query_filtered::<&Transform, With<DuelWardenNpc>>().single(w).copied().unwrap();
        let champ_tf = w.query_filtered::<&Transform, With<KorrathChampionNpc>>().single(w).copied().unwrap();
        assert!((keep_tf.translation.y - 0.0).abs() < 1e-4);
        assert!((warden_tf.translation.y - KEEP_TOP_Y).abs() < 1e-4);
        assert!((champ_tf.translation.y - KEEP_TOP_Y).abs() < 1e-4);

        // Verify deck bottom sits on y = 0, parapet sits on KEEP_TOP_Y, and ring pillars/curbs/forge sit on KEEP_TOP_Y.
        let keep_root = w.query_filtered::<Entity, With<BladeholdKeepRoot>>().single(w).unwrap();
        let mut checked_contact = 0u32;
        for e in descendants(w, keep_root) {
            if let (Some(name), Some(tf)) = (w.get::<Name>(e), w.get::<Transform>(e)) {
                match name.as_str() {
                    "BladeholdDeck" => {
                        assert!((tf.translation.y - KEEP_TOP_Y * 0.5).abs() < 1e-4);
                        checked_contact += 1;
                    }
                    "BladeholdParapet" => {
                        assert!((tf.translation.y - (KEEP_TOP_Y + PARAPET_H * 0.5)).abs() < 1e-4);
                        checked_contact += 1;
                    }
                    "BladeholdOathPillar" => {
                        assert!((tf.translation.y - (KEEP_TOP_Y + 0.525)).abs() < 1e-4);
                        checked_contact += 1;
                    }
                    "BladeholdForgeWallX" | "BladeholdForgeWallZ" => {
                        assert!((tf.translation.y - (KEEP_TOP_Y + 0.26)).abs() < 1e-4);
                        checked_contact += 1;
                    }
                    "BladeholdAnvilBase" => {
                        assert!((tf.translation.y - (KEEP_TOP_Y + 0.22)).abs() < 1e-4);
                        checked_contact += 1;
                    }
                    "BladeholdBannerMast" => {
                        assert!((tf.translation.y - (PARAPET_TOP_Y + 1.90)).abs() < 1e-4);
                        checked_contact += 1;
                    }
                    _ => {}
                }
            }
        }
        assert!(checked_contact >= 12, "only {checked_contact} contact checks ran");
    }

    #[test]
    fn bh1_colours_pass_non_brown_and_rig_rules() {
        for c in PALETTE {
            let color = col(c);
            assert!(!crate::climate_plane::is_brown_beige_family(color), "brown/beige {c:?}");
        }
        let mut app = test_app(PlaceId::Depths);
        app.update();
        let w = app.world_mut();
        let roots: Vec<Entity> = w
            .query_filtered::<Entity, Or<(With<BladeholdKeepRoot>, With<DuelWardenNpc>, With<KorrathChampionNpc>)>>()
            .iter(w)
            .collect();
        assert_eq!(roots.len(), 3);
        let mut checked = 0u32;
        for r in roots {
            for e in descendants(w, r) {
                if let Some(mh) = w.get::<MeshMaterial3d<StandardMaterial>>(e) {
                    let m = w.resource::<Assets<StandardMaterial>>().get(&mh.0).unwrap();
                    for c in [m.base_color, bladehold_emission_check_color(m)] {
                        let s = c.to_srgba();
                        assert!(!crate::climate_plane::is_brown_beige_family(c), "brown/beige {s:?}");
                        assert!(!(s.green > s.red + 0.08 && s.green > s.blue + 0.08), "green/leaf {s:?}");
                        checked += 1;
                    }
                }
                if let Some(light) = w.get::<PointLight>(e) {
                    assert!(!crate::climate_plane::is_brown_beige_family(light.color));
                }
            }
        }
        assert!(checked >= 50, "only {checked} material colours checked");
    }

    #[test]
    fn bh1_canon_gold_and_purple_materials_and_champion_has_four_arms() {
        let mut app = test_app(PlaceId::Depths);
        app.update();
        app.update();
        let w = app.world_mut();
        let champ = w.query_filtered::<Entity, With<KorrathChampionNpc>>().single(w).unwrap();
        let roots: Vec<Entity> = w
            .query_filtered::<Entity, Or<(With<BladeholdKeepRoot>, With<DuelWardenNpc>, With<KorrathChampionNpc>)>>()
            .iter(w)
            .collect();
        let same = |a: Color, c: [f32; 3]| {
            let a = a.to_srgba();
            (a.red - c[0]).abs() < 1e-3 && (a.green - c[1]).abs() < 1e-3 && (a.blue - c[2]).abs() < 1e-3
        };
        let mut pale = 0;
        let mut cool_count = 0;
        for r in roots {
            for e in descendants(w, r) {
                let name = w.get::<Name>(e).map_or("", |n| n.as_str());
                if let Some(light) = w.get::<PointLight>(e) {
                    if name == "BladeholdForgeLight" {
                        assert!(light.intensity <= 2_500.0 && light.range <= 3.5, "forge light too strong");
                    } else {
                        let lc = light.color.to_srgba();
                        assert_eq!(name, "BladeholdWarmFillLight");
                        assert!(lc.red >= lc.blue + 0.10, "fill light must keep gold warm");
                    }
                }
                let Some(mh) = w.get::<MeshMaterial3d<StandardMaterial>>(e) else { continue };
                let m = w.resource::<Assets<StandardMaterial>>().get(&mh.0).unwrap();
                let base = m.base_color.to_srgba();
                assert!(!crate::climate_plane::is_brown_beige_family(m.base_color), "{name}: brown/beige");
                let red_accent = same(m.base_color, CRIMSON_DEEP) || same(m.base_color, EMBER_RED);
                if !red_accent {
                    let gold = same(m.base_color, GOLD_DEEP)
                        || same(m.base_color, GOLD_TARNISHED)
                        || same(m.base_color, GOLD_PALE)
                        || same(m.base_color, ARM_LIGHT);
                    let purple = same(m.base_color, PURPLE_DEEP)
                        || same(m.base_color, PURPLE_SHADOW)
                        || same(m.base_color, PURPLE_MAT)
                        || same(m.base_color, PURPLE_TRIM);
                    assert!(gold || purple, "{name}: not a canon gold or purple {base:?}");
                    if gold {
                        assert!(base.red > base.green && base.green > base.blue, "{name}: gold order {base:?}");
                        assert!(base.red - base.blue >= 0.50, "{name}: gold must clear the brown/beige threshold by 0.05 {base:?}");
                        assert!((0.85..=1.0).contains(&m.metallic), "{name}: tarnished gold must be metallic");
                        assert!((0.40..=0.55).contains(&m.perceptual_roughness), "{name}: gold roughness");
                        assert!(base.red <= 0.78, "{name}: gold base must stay below full brightness");
                        assert!(m.emissive.red <= LinearRgba::from(m.base_color).red * 1.20 + 1e-5, "{name}: gold must not glow flat yellow");
                    } else {
                        assert!(base.blue > base.red && base.blue > base.green, "{name}: purple order {base:?}");
                        assert!(base.blue - base.green >= 0.12 && base.red - base.green >= 0.06, "{name}: purple must stay purple, not grey {base:?}");
                        if matches!(name, "BladeholdDeck" | "BladeholdDuelRingMat" | "BladeholdParapet") {
                            assert!(base.blue <= 0.354 && base.red <= 0.295, "{name}: large purple surfaces must stay dark");
                        }
                    }
                    // Simulate warm Depths light: warm the linear colour and still stay out of brown/beige.
                    let lin = LinearRgba::from(m.base_color);
                    let warmed = Color::LinearRgba(LinearRgba::new(lin.red * 1.35, lin.green * 1.10, lin.blue, 1.0));
                    assert!(!crate::climate_plane::is_brown_beige_family(warmed), "{name}: warm light makes it beige {:?}", warmed);
                    let em = bladehold_emission_check_color(m);
                    assert!(!crate::climate_plane::is_brown_beige_family(em), "{name}: emissive brown/beige");
                    cool_count += 1;
                }
                if matches!(name, "BladeholdPalisadeBlade" | "BladeholdFlankBlade" | "BladeholdOathPillar") {
                    assert!(same(m.base_color, GOLD_TARNISHED) || same(m.base_color, GOLD_PALE), "{name}");
                    pale += 1;
                }
                if name == "BladeholdChampionTorso" || name == "BladeholdChampionLeg" {
                    assert!(same(m.base_color, GOLD_TARNISHED), "{name}: Champion armour must stay tarnished gold at rest");
                }
            }
        }
        assert_eq!(pale, 15, "11 palisade blades and 4 oath-pillars");
        assert!(cool_count >= 50, "only {cool_count} gold or purple materials");

        let torso = descendants(w, champ)
            .into_iter()
            .find(|&e| w.get::<Name>(e).is_some_and(|n| n.as_str() == "BladeholdChampionTorso"))
            .unwrap();
        let tm = w.resource::<Assets<StandardMaterial>>().get(&w.get::<MeshMaterial3d<StandardMaterial>>(torso).unwrap().0).unwrap();
        assert!(same(tm.base_color, GOLD_TARNISHED));

        let arms: Vec<(&str, Transform)> = descendants(w, champ)
            .into_iter()
            .filter_map(|e| {
                let n = w.get::<Name>(e)?.as_str();
                matches!(n, "BladeholdKorrathUpperArm" | "BladeholdKorrathLowerArm")
                    .then(|| (n, *w.get::<Transform>(e).unwrap()))
            })
            .collect();
        assert_eq!(arms.len(), 4, "Korrath are four-armed");
        for side in [-1.0_f32, 1.0] {
            let upper = arms.iter().find(|(n, t)| *n == "BladeholdKorrathUpperArm" && t.translation.x * side > 0.0).unwrap().1;
            let lower = arms.iter().find(|(n, t)| *n == "BladeholdKorrathLowerArm" && t.translation.x * side > 0.0).unwrap().1;
            assert!(upper.translation.y - lower.translation.y >= 0.6, "upper and lower arms are separated");
            assert!(upper.translation.x.abs() > 0.5 && lower.translation.x.abs() > 0.5, "arms stand clear of the torso");
        }
    }

    #[test]
    fn bh1_no_world_mark_so_hunt_cleanup_leaves_bladehold_intact() {
        let mut app = test_app(PlaceId::Depths);
        app.update();
        let marks = app.world_mut().query::<&WorldMark>().iter(app.world()).count();
        assert_eq!(marks, 0, "Bladehold spawns zero WorldMarks");
    }

    #[test]
    fn bh1_duel_offer_win_reward_no_double_claim_and_inventory_full() {
        let mut state = BladeholdState::default();
        let mut gear = CraftedGear::default();
        let finds = FoundFinds::default();
        let plus = LootPlusState::default();

        // Inventory full holds the whole victory: no blade, win or fragment is recorded yet.
        for i in 0..crate::quest_unbound::GEAR_ICON_SLOTS {
            gear.add(&format!("Filler Blade {i}"));
        }
        state.duel_active = true;
        let r_full = resolve_duel_victory(&mut state, Some(&mut gear), Some(&finds), Some(&plus));
        assert_eq!(r_full, DuelReward::InventoryFull);
        assert!(!state.blade_claimed, "unique blade not lost on Inventory full");
        assert_eq!(gear.count(REWARD_ITEM), 0);
        assert!(state.pending_reward);
        assert_eq!(state.wins, 0);
        assert_eq!(state.honor_fragments, 0);

        // Free space -> first real win grants unique Korrath Oathbreaker Blade + fragment.
        gear.items.clear();
        state.duel_active = true;
        let r_first = resolve_duel_victory(&mut state, Some(&mut gear), Some(&finds), Some(&plus));
        assert_eq!(r_first, DuelReward::UniqueAndFragment);
        assert!(state.blade_claimed);
        assert_eq!(gear.count(REWARD_ITEM), 1);
        assert_eq!(state.honor_fragments, 1);

        // Second win never double-claims the unique blade, still awards fragment.
        state.duel_active = true;
        let r_repeat = resolve_duel_victory(&mut state, Some(&mut gear), Some(&finds), Some(&plus));
        assert_eq!(r_repeat, DuelReward::FragmentOnly);
        assert_eq!(gear.count(REWARD_ITEM), 1, "no double-claim of unique blade");
        assert_eq!(state.honor_fragments, 2);

        // Save/restore round-trip preserves fragments and blade_claimed cleanly.
        let (f_save, b_save) = state.to_save();
        let mut restored = BladeholdState::default();
        restored.restore(f_save, b_save);
        assert_eq!(restored.honor_fragments, 2);
        assert!(restored.blade_claimed);
    }

    #[test]
    fn bh1_key_isolation_and_overlay_guard() {
        let mut app = test_app(PlaceId::Depths);
        app.insert_resource(HumanInventory::default());
        app.world_mut().resource_mut::<SoftPresence>().position =
            Vec3::new(WARDEN_SPOT[0], 0.9, WARDEN_SPOT[1]);
        app.update();
        assert!(app.world().resource::<BladeholdState>().near);

        // Press E to open Duel Warden card.
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyE);
        app.update();
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().release(KeyCode::KeyE);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear_just_pressed(KeyCode::KeyE);
        app.update();
        assert!(app.world().resource::<BladeholdState>().open);

        // While Inventory overlay is open over the card, key 1 must NOT start the duel.
        app.world_mut().resource_mut::<HumanInventory>().open = true;
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Digit1);
        app.update();
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().release(KeyCode::Digit1);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear_just_pressed(KeyCode::Digit1);
        app.update();
        assert!(!app.world().resource::<BladeholdState>().duel_active, "overlay blocks card key 1");

        // Close Inventory -> key 1 starts the honor duel and closes the card.
        app.world_mut().resource_mut::<HumanInventory>().open = false;
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Digit1);
        app.update();
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().release(KeyCode::Digit1);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear_just_pressed(KeyCode::Digit1);
        app.update();
        assert!(app.world().resource::<BladeholdState>().duel_active);
        assert!(!app.world().resource::<BladeholdState>().open);
    }

    #[test]
    fn bh1_live_combat_strikes_defeat_champion_and_grant_reward() {
        let mut app = test_app(PlaceId::Depths);
        app.world_mut().resource_mut::<SoftPresence>().position =
            Vec3::new(CHAMPION_SPOT[0], 0.9, CHAMPION_SPOT[1] + 1.5);
        app.world_mut().resource_mut::<BladeholdState>().duel_active = true;
        app.update();

        // Simulate 10 strikes through CombatState::strikes (10 * 8 = 80 = CHAMPION_HEALTH).
        for _ in 0..10 {
            app.world_mut().resource_mut::<CombatState>().strikes += 1;
            app.update();
        }
        let st = app.world().resource::<BladeholdState>();
        assert!(!st.duel_active, "duel ends on Champion defeat");
        assert!(st.blade_claimed);
        assert_eq!(st.honor_fragments, 1);
        assert_eq!(app.world().resource::<CraftedGear>().count(REWARD_ITEM), 1);
    }

    #[test]
    fn bh1_card_open_blocks_combat_fire_and_closing_restores_combat() {
        let mut app = test_app(PlaceId::Depths);
        app.add_systems(Update, crate::combat_core::combat_fire);
        app.world_mut().resource_mut::<SoftPresence>().position =
            Vec3::new(WARDEN_SPOT[0], 0.9, WARDEN_SPOT[1]);
        app.update();

        // Open Duel Warden card via E.
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyE);
        app.update();
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().release(KeyCode::KeyE);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear_just_pressed(KeyCode::KeyE);
        app.update();
        assert!(app.world().resource::<BladeholdState>().open);

        // Press Digit1 + ability_slot Some(0): card starts duel, combat_fire must NOT strike or arm Plate.
        app.world_mut().resource_mut::<PlayerInput>().ability_slot = Some(0);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Digit1);
        app.update();
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().release(KeyCode::Digit1);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear_just_pressed(KeyCode::Digit1);
        app.world_mut().resource_mut::<PlayerInput>().ability_slot = None;
        app.update();

        assert!(app.world().resource::<BladeholdState>().duel_active);
        assert!(!app.world().resource::<BladeholdState>().open);
        assert_eq!(app.world().resource::<CombatState>().strikes, 0, "card key 1 must not leak into combat_fire");
        assert!(app.world().resource::<CombatState>().digits_blocked || app.world().resource::<CombatState>().plate_secs == 0.0);
    }

    #[test]
    fn bh1_copy_is_ascii_canon_and_honor_framed() {
        assert!(include_str!("bladehold.rs").is_ascii(), "bladehold.rs must be ASCII only");
        for s in [
            FACTION_NAME,
            KEEP_NAME,
            WARDEN_ROLE,
            CHAMPION_NAME,
            REWARD_ITEM,
            HONOR_FRAGMENT_NAME,
            CARD_HEADER,
            WARDEN_IDLE_LINE,
            WARDEN_REDEMPTION_LINE,
            WARDEN_ACTIVE_LINE,
            DUEL_START_BTN,
            DUEL_YIELD_BTN,
            DUEL_STARTED_PULSE,
            DUEL_YIELDED_PULSE,
            DUEL_LOST_PULSE,
            DUEL_TELL_TEXT,
            DUEL_WIN_UNIQUE_PULSE,
            DUEL_WIN_REPEAT_PULSE,
            DUEL_WIN_CAP_PULSE,
            DUEL_WIN_INV_FULL_PULSE,
        ] {
            assert!(s.is_ascii(), "non-ASCII: {s}");
            assert!(!s.contains('\n'), "no literal newline in HUD/card copy: {s}");
            assert!(!s.contains("Severed Signal"), "dropped name leaked: {s}");
        }
        assert!(WARDEN_REDEMPTION_LINE.contains("Crownstone"));
        assert!(WARDEN_IDLE_LINE.contains("single combat"));
        assert_eq!(DUEL_START_BTN, "[1] Begin Honor Duel");
        assert_eq!(DUEL_YIELD_BTN, "[1] Yield Honor Duel");
        assert_eq!(DUEL_STARTED_PULSE, "Honor duel begun - face the Korrath Champion in the ring");
        assert_eq!(DUEL_YIELDED_PULSE, "Honor duel yielded");
        assert_eq!(
            DUEL_LOST_PULSE,
            "Honor duel lost - the Korrath Champion spares you. Rest and try again."
        );
        assert_eq!(
            DUEL_WIN_UNIQUE_PULSE,
            "Honor duel won - Korrath Oathbreaker Blade and Korrath Honor Fragment"
        );
        assert_eq!(DUEL_WIN_REPEAT_PULSE, "Honor duel won - Korrath Honor Fragment");
        assert_eq!(DUEL_WIN_CAP_PULSE, "Honor duel won - honor proven");
        for s in [
            DUEL_START_BTN,
            DUEL_YIELD_BTN,
            DUEL_STARTED_PULSE,
            DUEL_YIELDED_PULSE,
            DUEL_LOST_PULSE,
            DUEL_WIN_UNIQUE_PULSE,
            DUEL_WIN_REPEAT_PULSE,
            DUEL_WIN_CAP_PULSE,
        ] {
            assert!(!s.contains("Honour") && !s.contains("honour"), "British spelling: {s}");
        }
    }

    #[test]
    fn kp1_cleave_telegraph_dots_stay_inside_square_ring_inset() {
        let limit = RING_HALF - 0.16 - LUNGE_TELL_DOT_RADIUS * 1.6;
        for dot in duel_tell_ring(CHAMPION_SPOT) {
            assert!((dot.x - CHAMPION_SPOT[0]).abs() <= limit + 1e-4, "dot x {}", dot.x);
            assert!((dot.z - CHAMPION_SPOT[1]).abs() <= limit + 1e-4, "dot z {}", dot.z);
        }
    }

    #[test]
    fn kp1_palette_constants_are_canon_tarnished_gold_and_purple() {
        assert_eq!(GOLD_DEEP, [0.725, 0.615, 0.215]);
        assert_eq!(PURPLE_DEEP, [0.235, 0.157, 0.314]);
        assert_eq!(GOLD_TARNISHED, [0.770, 0.655, 0.255]);
        assert_eq!(GOLD_PALE, [0.775, 0.665, 0.260]);
        assert_eq!(PURPLE_TRIM, [0.39, 0.255, 0.49]);
        assert_eq!(PURPLE_SHADOW, [0.216, 0.137, 0.286]);
        assert_eq!(PURPLE_MAT, [0.267, 0.176, 0.353]);
        assert_eq!(CRIMSON_DEEP, [0.58, 0.05, 0.12]);
        for c in PALETTE.into_iter().chain([PURPLE_SHADOW, PURPLE_MAT, ARM_LIGHT, CHAMPION_FLASH]) {
            assert!(!crate::climate_plane::is_brown_beige_family(col(c)), "brown/beige {c:?}");
        }

        // Exercise both states of the real Warden UI, so a colour used by any
        // spawned text cannot escape the palette check.
        let mut ui = App::new();
        ui.init_resource::<BladeholdState>()
            .add_systems(Update, bladehold_warden_ui);
        ui.world_mut().spawn(LivedUiCamera);
        let mut seen_text = 0;
        for open in [false, true] {
            {
                let mut state = ui.world_mut().resource_mut::<BladeholdState>();
                state.near = true;
                state.open = open;
            }
            ui.update();
            for text in ui.world_mut().query::<&TextColor>().iter(ui.world()) {
                let c = text.0.to_srgba();
                assert!(!crate::climate_plane::is_brown_beige_family(text.0), "brown/beige UI text {c:?}");
                assert!(
                    UI_TEXT_COLOURS.iter().any(|(_, v)| col(*v) == text.0),
                    "UI text colour missing from the checked list {c:?}"
                );
                seen_text += 1;
            }
        }
        assert_eq!(seen_text, 8, "one prompt text and seven card texts");

        // Every authored palette and inline sRGB colour in production code.
        let production = include_str!("bladehold.rs")
            .split("#[cfg(test)]\nmod tests {")
            .next()
            .unwrap();
        let mut authored = 0;
        for line in production.lines() {
            let t = line.trim();
            if t.contains("const ") && t.contains(": [f32; 3] = [") {
                let values = t.split_once("= [").unwrap().1.split(']').next().unwrap();
                let rgb: Vec<f32> = values.split(',').map(|v| v.trim().parse::<f32>().unwrap()).collect();
                assert_eq!(rgb.len(), 3, "{t}");
                assert!(
                    !crate::climate_plane::is_brown_beige_family(col([rgb[0], rgb[1], rgb[2]])),
                    "brown/beige palette or text colour: {t}"
                );
                authored += 1;
            }
        }
        assert_eq!(authored, 17, "11 palette colours and 6 UI text colours");
        for (prefix, expected) in [("Color::srgb(", 6), ("Color::srgba(", 1)] {
            let mut checked = 0;
            for rest in production.split(prefix).skip(1) {
                let args = rest.split(')').next().unwrap();
                let values: Vec<f32> = args.trim().split(',').filter_map(|v| v.trim().parse::<f32>().ok()).collect();
                if values.len() >= 3 {
                    assert!(
                        !crate::climate_plane::is_brown_beige_family(col([values[0], values[1], values[2]])),
                        "brown/beige inline colour {args}"
                    );
                    checked += 1;
                } else {
                    assert!(
                        args.starts_with("rgb[0]") || (rest.trim_start().starts_with("base.red +")),
                        "unchecked dynamic colour: {rest:.80}"
                    );
                }
            }
            assert_eq!(checked, expected, "{prefix}");
        }

        // Gold must clear the R-B < 0.45 brown/beige threshold with a clear margin.
        for (c, old_lightness) in [
            (GOLD_DEEP, (0.680 + 0.220) / 2.0),
            (GOLD_TARNISHED, (0.725 + 0.270) / 2.0),
            (GOLD_PALE, (0.730 + 0.275) / 2.0),
            (ARM_LIGHT, (0.705 + 0.250) / 2.0),
            (CHAMPION_FLASH, (0.80 + 0.30) / 2.0),
        ] {
            let [r, g, b] = c;
            assert!(r > g && g > b, "gold order {c:?}");
            assert!(r - b - 0.45 >= 0.05, "gold needs at least 0.05 margin above the brown/beige threshold: {c:?}");
            let lightness = (r + b) / 2.0;
            assert!(lightness > old_lightness, "gold must be slightly lighter: {c:?}");
            assert!((r - g) / (r - b) <= 0.25, "gold must be less red: {c:?}");
            assert!(r <= 0.84, "gold must stay aged, not bright yellow: {c:?}");
        }
        for (name, c) in UI_TEXT_COLOURS {
            assert!(!crate::climate_plane::is_brown_beige_family(col(c)), "brown/beige {name}: {c:?}");
        }
        assert!(UI_GOLD_TEXT[0] - UI_GOLD_TEXT[2] - 0.45 >= 0.05);

    }

    fn real_combat_app(combat_first: bool) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Assets::<Mesh>::default())
            .insert_resource(Assets::<StandardMaterial>::default())
            .insert_resource(HexTravelState { current: PlaceId::Depths, ..default() })
            .insert_resource(SoftPresence::default())
            .insert_resource(PlayerInput::default())
            .insert_resource(ButtonInput::<KeyCode>::default())
            .insert_resource(CombatState::default())
            .insert_resource(CraftedGear::default())
            .insert_resource(FoundFinds::default())
            .insert_resource(LootPlusState::default())
            .insert_resource(FirstHarvestEpiphany::default())
            .insert_resource(LaunchDoor::InYard)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_millis(100),
            ))
            .init_resource::<crate::skill_xp::SkillXp>()
            .init_resource::<crate::combat_core::StrikeBuffer>()
            .init_resource::<HumanInventory>()
            .init_resource::<crate::rbe_allocate_choice::RbeAllocateChoice>()
            .init_resource::<crate::human_soft_panels::HumanSoftPanels>();
        if combat_first {
            app.add_systems(Update, combat_fire).add_plugins(BladeholdPlugin);
        } else {
            app.add_plugins(BladeholdPlugin).add_systems(Update, combat_fire);
        }
        app.world_mut()
            .spawn((Window { focused: true, ..default() }, bevy::window::PrimaryWindow));
        {
            let mut p = app.world_mut().resource_mut::<SoftPresence>();
            p.position = Vec3::new(22.35, 0.9, -20.05);
            p.grounded = true;
        }
        app.update();
        app.update();
        app
    }

    fn tap(app: &mut App, key: KeyCode) {
        let slot = match key {
            KeyCode::Digit1 | KeyCode::Numpad1 => Some(0),
            KeyCode::Digit2 => Some(1),
            KeyCode::Digit3 => Some(2),
            _ => None,
        };
        app.world_mut().resource_mut::<PlayerInput>().ability_slot = slot;
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
        app.update();
        {
            let mut k = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            k.release(key);
            k.clear_just_pressed(key);
        }
        app.world_mut().resource_mut::<PlayerInput>().ability_slot = None;
    }

    fn set_overlay(app: &mut App, overlay: usize, open: bool) {
        match overlay {
            0 => app.world_mut().resource_mut::<HumanInventory>().open = open,
            1 => app.world_mut().resource_mut::<crate::rbe_allocate_choice::RbeAllocateChoice>().panel_open = open,
            _ => app.world_mut().resource_mut::<crate::human_soft_panels::HumanSoftPanels>().realm_open = open,
        }
    }

    #[test]
    fn bh1_real_combat_blocks_card_frame_and_fires_without_card() {
        for combat_first in [false, true] {
            // Positive control: with no card open, the same input really fires combat.
            let mut control = real_combat_app(combat_first);
            tap(&mut control, KeyCode::Digit1);
            assert_eq!(control.world().resource::<CombatState>().strikes, 1, "positive control");

            let mut app = real_combat_app(combat_first);
            tap(&mut app, KeyCode::KeyE);
            assert!(app.world().resource::<BladeholdState>().open);
            app.update();

            // Start the duel: the card closes, but this frame's key 1 must not strike.
            {
                app.world_mut()
                    .resource_mut::<crate::combat_core::StrikeBuffer>()
                    .until = Some(100.0);
            }
            tap(&mut app, KeyCode::Digit1);
            assert!(app.world().resource::<BladeholdState>().duel_active);
            assert!(!app.world().resource::<BladeholdState>().open);
            assert_eq!(app.world().resource::<CombatState>().strikes, 0, "starting key 1 leaked");
            assert_eq!(app.world().resource::<BladeholdState>().champion_taken, 0);
            assert!(app.world().resource::<CombatState>().digits_blocked);
            assert_eq!(
                *app.world().resource::<crate::combat_core::StrikeBuffer>(),
                crate::combat_core::StrikeBuffer::default()
            );

            app.update();
            assert_eq!(app.world().resource::<CombatState>().strikes, 0);

            // A fresh key 1 during the active duel lands a real strike.
            tap(&mut app, KeyCode::Digit1);
            assert_eq!(app.world().resource::<CombatState>().strikes, 1);
            assert_eq!(app.world().resource::<BladeholdState>().champion_taken, HIT);

            // Yielding with the card also consumes that frame's key.
            app.update();
            tap(&mut app, KeyCode::KeyE);
            assert!(app.world().resource::<BladeholdState>().open);
            app.update();
            tap(&mut app, KeyCode::Numpad1);
            assert!(!app.world().resource::<BladeholdState>().duel_active);
            assert!(!app.world().resource::<BladeholdState>().open);
            assert_eq!(app.world().resource::<CombatState>().strikes, 1, "yielding key leaked");
            app.update();
            tap(&mut app, KeyCode::Digit1);
            assert_eq!(app.world().resource::<CombatState>().strikes, 2, "combat restored");
        }
    }

    #[test]
    fn bh1_inventory_allocate_and_travel_block_e_and_card_combat() {
        for overlay in 0..3 {
            let mut app = real_combat_app(false);
            app.world_mut().resource_mut::<BladeholdState>().duel_active = true;
            set_overlay(&mut app, overlay, true);
            tap(&mut app, KeyCode::KeyE);
            assert!(!app.world().resource::<BladeholdState>().open, "E opened under overlay {overlay}");
            app.update();

            tap(&mut app, KeyCode::Digit1);
            assert_eq!(app.world().resource::<CombatState>().strikes, 0, "overlay {overlay} leaked strike");
            assert_eq!(app.world().resource::<BladeholdState>().champion_taken, 0);

            // An overlay opened on top of an existing card also blocks the card and combat.
            app.world_mut().resource_mut::<BladeholdState>().open = true;
            app.update();
            tap(&mut app, KeyCode::Digit1);
            assert!(app.world().resource::<BladeholdState>().duel_active, "overlay {overlay} yielded");
            assert!(app.world().resource::<BladeholdState>().open);
            assert_eq!(app.world().resource::<CombatState>().strikes, 0);

            app.world_mut().resource_mut::<BladeholdState>().open = false;
            set_overlay(&mut app, overlay, false);
            app.update();
            tap(&mut app, KeyCode::Digit1);
            assert_eq!(app.world().resource::<CombatState>().strikes, 1, "positive control after overlay {overlay}");
            assert_eq!(app.world().resource::<BladeholdState>().champion_taken, HIT);

            app.update();
            tap(&mut app, KeyCode::KeyE);
            assert!(app.world().resource::<BladeholdState>().open, "E works after overlay {overlay}");
        }
    }

    #[test]
    fn bh1_plate_and_wall_arm_during_champion_cleave_and_reduce_damage() {
        let mut taken = Vec::new();
        for defense in [None, Some(KeyCode::Digit2), Some(KeyCode::Digit3)] {
            let mut app = real_combat_app(false);
            app.world_mut().resource_mut::<BladeholdState>().duel_active = true;
            app.update();

            // Outside the telegraph neither defense arms.
            tap(&mut app, KeyCode::Digit2);
            tap(&mut app, KeyCode::Digit3);
            assert_eq!(app.world().resource::<CombatState>().plate_secs, 0.0);
            assert_eq!(app.world().resource::<CombatState>().wall_secs, 0.0);

            app.world_mut().resource_mut::<BladeholdState>().cleave_timer = CLEAVE_SECS - 0.4;
            app.update();
            assert!(app.world().resource::<BladeholdState>().cleave_timer >= CLEAVE_SECS - CLEAVE_TELL_SECS);
            if let Some(key) = defense {
                tap(&mut app, key);
                let c = app.world().resource::<CombatState>();
                if key == KeyCode::Digit2 {
                    assert!(c.plate_secs > 0.0, "Plate armed");
                } else {
                    assert!(c.wall_secs > 0.0, "Wall raised");
                }
            }
            for _ in 0..5 {
                app.update();
                if app.world().resource::<CombatState>().player_taken > 0
                    || app.world().resource::<BladeholdState>().cleave_timer < 1.0
                {
                    break;
                }
            }
            taken.push(app.world().resource::<CombatState>().player_taken);
            assert!(app.world().resource::<BladeholdState>().cleave_timer < 1.0);
        }
        assert_eq!(taken[0], CHAMPION_HIT, "unblocked cleave");
        assert_eq!(taken[1], crate::combat_core::plate_hit(CHAMPION_HIT), "Plate reduces cleave");
        assert_eq!(taken[2], 0, "Wall blocks cleave");
    }

    #[test]
    fn bh1_lost_duel_resets_cleanly_and_caps_champion_damage() {
        let mut app = real_combat_app(false);
        {
            let mut st = app.world_mut().resource_mut::<BladeholdState>();
            st.duel_active = true;
            st.champion_taken = 24;
            st.cleave_timer = CLEAVE_SECS - 0.05;
            st.honor_fragments = 2;
        }
        app.world_mut().resource_mut::<CombatState>().player_taken = crate::combat_core::HEALTH;
        // Damage left by another foe is resolved immediately as a loss.
        app.update();
        let st = app.world().resource::<BladeholdState>();
        assert!(!st.duel_active);
        assert_eq!((st.champion_taken, st.cleave_timer, st.hit_flash), (0, 0.0, 0.0));

        {
            let mut st = app.world_mut().resource_mut::<BladeholdState>();
            st.duel_active = true;
            st.champion_taken = 32;
            st.cleave_timer = CLEAVE_SECS - 0.05;
        }
        app.world_mut().resource_mut::<CombatState>().player_taken = crate::combat_core::HEALTH - 5;
        app.update();
        let st = app.world().resource::<BladeholdState>();
        assert!(!st.duel_active, "lethal cleave ends the duel");
        assert!(!st.open);
        assert_eq!((st.champion_taken, st.cleave_timer, st.hit_flash), (0, 0.0, 0.0));
        assert_eq!(st.status_line, DUEL_LOST_PULSE);
        assert_eq!((st.wins, st.honor_fragments, st.blade_claimed), (0, 2, false));
        let c = app.world().resource::<CombatState>();
        assert_eq!(c.player_taken, 0);
        assert_eq!((c.plate_secs, c.wall_secs), (0.0, 0.0));

        let w = app.world_mut();
        assert!(w.query_filtered::<&Visibility, With<BladeholdTell>>()
            .iter(w)
            .all(|v| *v == Visibility::Hidden));
        // Every tier stays within the same per-hit cap.
        app.world_mut().resource_mut::<BladeholdState>().duel_active = true;
        app.world_mut().resource_mut::<BladeholdState>().cleave_timer = CLEAVE_SECS - 0.05;
        app.update();
        let damage = app.world().resource::<CombatState>().player_taken;
        assert!(damage > 0 && damage <= CHAMPION_HIT_CAP);
    }

    #[test]
    fn bh1_full_inventory_keeps_first_win_claimable_without_losing_fragment() {
        let mut app = real_combat_app(false);
        for i in 0..crate::quest_unbound::GEAR_ICON_SLOTS {
            app.world_mut().resource_mut::<CraftedGear>().add(&format!("Filler Blade {i}"));
        }
        {
            let mut st = app.world_mut().resource_mut::<BladeholdState>();
            st.duel_active = true;
            st.champion_taken = CHAMPION_HEALTH - HIT;
        }
        app.update();
        tap(&mut app, KeyCode::Digit1);
        let st = app.world().resource::<BladeholdState>();
        assert!(!st.duel_active);
        assert!(st.pending_reward);
        assert!(!st.blade_claimed);
        assert_eq!((st.wins, st.honor_fragments), (0, 0));
        assert_eq!(st.status_summary(), DUEL_WIN_INV_FULL_PULSE);

        app.update();
        assert!(app.world().resource::<BladeholdState>().pending_reward);

        app.world_mut().resource_mut::<CraftedGear>().items.clear();
        app.update();
        app.update();
        let st = app.world().resource::<BladeholdState>();
        assert!(!st.pending_reward);
        assert!(st.blade_claimed);
        assert_eq!((st.wins, st.honor_fragments), (1, 1));
        assert_eq!(app.world().resource::<CraftedGear>().count(REWARD_ITEM), 1);
    }

    #[test]
    fn bh1_honor_fragment_is_a_visible_materials_row() {
        use crate::ui_tooltip_compare::{inventory_items, is_material, visible_row_label, InventorySources, ItemKind};
        let mut crafted = CraftedGear::default();
        crafted.add(REWARD_ITEM);
        let empty = InventorySources { crafted: Some(&crafted), ..default() };
        assert!(inventory_items(&empty).iter().all(|i| i.kind != ItemKind::HonorFragment));

        let src = InventorySources { crafted: Some(&crafted), honor_fragments: 2, ..default() };
        let items = inventory_items(&src);
        let index = items.iter().position(|i| i.kind == ItemKind::HonorFragment).unwrap();
        assert!(is_material(&items[index].kind));
        assert_eq!(visible_row_label(index, &items, &src), "Korrath Honor Fragment 2");
    }
}
