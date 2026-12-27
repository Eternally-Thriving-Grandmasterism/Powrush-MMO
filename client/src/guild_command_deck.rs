//! GUILD-COMMAND-DECK-1: earned Command Deck progression, rank-aware officer
//! welcome, and playable regional logistics & Worker-Droid transport overview.
//!
//! Sherif ruled on 2026-12-21 (t3424u) that the RTS / Transport Tycoon Deluxe
//! command mode must be earned rationally and logically through a fun,
//! educational progression path rather than granted by default, and (t3423u)
//! that when guild leaders and high-ranking officers (Leader, Deputy,
//! Lieutenant) enter the Command Deck they receive an iconic, privileged
//! rank-aware welcome ("Welcome back, Commander."). All copy and places stay
//! strictly grounded in Powrush Lore Canon (t3495u).
//!
//! The backslash key (\) opens and closes the Command Deck once unlocked,
//! yielding to the live Keybinds map if backslash is ever bound to an action.
//! It is also reachable from the Group panel's Charter & Treasury tab once
//! commissioned. Everything is local and offline (Online grey) and persists
//! in powrush_guild_command_deck.json.

use bevy::prelude::*;
use bevy::ui::Pressed;
use serde::{Deserialize, Serialize};

use crate::codex_bestiary::CodexState;
use crate::guild_group::{
    stamp, CommandDeckActionBtn, CommandDeckActionBtnText, CommandDeckStepText, CommandDeckText,
    DiplomacyStance, GroupRank, GroupState, PeerId, COMMAND_DECK_STATUS,
};
use crate::keybind_remap::KeybindPanel;
use crate::map_minimap::MapState;
use crate::racial_starters::RacialIntroState;
use crate::starting_quests::StartingQuestState;
use crate::title_screen::{HouseLabel, LaunchDoor};
use crate::ui_above_world::LIVED_UI_Z_LEDGER;
use crate::ui_kit;

// --- Regal palette (matches guild_group.rs and codex_bestiary.rs) --------------------------------

const PANEL_BG: Color = Color::srgb(0.045, 0.035, 0.090);
const INSET_BG: Color = Color::srgb(0.075, 0.055, 0.140);
const ROW_BG: Color = Color::srgb(0.095, 0.070, 0.175);
const BANNER_BG: Color = Color::srgb(0.145, 0.075, 0.280);
const GOLD: Color = Color::srgb(0.86, 0.70, 0.32);
const GOLD_SOFT: Color = Color::srgb(0.95, 0.84, 0.54);
const PURPLE: Color = Color::srgb(0.55, 0.36, 0.86);
const PURPLE_DEEP: Color = Color::srgb(0.26, 0.12, 0.46);
const PURPLE_BTN: Color = Color::srgb(0.22, 0.10, 0.36);
const TEXT_MAIN: Color = Color::srgb(0.95, 0.93, 0.99);
const TEXT_DIM: Color = Color::srgb(0.74, 0.70, 0.86);
const SCRIM: Color = Color::srgba(0.01, 0.01, 0.03, 0.58);
const ALLY: Color = Color::srgb(0.24, 0.74, 0.46);
const STEEL: Color = Color::srgb(0.58, 0.62, 0.70);
const RUBY: Color = Color::srgb(0.82, 0.20, 0.30);
const BTN_OFF: Color = Color::srgb(0.12, 0.09, 0.18);

/// Hotkey that opens and closes the Command Deck.
pub const COMMAND_DECK_KEY: KeyCode = KeyCode::Backslash;
/// Save file in the user dir.
pub const COMMAND_DECK_FILE: &str = "powrush_guild_command_deck.json";
/// Save schema version.
pub const COMMAND_DECK_V: u16 = 1;
/// Panel title.
pub const DECK_TITLE: &str = "Command Deck";
/// HUD badge text.
pub const DECK_BADGE_TEXT: &str = "[\\] Command";
/// Step 1 Reserve threshold in the shared group treasury.
pub const RESERVE_GOAL: u32 = 300;
/// Shared Reserve cost to commission one additional Worker Droid.
pub const DROID_DEPLOY_COST: u32 = 20;
/// Maximum Worker Droids assigned to a single route.
pub const MAX_DROIDS_PER_ROUTE: u8 = 3;
/// Maximum Worker Droids in the group's logistics fleet.
pub const MAX_TOTAL_DROIDS: u8 = 8;
/// Initial Worker Droids included upon commissioning the Command Deck.
pub const INITIAL_FLEET_DROIDS: u8 = 3;
/// Maximum Operations Log entries retained (newest first).
pub const OPS_LOG_CAP: usize = 24;
/// Visible Operations Log rows in the Command Deck panel.
const VISIBLE_OPS_LINES: usize = 6;
/// Command Deck panel size, crisp inside 1280x800.
pub const DECK_W: f32 = 980.0;
pub const DECK_H: f32 = 610.0;
/// Seconds a transient HUD notice stays visible.
const HUD_NOTICE_SECS: f32 = 4.5;

/// Grounded Powrush logistics primer shown in Step 3 of Commissioning.
pub const LOGISTICS_PRIMER: &str = "Logistics Briefing: Five regional supply nodes feed Reserve into your shared treasury. Assign Worker Droids to routes; Allied corridors boost throughput +25%, while Enemy corridors run contested at -25%.";

/// Status line shown in the Group panel once commissioned.
pub const COMMAND_DECK_UNLOCKED_STATUS: &str =
    "Command Deck: Commissioned — Officer Clearance Active";

/// Respectful clearance notice for Member rank.
pub const MEMBER_CLEARANCE_NOTICE: &str = "Command Deck clearance is held by Leader, Deputy, and Lieutenant officers. You may track group commissioning progress in the Group panel.";

// --- Canon regional supply nodes -----------------------------------------------------------------

/// The five Powrush Lore Canon regional supply nodes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SupplyNodeId {
    SanctuaryPrime,
    VerdantHeartwood,
    TheThreshold,
    AbyssalDepths,
    CrystalSpires,
}

impl SupplyNodeId {
    pub const ALL: [Self; 5] = [
        Self::SanctuaryPrime,
        Self::VerdantHeartwood,
        Self::TheThreshold,
        Self::AbyssalDepths,
        Self::CrystalSpires,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::SanctuaryPrime => "Sanctuary Prime",
            Self::VerdantHeartwood => "Verdant Heartwood",
            Self::TheThreshold => "The Threshold",
            Self::AbyssalDepths => "Abyssal Depths",
            Self::CrystalSpires => "Crystal Spires",
        }
    }

    pub const fn faction_label(self) -> &'static str {
        match self {
            Self::SanctuaryPrime => "Coalition Reach",
            Self::VerdantHeartwood => "Cydruids of Heartwood",
            Self::TheThreshold => "Quellorian Alliance",
            Self::AbyssalDepths => "Draek Dominion",
            Self::CrystalSpires => "Quellorian Alliance",
        }
    }

    pub const fn resource(self) -> &'static str {
        match self {
            Self::SanctuaryPrime => "Iron & Ore",
            Self::VerdantHeartwood => "Timber & Herbs",
            Self::TheThreshold => "Relay Parts",
            Self::AbyssalDepths => "Deep Salvage",
            Self::CrystalSpires => "Refined Crystal",
        }
    }

    pub const fn peer(self) -> PeerId {
        match self {
            Self::SanctuaryPrime => PeerId::IndependentEarthCoalition,
            Self::VerdantHeartwood => PeerId::CydruidsOfHeartwood,
            Self::TheThreshold => PeerId::QuellorianAlliance,
            Self::AbyssalDepths => PeerId::DraekDominion,
            Self::CrystalSpires => PeerId::QuellorianAlliance,
        }
    }
}

/// Throughput percentage modifier from live group diplomacy.
pub const fn corridor_modifier_pct(stance: DiplomacyStance) -> i32 {
    match stance {
        DiplomacyStance::Ally => 25,
        DiplomacyStance::Neutral => 0,
        DiplomacyStance::Enemy => -25,
    }
}

/// Player-facing corridor modifier label.
pub const fn corridor_label(stance: DiplomacyStance) -> &'static str {
    match stance {
        DiplomacyStance::Ally => "+25% Allied Corridor",
        DiplomacyStance::Neutral => "Standard Corridor",
        DiplomacyStance::Enemy => "Contested Corridor (-25%)",
    }
}

/// Route corridor label for your own group's home node.
pub const HOME_CORRIDOR_LABEL: &str = "+25% Allied Home Corridor";
/// Node badge for your own group's home node.
pub const HOME_NODE_SHORT: &str = "Home +25%";

/// Short node badge text.
pub const fn node_modifier_short(stance: DiplomacyStance) -> &'static str {
    match stance {
        DiplomacyStance::Ally => "Ally +25%",
        DiplomacyStance::Neutral => "Neutral 0%",
        DiplomacyStance::Enemy => "Enemy -25%",
    }
}

/// Badge colour for a corridor stance.
pub const fn corridor_color(stance: DiplomacyStance) -> Color {
    match stance {
        DiplomacyStance::Ally => ALLY,
        DiplomacyStance::Neutral => STEEL,
        DiplomacyStance::Enemy => RUBY,
    }
}

/// True when node is the home ground of people p's own group, grounded in
/// the starting areas: Humans and Ambrosians at Sanctuary Prime (Ambrosians at
/// Sanctuary's well, where the Prism Choir is based), Cydruids at Verdant
/// Heartwood, Quellorians at the Threshold ground post and the Crystal Spires
/// highlands, and the Draek Dominion at the Abyssal Depths landing.
pub const fn is_home_node(p: crate::starting_quests::PeoplesId, node: SupplyNodeId) -> bool {
    use crate::starting_quests::PeoplesId as P;
    matches!(
        (p, node),
        (P::Human | P::Ambrosian, SupplyNodeId::SanctuaryPrime)
            | (P::Cydruid, SupplyNodeId::VerdantHeartwood)
            | (
                P::Quellorian,
                SupplyNodeId::TheThreshold | SupplyNodeId::CrystalSpires
            )
            | (P::Draek, SupplyNodeId::AbyssalDepths)
    )
}

// --- Canon transport routes ----------------------------------------------------------------------

/// The four regional Worker-Droid transport routes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RouteId {
    SanctuaryOreShuttle,
    HeartwoodTimberLine,
    ThresholdRelayConvoy,
    CrystalSpiresCarrier,
}

impl RouteId {
    pub const ALL: [Self; 4] = [
        Self::SanctuaryOreShuttle,
        Self::HeartwoodTimberLine,
        Self::ThresholdRelayConvoy,
        Self::CrystalSpiresCarrier,
    ];

    pub const fn index(self) -> usize {
        match self {
            Self::SanctuaryOreShuttle => 0,
            Self::HeartwoodTimberLine => 1,
            Self::ThresholdRelayConvoy => 2,
            Self::CrystalSpiresCarrier => 3,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::SanctuaryOreShuttle => "Sanctuary Ore Shuttle",
            Self::HeartwoodTimberLine => "Heartwood Timber & Herb Line",
            Self::ThresholdRelayConvoy => "Threshold Relay Convoy",
            Self::CrystalSpiresCarrier => "Crystal Spires Carrier",
        }
    }

    pub const fn origin(self) -> SupplyNodeId {
        match self {
            Self::SanctuaryOreShuttle => SupplyNodeId::SanctuaryPrime,
            Self::HeartwoodTimberLine => SupplyNodeId::VerdantHeartwood,
            Self::ThresholdRelayConvoy => SupplyNodeId::TheThreshold,
            Self::CrystalSpiresCarrier => SupplyNodeId::CrystalSpires,
        }
    }

    pub const fn destination(self) -> SupplyNodeId {
        match self {
            Self::SanctuaryOreShuttle => SupplyNodeId::TheThreshold,
            Self::HeartwoodTimberLine => SupplyNodeId::SanctuaryPrime,
            Self::ThresholdRelayConvoy => SupplyNodeId::AbyssalDepths,
            Self::CrystalSpiresCarrier => SupplyNodeId::SanctuaryPrime,
        }
    }

    /// Primary regional partner node governing corridor diplomacy.
    pub const fn corridor_node(self) -> SupplyNodeId {
        match self {
            Self::SanctuaryOreShuttle => SupplyNodeId::SanctuaryPrime,
            Self::HeartwoodTimberLine => SupplyNodeId::VerdantHeartwood,
            Self::ThresholdRelayConvoy => SupplyNodeId::AbyssalDepths,
            Self::CrystalSpiresCarrier => SupplyNodeId::CrystalSpires,
        }
    }

    /// Base Reserve yield per assigned Worker Droid per dispatch cycle.
    pub const fn base_yield_per_droid(self) -> u32 {
        match self {
            Self::SanctuaryOreShuttle => 24,
            Self::HeartwoodTimberLine => 20,
            Self::ThresholdRelayConvoy => 28,
            Self::CrystalSpiresCarrier => 26,
        }
    }

