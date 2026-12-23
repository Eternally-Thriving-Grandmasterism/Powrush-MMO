//! WORLD-STREAM-LOD-1 — deterministic world chunk streaming, hysteresis distance LOD,
//! and biome-logical 3D resource & horizon clusters grounded in Powrush Lore Canon.
//!
//! `/` (`KeyCode::Slash`) opens and closes the opt-in **World Streaming & LOD** overlay.
//! Slash has zero other keyboard readers across `client/src/**`, yields if a listed
//! Keybinds action claims it, and respects the same modal and HUD guards as the Group,
//! Command Deck, and War & Endgame panels (including `HumanInventory.open`).
//!
//! Features:
//! - **Deterministic Chunk Streaming & Hysteresis LOD:** partitions streamed 3D world
//!   clusters into deterministic 24 m chunks and 4 distance LOD bands (`Near`, `Mid`,
//!   `Far`, `Culled`) around the player's live position with hysteresis margins so
//!   clusters never pop or flicker when walking across a ring boundary.
//! - **Persisted LOD Presets:** `High`, `Balanced` (default), and `Performance` with
//!   strictly ordered draw radii and detail budgets, persisted in
//!   `powrush_world_stream_lod.json` (`WorldStreamLodStore::Disabled` under `#[cfg(test)]`).
//! - **Biome-Logical 3D Clusters & Canon Horizon Landmarks:** vivid stylized PBR rocky
//!   ridge & shoreline ore clusters, forest-belt herb & mushroom groves, and distant
//!   canon horizon landmarks (Crystal Spires, Verdant Heartwood, The Threshold) with
//!   per-tier detail sub-meshes toggled live by each cluster's active `LodBand`.

use bevy::prelude::*;
use bevy::ui::Pressed;
use serde::{Deserialize, Serialize};

use crate::codex_bestiary::CodexState;
use crate::endgame_loop::EndgameState;
use crate::guild_command_deck::CommandDeckState;
use crate::guild_group::GroupState;
use crate::human_presence::SoftPresence;
use crate::keybind_remap::KeybindPanel;
use crate::map_minimap::MapState;
use crate::prop_shapes::{
    banner_cloth_mesh, crystal_shard_mesh, faceted_gem_mesh, octagonal_plinth_mesh, rock_mesh,
};
use crate::racial_starters::RacialIntroState;
use crate::starting_quests::StartingQuestState;
use crate::terrain::terrace_height;
use crate::title_screen::{HouseLabel, LaunchDoor};
use crate::ui_above_world::LIVED_UI_Z_LEDGER;
use crate::ui_kit;
use crate::vegetation::{lathe, lump, Soup};

// --- Regal palette (matches Powrush stylized palette — zero muddy brown/beige) -------------------

const PANEL_BG: Color = Color::srgb(0.045, 0.035, 0.090);
const INSET_BG: Color = Color::srgb(0.075, 0.055, 0.140);
const ROW_BG: Color = Color::srgb(0.095, 0.070, 0.175);
const GOLD: Color = Color::srgb(0.86, 0.70, 0.32);
const GOLD_SOFT: Color = Color::srgb(0.95, 0.84, 0.54);
const PURPLE: Color = Color::srgb(0.55, 0.36, 0.86);
const PURPLE_BTN: Color = Color::srgb(0.22, 0.10, 0.36);
const BTN_OFF: Color = Color::srgb(0.12, 0.10, 0.20);
const TEXT_MAIN: Color = Color::srgb(0.95, 0.93, 0.99);
const TEXT_DIM: Color = Color::srgb(0.74, 0.70, 0.86);
const EMERALD: Color = Color::srgb(0.22, 0.84, 0.56);
const AZURE: Color = Color::srgb(0.34, 0.72, 0.98);
const AMBER: Color = Color::srgb(0.98, 0.62, 0.18);
const STEEL: Color = Color::srgb(0.56, 0.64, 0.80);
const SCRIM: Color = Color::srgba(0.01, 0.01, 0.03, 0.56);

// --- 3D Vivid Stylized Material Palette ----------------------------------------------------------

const OBSIDIAN_ROCK: [f32; 3] = [0.13, 0.14, 0.26];
const SLATE_HIGHLIGHT: [f32; 3] = [0.28, 0.31, 0.50];
const ORE_GOLD: [f32; 3] = [0.98, 0.78, 0.22];
const ORE_STEEL_BLUE: [f32; 3] = [0.44, 0.66, 0.96];
const ORE_AMBER: [f32; 3] = [1.0, 0.48, 0.10];
const HERB_EMERALD: [f32; 3] = [0.12, 0.76, 0.46];
const HERB_TEAL: [f32; 3] = [0.08, 0.58, 0.54];
const SHROOM_INDIGO: [f32; 3] = [0.46, 0.32, 0.96];
const SHROOM_GOLD: [f32; 3] = [0.96, 0.80, 0.26];
const SHROOM_STEM: [f32; 3] = [0.82, 0.80, 0.94];
const SPIRE_AZURE: [f32; 3] = [0.30, 0.64, 0.98];
const SPIRE_VIOLET: [f32; 3] = [0.54, 0.34, 0.92];
const MONOLITH_OBSIDIAN: [f32; 3] = [0.12, 0.13, 0.25];

/// Hotkey that opens and closes the World Streaming & LOD overlay.
/// Zero other readers anywhere in `client/src/**`.
pub const WORLD_LOD_KEY: KeyCode = KeyCode::Slash;
/// Save file inside the user dir.
pub const WORLD_LOD_FILE: &str = "powrush_world_stream_lod.json";
/// Save schema version.
pub const WORLD_LOD_V: u16 = 1;
/// Deterministic world chunk edge length in metres.
pub const CHUNK_SIZE_M: f32 = 24.0;
/// Panel title shown to players.
pub const PANEL_TITLE: &str = "Horizon & Region Survey";
/// Subtitle grounded in Powrush Lore Canon.
pub const SUBTITLE_TEXT: &str =
    "Sanctuary Prime and the horizons of the Reach  |  ridges, shores, groves and far vistas";
/// Canon regions footer strip.
pub const CANON_REGIONS_LINE: &str =
    "Habitats: Sanctuary Perimeter Ridge  |  Sanctuary Shoreline Shelf  |  Sanctuary Forest Belt";
/// Canon horizons footer strip: every horizon of the Reach, including Heartwood and Threshold.
pub const CANON_HORIZONS_LINE: &str =
    "Horizons: Crystal Spires Horizon  |  Verdant Heartwood Horizon  |  The Threshold Horizon";
/// Single-line keyboard footer (zero orphan wraps at 1280x800).
pub const FOOTER_HINT: &str =
    "[Left/Right] Change Vista Detail   |   [1/2/3] High / Balanced / Performance   |   [/] or [Esc] Close";
/// In-world notice under the survey.
pub const SURVEY_NOTICE: &str =
    "Survey notes hold steady as you walk, so the far view never flickers.";
/// Overlay dimensions tuned for 1280x800 with zero overflow or HUD overlap.
pub const PANEL_W: f32 = 860.0;
pub const PANEL_H: f32 = 508.0;
/// Minimum clearance from player spawn (0, 0) in metres.
pub const MIN_SPAWN_CLEARANCE_M: f32 = 7.0;
/// Minimum clearance from Warden Vance's Sanctuary post in metres.
pub const MIN_VANCE_CLEARANCE_M: f32 = 6.0;

// --- Core Domain Types ---------------------------------------------------------------------------

/// Deterministic 2D chunk coordinate on the world XZ plane.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct ChunkCoord {
    pub cx: i32,
    pub cz: i32,
}

impl ChunkCoord {
    /// Maps a world XZ position in metres to its deterministic chunk coordinate.
    pub fn from_world_xz(x: f32, z: f32) -> Self {
        Self {
            cx: (x / CHUNK_SIZE_M).floor() as i32,
            cz: (z / CHUNK_SIZE_M).floor() as i32,
        }
    }
}

/// Four distance LOD bands for streamed world clusters.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum LodBand {
    #[default]
    Near,
    Mid,
    Far,
    Culled,
}

impl LodBand {
    pub const ALL: [LodBand; 4] = [LodBand::Near, LodBand::Mid, LodBand::Far, LodBand::Culled];

    pub const fn label(self) -> &'static str {
        match self {
            LodBand::Near => "Near",
            LodBand::Mid => "Mid",
            LodBand::Far => "Far",
            LodBand::Culled => "Culled",
        }
    }

    pub const fn detail_label(self) -> &'static str {
        match self {
            LodBand::Near => "Full Detail",
            LodBand::Mid => "Simplified",
            LodBand::Far => "Horizon Silhouette",
            LodBand::Culled => "Hidden",
        }
    }

    /// Player-facing tile heading on the Horizon & Region Survey.
    pub const fn survey_label(self) -> &'static str {
        match self {
            LodBand::Near => "Close Ground (Full Detail)",
            LodBand::Mid => "Middle Distance (Simpler)",
            LodBand::Far => "Far Horizon (Silhouette)",
            LodBand::Culled => "Beyond Sight (Hidden)",
        }
    }

    /// True when a child sub-mesh tagged with `tier` should be visible while its cluster
    /// is in `self`.
    pub const fn shows_tier(self, tier: LodBand) -> bool {
        match self {
            LodBand::Near => matches!(tier, LodBand::Near | LodBand::Mid | LodBand::Far),
            LodBand::Mid => matches!(tier, LodBand::Mid | LodBand::Far),
            LodBand::Far => matches!(tier, LodBand::Far),
            LodBand::Culled => false,
        }
    }
}

/// Distance ring radii, hysteresis margin, and detail budget for an LOD preset.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct LodRadii {
    pub near_m: f32,
    pub mid_m: f32,
    pub far_m: f32,
    pub hysteresis_m: f32,
    pub detail_budget_pct: u16,
}

/// Player-selectable LOD & streaming presets.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum LodPreset {
    High,
    #[default]
    Balanced,
    Performance,
}

impl LodPreset {
    pub const ALL: [LodPreset; 3] = [LodPreset::High, LodPreset::Balanced, LodPreset::Performance];

    pub const fn key(self) -> &'static str {
        match self {
            LodPreset::High => "high",
            LodPreset::Balanced => "balanced",
            LodPreset::Performance => "performance",
        }
    }

    pub fn from_key(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "high" => Some(LodPreset::High),
            "balanced" => Some(LodPreset::Balanced),
            "performance" => Some(LodPreset::Performance),
            _ => None,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            LodPreset::High => "High",
            LodPreset::Balanced => "Balanced",
            LodPreset::Performance => "Performance",
        }
    }

    pub const fn radii(self) -> LodRadii {
        match self {
            LodPreset::High => LodRadii {
                near_m: 34.0,
                mid_m: 96.0,
                far_m: 260.0,
                hysteresis_m: 3.0,
                detail_budget_pct: 100,
            },
            LodPreset::Balanced => LodRadii {
                near_m: 22.0,
                mid_m: 68.0,
                far_m: 195.0,
                hysteresis_m: 2.5,
                detail_budget_pct: 75,
            },
            LodPreset::Performance => LodRadii {
                near_m: 13.0,
                mid_m: 44.0,
                far_m: 135.0,
                hysteresis_m: 2.0,
                detail_budget_pct: 50,
            },
        }
    }

    pub const fn prev(self) -> Self {
        match self {
            LodPreset::High => LodPreset::Performance,
            LodPreset::Balanced => LodPreset::High,
            LodPreset::Performance => LodPreset::Balanced,
        }
    }

    pub const fn next(self) -> Self {
        match self {
            LodPreset::High => LodPreset::Balanced,
            LodPreset::Balanced => LodPreset::Performance,
            LodPreset::Performance => LodPreset::High,
        }
    }
}

