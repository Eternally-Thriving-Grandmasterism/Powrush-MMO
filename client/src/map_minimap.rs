//! MAP-MINIMAP-1 (Phase B, Card 3): regal corner minimap, fog-of-war exploration and the
//! full World Map overlay.
//!
//! Design doc: serves docs/GDD.md section 6 (Inventory / UI, which indexes
//! docs/UI_AND_VFX_DIRECTION.md) and the Core UI Principles in docs/UI_AND_VFX_DIRECTION.md
//! (readable overlays, modern stock UI), plus the Phase B card list in
//! docs/design/WORLD_BIOMES_INSTANCES_AND_WARS.md section 4 (MAP-MINIMAP-1, WORLD-MAP-FOG-1).
//! Scope line: this is the personal navigation minimap (terrain, landmarks, fog). It draws no
//! enemy or ally unit dots, so the group radar unlock in docs/design/GDD_LOGISTICS_SOCIETY.md
//! section 7 (no free full minimap with enemy dots) is left intact for its own later card.
//!
//! - Corner minimap, top-right: obsidian/slate frame, gold border, royal-purple trim. The
//!   terrain is painted from the live Sanctuary layout (cobble yard, rocky court rim and ore
//!   outcrops, forest groves, the moat, the outer shelves). The player arrow reads the real
//!   HumanPresence transform (position and facing) every frame.
//! - Landmark blips are queried from live world entities (QuestGiver, ForgeAnvil, OreVein,
//!   MercyHarvestNode, Droid), plus the Sanctuary heart and the Coalition Reach beacon / gate.
//! - WorldMapFog is a cell grid over the Sanctuary surrounds; cells reveal around the player as
//!   they walk. It persists to powrush_world_map_fog.json in the user dir through MapFogStore,
//!   which defaults to no disk in unit-test builds (the KeybindStore pattern).
//! - World Map overlay: click the minimap or press Y (Y had no live reader in client/src).
//!   Esc or Close dismisses it; Esc is consumed so pause (ESC-MENU-1) does not open.
//! - M stays My Mercy Journey; no existing control is touched.

use bevy::prelude::*;
use bevy::ui::{Pressed, RelativeCursorPosition, UiTransform};
use serde::{Deserialize, Serialize};
use shared::hex_travel::PlaceId;

use crate::droid::Droid;
use crate::forge::ForgeAnvil;
use crate::hex_travel::HexTravelState;
use crate::human_presence::{HumanPresence, SoftPresence};
use crate::keybind_remap::KeybindPanel;
use crate::mercy_harvest_nodes::MercyHarvestNode;
use crate::ore_vein::OreVein;
use crate::starting_quests::QuestGiver;
use crate::title_screen::{HouseLabel, LaunchDoor};
use crate::ui_above_world::LIVED_UI_Z_LEDGER;
use crate::ui_kit;

// --- Palette: obsidian / slate with gold and royal-purple trim (never brown / beige / mud). ---
const FRAME_BG: Color = Color::srgb(0.040, 0.032, 0.070);
const PANEL_BG: Color = Color::srgb(0.050, 0.040, 0.085);
const GOLD: Color = Color::srgb(0.86, 0.70, 0.32);
const GOLD_SOFT: Color = Color::srgb(0.93, 0.82, 0.52);
const PURPLE_TRIM: Color = Color::srgb(0.55, 0.36, 0.86);
const PURPLE_BTN: Color = Color::srgb(0.20, 0.09, 0.32);
const TEXT_MAIN: Color = Color::srgb(0.94, 0.92, 0.98);
const TEXT_DIM: Color = Color::srgb(0.72, 0.68, 0.84);
const SCRIM: Color = Color::srgba(0.01, 0.01, 0.03, 0.62);

const T_PLAZA: Color = Color::srgb(0.36, 0.37, 0.47);
const T_YARD: Color = Color::srgb(0.27, 0.28, 0.37);
const T_ROCK: Color = Color::srgb(0.46, 0.45, 0.56);
const T_FOREST: Color = Color::srgb(0.13, 0.36, 0.30);
const T_WATER: Color = Color::srgb(0.10, 0.40, 0.62);
const T_OUTER: Color = Color::srgb(0.16, 0.15, 0.24);
const T_FOG_MINI: Color = Color::srgb(0.07, 0.06, 0.11);
const T_FOG_WORLD: Color = Color::srgb(0.035, 0.03, 0.06);

/// Hotkey that opens and closes the World Map. Y had no live keyboard reader in client/src,
/// and M stays My Mercy Journey.
pub const MAP_KEY: KeyCode = KeyCode::KeyY;

/// Half-extent (m) of the square the World Map and the fog grid cover.
pub const MAP_HALF: f32 = 72.0;
/// Fog grid cells per side.
pub const FOG_N: usize = 48;
/// Reveal radius (m) around the player.
pub const REVEAL_RADIUS: f32 = 9.0;
/// Minimap zoom half-extents (m), closest first.
pub const ZOOM_HALF: [f32; 3] = [14.0, 22.0, 34.0];
/// Fog file in the user dir.
pub const FOG_FILE: &str = "powrush_world_map_fog.json";
/// Selectable capital hub pins shown on the World Map overlay (HUB-AMBROSIAN-1).
pub const WORLD_MAP_HUB_PINS: [PlaceId; 7] = [PlaceId::Sanctuary, PlaceId::Heartwood, PlaceId::Depths, PlaceId::TheWell, PlaceId::Taun, PlaceId::BroodSpire, PlaceId::StalactiteCity];

const MINI_SIDE: f32 = 208.0;
const MINI_N: usize = 26;
const WORLD_SIDE: f32 = 500.0;
const WORLD_N: usize = 40;
const BLIPS: usize = 40;

// --- Terrain ---------------------------------------------------------------------------------

/// Terrain classes painted on both maps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Terrain {
    Plaza,
    Yard,
    Rock,
    Forest,
    Water,
    Outer,
}

impl Terrain {
    pub fn color(self) -> Color {
        match self {
            Self::Plaza => T_PLAZA,
            Self::Yard => T_YARD,
            Self::Rock => T_ROCK,
            Self::Forest => T_FOREST,
            Self::Water => T_WATER,
            Self::Outer => T_OUTER,
        }
    }
}

fn near_any(p: Vec2, spots: &[[f32; 2]], r: f32) -> bool {
    spots.iter().any(|s| p.distance(Vec2::new(s[0], s[1])) <= r)
}

/// Classify the Sanctuary ground at (x, z) from the live layout constants.
pub fn terrain_at(x: f32, z: f32) -> Terrain {
    let p = Vec2::new(x, z);
    let r = p.length();
    let yard = crate::terrain::PLAY_HALF;
    if (crate::water::BATH_INNER..=crate::water::BATH_OUTER).contains(&r) {
        return Terrain::Water;
    }
    if r > crate::water::BATH_OUTER {
        return Terrain::Outer;
    }
    if near_any(p, &crate::ore_vein::SANCTUARY_VEINS, 3.2)
        || crate::living_ecology::YARD_ROCK_SPOTS
            .iter()
            .any(|s| p.distance(Vec2::new(s.x, s.z)) <= 2.4)
    {
        return Terrain::Rock;
    }
    let in_yard = x.abs() <= yard && z.abs() <= yard;
    if !in_yard {
        if r <= crate::terrain::COURT_RADIUS {
            return Terrain::Rock;
        }
        return Terrain::Forest;
    }
    if near_any(p, &[[3.6, 0.0], [-2.4, 3.1], [1.2, -3.4]], 2.6)
        || crate::living_ecology::YARD_TREE_SPOTS
            .iter()
            .any(|s| p.distance(Vec2::new(s.x, s.z)) <= 2.2)
    {
        return Terrain::Forest;
    }
    if r <= 11.0 {
        return Terrain::Plaza;
    }
    Terrain::Yard
}

// --- HUB-MINIMAP-RENDER-1: charted capital hub floorplans -------------------------------------
//
// The four racial capital hubs (The Well, TAUN, TBS, Stalactite City) are civic, fully charted
// spaces. They draw their own floorplan from the live hub layout constants and hub palette,
// never Sanctuary terrain and never Sanctuary's fog. Heartwood and Depths share the Sanctuary
// surrounds layout, so they draw that terrain fully charted instead of a blank fog square.
// Sanctuary keeps its persistent WorldMapFog exploration loop unchanged.

/// True for every playable place other than Sanctuary: its map is charted, not fog-explored.
pub fn place_is_charted(place: PlaceId) -> bool {
    place != PlaceId::Sanctuary
}

/// Status line under the minimap and on the World Map for the current place.
fn place_explored_line(place: PlaceId, fog: &WorldMapFog) -> String {
    if place_is_charted(place) {
        "Charted".to_string()
    } else {
        explored_line(fog)
    }
}

fn hub_rgb(c: [f32; 3]) -> Color {
    Color::srgb(c[0], c[1], c[2])
}

fn hub_mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn near_spot(p: Vec2, s: [f32; 2], r: f32) -> bool {
    p.distance(Vec2::new(s[0], s[1])) <= r
}