    /// Reserve upkeep per assigned Worker Droid per dispatch cycle.
    pub const fn upkeep_per_droid(self) -> u32 {
        match self {
            Self::SanctuaryOreShuttle => 4,
            Self::HeartwoodTimberLine => 3,
            Self::ThresholdRelayConvoy => 5,
            Self::CrystalSpiresCarrier => 4,
        }
    }

    pub fn endpoints_label(self) -> String {
        format!("{} -> {}", self.origin().name(), self.destination().name())
    }
}

/// Live state of one transport route.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RouteState {
    pub id: RouteId,
    pub active: bool,
    pub droids: u8,
}

impl RouteState {
    pub fn default_routes() -> [Self; 4] {
        [
            Self {
                id: RouteId::SanctuaryOreShuttle,
                active: true,
                droids: 1,
            },
            Self {
                id: RouteId::HeartwoodTimberLine,
                active: true,
                droids: 1,
            },
            Self {
                id: RouteId::ThresholdRelayConvoy,
                active: true,
                droids: 1,
            },
            Self {
                id: RouteId::CrystalSpiresCarrier,
                active: false,
                droids: 0,
            },
        ]
    }

    /// Gross Reserve yield for this route given the corridor stance.
    pub fn gross_yield(self, stance: DiplomacyStance) -> u32 {
        if !self.active || self.droids == 0 {
            return 0;
        }
        let base = self.id.base_yield_per_droid() * u32::from(self.droids);
        let factor = (100 + corridor_modifier_pct(stance)) as u32;
        (base * factor) / 100
    }

    /// Total upkeep for this route's active Worker Droids.
    pub fn upkeep(self) -> u32 {
        if !self.active || self.droids == 0 {
            return 0;
        }
        self.id.upkeep_per_droid() * u32::from(self.droids)
    }

    /// Net Reserve yield (gross minus upkeep) for one dispatch cycle.
    pub fn net_yield(self, stance: DiplomacyStance) -> i32 {
        self.gross_yield(stance) as i32 - self.upkeep() as i32
    }
}

// --- Iconic rank-aware officer welcome -----------------------------------------------------------

/// Iconic officer welcome headline (t3423u). Returns None for Member rank.
pub const fn rank_welcome_headline(rank: GroupRank) -> Option<&'static str> {
    match rank {
        GroupRank::Leader => Some("Welcome back, Commander."),
        GroupRank::Deputy => Some("Welcome back, Deputy Commander."),
        GroupRank::Lieutenant => Some("Lieutenant on deck — logistics grid synced."),
        GroupRank::Member => None,
    }
}

/// Authoritative canon briefing line tailored to rank and live group metrics.
pub fn rank_welcome_briefing(
    rank: GroupRank,
    group: &GroupState,
    deck: &CommandDeckState,
) -> String {
    let active_routes = deck.active_route_count();
    let droids = deck.deployed_droids();
    let net = deck.projected_net_yield(group);
    match rank {
        GroupRank::Leader => format!(
            "{} ({}) command grid online — {} active routes, {} Worker Droids deployed, {:+} Reserve/cycle, {} Reserve in treasury.",
            group.name,
            group.charter.label(),
            active_routes,
            droids,
            net,
            group.treasury
        ),
        GroupRank::Deputy => format!(
            "{} executive operations ready — {} active routes under watch, {:+} Reserve/cycle, {} Reserve in shared treasury.",
            group.name, active_routes, net, group.treasury
        ),
        GroupRank::Lieutenant => format!(
            "{} field-command relay live — {} Worker Droids deployed across {} routes ({:+} Reserve/cycle).",
            group.name, droids, active_routes, net
        ),
        GroupRank::Member => MEMBER_CLEARANCE_NOTICE.to_string(),
    }
}

// --- Operations log ------------------------------------------------------------------------------

/// One timestamped Command Deck operations log entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpsLogEntry {
    pub at: u64,
    pub line: String,
}

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

// --- State & persistence -------------------------------------------------------------------------

/// Persisted Command Deck state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandDeckSave {
    pub v: u16,
    #[serde(default)]
    pub commissioned: bool,
    #[serde(default)]
    pub owned_droids: u8,
    /// Raw route entries: unknown or malformed route ids are skipped on load
    /// instead of failing the whole save (which would drop commissioned).
    #[serde(default)]
    pub routes: Vec<serde_json::Value>,
    #[serde(default)]
    pub dispatch_cycles: u32,
    #[serde(default)]
    pub ops_log: Vec<OpsLogEntry>,
}

/// Live Command Deck resource.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct CommandDeckState {
    pub open: bool,
    /// True once all 3 progression steps have been earned and commissioned.
    pub commissioned: bool,
    /// Total Worker Droids owned by the group (deployed + idle).
    pub owned_droids: u8,
    pub routes: [RouteState; 4],
    pub dispatch_cycles: u32,
    /// Newest first.
    pub ops_log: Vec<OpsLogEntry>,
    /// Optional rank preview (None = live player rank from GroupState).
    pub preview_rank: Option<GroupRank>,
    /// Notice line inside the Command Deck panel.
    pub notice: String,
    /// Transient HUD toast notice when opening is blocked (locked or Member).
    pub hud_notice: String,
    pub hud_notice_timer: f32,
    pub loaded: bool,
    pub dirty: bool,
    pub close_request: bool,
}

impl Default for CommandDeckState {
    fn default() -> Self {
        Self {
            open: false,
            commissioned: false,
            owned_droids: INITIAL_FLEET_DROIDS,
            routes: RouteState::default_routes(),
            dispatch_cycles: 0,
            ops_log: Vec::new(),
            preview_rank: None,
            notice: String::new(),
            hud_notice: String::new(),
            hud_notice_timer: 0.0,
            loaded: false,
            dirty: false,
            close_request: false,
        }
    }
}

impl CommandDeckState {
    /// Step 1: active charter and at least RESERVE_GOAL in shared treasury.
    pub fn step1_met(&self, group: &GroupState) -> bool {
        group.founded && group.treasury >= RESERVE_GOAL
    }

    /// Step 2: at least one live Ally or Enemy diplomatic update recorded.
    pub fn step2_met(&self, group: &GroupState) -> bool {
        group.diplomacy_surveyed
    }

    /// Step 3: interactive commissioning completed.
    pub fn step3_met(&self) -> bool {
        self.commissioned
    }

    /// Number of progression steps completed (0..=3).
    pub fn steps_completed(&self, group: &GroupState) -> u8 {
        if self.commissioned {
            return 3;
        }
        u8::from(self.step1_met(group)) + u8::from(self.step2_met(group))
    }

    /// True when the Command Deck is unlocked for officer use.
    pub fn is_unlocked(&self) -> bool {
        self.commissioned
    }

    /// Rank shown on the welcome banner and rank badge: the Rank View preview
    /// when one is chosen, otherwise the live player rank. Display only; every
    /// permission check reads the live GroupState rank.
    pub fn banner_rank(&self, group: &GroupState) -> GroupRank {
        self.preview_rank.unwrap_or_else(|| group.your_rank())
    }

    /// Clear, non-annoying notice naming the next remaining unlock step.
    pub fn remaining_step_notice(&self, group: &GroupState) -> String {
        if !self.step1_met(group) {
            format!(
                "Command Deck locked — Step 1: Pool {} Reserve in shared treasury ({}/{}).",
                RESERVE_GOAL, group.treasury, RESERVE_GOAL
            )
        } else if !self.step2_met(group) {
            "Command Deck locked — Step 2: Declare an Ally or Enemy stance in Diplomacy."
                .to_string()
        } else if !self.commissioned {
            "Command Deck locked — Step 3: Complete Commissioning in Group -> Charter & Treasury."
                .to_string()
        } else {
            COMMAND_DECK_UNLOCKED_STATUS.to_string()
        }
    }

    /// Step 1 display line for the Group panel tracker.
    pub fn step1_line(&self, group: &GroupState) -> String {
        let mark = if self.commissioned || self.step1_met(group) {
            "[Done]"
        } else {
            "[1/3]"
        };
        format!(
            "{mark} Step 1: Charter & Reserve Backing ({}/{} Reserve)",
            group.treasury.min(RESERVE_GOAL),
            RESERVE_GOAL
        )
    }

    /// Step 2 display line for the Group panel tracker.
    pub fn step2_line(&self, group: &GroupState) -> String {
        let mark = if self.commissioned || self.step2_met(group) {
            "[Done]"
        } else {
            "[2/3]"
        };
        if self.commissioned || self.step2_met(group) {
            format!("{mark} Step 2: Diplomatic Survey (Corridor stance recorded)")
        } else {
            format!("{mark} Step 2: Diplomatic Survey (Set Ally or Enemy in Diplomacy)")
        }
    }

    /// Step 3 display line for the Group panel tracker.
    pub fn step3_line(&self, group: &GroupState) -> String {
        if self.commissioned {
            "[Done] Step 3: Logistics Briefing & Commissioning (Active)".to_string()
        } else if self.step1_met(group) && self.step2_met(group) {
            "[Ready] Step 3: Logistics Briefing & Commissioning — click Commission".to_string()
        } else {
            "[3/3] Step 3: Logistics Briefing & Commissioning (Complete Steps 1 & 2)".to_string()
        }
    }

    /// Attempts to complete Step 3 and unlock the Command Deck. Cannot skip Steps 1 & 2.
    pub fn commission(&mut self, group: &mut GroupState, at: u64) -> Result<(), String> {
        if self.commissioned {
            return Ok(());
        }
        if !self.step1_met(group) || !self.step2_met(group) {
            let msg = self.remaining_step_notice(group);
            group.notice = msg.clone();
            return Err(msg);
        }
        let rank = group.your_rank();
        if !rank.can_use_command_deck() {
            let msg = format!(
                "{}: Leader, Deputy, or Lieutenant clearance required to commission the Command Deck.",
                rank.label()
            );
            group.notice = msg.clone();
            return Err(msg);
        }
        self.commissioned = true;
        self.owned_droids = self.owned_droids.max(INITIAL_FLEET_DROIDS);
        self.push_log(
            at,
            format!(
                "Command Deck commissioned by {} ({}) — {} Worker Droids online",
                rank.label(),
                group.name,
                self.deployed_droids()
            ),
        );
        self.notice = "Command Deck commissioned — regional logistics grid online.".to_string();
        group.notice =
            "Command Deck commissioned — press [\\] or click Open Command Deck.".to_string();
        self.dirty = true;
        Ok(())
    }

    /// Attempts to open the Command Deck, enforcing both progression lock and officer clearance.
    pub fn try_open(&mut self, group: &GroupState) -> bool {
        if !self.commissioned {
            let msg = self.remaining_step_notice(group);
            self.set_hud_notice(msg);
            return false;
        }
        let rank = group.your_rank();
        if !rank.can_use_command_deck() {
            self.set_hud_notice(MEMBER_CLEARANCE_NOTICE.to_string());
            return false;
        }
        self.preview_rank = None;
        self.open = true;
        self.hud_notice.clear();
        self.hud_notice_timer = 0.0;
        true
    }

    pub fn set_hud_notice(&mut self, msg: String) {
        self.hud_notice = msg;
        self.hud_notice_timer = HUD_NOTICE_SECS;
    }

    pub fn push_log(&mut self, at: u64, line: String) {
        self.ops_log.insert(0, OpsLogEntry { at, line });
        self.ops_log.truncate(OPS_LOG_CAP);
    }

    pub fn deployed_droids(&self) -> u8 {
        self.routes.iter().map(|r| r.droids).sum()
    }

    pub fn idle_droids(&self) -> u8 {
        self.owned_droids.saturating_sub(self.deployed_droids())
    }

    pub fn active_route_count(&self) -> usize {
        self.routes.iter().filter(|r| r.active).count()
    }

    /// Corridor stance for a supply node. Your own group's home node is an
    /// Allied Home Corridor (+25%) instead of the stored Neutral self-stance.
    pub fn node_stance(&self, group: &GroupState, node: SupplyNodeId) -> DiplomacyStance {
        if is_home_node(group.peoples, node) {
            DiplomacyStance::Ally
        } else {
            group.stance(node.peer())
        }
    }

    /// True when the corridor of a route runs through your own group's home node.
    pub fn route_is_home(&self, group: &GroupState, route: RouteId) -> bool {
        is_home_node(group.peoples, route.corridor_node())
    }

    pub fn route_stance(&self, group: &GroupState, route: RouteId) -> DiplomacyStance {
        self.node_stance(group, route.corridor_node())
    }

    pub fn projected_gross_yield(&self, group: &GroupState) -> u32 {
        self.routes
            .iter()
            .map(|r| r.gross_yield(self.route_stance(group, r.id)))
            .sum()
    }

    pub fn projected_upkeep(&self) -> u32 {
        self.routes.iter().map(|r| r.upkeep()).sum()
    }

    pub fn projected_net_yield(&self, group: &GroupState) -> i32 {
        self.projected_gross_yield(group) as i32 - self.projected_upkeep() as i32
    }