/// Evaluates the target `LodBand` for a cluster at `distance_m` with hysteresis around
/// ring boundaries so walking across a border never oscillates or pops.
pub fn evaluate_lod_band(distance_m: f32, current: Option<LodBand>, radii: LodRadii) -> LodBand {
    let d = distance_m.max(0.0);
    let h = radii.hysteresis_m.max(0.0);

    let Some(prev) = current else {
        return if d <= radii.near_m {
            LodBand::Near
        } else if d <= radii.mid_m {
            LodBand::Mid
        } else if d <= radii.far_m {
            LodBand::Far
        } else {
            LodBand::Culled
        };
    };

    match prev {
        LodBand::Near => {
            if d > radii.far_m + h {
                LodBand::Culled
            } else if d > radii.mid_m + h {
                LodBand::Far
            } else if d > radii.near_m + h {
                LodBand::Mid
            } else {
                LodBand::Near
            }
        }
        LodBand::Mid => {
            if d < radii.near_m - h {
                LodBand::Near
            } else if d > radii.far_m + h {
                LodBand::Culled
            } else if d > radii.mid_m + h {
                LodBand::Far
            } else {
                LodBand::Mid
            }
        }
        LodBand::Far => {
            if d < radii.near_m - h {
                LodBand::Near
            } else if d < radii.mid_m - h {
                LodBand::Mid
            } else if d > radii.far_m + h {
                LodBand::Culled
            } else {
                LodBand::Far
            }
        }
        LodBand::Culled => {
            if d < radii.near_m - h {
                LodBand::Near
            } else if d < radii.mid_m - h {
                LodBand::Mid
            } else if d < radii.far_m - h {
                LodBand::Far
            } else {
                LodBand::Culled
            }
        }
    }
}

/// Biome-logical habitat classification matching Sherif's Dec 20 resource placement ruling.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum BiomeHabitat {
    RockyRidgeOre,
    ShorelineOre,
    ForestHerbMushroom,
    CanonHorizon,
}

impl BiomeHabitat {
    pub const fn label(self) -> &'static str {
        match self {
            BiomeHabitat::RockyRidgeOre => "Rocky Ridge Ore",
            BiomeHabitat::ShorelineOre => "Shoreline Ore",
            BiomeHabitat::ForestHerbMushroom => "Forest Herbs & Mushrooms",
            BiomeHabitat::CanonHorizon => "Canon Horizon Landmarks",
        }
    }
}

/// Visual sub-kind for canon horizon silhouettes.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum HorizonKind {
    CrystalSpires,
    HeartwoodRidge,
    ThresholdMonolith,
}

/// Static deterministic specification for one streamed 3D world cluster.
#[derive(Copy, Clone, Debug)]
pub struct ClusterSpec {
    pub id: &'static str,
    pub label: &'static str,
    pub realm_name: &'static str,
    pub habitat: BiomeHabitat,
    pub x: f32,
    pub z: f32,
    pub scale: f32,
    pub yaw_rad: f32,
    pub horizon: Option<HorizonKind>,
}

/// Clear margin every wild resource cluster keeps outside the paved court rim.
pub const COURT_CLEAR_MARGIN_M: f32 = 4.0;
/// Sanctuary moat (water) annulus, read from the live water layout.
pub const MOAT_INNER_R: f32 = crate::water::BATH_INNER;
pub const MOAT_OUTER_R: f32 = crate::water::BATH_OUTER;
/// Habitat tags shown for Sanctuary-adjacent clusters and horizon landmarks.
pub const TAG_PERIMETER_RIDGE: &str = "Sanctuary Perimeter Ridge";
pub const TAG_SHORELINE_SHELF: &str = "Sanctuary Shoreline Shelf";
pub const TAG_FOREST_BELT: &str = "Sanctuary Forest Belt";
pub const TAG_SPIRES_HORIZON: &str = "Crystal Spires Horizon";
pub const TAG_HEARTWOOD_HORIZON: &str = "Verdant Heartwood Horizon";
pub const TAG_THRESHOLD_HORIZON: &str = "The Threshold Horizon";

/// 18 deterministic, biome-logical 3D clusters around Sanctuary and its canon horizon:
/// - 3 Rocky Ridge Ore clusters on the second terrace shelf (70-110 m), past the moat
/// - 3 Shoreline Ore clusters on the forest-belt shelf beside the moat's inner shore
/// - 6 Forest Herb & Mushroom groves on the forest-belt floor beside belt trees
/// - 6 Canon Horizon Landmarks on the distant horizon (124-152 m)
///
/// Every wild resource cluster sits at least COURT_RADIUS + COURT_CLEAR_MARGIN_M from the
/// origin, clear of the paved Sanctuary court (t3387u biome-logical placement).
pub const CLUSTER_CATALOG: &[ClusterSpec] = &[
    // --- Rocky Ridge Ore (3): second terrace shelf past the moat ---
    ClusterSpec {
        id: "ore_ridge_nw",
        label: "Highland Gold-Iron Seam",
        realm_name: TAG_PERIMETER_RIDGE,
        habitat: BiomeHabitat::RockyRidgeOre,
        x: -27.4,
        z: -75.2,
        scale: 1.35,
        yaw_rad: 0.45,
        horizon: None,
    },
    ClusterSpec {
        id: "ore_ridge_n",
        label: "Obsidian Ridge Vein",
        realm_name: TAG_PERIMETER_RIDGE,
        habitat: BiomeHabitat::RockyRidgeOre,
        x: -13.9,
        z: -78.8,
        scale: 1.40,
        yaw_rad: 1.85,
        horizon: None,
    },
    ClusterSpec {
        id: "ore_ridge_ne",
        label: "Threshold Basalt Outcrop",
        realm_name: TAG_PERIMETER_RIDGE,
        habitat: BiomeHabitat::RockyRidgeOre,
        x: 40.0,
        z: -69.3,
        scale: 1.45,
        yaw_rad: 2.60,
        horizon: None,
    },
    // --- Shoreline Ore (3): shelf beside the moat's inner shore (48 m) ---
    ClusterSpec {
        id: "ore_shore_nw",
        label: "Terrace Rim Shoreline Ore",
        realm_name: TAG_SHORELINE_SHELF,
        habitat: BiomeHabitat::ShorelineOre,
        x: -4.1,
        z: -46.0,
        scale: 1.20,
        yaw_rad: 0.90,
        horizon: None,
    },
    ClusterSpec {
        id: "ore_shore_n",
        label: "Water-Edge Cobalt Vein",
        realm_name: TAG_SHORELINE_SHELF,
        habitat: BiomeHabitat::ShorelineOre,
        x: 8.0,
        z: -45.5,
        scale: 1.20,
        yaw_rad: 3.40,
        horizon: None,
    },
    ClusterSpec {
        id: "ore_shore_ne",
        label: "Moat Shore Cobalt Seam",
        realm_name: TAG_SHORELINE_SHELF,
        habitat: BiomeHabitat::ShorelineOre,
        x: 29.6,
        z: -35.4,
        scale: 1.20,
        yaw_rad: 4.90,
        horizon: None,
    },
    // --- Forest Belt Herb & Mushroom Groves (6) ---
    ClusterSpec {
        id: "grove_belt_nw",
        label: "Canopy Emerald Fern & Shroom Grove",
        realm_name: TAG_FOREST_BELT,
        habitat: BiomeHabitat::ForestHerbMushroom,
        x: -42.4,
        z: -18.2,
        scale: 1.15,
        yaw_rad: 0.30,
        horizon: None,
    },
    ClusterSpec {
        id: "grove_belt_nnw",
        label: "Heartwood Spore & Herb Patch",
        realm_name: TAG_FOREST_BELT,
        habitat: BiomeHabitat::ForestHerbMushroom,
        x: -26.2,
        z: -38.0,
        scale: 1.15,
        yaw_rad: 1.40,
        horizon: None,
    },
    ClusterSpec {
        id: "grove_belt_n",
        label: "Luminous Indigo Cap Cluster",
        realm_name: TAG_FOREST_BELT,
        habitat: BiomeHabitat::ForestHerbMushroom,
        x: -19.4,
        z: -42.0,
        scale: 1.15,
        yaw_rad: 2.35,
        horizon: None,
    },
    ClusterSpec {
        id: "grove_belt_nne",
        label: "Sunlit Goldcap Herb Ring",
        realm_name: TAG_FOREST_BELT,
        habitat: BiomeHabitat::ForestHerbMushroom,
        x: 14.2,
        z: -44.0,
        scale: 1.15,
        yaw_rad: 3.90,
        horizon: None,
    },
    ClusterSpec {
        id: "grove_belt_ne",
        label: "Deep Canopy Herb Hollow",
        realm_name: TAG_FOREST_BELT,
        habitat: BiomeHabitat::ForestHerbMushroom,
        x: 23.1,
        z: -40.0,
        scale: 1.15,
        yaw_rad: 5.10,
        horizon: None,
    },
    ClusterSpec {
        id: "grove_belt_w",
        label: "Heartwood Fern Terrace",
        realm_name: TAG_FOREST_BELT,
        habitat: BiomeHabitat::ForestHerbMushroom,
        x: -45.3,
        z: -9.1,
        scale: 1.15,
        yaw_rad: 0.85,
        horizon: None,
    },
    // --- Canon Horizon Landmarks (6) ---
    ClusterSpec {
        id: "horizon_spires_nw",
        label: "Crystal Spires Pinnacle",
        realm_name: TAG_SPIRES_HORIZON,
        habitat: BiomeHabitat::CanonHorizon,
        x: -57.2,
        z: -116.8,
        scale: 1.20,
        yaw_rad: 0.25,
        horizon: Some(HorizonKind::CrystalSpires),
    },
    ClusterSpec {
        id: "horizon_spires_n",
        label: "Crystal Spires Crown",
        realm_name: TAG_SPIRES_HORIZON,
        habitat: BiomeHabitat::CanonHorizon,
        x: 4.5,
        z: -129.9,
        scale: 1.30,
        yaw_rad: 1.10,
        horizon: Some(HorizonKind::CrystalSpires),
    },
    ClusterSpec {
        id: "horizon_heartwood_w",
        label: "Verdant Heartwood Canopy Ridge",
        realm_name: TAG_HEARTWOOD_HORIZON,
        habitat: BiomeHabitat::CanonHorizon,
        x: -106.5,
        z: -74.6,
        scale: 1.40,
        yaw_rad: 0.65,
        horizon: Some(HorizonKind::HeartwoodRidge),
    },
    ClusterSpec {
        id: "horizon_threshold_ne",
        label: "The Threshold Relay Monolith",
        realm_name: TAG_THRESHOLD_HORIZON,
        habitat: BiomeHabitat::CanonHorizon,
        x: 80.1,
        z: -102.3,
        scale: 1.35,
        yaw_rad: 2.15,
        horizon: Some(HorizonKind::ThresholdMonolith),
    },
    ClusterSpec {
        id: "horizon_heartwood_far_sw",
        label: "Outer Heartwood Arch",
        realm_name: TAG_HEARTWOOD_HORIZON,
        habitat: BiomeHabitat::CanonHorizon,
        x: -132.0,
        z: 62.0,
        scale: 1.60,
        yaw_rad: 3.70,
        horizon: Some(HorizonKind::HeartwoodRidge),
    },
    ClusterSpec {
        id: "horizon_threshold_far_e",
        label: "Far Threshold Spire Pylon",
        realm_name: TAG_THRESHOLD_HORIZON,
        habitat: BiomeHabitat::CanonHorizon,
        x: 148.0,
        z: -34.0,
        scale: 1.55,
        yaw_rad: 4.45,
        horizon: Some(HorizonKind::ThresholdMonolith),
    },
];