/// Distance from p to the segment a-b.
fn seg_dist(p: Vec2, a: [f32; 2], b: [f32; 2]) -> f32 {
    let a = Vec2::new(a[0], a[1]);
    let b = Vec2::new(b[0], b[1]);
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

fn in_solids(p: Vec2, solids: &[([f32; 2], f32)], grow: f32) -> bool {
    solids
        .iter()
        .any(|&(c, r)| p.distance(Vec2::new(c[0], c[1])) <= r + grow)
}

const HUB_VOID_WELL: [f32; 3] = [0.05, 0.11, 0.14];
const HUB_VOID_TAUN: [f32; 3] = [0.05, 0.06, 0.16];
const HUB_VOID_TBS: [f32; 3] = [0.05, 0.02, 0.04];
const HUB_VOID_STALACTITE: [f32; 3] = [0.06, 0.05, 0.12];

/// The Well (HUB-ARCH-THE-WELL-1): faceted six-pointed Ambrosian crystal star-prism
/// sanctum. Six crystal points alternate with gallery alcove notches, gold and cyan
/// facet edges, six radiant prism walkways on the crystal axes, hexagonal prism
/// frames around the cyan Prism Basin, the hexagonal arrival plinth and the Prism
/// Choir dais, with the choir hall, market and energy district footprints.
fn the_well_floor(p: Vec2) -> Color {
    use crate::the_well_hub as w;
    if !w::well_deck_contains(p) {
        return hub_rgb(HUB_VOID_WELL);
    }
    let edge = w::well_deck_edge_distance(p);
    if edge < 0.7 {
        return hub_rgb(w::WELL_GOLD_TRIM);
    }
    if edge < 1.2 {
        return hub_rgb(w::WELL_CYAN_PRISM);
    }
    if in_solids(p, &w::THE_WELL_SOLIDS[3..6], 0.0) {
        return hub_rgb(w::WELL_TEAL_DOME);
    }
    if in_solids(p, &w::THE_WELL_SOLIDS[6..8], 0.0) {
        return hub_rgb(hub_mix(w::WELL_GOLD_TRIM, w::WELL_LANTERN_GOLD, 0.5));
    }
    if in_solids(p, &w::THE_WELL_SOLIDS[8..], 0.0) {
        return hub_rgb(hub_mix(w::WELL_TEAL_DOME, w::WELL_CYAN_PRISM, 0.35));
    }
    // Vertex crystal spires and gallery tuning pylons.
    if w::WELL_VERTEX_SPIRE_SPOTS.iter().any(|&s| near_spot(p, s, 1.1)) {
        return hub_rgb(w::WELL_CYAN_PRISM);
    }
    if w::WELL_TUNING_PYLON_SPOTS.iter().any(|&s| near_spot(p, s, 0.8)) {
        return hub_rgb(w::WELL_PRISM_VIOLET);
    }
    let rc = p.distance(Vec2::new(w::WELL_CENTER[0], w::WELL_CENTER[1]));
    if rc <= 2.55 {
        return hub_rgb(w::WELL_CYAN_PRISM);
    }
    if rc <= 3.35 {
        return hub_rgb(w::WELL_GOLD_TRIM);
    }
    // Faceted hexagonal prism frames around the basin.
    if (3.75..=3.98).contains(&rc) || (5.2..=5.55).contains(&rc) {
        return hub_rgb(w::WELL_GOLD_TRIM);
    }
    // Hexagonal prism arrival plinth at the south Return Teleport Pad.
    let [rx, rz] = w::RETURN_PAD_SPOT;
    let rp = p.distance(Vec2::new(rx, rz));
    if rp <= 2.45 {
        return hub_rgb(hub_mix(w::WELL_TEAL_DOME, w::WELL_STONE_LIGHT, 0.35));
    }
    if rp <= 3.25 {
        return hub_rgb(w::WELL_TEAL_DOME);
    }
    if near_spot(p, w::LIAISON_PLINTH_SPOT, 2.2) {
        return hub_rgb(w::WELL_PEWTER_RIB);
    }
    // Six radiant prism walkways from the basin to the crystal points.
    for e in w::WELL_WALKWAY_ENDS {
        let d = seg_dist(p, w::WELL_CENTER, e);
        let along = p.dot(Vec2::new(e[0], e[1]).normalize_or_zero());
        if along >= w::WELL_WALKWAY_INNER && d <= 1.35 {
            if d <= 0.24 {
                return hub_rgb(w::WELL_CYAN_PRISM);
            }
            if d >= 0.98 {
                return hub_rgb(w::WELL_PRISM_VIOLET);
            }
            return hub_rgb(w::WELL_PEWTER_RIB);
        }
    }
    // Recessed turquoise water canals flanking the south avenue.
    if (-2.5..=13.5).contains(&p.y) && ((p.x - 7.2).abs() <= 1.3 || (p.x + 7.2).abs() <= 1.3) {
        return hub_rgb(w::WELL_WATER_CANAL);
    }
    // Terraced gallery alcoves along the deck edge read as pearl-blush crystal.
    if edge < 3.0 {
        return hub_rgb(w::WELL_PEARL_BLUSH);
    }
    if rc <= 11.4 {
        hub_rgb(w::WELL_STONE_LIGHT)
    } else {
        hub_rgb(w::WELL_STONE_MID)
    }
}

/// TAUN (HUB-ARCH-TAUN-1): Quellorian auroral orbital trident unification deck.
/// Wide north astrolabe prow, twin swept lateral unification wings, recessed
/// docking-bay notches, slender south arrival docking finger, pale-gold facet
/// edges, blue-white unification conduits and observation pylons. Not a circle.
fn taun_floor(p: Vec2) -> Color {
    use crate::taun_hub as t;
    if !t::taun_deck_contains(p) {
        return hub_rgb(HUB_VOID_TAUN);
    }
    let edge = t::taun_deck_edge_distance(p);
    if edge < 0.55 {
        return hub_rgb(t::TAUN_AURORA_BLUE);
    }
    if edge < 1.25 {
        return hub_rgb(t::TAUN_PALE_GOLD);
    }
    if t::TAUN_OBS_PYLON_SPOTS.iter().any(|&s| near_spot(p, s, 1.1)) {
        return hub_rgb(t::TAUN_AURORA_BLUE);
    }
    if in_solids(p, &t::TAUN_SOLIDS[3..6], 0.0) {
        return hub_rgb(hub_mix(t::TAUN_TITANIUM, t::TAUN_AURORA_BLUE, 0.3));
    }
    if in_solids(p, &t::TAUN_SOLIDS[6..8], 0.0) {
        return hub_rgb(t::TAUN_SLATE);
    }
    if in_solids(p, &t::TAUN_SOLIDS[8..], 0.0) {
        return hub_rgb(t::TAUN_VIOLET_SEAM);
    }
    let r = p.length();
    if r <= 2.4 {
        return hub_rgb(t::TAUN_AURORA_BLUE);
    }
    if r <= 3.4 {
        return hub_rgb(t::TAUN_VIOLET_SEAM);
    }
    if near_spot(p, t::RETURN_PAD_SPOT, 3.0) {
        return hub_rgb(hub_mix(t::TAUN_TITANIUM, t::TAUN_AURORA_BLUE, 0.45));
    }
    if near_spot(p, t::LIAISON_DAIS_SPOT, 2.2) {
        return hub_rgb(t::TAUN_TITANIUM);
    }
    // Auroral unification conduits from the core to the prow, wings and finger.
    for e in t::TAUN_CONDUIT_ENDS {
        let d = seg_dist(p, t::CORE_CENTER, e);
        let along = p.dot(Vec2::new(e[0], e[1]).normalize_or_zero());
        if along >= t::TAUN_CONDUIT_INNER && d <= 1.25 {
            if d <= 0.26 {
                return hub_rgb(t::TAUN_AURORA_BLUE);
            }
            if d >= 0.9 {
                return hub_rgb(t::TAUN_VIOLET_SEAM);
            }
            return hub_rgb(t::TAUN_TITANIUM);
        }
    }
    // Auroral conduit channels flanking the south arrival avenue.
    if (0.0..=12.0).contains(&p.y) && ((p.x - 7.2).abs() <= 1.1 || (p.x + 7.2).abs() <= 1.1) {
        return hub_rgb(t::TAUN_AURORA_BLUE);
    }
    // North astrolabe terrace reads as titanium under the Command Spire.
    if p.y <= -12.6 && p.x.abs() <= 9.6 {
        return hub_rgb(hub_mix(t::TAUN_TITANIUM, t::TAUN_DECK_IVORY, 0.35));
    }
    if r <= 8.0 {
        hub_rgb(hub_mix(t::TAUN_DECK_IVORY, t::TAUN_TITANIUM, 0.35))
    } else {
        hub_rgb(t::TAUN_DECK_IVORY)
    }
}

/// TBS, The Brood Spire (HUB-ARCH-TBS-1): angular Draek dreadnought command deck.
/// Chevron prow north, axial gunmetal war-causeway with crimson conduits, twin swept
/// flank bastion wings, aft hull-trench notches and a chevron stern. Not a circle.
fn brood_spire_floor(p: Vec2) -> Color {
    use crate::brood_spire_hub as b;
    if !b::tbs_deck_contains(p.x, p.y) {
        // Aft hull trenches between the wings and the stern read as dark recessed hull.
        if in_tbs_trench(p) {
            return hub_rgb(hub_mix(HUB_VOID_TBS, b::TBS_OBSIDIAN, 0.55));
        }
        return hub_rgb(HUB_VOID_TBS);
    }
    let edge = b::tbs_deck_edge_distance(p.x, p.y);
    if edge < 0.9 {
        return hub_rgb(b::TBS_CORRUPT_GOLD);
    }
    if in_solids(p, &b::TBS_SOLIDS[1..4], 0.0) {
        return hub_rgb(b::TBS_IRON);
    }
    if in_solids(p, &b::TBS_SOLIDS[4..6], 0.0) {
        return hub_rgb(b::TBS_BANNER_DARK);
    }
    if in_solids(p, &b::TBS_SOLIDS[6..7], 0.0) {
        return hub_rgb(b::TBS_CROWNSTONE_PURPLE);
    }
    if in_solids(p, &b::TBS_SOLIDS[7..], 0.0) {
        return hub_rgb(b::TBS_CORRUPT_GOLD);
    }
    let core = Vec2::new(b::CORE_CENTER[0], b::CORE_CENTER[1]);
    let rc = p.distance(core);
    if rc <= 2.55 {
        return hub_rgb(b::TBS_PSIONIC_CRIMSON);
    }
    if rc <= 3.3 {
        return hub_rgb(b::TBS_GOLD_TRIM);
    }
    // Chevron arrival dock (diamond) at the south Return Teleport Pad.
    let [rx, rz] = b::RETURN_PAD_SPOT;
    let dock = (p.x - rx).abs() / 3.0 + (p.y - rz).abs() / 3.3;
    if dock <= 0.72 {
        return hub_rgb(b::TBS_IRON);
    }
    if dock <= 1.0 {
        return hub_rgb(b::TBS_GOLD_TRIM);
    }
    // Axial war-causeway spine with crimson conduit edges.
    let ax = (p.x - b::CORE_CENTER[0]).abs();
    let on_causeway_z = (-21.6..=15.4).contains(&p.y);
    if on_causeway_z && ax <= b::TBS_CAUSEWAY_HALF_WIDTH {
        if ax >= b::TBS_CAUSEWAY_HALF_WIDTH - 0.7 {
            return hub_rgb(b::TBS_PSIONIC_CRIMSON);
        }
        return hub_rgb(b::TBS_IRON);
    }
    if edge < 2.0 {
        return hub_rgb(b::TBS_CHITIN);
    }
    hub_rgb(hub_mix(b::TBS_OBSIDIAN, b::TBS_CHITIN, 0.5))
}

/// Aft hull-trench notches between each bastion wing and the stern (outside the deck).
fn in_tbs_trench(p: Vec2) -> bool {
    const EAST: [[f32; 2]; 6] = [[9.9, 4.9], [13.0, 7.9], [17.6, 8.6], [15.4, 11.4], [10.4, 10.6], [8.2, 8.2]];
    const WEST: [[f32; 2]; 6] = [[-9.7, 5.1], [-12.6, 8.3], [-16.7, 9.2], [-15.0, 11.8], [-10.2, 10.8], [-8.2, 8.4]];
    poly_contains(p, &EAST) || poly_contains(p, &WEST)
}

fn poly_contains(p: Vec2, poly: &[[f32; 2]]) -> bool {
    let mut inside = false;
    let n = poly.len();
    for i in 0..n {
        let [x1, z1] = poly[i];
        let [x2, z2] = poly[(i + 1) % n];
        if (z1 > p.y) != (z2 > p.y) {
            let xi = x1 + (p.y - z1) * (x2 - x1) / (z2 - z1);
            if p.x < xi {
                inside = !inside;
            }
        }
    }
    inside
}

const STALACTITE_OBSIDIAN: [f32; 3] = [0.14, 0.15, 0.21];
const STALACTITE_SLATE: [f32; 3] = [0.21, 0.23, 0.30];
const STALACTITE_IRON: [f32; 3] = [0.32, 0.35, 0.42];
const STALACTITE_STEEL: [f32; 3] = [0.56, 0.60, 0.70];
const STALACTITE_TEAL: [f32; 3] = [0.18, 0.62, 0.68];
const STALACTITE_AMBER: [f32; 3] = [0.92, 0.60, 0.22];

/// Stalactite City (HUB-ARCH-STALACTITE-1): Cydruid stepped cruciform / H-bridge
/// industrial hollows foundry deck. Wide cantilevered east and west cyber-foundry
/// bays, a recessed central spine-bridge with amber conduits and bolted steel
/// expansion seams, a stepped north Assembly Vault terrace, a south lift-head
/// docking gantry, steel and cyan facet edges, and eight anchor piers. Not a circle.
fn stalactite_floor(p: Vec2) -> Color {
    use crate::stalactite_city_hub as s;
    if !s::stalactite_deck_contains(p) {
        return hub_rgb(HUB_VOID_STALACTITE);
    }
    let edge = s::stalactite_deck_edge_distance(p);
    if edge < 0.55 {
        return hub_rgb(STALACTITE_STEEL);
    }
    if edge < 1.15 {
        return hub_rgb(STALACTITE_TEAL);
    }
    if in_solids(p, &s::STALACTITE_SOLIDS[1..9], 0.2) {
        return hub_rgb(STALACTITE_IRON);
    }
    if in_solids(p, &s::STALACTITE_SOLIDS[9..11], 0.0) {
        return hub_rgb(STALACTITE_IRON);
    }
    if in_solids(p, &s::STALACTITE_SOLIDS[11..12], 0.0) {
        return hub_rgb(STALACTITE_AMBER);
    }
    if in_solids(p, &s::STALACTITE_SOLIDS[12..], 0.0) {
        return hub_rgb(STALACTITE_TEAL);
    }
    // South lift-head docking gantry posts and head beam.
    if s::STALACTITE_GANTRY_POST_SPOTS.iter().any(|&g| near_spot(p, g, 0.8)) {
        return hub_rgb(STALACTITE_IRON);
    }
    if (21.4..=22.2).contains(&p.y) && p.x.abs() <= 5.8 {
        return hub_rgb(STALACTITE_STEEL);
    }
    let r = p.length();
    if r <= 2.9 {
        return hub_rgb(STALACTITE_IRON);
    }
    if r <= 3.6 {
        return hub_rgb(STALACTITE_TEAL);
    }
    // South return pad: gunmetal base with a cyan inner ring, matching the
    // 3D pad. The old iron/amber mix read tan (brown/beige family).
    if near_spot(p, s::RETURN_PAD_SPOT, 3.1) {
        let d = (p - Vec2::new(s::RETURN_PAD_SPOT[0], s::RETURN_PAD_SPOT[1])).length();
        if (1.5..=1.75).contains(&d) {
            return hub_rgb(STALACTITE_TEAL);
        }
        return hub_rgb(STALACTITE_IRON);
    }
    if near_spot(p, s::STEWARD_DAIS_SPOT, 2.6) {
        return hub_rgb(STALACTITE_SLATE);
    }
    // Recessed central spine-bridge: amber diagnostic conduits and bolted seams.
    if p.x.abs() <= 1.5 && (-19.5..=18.0).contains(&p.y) {
        if (0.95..=1.35).contains(&p.x.abs()) {
            return hub_rgb(STALACTITE_AMBER);
        }
        return hub_rgb(STALACTITE_SLATE);
    }
    for z in [-13.0_f32, -4.5, 4.5, 12.0] {
        if (p.y - z).abs() <= 0.25 && p.x.abs() <= 3.2 {
            return hub_rgb(STALACTITE_STEEL);
        }
    }
    // East-west foundry bridge channels into the cantilevered bays.
    if p.y.abs() <= 1.4 && p.x.abs() <= 21.0 && r > 3.6 {
        if (0.9..=1.2).contains(&p.y.abs()) {
            return hub_rgb(STALACTITE_TEAL);
        }
        return hub_rgb(STALACTITE_SLATE);
    }
    // Stepped north Assembly Vault terrace and south lift-head step lines.
    if (p.y + 17.1).abs() <= 0.3 && p.x.abs() <= 10.0 {
        return hub_rgb(STALACTITE_IRON);
    }
    if (p.y - 16.7).abs() <= 0.3 && p.x.abs() <= 9.0 {
        return hub_rgb(STALACTITE_IRON);
    }
    if p.x.abs() >= 11.0 {
        hub_rgb(hub_mix(STALACTITE_OBSIDIAN, STALACTITE_SLATE, 0.6))
    } else {
        hub_rgb(STALACTITE_SLATE)
    }
}

/// Charted floor colour for a non-Sanctuary place, or None for Sanctuary (fog + terrain).
pub fn charted_floor_color(place: PlaceId, x: f32, z: f32) -> Option<Color> {
    let p = Vec2::new(x, z);
    Some(match place {
        PlaceId::Sanctuary => return None,
        PlaceId::Heartwood | PlaceId::Depths => terrain_at(x, z).color(),
        PlaceId::TheWell => the_well_floor(p),
        PlaceId::Taun => taun_floor(p),
        PlaceId::BroodSpire => brood_spire_floor(p),
        PlaceId::StalactiteCity => stalactite_floor(p),
    })
}

// --- Projection ------------------------------------------------------------------------------

/// A square map view: centre in world (x, z) and half-extent in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MapView {
    pub center: Vec2,
    pub half: f32,
}

impl MapView {
    /// The full World Map view.
    pub fn full() -> Self {
        Self {
            center: Vec2::ZERO,
            half: MAP_HALF,
        }
    }

    /// World (x, z) to normalized view coordinates (u, v): u right, v down, +x right, +z down.
    pub fn project(&self, x: f32, z: f32) -> Vec2 {
        let h = self.half.max(0.001);
        Vec2::new(
            (x - self.center.x) / (2.0 * h) + 0.5,
            (z - self.center.y) / (2.0 * h) + 0.5,
        )
    }

    /// Normalized view coordinates back to world (x, z).
    pub fn unproject(&self, uv: Vec2) -> Vec2 {
        Vec2::new(
            self.center.x + (uv.x - 0.5) * 2.0 * self.half,
            self.center.y + (uv.y - 0.5) * 2.0 * self.half,
        )
    }

    /// True when normalized coordinates fall inside the view.
    pub fn contains_uv(uv: Vec2) -> bool {
        (0.0..=1.0).contains(&uv.x) && (0.0..=1.0).contains(&uv.y)
    }

    /// Project and clamp to the view edge (for markers that would otherwise leave the map).
    pub fn project_clamped(&self, x: f32, z: f32) -> Vec2 {
        self.project(x, z)
            .clamp(Vec2::splat(0.02), Vec2::splat(0.98))
    }
}

/// Screen rotation (radians, clockwise) of the player arrow for a world facing direction.
/// Facing +z points down the map (rotation PI), facing +x points right (rotation PI/2).
pub fn arrow_angle(forward_x: f32, forward_z: f32) -> f32 {
    forward_x.atan2(-forward_z)
}

// --- Fog of war ------------------------------------------------------------------------------

/// Exploration grid over the square [-MAP_HALF, MAP_HALF]^2.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct WorldMapFog {
    cells: Vec<bool>,
    revealed: usize,
}