    /// Toggles a route Active / Paused (officers only).
    pub fn toggle_route(&mut self, group: &GroupState, route: RouteId, at: u64) -> bool {
        if !self.commissioned || !group.your_rank().can_use_command_deck() {
            self.notice = MEMBER_CLEARANCE_NOTICE.to_string();
            return false;
        }
        let r = &mut self.routes[route.index()];
        r.active = !r.active;
        let state_word = if r.active { "activated" } else { "paused" };
        let line = format!("{} {state_word}", route.name());
        self.push_log(at, line.clone());
        self.notice = line;
        self.dirty = true;
        true
    }

    /// Assigns one Worker Droid to a route (uses idle pool first, else buys for DROID_DEPLOY_COST).
    pub fn assign_droid(&mut self, group: &mut GroupState, route: RouteId, at: u64) -> bool {
        if !self.commissioned || !group.your_rank().can_use_command_deck() {
            self.notice = MEMBER_CLEARANCE_NOTICE.to_string();
            return false;
        }
        let idx = route.index();
        if self.routes[idx].droids >= MAX_DROIDS_PER_ROUTE {
            self.notice = format!(
                "{} is at maximum capacity ({MAX_DROIDS_PER_ROUTE} Worker Droids).",
                route.name()
            );
            return false;
        }
        if self.idle_droids() > 0 {
            self.routes[idx].droids += 1;
            let line = format!("Assigned idle Worker Droid to {}", route.name());
            self.push_log(at, line.clone());
            self.notice = line;
            self.dirty = true;
            return true;
        }
        if self.owned_droids >= MAX_TOTAL_DROIDS {
            self.notice = format!("Fleet at cap ({MAX_TOTAL_DROIDS} Worker Droids).");
            return false;
        }
        if group.treasury < DROID_DEPLOY_COST {
            self.notice = format!(
                "Need {DROID_DEPLOY_COST} Reserve in shared treasury to commission a Worker Droid."
            );
            return false;
        }
        group.treasury -= DROID_DEPLOY_COST;
        group.dirty = true;
        self.owned_droids += 1;
        self.routes[idx].droids += 1;
        let line = format!(
            "Commissioned Worker Droid for {} (-{DROID_DEPLOY_COST} Reserve)",
            route.name()
        );
        self.push_log(at, line.clone());
        self.notice = line;
        self.dirty = true;
        true
    }

    /// Recalls one Worker Droid from a route back into the idle fleet pool.
    pub fn unassign_droid(&mut self, group: &GroupState, route: RouteId, at: u64) -> bool {
        if !self.commissioned || !group.your_rank().can_use_command_deck() {
            self.notice = MEMBER_CLEARANCE_NOTICE.to_string();
            return false;
        }
        let idx = route.index();
        if self.routes[idx].droids == 0 {
            self.notice = format!("{} has no Worker Droids assigned.", route.name());
            return false;
        }
        self.routes[idx].droids -= 1;
        let line = format!("Recalled Worker Droid from {} to idle pool", route.name());
        self.push_log(at, line.clone());
        self.notice = line;
        self.dirty = true;
        true
    }

    /// Runs one transport dispatch cycle, crediting net Reserve yield to the shared Group treasury.
    pub fn dispatch_cycle(&mut self, group: &mut GroupState, at: u64) -> Option<i32> {
        if !self.commissioned || !group.your_rank().can_use_command_deck() {
            self.notice = MEMBER_CLEARANCE_NOTICE.to_string();
            return None;
        }
        let active_with_droids = self
            .routes
            .iter()
            .filter(|r| r.active && r.droids > 0)
            .count();
        if active_with_droids == 0 {
            self.notice =
                "No active routes with Worker Droids assigned — assign a droid first.".to_string();
            return None;
        }
        let gross = self.projected_gross_yield(group);
        let upkeep = self.projected_upkeep();
        let net = gross as i32 - upkeep as i32;
        if net >= 0 {
            group.treasury = group.treasury.saturating_add(net as u32);
        } else {
            group.treasury = group.treasury.saturating_sub(net.unsigned_abs());
        }
        group.dirty = true;
        self.dispatch_cycles += 1;
        let line = format!(
            "Cycle #{}: {:+} Reserve net ({gross} gross - {upkeep} upkeep) across {active_with_droids} routes",
            self.dispatch_cycles, net
        );
        self.push_log(at, line.clone());
        self.notice = line;
        self.dirty = true;
        Some(net)
    }

    /// Cycles the subtle rank view preview (Live -> Leader -> Deputy -> Lieutenant -> Member -> Live).
    pub fn cycle_preview_rank(&mut self) {
        self.preview_rank = match self.preview_rank {
            None => Some(GroupRank::Leader),
            Some(GroupRank::Leader) => Some(GroupRank::Deputy),
            Some(GroupRank::Deputy) => Some(GroupRank::Lieutenant),
            Some(GroupRank::Lieutenant) => Some(GroupRank::Member),
            Some(GroupRank::Member) => None,
        };
    }

    pub fn preview_button_label(&self, group: &GroupState) -> String {
        match self.preview_rank {
            None => format!("Rank View: Live ({})", group.your_rank().label()),
            Some(r) => format!("Rank View: Preview ({})", r.label()),
        }
    }

    pub fn to_save(&self) -> CommandDeckSave {
        CommandDeckSave {
            v: COMMAND_DECK_V,
            commissioned: self.commissioned,
            owned_droids: self.owned_droids,
            routes: self
                .routes
                .iter()
                .filter_map(|r| serde_json::to_value(r).ok())
                .collect(),
            dispatch_cycles: self.dispatch_cycles,
            ops_log: self.ops_log.clone(),
        }
    }

    pub fn apply_save(&mut self, s: &CommandDeckSave) {
        if s.v != COMMAND_DECK_V {
            return;
        }
        self.commissioned = s.commissioned;
        self.owned_droids = s.owned_droids.clamp(INITIAL_FLEET_DROIDS, MAX_TOTAL_DROIDS);
        let mut routes = RouteState::default_routes();
        for saved in s
            .routes
            .iter()
            .filter_map(|v| RouteState::deserialize(v).ok())
        {
            let idx = saved.id.index();
            routes[idx] = RouteState {
                id: saved.id,
                active: saved.active,
                droids: saved.droids.min(MAX_DROIDS_PER_ROUTE),
            };
        }
        self.routes = routes;
        self.dispatch_cycles = s.dispatch_cycles;
        self.ops_log = s.ops_log.iter().take(OPS_LOG_CAP).cloned().collect();
    }
}

/// Footer control hint.
pub fn footer_hint() -> String {
    "[\\] Close   [Space] Dispatch Cycle   ['] Group Panel   [Esc] Close".to_string()
}

/// Forbidden drift, internal roadmap labels, and woo-woo terms (lowercase).
pub const FORBIDDEN_COPY: [&str; 18] = [
    "candle",
    "tend three glows",
    "lights of sanctuary",
    "harmonic",
    "harmony",
    "glow",
    "cydruid conclave",
    "ironbound cartel",
    "rift raiders",
    concat!("sat", "chel"),
    "bark-skin",
    "tree people",
    "crystalline spire",
    "phase c",
    "merge 92",
    "guild-command-deck-1",
    "guild-command-unlock-1",
    "tolc",
];

/// Every player-facing string this module owns.
pub fn all_copy(group: &GroupState, deck: &CommandDeckState) -> Vec<String> {
    let mut out = vec![
        DECK_TITLE.to_string(),
        DECK_BADGE_TEXT.to_string(),
        LOGISTICS_PRIMER.to_string(),
        COMMAND_DECK_UNLOCKED_STATUS.to_string(),
        MEMBER_CLEARANCE_NOTICE.to_string(),
        footer_hint(),
        deck.remaining_step_notice(group),
        deck.step1_line(group),
        deck.step2_line(group),
        deck.step3_line(group),
        deck.preview_button_label(group),
        deck.notice.clone(),
        deck.hud_notice.clone(),
    ];
    for rank in GroupRank::ALL {
        if let Some(h) = rank_welcome_headline(rank) {
            out.push(h.to_string());
        }
        out.push(rank_welcome_briefing(rank, group, deck));
    }
    for node in SupplyNodeId::ALL {
        out.push(node.name().to_string());
        out.push(node.faction_label().to_string());
        out.push(node.resource().to_string());
    }
    for route in RouteId::ALL {
        out.push(route.name().to_string());
        out.push(route.endpoints_label());
    }
    for stance in DiplomacyStance::ALL {
        out.push(corridor_label(stance).to_string());
        out.push(node_modifier_short(stance).to_string());
    }
    out.push(HOME_CORRIDOR_LABEL.to_string());
    out.push(HOME_NODE_SHORT.to_string());
    out.extend(deck.ops_log.iter().map(|e| e.line.clone()));
    out
}

// --- Persistence ---------------------------------------------------------------------------------

/// Unit-test builds default to Disabled, so no test reads or writes $HOME.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct CommandDeckStore(pub CommandDeckStoreTarget);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandDeckStoreTarget {
    UserDir,
    File(std::path::PathBuf),
    Disabled,
}

impl Default for CommandDeckStore {
    fn default() -> Self {
        if cfg!(test) {
            Self(CommandDeckStoreTarget::Disabled)
        } else {
            Self(CommandDeckStoreTarget::UserDir)
        }
    }
}

impl CommandDeckStore {
    fn read_raw(&self) -> Option<String> {
        match &self.0 {
            CommandDeckStoreTarget::UserDir => {
                shared::user_persist::read_named(COMMAND_DECK_FILE).ok()
            }
            CommandDeckStoreTarget::File(path) => std::fs::read_to_string(path).ok(),
            CommandDeckStoreTarget::Disabled => None,
        }
    }

    fn write_raw(&self, raw: String) -> std::io::Result<()> {
        match &self.0 {
            CommandDeckStoreTarget::UserDir => {
                shared::user_persist::write_named(COMMAND_DECK_FILE, raw)
            }
            CommandDeckStoreTarget::File(path) => std::fs::write(path, raw),
            CommandDeckStoreTarget::Disabled => Ok(()),
        }
    }

    pub fn load(&self) -> Option<CommandDeckSave> {
        self.read_raw()
            .and_then(|raw| serde_json::from_str::<CommandDeckSave>(&raw).ok())
    }

    pub fn save(&self, s: &CommandDeckSave) -> std::io::Result<()> {
        let raw = serde_json::to_string(s).map_err(std::io::Error::other)?;
        self.write_raw(raw)
    }
}

/// True when a listed Keybinds action currently holds the Command Deck key.
pub fn command_deck_key_claimed(map: &crate::keybind_remap::KeybindMap) -> bool {
    crate::keybind_remap::KeybindAction::ALL
        .iter()
        .any(|a| map.key(*a) == COMMAND_DECK_KEY)
}

// --- UI components -------------------------------------------------------------------------------

#[derive(Component)]
pub struct CommandDeckRoot;

#[derive(Component)]
pub struct CommandDeckBadge;

#[derive(Component)]
pub struct CommandDeckHudNoticeRoot;

#[derive(Component)]
pub struct CommandDeckHudNoticeText;

#[derive(Component)]
struct DeckCloseBtn;

#[derive(Component)]
struct DeckRankPreviewBtn;

#[derive(Component)]
struct DeckRankPreviewText;

#[derive(Component)]
struct DeckRankBadge;

#[derive(Component)]
struct DeckRankBadgeText;

#[derive(Component)]
struct DeckWelcomeHeadlineText;

#[derive(Component)]
struct DeckWelcomeBriefingText;

#[derive(Component)]
struct DeckOfficerBody;

#[derive(Component)]
struct DeckMemberGateBox;

#[derive(Component)]
struct DeckDispatchBtn;

#[derive(Component)]
struct DeckFleetSummaryText;

#[derive(Component)]
struct DeckNoticeText;

#[derive(Component)]
struct RouteToggleBtn(RouteId);

#[derive(Component)]
struct RouteToggleText(RouteId);

#[derive(Component)]
struct RouteDroidMinusBtn(RouteId);

#[derive(Component)]
struct RouteDroidPlusBtn(RouteId);

#[derive(Component)]
struct RouteDroidText(RouteId);

#[derive(Component)]
struct RouteYieldText(RouteId);

#[derive(Component)]
struct RouteCorridorBadge(RouteId);

#[derive(Component)]
struct RouteCorridorText(RouteId);

#[derive(Component)]
struct NodeStanceBadge(SupplyNodeId);

#[derive(Component)]
struct NodeStanceText(SupplyNodeId);

#[derive(Component)]
struct OpsLogLine(usize);

// --- UI layout helpers ---------------------------------------------------------------------------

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

fn inset_pane(width: Val) -> Node {
    Node {
        width,
        flex_direction: FlexDirection::Column,
        padding: UiRect::all(Val::Px(10.0)),
        row_gap: Val::Px(5.0),
        border: UiRect::all(Val::Px(1.5)),
        border_radius: BorderRadius::all(Val::Px(8.0)),
        overflow: Overflow::clip(),
        ..default()
    }
}