// --- ECS Components & Live Telemetry -------------------------------------------------------------

/// Component attached to each streamed 3D world cluster root entity.
#[derive(Component, Debug, Clone)]
pub struct StreamedCluster {
    pub id: &'static str,
    pub label: &'static str,
    pub realm_name: &'static str,
    pub habitat: BiomeHabitat,
    pub chunk: ChunkCoord,
    pub world_xz: Vec2,
    pub band: LodBand,
}

/// Child mesh visibility tier inside a `StreamedCluster`.
#[derive(Component, Copy, Clone, Debug, PartialEq, Eq)]
pub struct LodDetailTier(pub LodBand);

/// Detail Budget tier of a child sub-mesh, driven live by the active LOD preset:
/// `Primary` is always drawn while its cluster is in Near / Mid / Far, `Secondary` is
/// drawn at a Detail Budget of 75% or more, and `FineAccent` only at 100%.
#[derive(Component, Copy, Clone, Debug, PartialEq, Eq)]
pub enum DetailBudgetTier {
    Primary,
    Secondary,
    FineAccent,
}

impl DetailBudgetTier {
    /// Budget tier that matches an LOD detail tier (Far silhouette = Primary,
    /// Mid detail = Secondary, Near full detail = FineAccent).
    pub const fn from_lod_tier(tier: LodBand) -> Self {
        match tier {
            LodBand::Near => DetailBudgetTier::FineAccent,
            LodBand::Mid => DetailBudgetTier::Secondary,
            LodBand::Far | LodBand::Culled => DetailBudgetTier::Primary,
        }
    }

    /// True when a preset with `detail_budget_pct` draws this tier.
    pub const fn drawn_at_budget(self, detail_budget_pct: u16) -> bool {
        match self {
            DetailBudgetTier::Primary => true,
            DetailBudgetTier::Secondary => detail_budget_pct >= 75,
            DetailBudgetTier::FineAccent => detail_budget_pct >= 100,
        }
    }
}

/// True when a child sub-mesh is drawn: its cluster band allows its LOD tier, its
/// cluster is not culled, and the active Detail Budget allows its budget tier.
pub const fn detail_part_visible(
    band: LodBand,
    lod_tier: LodBand,
    budget_tier: DetailBudgetTier,
    detail_budget_pct: u16,
) -> bool {
    band.shows_tier(lod_tier) && budget_tier.drawn_at_budget(detail_budget_pct)
}

/// Counts of streamed clusters across the four LOD bands.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct BandCounts {
    pub near: usize,
    pub mid: usize,
    pub far: usize,
    pub culled: usize,
}

impl BandCounts {
    pub fn record(&mut self, band: LodBand) {
        match band {
            LodBand::Near => self.near += 1,
            LodBand::Mid => self.mid += 1,
            LodBand::Far => self.far += 1,
            LodBand::Culled => self.culled += 1,
        }
    }

    pub const fn total(self) -> usize {
        self.near + self.mid + self.far + self.culled
    }
}

/// Live resource holding World Streaming & LOD state, preset, and streaming counts.
#[derive(Resource, Debug, Clone)]
pub struct WorldStreamLodState {
    pub open: bool,
    pub preset: LodPreset,
    pub player_chunk: ChunkCoord,
    pub player_xz: Vec2,
    pub total_counts: BandCounts,
    pub ore_counts: BandCounts,
    pub herb_counts: BandCounts,
    pub horizon_counts: BandCounts,
    pub active_chunks: usize,
    /// Sub-meshes currently drawn across all streamed clusters (Detail Budget live).
    pub active_detail_parts: usize,
    /// Sub-meshes that exist across all streamed clusters.
    pub total_detail_parts: usize,
    pub notice: String,
    pub loaded: bool,
    pub dirty: bool,
    pub preset_changed: bool,
    pub close_request: bool,
}

impl Default for WorldStreamLodState {
    fn default() -> Self {
        Self {
            open: false,
            preset: LodPreset::Balanced,
            player_chunk: ChunkCoord::default(),
            player_xz: Vec2::ZERO,
            total_counts: BandCounts::default(),
            ore_counts: BandCounts::default(),
            herb_counts: BandCounts::default(),
            horizon_counts: BandCounts::default(),
            active_chunks: 0,
            active_detail_parts: 0,
            total_detail_parts: 0,
            notice: SURVEY_NOTICE.to_string(),
            loaded: false,
            dirty: false,
            preset_changed: true,
            close_request: false,
        }
    }
}

impl WorldStreamLodState {
    pub fn set_preset(&mut self, preset: LodPreset) {
        if self.preset != preset {
            self.preset = preset;
            self.dirty = true;
            self.preset_changed = true;
            self.notice = format!("Vista Detail set to {}.", preset.label());
        }
    }

    pub fn to_save(&self) -> WorldStreamLodSave {
        WorldStreamLodSave {
            v: WORLD_LOD_V,
            preset: self.preset.key().to_string(),
        }
    }

    pub fn apply_save(&mut self, save: WorldStreamLodSave) {
        let parsed = LodPreset::from_key(&save.preset).unwrap_or(LodPreset::Balanced);
        self.preset = parsed;
        self.preset_changed = true;
    }
}

// --- Resilient Persistence -----------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WorldStreamLodSave {
    pub v: u16,
    pub preset: String,
}

impl Default for WorldStreamLodSave {
    fn default() -> Self {
        Self {
            v: WORLD_LOD_V,
            preset: LodPreset::Balanced.key().to_string(),
        }
    }
}

#[derive(Resource, Debug, Clone)]
pub struct WorldStreamLodStore(pub WorldStreamLodStoreTarget);

#[derive(Debug, Clone)]
pub enum WorldStreamLodStoreTarget {
    UserDir,
    File(std::path::PathBuf),
    Disabled,
}

impl Default for WorldStreamLodStore {
    fn default() -> Self {
        #[cfg(test)]
        {
            Self(WorldStreamLodStoreTarget::Disabled)
        }
        #[cfg(not(test))]
        {
            Self(WorldStreamLodStoreTarget::UserDir)
        }
    }
}

impl WorldStreamLodStore {
    fn read_raw(&self) -> Option<String> {
        match &self.0 {
            WorldStreamLodStoreTarget::UserDir => {
                shared::user_persist::read_named(WORLD_LOD_FILE).ok()
            }
            WorldStreamLodStoreTarget::File(p) => std::fs::read_to_string(p).ok(),
            WorldStreamLodStoreTarget::Disabled => None,
        }
    }

    fn write_raw(&self, raw: String) -> std::io::Result<()> {
        match &self.0 {
            WorldStreamLodStoreTarget::UserDir => {
                shared::user_persist::write_named(WORLD_LOD_FILE, raw)
            }
            WorldStreamLodStoreTarget::File(p) => {
                if let Some(parent) = p.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                std::fs::write(p, raw)
            }
            WorldStreamLodStoreTarget::Disabled => Ok(()),
        }
    }

    pub fn load(&self) -> Option<WorldStreamLodSave> {
        self.read_raw()
            .and_then(|raw| serde_json::from_str::<WorldStreamLodSave>(&raw).ok())
    }

    pub fn save(&self, state: &WorldStreamLodState) {
        if let Ok(json) = serde_json::to_string_pretty(&state.to_save()) {
            let _ = self.write_raw(json);
        }
    }
}

/// True when a listed Keybinds action has been rebound onto `WORLD_LOD_KEY`.
pub fn world_lod_key_claimed(map: &crate::keybind_remap::KeybindMap) -> bool {
    crate::keybind_remap::KeybindAction::ALL
        .iter()
        .any(|a| map.key(*a) == WORLD_LOD_KEY)
}

/// Header line: where the surveyor stands in Sanctuary and which way they face.
pub fn survey_sector_line(p: Vec2) -> String {
    let sector = match (p.x >= 0.0, p.y >= 0.0) {
        (true, true) => "south-east",
        (false, true) => "south-west",
        (true, false) => "north-east",
        (false, false) => "north-west",
    };
    if p.length() < 12.0 {
        "Surveying from the Sanctuary Heart".to_string()
    } else {
        format!("Surveying the {sector} grounds of Sanctuary")
    }
}

/// Vista Detail line: the chosen preset in plain words.
pub fn vista_detail_line(preset: LodPreset) -> String {
    let reach = match preset {
        LodPreset::High => "full detail carried far toward the horizon",
        LodPreset::Balanced => "full detail nearby, simpler shapes toward the horizon",
        LodPreset::Performance => "simpler shapes sooner, for a lighter view",
    };
    format!("Vista Detail: {}   |   {reach}", preset.label())
}

/// Every fixed string drawn on the Horizon & Region Survey panel.
pub fn survey_panel_copy() -> Vec<String> {
    let mut out = vec![
        PANEL_TITLE.to_string(),
        SUBTITLE_TEXT.to_string(),
        CANON_REGIONS_LINE.to_string(),
        CANON_HORIZONS_LINE.to_string(),
        FOOTER_HINT.to_string(),
        SURVEY_NOTICE.to_string(),
        "Vista Detail".to_string(),
        "Habitats & Horizons of the Reach".to_string(),
        survey_sector_line(Vec2::ZERO),
        survey_sector_line(Vec2::new(40.0, -40.0)),
    ];
    for p in LodPreset::ALL {
        out.push(vista_detail_line(p));
        let mut s = WorldStreamLodState::default();
        s.set_preset(p);
        out.push(s.notice.clone());
    }
    for b in LodBand::ALL {
        out.push(b.survey_label().to_string());
    }
    out
}

/// Collects all player-visible strings for canon & anti-roadmap leak checks.
pub fn all_player_copy() -> Vec<String> {
    let mut out = vec![
        PANEL_TITLE.to_string(),
        SUBTITLE_TEXT.to_string(),
        CANON_REGIONS_LINE.to_string(),
        FOOTER_HINT.to_string(),
    ];
    for p in LodPreset::ALL {
        out.push(p.label().to_string());
    }
    for b in LodBand::ALL {
        out.push(b.label().to_string());
        out.push(b.detail_label().to_string());
    }
    for spec in CLUSTER_CATALOG {
        out.push(spec.label.to_string());
        out.push(spec.realm_name.to_string());
        out.push(spec.habitat.label().to_string());
    }
    out
}

// --- 3D Cluster Spawning -------------------------------------------------------------------------

fn solid_mat(c: [f32; 3], metallic: f32, roughness: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(c[0], c[1], c[2]),
        metallic,
        perceptual_roughness: roughness,
        ..default()
    }
}

fn glow_mat(c: [f32; 3], k: f32, metallic: f32, roughness: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(c[0], c[1], c[2]),
        emissive: LinearRgba::rgb(c[0] * k, c[1] * k, c[2] * k),
        metallic,
        perceptual_roughness: roughness,
        ..default()
    }
}

struct ClusterArtKit {
    rock_big: Handle<Mesh>,
    rock_mid: Handle<Mesh>,
    shard_tall: Handle<Mesh>,
    shard_small: Handle<Mesh>,
    gem: Handle<Mesh>,
    plinth: Handle<Mesh>,
    fern_blade: Handle<Mesh>,
    shroom_stem: Handle<Mesh>,
    shroom_cap: Handle<Mesh>,
    spire_tall: Handle<Mesh>,
    monolith_body: Handle<Mesh>,
    canopy_dome: Handle<Mesh>,