impl Default for WorldMapFog {
    fn default() -> Self {
        Self {
            cells: vec![false; FOG_N * FOG_N],
            revealed: 0,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct FogFile {
    v: u32,
    n: usize,
    /// Revealed cell indices, row-major.
    cells: Vec<u32>,
}

impl WorldMapFog {
    fn index_of(x: f32, z: f32) -> Option<(usize, usize)> {
        let f = |v: f32| ((v + MAP_HALF) / (2.0 * MAP_HALF) * FOG_N as f32).floor();
        let (cx, cz) = (f(x), f(z));
        if cx < 0.0 || cz < 0.0 || cx >= FOG_N as f32 || cz >= FOG_N as f32 {
            return None;
        }
        Some((cx as usize, cz as usize))
    }

    fn cell_center(cx: usize, cz: usize) -> Vec2 {
        let s = 2.0 * MAP_HALF / FOG_N as f32;
        Vec2::new(
            -MAP_HALF + (cx as f32 + 0.5) * s,
            -MAP_HALF + (cz as f32 + 0.5) * s,
        )
    }

    /// True when the cell holding (x, z) is revealed. Outside the grid counts as fogged.
    pub fn is_revealed(&self, x: f32, z: f32) -> bool {
        Self::index_of(x, z).is_some_and(|(cx, cz)| self.cells[cz * FOG_N + cx])
    }

    /// Reveal every cell whose centre lies within REVEAL_RADIUS of (x, z).
    /// Returns how many cells were newly revealed.
    pub fn reveal_around(&mut self, x: f32, z: f32) -> usize {
        let s = 2.0 * MAP_HALF / FOG_N as f32;
        let span = (REVEAL_RADIUS / s).ceil() as isize + 1;
        let Some((px, pz)) = Self::index_of(
            x.clamp(-MAP_HALF + 0.01, MAP_HALF - 0.01),
            z.clamp(-MAP_HALF + 0.01, MAP_HALF - 0.01),
        ) else {
            return 0;
        };
        let mut added = 0;
        for dz in -span..=span {
            for dx in -span..=span {
                let (cx, cz) = (px as isize + dx, pz as isize + dz);
                if cx < 0 || cz < 0 || cx >= FOG_N as isize || cz >= FOG_N as isize {
                    continue;
                }
                let (cx, cz) = (cx as usize, cz as usize);
                let c = Self::cell_center(cx, cz);
                if c.distance(Vec2::new(x, z)) <= REVEAL_RADIUS {
                    let i = cz * FOG_N + cx;
                    if !self.cells[i] {
                        self.cells[i] = true;
                        self.revealed += 1;
                        added += 1;
                    }
                }
            }
        }
        added
    }

    pub fn revealed_count(&self) -> usize {
        self.revealed
    }

    /// Explored share of the grid, 0..=100.
    pub fn explored_percent(&self) -> f32 {
        100.0 * self.revealed as f32 / (FOG_N * FOG_N) as f32
    }

    pub fn to_json(&self) -> String {
        let cells = self
            .cells
            .iter()
            .enumerate()
            .filter(|(_, r)| **r)
            .map(|(i, _)| i as u32)
            .collect();
        serde_json::to_string(&FogFile {
            v: 1,
            n: FOG_N,
            cells,
        })
        .unwrap_or_default()
    }

    /// Load from JSON. Malformed input or a different grid size yields an empty fog.
    pub fn from_json(raw: &str) -> Self {
        let mut fog = Self::default();
        if let Ok(file) = serde_json::from_str::<FogFile>(raw) {
            if file.n == FOG_N {
                for i in file.cells {
                    let i = i as usize;
                    if i < fog.cells.len() && !fog.cells[i] {
                        fog.cells[i] = true;
                        fog.revealed += 1;
                    }
                }
            }
        }
        fog
    }
}

/// Where the fog persists. Mirrors KeybindStore:
/// - UserDir: powrush_world_map_fog.json in the user dir (the running client).
/// - File(path): one explicit file, used only by that App.
/// - Disabled: no disk reads or writes at all.
///
/// Unit-test builds default to Disabled, so no test reads or writes $HOME or races on
/// POWRUSH_USER_DIR. A disk test inserts its own unique temp File.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct MapFogStore(pub MapFogStoreTarget);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MapFogStoreTarget {
    UserDir,
    File(std::path::PathBuf),
    Disabled,
}

impl Default for MapFogStore {
    fn default() -> Self {
        if cfg!(test) {
            Self(MapFogStoreTarget::Disabled)
        } else {
            Self(MapFogStoreTarget::UserDir)
        }
    }
}

impl MapFogStore {
    fn read_raw(&self) -> Option<String> {
        match &self.0 {
            MapFogStoreTarget::UserDir => shared::user_persist::read_named(FOG_FILE).ok(),
            MapFogStoreTarget::File(path) => std::fs::read_to_string(path).ok(),
            MapFogStoreTarget::Disabled => None,
        }
    }

    fn write_raw(&self, raw: String) -> std::io::Result<()> {
        match &self.0 {
            MapFogStoreTarget::UserDir => shared::user_persist::write_named(FOG_FILE, raw),
            MapFogStoreTarget::File(path) => std::fs::write(path, raw),
            MapFogStoreTarget::Disabled => Ok(()),
        }
    }

    pub fn enabled(&self) -> bool {
        self.0 != MapFogStoreTarget::Disabled
    }
}

// --- State -----------------------------------------------------------------------------------

/// Minimap and World Map state.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct MapState {
    /// Zoom index into ZOOM_HALF.
    pub zoom: usize,
    pub world_open: bool,
    /// Waypoint ping in world (x, z).
    pub waypoint: Option<Vec2>,
    /// Player position (x, z) and arrow angle, updated from the player transform.
    pub player: Vec2,
    pub arrow: f32,
    pub place: PlaceId,
    /// Seconds since the last fog save.
    save_clock: f32,
    dirty: bool,
}

impl Default for MapState {
    fn default() -> Self {
        Self {
            zoom: 1,
            world_open: false,
            waypoint: None,
            player: Vec2::ZERO,
            arrow: std::f32::consts::PI,
            place: PlaceId::Sanctuary,
            save_clock: 0.0,
            dirty: false,
        }
    }
}

impl MapState {
    pub fn zoom_in(&mut self) {
        self.zoom = self.zoom.saturating_sub(1);
    }

    pub fn zoom_out(&mut self) {
        self.zoom = (self.zoom + 1).min(ZOOM_HALF.len() - 1);
    }

    pub fn mini_view(&self) -> MapView {
        MapView {
            center: self.player,
            half: ZOOM_HALF[self.zoom.min(ZOOM_HALF.len() - 1)],
        }
    }

    /// Place a waypoint, or clear it when the click lands within 3 m of the current one.
    pub fn place_waypoint(&mut self, p: Vec2) {
        let p = p.clamp(Vec2::splat(-MAP_HALF), Vec2::splat(MAP_HALF));
        if self.waypoint.is_some_and(|w| w.distance(p) <= 3.0) {
            self.waypoint = None;
        } else {
            self.waypoint = Some(p);
        }
    }

    pub fn toggle_world(&mut self) {
        self.world_open = !self.world_open;
    }
}

/// Landmark kinds and their blip look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LandmarkKind {
    QuestGiver,
    Forge,
    OreVein,
    Grove,
    Sentry,
    Heart,
    Beacon,
    Gate,
    /// HUB-MAP-QUEST-PINS-1: live capital hub quest objective, or the hub liaison
    /// when its quest is ready to offer or ready to turn in.
    Quest,
    /// UNBOUND-CAMP-1: the canon Unbound camp on the fractured Earth fringe (Depths only).
    UnboundCamp,
}

impl LandmarkKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::QuestGiver => "Warden Vance  !",
            Self::Forge => "Forge",
            Self::OreVein => "Ore Vein",
            Self::Grove => "Glow Grove",
            Self::Sentry => "Threshold Sentry",
            Self::Heart => "Sanctuary Heart",
            Self::Beacon => "Reach Beacon",
            Self::Gate => "Reach Gate",
            Self::Quest => "Quest Objective",
            Self::UnboundCamp => "Unbound Camp",
        }
    }

    fn glyph(self) -> &'static str {
        match self {
            Self::QuestGiver => "!",
            Self::Forge => "F",
            Self::OreVein => "o",
            Self::Grove => "*",
            Self::Sentry => "x",
            Self::Heart => "@",
            Self::Beacon => "O",
            Self::Gate => "#",
            Self::Quest => "!",
            Self::UnboundCamp => "U",
        }
    }

    fn color(self) -> Color {
        match self {
            Self::QuestGiver => Color::srgb(1.0, 0.84, 0.25),
            Self::Forge => Color::srgb(1.0, 0.58, 0.22),
            Self::OreVein => Color::srgb(0.72, 0.80, 0.95),
            Self::Grove => Color::srgb(0.55, 0.95, 0.70),
            Self::Sentry => Color::srgb(0.95, 0.22, 0.26),
            Self::Heart => GOLD_SOFT,
            Self::Beacon => PURPLE_TRIM,
            Self::Gate => Color::srgb(0.80, 0.70, 1.0),
            Self::Quest => QUEST_PIN,
            Self::UnboundCamp => UNBOUND_CAMP_PIN,
        }
    }
}

/// HUB-MAP-QUEST-PINS-1: bright cyan quest pin, distinct from the gold liaison ring.
const QUEST_PIN: Color = Color::srgb(0.35, 0.95, 1.0);

/// UNBOUND-CAMP-1: deep crimson camp pin.
const UNBOUND_CAMP_PIN: Color = Color::srgb(0.95, 0.30, 0.38);

/// HUB-MAP-QUEST-PINS-1: World Map legend label for a landmark in the current place.
/// The four capital hubs name their own core, liaison and return pad.
pub fn legend_label(kind: LandmarkKind, place: PlaceId) -> &'static str {
    match (place, kind) {
        (PlaceId::TheWell, LandmarkKind::Heart) => "Prism Basin",
        (PlaceId::TheWell, LandmarkKind::Beacon) => "Choir Liaison",
        (PlaceId::Taun, LandmarkKind::Heart) => "Nexus Core",
        (PlaceId::Taun, LandmarkKind::Beacon) => "Relay Captain",
        (PlaceId::BroodSpire, LandmarkKind::Heart) => "Brood Core",
        (PlaceId::BroodSpire, LandmarkKind::Beacon) => "Dominion Commander",
        (PlaceId::StalactiteCity, LandmarkKind::Heart) => "Hollows Core",
        (PlaceId::StalactiteCity, LandmarkKind::Beacon) => "Frame Steward",
        (
            PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity,
            LandmarkKind::Gate,
        ) => "Return Pad",
        _ => kind.label(),
    }
}

/// Marker on a World Map legend label that names a landmark kind.
#[derive(Component, Debug, Clone, Copy)]
struct LegendLabel(LandmarkKind);

/// HUB-MAP-QUEST-PINS-1: one capital hub quest as the map needs it.
struct HubQuestView {
    phase: crate::starting_quests::QuestPhase,
    spots: [[f32; 2]; 3],
    inspected: [bool; 3],
    liaison: [f32; 2],
}