fn spawn_command_deck_ui(mut commands: Commands) {
    // HUD badge right below the Group badge on the right edge.
    commands
        .spawn((
            CommandDeckBadge,
            bevy::ui_widgets::Button,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(crate::hud_first_run::MENU_TOP + crate::hud_first_run::CHIP_STEP),
                right: Val::Px(14.0),
                padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(6.0)),
                ..default()
            },
            BackgroundColor(PANEL_BG),
            BorderColor::all(STEEL),
            GlobalZIndex(40),
            Visibility::Hidden,
        ))
        .with_children(|h| {
            h.spawn((
                Text::new(DECK_BADGE_TEXT),
                ui_kit::font(13.0),
                TextColor(GOLD_SOFT),
            ));
        });

    // Transient HUD notice pill for locked / Member clearance feedback.
    commands
        .spawn((
            CommandDeckHudNoticeRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(54.0),
                left: Val::Percent(22.0),
                width: Val::Percent(56.0),
                padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(PANEL_BG),
            BorderColor::all(GOLD),
            GlobalZIndex(LIVED_UI_Z_LEDGER + 4),
            Visibility::Hidden,
        ))
        .with_children(|n| {
            n.spawn((
                CommandDeckHudNoticeText,
                Text::new(""),
                ui_kit::font(14.0),
                TextColor(GOLD_SOFT),
            ));
        });

    // Full-screen Command Deck overlay.
    commands
        .spawn((
            CommandDeckRoot,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(SCRIM),
            GlobalZIndex(LIVED_UI_Z_LEDGER + 3),
            Visibility::Hidden,
        ))
        .with_children(|scrim| {
            scrim
                .spawn((
                    Node {
                        width: Val::Px(DECK_W),
                        height: Val::Px(DECK_H),
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(Val::Px(16.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        border_radius: BorderRadius::all(Val::Px(12.0)),
                        row_gap: Val::Px(10.0),
                        ..default()
                    },
                    BackgroundColor(PANEL_BG),
                    BorderColor::all(GOLD),
                ))
                .with_children(|p| {
                    // Header row
                    p.spawn((Node {
                        width: Val::Percent(100.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceBetween,
                        column_gap: Val::Px(10.0),
                        ..default()
                    },))
                        .with_children(|h| {
                            h.spawn((Node {
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(10.0),
                                ..default()
                            },))
                                .with_children(|left| {
                                    left.spawn((
                                        Text::new(DECK_TITLE),
                                        ui_kit::font(22.0),
                                        TextColor(GOLD_SOFT),
                                    ));
                                    left.spawn((
                                        DeckRankBadge,
                                        Node {
                                            padding: UiRect::axes(Val::Px(10.0), Val::Px(3.0)),
                                            border: UiRect::all(Val::Px(1.5)),
                                            border_radius: BorderRadius::all(Val::Px(6.0)),
                                            ..default()
                                        },
                                        BackgroundColor(PURPLE_DEEP),
                                        BorderColor::all(GOLD),
                                    ))
                                    .with_children(|b| {
                                        b.spawn((
                                            DeckRankBadgeText,
                                            Text::new("Leader"),
                                            ui_kit::font(13.0),
                                            TextColor(GOLD_SOFT),
                                        ));
                                    });
                                });
                            h.spawn((Node {
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(8.0),
                                ..default()
                            },))
                                .with_children(|right| {
                                    right
                                        .spawn((
                                            DeckRankPreviewBtn,
                                            bevy::ui_widgets::Button,
                                            button_node(210.0, 28.0),
                                            BackgroundColor(PURPLE_BTN),
                                            BorderColor::all(PURPLE),
                                        ))
                                        .with_children(|b| {
                                            b.spawn((
                                                DeckRankPreviewText,
                                                Text::new("Rank View: Live (Leader)"),
                                                ui_kit::font(12.0),
                                                TextColor(TEXT_MAIN),
                                            ));
                                        });
                                    right
                                        .spawn((
                                            DeckCloseBtn,
                                            bevy::ui_widgets::Button,
                                            button_node(32.0, 28.0),
                                            BackgroundColor(PURPLE_BTN),
                                            BorderColor::all(GOLD),
                                        ))
                                        .with_children(|b| {
                                            b.spawn((
                                                Text::new("X"),
                                                ui_kit::font(14.0),
                                                TextColor(GOLD_SOFT),
                                            ));
                                        });
                                });
                        });

                    // Regal officer welcome banner
                    p.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Column,
                            padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                            row_gap: Val::Px(3.0),
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(8.0)),
                            ..default()
                        },
                        BackgroundColor(BANNER_BG),
                        BorderColor::all(GOLD),
                    ))
                    .with_children(|banner| {
                        banner.spawn((
                            DeckWelcomeHeadlineText,
                            Text::new("Welcome back, Commander."),
                            ui_kit::font(21.0),
                            TextColor(GOLD_SOFT),
                        ));
                        banner.spawn((
                            DeckWelcomeBriefingText,
                            Text::new(""),
                            ui_kit::font(13.0),
                            TextColor(TEXT_MAIN),
                        ));
                    });

                    // Member clearance gate (shown only when effective rank is Member)
                    p.spawn((
                        DeckMemberGateBox,
                        Node {
                            width: Val::Percent(100.0),
                            flex_grow: 1.0,
                            flex_direction: FlexDirection::Column,
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            padding: UiRect::all(Val::Px(24.0)),
                            row_gap: Val::Px(10.0),
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(8.0)),
                            display: Display::None,
                            ..default()
                        },
                        BackgroundColor(INSET_BG),
                        BorderColor::all(STEEL),
                        Visibility::Hidden,
                    ))
                    .with_children(|g| {
                        g.spawn((
                            Text::new("Officer Clearance Required"),
                            ui_kit::font(20.0),
                            TextColor(GOLD_SOFT),
                        ));
                        g.spawn((
                            Text::new(MEMBER_CLEARANCE_NOTICE),
                            ui_kit::font(15.0),
                            TextColor(TEXT_MAIN),
                        ));
                    });

                    // Officer 2-column body: Left = Transport Routes, Right = Supply Nodes + Ops Log
                    p.spawn((
                        DeckOfficerBody,
                        Node {
                            width: Val::Percent(100.0),
                            flex_grow: 1.0,
                            column_gap: Val::Px(10.0),
                            ..default()
                        },
                    ))
                    .with_children(|body| {
                        // Left column: Transport Routes & Worker-Droid Automation
                        body.spawn((
                            inset_pane(Val::Percent(59.0)),
                            BackgroundColor(INSET_BG),
                            BorderColor::all(PURPLE),
                        ))
                        .with_children(|left| {
                            left.spawn((
                                Text::new("Transport Routes & Worker-Droid Automation"),
                                ui_kit::font(15.0),
                                TextColor(GOLD_SOFT),
                            ));

                            for route in RouteId::ALL {
                                left.spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        flex_direction: FlexDirection::Column,
                                        padding: UiRect::axes(Val::Px(9.0), Val::Px(6.0)),
                                        row_gap: Val::Px(4.0),
                                        border: UiRect::all(Val::Px(1.0)),
                                        border_radius: BorderRadius::all(Val::Px(6.0)),
                                        ..default()
                                    },
                                    BackgroundColor(ROW_BG),
                                    BorderColor::all(PURPLE),
                                ))
                                .with_children(|row| {
                                    // Top sub-row: Route name + corridor modifier badge
                                    row.spawn((Node {
                                        width: Val::Percent(100.0),
                                        justify_content: JustifyContent::SpaceBetween,
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(6.0),
                                        ..default()
                                    },))
                                        .with_children(|top| {
                                            top.spawn((
                                                Text::new(format!(
                                                    "{}  ({} -> {})",
                                                    route.name(),
                                                    route.origin().name(),
                                                    route.destination().name()
                                                )),
                                                ui_kit::font(13.0),
                                                TextColor(TEXT_MAIN),
                                            ));
                                            top.spawn((
                                                RouteCorridorBadge(route),
                                                Node {
                                                    padding: UiRect::axes(
                                                        Val::Px(7.0),
                                                        Val::Px(2.0),
                                                    ),
                                                    border: UiRect::all(Val::Px(1.0)),
                                                    border_radius: BorderRadius::all(Val::Px(4.0)),
                                                    ..default()
                                                },
                                                BackgroundColor(BTN_OFF),
                                                BorderColor::all(STEEL),
                                            ))
                                            .with_children(|b| {
                                                b.spawn((
                                                    RouteCorridorText(route),
                                                    Text::new("Standard Corridor"),
                                                    ui_kit::font(11.0),
                                                    TextColor(TEXT_MAIN),
                                                ));
                                            });
                                        });

                                    // Bottom sub-row: Active toggle, Droid -/+, count, net yield
                                    row.spawn((Node {
                                        width: Val::Percent(100.0),
                                        justify_content: JustifyContent::SpaceBetween,
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(6.0),
                                        ..default()
                                    },))
                                        .with_children(|ctrl| {
                                            ctrl.spawn((Node {
                                                align_items: AlignItems::Center,
                                                column_gap: Val::Px(6.0),
                                                ..default()
                                            },))
                                                .with_children(|btns| {
                                                    btns.spawn((
                                                        RouteToggleBtn(route),
                                                        bevy::ui_widgets::Button,
                                                        button_node(74.0, 24.0),
                                                        BackgroundColor(PURPLE_BTN),
                                                        BorderColor::all(GOLD),
                                                    ))
                                                    .with_children(|b| {
                                                        b.spawn((
                                                            RouteToggleText(route),
                                                            Text::new("Active"),
                                                            ui_kit::font(12.0),
                                                            TextColor(GOLD_SOFT),
                                                        ));
                                                    });
                                                    btns.spawn((
                                                        RouteDroidMinusBtn(route),
                                                        bevy::ui_widgets::Button,
                                                        button_node(26.0, 24.0),
                                                        BackgroundColor(PURPLE_BTN),
                                                        BorderColor::all(PURPLE),
                                                    ))
                                                    .with_children(|b| {
                                                        b.spawn((
                                                            Text::new("-"),
                                                            ui_kit::font(13.0),
                                                            TextColor(TEXT_MAIN),
                                                        ));
                                                    });
                                                    btns.spawn((
                                                        RouteDroidText(route),
                                                        Text::new("Droids: 1/3"),
                                                        ui_kit::font(12.0),
                                                        TextColor(TEXT_MAIN),
                                                    ));
                                                    btns.spawn((
                                                        RouteDroidPlusBtn(route),
                                                        bevy::ui_widgets::Button,
                                                        button_node(26.0, 24.0),
                                                        BackgroundColor(PURPLE_BTN),
                                                        BorderColor::all(GOLD),
                                                    ))
                                                    .with_children(|b| {
                                                        b.spawn((
                                                            Text::new("+"),
                                                            ui_kit::font(13.0),
                                                            TextColor(GOLD_SOFT),
                                                        ));
                                                    });
                                                });
                                            ctrl.spawn((
                                                RouteYieldText(route),
                                                Text::new("+20 Reserve/cyc"),
                                                ui_kit::font(12.0),
                                                TextColor(GOLD_SOFT),
                                            ));
                                        });
                                });
                            }

                            // Dispatch action bar
                            left.spawn((Node {
                                width: Val::Percent(100.0),
                                margin: UiRect::top(Val::Px(4.0)),
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(8.0),
                                ..default()
                            },))
                                .with_children(|bar| {
                                    bar.spawn((
                                        DeckDispatchBtn,
                                        bevy::ui_widgets::Button,
                                        button_node(150.0, 32.0),
                                        BackgroundColor(PURPLE_DEEP),
                                        BorderColor::all(GOLD),
                                    ))
                                    .with_children(|b| {
                                        b.spawn((
                                            Text::new("Dispatch Cycle"),
                                            ui_kit::font(14.0),
                                            TextColor(GOLD_SOFT),
                                        ));
                                    });
                                    bar.spawn((
                                        DeckFleetSummaryText,
                                        Text::new(""),
                                        ui_kit::font(12.0),
                                        TextColor(TEXT_DIM),
                                    ));
                                });
                        });

                        // Right column: Supply Network + Operations Log
                        body.spawn((Node {
                            width: Val::Percent(41.0),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(8.0),
                            ..default()
                        },))
                            .with_children(|right| {
                                // Regional Supply Network
                                right
                                    .spawn((
                                        inset_pane(Val::Percent(100.0)),
                                        BackgroundColor(INSET_BG),
                                        BorderColor::all(PURPLE),
                                    ))
                                    .with_children(|net| {
                                        net.spawn((
                                            Text::new("Regional Supply Network"),
                                            ui_kit::font(15.0),
                                            TextColor(GOLD_SOFT),
                                        ));
                                        for node in SupplyNodeId::ALL {
                                            net.spawn((
                                                Node {
                                                    width: Val::Percent(100.0),
                                                    justify_content: JustifyContent::SpaceBetween,
                                                    align_items: AlignItems::Center,
                                                    padding: UiRect::axes(
                                                        Val::Px(7.0),
                                                        Val::Px(3.0),
                                                    ),
                                                    border: UiRect::all(Val::Px(1.0)),
                                                    border_radius: BorderRadius::all(Val::Px(5.0)),
                                                    ..default()
                                                },
                                                BackgroundColor(ROW_BG),
                                                BorderColor::all(PURPLE_DEEP),
                                            ))
                                            .with_children(|r| {
                                                r.spawn((
                                                    Text::new(format!(
                                                        "{}  ·  {}",
                                                        node.name(),
                                                        node.resource()
                                                    )),
                                                    ui_kit::font(12.0),
                                                    TextColor(TEXT_MAIN),
                                                ));
                                                r.spawn((
                                                    NodeStanceBadge(node),
                                                    Node {
                                                        padding: UiRect::axes(
                                                            Val::Px(6.0),
                                                            Val::Px(1.0),
                                                        ),
                                                        border: UiRect::all(Val::Px(1.0)),
                                                        border_radius: BorderRadius::all(Val::Px(
                                                            4.0,
                                                        )),
                                                        ..default()
                                                    },
                                                    BackgroundColor(BTN_OFF),
                                                    BorderColor::all(STEEL),
                                                ))
                                                .with_children(|b| {
                                                    b.spawn((
                                                        NodeStanceText(node),
                                                        Text::new("Neutral 0%"),
                                                        ui_kit::font(11.0),
                                                        TextColor(TEXT_MAIN),
                                                    ));
                                                });
                                            });
                                        }
                                    });

                                // Operations Log
                                right
                                    .spawn((
                                        Node {
                                            flex_grow: 1.0,
                                            ..inset_pane(Val::Percent(100.0))
                                        },
                                        BackgroundColor(INSET_BG),
                                        BorderColor::all(PURPLE),
                                    ))
                                    .with_children(|log| {
                                        log.spawn((
                                            Text::new("Operations Log"),
                                            ui_kit::font(14.0),
                                            TextColor(GOLD_SOFT),
                                        ));
                                        for i in 0..VISIBLE_OPS_LINES {
                                            log.spawn((
                                                OpsLogLine(i),
                                                Text::new(""),
                                                ui_kit::font(11.5),
                                                TextColor(TEXT_DIM),
                                            ));
                                        }
                                    });
                            });
                    });

                    // Notice + footer row
                    p.spawn((
                        DeckNoticeText,
                        Text::new(""),
                        ui_kit::font(13.0),
                        TextColor(GOLD_SOFT),
                    ));
                    p.spawn((
                        Text::new(footer_hint()),
                        ui_kit::font(12.0),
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
}

#[derive(bevy::ecs::system::SystemParam)]
struct DeckKeyInputs<'w, 's> {
    kb: ResMut<'w, ButtonInput<KeyCode>>,
    binds: Option<Res<'w, crate::keybind_remap::KeybindMap>>,
    badge: Query<'w, 's, (), (Added<Pressed>, With<CommandDeckBadge>)>,
}

fn command_deck_keys(
    mut deck: ResMut<CommandDeckState>,
    mut group: ResMut<GroupState>,
    mut inputs: DeckKeyInputs,
    gates: Gates,
    mut others: OtherPanels,
) {
    if deck.close_request {
        deck.close_request = false;
        deck.open = false;
    }
    if deck.open && gates.blocked() {
        deck.open = false;
    }
    if deck.open {
        if inputs.kb.just_pressed(KeyCode::Escape) {
            inputs.kb.reset(KeyCode::Escape);
            deck.open = false;
            return;
        }
        if inputs.kb.just_pressed(KeyCode::Space) {
            inputs.kb.reset(KeyCode::Space);
            deck.dispatch_cycle(&mut group, now_unix());
        }
    }
    let claimed = inputs
        .binds
        .as_deref()
        .is_some_and(command_deck_key_claimed);
    let key = inputs.kb.just_pressed(COMMAND_DECK_KEY) && !claimed;
    let click = !inputs.badge.is_empty() && (!gates.blocked() || deck.open);
    if (key && (!gates.blocked() || deck.open)) || click {
        if deck.open {
            deck.open = false;
        } else if deck.try_open(&group) {
            group.open = false;
            if let Some(m) = others.map.as_deref_mut() {
                m.world_open = false;
            }
            if let Some(c) = others.codex.as_deref_mut() {
                c.open = false;
            }
        }
    }
}

fn command_deck_load(mut deck: ResMut<CommandDeckState>, store: Res<CommandDeckStore>) {
    if deck.loaded {
        return;
    }
    deck.loaded = true;
    if let Some(saved) = store.load() {
        deck.apply_save(&saved);
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct DeckClicks<'w, 's> {
    close: Query<'w, 's, (), (Added<Pressed>, With<DeckCloseBtn>)>,
    preview: Query<'w, 's, (), (Added<Pressed>, With<DeckRankPreviewBtn>)>,
    dispatch: Query<'w, 's, (), (Added<Pressed>, With<DeckDispatchBtn>)>,
    toggles: Query<'w, 's, &'static RouteToggleBtn, Added<Pressed>>,
    minus: Query<'w, 's, &'static RouteDroidMinusBtn, Added<Pressed>>,
    plus: Query<'w, 's, &'static RouteDroidPlusBtn, Added<Pressed>>,
    group_action: Query<'w, 's, (), (Added<Pressed>, With<CommandDeckActionBtn>)>,
}

fn command_deck_clicks(
    mut deck: ResMut<CommandDeckState>,
    mut group: ResMut<GroupState>,
    mut others: OtherPanels,
    c: DeckClicks,
) {
    let now = now_unix();

    // Group panel -> Charter & Treasury Commission / Open Command Deck button.
    if group.open && !c.group_action.is_empty() {
        if deck.commissioned {
            if deck.try_open(&group) {
                group.open = false;
                if let Some(m) = others.map.as_deref_mut() {
                    m.world_open = false;
                }
                if let Some(c_state) = others.codex.as_deref_mut() {
                    c_state.open = false;
                }
            }
        } else {
            let _ = deck.commission(&mut group, now);
        }
    }

    if !deck.open {
        return;
    }
    if !c.close.is_empty() {
        deck.close_request = true;
    }
    if !c.preview.is_empty() {
        deck.cycle_preview_rank();
    }
    if !c.dispatch.is_empty() {
        deck.dispatch_cycle(&mut group, now);
    }
    for t in &c.toggles {
        deck.toggle_route(&group, t.0, now);
    }
    for m in &c.minus {
        deck.unassign_droid(&group, m.0, now);
    }
    for p in &c.plus {
        deck.assign_droid(&mut group, p.0, now);
    }
}

fn tick_hud_notice(mut deck: ResMut<CommandDeckState>, time: Option<Res<Time>>) {
    if deck.hud_notice_timer > 0.0 {
        let dt = time.as_deref().map_or(0.0, Time::delta_secs);
        deck.hud_notice_timer = (deck.hud_notice_timer - dt).max(0.0);
        if deck.hud_notice_timer == 0.0 {
            deck.hud_notice.clear();
        }
    }
}

type TrackerStatusQ<'w, 's> = Query<
    'w,
    's,
    (&'static mut Text, &'static mut BorderColor),
    (
        With<CommandDeckText>,
        Without<CommandDeckStepText>,
        Without<CommandDeckActionBtnText>,
        Without<CommandDeckActionBtn>,
    ),
>;

type TrackerStepsQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static CommandDeckStepText,
        &'static mut Text,
        &'static mut TextColor,
    ),
    (Without<CommandDeckText>, Without<CommandDeckActionBtnText>),
>;

type TrackerBtnQ<'w, 's> = Query<
    'w,
    's,
    (&'static mut BackgroundColor, &'static mut BorderColor),
    (With<CommandDeckActionBtn>, Without<CommandDeckText>),
>;

type TrackerBtnTextQ<'w, 's> = Query<
    'w,
    's,
    &'static mut Text,
    (
        With<CommandDeckActionBtnText>,
        Without<CommandDeckText>,
        Without<CommandDeckStepText>,
    ),
>;

/// Syncs the Group panel's Charter & Treasury Command Deck Commissioning tracker.
#[derive(bevy::ecs::system::SystemParam)]
struct GroupTrackerViews<'w, 's> {
    status: TrackerStatusQ<'w, 's>,
    steps: TrackerStepsQ<'w, 's>,
    btn: TrackerBtnQ<'w, 's>,
    btn_text: TrackerBtnTextQ<'w, 's>,
}

fn sync_group_commissioning_ui(
    deck: Res<CommandDeckState>,
    group: Res<GroupState>,
    mut views: GroupTrackerViews,
) {
    if !group.open {
        return;
    }
    let status_str = if deck.commissioned {
        COMMAND_DECK_UNLOCKED_STATUS
    } else {
        COMMAND_DECK_STATUS
    };
    let status_edge = if deck.commissioned { GOLD } else { STEEL };
    for (mut t, mut bc) in views.status.iter_mut() {
        set_text(&mut t, status_str);
        *bc = BorderColor::all(status_edge);
    }

    let step1_done = deck.commissioned || deck.step1_met(&group);
    let step2_done = deck.commissioned || deck.step2_met(&group);
    let step3_done = deck.commissioned;
    for (step, mut t, mut color) in views.steps.iter_mut() {
        let (line, done) = match step.0 {
            0 => (deck.step1_line(&group), step1_done),
            1 => (deck.step2_line(&group), step2_done),
            _ => (deck.step3_line(&group), step3_done),
        };
        set_text(&mut t, &line);
        color.0 = if done { ALLY } else { TEXT_MAIN };
    }

    let ready_to_commission = !deck.commissioned && step1_done && step2_done;
    let (bg, edge, label) = if deck.commissioned {
        (PURPLE_DEEP, GOLD, "Open Command Deck [\\]")
    } else if ready_to_commission {
        (PURPLE_BTN, GOLD, "Commission Command Deck")
    } else {
        (BTN_OFF, STEEL, "Commission Command Deck (Locked)")
    };
    for (mut b, mut bc) in views.btn.iter_mut() {
        b.0 = bg;
        *bc = BorderColor::all(edge);
    }
    for mut t in views.btn_text.iter_mut() {
        set_text(&mut t, label);
    }
}

type DeckFrameQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Visibility,
        Option<&'static mut BorderColor>,
        Has<CommandDeckBadge>,
        Has<CommandDeckHudNoticeRoot>,
    ),
    Or<(
        With<CommandDeckRoot>,
        With<CommandDeckBadge>,
        With<CommandDeckHudNoticeRoot>,
    )>,
>;

type DeckBodyToggleQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Visibility,
        &'static mut Node,
        Has<DeckOfficerBody>,
    ),
    (
        Or<(With<DeckOfficerBody>, With<DeckMemberGateBox>)>,
        Without<CommandDeckRoot>,
        Without<CommandDeckBadge>,
        Without<CommandDeckHudNoticeRoot>,
    ),