    obsidian: Handle<StandardMaterial>,
    slate: Handle<StandardMaterial>,
    ore_gold: Handle<StandardMaterial>,
    ore_blue: Handle<StandardMaterial>,
    ore_amber: Handle<StandardMaterial>,
    herb_emerald: Handle<StandardMaterial>,
    herb_teal: Handle<StandardMaterial>,
    shroom_indigo: Handle<StandardMaterial>,
    shroom_gold: Handle<StandardMaterial>,
    shroom_stem_mat: Handle<StandardMaterial>,
    spire_azure: Handle<StandardMaterial>,
    spire_violet: Handle<StandardMaterial>,
    monolith_mat: Handle<StandardMaterial>,
}

impl ClusterArtKit {
    fn build(meshes: &mut Assets<Mesh>, mats: &mut Assets<StandardMaterial>) -> Self {
        Self {
            rock_big: meshes.add(rock_mesh(0.95)),
            rock_mid: meshes.add(rock_mesh(0.55)),
            shard_tall: meshes.add(crystal_shard_mesh(0.24, 1.35)),
            shard_small: meshes.add(crystal_shard_mesh(0.14, 0.72)),
            gem: meshes.add(faceted_gem_mesh(0.26, 0.56)),
            plinth: meshes.add(octagonal_plinth_mesh(1.15, 0.28, 0.08)),
            fern_blade: meshes.add(banner_cloth_mesh(0.32, 1.15, 0.24)),
            shroom_stem: meshes.add(
                lathe(
                    &[(0.11, 0.0), (0.075, 0.30), (0.095, 0.56)],
                    7,
                    0.04,
                    false,
                    11,
                )
                .into_mesh(),
            ),
            shroom_cap: meshes.add(
                lathe(
                    &[(0.38, 0.0), (0.44, 0.10), (0.28, 0.28), (0.0, 0.38)],
                    9,
                    0.06,
                    true,
                    17,
                )
                .into_mesh(),
            ),
            spire_tall: meshes.add(crystal_shard_mesh(3.8, 26.0)),
            monolith_body: meshes.add(octagonal_plinth_mesh(3.2, 24.0, 0.55)),
            canopy_dome: meshes.add({
                let mut s = Soup::new();
                lump(
                    &mut s,
                    Vec3::new(0.0, 4.0, 0.0),
                    (11.0, 8.5),
                    (5, 9),
                    (0.12, 29),
                );
                s.into_mesh()
            }),

            obsidian: mats.add(solid_mat(OBSIDIAN_ROCK, 0.18, 0.58)),
            slate: mats.add(solid_mat(SLATE_HIGHLIGHT, 0.26, 0.44)),
            ore_gold: mats.add(glow_mat(ORE_GOLD, 0.65, 0.85, 0.22)),
            ore_blue: mats.add(glow_mat(ORE_STEEL_BLUE, 0.55, 0.72, 0.24)),
            ore_amber: mats.add(glow_mat(ORE_AMBER, 0.75, 0.50, 0.26)),
            herb_emerald: mats.add(glow_mat(HERB_EMERALD, 0.22, 0.05, 0.42)),
            herb_teal: mats.add(solid_mat(HERB_TEAL, 0.06, 0.48)),
            shroom_indigo: mats.add(glow_mat(SHROOM_INDIGO, 0.70, 0.12, 0.32)),
            shroom_gold: mats.add(glow_mat(SHROOM_GOLD, 0.65, 0.20, 0.30)),
            shroom_stem_mat: mats.add(solid_mat(SHROOM_STEM, 0.05, 0.55)),
            spire_azure: mats.add(glow_mat(SPIRE_AZURE, 0.48, 0.45, 0.22)),
            spire_violet: mats.add(glow_mat(SPIRE_VIOLET, 0.42, 0.38, 0.28)),
            monolith_mat: mats.add(solid_mat(MONOLITH_OBSIDIAN, 0.32, 0.40)),
        }
    }
}

fn spawn_tier_part(
    parent: &mut ChildSpawnerCommands,
    tier: LodBand,
    mesh: Handle<Mesh>,
    mat: Handle<StandardMaterial>,
    tf: Transform,
) {
    crate::world_props::part(parent, mesh, mat, tf).insert((
        LodDetailTier(tier),
        DetailBudgetTier::from_lod_tier(tier),
        Visibility::Inherited,
    ));
}

fn spawn_world_stream_clusters(
    mut commands: Commands,
    mut meshes: Option<ResMut<Assets<Mesh>>>,
    mut mats: Option<ResMut<Assets<StandardMaterial>>>,
) {
    let art = match (meshes.as_deref_mut(), mats.as_deref_mut()) {
        (Some(m), Some(mt)) => Some(ClusterArtKit::build(m, mt)),
        _ => None,
    };

    let init_radii = LodPreset::Balanced.radii();

    for spec in CLUSTER_CATALOG {
        let pos_xz = Vec2::new(spec.x, spec.z);
        let y = terrace_height(spec.x, spec.z);
        let initial_band = evaluate_lod_band(pos_xz.length(), None, init_radii);
        let chunk = ChunkCoord::from_world_xz(spec.x, spec.z);

        let root_vis = if initial_band == LodBand::Culled {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };

        commands
            .spawn((
                StreamedCluster {
                    id: spec.id,
                    label: spec.label,
                    realm_name: spec.realm_name,
                    habitat: spec.habitat,
                    chunk,
                    world_xz: pos_xz,
                    band: initial_band,
                },
                Name::new(format!("StreamedCluster:{}", spec.id)),
                Transform::from_xyz(spec.x, y, spec.z)
                    .with_rotation(Quat::from_rotation_y(spec.yaw_rad))
                    .with_scale(Vec3::splat(spec.scale)),
                root_vis,
            ))
            .with_children(|c| {
                let Some(kit) = art.as_ref() else {
                    // MinimalPlugins headless test harness: still spawn tier markers so ECS tests
                    // verify live visibility transitions across Near / Mid / Far / Culled.
                    for tier in [LodBand::Far, LodBand::Mid, LodBand::Near] {
                        c.spawn((
                            LodDetailTier(tier),
                            DetailBudgetTier::from_lod_tier(tier),
                            Visibility::Inherited,
                        ));
                    }
                    return;
                };

                match spec.habitat {
                    BiomeHabitat::RockyRidgeOre | BiomeHabitat::ShorelineOre => {
                        let vein_mat = if spec.habitat == BiomeHabitat::ShorelineOre {
                            kit.ore_blue.clone()
                        } else {
                            kit.ore_gold.clone()
                        };
                        // Far silhouette: primary angular obsidian ridge rock
                        spawn_tier_part(
                            c,
                            LodBand::Far,
                            kit.rock_big.clone(),
                            kit.obsidian.clone(),
                            Transform::from_xyz(0.0, 0.48, 0.0)
                                .with_scale(Vec3::new(1.3, 1.05, 1.15)),
                        );
                        // Mid detail: secondary slate boulder + main metallic ore seam
                        spawn_tier_part(
                            c,
                            LodBand::Mid,
                            kit.rock_mid.clone(),
                            kit.slate.clone(),
                            Transform::from_xyz(0.75, 0.30, -0.42),
                        );
                        spawn_tier_part(
                            c,
                            LodBand::Mid,
                            kit.shard_tall.clone(),
                            vein_mat.clone(),
                            Transform::from_xyz(-0.18, 0.72, 0.14).with_rotation(Quat::from_euler(
                                EulerRot::XYZ,
                                0.22,
                                0.3,
                                -0.25,
                            )),
                        );
                        // Near full detail: multi-faceted gold/amber crystal veins + anchor rubble
                        spawn_tier_part(
                            c,
                            LodBand::Near,
                            kit.shard_small.clone(),
                            kit.ore_gold.clone(),
                            Transform::from_xyz(0.45, 0.56, 0.38).with_rotation(Quat::from_euler(
                                EulerRot::XYZ,
                                -0.25,
                                0.6,
                                0.35,
                            )),
                        );
                        spawn_tier_part(
                            c,
                            LodBand::Near,
                            kit.shard_small.clone(),
                            kit.ore_amber.clone(),
                            Transform::from_xyz(-0.62, 0.46, -0.35)
                                .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.30, -0.4, -0.42)),
                        );
                        spawn_tier_part(
                            c,
                            LodBand::Near,
                            kit.gem.clone(),
                            vein_mat,
                            Transform::from_xyz(0.10, 1.15, -0.10),
                        );
                    }
                    BiomeHabitat::ForestHerbMushroom => {
                        // Far silhouette: soft emerald herb mound
                        spawn_tier_part(
                            c,
                            LodBand::Far,
                            kit.fern_blade.clone(),
                            kit.herb_teal.clone(),
                            Transform::from_xyz(0.0, 0.18, 0.0)
                                .with_scale(Vec3::new(3.2, 2.2, 1.1)),
                        );
                        // Mid detail: primary luminous indigo mushroom + radiant emerald ferns
                        spawn_tier_part(
                            c,
                            LodBand::Mid,
                            kit.shroom_stem.clone(),
                            kit.shroom_stem_mat.clone(),
                            Transform::from_xyz(0.0, 0.28, 0.0),
                        );
                        spawn_tier_part(
                            c,
                            LodBand::Mid,
                            kit.shroom_cap.clone(),
                            kit.shroom_indigo.clone(),
                            Transform::from_xyz(0.0, 0.68, 0.0).with_scale(Vec3::splat(1.25)),
                        );
                        for i in 0..4 {
                            let angle = (i as f32) * std::f32::consts::FRAC_PI_2 + 0.35;
                            spawn_tier_part(
                                c,
                                LodBand::Mid,
                                kit.fern_blade.clone(),
                                kit.herb_emerald.clone(),
                                Transform::from_xyz(angle.cos() * 0.42, 0.22, angle.sin() * 0.42)
                                    .with_rotation(Quat::from_euler(
                                        EulerRot::YXZ,
                                        -angle,
                                        -0.32,
                                        0.0,
                                    )),
                            );
                        }
                        // Near full detail: companion goldcap & indigo mushrooms + luminous spore gem
                        for (dx, dz, s, is_gold) in [
                            (0.55, 0.32, 0.80, true),
                            (-0.50, 0.40, 0.72, false),
                            (0.18, -0.56, 0.66, true),
                        ] {
                            let cap_mat = if is_gold {
                                kit.shroom_gold.clone()
                            } else {
                                kit.shroom_indigo.clone()
                            };
                            spawn_tier_part(
                                c,
                                LodBand::Near,
                                kit.shroom_stem.clone(),
                                kit.shroom_stem_mat.clone(),
                                Transform::from_xyz(dx, 0.22 * s, dz).with_scale(Vec3::splat(s)),
                            );
                            spawn_tier_part(
                                c,
                                LodBand::Near,
                                kit.shroom_cap.clone(),
                                cap_mat,
                                Transform::from_xyz(dx, 0.56 * s, dz)
                                    .with_scale(Vec3::splat(s * 1.1)),
                            );
                        }
                        spawn_tier_part(
                            c,
                            LodBand::Near,
                            kit.gem.clone(),
                            kit.shroom_gold.clone(),
                            Transform::from_xyz(0.0, 1.05, 0.0).with_scale(Vec3::splat(0.45)),
                        );
                    }
                    BiomeHabitat::CanonHorizon => {
                        match spec.horizon.unwrap_or(HorizonKind::CrystalSpires) {
                            HorizonKind::CrystalSpires => {
                                // Far silhouette: grand Crystal Spires pinnacle cluster
                                spawn_tier_part(
                                    c,
                                    LodBand::Far,
                                    kit.spire_tall.clone(),
                                    kit.spire_azure.clone(),
                                    Transform::from_xyz(0.0, -0.3, 0.0),
                                );
                                spawn_tier_part(
                                    c,
                                    LodBand::Far,
                                    kit.spire_tall.clone(),
                                    kit.spire_violet.clone(),
                                    Transform::from_xyz(4.6, -0.3, -2.0)
                                        .with_rotation(Quat::from_rotation_z(-0.14))
                                        .with_scale(Vec3::splat(0.72)),
                                );
                                spawn_tier_part(
                                    c,
                                    LodBand::Far,
                                    kit.spire_tall.clone(),
                                    kit.ore_gold.clone(),
                                    Transform::from_xyz(-4.2, -0.3, 1.8)
                                        .with_rotation(Quat::from_rotation_z(0.16))
                                        .with_scale(Vec3::splat(0.56)),
                                );
                                // Mid detail: terraced plinth collar
                                spawn_tier_part(
                                    c,
                                    LodBand::Mid,
                                    kit.plinth.clone(),
                                    kit.obsidian.clone(),
                                    Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::splat(6.5)),
                                );
                            }
                            HorizonKind::HeartwoodRidge => {
                                // Far silhouette: verdant emerald-teal canopy crown
                                spawn_tier_part(
                                    c,
                                    LodBand::Far,
                                    kit.canopy_dome.clone(),
                                    kit.herb_teal.clone(),
                                    Transform::from_xyz(0.0, 4.0, 0.0)
                                        .with_scale(Vec3::new(1.5, 0.85, 1.25)),
                                );
                                spawn_tier_part(
                                    c,
                                    LodBand::Far,
                                    kit.canopy_dome.clone(),
                                    kit.herb_emerald.clone(),
                                    Transform::from_xyz(-8.5, 2.0, 3.0)
                                        .with_scale(Vec3::new(1.1, 0.78, 1.0)),
                                );
                                spawn_tier_part(
                                    c,
                                    LodBand::Far,
                                    kit.monolith_body.clone(),
                                    kit.obsidian.clone(),
                                    Transform::from_xyz(0.0, 0.0, 0.0)
                                        .with_scale(Vec3::new(0.75, 0.55, 0.75)),
                                );
                                // Mid detail: gold-lit upper crown accent
                                spawn_tier_part(
                                    c,
                                    LodBand::Mid,
                                    kit.gem.clone(),
                                    kit.ore_gold.clone(),
                                    Transform::from_xyz(0.0, 15.0, 0.0)
                                        .with_scale(Vec3::splat(4.5)),
                                );
                            }
                            HorizonKind::ThresholdMonolith => {
                                // Far silhouette: towering obsidian relay pylon with amber beacon
                                spawn_tier_part(
                                    c,
                                    LodBand::Far,
                                    kit.monolith_body.clone(),
                                    kit.monolith_mat.clone(),
                                    Transform::from_xyz(0.0, 0.0, 0.0),
                                );
                                spawn_tier_part(
                                    c,
                                    LodBand::Far,
                                    kit.gem.clone(),
                                    kit.ore_amber.clone(),
                                    Transform::from_xyz(0.0, 24.2, 0.0)
                                        .with_scale(Vec3::splat(6.0)),
                                );
                                // Mid detail: flanking gold relay fins
                                spawn_tier_part(
                                    c,
                                    LodBand::Mid,
                                    kit.shard_tall.clone(),
                                    kit.ore_gold.clone(),
                                    Transform::from_xyz(4.4, 0.0, 0.0).with_scale(Vec3::splat(6.0)),
                                );
                                spawn_tier_part(
                                    c,
                                    LodBand::Mid,
                                    kit.shard_tall.clone(),
                                    kit.ore_gold.clone(),
                                    Transform::from_xyz(-4.4, 0.0, 0.0)
                                        .with_scale(Vec3::splat(6.0)),
                                );
                            }
                        }
                    }
                }
            });
    }
}