fn hub_quest_view(
    place: PlaceId,
    quests: &crate::starting_quests::StartingQuestState,
) -> Option<HubQuestView> {
    let inspected = |f: &dyn Fn(usize) -> bool| [f(0), f(1), f(2)];
    match place {
        PlaceId::TheWell => Some(HubQuestView {
            phase: quests.well_phase,
            spots: crate::quest_the_well::STATION_SPOTS,
            inspected: inspected(&|i| quests.well_station_inspected(i)),
            liaison: crate::the_well_hub::LIAISON_PLINTH_SPOT,
        }),
        PlaceId::Taun => Some(HubQuestView {
            phase: quests.taun_phase,
            spots: crate::quest_taun::BEACON_SPOTS,
            inspected: inspected(&|i| quests.taun_beacon_inspected(i)),
            liaison: crate::taun_hub::LIAISON_DAIS_SPOT,
        }),
        PlaceId::BroodSpire => Some(HubQuestView {
            phase: quests.tbs_phase,
            spots: crate::quest_tbs::NODE_SPOTS,
            inspected: inspected(&|i| quests.tbs_node_inspected(i)),
            liaison: crate::brood_spire_hub::COMMAND_DAIS_SPOT,
        }),
        PlaceId::StalactiteCity => Some(HubQuestView {
            phase: quests.stalactite_phase,
            spots: crate::quest_stalactite::STATION_SPOTS,
            inspected: inspected(&|i| quests.stalactite_station_inspected(i)),
            liaison: crate::stalactite_city_hub::STEWARD_DAIS_SPOT,
        }),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Landmark {
    pub kind: LandmarkKind,
    pub pos: Vec2,
}

/// Live landmarks gathered each frame.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct LandmarkCache(pub Vec<Landmark>);

// --- Markers ---------------------------------------------------------------------------------

#[derive(Component)]
pub(crate) struct MinimapRoot;
#[derive(Component)]
struct MinimapView;
#[derive(Component)]
pub(crate) struct WorldMapRoot;
#[derive(Component)]
pub(crate) struct WorldMapView;
#[derive(Component, Clone, Copy)]
struct TerrainCell {
    world: bool,
    ix: usize,
    iz: usize,
}
#[derive(Component, Clone, Copy)]
struct BlipSlot {
    world: bool,
    idx: usize,
}
#[derive(Component, Clone, Copy)]
struct PlayerArrow {
    world: bool,
}
#[derive(Component, Clone, Copy)]
struct WaypointMark {
    world: bool,
}
#[derive(Component)]
pub(crate) struct ZoneLabel;
#[derive(Component)]
struct CoordLabel;
#[derive(Component)]
struct MiniExploredLabel;
#[derive(Component)]
struct WorldExploredLabel;
#[derive(Component)]
struct WorldProgressFill;
#[derive(Component)]
struct WorldWaypointLabel;
#[derive(Component)]
struct ZoomInBtn;
#[derive(Component)]
struct ZoomOutBtn;
#[derive(Component)]
pub(crate) struct WorldCloseBtn;
#[derive(Component)]
pub(crate) struct WorldMapTitle;
#[derive(Component, Clone, Copy)]
pub(crate) struct WorldHubPinBtn(pub(crate) PlaceId);

fn place_name(place: PlaceId) -> &'static str {
    match place {
        PlaceId::Sanctuary => "Sanctuary",
        PlaceId::Heartwood => "Heartwood",
        PlaceId::Depths => "Depths",
        PlaceId::TheWell => "The Well",
        PlaceId::Taun => "TAUN",
        PlaceId::BroodSpire => "TBS",
        PlaceId::StalactiteCity => "Stalactite City",
    }
}

fn cell_node(side: f32, n: usize) -> Node {
    let c = side / n as f32;
    Node {
        position_type: PositionType::Absolute,
        width: Val::Px(c + 0.5),
        height: Val::Px(c + 0.5),
        ..default()
    }
}

fn spawn_cells(p: &mut ChildSpawnerCommands, side: f32, n: usize, world: bool) {
    let c = side / n as f32;
    for iz in 0..n {
        for ix in 0..n {
            p.spawn((
                TerrainCell { world, ix, iz },
                Node {
                    left: Val::Px(ix as f32 * c),
                    top: Val::Px(iz as f32 * c),
                    ..cell_node(side, n)
                },
                BackgroundColor(T_FOG_MINI),
            ));
        }
    }
}

fn spawn_blips(p: &mut ChildSpawnerCommands, world: bool, size: f32) {
    for idx in 0..BLIPS {
        p.spawn((
            BlipSlot { world, idx },
            Node {
                position_type: PositionType::Absolute,
                width: Val::Px(size),
                height: Val::Px(size),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            Visibility::Hidden,
            Text::new(""),
            ui_kit::font(if world { 20.0 } else { 15.0 }),
            TextColor(GOLD),
            TextLayout::justify(Justify::Center),
        ));
    }
}

fn spawn_arrow(p: &mut ChildSpawnerCommands, world: bool, size: f32) {
    p.spawn((
        PlayerArrow { world },
        Node {
            position_type: PositionType::Absolute,
            width: Val::Px(size),
            height: Val::Px(size),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        UiTransform::IDENTITY,
        Text::new("^"),
        ui_kit::font(if world { 34.0 } else { 28.0 }),
        TextColor(Color::srgb(1.0, 0.97, 0.86)),
    ));
}

fn spawn_waypoint(p: &mut ChildSpawnerCommands, world: bool, size: f32) {
    p.spawn((
        WaypointMark { world },
        Node {
            position_type: PositionType::Absolute,
            width: Val::Px(size),
            height: Val::Px(size),
            border: UiRect::all(Val::Px(2.0)),
            border_radius: BorderRadius::all(Val::Percent(50.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor::all(GOLD_SOFT),
        BackgroundColor(Color::srgba(0.86, 0.70, 0.32, 0.25)),
        Visibility::Hidden,
    ))
    .with_children(|w| {
        w.spawn((
            Text::new("+"),
            ui_kit::font(if world { 16.0 } else { 12.0 }),
            TextColor(GOLD_SOFT),
        ));
    });
}

fn button_node(w: f32, h: f32) -> Node {
    Node {
        width: Val::Px(w),
        height: Val::Px(h),
        border: UiRect::all(Val::Px(1.5)),
        border_radius: BorderRadius::all(Val::Px(5.0)),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    }
}

pub(crate) fn spawn_maps(mut commands: Commands) {
    // Corner minimap.
    commands
        .spawn((
            MinimapRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(12.0),
                right: Val::Px(14.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(6.0)),
                border: UiRect::all(Val::Px(2.0)),
                border_radius: BorderRadius::all(Val::Px(10.0)),
                row_gap: Val::Px(4.0),
                ..default()
            },
            BackgroundColor(FRAME_BG),
            BorderColor::all(GOLD),
            crate::ui_theme::RaceChrome,
            GlobalZIndex(40),
            Visibility::Hidden,
        ))
        .with_children(|root| {
            root.spawn((Node {
                width: Val::Px(MINI_SIDE),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                padding: UiRect::horizontal(Val::Px(4.0)),
                ..default()
            },))
                .with_children(|h| {
                    h.spawn((
                        ZoneLabel,
                        Text::new("Sanctuary"),
                        ui_kit::font(18.0),
                        TextColor(GOLD_SOFT),
                    ));
                    h.spawn((
                        MiniExploredLabel,
                        Text::new("Explored 0%"),
                        ui_kit::font(13.0),
                        TextColor(TEXT_DIM),
                    ));
                });
            root.spawn((
                MinimapView,
                bevy::ui_widgets::Button,
                Node {
                    width: Val::Px(MINI_SIDE),
                    height: Val::Px(MINI_SIDE),
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(6.0)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BorderColor::all(PURPLE_TRIM),
                BackgroundColor(T_FOG_MINI),
            ))
            .with_children(|v| {
                spawn_cells(v, MINI_SIDE, MINI_N, false);
                spawn_blips(v, false, 16.0);
                spawn_waypoint(v, false, 18.0);
                spawn_arrow(v, false, 20.0);
            });
            root.spawn((Node {
                width: Val::Px(MINI_SIDE),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            },))
                .with_children(|f| {
                    f.spawn((
                        ZoomInBtn,
                        bevy::ui_widgets::Button,
                        button_node(24.0, 22.0),
                        BackgroundColor(PURPLE_BTN),
                        BorderColor::all(GOLD),
                    ))
                    .with_children(|b| {
                        b.spawn((Text::new("+"), ui_kit::font(16.0), TextColor(GOLD_SOFT)));
                    });
                    f.spawn((
                        CoordLabel,
                        Text::new("X 0.0   Z 0.0"),
                        ui_kit::font(14.0),
                        TextColor(TEXT_MAIN),
                    ));
                    f.spawn((
                        ZoomOutBtn,
                        bevy::ui_widgets::Button,
                        button_node(24.0, 22.0),
                        BackgroundColor(PURPLE_BTN),
                        BorderColor::all(GOLD),
                    ))
                    .with_children(|b| {
                        b.spawn((Text::new("-"), ui_kit::font(16.0), TextColor(GOLD_SOFT)));
                    });
                });
            root.spawn((
                Text::new("Y / click map: World Map"),
                ui_kit::font(11.0),
                TextColor(TEXT_DIM),
            ));
        });

    // Full World Map overlay.
    commands
        .spawn((
            WorldMapRoot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(SCRIM),
            GlobalZIndex(LIVED_UI_Z_LEDGER + 2),
            Visibility::Hidden,
        ))
        .with_children(|scrim| {
            scrim
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(Val::Px(14.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        border_radius: BorderRadius::all(Val::Px(12.0)),
                        row_gap: Val::Px(8.0),
                        ..default()
                    },
                    BackgroundColor(PANEL_BG),
                    BorderColor::all(GOLD),
                ))
                .with_children(|panel| {
                    panel
                        .spawn((Node {
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            ..default()
                        },))
                        .with_children(|h| {
                            h.spawn((
                                WorldMapTitle,
                                Text::new("WORLD MAP  \u{00B7}  SANCTUARY"),
                                ui_kit::font(24.0),
                                TextColor(GOLD_SOFT),
                            ));
                            h.spawn((
                                WorldCloseBtn,
                                bevy::ui_widgets::Button,
                                Node {
                                    padding: UiRect::axes(Val::Px(10.0), Val::Px(3.0)),
                                    border: UiRect::all(Val::Px(1.5)),
                                    border_radius: BorderRadius::all(Val::Px(5.0)),
                                    margin: UiRect::left(Val::Px(24.0)),
                                    ..default()
                                },
                                BackgroundColor(PURPLE_BTN),
                                BorderColor::all(GOLD),
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    Text::new("Close \u{00B7} Esc"),
                                    ui_kit::font(14.0),
                                    TextColor(GOLD_SOFT),
                                ));
                            });
                        });
                    panel
                        .spawn((Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(8.0),
                            ..default()
                        },))
                        .with_children(|hubs| {
                            hubs.spawn((
                                Text::new("CAPITAL HUBS:"),
                                ui_kit::font(13.0),
                                TextColor(TEXT_DIM),
                            ));
                            for hub in WORLD_MAP_HUB_PINS {
                                let accent = if hub == PlaceId::TheWell {
                                    Color::srgb(0.22, 0.88, 1.00)
                                } else if hub == PlaceId::Taun {
                                    Color::srgb(0.62, 0.42, 0.98)
                                } else if hub == PlaceId::BroodSpire {
                                    Color::srgb(0.92, 0.24, 0.56)
                                } else if hub == PlaceId::StalactiteCity {
                                    Color::srgb(0.96, 0.66, 0.24)
                                } else {
                                    GOLD
                                };
                                hubs.spawn((
                                    WorldHubPinBtn(hub),
                                    bevy::ui_widgets::Button,
                                    Node {
                                        padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                                        border: UiRect::all(Val::Px(1.5)),
                                        border_radius: BorderRadius::all(Val::Px(6.0)),
                                        ..default()
                                    },
                                    BackgroundColor(PURPLE_BTN),
                                    BorderColor::all(accent),
                                ))
                                .with_children(|b| {
                                    b.spawn((
                                        Text::new(place_name(hub)),
                                        ui_kit::font(13.0),
                                        TextColor(GOLD_SOFT),
                                    ));
                                });
                            }
                        });
                    panel
                        .spawn((Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(14.0),
                            ..default()
                        },))
                        .with_children(|body| {
                            body.spawn((
                                WorldMapView,
                                bevy::ui_widgets::Button,
                                RelativeCursorPosition::default(),
                                Node {
                                    width: Val::Px(WORLD_SIDE),
                                    height: Val::Px(WORLD_SIDE),
                                    border: UiRect::all(Val::Px(1.5)),
                                    border_radius: BorderRadius::all(Val::Px(6.0)),
                                    overflow: Overflow::clip(),
                                    ..default()
                                },
                                BorderColor::all(PURPLE_TRIM),
                                BackgroundColor(T_FOG_WORLD),
                            ))
                            .with_children(|v| {
                                spawn_cells(v, WORLD_SIDE, WORLD_N, true);
                                spawn_blips(v, true, 22.0);
                                spawn_waypoint(v, true, 26.0);
                                spawn_arrow(v, true, 26.0);
                            });
                            body.spawn((
                                Node {
                                    width: Val::Px(190.0),
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(5.0),
                                    padding: UiRect::all(Val::Px(10.0)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    border_radius: BorderRadius::all(Val::Px(6.0)),
                                    ..default()
                                },
                                BackgroundColor(FRAME_BG),
                                BorderColor::all(PURPLE_TRIM),
                            ))
                            .with_children(|l| {
                                l.spawn((
                                    Text::new("LEGEND"),
                                    ui_kit::font(16.0),
                                    TextColor(GOLD_SOFT),
                                ));
                                let mut row =
                                    |glyph: &str, color: Color, label: &str, kind: Option<LandmarkKind>| {
                                    l.spawn((Node {
                                        flex_direction: FlexDirection::Row,
                                        column_gap: Val::Px(8.0),
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },))
                                        .with_children(|r| {
                                            r.spawn((Node {
                                                width: Val::Px(18.0),
                                                justify_content: JustifyContent::Center,
                                                ..default()
                                            },))
                                                .with_children(|g| {
                                                    g.spawn((
                                                        Text::new(glyph),
                                                        ui_kit::font(15.0),
                                                        TextColor(color),
                                                    ));
                                                });
                                            let mut t = r.spawn((
                                                Text::new(label),
                                                ui_kit::font(14.0),
                                                TextColor(TEXT_MAIN),
                                            ));
                                            if let Some(k) = kind {
                                                t.insert(LegendLabel(k));
                                            }
                                        });
                                };
                                row("^", Color::srgb(1.0, 0.97, 0.86), "You", None);
                                for k in [
                                    LandmarkKind::QuestGiver,
                                    LandmarkKind::Forge,
                                    LandmarkKind::OreVein,
                                    LandmarkKind::Grove,
                                    LandmarkKind::Sentry,
                                    LandmarkKind::Heart,
                                    LandmarkKind::Beacon,
                                    LandmarkKind::Gate,
                                ] {
                                    row(k.glyph(), k.color(), k.label(), Some(k));
                                }
                                row("!", QUEST_PIN, "Quest Objective", None);
                                row("+", GOLD_SOFT, "Waypoint Ping", None);
                                l.spawn((Node {
                                    height: Val::Px(6.0),
                                    ..default()
                                },));
                                for (c, label) in [
                                    (T_PLAZA, "Cobble plaza"),
                                    (T_ROCK, "Rocky rim / ore"),
                                    (T_FOREST, "Forest groves"),
                                    (T_WATER, "Moat water"),
                                    (T_FOG_WORLD, "Unexplored"),
                                ] {
                                    l.spawn((Node {
                                        flex_direction: FlexDirection::Row,
                                        column_gap: Val::Px(8.0),
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },))
                                        .with_children(|r| {
                                            r.spawn((
                                                Node {
                                                    width: Val::Px(14.0),
                                                    height: Val::Px(14.0),
                                                    border: UiRect::all(Val::Px(1.0)),
                                                    margin: UiRect::left(Val::Px(2.0)),
                                                    ..default()
                                                },
                                                BackgroundColor(c),
                                                BorderColor::all(TEXT_DIM),
                                            ));
                                            r.spawn((
                                                Text::new(label),
                                                ui_kit::font(13.0),
                                                TextColor(TEXT_DIM),
                                            ));
                                        });
                                }
                            });
                        });
                    panel
                        .spawn((Node {
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(4.0),
                            ..default()
                        },))
                        .with_children(|f| {
                            f.spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Px(10.0),
                                    border: UiRect::all(Val::Px(1.0)),
                                    border_radius: BorderRadius::all(Val::Px(5.0)),
                                    ..default()
                                },
                                BackgroundColor(FRAME_BG),
                                BorderColor::all(PURPLE_TRIM),
                            ))
                            .with_children(|bar| {
                                bar.spawn((
                                    WorldProgressFill,
                                    Node {
                                        width: Val::Percent(0.0),
                                        height: Val::Percent(100.0),
                                        border_radius: BorderRadius::all(Val::Px(5.0)),
                                        ..default()
                                    },
                                    BackgroundColor(GOLD),
                                ));
                            });
                            f.spawn((Node {
                                justify_content: JustifyContent::SpaceBetween,
                                ..default()
                            },))
                                .with_children(|t| {
                                    t.spawn((
                                        WorldExploredLabel,
                                        Text::new("Explored 0%"),
                                        ui_kit::font(15.0),
                                        TextColor(GOLD_SOFT),
                                    ));
                                    t.spawn((
                                        WorldWaypointLabel,
                                        Text::new("Click the map to place a Waypoint Ping"),
                                        ui_kit::font(14.0),
                                        TextColor(TEXT_DIM),
                                    ));
                                });
                        });
                });
        });
}

// --- Systems ---------------------------------------------------------------------------------

#[derive(bevy::ecs::system::SystemParam)]
struct Gates<'w> {
    door: Option<Res<'w, LaunchDoor>>,
    label: Option<Res<'w, HouseLabel>>,
    keybinds: Option<Res<'w, KeybindPanel>>,
}

impl Gates<'_> {
    /// In the yard with no menu capturing keys.
    fn in_yard(&self) -> bool {
        self.door
            .as_deref()
            .is_none_or(|d| *d == LaunchDoor::InYard)
            && !self.label.as_deref().is_some_and(|l| l.settings_open)
    }

    fn blocked(&self) -> bool {
        !self.in_yard()
            || self.keybinds.as_deref().is_some_and(|k| {
                k.open && !matches!(k.capture, crate::keybind_remap::CaptureState::Idle)
            })
    }
}

fn load_boot_fog(store: Res<MapFogStore>, mut fog: ResMut<WorldMapFog>) {
    if let Some(raw) = store.read_raw() {
        *fog = WorldMapFog::from_json(&raw);
    }
}