>;

type DeckHeaderTextQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Text,
        Has<CommandDeckHudNoticeText>,
        Has<DeckRankBadgeText>,
        Has<DeckRankPreviewText>,
        Has<DeckWelcomeHeadlineText>,
        Has<DeckWelcomeBriefingText>,
        Has<DeckFleetSummaryText>,
        Has<DeckNoticeText>,
        Option<&'static OpsLogLine>,
    ),
    Or<(
        With<CommandDeckHudNoticeText>,
        With<DeckRankBadgeText>,
        With<DeckRankPreviewText>,
        With<DeckWelcomeHeadlineText>,
        With<DeckWelcomeBriefingText>,
        With<DeckFleetSummaryText>,
        With<DeckNoticeText>,
        With<OpsLogLine>,
    )>,
>;

type DeckRouteTextQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Text,
        Option<&'static RouteToggleText>,
        Option<&'static RouteDroidText>,
        Option<&'static RouteYieldText>,
        Option<&'static RouteCorridorText>,
        Option<&'static NodeStanceText>,
    ),
    (
        Or<(
            With<RouteToggleText>,
            With<RouteDroidText>,
            With<RouteYieldText>,
            With<RouteCorridorText>,
            With<NodeStanceText>,
        )>,
        Without<CommandDeckHudNoticeText>,
        Without<DeckRankBadgeText>,
        Without<DeckRankPreviewText>,
        Without<DeckWelcomeHeadlineText>,
        Without<DeckWelcomeBriefingText>,
        Without<DeckFleetSummaryText>,
        Without<DeckNoticeText>,
        Without<OpsLogLine>,
    ),
>;

type DeckBadgeStyleQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut BackgroundColor,
        &'static mut BorderColor,
        Option<&'static RouteCorridorBadge>,
        Option<&'static NodeStanceBadge>,
        Option<&'static RouteToggleBtn>,
        Has<DeckRankBadge>,
    ),
    (
        Or<(
            With<RouteCorridorBadge>,
            With<NodeStanceBadge>,
            With<RouteToggleBtn>,
            With<DeckRankBadge>,
        )>,
        Without<CommandDeckBadge>,
        Without<CommandDeckRoot>,
        Without<CommandDeckHudNoticeRoot>,
    ),
>;

#[derive(bevy::ecs::system::SystemParam)]
struct DeckSyncViews<'w, 's> {
    frame: DeckFrameQ<'w, 's>,
    bodies: DeckBodyToggleQ<'w, 's>,
    header_texts: DeckHeaderTextQ<'w, 's>,
    route_texts: DeckRouteTextQ<'w, 's>,
    badges: DeckBadgeStyleQ<'w, 's>,
}

fn sync_command_deck_ui(
    mut deck: ResMut<CommandDeckState>,
    group: Res<GroupState>,
    gates: Gates,
    mut views: DeckSyncViews,
) {
    if !deck.open && deck.preview_rank.is_some() {
        deck.preview_rank = None;
    }
    let badge_on = !deck.open && !group.open && !gates.blocked();
    let notice_on = !deck.open && !deck.hud_notice.is_empty() && !gates.blocked();
    for (v, bc, is_badge, is_notice) in views.frame.iter_mut() {
        if is_badge {
            show(v, badge_on);
            if let Some(mut bc) = bc {
                *bc = BorderColor::all(if deck.commissioned { GOLD } else { STEEL });
            }
        } else if is_notice {
            show(v, notice_on);
        } else {
            show(v, deck.open);
        }
    }

    for (mut t, is_hud, _, _, _, _, _, _, _) in views.header_texts.iter_mut() {
        if is_hud {
            set_text(&mut t, &deck.hud_notice);
        }
    }

    if !deck.open {
        return;
    }

    let rank = deck.banner_rank(&group);
    let officer = group.your_rank().can_use_command_deck();

    for (mut v, mut node, is_officer_body) in views.bodies.iter_mut() {
        let on = if is_officer_body { officer } else { !officer };
        let want = if on { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
        v.set_if_neq(if on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }

    let headline = rank_welcome_headline(rank).unwrap_or("Command Deck — Officer Clearance Only");
    let briefing = rank_welcome_briefing(rank, &group, &deck);
    let fleet_summary = format!(
        "Fleet: {}/{} Droids · Idle: {} · +Droid: {} · Treasury: {} Reserve",
        deck.deployed_droids(),
        MAX_TOTAL_DROIDS,
        deck.idle_droids(),
        DROID_DEPLOY_COST,
        group.treasury
    );

    for (mut t, is_hud, is_rank, is_prev, is_head, is_brief, is_fleet, is_notice, ops) in
        views.header_texts.iter_mut()
    {
        if is_hud {
            continue;
        }
        if is_rank {
            set_text(&mut t, rank.label());
        } else if is_prev {
            set_text(&mut t, &deck.preview_button_label(&group));
        } else if is_head {
            set_text(&mut t, headline);
        } else if is_brief {
            set_text(&mut t, &briefing);
        } else if is_fleet {
            set_text(&mut t, &fleet_summary);
        } else if is_notice {
            set_text(&mut t, &deck.notice);
        } else if let Some(line_idx) = ops {
            let line = deck
                .ops_log
                .get(line_idx.0)
                .map(|e| format!("{}  {}", stamp(e.at), e.line))
                .unwrap_or_default();
            set_text(&mut t, &line);
        }
    }

    for (mut t, toggle, droid, yield_t, corridor, node_t) in views.route_texts.iter_mut() {
        if let Some(r) = toggle {
            let state = deck.routes[r.0.index()];
            set_text(&mut t, if state.active { "Active" } else { "Paused" });
        } else if let Some(r) = droid {
            let state = deck.routes[r.0.index()];
            set_text(
                &mut t,
                &format!("Droids: {}/{}", state.droids, MAX_DROIDS_PER_ROUTE),
            );
        } else if let Some(r) = yield_t {
            let state = deck.routes[r.0.index()];
            let stance = deck.route_stance(&group, r.0);
            let net = state.net_yield(stance);
            set_text(&mut t, &format!("{net:+} Reserve/cyc"));
        } else if let Some(r) = corridor {
            let stance = deck.route_stance(&group, r.0);
            if deck.route_is_home(&group, r.0) {
                set_text(&mut t, HOME_CORRIDOR_LABEL);
            } else {
                set_text(&mut t, corridor_label(stance));
            }
        } else if let Some(n) = node_t {
            let stance = deck.node_stance(&group, n.0);
            if is_home_node(group.peoples, n.0) {
                set_text(&mut t, HOME_NODE_SHORT);
            } else {
                set_text(&mut t, node_modifier_short(stance));
            }
        }
    }

    for (mut bg, mut bc, corridor, node_b, toggle_b, is_rank_badge) in views.badges.iter_mut() {
        if is_rank_badge {
            bg.0 = PURPLE_DEEP;
            *bc = BorderColor::all(rank.badge());
        } else if let Some(r) = corridor {
            let c = corridor_color(deck.route_stance(&group, r.0));
            bg.0 = BTN_OFF;
            *bc = BorderColor::all(c);
        } else if let Some(n) = node_b {
            let c = corridor_color(deck.node_stance(&group, n.0));
            bg.0 = BTN_OFF;
            *bc = BorderColor::all(c);
        } else if let Some(r) = toggle_b {
            let active = deck.routes[r.0.index()].active;
            bg.0 = if active { PURPLE_DEEP } else { BTN_OFF };
            *bc = BorderColor::all(if active { GOLD } else { STEEL });
        }
    }
}

fn command_deck_persist(mut deck: ResMut<CommandDeckState>, store: Res<CommandDeckStore>) {
    if deck.dirty && deck.loaded {
        deck.dirty = false;
        let _ = store.save(&deck.to_save());
    }
}

fn command_deck_save_on_exit(
    mut exits: MessageReader<AppExit>,
    deck: Res<CommandDeckState>,
    store: Res<CommandDeckStore>,
) {
    if exits.read().next().is_some() && deck.loaded {
        let _ = store.save(&deck.to_save());
    }
}

fn set_text(t: &mut Text, s: &str) {
    if t.0 != s {
        t.0 = s.to_string();
    }
}

fn show(mut v: Mut<Visibility>, on: bool) {
    v.set_if_neq(if on {
        Visibility::Visible
    } else {
        Visibility::Hidden
    });
}

pub struct GuildCommandDeckPlugin;

impl Plugin for GuildCommandDeckPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CommandDeckState>()
            .init_resource::<CommandDeckStore>()
            .add_systems(Startup, spawn_command_deck_ui)
            .add_systems(
                PreUpdate,
                command_deck_keys.after(bevy::input::InputSystems),
            )
            .add_systems(
                Update,
                (
                    command_deck_load,
                    command_deck_clicks,
                    tick_hud_notice,
                    sync_group_commissioning_ui,
                    sync_command_deck_ui,
                    command_deck_persist,
                )
                    .chain(),
            )
            .add_systems(Last, command_deck_save_on_exit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guild_group::{GuildGroupPlugin, GROUP_KEY};
    use crate::human_inventory::HumanInventory;
    use crate::player_lineage::PlayerLineage;
    use crate::starting_quests::PeoplesId;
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
                GuildGroupPlugin,
                GuildCommandDeckPlugin,
            ))
            .insert_resource(crate::local_settings::LocalSettingsState {
                inner: shared::local_settings::LocalSettings::peace_defaults(),
                dirty: false,
            })
            .init_resource::<PlayerLineage>()
            .init_resource::<StartingQuestState>()
            .init_resource::<HouseLabel>()
            .insert_resource(LaunchDoor::InYard)
            .add_plugins(crate::ui_modal_esc::UiModalEscPlugin)
            .add_message::<bevy::window::WindowCloseRequested>()
            .add_message::<AppExit>();
        app.update();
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

    fn founded_group() -> GroupState {
        let mut g = GroupState::default();
        g.found(PeoplesId::Human, "Sherif", 1_700_000_000);
        g
    }

    fn earn_steps_1_and_2(g: &mut GroupState) {
        for _ in 0..5 {
            assert!(g.deposit());
        }
        assert!(g.treasury >= RESERVE_GOAL);
        assert!(g.set_stance(
            PeerId::CydruidsOfHeartwood,
            DiplomacyStance::Ally,
            1_700_000_100
        ));
        assert!(g.diplomacy_surveyed);
    }

    #[test]
    fn gcd1_locked_by_default_and_cannot_skip_steps() {
        let mut g = founded_group();
        let mut deck = CommandDeckState::default();

        assert!(!deck.is_unlocked());
        assert_eq!(deck.steps_completed(&g), 0);
        assert!(!deck.try_open(&g));
        assert!(!deck.open);
        assert!(deck.hud_notice.contains("Step 1"));

        // Cannot commission before Steps 1 & 2.
        assert!(deck.commission(&mut g, 1_700_000_050).is_err());
        assert!(!deck.is_unlocked());

        // Complete Step 1 only -> still cannot commission.
        for _ in 0..5 {
            assert!(g.deposit());
        }
        assert_eq!(deck.steps_completed(&g), 1);
        assert!(deck.commission(&mut g, 1_700_000_060).is_err());
        assert!(!deck.try_open(&g));
        assert!(deck.hud_notice.contains("Step 2"));

        // Complete Step 2 -> still locked until Step 3 commissioning runs.
        assert!(g.set_stance(
            PeerId::CydruidsOfHeartwood,
            DiplomacyStance::Ally,
            1_700_000_070
        ));
        assert_eq!(deck.steps_completed(&g), 2);
        assert!(!deck.try_open(&g));
        assert!(deck.hud_notice.contains("Step 3"));

        // Complete Step 3 -> unlocks cleanly.
        assert!(deck.commission(&mut g, 1_700_000_080).is_ok());
        assert!(deck.is_unlocked());
        assert_eq!(deck.steps_completed(&g), 3);
        assert!(deck.try_open(&g));
        assert!(deck.open);
    }

    #[test]
    fn gcd1_rank_clearance_and_iconic_officer_welcomes() {
        let mut g = founded_group();
        earn_steps_1_and_2(&mut g);
        let mut deck = CommandDeckState::default();
        assert!(deck.commission(&mut g, 1_700_000_100).is_ok());

        // Leader
        assert_eq!(
            rank_welcome_headline(GroupRank::Leader),
            Some("Welcome back, Commander.")
        );
        assert!(GroupRank::Leader.can_use_command_deck());
        assert!(deck.try_open(&g));
        deck.open = false;

        // Deputy
        g.roster.iter_mut().find(|m| m.you).unwrap().rank = GroupRank::Deputy;
        assert_eq!(
            rank_welcome_headline(GroupRank::Deputy),
            Some("Welcome back, Deputy Commander.")
        );
        assert!(GroupRank::Deputy.can_use_command_deck());
        assert!(deck.try_open(&g));
        deck.open = false;

        // Lieutenant
        g.roster.iter_mut().find(|m| m.you).unwrap().rank = GroupRank::Lieutenant;
        assert_eq!(
            rank_welcome_headline(GroupRank::Lieutenant),
            Some("Lieutenant on deck — logistics grid synced.")
        );
        assert!(GroupRank::Lieutenant.can_use_command_deck());
        assert!(deck.try_open(&g));
        deck.open = false;

        // Member blocked cleanly with respectful notice
        g.roster.iter_mut().find(|m| m.you).unwrap().rank = GroupRank::Member;
        assert_eq!(rank_welcome_headline(GroupRank::Member), None);
        assert!(!GroupRank::Member.can_use_command_deck());
        assert!(!deck.try_open(&g));
        assert!(!deck.open);
        assert_eq!(deck.hud_notice, MEMBER_CLEARANCE_NOTICE);
    }

    #[test]
    fn gcd1_diplomacy_corridor_modifiers_wired_to_group_state() {
        let mut g = founded_group();
        let deck = CommandDeckState::default();

        // Human starts Ally with IEC (Sanctuary Ore Shuttle: base 24, upkeep 4, 1 droid)
        // Gross = 24 * 125 / 100 = 30; Net = 30 - 4 = 26
        assert_eq!(
            deck.route_stance(&g, RouteId::SanctuaryOreShuttle),
            DiplomacyStance::Ally
        );
        assert_eq!(
            deck.routes[RouteId::SanctuaryOreShuttle.index()].gross_yield(DiplomacyStance::Ally),
            30
        );
        assert_eq!(
            deck.routes[RouteId::SanctuaryOreShuttle.index()].net_yield(DiplomacyStance::Ally),
            26
        );

        // Human starts Enemy with Draek Dominion (Threshold Relay Convoy: base 28, upkeep 5, 1 droid)
        // Gross = 28 * 75 / 100 = 21; Net = 21 - 5 = 16
        assert_eq!(
            deck.route_stance(&g, RouteId::ThresholdRelayConvoy),
            DiplomacyStance::Enemy
        );
        assert_eq!(
            deck.routes[RouteId::ThresholdRelayConvoy.index()].gross_yield(DiplomacyStance::Enemy),
            21
        );
        assert_eq!(
            deck.routes[RouteId::ThresholdRelayConvoy.index()].net_yield(DiplomacyStance::Enemy),
            16
        );

        // Flipping Draek Dominion to Neutral immediately lifts the contested penalty.
        assert!(g.set_stance(
            PeerId::DraekDominion,
            DiplomacyStance::Neutral,
            1_700_000_200
        ));
        assert_eq!(
            deck.route_stance(&g, RouteId::ThresholdRelayConvoy),
            DiplomacyStance::Neutral
        );
        assert_eq!(
            deck.routes[RouteId::ThresholdRelayConvoy.index()]
                .net_yield(deck.route_stance(&g, RouteId::ThresholdRelayConvoy)),
            23
        );
    }

    #[test]
    fn gcd1_droids_routes_dispatch_credit_and_newest_first_log() {
        let mut g = founded_group();
        earn_steps_1_and_2(&mut g);
        let mut deck = CommandDeckState::default();
        assert!(deck.commission(&mut g, 1_700_000_100).is_ok());

        let treasury_before = g.treasury;
        // Assign new droid to Crystal Spires Carrier (buys 1 droid for 20 Reserve)
        assert!(deck.assign_droid(&mut g, RouteId::CrystalSpiresCarrier, 1_700_000_110));
        assert_eq!(g.treasury, treasury_before - DROID_DEPLOY_COST);
        assert_eq!(deck.owned_droids, INITIAL_FLEET_DROIDS + 1);
        assert_eq!(deck.routes[RouteId::CrystalSpiresCarrier.index()].droids, 1);

        // Activate Crystal Spires Carrier
        assert!(deck.toggle_route(&g, RouteId::CrystalSpiresCarrier, 1_700_000_120));
        assert!(deck.routes[RouteId::CrystalSpiresCarrier.index()].active);

        // Recall droid returns to idle pool, re-assigning uses idle pool for free
        assert!(deck.unassign_droid(&g, RouteId::CrystalSpiresCarrier, 1_700_000_130));
        assert_eq!(deck.idle_droids(), 1);
        let t_mid = g.treasury;
        assert!(deck.assign_droid(&mut g, RouteId::CrystalSpiresCarrier, 1_700_000_140));
        assert_eq!(g.treasury, t_mid);
        assert_eq!(deck.idle_droids(), 0);

        // Dispatch cycle credits net yield directly to GroupState::treasury
        let expected_net = deck.projected_net_yield(&g);
        assert!(expected_net > 0);
        let net = deck.dispatch_cycle(&mut g, 1_700_000_150).unwrap();
        assert_eq!(net, expected_net);
        assert_eq!(g.treasury, t_mid + expected_net as u32);
        assert_eq!(deck.dispatch_cycles, 1);

        // Operations Log is newest-first
        assert!(deck.ops_log[0].line.contains("Cycle #1"));
        assert!(deck.ops_log.len() >= 5);
        assert!(deck.ops_log[0].at >= deck.ops_log[1].at);
    }

    #[test]
    fn gcd1_persistence_round_trips_through_isolated_file() {
        let mut g = founded_group();
        earn_steps_1_and_2(&mut g);
        let mut deck = CommandDeckState::default();
        assert!(deck.commission(&mut g, 1_700_000_100).is_ok());
        assert!(deck.assign_droid(&mut g, RouteId::SanctuaryOreShuttle, 1_700_000_110));
        assert!(deck.dispatch_cycle(&mut g, 1_700_000_120).is_some());

        let path = std::env::temp_dir().join(format!(
            "powrush_gcd1_test_{}_{}.json",
            std::process::id(),
            now_unix()
        ));
        let store = CommandDeckStore(CommandDeckStoreTarget::File(path.clone()));
        assert!(store.save(&deck.to_save()).is_ok());

        let loaded_save = store.load().expect("saved command deck should load");
        let mut restored = CommandDeckState::default();
        restored.apply_save(&loaded_save);

        assert!(restored.commissioned);
        assert_eq!(restored.owned_droids, deck.owned_droids);
        assert_eq!(restored.routes, deck.routes);
        assert_eq!(restored.dispatch_cycles, 1);
        assert_eq!(restored.ops_log, deck.ops_log);

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn gcd1_default_store_is_disabled_under_cfg_test() {
        assert_eq!(
            CommandDeckStore::default().0,
            CommandDeckStoreTarget::Disabled
        );
    }

    #[test]
    fn gcd1_keybind_backslash_opens_unlocked_closes_group_and_esc_closes() {
        let mut app = harness();

        // Locked initially: pressing Backslash does not open and sets HUD notice.
        tap(&mut app, COMMAND_DECK_KEY);
        assert!(!app.world().resource::<CommandDeckState>().open);
        assert!(!app
            .world()
            .resource::<CommandDeckState>()
            .hud_notice
            .is_empty());

        // Earn Steps 1, 2, 3 and commission.
        {
            let mut g = app.world_mut().resource_mut::<GroupState>().clone();
            earn_steps_1_and_2(&mut g);
            let mut d = app.world_mut().resource_mut::<CommandDeckState>().clone();
            assert!(d.commission(&mut g, 1_700_000_300).is_ok());
            *app.world_mut().resource_mut::<GroupState>() = g;
            *app.world_mut().resource_mut::<CommandDeckState>() = d;
        }
        app.update();

        // Open Group panel first, then press Backslash -> Command Deck opens & closes Group panel.
        tap(&mut app, GROUP_KEY);
        assert!(app.world().resource::<GroupState>().open);
        tap(&mut app, COMMAND_DECK_KEY);
        assert!(app.world().resource::<CommandDeckState>().open);
        assert!(!app.world().resource::<GroupState>().open);

        // Esc closes Command Deck.
        tap(&mut app, KeyCode::Escape);
        assert!(!app.world().resource::<CommandDeckState>().open);
    }

    #[test]
    fn gcd1_canon_copy_guard_rejects_drift_and_roadmap_labels() {
        let mut g = founded_group();
        earn_steps_1_and_2(&mut g);
        let mut deck = CommandDeckState::default();
        assert!(deck.commission(&mut g, 1_700_000_400).is_ok());
        assert!(deck.dispatch_cycle(&mut g, 1_700_000_410).is_some());

        for line in all_copy(&g, &deck) {
            let low = line.to_lowercase();
            for bad in FORBIDDEN_COPY {
                assert!(
                    !low.contains(bad),
                    "forbidden copy {bad:?} found in {line:?}"
                );
            }
        }
    }

    fn collect_rs(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(dir).expect("read dir") {
            let path = entry.expect("dir entry").path();
            if path.is_dir() {
                collect_rs(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(path);
            }
        }
    }

    #[test]
    fn gcd1_backslash_key_has_no_other_reader_in_client_src() {
        let src_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = Vec::new();
        collect_rs(&src_dir, &mut files);
        assert!(
            files.iter().any(|p| p.parent() != Some(src_dir.as_path())),
            "recursive walk should reach client/src subdirectories"
        );
        let mut hits = Vec::new();
        for path in files {
            if path
                .file_name()
                .is_some_and(|n| n != "guild_command_deck.rs")
            {
                let text = std::fs::read_to_string(&path).expect("read source");
                if text.contains("KeyCode::Backslash") {
                    hits.push(path);
                }
            }
        }
        assert!(
            hits.is_empty(),
            "KeyCode::Backslash should have no other reader in client/src, found: {hits:?}"
        );
    }

    #[test]
    fn gcd1_rank_preview_cycles_and_live_rank_reflects_immediately() {
        let mut g = founded_group();
        earn_steps_1_and_2(&mut g);
        let mut deck = CommandDeckState::default();
        assert!(deck.commission(&mut g, 1_700_000_500).is_ok());

        // Live rank by default
        assert_eq!(deck.preview_rank, None);
        assert_eq!(deck.banner_rank(&g), GroupRank::Leader);

        // Changing live rank in GroupState reflects immediately
        g.roster.iter_mut().find(|m| m.you).unwrap().rank = GroupRank::Lieutenant;
        assert_eq!(deck.banner_rank(&g), GroupRank::Lieutenant);
        assert!(deck.preview_button_label(&g).contains("Live (Lieutenant)"));

        // Cycling preview visits Leader -> Deputy -> Lieutenant -> Member -> Live
        deck.cycle_preview_rank();
        assert_eq!(deck.preview_rank, Some(GroupRank::Leader));
        deck.cycle_preview_rank();
        assert_eq!(deck.preview_rank, Some(GroupRank::Deputy));
        deck.cycle_preview_rank();
        assert_eq!(deck.preview_rank, Some(GroupRank::Lieutenant));
        deck.cycle_preview_rank();
        assert_eq!(deck.preview_rank, Some(GroupRank::Member));
        deck.cycle_preview_rank();
        assert_eq!(deck.preview_rank, None);
    }

    #[test]
    fn gcd1_badge_click_and_key_answer_same_guards() {
        let mut app = harness();
        {
            let mut g = app.world_mut().resource_mut::<GroupState>().clone();
            earn_steps_1_and_2(&mut g);
            let mut d = app.world_mut().resource_mut::<CommandDeckState>().clone();
            assert!(d.commission(&mut g, 1_700_000_510).is_ok());
            *app.world_mut().resource_mut::<GroupState>() = g;
            *app.world_mut().resource_mut::<CommandDeckState>() = d;
        }
        app.update();

        // Inventory open blocks opening Command Deck via key and badge click
        app.world_mut().insert_resource(HumanInventory {
            open: true,
            ..Default::default()
        });
        app.update();
        // UI-MODAL-ESC-1: the Command Deck key over Inventory opens the deck and
        // closes Inventory, so the two never stack.
        tap(&mut app, COMMAND_DECK_KEY);
        assert!(app.world().resource::<CommandDeckState>().open);
        assert!(!app.world().resource::<HumanInventory>().open);
        tap(&mut app, COMMAND_DECK_KEY);
        assert!(!app.world().resource::<CommandDeckState>().open);
        app.world_mut().resource_mut::<HumanInventory>().open = true;
        app.update();

        let badge = app
            .world_mut()
            .query_filtered::<Entity, With<CommandDeckBadge>>()
            .single(app.world())
            .expect("command deck badge");
        app.world_mut().entity_mut(badge).insert(Pressed);
        app.update();
        assert!(app.world().resource::<CommandDeckState>().open);
        assert!(!app.world().resource::<HumanInventory>().open);
        app.world_mut().entity_mut(badge).remove::<Pressed>();

        // Closing the deck lets the badge click open it again.
        app.world_mut().resource_mut::<CommandDeckState>().open = false;
        app.update();
        app.world_mut().entity_mut(badge).insert(Pressed);
        app.update();
        assert!(app.world().resource::<CommandDeckState>().open);
    }

    #[test]
    fn gcd1_group_panel_commission_and_open_button_flow() {
        let mut app = harness();
        // Open Group panel
        tap(&mut app, GROUP_KEY);
        assert!(app.world().resource::<GroupState>().open);

        // Earn Steps 1 & 2
        {
            let mut g = app.world_mut().resource_mut::<GroupState>();
            earn_steps_1_and_2(&mut g);
        }
        app.update();

        let action_btn = app
            .world_mut()
            .query_filtered::<Entity, With<CommandDeckActionBtn>>()
            .single(app.world())
            .expect("commission action btn");

        // First click commissions Step 3
        app.world_mut().entity_mut(action_btn).insert(Pressed);
        app.update();
        assert!(app.world().resource::<CommandDeckState>().commissioned);
        app.world_mut().entity_mut(action_btn).remove::<Pressed>();
        app.update();

        // Second click opens Command Deck and closes Group panel
        app.world_mut().entity_mut(action_btn).insert(Pressed);
        app.update();
        assert!(app.world().resource::<CommandDeckState>().open);
        assert!(!app.world().resource::<GroupState>().open);
    }

    #[test]
    fn gcd1_space_key_dispatches_cycle_and_credits_treasury() {
        let mut app = harness();
        {
            let mut g = app.world_mut().resource_mut::<GroupState>().clone();
            earn_steps_1_and_2(&mut g);
            let mut d = app.world_mut().resource_mut::<CommandDeckState>().clone();
            assert!(d.commission(&mut g, 1_700_000_520).is_ok());
            *app.world_mut().resource_mut::<GroupState>() = g;
            *app.world_mut().resource_mut::<CommandDeckState>() = d;
        }
        app.update();

        tap(&mut app, COMMAND_DECK_KEY);
        assert!(app.world().resource::<CommandDeckState>().open);
        let before = app.world().resource::<GroupState>().treasury;

        tap(&mut app, KeyCode::Space);
        let after = app.world().resource::<GroupState>().treasury;
        assert!(after > before);
        assert_eq!(
            app.world().resource::<CommandDeckState>().dispatch_cycles,
            1
        );
    }

    #[test]
    fn gcd1_all_five_canon_nodes_four_routes_and_panel_fits_1280x800() {
        assert_eq!(SupplyNodeId::ALL.len(), 5);
        assert_eq!(RouteId::ALL.len(), 4);
        let (w, h) = (DECK_W, DECK_H);
        assert!(w <= 1280.0 - 40.0);
        assert!(h <= 800.0 - 40.0);
        assert_eq!(corridor_modifier_pct(DiplomacyStance::Ally), 25);
        assert_eq!(corridor_modifier_pct(DiplomacyStance::Neutral), 0);
        assert_eq!(corridor_modifier_pct(DiplomacyStance::Enemy), -25);
    }

    #[test]
    fn gcd1_member_cannot_commission_or_dispatch() {
        let mut g = founded_group();
        earn_steps_1_and_2(&mut g);
        g.roster.iter_mut().find(|m| m.you).unwrap().rank = GroupRank::Member;
        let mut deck = CommandDeckState::default();
        assert!(deck.commission(&mut g, 1_700_000_530).is_err());
        assert!(!deck.commissioned);

        // Even if commissioned by an officer earlier, Member cannot dispatch or toggle routes
        deck.commissioned = true;
        assert!(!deck.toggle_route(&g, RouteId::SanctuaryOreShuttle, 1_700_000_531));
        assert!(!deck.assign_droid(&mut g, RouteId::SanctuaryOreShuttle, 1_700_000_532));
        assert!(deck.dispatch_cycle(&mut g, 1_700_000_533).is_none());
    }

    #[test]
    fn gcd1_crystal_spires_is_canon_quellorian_node_not_prism_choir() {
        assert_eq!(SupplyNodeId::CrystalSpires.name(), "Crystal Spires");
        assert_eq!(
            SupplyNodeId::CrystalSpires.faction_label(),
            "Quellorian Alliance"
        );
        assert_eq!(
            SupplyNodeId::CrystalSpires.peer(),
            PeerId::QuellorianAlliance
        );
        assert_eq!(
            SupplyNodeId::SanctuaryPrime.peer(),
            PeerId::IndependentEarthCoalition
        );
        assert_eq!(
            RouteId::CrystalSpiresCarrier.name(),
            "Crystal Spires Carrier"
        );
        assert_eq!(
            RouteId::CrystalSpiresCarrier.endpoints_label(),
            "Crystal Spires -> Sanctuary Prime"
        );
        for node in SupplyNodeId::ALL {
            assert!(!node.name().to_lowercase().contains("crystalline"));
            assert_ne!(node.faction_label(), "Prism Choir");
        }
    }

    #[test]
    fn gcd1_own_group_home_nodes_resolve_as_allied_home_corridor() {
        use crate::starting_quests::PeoplesId;
        let deck = CommandDeckState::default();
        let cases: [(PeoplesId, &[SupplyNodeId]); 5] = [
            (PeoplesId::Human, &[SupplyNodeId::SanctuaryPrime]),
            (PeoplesId::Ambrosian, &[SupplyNodeId::SanctuaryPrime]),
            (PeoplesId::Cydruid, &[SupplyNodeId::VerdantHeartwood]),
            (
                PeoplesId::Quellorian,
                &[SupplyNodeId::TheThreshold, SupplyNodeId::CrystalSpires],
            ),
            (PeoplesId::Draek, &[SupplyNodeId::AbyssalDepths]),
        ];
        for (people, homes) in cases {
            let mut g = GroupState::default();
            g.found(people, "You", 1_700_000_000);
            for node in SupplyNodeId::ALL {
                let home = homes.contains(&node);
                assert_eq!(is_home_node(people, node), home, "{people:?} {node:?}");
                if home {
                    assert_eq!(deck.node_stance(&g, node), DiplomacyStance::Ally);
                    assert_eq!(corridor_modifier_pct(deck.node_stance(&g, node)), 25);
                } else {
                    assert_eq!(deck.node_stance(&g, node), g.stance(node.peer()));
                }
            }
            for route in RouteId::ALL {
                let home = homes.contains(&route.corridor_node());
                assert_eq!(deck.route_is_home(&g, route), home);
                if home {
                    assert_eq!(deck.route_stance(&g, route), DiplomacyStance::Ally);
                }
            }
        }
        // Human start keeps live diplomacy for other nodes.
        let g = founded_group();
        assert_eq!(
            deck.node_stance(&g, SupplyNodeId::VerdantHeartwood),
            DiplomacyStance::Neutral
        );
        assert_eq!(
            deck.node_stance(&g, SupplyNodeId::AbyssalDepths),
            DiplomacyStance::Enemy
        );
    }

    #[test]
    fn gcd1_rank_view_preview_never_changes_live_permissions() {
        let mut g = founded_group();
        earn_steps_1_and_2(&mut g);
        let mut deck = CommandDeckState::default();
        assert!(deck.commission(&mut g, 1_700_000_600).is_ok());
        assert!(deck.try_open(&g));

        // Officer previewing Member keeps officer permissions.
        for _ in 0..4 {
            deck.cycle_preview_rank();
        }
        assert_eq!(deck.preview_rank, Some(GroupRank::Member));
        assert_eq!(deck.banner_rank(&g), GroupRank::Member);
        assert!(deck.toggle_route(&g, RouteId::CrystalSpiresCarrier, 1_700_000_601));
        assert!(deck.dispatch_cycle(&mut g, 1_700_000_602).is_some());

        // A real Member previewing Leader still has no clearance.
        g.roster.iter_mut().find(|m| m.you).unwrap().rank = GroupRank::Member;
        deck.preview_rank = Some(GroupRank::Leader);
        assert!(!deck.try_open(&g));
        assert!(!deck.toggle_route(&g, RouteId::CrystalSpiresCarrier, 1_700_000_603));
        assert!(!deck.assign_droid(&mut g, RouteId::CrystalSpiresCarrier, 1_700_000_604));
        assert!(!deck.unassign_droid(&g, RouteId::SanctuaryOreShuttle, 1_700_000_605));
        assert!(deck.dispatch_cycle(&mut g, 1_700_000_606).is_none());
    }

    #[test]
    fn gcd1_rank_view_resets_to_live_when_deck_closes() {
        let mut app = harness();
        {
            let mut g = app.world_mut().resource_mut::<GroupState>().clone();
            earn_steps_1_and_2(&mut g);
            let mut d = app.world_mut().resource_mut::<CommandDeckState>().clone();
            assert!(d.commission(&mut g, 1_700_000_610).is_ok());
            *app.world_mut().resource_mut::<GroupState>() = g;
            *app.world_mut().resource_mut::<CommandDeckState>() = d;
        }
        app.update();
        tap(&mut app, COMMAND_DECK_KEY);
        assert!(app.world().resource::<CommandDeckState>().open);
        app.world_mut()
            .resource_mut::<CommandDeckState>()
            .cycle_preview_rank();
        app.update();
        assert_eq!(
            app.world().resource::<CommandDeckState>().preview_rank,
            Some(GroupRank::Leader)
        );
        tap(&mut app, KeyCode::Escape);
        assert!(!app.world().resource::<CommandDeckState>().open);
        app.update();
        assert_eq!(
            app.world().resource::<CommandDeckState>().preview_rank,
            None
        );

        // Opening Group closes the deck and also resets the preview.
        tap(&mut app, COMMAND_DECK_KEY);
        app.world_mut()
            .resource_mut::<CommandDeckState>()
            .preview_rank = Some(GroupRank::Deputy);
        tap(&mut app, GROUP_KEY);
        app.update();
        assert!(!app.world().resource::<CommandDeckState>().open);
        assert_eq!(
            app.world().resource::<CommandDeckState>().preview_rank,
            None
        );
    }

    #[test]
    fn gcd1_close_and_reopen_after_rank_view_preview_uses_live_rank() {
        // (a) Leader previews Member, closes, and reopens cleanly on the live rank.
        let mut app = harness();
        {
            let mut g = app.world_mut().resource_mut::<GroupState>().clone();
            earn_steps_1_and_2(&mut g);
            let mut d = app.world_mut().resource_mut::<CommandDeckState>().clone();
            assert!(d.commission(&mut g, 1_700_000_620).is_ok());
            *app.world_mut().resource_mut::<GroupState>() = g;
            *app.world_mut().resource_mut::<CommandDeckState>() = d;
        }
        app.update();
        tap(&mut app, COMMAND_DECK_KEY);
        assert!(app.world().resource::<CommandDeckState>().open);
        for _ in 0..4 {
            app.world_mut()
                .resource_mut::<CommandDeckState>()
                .cycle_preview_rank();
        }
        app.update();
        assert_eq!(
            app.world().resource::<CommandDeckState>().preview_rank,
            Some(GroupRank::Member)
        );
        tap(&mut app, KeyCode::Escape);
        assert!(!app.world().resource::<CommandDeckState>().open);
        app.update();
        assert_eq!(
            app.world().resource::<CommandDeckState>().preview_rank,
            None
        );
        tap(&mut app, COMMAND_DECK_KEY);
        {
            let d = app.world().resource::<CommandDeckState>();
            let g = app.world().resource::<GroupState>();
            assert!(d.open, "Leader must reopen after a Member preview");
            assert_eq!(d.preview_rank, None);
            assert_eq!(d.banner_rank(g), GroupRank::Leader);
            assert!(d.hud_notice.is_empty());
        }
        // Same Leader, reopened, can still run officer actions after previewing Member.
        {
            let mut d = app.world_mut().resource_mut::<CommandDeckState>().clone();
            let mut g = app.world_mut().resource_mut::<GroupState>().clone();
            d.preview_rank = Some(GroupRank::Member);
            assert!(d.toggle_route(&g, RouteId::CrystalSpiresCarrier, 1_700_000_621));
            assert!(d.dispatch_cycle(&mut g, 1_700_000_622).is_some());
        }

        // (b) A real Member with a Leader preview stays locked out and cannot
        // run officer actions, before and after close-and-reopen attempts.
        let mut g = founded_group();
        earn_steps_1_and_2(&mut g);
        let mut deck = CommandDeckState::default();
        assert!(deck.commission(&mut g, 1_700_000_630).is_ok());
        g.roster.iter_mut().find(|m| m.you).unwrap().rank = GroupRank::Member;
        deck.preview_rank = Some(GroupRank::Leader);
        assert!(!deck.try_open(&g));
        assert!(!deck.open);
        assert_eq!(deck.hud_notice, MEMBER_CLEARANCE_NOTICE);
        deck.open = false;
        deck.preview_rank = Some(GroupRank::Leader);
        assert!(!deck.try_open(&g));
        assert!(!deck.open);
        deck.preview_rank = Some(GroupRank::Leader);
        assert!(!deck.toggle_route(&g, RouteId::CrystalSpiresCarrier, 1_700_000_631));
        assert!(!deck.assign_droid(&mut g, RouteId::CrystalSpiresCarrier, 1_700_000_632));
        assert!(!deck.unassign_droid(&g, RouteId::SanctuaryOreShuttle, 1_700_000_633));
        assert!(deck.dispatch_cycle(&mut g, 1_700_000_634).is_none());
        assert!(deck.commissioned);
    }

    #[test]
    fn gcd1_unknown_route_ids_in_save_are_skipped_not_relocked() {
        let raw = r#"{
          "v": 1,
          "commissioned": true,
          "owned_droids": 4,
          "routes": [
            {"id": "sanctuary_ore_shuttle", "active": false, "droids": 2},
            {"id": "some_future_route", "active": true, "droids": 1},
            {"id": "spire_crystal_carrier", "active": true, "droids": 1},
            42,
            {"id": "crystal_spires_carrier", "active": true, "droids": 1}
          ],
          "dispatch_cycles": 3,
          "ops_log": []
        }"#;
        let saved: CommandDeckSave = serde_json::from_str(raw).expect("save parses");
        let mut deck = CommandDeckState::default();
        deck.apply_save(&saved);
        assert!(
            deck.commissioned,
            "unknown route id must not re-lock the deck"
        );
        assert_eq!(deck.owned_droids, 4);
        assert_eq!(deck.dispatch_cycles, 3);
        let shuttle = deck.routes[RouteId::SanctuaryOreShuttle.index()];
        assert!(!shuttle.active);
        assert_eq!(shuttle.droids, 2);
        let carrier = deck.routes[RouteId::CrystalSpiresCarrier.index()];
        assert!(carrier.active);
        assert_eq!(carrier.droids, 1);
        // Round trip writes only known route ids.
        let out = serde_json::to_string(&deck.to_save()).unwrap();
        assert!(out.contains("crystal_spires_carrier"));
        assert!(!out.contains("some_future_route"));
    }
}