// --- UI Marker Components ------------------------------------------------------------------------

#[derive(Component)]
pub struct WorldLodRoot;

#[derive(Component)]
struct WorldLodCloseBtn;

#[derive(Component)]
struct WorldLodPresetBtn(LodPreset);

#[derive(Component)]
struct WorldLodHeaderMeta;

#[derive(Component)]
struct WorldLodRadiiSummary;

#[derive(Component)]
struct WorldLodBandCountText(LodBand);

#[derive(Component)]
struct WorldLodHabitatRowText(usize);

#[derive(Component)]
struct WorldLodNoticeText;

// --- UI Spawn ------------------------------------------------------------------------------------

fn button_node(w: f32, h: f32) -> Node {
    Node {
        width: Val::Px(w),
        height: Val::Px(h),
        border: UiRect::all(Val::Px(1.5)),
        border_radius: BorderRadius::all(Val::Px(6.0)),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    }
}

fn spawn_world_lod_ui(mut commands: Commands) {
    // Opt-in World Streaming & LOD overlay (closed by default).
    commands
        .spawn((
            WorldLodRoot,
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
            GlobalZIndex(LIVED_UI_Z_LEDGER + 8),
            Visibility::Hidden,
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(PANEL_W),
                    height: Val::Px(PANEL_H),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(18.0)),
                    row_gap: Val::Px(11.0),
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(12.0)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(PANEL_BG),
                BorderColor::all(GOLD),
            ))
            .with_children(|p| {
                // Header bar
                p.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|hdr| {
                    hdr.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(2.0),
                        ..default()
                    })
                    .with_children(|col| {
                        col.spawn((
                            Text::new(PANEL_TITLE),
                            ui_kit::font(22.0),
                            TextColor(GOLD_SOFT),
                        ));
                        col.spawn((
                            Text::new(SUBTITLE_TEXT),
                            ui_kit::font(11.5),
                            TextColor(TEXT_DIM),
                        ));
                    });

                    hdr.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(12.0),
                        ..default()
                    })
                    .with_children(|right| {
                        right.spawn((
                            WorldLodHeaderMeta,
                            Text::new("Chunk (0, 0)  |  24m Grid"),
                            ui_kit::font(12.5),
                            TextColor(AZURE),
                        ));
                        right
                            .spawn((
                                WorldLodCloseBtn,
                                bevy::ui_widgets::Button,
                                button_node(78.0, 30.0),
                                BackgroundColor(BTN_OFF),
                                BorderColor::all(GOLD),
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    Text::new("Close"),
                                    ui_kit::font(13.0),
                                    TextColor(TEXT_MAIN),
                                ));
                            });
                    });
                });

                // Preset selector pane
                p.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(Val::Px(11.0)),
                        row_gap: Val::Px(8.0),
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(8.0)),
                        ..default()
                    },
                    BackgroundColor(INSET_BG),
                    BorderColor::all(PURPLE),
                ))
                .with_children(|box_p| {
                    box_p
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|row| {
                            row.spawn((
                                Text::new("Vista Detail"),
                                ui_kit::font(14.0),
                                TextColor(GOLD_SOFT),
                            ));
                            row.spawn(Node {
                                flex_direction: FlexDirection::Row,
                                column_gap: Val::Px(8.0),
                                ..default()
                            })
                            .with_children(|btns| {
                                for preset in LodPreset::ALL {
                                    btns.spawn((
                                        WorldLodPresetBtn(preset),
                                        bevy::ui_widgets::Button,
                                        button_node(126.0, 30.0),
                                        BackgroundColor(BTN_OFF),
                                        BorderColor::all(PURPLE),
                                    ))
                                    .with_children(|b| {
                                        b.spawn((
                                            Text::new(preset.label()),
                                            ui_kit::font(13.0),
                                            TextColor(TEXT_MAIN),
                                        ));
                                    });
                                }
                            });
                        });

                    box_p.spawn((
                        WorldLodRadiiSummary,
                        Text::new(""),
                        ui_kit::font(12.0),
                        TextColor(TEXT_MAIN),
                    ));
                });

                // Live streaming ring counts (4 tiles)
                p.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(10.0),
                    ..default()
                })
                .with_children(|tiles| {
                    let tile_specs = [
                        (LodBand::Near, EMERALD),
                        (LodBand::Mid, AZURE),
                        (LodBand::Far, AMBER),
                        (LodBand::Culled, STEEL),
                    ];
                    for (band, accent) in tile_specs {
                        tiles
                            .spawn((
                                Node {
                                    flex_grow: 1.0,
                                    flex_direction: FlexDirection::Column,
                                    padding: UiRect::all(Val::Px(10.0)),
                                    row_gap: Val::Px(3.0),
                                    border: UiRect::all(Val::Px(1.5)),
                                    border_radius: BorderRadius::all(Val::Px(8.0)),
                                    ..default()
                                },
                                BackgroundColor(ROW_BG),
                                BorderColor::all(accent),
                            ))
                            .with_children(|t| {
                                t.spawn((
                                    Text::new(band.survey_label()),
                                    ui_kit::font(11.5),
                                    TextColor(accent),
                                ));
                                t.spawn((
                                    WorldLodBandCountText(band),
                                    Text::new("0 sights"),
                                    ui_kit::font(18.0),
                                    TextColor(TEXT_MAIN),
                                ));
                            });
                    }
                });

                // Biome-habitat cluster breakdown pane
                p.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        flex_grow: 1.0,
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(Val::Px(11.0)),
                        row_gap: Val::Px(6.0),
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(8.0)),
                        ..default()
                    },
                    BackgroundColor(INSET_BG),
                    BorderColor::all(PURPLE),
                ))
                .with_children(|hab| {
                    hab.spawn((
                        Text::new("Habitats & Horizons of the Reach"),
                        ui_kit::font(14.0),
                        TextColor(GOLD_SOFT),
                    ));
                    for idx in 0..3 {
                        hab.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::axes(Val::Px(10.0), Val::Px(7.0)),
                                border_radius: BorderRadius::all(Val::Px(6.0)),
                                ..default()
                            },
                            BackgroundColor(ROW_BG),
                        ))
                        .with_children(|r| {
                            r.spawn((
                                WorldLodHabitatRowText(idx),
                                Text::new(""),
                                ui_kit::font(12.5),
                                TextColor(TEXT_MAIN),
                            ));
                        });
                    }
                    hab.spawn((
                        Text::new(CANON_REGIONS_LINE),
                        ui_kit::font(11.0),
                        TextColor(TEXT_DIM),
                    ));
                    hab.spawn((
                        Text::new(CANON_HORIZONS_LINE),
                        ui_kit::font(11.0),
                        TextColor(TEXT_DIM),
                    ));
                });

                // Notice + single-line footer
                p.spawn((
                    WorldLodNoticeText,
                    Text::new(""),
                    ui_kit::font(12.0),
                    TextColor(GOLD_SOFT),
                ));
                p.spawn((
                    Text::new(FOOTER_HINT),
                    ui_kit::font(11.5),
                    TextColor(TEXT_DIM),
                ));
            });
        });
}

// --- Systems -------------------------------------------------------------------------------------

#[derive(bevy::ecs::system::SystemParam)]
struct Gates<'w> {
    door: Option<Res<'w, LaunchDoor>>,
    label: Option<Res<'w, HouseLabel>>,
    keybinds: Option<Res<'w, KeybindPanel>>,
    intro: Option<Res<'w, RacialIntroState>>,
    quests: Option<Res<'w, StartingQuestState>>,
}