/// Read the live player transform (position + facing); fall back to the presence resource.
fn track_player(
    player: Query<&Transform, With<HumanPresence>>,
    presence: Option<Res<SoftPresence>>,
    travel: Option<Res<HexTravelState>>,
    mut state: ResMut<MapState>,
    mut fog: ResMut<WorldMapFog>,
) {
    let (pos, fwd) = if let Some(tf) = player.iter().next() {
        let f = tf.rotation * Vec3::Z;
        (tf.translation, Vec2::new(f.x, f.z))
    } else if let Some(p) = presence.as_deref() {
        (p.position, Vec2::ZERO)
    } else {
        return;
    };
    state.player = Vec2::new(pos.x, pos.z);
    if fwd.length_squared() > 1e-6 {
        state.arrow = arrow_angle(fwd.x, fwd.y);
    }
    if let Some(t) = travel.as_deref() {
        state.place = t.current;
    }
    if state.place == PlaceId::Sanctuary && fog.reveal_around(pos.x, pos.z) > 0 {
        state.dirty = true;
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct LandmarkSources<'w, 's> {
    givers: Query<'w, 's, &'static Transform, With<QuestGiver>>,
    anvils: Query<'w, 's, &'static Transform, With<ForgeAnvil>>,
    veins: Query<'w, 's, &'static Transform, With<OreVein>>,
    groves: Query<'w, 's, &'static Transform, With<MercyHarvestNode>>,
    sentries: Query<'w, 's, &'static Transform, With<Droid>>,
}

fn gather_landmarks(
    src: LandmarkSources,
    state: Res<MapState>,
    quests: Option<Res<crate::starting_quests::StartingQuestState>>,
    mut cache: ResMut<LandmarkCache>,
) {
    let mut out = Vec::new();
    let mut push = |kind: LandmarkKind, t: &Transform| {
        out.push(Landmark {
            kind,
            pos: Vec2::new(t.translation.x, t.translation.z),
        });
    };
    for t in &src.givers {
        push(LandmarkKind::QuestGiver, t);
    }
    for t in &src.anvils {
        push(LandmarkKind::Forge, t);
    }
    for t in &src.veins {
        push(LandmarkKind::OreVein, t);
    }
    // HUB-MAP-QUEST-PINS-1: the Sanctuary glow groves stay spawned but hidden in the
    // capital hubs, so their blips are gathered only where the groves are shown.
    if !crate::stalactite_city_hub::hides_sanctuary_scenery(state.place) {
        for t in &src.groves {
            push(LandmarkKind::Grove, t);
        }
    }
    // HUB-MINIMAP-RENDER-1 r2: the Threshold Sentry (Droid) stays spawned but hidden
    // outside Heartwood, so its blip is gathered only where the sentry is present.
    if crate::combat_core::predator_present(state.place) {
        for t in &src.sentries {
            push(LandmarkKind::Sentry, t);
        }
    }
    // Heartwood and Depths share the Sanctuary surrounds, so they carry its fixed landmarks.
    if matches!(
        state.place,
        PlaceId::Sanctuary | PlaceId::Heartwood | PlaceId::Depths
    ) {
        out.push(Landmark {
            kind: LandmarkKind::Heart,
            pos: Vec2::ZERO,
        });
        let b = crate::homeland::BEACON_SPOT;
        let g = crate::homeland::GATE_SPOT;
        out.push(Landmark {
            kind: LandmarkKind::Beacon,
            pos: Vec2::new(b[0], b[1]),
        });
        out.push(Landmark {
            kind: LandmarkKind::Gate,
            pos: Vec2::new(g[0], g[1]),
        });
    }
    // UNBOUND-CAMP-1: the Unbound camp landmark reads on the Depths minimap and World Map.
    if state.place == PlaceId::Depths {
        let c = crate::unbound_camp::CAMP_CENTER;
        out.push(Landmark {
            kind: LandmarkKind::UnboundCamp,
            pos: Vec2::new(c[0], c[1]),
        });
    }
    if state.place == PlaceId::TheWell {
        let w = crate::the_well_hub::WELL_CENTER;
        let r = crate::the_well_hub::RETURN_PAD_SPOT;
        let l = crate::the_well_hub::LIAISON_PLINTH_SPOT;
        out.push(Landmark {
            kind: LandmarkKind::Heart,
            pos: Vec2::new(w[0], w[1]),
        });
        out.push(Landmark {
            kind: LandmarkKind::Gate,
            pos: Vec2::new(r[0], r[1]),
        });
        out.push(Landmark {
            kind: LandmarkKind::Beacon,
            pos: Vec2::new(l[0], l[1]),
        });
    } else if state.place == PlaceId::Taun {
        let c = crate::taun_hub::CORE_CENTER;
        let r = crate::taun_hub::RETURN_PAD_SPOT;
        let l = crate::taun_hub::LIAISON_DAIS_SPOT;
        out.push(Landmark {
            kind: LandmarkKind::Heart,
            pos: Vec2::new(c[0], c[1]),
        });
        out.push(Landmark {
            kind: LandmarkKind::Gate,
            pos: Vec2::new(r[0], r[1]),
        });
        out.push(Landmark {
            kind: LandmarkKind::Beacon,
            pos: Vec2::new(l[0], l[1]),
        });
    } else if state.place == PlaceId::BroodSpire {
        let c = crate::brood_spire_hub::CORE_CENTER;
        let r = crate::brood_spire_hub::RETURN_PAD_SPOT;
        let l = crate::brood_spire_hub::COMMAND_DAIS_SPOT;
        out.push(Landmark {
            kind: LandmarkKind::Heart,
            pos: Vec2::new(c[0], c[1]),
        });
        out.push(Landmark {
            kind: LandmarkKind::Gate,
            pos: Vec2::new(r[0], r[1]),
        });
        out.push(Landmark {
            kind: LandmarkKind::Beacon,
            pos: Vec2::new(l[0], l[1]),
        });
    } else if state.place == PlaceId::StalactiteCity {
        let c = crate::stalactite_city_hub::CORE_CENTER;
        let r = crate::stalactite_city_hub::RETURN_PAD_SPOT;
        let l = crate::stalactite_city_hub::STEWARD_DAIS_SPOT;
        out.push(Landmark {
            kind: LandmarkKind::Heart,
            pos: Vec2::new(c[0], c[1]),
        });
        out.push(Landmark {
            kind: LandmarkKind::Gate,
            pos: Vec2::new(r[0], r[1]),
        });
        out.push(Landmark {
            kind: LandmarkKind::Beacon,
            pos: Vec2::new(l[0], l[1]),
        });
    }
    // HUB-MAP-QUEST-PINS-1: live hub quest pins. While the hub quest is active,
    // each uninspected station carries a quest pin. Before accepting and once all
    // stations are inspected, the pin sits on the hub liaison instead.
    if let Some(view) = quests
        .as_deref()
        .and_then(|q| hub_quest_view(state.place, q))
    {
        use crate::starting_quests::QuestPhase;
        let pin = |p: [f32; 2]| Landmark {
            kind: LandmarkKind::Quest,
            pos: Vec2::new(p[0], p[1]),
        };
        match view.phase {
            QuestPhase::Active => {
                for (i, spot) in view.spots.iter().enumerate() {
                    if !view.inspected[i] {
                        out.push(pin(*spot));
                    }
                }
            }
            QuestPhase::Available | QuestPhase::ReadyToTurnIn => {
                out.retain(|l| {
                    !(l.kind == LandmarkKind::Beacon
                        && l.pos == Vec2::new(view.liaison[0], view.liaison[1]))
                });
                out.push(pin(view.liaison));
            }
            QuestPhase::AllCompleted => {}
        }
    }
    if cache.0 != out {
        cache.0 = out;
    }
}

fn map_keys(
    gates: Gates,
    kb: Option<ResMut<ButtonInput<KeyCode>>>,
    binds: Option<Res<crate::keybind_remap::KeybindMap>>,
    mut state: ResMut<MapState>,
) {
    let Some(mut kb) = kb else {
        return;
    };
    if state.world_open && !gates.in_yard() {
        state.world_open = false;
    }
    if state.world_open && kb.just_pressed(KeyCode::Escape) {
        state.world_open = false;
        kb.reset(KeyCode::Escape);
        return;
    }
    // If the player rebound a listed action onto Y, that action keeps Y and the map
    // stays reachable by clicking the minimap: never silently clobber a live bind.
    let claimed = binds.as_deref().is_some_and(map_key_claimed);
    if kb.just_pressed(MAP_KEY) && !claimed && (!gates.blocked() || state.world_open) {
        state.toggle_world();
    }
}

/// True when a listed Keybinds action currently holds the map key.
pub fn map_key_claimed(map: &crate::keybind_remap::KeybindMap) -> bool {
    crate::keybind_remap::KeybindAction::ALL
        .iter()
        .any(|a| map.key(*a) == MAP_KEY)
}

fn map_clicks(
    mut state: ResMut<MapState>,
    mut travel: Option<ResMut<HexTravelState>>,
    mut bind: Option<ResMut<crate::lived_hour_bind::LivedHourBind>>,
    mut embassy: Option<ResMut<crate::embassy::EmbassyYard>>,
    hour: Option<Res<crate::hour_sacred::HourSacred>>,
    mini: Query<(), (Added<Pressed>, With<MinimapView>)>,
    zin: Query<(), (Added<Pressed>, With<ZoomInBtn>)>,
    zout: Query<(), (Added<Pressed>, With<ZoomOutBtn>)>,
    close: Query<(), (Added<Pressed>, With<WorldCloseBtn>)>,
    hubs: Query<&WorldHubPinBtn, Added<Pressed>>,
    world: Query<&RelativeCursorPosition, (Added<Pressed>, With<WorldMapView>)>,
) {
    if !zin.is_empty() {
        state.zoom_in();
    }
    if !zout.is_empty() {
        state.zoom_out();
    }
    if !mini.is_empty() && !state.world_open {
        state.world_open = true;
    }
    if !close.is_empty() {
        state.world_open = false;
    }
    if let Some(pin) = hubs.iter().next() {
        let dest = pin.0;
        // Same live Settled + book gate as Places confirm_leave. A missing
        // LivedHourBind never writes travel.current directly.
        let settled = hour.as_deref().is_some_and(|h| h.complete);
        let book = hour.as_deref().is_some_and(|h| h.hour_three_complete);
        let allowed = match (travel.as_deref(), bind.as_deref()) {
            (Some(travel), Some(_)) => {
                shared::hex_travel::confirm_leave(settled, book, travel.current, dest).is_ok()
            }
            _ => false,
        };
        if allowed {
            if let (Some(mut travel), Some(mut bind)) = (travel.take(), bind.take()) {
                crate::hex_travel::apply_place(
                    &mut travel,
                    &mut bind,
                    embassy.as_deref_mut(),
                    dest,
                    book,
                );
            }
            state.place = dest;
            state.world_open = false;
        }
    }
    if state.world_open {
        for cursor in &world {
            if let Some(n) = cursor.normalized {
                let uv = n + Vec2::splat(0.5);
                if MapView::contains_uv(uv) {
                    let p = MapView::full().unproject(uv);
                    state.place_waypoint(p);
                }
            }
        }
    }
}

fn persist_fog(
    time: Res<Time>,
    store: Res<MapFogStore>,
    fog: Res<WorldMapFog>,
    mut state: ResMut<MapState>,
) {
    if !state.dirty || !store.enabled() {
        return;
    }
    state.save_clock += time.delta_secs();
    if state.save_clock < 2.0 {
        return;
    }
    state.save_clock = 0.0;
    state.dirty = false;
    if let Err(e) = store.write_raw(fog.to_json()) {
        warn!("map fog save failed: {e}");
    }
}

fn save_fog_on_exit(
    mut exits: MessageReader<AppExit>,
    store: Res<MapFogStore>,
    fog: Res<WorldMapFog>,
    state: Res<MapState>,
) {
    if exits.read().next().is_some() && state.dirty && store.enabled() {
        if let Err(e) = store.write_raw(fog.to_json()) {
            warn!("map fog save failed: {e}");
        }
    }
}

fn set_text(text: &mut Text, value: String) {
    if text.0 != value {
        text.0 = value;
    }
}

fn explored_line(fog: &WorldMapFog) -> String {
    format!("Explored {}%", fog.explored_percent().floor() as u32)
}

type RootsQ<'w, 's> = Query<
    'w,
    's,
    (&'static mut Visibility, Has<WorldMapRoot>),
    Or<(With<MinimapRoot>, With<WorldMapRoot>)>,
>;
type CellsQ<'w, 's> = Query<'w, 's, (&'static TerrainCell, &'static mut BackgroundColor)>;
type BlipsQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static BlipSlot,
        &'static mut Node,
        &'static mut Visibility,
        &'static mut Text,
        &'static mut TextColor,
    ),
    (
        Without<TerrainCell>,
        Without<MinimapRoot>,
        Without<WorldMapRoot>,
    ),
>;
type ArrowsQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static PlayerArrow,
        &'static mut Node,
        &'static mut UiTransform,
    ),
    (Without<BlipSlot>, Without<WaypointMark>),
>;
type MarksQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static WaypointMark,
        &'static mut Node,
        &'static mut Visibility,
    ),
    (
        Without<BlipSlot>,
        Without<PlayerArrow>,
        Without<MinimapRoot>,
        Without<WorldMapRoot>,
    ),
>;

#[derive(bevy::ecs::system::SystemParam)]
struct MapUi<'w, 's> {
    roots: RootsQ<'w, 's>,
    cells: CellsQ<'w, 's>,
    blips: BlipsQ<'w, 's>,
    arrows: ArrowsQ<'w, 's>,
    marks: MarksQ<'w, 's>,
}