impl Gates<'_> {
    fn in_yard(&self) -> bool {
        self.door
            .as_deref()
            .is_none_or(|d| *d == LaunchDoor::InYard)
            && !self.label.as_deref().is_some_and(|l| l.settings_open)
            && !self.intro.as_deref().is_some_and(|i| i.active())
    }

    fn blocked(&self) -> bool {
        !self.in_yard()
            || self.keybinds.as_deref().is_some_and(|k| {
                k.open && !matches!(k.capture, crate::keybind_remap::CaptureState::Idle)
            })
            || self.quests.as_deref().is_some_and(|q| q.dialogue_open)
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct OtherPanels<'w> {
    map: Option<ResMut<'w, MapState>>,
    codex: Option<ResMut<'w, CodexState>>,
    group: Option<ResMut<'w, GroupState>>,
    deck: Option<ResMut<'w, CommandDeckState>>,
    endgame: Option<ResMut<'w, EndgameState>>,
}

#[derive(bevy::ecs::system::SystemParam)]
struct WorldLodInputs<'w> {
    kb: ResMut<'w, ButtonInput<KeyCode>>,
    binds: Option<Res<'w, crate::keybind_remap::KeybindMap>>,
}

fn world_lod_keys(
    mut state: ResMut<WorldStreamLodState>,
    mut inputs: WorldLodInputs,
    gates: Gates,
    mut others: OtherPanels,
) {
    if state.close_request {
        state.close_request = false;
        state.open = false;
    }

    if state.open
        && (gates.blocked()
            || others.map.as_deref().is_some_and(|m| m.world_open)
            || others.codex.as_deref().is_some_and(|c| c.open)
            || others.group.as_deref().is_some_and(|g| g.open)
            || others.deck.as_deref().is_some_and(|d| d.open)
            || others.endgame.as_deref().is_some_and(|e| e.open))
    {
        state.open = false;
    }

    if state.open {
        if inputs.kb.just_pressed(KeyCode::Escape) {
            inputs.kb.reset(KeyCode::Escape);
            state.open = false;
            return;
        }
        if inputs.kb.just_pressed(KeyCode::ArrowLeft) {
            inputs.kb.reset(KeyCode::ArrowLeft);
            let prev = state.preset.prev();
            state.set_preset(prev);
        }
        if inputs.kb.just_pressed(KeyCode::ArrowRight) {
            inputs.kb.reset(KeyCode::ArrowRight);
            let next = state.preset.next();
            state.set_preset(next);
        }
        if inputs.kb.just_pressed(KeyCode::Digit1) {
            inputs.kb.reset(KeyCode::Digit1);
            state.set_preset(LodPreset::High);
        }
        if inputs.kb.just_pressed(KeyCode::Digit2) {
            inputs.kb.reset(KeyCode::Digit2);
            state.set_preset(LodPreset::Balanced);
        }
        if inputs.kb.just_pressed(KeyCode::Digit3) {
            inputs.kb.reset(KeyCode::Digit3);
            state.set_preset(LodPreset::Performance);
        }
    }

    let claimed = inputs.binds.as_deref().is_some_and(world_lod_key_claimed);
    let key = inputs.kb.just_pressed(WORLD_LOD_KEY) && !claimed;
    if key && (!gates.blocked() || state.open) {
        state.open = !state.open;
        if state.open {
            if let Some(m) = others.map.as_deref_mut() {
                m.world_open = false;
            }
            if let Some(c) = others.codex.as_deref_mut() {
                c.open = false;
            }
            if let Some(g) = others.group.as_deref_mut() {
                g.open = false;
            }
            if let Some(d) = others.deck.as_deref_mut() {
                d.open = false;
            }
            if let Some(e) = others.endgame.as_deref_mut() {
                e.open = false;
            }
        }
    }
}

fn world_lod_load(mut state: ResMut<WorldStreamLodState>, store: Res<WorldStreamLodStore>) {
    if state.loaded {
        return;
    }
    state.loaded = true;
    if let Some(save) = store.load() {
        state.apply_save(save);
    }
}

fn world_lod_clicks(
    mut state: ResMut<WorldStreamLodState>,
    close_q: Query<(), (Added<Pressed>, With<WorldLodCloseBtn>)>,
    preset_q: Query<&WorldLodPresetBtn, Added<Pressed>>,
) {
    if !state.open {
        return;
    }
    if !close_q.is_empty() {
        state.close_request = true;
        return;
    }
    for btn in &preset_q {
        state.set_preset(btn.0);
    }
}

fn update_world_stream_lod(
    mut state: ResMut<WorldStreamLodState>,
    presence: Option<Res<SoftPresence>>,
    mut clusters: Query<(&mut StreamedCluster, &mut Visibility, Option<&Children>)>,
    mut tiers: Query<
        (&LodDetailTier, Option<&DetailBudgetTier>, &mut Visibility),
        Without<StreamedCluster>,
    >,
) {
    let player_xz = presence
        .as_deref()
        .map(|p| Vec2::new(p.position.x, p.position.z))
        .unwrap_or(Vec2::ZERO);
    state.player_xz = player_xz;
    state.player_chunk = ChunkCoord::from_world_xz(player_xz.x, player_xz.y);

    let radii = state.preset.radii();
    let reset_hysteresis = state.preset_changed;
    state.preset_changed = false;

    let mut total = BandCounts::default();
    let mut ore = BandCounts::default();
    let mut herb = BandCounts::default();
    let mut horizon = BandCounts::default();
    let mut chunks = std::collections::HashSet::new();
    let budget = radii.detail_budget_pct;
    let mut active_parts = 0usize;
    let mut total_parts = 0usize;

    for (mut cluster, mut root_vis, children) in &mut clusters {
        let dist = cluster.world_xz.distance(player_xz);
        let prev = if reset_hysteresis {
            None
        } else {
            Some(cluster.band)
        };
        let next_band = evaluate_lod_band(dist, prev, radii);
        cluster.band = next_band;

        *root_vis = if next_band == LodBand::Culled {
            Visibility::Hidden
        } else {
            chunks.insert(cluster.chunk);
            Visibility::Inherited
        };

        if let Some(children) = children {
            for child in children.iter() {
                if let Ok((tier, budget_tier, mut child_vis)) = tiers.get_mut(child) {
                    let budget_tier = budget_tier
                        .copied()
                        .unwrap_or_else(|| DetailBudgetTier::from_lod_tier(tier.0));
                    let shown = next_band != LodBand::Culled
                        && detail_part_visible(next_band, tier.0, budget_tier, budget);
                    total_parts += 1;
                    if shown {
                        active_parts += 1;
                    }
                    *child_vis = if shown {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    };
                }
            }
        }

        total.record(next_band);
        match cluster.habitat {
            BiomeHabitat::RockyRidgeOre | BiomeHabitat::ShorelineOre => ore.record(next_band),
            BiomeHabitat::ForestHerbMushroom => herb.record(next_band),
            BiomeHabitat::CanonHorizon => horizon.record(next_band),
        }
    }

    state.total_counts = total;
    state.ore_counts = ore;
    state.herb_counts = herb;
    state.horizon_counts = horizon;
    state.active_chunks = chunks.len();
    state.active_detail_parts = active_parts;
    state.total_detail_parts = total_parts;
}

type RadiiFilter = (With<WorldLodRadiiSummary>, Without<WorldLodHeaderMeta>);
type BandCountFilter = (Without<WorldLodHeaderMeta>, Without<WorldLodRadiiSummary>);
type HabitatFilter = (
    Without<WorldLodHeaderMeta>,
    Without<WorldLodRadiiSummary>,
    Without<WorldLodBandCountText>,
);
type NoticeFilter = (
    With<WorldLodNoticeText>,
    Without<WorldLodHeaderMeta>,
    Without<WorldLodRadiiSummary>,
    Without<WorldLodBandCountText>,
    Without<WorldLodHabitatRowText>,
);

#[derive(bevy::ecs::system::SystemParam)]
struct WorldLodUiTexts<'w, 's> {
    header_meta: Query<'w, 's, &'static mut Text, With<WorldLodHeaderMeta>>,
    radii: Query<'w, 's, &'static mut Text, RadiiFilter>,
    band_counts:
        Query<'w, 's, (&'static WorldLodBandCountText, &'static mut Text), BandCountFilter>,
    habitats: Query<'w, 's, (&'static WorldLodHabitatRowText, &'static mut Text), HabitatFilter>,
    notice: Query<'w, 's, &'static mut Text, NoticeFilter>,
}

fn sync_world_lod_ui(
    state: Res<WorldStreamLodState>,
    mut root_q: Query<&mut Visibility, With<WorldLodRoot>>,
    mut preset_btns: Query<(&WorldLodPresetBtn, &mut BackgroundColor, &mut BorderColor)>,
    mut texts: WorldLodUiTexts,
) {
    if let Ok(mut vis) = root_q.single_mut() {
        *vis = if state.open {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }

    if !state.open {
        return;
    }

    for (btn, mut bg, mut border) in &mut preset_btns {
        if btn.0 == state.preset {
            *bg = BackgroundColor(PURPLE_BTN);
            *border = BorderColor::all(GOLD);
        } else {
            *bg = BackgroundColor(BTN_OFF);
            *border = BorderColor::all(PURPLE);
        }
    }

    if let Ok(mut t) = texts.header_meta.single_mut() {
        *t = Text::new(survey_sector_line(state.player_xz));
    }

    if let Ok(mut t) = texts.radii.single_mut() {
        *t = Text::new(vista_detail_line(state.preset));
    }

    for (marker, mut t) in &mut texts.band_counts {
        let count = match marker.0 {
            LodBand::Near => state.total_counts.near,
            LodBand::Mid => state.total_counts.mid,
            LodBand::Far => state.total_counts.far,
            LodBand::Culled => state.total_counts.culled,
        };
        *t = Text::new(format!("{count} sights"));
    }

    let rows = [
        ("Rocky Ridge & Shoreline Ore", state.ore_counts),
        ("Forest Herbs & Mushrooms", state.herb_counts),
        ("Canon Horizon Landmarks", state.horizon_counts),
    ];
    for (marker, mut t) in &mut texts.habitats {
        if let Some((label, c)) = rows.get(marker.0) {
            *t = Text::new(format!(
                "{label:<30}  Total: {:>2}   |   Close: {}   Middle: {}   Far: {}   Beyond sight: {}",
                c.total(),
                c.near,
                c.mid,
                c.far,
                c.culled
            ));
        }
    }

    if let Ok(mut t) = texts.notice.single_mut() {
        *t = Text::new(state.notice.clone());
    }
}

fn world_lod_persist(mut state: ResMut<WorldStreamLodState>, store: Res<WorldStreamLodStore>) {
    if state.dirty {
        state.dirty = false;
        store.save(&state);
    }
}

fn world_lod_save_on_exit(
    mut exit: MessageReader<bevy::app::AppExit>,
    state: Res<WorldStreamLodState>,
    store: Res<WorldStreamLodStore>,
) {
    if exit.read().next().is_some() {
        store.save(&state);
    }
}

// --- Plugin --------------------------------------------------------------------------------------

pub struct WorldStreamLodPlugin;

impl Plugin for WorldStreamLodPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WorldStreamLodState>()
            .init_resource::<WorldStreamLodStore>()
            .add_systems(Startup, (spawn_world_stream_clusters, spawn_world_lod_ui))
            .add_systems(PreUpdate, world_lod_keys.after(bevy::input::InputSystems))
            .add_systems(
                Update,
                (
                    world_lod_load,
                    world_lod_clicks,
                    update_world_stream_lod,
                    sync_world_lod_ui,
                    world_lod_persist,
                )
                    .chain(),
            )
            .add_systems(Last, world_lod_save_on_exit);
    }
}

// --- Unit Tests ----------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::human_inventory::HumanInventory;
    use crate::living_ecology::YARD_TREE_SPOTS;
    use crate::ore_vein::SANCTUARY_VEINS;
    use crate::starting_quests::QUEST_GIVER_SPOT;
    use bevy::input::keyboard::{Key, KeyboardInput};
    use bevy::input::ButtonState;

    fn harness() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins((bevy::input::InputPlugin, crate::input::InputPlugin))
            .add_plugins((
                crate::keybind_remap::KeybindRemapPlugin,
                crate::map_minimap::MapMinimapPlugin,
                crate::codex_bestiary::CodexBestiaryPlugin,
                crate::guild_group::GuildGroupPlugin,
                crate::guild_command_deck::GuildCommandDeckPlugin,
                crate::endgame_loop::EndgameLoopPlugin,
                WorldStreamLodPlugin,
            ))
            .insert_resource(crate::local_settings::LocalSettingsState {
                inner: shared::local_settings::LocalSettings::peace_defaults(),
                dirty: false,
            })
            .init_resource::<crate::player_lineage::PlayerLineage>()
            .init_resource::<SoftPresence>()
            .init_resource::<HumanInventory>()
            .add_plugins(crate::ui_modal_esc::UiModalEscPlugin);
        app.update();
        app
    }

    fn press_key(app: &mut App, key_code: KeyCode) {
        app.world_mut().write_message(KeyboardInput {
            key_code,
            logical_key: Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
            state: ButtonState::Pressed,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        app.update();
        app.world_mut().write_message(KeyboardInput {
            key_code,
            logical_key: Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
            state: ButtonState::Released,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        app.update();
    }

    #[test]
    fn wsl1_hysteresis_transitions_prevent_ring_boundary_oscillation() {
        let r = LodPreset::Balanced.radii();
        assert_eq!(evaluate_lod_band(10.0, None, r), LodBand::Near);

        // Walking outward: stays Near inside [near_m, near_m + hysteresis_m], degrades only past it.
        assert_eq!(
            evaluate_lod_band(r.near_m + r.hysteresis_m - 0.1, Some(LodBand::Near), r),
            LodBand::Near
        );
        assert_eq!(
            evaluate_lod_band(r.near_m + r.hysteresis_m + 0.1, Some(LodBand::Near), r),
            LodBand::Mid
        );

        // Walking back inward: stays Mid inside [near_m - hysteresis_m, near_m], upgrades only inside it.
        assert_eq!(
            evaluate_lod_band(r.near_m - r.hysteresis_m + 0.1, Some(LodBand::Mid), r),
            LodBand::Mid
        );
        assert_eq!(
            evaluate_lod_band(r.near_m - r.hysteresis_m - 0.1, Some(LodBand::Mid), r),
            LodBand::Near
        );

        // Mid -> Far -> Culled and back with hysteresis
        assert_eq!(
            evaluate_lod_band(r.mid_m + r.hysteresis_m - 0.1, Some(LodBand::Mid), r),
            LodBand::Mid
        );
        assert_eq!(
            evaluate_lod_band(r.mid_m + r.hysteresis_m + 0.1, Some(LodBand::Mid), r),
            LodBand::Far
        );
        assert_eq!(
            evaluate_lod_band(r.far_m + r.hysteresis_m - 0.1, Some(LodBand::Far), r),
            LodBand::Far
        );
        assert_eq!(
            evaluate_lod_band(r.far_m + r.hysteresis_m + 0.1, Some(LodBand::Far), r),
            LodBand::Culled
        );
        assert_eq!(
            evaluate_lod_band(r.far_m - r.hysteresis_m + 0.1, Some(LodBand::Culled), r),
            LodBand::Culled
        );
        assert_eq!(
            evaluate_lod_band(r.far_m - r.hysteresis_m - 0.1, Some(LodBand::Culled), r),
            LodBand::Far
        );
        assert_eq!(
            evaluate_lod_band(r.mid_m - r.hysteresis_m - 0.1, Some(LodBand::Far), r),
            LodBand::Mid
        );
    }

    #[test]
    fn wsl1_presets_strictly_order_radii_and_update_live_band_counts() {
        let hi = LodPreset::High.radii();
        let bal = LodPreset::Balanced.radii();
        let perf = LodPreset::Performance.radii();

        assert!(hi.near_m > bal.near_m && bal.near_m > perf.near_m);
        assert!(hi.mid_m > bal.mid_m && bal.mid_m > perf.mid_m);
        assert!(hi.far_m > bal.far_m && bal.far_m > perf.far_m);
        assert!(
            hi.detail_budget_pct > bal.detail_budget_pct
                && bal.detail_budget_pct > perf.detail_budget_pct
        );

        let mut app = harness();
        // Stand on the north court edge so the forest-belt and shoreline clusters are in reach.
        app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(0.0, 0.0, -28.0);
        app.update();
        let bal_counts = app.world().resource::<WorldStreamLodState>().total_counts;
        assert_eq!(bal_counts.total(), CLUSTER_CATALOG.len());

        // Switch to High: more Near clusters than Balanced
        app.world_mut()
            .resource_mut::<WorldStreamLodState>()
            .set_preset(LodPreset::High);
        app.update();
        let hi_counts = app.world().resource::<WorldStreamLodState>().total_counts;
        assert_eq!(hi_counts.total(), CLUSTER_CATALOG.len());
        assert!(hi_counts.near > bal_counts.near);

        // Switch to Performance: fewer Near clusters & some far horizon landmarks culled
        app.world_mut()
            .resource_mut::<WorldStreamLodState>()
            .set_preset(LodPreset::Performance);
        app.update();
        let perf_counts = app.world().resource::<WorldStreamLodState>().total_counts;
        assert_eq!(perf_counts.total(), CLUSTER_CATALOG.len());
        assert!(perf_counts.near < bal_counts.near);
        assert!(perf_counts.culled > 0);
    }

    #[test]
    fn wsl1_biome_logical_habitat_rules_and_spawn_vance_clearance() {
        let vance = Vec2::new(QUEST_GIVER_SPOT[0], QUEST_GIVER_SPOT[1]);
        let mut ore_n = 0usize;
        let mut herb_n = 0usize;
        let mut horizon_n = 0usize;

        for spec in CLUSTER_CATALOG {
            let p = Vec2::new(spec.x, spec.z);
            assert!(
                p.length() >= MIN_SPAWN_CLEARANCE_M,
                "cluster {} too close to spawn: {:.2}m",
                spec.id,
                p.length()
            );
            assert!(
                p.distance(vance) >= MIN_VANCE_CLEARANCE_M,
                "cluster {} too close to Warden Vance: {:.2}m",
                spec.id,
                p.distance(vance)
            );
            for vein in SANCTUARY_VEINS {
                let v = Vec2::new(vein[0], vein[1]);
                assert!(
                    p.distance(v) >= 2.2,
                    "cluster {} overlaps existing Sanctuary vein at {:?}",
                    spec.id,
                    vein
                );
            }
            for tree in YARD_TREE_SPOTS {
                let t = Vec2::new(tree.x, tree.z);
                assert!(
                    p.distance(t) >= 1.6,
                    "cluster {} overlaps yard tree trunk at {:?}",
                    spec.id,
                    t
                );
            }

            match spec.habitat {
                BiomeHabitat::RockyRidgeOre | BiomeHabitat::ShorelineOre => {
                    ore_n += 1;
                    assert!(spec.horizon.is_none());
                }
                BiomeHabitat::ForestHerbMushroom => {
                    herb_n += 1;
                    assert!(spec.horizon.is_none());
                }
                BiomeHabitat::CanonHorizon => {
                    horizon_n += 1;
                    assert!(spec.horizon.is_some());
                    assert!(
                        p.length() >= 80.0,
                        "canon horizon landmark {} must sit on outer horizon ring",
                        spec.id
                    );
                }
            }
        }

        assert!(ore_n >= 6);
        assert!(herb_n >= 6);
        assert!(horizon_n >= 6);
    }

    #[test]
    fn wsl1_canon_copy_guard_zero_roadmap_or_ungrounded_lore() {
        let forbidden = [
            "phase c",
            "merge 94",
            "world-stream-lod-1",
            "crystalline spire",
            "candle head",
            "tree people",
        ];
        for line in all_player_copy() {
            let low = line.to_ascii_lowercase();
            for bad in forbidden {
                assert!(
                    !low.contains(bad),
                    "forbidden non-canon or roadmap term {bad:?} found in {line:?}"
                );
            }
        }
    }

    #[test]
    fn wsl1_test_isolated_persistence_roundtrip_and_unknown_preset_fallback() {
        // Default store under #[cfg(test)] is Disabled.
        assert!(matches!(
            WorldStreamLodStore::default().0,
            WorldStreamLodStoreTarget::Disabled
        ));

        let tmp = std::env::temp_dir().join(format!(
            "powrush_wsl1_test_{}_{}.json",
            std::process::id(),
            CHUNK_SIZE_M as u32
        ));
        let _ = std::fs::remove_file(&tmp);

        let store = WorldStreamLodStore(WorldStreamLodStoreTarget::File(tmp.clone()));
        let mut state = WorldStreamLodState::default();
        state.set_preset(LodPreset::Performance);
        store.save(&state);

        let loaded = store.load().expect("saved json should load");
        let mut restored = WorldStreamLodState::default();
        restored.apply_save(loaded);
        assert_eq!(restored.preset, LodPreset::Performance);

        // Resilient loader: unknown preset & extra unknown fields fall back gracefully to Balanced.
        let corrupt = r#"{"v":1,"preset":"ultra_mega_unknown","future_field":42}"#;
        std::fs::write(&tmp, corrupt).expect("write corrupt test json");
        let parsed = store.load().expect("resilient loader should parse");
        restored.apply_save(parsed);
        assert_eq!(restored.preset, LodPreset::Balanced);

        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn wsl1_overlay_toggle_modal_guards_and_keybind_yield() {
        let mut app = harness();
        assert!(!app.world().resource::<WorldStreamLodState>().open);

        // Opens with Slash
        press_key(&mut app, WORLD_LOD_KEY);
        assert!(app.world().resource::<WorldStreamLodState>().open);

        // Keyboard preset switching inside overlay
        press_key(&mut app, KeyCode::ArrowRight);
        assert_eq!(
            app.world().resource::<WorldStreamLodState>().preset,
            LodPreset::Performance
        );
        press_key(&mut app, KeyCode::Digit1);
        assert_eq!(
            app.world().resource::<WorldStreamLodState>().preset,
            LodPreset::High
        );

        // Opening HumanInventory closes World Streaming & LOD overlay
        app.world_mut().resource_mut::<HumanInventory>().open = true;
        app.update();
        assert!(!app.world().resource::<WorldStreamLodState>().open);

        // UI-MODAL-ESC-1: while HumanInventory is open, Slash opens the survey
        // and closes Inventory, so the two never stack.
        press_key(&mut app, WORLD_LOD_KEY);
        assert!(app.world().resource::<WorldStreamLodState>().open);
        assert!(!app.world().resource::<HumanInventory>().open);
        press_key(&mut app, WORLD_LOD_KEY);
        assert!(!app.world().resource::<WorldStreamLodState>().open);
        app.update();

        // Verify world_lod_key_claimed reports false on default KeybindMap and Slash opens/closes cleanly
        assert!(!world_lod_key_claimed(
            app.world().resource::<crate::keybind_remap::KeybindMap>()
        ));
        press_key(&mut app, WORLD_LOD_KEY);
        assert!(app.world().resource::<WorldStreamLodState>().open);
        press_key(&mut app, KeyCode::Escape);
        assert!(!app.world().resource::<WorldStreamLodState>().open);
    }

    #[test]
    fn wsl1_slash_key_has_no_other_reader_in_client_src() {
        fn visit(dir: &std::path::Path, offenders: &mut Vec<String>) {
            let Ok(entries) = std::fs::read_dir(dir) else {
                return;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    visit(&path, offenders);
                } else if path.extension().is_some_and(|e| e == "rs")
                    && path.file_name().is_some_and(|n| n != "world_stream_lod.rs")
                {
                    if let Ok(content) = std::fs::read_to_string(&path) {
                        if content.contains("KeyCode::Slash") {
                            offenders.push(path.display().to_string());
                        }
                    }
                }
            }
        }

        let src_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut offenders = Vec::new();
        visit(&src_dir, &mut offenders);
        assert!(
            offenders.is_empty(),
            "KeyCode::Slash must have zero other readers across client/src/**: {:?}",
            offenders
        );
    }
    #[test]
    fn wsl1_chunk_streaming_and_detail_tier_visibility_follow_player_movement() {
        let mut app = harness();
        assert_eq!(
            app.world().resource::<WorldStreamLodState>().player_chunk,
            ChunkCoord { cx: 0, cz: 0 }
        );

        // Stand on High so the 100% Detail Budget draws every detail tier.
        app.world_mut()
            .resource_mut::<WorldStreamLodState>()
            .set_preset(LodPreset::High);
        // Move player north beside the moat shoreline shelf (0, -44)
        app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(0.0, 0.0, -44.0);
        app.update();

        let state = app.world().resource::<WorldStreamLodState>();
        assert_eq!(state.player_chunk, ChunkCoord::from_world_xz(0.0, -44.0));
        assert_eq!(state.player_chunk, ChunkCoord { cx: 0, cz: -2 });

        // Verify ore_shore_nw (-4.0, -45.3) is now Near and its Near detail tier is Inherited
        let mut found_shore = false;
        let mut q = app
            .world_mut()
            .query::<(&StreamedCluster, &Visibility, &Children)>();
        let mut tier_q = app.world_mut().query::<(&LodDetailTier, &Visibility)>();
        let clusters: Vec<(String, LodBand, Visibility, Vec<Entity>)> = q
            .iter(app.world())
            .map(|(c, v, ch)| (c.id.to_string(), c.band, *v, ch.iter().collect()))
            .collect();
        for (id, band, vis, children) in clusters {
            if id == "ore_shore_nw" {
                found_shore = true;
                assert_eq!(band, LodBand::Near);
                assert_eq!(vis, Visibility::Inherited);
                for ch in children {
                    if let Ok((tier, cvis)) = tier_q.get(app.world(), ch) {
                        assert_eq!(
                            *cvis,
                            if band.shows_tier(tier.0) {
                                Visibility::Inherited
                            } else {
                                Visibility::Hidden
                            }
                        );
                    }
                }
            }
        }
        assert!(found_shore);
    }

    /// Every belt conifer, field tree and shrub spot plus the yard trees, as (x, z, crown radius).
    fn tree_spots() -> Vec<(f32, f32, f32)> {
        let mut out: Vec<(f32, f32, f32)> =
            crate::sky_backdrop::conifer_spots(crate::sky_backdrop::CONIFER_SEED, 200)
                .iter()
                .map(|(p, s)| (p.x, p.z, 1.1 * s))
                .collect();
        for preset in [
            shared::local_settings::GraphicsPreset::Medium,
            shared::local_settings::GraphicsPreset::High,
            shared::local_settings::GraphicsPreset::Ultra,
        ] {
            for p in crate::vegetation::vegetation_plants(preset) {
                if matches!(
                    p.kind,
                    crate::vegetation::VegKind::Tree | crate::vegetation::VegKind::Shrub
                ) {
                    out.push((p.x, p.z, 1.1 * p.scale));
                }
            }
        }
        for (x, z, _, _) in crate::vegetation::FIELD_TREES {
            out.push((x, z, 1.3));
        }
        out
    }

    fn cluster_reach(spec: &ClusterSpec) -> f32 {
        let base = match spec.habitat {
            BiomeHabitat::RockyRidgeOre => 1.5,
            BiomeHabitat::ShorelineOre => 1.4,
            BiomeHabitat::ForestHerbMushroom => 1.1,
            BiomeHabitat::CanonHorizon => 7.0,
        };
        base * spec.scale
    }

    #[test]
    fn wsl1_wild_resource_clusters_stay_off_the_court_and_in_their_biome_band() {
        let court = crate::terrain::COURT_RADIUS;
        let min_r = court + COURT_CLEAR_MARGIN_M;
        let trees = tree_spots();
        let vance = Vec2::new(QUEST_GIVER_SPOT[0], QUEST_GIVER_SPOT[1]);
        let mut wild = 0usize;
        for spec in CLUSTER_CATALOG {
            let p = Vec2::new(spec.x, spec.z);
            let r = p.length();
            let reach = cluster_reach(spec);
            if spec.habitat != BiomeHabitat::CanonHorizon {
                wild += 1;
                assert!(
                    r - reach > court,
                    "wild resource {} sits on or reaches into the paved court (r {:.2}, reach {:.2}, court {:.1})",
                    spec.id,
                    r,
                    reach,
                    court
                );
                assert!(
                    r >= min_r,
                    "wild resource {} at {:.2} m is inside court + margin ({:.1} m)",
                    spec.id,
                    r,
                    min_r
                );
                assert!(
                    crate::terrain::terrace_shelf(spec.x, spec.z) >= 1,
                    "wild resource {} must sit on a shelf outside the court",
                    spec.id
                );
                let in_moat = r + reach > MOAT_INNER_R && r - reach < MOAT_OUTER_R;
                assert!(
                    !in_moat,
                    "wild resource {} overlaps the moat water",
                    spec.id
                );
                match spec.habitat {
                    BiomeHabitat::RockyRidgeOre => {
                        assert!(
                            r > MOAT_OUTER_R && r < crate::terrain::SHELF_OUTER[2],
                            "rocky ridge ore {} at {:.2} m is off the terraced ridge shelf past the moat",
                            spec.id,
                            r
                        );
                        assert_eq!(spec.realm_name, TAG_PERIMETER_RIDGE);
                    }
                    BiomeHabitat::ShorelineOre => {
                        assert!(
                            r > court && r < MOAT_INNER_R && MOAT_INNER_R - (r + reach) <= 2.0,
                            "shoreline ore {} at {:.2} m is not on the shelf beside the moat shore",
                            spec.id,
                            r
                        );
                        assert_eq!(spec.realm_name, TAG_SHORELINE_SHELF);
                    }
                    BiomeHabitat::ForestHerbMushroom => {
                        assert!(
                            r > court && r < MOAT_INNER_R,
                            "forest grove {} at {:.2} m is off the forest-belt floor",
                            spec.id,
                            r
                        );
                        let beside_tree = trees.iter().any(|&(tx, tz, cr)| {
                            let d = p.distance(Vec2::new(tx, tz));
                            d - cr <= 4.0
                        });
                        assert!(
                            beside_tree,
                            "forest grove {} is not beside the forest belt",
                            spec.id
                        );
                        assert_eq!(spec.realm_name, TAG_FOREST_BELT);
                    }
                    BiomeHabitat::CanonHorizon => unreachable!(),
                }
                assert!(
                    crate::terrain::seat_clear(spec.x, spec.z, reach),
                    "wild resource {} straddles a riser band or the moat",
                    spec.id
                );
                // Planted on the drawn tread: no floating or buried cluster root.
                for preset in [
                    shared::local_settings::GraphicsPreset::Low,
                    shared::local_settings::GraphicsPreset::Medium,
                    shared::local_settings::GraphicsPreset::High,
                ] {
                    let drawn = crate::terrain::tread_y_mesh(
                        spec.x,
                        spec.z,
                        crate::terrain::terrain_plan(preset),
                    );
                    assert!(
                        (terrace_height(spec.x, spec.z) - drawn).abs() < 1e-4,
                        "cluster {} root height differs from the drawn tread on {preset:?}",
                        spec.id
                    );
                }
                assert!(p.length() >= MIN_SPAWN_CLEARANCE_M);
                assert!(p.distance(vance) >= MIN_VANCE_CLEARANCE_M);
                for &(tx, tz, cr) in &trees {
                    let d = p.distance(Vec2::new(tx, tz));
                    assert!(
                        d >= cr + reach * 0.6,
                        "wild resource {} overlaps a tree trunk/crown at ({tx:.1}, {tz:.1}): {d:.2} m",
                        spec.id
                    );
                }
            } else {
                assert!(
                    (124.0..=155.0).contains(&r),
                    "horizon landmark {} at {:.2} m is not on the distant horizon",
                    spec.id,
                    r
                );
                assert!(r > court + 60.0);
                for preset in [LodPreset::High, LodPreset::Balanced] {
                    assert!(
                        r <= preset.radii().far_m,
                        "horizon landmark {} is beyond the {} Far band",
                        spec.id,
                        preset.label()
                    );
                }
            }
            for other in ["Abyssal Depths", "Verdant Heartwood", "The Threshold"] {
                assert_ne!(spec.realm_name, other, "internal realm tag on {}", spec.id);
            }
        }
        assert_eq!(wild, 12);
    }

    #[test]
    fn wsl1_detail_budget_drives_live_sub_mesh_visibility() {
        assert!(DetailBudgetTier::Primary.drawn_at_budget(50));
        assert!(!DetailBudgetTier::Secondary.drawn_at_budget(50));
        assert!(DetailBudgetTier::Secondary.drawn_at_budget(75));
        assert!(!DetailBudgetTier::FineAccent.drawn_at_budget(75));
        assert!(DetailBudgetTier::FineAccent.drawn_at_budget(100));

        let mut app = harness();
        let count_drawn = |app: &mut App| -> (usize, usize) {
            let mut q = app.world_mut().query::<(&DetailBudgetTier, &Visibility)>();
            let mut drawn = 0;
            let mut total = 0;
            for (_, v) in q.iter(app.world()) {
                total += 1;
                if *v != Visibility::Hidden {
                    drawn += 1;
                }
            }
            (drawn, total)
        };
        let mut drawn = Vec::new();
        for preset in [LodPreset::High, LodPreset::Balanced, LodPreset::Performance] {
            app.world_mut()
                .resource_mut::<WorldStreamLodState>()
                .set_preset(preset);
            app.update();
            let (d, total) = count_drawn(&mut app);
            let state = app.world().resource::<WorldStreamLodState>();
            assert_eq!(state.active_detail_parts, d);
            assert_eq!(state.total_detail_parts, total);
            drawn.push(d);
        }
        assert!(
            drawn[0] > drawn[1] && drawn[1] > drawn[2],
            "Detail Budget must change drawn sub-meshes High > Balanced > Performance: {drawn:?}"
        );

        // Performance draws Primary parts only; High draws every tier of visible clusters.
        let mut q = app.world_mut().query::<(&DetailBudgetTier, &Visibility)>();
        for (tier, v) in q.iter(app.world()) {
            if *tier != DetailBudgetTier::Primary {
                assert_eq!(*v, Visibility::Hidden, "Performance must hide {tier:?}");
            }
        }
    }

    #[test]
    fn wsl1_no_right_rail_hud_chip_overlay_is_slash_only() {
        let src = include_str!("world_stream_lod.rs");
        let body = src.split("mod tests {").next().unwrap();
        assert!(
            !body.contains("WorldLodBadge"),
            "right-rail World LOD chip must stay removed"
        );
        assert!(
            !body.contains("World LOD\""),
            "right-rail chip label must stay removed"
        );
        let mut app = harness();
        press_key(&mut app, WORLD_LOD_KEY);
        assert!(app.world().resource::<WorldStreamLodState>().open);
    }
}