fn sync_maps(
    gates: Gates,
    state: Res<MapState>,
    fog: Res<WorldMapFog>,
    cache: Res<LandmarkCache>,
    mut ui: MapUi,
) {
    let show_mini = gates.in_yard();
    for (mut vis, world) in &mut ui.roots {
        let want = if world {
            show_mini && state.world_open
        } else {
            show_mini
        };
        let want = if want {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if *vis != want {
            *vis = want;
        }
    }

    let mini = state.mini_view();
    let full = MapView::full();
    for (cell, mut bg) in &mut ui.cells {
        let (view, n, side_fog) = if cell.world {
            (full, WORLD_N, T_FOG_WORLD)
        } else {
            (mini, MINI_N, T_FOG_MINI)
        };
        let _ = side_fog;
        let uv = Vec2::new(
            (cell.ix as f32 + 0.5) / n as f32,
            (cell.iz as f32 + 0.5) / n as f32,
        );
        let w = view.unproject(uv);
        let color = if let Some(charted) = charted_floor_color(state.place, w.x, w.y) {
            charted
        } else if !fog.is_revealed(w.x, w.y) {
            if cell.world {
                T_FOG_WORLD
            } else {
                T_FOG_MINI
            }
        } else {
            terrain_at(w.x, w.y).color()
        };
        if bg.0 != color {
            bg.0 = color;
        }
    }

    // Visible landmarks: discovered (revealed cell) landmarks only. Charted places
    // (capital hubs, Heartwood, Depths) show every landmark of that place.
    let charted = place_is_charted(state.place);
    let visible: Vec<&Landmark> = cache
        .0
        .iter()
        .filter(|l| charted || fog.is_revealed(l.pos.x, l.pos.y))
        .collect();

    for (slot, mut node, mut vis, mut text, mut color) in &mut ui.blips {
        let view = if slot.world { full } else { mini };
        let side = if slot.world { WORLD_SIDE } else { MINI_SIDE };
        let size = if slot.world { 22.0 } else { 16.0 };
        let pick = visible
            .get(slot.idx)
            .filter(|l| slot.world || MapView::contains_uv(view.project(l.pos.x, l.pos.y)));
        match pick {
            Some(l) => {
                let uv = if slot.world {
                    view.project_clamped(l.pos.x, l.pos.y)
                } else {
                    view.project(l.pos.x, l.pos.y)
                };
                node.left = Val::Px(uv.x * side - size / 2.0);
                node.top = Val::Px(uv.y * side - size / 2.0);
                set_text(&mut text, l.kind.glyph().to_string());
                if color.0 != l.kind.color() {
                    color.0 = l.kind.color();
                }
                if *vis != Visibility::Inherited {
                    *vis = Visibility::Inherited;
                }
            }
            None => {
                if *vis != Visibility::Hidden {
                    *vis = Visibility::Hidden;
                }
            }
        }
    }

    for (arrow, mut node, mut tf) in &mut ui.arrows {
        let (view, side, size) = if arrow.world {
            (full, WORLD_SIDE, 26.0)
        } else {
            (mini, MINI_SIDE, 20.0)
        };
        let uv = view.project_clamped(state.player.x, state.player.y);
        node.left = Val::Px(uv.x * side - size / 2.0);
        node.top = Val::Px(uv.y * side - size / 2.0);
        let rot = Rot2::radians(state.arrow);
        if tf.rotation != rot {
            tf.rotation = rot;
        }
    }

    for (mark, mut node, mut vis) in &mut ui.marks {
        let (view, side, size) = if mark.world {
            (full, WORLD_SIDE, 26.0)
        } else {
            (mini, MINI_SIDE, 18.0)
        };
        match state.waypoint {
            Some(w) if mark.world || MapView::contains_uv(view.project(w.x, w.y)) => {
                let uv = view.project(w.x, w.y);
                node.left = Val::Px(uv.x * side - size / 2.0);
                node.top = Val::Px(uv.y * side - size / 2.0);
                if *vis != Visibility::Inherited {
                    *vis = Visibility::Inherited;
                }
            }
            _ => {
                if *vis != Visibility::Hidden {
                    *vis = Visibility::Hidden;
                }
            }
        }
    }
}

type LabelFilter = Or<(
    With<ZoneLabel>,
    With<CoordLabel>,
    With<MiniExploredLabel>,
    With<WorldExploredLabel>,
    With<WorldWaypointLabel>,
)>;

#[derive(bevy::ecs::query::QueryData)]
#[query_data(mutable)]
struct LabelText {
    text: &'static mut Text,
    zone: Has<ZoneLabel>,
    coord: Has<CoordLabel>,
    mini: Has<MiniExploredLabel>,
    world: Has<WorldExploredLabel>,
    waypoint: Has<WorldWaypointLabel>,
}

fn sync_labels(
    state: Res<MapState>,
    fog: Res<WorldMapFog>,
    mut labels: Query<LabelText, LabelFilter>,
    mut fill: Query<&mut Node, With<WorldProgressFill>>,
) {
    let waypoint_line = match state.waypoint {
        Some(w) => format!(
            "Waypoint Ping  X {:.1}  Z {:.1}  (click it to clear)",
            w.x, w.y
        ),
        None => "Click the map to place a Waypoint Ping".to_string(),
    };
    for mut item in &mut labels {
        let value = if item.zone {
            place_name(state.place).to_string()
        } else if item.coord {
            format!("X {:.1}   Z {:.1}", state.player.x, state.player.y)
        } else if item.mini || item.world {
            place_explored_line(state.place, &fog)
        } else if item.waypoint {
            waypoint_line.clone()
        } else {
            continue;
        };
        set_text(&mut item.text, value);
    }

    for mut n in &mut fill {
        let pct = if place_is_charted(state.place) {
            100.0
        } else {
            fog.explored_percent()
        };
        let w = Val::Percent(pct.clamp(0.0, 100.0));
        if n.width != w {
            n.width = w;
        }
    }
}

fn sync_world_map_title(
    state: Res<MapState>,
    mut titles: Query<&mut Text, With<WorldMapTitle>>,
    mut pins: Query<(&WorldHubPinBtn, &mut BackgroundColor)>,
) {
    let title = format!("WORLD MAP  \u{00B7}  {}", place_name(state.place).to_uppercase());
    for mut t in &mut titles {
        set_text(&mut t, title.clone());
    }
    for (pin, mut bg) in &mut pins {
        let want = if pin.0 == state.place {
            Color::srgb(0.11, 0.35, 0.41)
        } else {
            PURPLE_BTN
        };
        if bg.0 != want {
            bg.0 = want;
        }
    }
}

/// HUB-MAP-QUEST-PINS-1: legend labels follow the current place.
fn sync_legend_labels(state: Res<MapState>, mut labels: Query<(&LegendLabel, &mut Text)>) {
    for (label, mut text) in &mut labels {
        let want = legend_label(label.0, state.place);
        if text.0 != want {
            text.0 = want.to_string();
        }
    }
}

pub struct MapMinimapPlugin;

impl Plugin for MapMinimapPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WorldMapFog>()
            .init_resource::<MapFogStore>()
            .init_resource::<MapState>()
            .init_resource::<LandmarkCache>()
            .add_systems(Startup, (load_boot_fog, spawn_maps))
            .add_systems(PreUpdate, map_keys.after(bevy::input::InputSystems))
            .add_systems(
                Update,
                (
                    track_player,
                    gather_landmarks,
                    map_clicks,
                    sync_maps,
                    sync_labels,
                    sync_world_map_title,
                    sync_legend_labels,
                    persist_fog,
                )
                    .chain(),
            )
            .add_systems(Last, save_fog_on_exit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::keyboard::{Key, KeyboardInput};
    use bevy::input::ButtonState;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins((bevy::input::InputPlugin, crate::input::InputPlugin))
            .add_plugins((crate::keybind_remap::KeybindRemapPlugin, MapMinimapPlugin))
            .insert_resource(crate::local_settings::LocalSettingsState {
                inner: shared::local_settings::LocalSettings::peace_defaults(),
                dirty: false,
            })
            .insert_resource(LaunchDoor::InYard)
            .add_message::<bevy::window::WindowCloseRequested>()
            .add_message::<AppExit>();
        app.update();
        app
    }

    fn tap(app: &mut App, key: KeyCode) {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            app.world_mut().write_message(KeyboardInput {
                key_code: key,
                logical_key: Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
                state,
                repeat: false,
                text: None,
                window: Entity::PLACEHOLDER,
            });
            app.update();
        }
    }

    fn state(app: &App) -> MapState {
        app.world().resource::<MapState>().clone()
    }

    fn player(app: &mut App, pos: Vec3, yaw: f32) -> Entity {
        app.world_mut()
            .spawn((
                HumanPresence,
                Transform::from_translation(pos).with_rotation(Quat::from_rotation_y(yaw)),
            ))
            .id()
    }

    fn temp_file(tag: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "mm1-{tag}-{}-{}.json",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or_default()
        ))
    }

    #[test]
    fn mm1_projection_round_trips_and_clamps_to_the_view() {
        let view = MapView {
            center: Vec2::new(4.0, -2.0),
            half: 10.0,
        };
        let uv = view.project(4.0, -2.0);
        assert!(
            (uv - Vec2::splat(0.5)).length() < 1e-6,
            "centre maps to 0.5"
        );
        let right = view.project(14.0, -2.0);
        assert!((right.x - 1.0).abs() < 1e-6 && (right.y - 0.5).abs() < 1e-6);
        let down = view.project(4.0, 8.0);
        assert!((down.y - 1.0).abs() < 1e-6, "+z goes down the map");
        for p in [Vec2::new(-3.0, 5.0), Vec2::new(9.5, -11.0), Vec2::ZERO] {
            let back = view.unproject(view.project(p.x, p.y));
            assert!((back - p).length() < 1e-4, "{p:?} -> {back:?}");
        }
        let far = view.project(100.0, -100.0);
        assert!(!MapView::contains_uv(far));
        let c = view.project_clamped(100.0, -100.0);
        assert!(MapView::contains_uv(c) && c.x > 0.9 && c.y < 0.1);
        let full = MapView::full();
        assert!(MapView::contains_uv(full.project(MAP_HALF, -MAP_HALF)));
        assert!(!MapView::contains_uv(full.project(MAP_HALF + 1.0, 0.0)));
        // Arrow: facing -z points up the map, +x points right, +z points down.
        assert!(arrow_angle(0.0, -1.0).abs() < 1e-6);
        assert!((arrow_angle(1.0, 0.0) - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
        assert!((arrow_angle(0.0, 1.0).abs() - std::f32::consts::PI).abs() < 1e-6);
    }

    #[test]
    fn mm1_terrain_shading_follows_the_live_sanctuary_layout() {
        assert_eq!(terrain_at(0.0, 0.0), Terrain::Plaza);
        let v = crate::ore_vein::SANCTUARY_VEINS[0];
        assert_eq!(terrain_at(v[0], v[1]), Terrain::Rock);
        assert_eq!(terrain_at(34.0, 0.0), Terrain::Rock, "court rim is rocky");
        assert_eq!(
            terrain_at(45.0, 0.0),
            Terrain::Forest,
            "groves outside the court"
        );
        assert_eq!(terrain_at(56.0, 0.0), Terrain::Water, "moat annulus");
        assert_eq!(terrain_at(0.0, -70.0), Terrain::Outer);
        let g = [3.6, 0.0];
        assert_eq!(terrain_at(g[0], g[1]), Terrain::Forest, "glow grove");
    }

    #[test]
    fn mm1_player_marker_follows_the_real_player_transform() {
        let mut app = app();
        let e = player(&mut app, Vec3::new(3.0, 0.0, -5.0), 0.0);
        app.update();
        let s = state(&app);
        assert_eq!(s.player, Vec2::new(3.0, -5.0));
        // yaw 0 faces +z (down the map).
        assert!(
            (s.arrow.abs() - std::f32::consts::PI).abs() < 1e-5,
            "{}",
            s.arrow
        );
        *app.world_mut().get_mut::<Transform>(e).unwrap() = Transform::from_xyz(-7.5, 0.0, 2.0)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2));
        app.update();
        let s = state(&app);
        assert_eq!(s.player, Vec2::new(-7.5, 2.0));
        // yaw PI/2 faces +x (right on the map).
        assert!(
            (s.arrow - std::f32::consts::FRAC_PI_2).abs() < 1e-5,
            "{}",
            s.arrow
        );
        let arrow = app
            .world_mut()
            .query::<(&PlayerArrow, &UiTransform, &Node)>()
            .iter(app.world())
            .find(|(a, _, _)| !a.world)
            .map(|(_, tf, n)| (tf.rotation, n.left, n.top))
            .expect("minimap arrow");
        assert!((arrow.0.as_radians() - std::f32::consts::FRAC_PI_2).abs() < 1e-5);
        // Default zoom half 22 m centred on the player: the player sits at the minimap centre.
        assert_eq!(arrow.1, Val::Px(0.5 * MINI_SIDE - 10.0));
        assert_eq!(arrow.2, Val::Px(0.5 * MINI_SIDE - 10.0));
        let coord = app
            .world_mut()
            .query_filtered::<&Text, With<CoordLabel>>()
            .single(app.world())
            .unwrap()
            .0
            .clone();
        assert_eq!(coord, "X -7.5   Z 2.0");
    }

    #[test]
    fn mm1_fog_reveals_a_radius_and_explored_percent_never_drops() {
        let mut fog = WorldMapFog::default();
        assert_eq!(fog.revealed_count(), 0);
        assert_eq!(fog.explored_percent(), 0.0);
        assert!(fog.reveal_around(0.0, 0.0) > 0);
        assert!(fog.is_revealed(0.0, 0.0));
        assert!(fog.is_revealed(REVEAL_RADIUS - 1.0, 0.0));
        assert!(
            !fog.is_revealed(REVEAL_RADIUS + 4.0, 0.0),
            "outside the radius stays fogged"
        );
        assert!(!fog.is_revealed(60.0, 60.0));
        let mut last = fog.explored_percent();
        assert!(last > 0.0 && last < 5.0, "{last}");
        assert_eq!(
            fog.reveal_around(0.0, 0.0),
            0,
            "standing still reveals nothing new"
        );
        for i in 0..40 {
            let x = -30.0 + i as f32 * 1.5;
            fog.reveal_around(x, 6.0);
            let now = fog.explored_percent();
            assert!(now >= last, "monotonic: {now} < {last}");
            last = now;
        }
        assert!(last > 5.0, "{last}");
        // Walking the same path again never lowers the count.
        for i in 0..40 {
            fog.reveal_around(-30.0 + i as f32 * 1.5, 6.0);
        }
        assert_eq!(fog.explored_percent(), last);
    }

    #[test]
    fn mm1_fog_persists_through_a_unique_temp_file_and_test_apps_never_touch_home() {
        assert_eq!(
            MapFogStore::default(),
            MapFogStore(MapFogStoreTarget::Disabled)
        );
        let probe = app();
        assert_eq!(
            probe.world().resource::<MapFogStore>().0,
            MapFogStoreTarget::Disabled
        );
        let home_fog = std::env::var_os("HOME").map(|h| {
            std::path::PathBuf::from(h)
                .join(".local/share/powrush")
                .join(FOG_FILE)
        });
        let before = home_fog.as_ref().map(|p| std::fs::read(p).ok());
        let mut walker = app();
        let e = player(&mut walker, Vec3::ZERO, 0.0);
        for i in 0..10 {
            walker
                .world_mut()
                .get_mut::<Transform>(e)
                .unwrap()
                .translation
                .x = i as f32;
            walker.update();
        }
        assert!(walker.world().resource::<WorldMapFog>().revealed_count() > 0);
        assert_eq!(
            before,
            home_fog.as_ref().map(|p| std::fs::read(p).ok()),
            "test apps never write $HOME"
        );

        // Round-trip through an explicit unique temp file.
        let path = temp_file("fog");
        let mut fog = WorldMapFog::default();
        fog.reveal_around(2.0, 3.0);
        fog.reveal_around(20.0, -14.0);
        let store = MapFogStore(MapFogStoreTarget::File(path.clone()));
        store.write_raw(fog.to_json()).unwrap();
        let loaded = WorldMapFog::from_json(&store.read_raw().unwrap());
        assert_eq!(loaded, fog);
        assert_eq!(loaded.revealed_count(), fog.revealed_count());

        // A fresh plugin App with that file loads the saved exploration on boot.
        let mut boot = App::new();
        boot.add_plugins(MinimalPlugins)
            .insert_resource(store.clone())
            .add_plugins(MapMinimapPlugin)
            .insert_resource(LaunchDoor::InYard);
        boot.update();
        let booted = boot.world().resource::<WorldMapFog>();
        assert!(booted.is_revealed(2.0, 3.0) && booted.is_revealed(20.0, -14.0));
        assert_eq!(booted.revealed_count(), fog.revealed_count());

        // Walking on saves the grown exploration back to the same file.
        let pe = player(&mut boot, Vec3::new(-25.0, 0.0, 25.0), 0.0);
        let _ = pe;
        for _ in 0..8 {
            boot.update();
        }
        // The exit guard flushes unsaved exploration on AppExit.
        assert!(
            !saved_before_exit(&path, &fog),
            "throttle holds the periodic save"
        );
        boot.world_mut().write_message(AppExit::Success);
        boot.update();

        fn saved_before_exit(path: &std::path::Path, fog: &WorldMapFog) -> bool {
            WorldMapFog::from_json(&std::fs::read_to_string(path).unwrap()).revealed_count()
                > fog.revealed_count()
        }
        let saved = WorldMapFog::from_json(&std::fs::read_to_string(&path).unwrap());
        assert!(saved.is_revealed(-25.0, 25.0), "new exploration saved");
        assert!(saved.revealed_count() > fog.revealed_count());
        let _ = std::fs::remove_file(&path);

        assert_eq!(WorldMapFog::from_json("not json"), WorldMapFog::default());
        assert_eq!(
            WorldMapFog::from_json(r#"{"v":1,"n":7,"cells":[1,2]}"#),
            WorldMapFog::default(),
            "a different grid size is ignored"
        );
    }

    #[test]
    fn mm1_zoom_has_three_levels_and_waypoint_places_and_clears() {
        let mut s = MapState::default();
        assert_eq!(s.zoom, 1);
        s.zoom_in();
        assert_eq!(s.zoom, 0);
        s.zoom_in();
        assert_eq!(s.zoom, 0, "closest level holds");
        s.zoom_out();
        s.zoom_out();
        assert_eq!(s.zoom, 2);
        s.zoom_out();
        assert_eq!(s.zoom, 2, "widest level holds");
        assert_eq!(ZOOM_HALF.len(), 3);
        s.player = Vec2::new(5.0, 5.0);
        assert_eq!(s.mini_view().center, Vec2::new(5.0, 5.0));
        assert_eq!(s.mini_view().half, ZOOM_HALF[2]);

        assert_eq!(s.waypoint, None);
        s.place_waypoint(Vec2::new(10.0, -4.0));
        assert_eq!(s.waypoint, Some(Vec2::new(10.0, -4.0)));
        s.place_waypoint(Vec2::new(-20.0, 8.0));
        assert_eq!(
            s.waypoint,
            Some(Vec2::new(-20.0, 8.0)),
            "a new spot moves the ping"
        );
        s.place_waypoint(Vec2::new(-19.0, 8.5));
        assert_eq!(s.waypoint, None, "clicking the ping clears it");
        s.place_waypoint(Vec2::new(500.0, 0.0));
        assert_eq!(
            s.waypoint,
            Some(Vec2::new(MAP_HALF, 0.0)),
            "clamped to the map"
        );

        // Buttons in the App: + zooms in, - zooms out.
        let mut app = app();
        let zin = app
            .world_mut()
            .query_filtered::<Entity, With<ZoomInBtn>>()
            .single(app.world())
            .unwrap();
        app.world_mut().entity_mut(zin).insert(Pressed);
        app.update();
        assert_eq!(state(&app).zoom, 0);
        app.world_mut().entity_mut(zin).remove::<Pressed>();
        let zout = app
            .world_mut()
            .query_filtered::<Entity, With<ZoomOutBtn>>()
            .single(app.world())
            .unwrap();
        for _ in 0..2 {
            app.world_mut().entity_mut(zout).insert(Pressed);
            app.update();
            app.world_mut().entity_mut(zout).remove::<Pressed>();
            app.update();
        }
        assert_eq!(state(&app).zoom, 2);
    }

    fn world_vis(app: &mut App) -> Visibility {
        *app.world_mut()
            .query_filtered::<&Visibility, With<WorldMapRoot>>()
            .single(app.world())
            .unwrap()
    }

    #[test]
    fn mm1_world_map_toggles_with_y_and_click_and_esc_dismisses_cleanly() {
        let mut app = app();
        player(&mut app, Vec3::new(1.0, 0.0, 1.0), 0.0);
        app.update();
        assert!(!state(&app).world_open);
        assert_eq!(world_vis(&mut app), Visibility::Hidden);
        tap(&mut app, MAP_KEY);
        assert!(state(&app).world_open);
        assert_eq!(world_vis(&mut app), Visibility::Visible);
        app.world_mut()
            .resource_mut::<MapState>()
            .place_waypoint(Vec2::new(6.0, 6.0));
        let fog_before = app.world().resource::<WorldMapFog>().clone();
        tap(&mut app, KeyCode::Escape);
        assert!(!state(&app).world_open, "Esc closes the World Map");
        assert_eq!(world_vis(&mut app), Visibility::Hidden);
        assert!(
            !app.world()
                .resource::<ButtonInput<KeyCode>>()
                .just_pressed(KeyCode::Escape)
                && !app
                    .world()
                    .resource::<ButtonInput<KeyCode>>()
                    .pressed(KeyCode::Escape),
            "Esc is consumed so pause does not open"
        );
        assert_eq!(
            state(&app).waypoint,
            Some(Vec2::new(6.0, 6.0)),
            "waypoint survives close"
        );
        assert_eq!(app.world().resource::<WorldMapFog>(), &fog_before);
        tap(&mut app, MAP_KEY);
        assert!(state(&app).world_open);
        tap(&mut app, MAP_KEY);
        assert!(!state(&app).world_open, "Y toggles closed");

        // Clicking the minimap opens the World Map; Close dismisses it.
        let mini = app
            .world_mut()
            .query_filtered::<Entity, With<MinimapView>>()
            .single(app.world())
            .unwrap();
        app.world_mut().entity_mut(mini).insert(Pressed);
        app.update();
        assert!(state(&app).world_open);
        app.world_mut().entity_mut(mini).remove::<Pressed>();
        app.update();
        let close = app
            .world_mut()
            .query_filtered::<Entity, With<WorldCloseBtn>>()
            .single(app.world())
            .unwrap();
        app.world_mut().entity_mut(close).insert(Pressed);
        app.update();
        assert!(!state(&app).world_open);
        assert_eq!(state(&app).waypoint, Some(Vec2::new(6.0, 6.0)));

        // Esc with the map closed is left alone for pause.
        tap(&mut app, KeyCode::Escape);
        assert!(!state(&app).world_open);
    }

    #[test]
    fn mm1_map_key_never_clobbers_live_controls() {
        // M stays My Mercy Journey and is not the map key.
        assert_eq!(MAP_KEY, KeyCode::KeyY);
        assert_ne!(MAP_KEY, crate::soft_play_bindings::MY_MERCY_JOURNEY);
        // Y is not a default of any listed action, and no reserved live key is Y.
        let binds = crate::keybind_remap::KeybindMap::default();
        assert!(!map_key_claimed(&binds));
        assert!(crate::keybind_remap::reserved_live_reason(MAP_KEY).is_none());
        assert!(!crate::keybind_remap::FIXED_KEYS.contains(&MAP_KEY));

        let mut app = app();
        // M does not open the map.
        tap(&mut app, KeyCode::KeyM);
        assert!(!state(&app).world_open);
        // If the player binds Inventory to Y, Y belongs to Inventory and the map ignores it.
        assert_eq!(
            app.world_mut()
                .resource_mut::<crate::keybind_remap::KeybindMap>()
                .rebind(
                    crate::keybind_remap::KeybindAction::Inventory,
                    KeyCode::KeyY
                ),
            crate::keybind_remap::RebindOutcome::Bound
        );
        tap(&mut app, MAP_KEY);
        assert!(!state(&app).world_open, "a rebound Y keeps its action");
        // Clicking the minimap still opens it.
        let mini = app
            .world_mut()
            .query_filtered::<Entity, With<MinimapView>>()
            .single(app.world())
            .unwrap();
        app.world_mut().entity_mut(mini).insert(Pressed);
        app.update();
        assert!(state(&app).world_open);
    }

    #[test]
    fn mm1_landmarks_come_from_live_entities_and_hide_under_fog() {
        let mut app = app();
        player(&mut app, Vec3::ZERO, 0.0);
        app.world_mut()
            .spawn((QuestGiver, Transform::from_xyz(-1.6, 0.0, -2.2)));
        app.world_mut().spawn((
            OreVein {
                mine: 0.0,
                tired: 0.0,
            },
            Transform::from_xyz(40.0, 0.0, 40.0),
        ));
        app.update();
        let cache = app.world().resource::<LandmarkCache>().0.clone();
        assert!(cache
            .iter()
            .any(|l| l.kind == LandmarkKind::QuestGiver && l.pos == Vec2::new(-1.6, -2.2)));
        assert!(cache
            .iter()
            .any(|l| l.kind == LandmarkKind::OreVein && l.pos == Vec2::new(40.0, 40.0)));
        assert!(cache.iter().any(|l| l.kind == LandmarkKind::Heart));
        let shown: Vec<String> = app
            .world_mut()
            .query::<(&BlipSlot, &Visibility, &Text)>()
            .iter(app.world())
            .filter(|(b, v, _)| !b.world && **v != Visibility::Hidden)
            .map(|(_, _, t)| t.0.clone())
            .collect();
        assert!(
            shown.iter().any(|g| g == "!"),
            "quest giver shows once discovered: {shown:?}"
        );
        assert!(
            !shown.iter().any(|g| g == LandmarkKind::OreVein.glyph()),
            "a far vein under fog stays hidden: {shown:?}"
        );
    }

    #[test]
    fn mm1_minimap_hides_outside_the_yard_and_pause() {
        let mut app = app();
        app.update();
        let mini_vis = |app: &mut App| {
            *app.world_mut()
                .query_filtered::<&Visibility, With<MinimapRoot>>()
                .single(app.world())
                .unwrap()
        };
        assert_eq!(mini_vis(&mut app), Visibility::Visible);
        tap(&mut app, MAP_KEY);
        assert!(state(&app).world_open);
        app.world_mut().insert_resource(LaunchDoor::Title);
        app.update();
        assert_eq!(mini_vis(&mut app), Visibility::Hidden);
        assert!(
            !state(&app).world_open,
            "leaving the yard closes the World Map"
        );
        assert_eq!(world_vis(&mut app), Visibility::Hidden);
    }
    // --- HUB-MINIMAP-RENDER-1 ---------------------------------------------------------------

    fn hmr1_travel(app: &mut App, place: PlaceId) {
        app.world_mut()
            .insert_resource(crate::hex_travel::HexTravelState { current: place });
        app.update();
    }

    fn hmr1_cell_colors(app: &mut App, world: bool) -> Vec<Color> {
        app.world_mut()
            .query::<(&TerrainCell, &BackgroundColor)>()
            .iter(app.world())
            .filter(|(c, _)| c.world == world)
            .map(|(_, bg)| bg.0)
            .collect()
    }

    fn hmr1_shown_glyphs(app: &mut App, world: bool) -> Vec<String> {
        app.world_mut()
            .query::<(&BlipSlot, &Visibility, &Text)>()
            .iter(app.world())
            .filter(|(b, v, _)| b.world == world && **v != Visibility::Hidden)
            .map(|(_, _, t)| t.0.clone())
            .collect()
    }

    fn hmr1_label(app: &mut App, world: bool) -> String {
        let mut q = app
            .world_mut()
            .query::<(&Text, Has<WorldExploredLabel>, Has<MiniExploredLabel>)>();
        q.iter(app.world())
            .find(|(_, w, m)| if world { *w } else { *m })
            .map(|(t, _, _)| t.0.clone())
            .unwrap_or_default()
    }

    fn hmr1_distinct(colors: &[Color]) -> usize {
        let mut seen: Vec<Color> = Vec::new();
        for c in colors {
            if !seen.contains(c) {
                seen.push(*c);
            }
        }
        seen.len()
    }

    #[test]
    fn hmr1_capital_hubs_render_charted_floorplans_and_landmarks() {
        let hubs = [
            (PlaceId::TheWell, [0.0, 8.2]),
            (PlaceId::Taun, [0.0, 8.2]),
            (PlaceId::BroodSpire, [0.0, 8.2]),
            (PlaceId::StalactiteCity, [0.0, 14.5]),
        ];
        let mut palettes: Vec<Vec<Color>> = Vec::new();
        for (place, spawn) in hubs {
            let mut app = app();
            player(&mut app, Vec3::new(spawn[0], 0.9, spawn[1]), 0.0);
            hmr1_travel(&mut app, place);
            assert_eq!(
                app.world().resource::<WorldMapFog>().revealed_count(),
                0,
                "{place:?}: a hub visit never reveals Sanctuary fog"
            );
            for world in [false, true] {
                let colors = hmr1_cell_colors(&mut app, world);
                let fog = if world { T_FOG_WORLD } else { T_FOG_MINI };
                let lit = colors.iter().filter(|c| **c != fog).count();
                assert!(
                    lit * 2 > colors.len(),
                    "{place:?} world={world}: floorplan fills the map, lit {lit}/{}",
                    colors.len()
                );
                assert!(
                    hmr1_distinct(&colors) >= 4,
                    "{place:?} world={world}: floorplan has distinct hub colours"
                );
                assert!(
                    !colors.contains(&T_FOREST),
                    "{place:?}: no Sanctuary forest on a capital hub floorplan"
                );
                let glyphs = hmr1_shown_glyphs(&mut app, world);
                for kind in [LandmarkKind::Heart, LandmarkKind::Gate, LandmarkKind::Beacon] {
                    assert!(
                        glyphs.iter().any(|g| g == kind.glyph()),
                        "{place:?} world={world}: {kind:?} landmark visible: {glyphs:?}"
                    );
                }
            }
            assert_eq!(hmr1_label(&mut app, false), "Charted", "{place:?}");
            assert_eq!(hmr1_label(&mut app, true), "Charted", "{place:?}");
            palettes.push(hmr1_cell_colors(&mut app, false));
        }
        for i in 0..palettes.len() {
            for j in (i + 1)..palettes.len() {
                assert_ne!(
                    palettes[i], palettes[j],
                    "hubs {i} and {j} draw distinct floorplans"
                );
            }
        }
    }

    #[test]
    fn hmr1_heartwood_and_depths_render_charted_not_blank() {
        for place in [PlaceId::Heartwood, PlaceId::Depths] {
            let mut app = app();
            player(&mut app, Vec3::new(0.0, 0.9, 4.0), 0.0);
            hmr1_travel(&mut app, place);
            for world in [false, true] {
                let colors = hmr1_cell_colors(&mut app, world);
                let fog = if world { T_FOG_WORLD } else { T_FOG_MINI };
                assert!(
                    colors.iter().all(|c| *c != fog),
                    "{place:?} world={world}: charted surrounds leave no fog cells"
                );
                assert!(hmr1_distinct(&colors) >= 2, "{place:?}");
            }
            let glyphs = hmr1_shown_glyphs(&mut app, false);
            assert!(
                glyphs.iter().any(|g| g == LandmarkKind::Heart.glyph()),
                "{place:?}: Sanctuary surrounds landmarks visible: {glyphs:?}"
            );
            assert_eq!(hmr1_label(&mut app, false), "Charted");
            assert_eq!(
                app.world().resource::<WorldMapFog>().revealed_count(),
                0
            );
        }
    }

    #[test]
    fn hmr1_sanctuary_fog_is_untouched_by_capital_hub_visits() {
        let mut app = app();
        let path = temp_file("hmr1");
        app.world_mut()
            .insert_resource(MapFogStore(MapFogStoreTarget::File(path.clone())));
        let body = player(&mut app, Vec3::new(0.0, 0.9, 0.0), 0.0);
        app.update();
        let fog_home = app.world().resource::<WorldMapFog>().clone();
        assert!(fog_home.revealed_count() > 0);
        let cells_home = hmr1_cell_colors(&mut app, false);
        assert_eq!(hmr1_label(&mut app, false), explored_line(&fog_home));

        for place in [
            PlaceId::TheWell,
            PlaceId::Taun,
            PlaceId::BroodSpire,
            PlaceId::StalactiteCity,
            PlaceId::Heartwood,
            PlaceId::Depths,
        ] {
            hmr1_travel(&mut app, place);
            app.world_mut()
                .get_mut::<Transform>(body)
                .unwrap()
                .translation = Vec3::new(40.0, 0.9, -40.0);
            for _ in 0..3 {
                app.update();
            }
            assert_eq!(
                *app.world().resource::<WorldMapFog>(),
                fog_home,
                "{place:?}: visiting a charted place never changes Sanctuary fog"
            );
        }
        assert!(!path.exists(), "no fog save is triggered by hub visits");

        // Stand back at the Sanctuary origin before returning, so the return frame
        // reveals nothing new.
        app.world_mut()
            .get_mut::<Transform>(body)
            .unwrap()
            .translation = Vec3::new(0.0, 0.9, 0.0);
        app.update();
        hmr1_travel(&mut app, PlaceId::Sanctuary);
        app.update();
        assert_eq!(*app.world().resource::<WorldMapFog>(), fog_home);
        assert_eq!(hmr1_cell_colors(&mut app, false), cells_home);
        assert_eq!(hmr1_label(&mut app, false), explored_line(&fog_home));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn hmr1_hub_floorplans_follow_live_hub_geometry() {
        let well = crate::the_well_hub::WELL_CENTER;
        assert_eq!(
            charted_floor_color(PlaceId::TheWell, well[0], well[1]),
            Some(hub_rgb(crate::the_well_hub::WELL_CYAN_PRISM))
        );
        let core = crate::taun_hub::CORE_CENTER;
        assert_eq!(
            charted_floor_color(PlaceId::Taun, core[0], core[1]),
            Some(hub_rgb(crate::taun_hub::TAUN_AURORA_BLUE))
        );
        let tbs = crate::brood_spire_hub::CORE_CENTER;
        assert_eq!(
            charted_floor_color(PlaceId::BroodSpire, tbs[0], tbs[1]),
            Some(hub_rgb(crate::brood_spire_hub::TBS_PSIONIC_CRIMSON))
        );
        let pier = crate::stalactite_city_hub::STALACTITE_SOLIDS[1].0;
        assert_eq!(
            charted_floor_color(PlaceId::StalactiteCity, pier[0], pier[1]),
            Some(hub_rgb(STALACTITE_IRON))
        );
        assert_eq!(
            charted_floor_color(PlaceId::StalactiteCity, 60.0, 60.0),
            Some(hub_rgb(HUB_VOID_STALACTITE))
        );
        assert_eq!(charted_floor_color(PlaceId::Sanctuary, 0.0, 0.0), None);
        assert_eq!(
            charted_floor_color(PlaceId::Heartwood, 0.0, 0.0),
            Some(terrain_at(0.0, 0.0).color())
        );
        for place in WORLD_MAP_HUB_PINS {
            assert_eq!(place_is_charted(place), place != PlaceId::Sanctuary);
        }
    }
    #[test]
    fn hmr1_threshold_sentry_blip_only_where_the_sentry_is_present() {
        let droid = crate::droid::DROID_HOME;
        for place in [
            PlaceId::Heartwood,
            PlaceId::TheWell,
            PlaceId::Taun,
            PlaceId::BroodSpire,
            PlaceId::StalactiteCity,
            PlaceId::Depths,
            PlaceId::Sanctuary,
        ] {
            let mut app = app();
            player(&mut app, Vec3::new(0.0, 0.9, 4.0), 0.0);
            app.world_mut().spawn((
                crate::droid::Droid,
                Transform::from_xyz(droid[0], 0.45, droid[1]),
                Visibility::Hidden,
            ));
            hmr1_travel(&mut app, place);
            let cached = app
                .world()
                .resource::<LandmarkCache>()
                .0
                .iter()
                .any(|l| l.kind == LandmarkKind::Sentry);
            let present = place == PlaceId::Heartwood;
            assert_eq!(cached, present, "{place:?}: sentry landmark cached");
            for world in [false, true] {
                let shown = hmr1_shown_glyphs(&mut app, world)
                    .iter()
                    .any(|g| g == LandmarkKind::Sentry.glyph());
                assert_eq!(
                    shown, present,
                    "{place:?} world={world}: sentry blip shown"
                );
            }
        }
    }

    // --- HUB-MAP-QUEST-PINS-1 ---------------------------------------------------------------

    const HMQP1_HUBS: [PlaceId; 4] = [
        PlaceId::TheWell,
        PlaceId::Taun,
        PlaceId::BroodSpire,
        PlaceId::StalactiteCity,
    ];

    fn hmqp1_spots(place: PlaceId) -> [[f32; 2]; 3] {
        match place {
            PlaceId::TheWell => crate::quest_the_well::STATION_SPOTS,
            PlaceId::Taun => crate::quest_taun::BEACON_SPOTS,
            PlaceId::BroodSpire => crate::quest_tbs::NODE_SPOTS,
            _ => crate::quest_stalactite::STATION_SPOTS,
        }
    }

    fn hmqp1_liaison(place: PlaceId) -> [f32; 2] {
        match place {
            PlaceId::TheWell => crate::the_well_hub::LIAISON_PLINTH_SPOT,
            PlaceId::Taun => crate::taun_hub::LIAISON_DAIS_SPOT,
            PlaceId::BroodSpire => crate::brood_spire_hub::COMMAND_DAIS_SPOT,
            _ => crate::stalactite_city_hub::STEWARD_DAIS_SPOT,
        }
    }

    fn hmqp1_set_quest(
        app: &mut App,
        place: PlaceId,
        phase: crate::starting_quests::QuestPhase,
        mask: u8,
    ) {
        let mut q = app
            .world_mut()
            .resource_mut::<crate::starting_quests::StartingQuestState>();
        match place {
            PlaceId::TheWell => {
                q.well_phase = phase;
                q.well_mask = mask;
            }
            PlaceId::Taun => {
                q.taun_phase = phase;
                q.taun_mask = mask;
            }
            PlaceId::BroodSpire => {
                q.tbs_phase = phase;
                q.tbs_mask = mask;
            }
            _ => {
                q.stalactite_phase = phase;
                q.stalactite_mask = mask;
            }
        }
    }

    fn hmqp1_app(place: PlaceId) -> App {
        let mut app = app();
        app.init_resource::<crate::starting_quests::StartingQuestState>();
        player(&mut app, Vec3::new(0.0, 0.9, 4.0), 0.0);
        hmr1_travel(&mut app, place);
        app
    }

    fn hmqp1_pins(app: &App) -> Vec<Vec2> {
        let mut pins: Vec<Vec2> = app
            .world()
            .resource::<LandmarkCache>()
            .0
            .iter()
            .filter(|l| l.kind == LandmarkKind::Quest)
            .map(|l| l.pos)
            .collect();
        pins.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
        pins
    }

    fn hmqp1_sorted(spots: &[[f32; 2]]) -> Vec<Vec2> {
        let mut v: Vec<Vec2> = spots.iter().map(|s| Vec2::new(s[0], s[1])).collect();
        v.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
        v
    }

    fn hmqp1_has(app: &App, kind: LandmarkKind, at: [f32; 2]) -> bool {
        app.world()
            .resource::<LandmarkCache>()
            .0
            .iter()
            .any(|l| l.kind == kind && l.pos == Vec2::new(at[0], at[1]))
    }

    fn hmqp1_legend(app: &mut App) -> Vec<(LandmarkKind, String)> {
        app.world_mut()
            .query::<(&LegendLabel, &Text)>()
            .iter(app.world())
            .map(|(l, t)| (l.0, t.0.clone()))
            .collect()
    }

    fn hmqp1_legend_of(app: &mut App, kind: LandmarkKind) -> String {
        hmqp1_legend(app)
            .into_iter()
            .find(|(k, _)| *k == kind)
            .map(|(_, t)| t)
            .unwrap_or_default()
    }

    #[test]
    fn hmqp1_capital_hub_legend_labels_are_canon_and_sanctuary_is_unchanged() {
        let want = [
            (
                PlaceId::TheWell,
                ["Prism Basin", "Choir Liaison", "Return Pad"],
            ),
            (PlaceId::Taun, ["Nexus Core", "Relay Captain", "Return Pad"]),
            (
                PlaceId::BroodSpire,
                ["Brood Core", "Dominion Commander", "Return Pad"],
            ),
            (
                PlaceId::StalactiteCity,
                ["Hollows Core", "Frame Steward", "Return Pad"],
            ),
        ];
        let kinds = [
            LandmarkKind::Heart,
            LandmarkKind::Beacon,
            LandmarkKind::Gate,
        ];
        for (place, labels) in want {
            let mut app = hmqp1_app(place);
            for (kind, label) in kinds.iter().zip(labels) {
                assert_eq!(legend_label(*kind, place), label, "{place:?} {kind:?}");
                assert_eq!(
                    hmqp1_legend_of(&mut app, *kind),
                    label,
                    "{place:?} {kind:?} legend row"
                );
            }
        }
        for place in [PlaceId::Sanctuary, PlaceId::Heartwood, PlaceId::Depths] {
            let mut app = hmqp1_app(place);
            for (kind, label) in kinds
                .iter()
                .zip(["Sanctuary Heart", "Reach Beacon", "Reach Gate"])
            {
                assert_eq!(legend_label(*kind, place), label, "{place:?} {kind:?}");
                assert_eq!(
                    hmqp1_legend_of(&mut app, *kind),
                    label,
                    "{place:?} {kind:?} legend row"
                );
            }
        }
        // Hub labels never leak into the other legend rows.
        let mut app = hmqp1_app(PlaceId::StalactiteCity);
        assert_eq!(hmqp1_legend_of(&mut app, LandmarkKind::Grove), "Glow Grove");
        assert_eq!(
            hmqp1_legend_of(&mut app, LandmarkKind::QuestGiver),
            "Warden Vance  !"
        );
        // Returning to Sanctuary restores the Sanctuary legend.
        hmr1_travel(&mut app, PlaceId::Sanctuary);
        assert_eq!(
            hmqp1_legend_of(&mut app, LandmarkKind::Heart),
            "Sanctuary Heart"
        );
        assert_eq!(hmqp1_legend_of(&mut app, LandmarkKind::Gate), "Reach Gate");
    }

    #[test]
    fn hmqp1_active_hub_quest_pins_clear_station_by_station() {
        use crate::starting_quests::QuestPhase;
        for place in HMQP1_HUBS {
            let spots = hmqp1_spots(place);
            let liaison = hmqp1_liaison(place);
            let mut app = hmqp1_app(place);

            // Before accepting: the quest pin sits on the liaison, no station pins.
            hmqp1_set_quest(&mut app, place, QuestPhase::Available, 0);
            app.update();
            assert_eq!(
                hmqp1_pins(&app),
                hmqp1_sorted(&[liaison]),
                "{place:?} available"
            );
            assert!(
                !hmqp1_has(&app, LandmarkKind::Beacon, liaison),
                "{place:?}: liaison ring replaced by !"
            );

            // Accepted: all three uninspected stations carry a pin, liaison keeps its ring.
            hmqp1_set_quest(&mut app, place, QuestPhase::Active, 0);
            app.update();
            assert_eq!(
                hmqp1_pins(&app),
                hmqp1_sorted(&spots),
                "{place:?} active, none inspected"
            );
            assert!(
                hmqp1_has(&app, LandmarkKind::Beacon, liaison),
                "{place:?}: liaison ring stays"
            );
            for world in [false, true] {
                let n = hmr1_shown_glyphs(&mut app, world)
                    .iter()
                    .filter(|g| *g == LandmarkKind::Quest.glyph())
                    .count();
                assert_eq!(n, 3, "{place:?} world={world}: three quest pins drawn");
            }

            // Inspect stations one by one, in order 1, 2, 0: each pin clears alone.
            let mut mask = 0u8;
            let mut left: Vec<[f32; 2]> = spots.to_vec();
            for i in [1usize, 2, 0] {
                mask |= 1 << i;
                left.retain(|s| *s != spots[i]);
                hmqp1_set_quest(&mut app, place, QuestPhase::Active, mask);
                app.update();
                assert_eq!(
                    hmqp1_pins(&app),
                    hmqp1_sorted(&left),
                    "{place:?} mask {mask}"
                );
            }

            // All inspected, ready to turn in: the pin moves to the liaison.
            hmqp1_set_quest(&mut app, place, QuestPhase::ReadyToTurnIn, 0b111);
            app.update();
            assert_eq!(
                hmqp1_pins(&app),
                hmqp1_sorted(&[liaison]),
                "{place:?} ready to turn in"
            );

            // Completed: no quest pins, liaison ring back.
            hmqp1_set_quest(&mut app, place, QuestPhase::AllCompleted, 0b111);
            app.update();
            assert!(hmqp1_pins(&app).is_empty(), "{place:?} completed");
            assert!(
                hmqp1_has(&app, LandmarkKind::Beacon, liaison),
                "{place:?}: liaison ring after turn-in"
            );
            for world in [false, true] {
                assert!(
                    !hmr1_shown_glyphs(&mut app, world)
                        .iter()
                        .any(|g| g == LandmarkKind::Quest.glyph()),
                    "{place:?} world={world}: no quest pin after completion"
                );
            }
        }
    }

    #[test]
    fn hmqp1_hub_quest_pins_never_show_in_another_place() {
        use crate::starting_quests::QuestPhase;
        for hub in HMQP1_HUBS {
            for other in [
                PlaceId::Sanctuary,
                PlaceId::Heartwood,
                PlaceId::Depths,
                PlaceId::TheWell,
                PlaceId::Taun,
                PlaceId::BroodSpire,
                PlaceId::StalactiteCity,
            ] {
                if other == hub {
                    continue;
                }
                for phase in [
                    QuestPhase::Available,
                    QuestPhase::Active,
                    QuestPhase::ReadyToTurnIn,
                ] {
                    let mut app = hmqp1_app(hub);
                    hmqp1_set_quest(&mut app, hub, phase, 0);
                    app.update();
                    assert!(
                        !hmqp1_pins(&app).is_empty(),
                        "{hub:?} {phase:?}: pins in its own hub"
                    );
                    hmr1_travel(&mut app, other);
                    let foreign: Vec<Vec2> = hmqp1_pins(&app);
                    if HMQP1_HUBS.contains(&other) {
                        // Another hub shows only its own quest pins (its quest is available).
                        assert_eq!(
                            foreign,
                            hmqp1_sorted(&[hmqp1_liaison(other)]),
                            "{hub:?} -> {other:?}"
                        );
                    } else {
                        assert!(
                            foreign.is_empty(),
                            "{hub:?} {phase:?} -> {other:?}: {foreign:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn hmqp1_hidden_sanctuary_groves_leave_no_blips_in_capital_hubs() {
        let groves = [[3.6, 0.0], [-2.4, 3.1], [1.2, -3.4]];
        for place in [
            PlaceId::Sanctuary,
            PlaceId::Heartwood,
            PlaceId::Depths,
            PlaceId::TheWell,
            PlaceId::Taun,
            PlaceId::BroodSpire,
            PlaceId::StalactiteCity,
        ] {
            let mut app = hmqp1_app(place);
            for g in groves {
                app.world_mut().spawn((
                    MercyHarvestNode {
                        name: "Sanctuary ember",
                        climate_id: 1,
                        vitality: 1.0,
                        harvests: 0,
                        pulse: 0.0,
                    },
                    Transform::from_xyz(g[0], 0.92, g[1]),
                    Visibility::Hidden,
                ));
            }
            app.update();
            let hub = crate::stalactite_city_hub::hides_sanctuary_scenery(place);
            let cached = app
                .world()
                .resource::<LandmarkCache>()
                .0
                .iter()
                .filter(|l| l.kind == LandmarkKind::Grove)
                .count();
            assert_eq!(
                cached,
                if hub { 0 } else { 3 },
                "{place:?}: grove landmarks cached"
            );
            if hub {
                for world in [false, true] {
                    assert!(
                        !hmr1_shown_glyphs(&mut app, world)
                            .iter()
                            .any(|g| g == LandmarkKind::Grove.glyph()),
                        "{place:?} world={world}: no grove blip in a capital hub"
                    );
                }
            }
        }
    }
}
