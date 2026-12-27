//! ENDGAME-LOOP-1 — Weekly Guild War strongholds & Instanced Expeditions panel.
//!
//! `=` (`KeyCode::Equal`) opens and closes the War & Endgame panel. Equal has no
//! other keyboard reader in `client/src/**`, yields if a listed Keybinds action
//! claims it, and respects the same modal and HUD guards as the Group and Command
//! Deck panels (including `HumanInventory.open`).
//!
//! Hybrid World Architecture:
//! - Tab 1 (**Weekly Guild War**): Conquer Online-style shared war strongholds
//!   grounded in Powrush canon (`Stavehold Gate` at Sanctuary Prime,
//!   `Threshold Relay Shelf` at The Threshold, `Crystal Spires Citadel` at
//!   Crystal Spires), live diplomatic stances from `GroupState`, non-duplicating
//!   weekly standings, Rally Assault / Fortify Pillar actions, Officer Priority
//!   War Orders (live `GroupState::your_rank()`), and Sovereign Territory
//!   Stipends credited straight into `GroupState::treasury`.
//! - Tab 2 (**Instanced Expeditions**): World of Warcraft-style private group
//!   instances against canon foes (`Prowler`, `Heartwood Prowler`,
//!   `Threshold Sentry`), weekly clear tracking (`0/1 Weekly Clear` -> `Cleared`
//!   plus repeatable Practice Runs), Reserve credited into `GroupState::treasury`,
//!   and tracked Temper Shard / Salvage Crate rewards.
//! - Both tabs share a newest-first **War & Expedition Chronicle** persisted in
//!   `powrush_endgame_loop.json` (`EndgameStore::Disabled` under `#[cfg(test)]`).

use bevy::prelude::*;
use bevy::ui::Pressed;
use serde::{Deserialize, Serialize};

use crate::codex_bestiary::CodexState;
use crate::guild_command_deck::CommandDeckState;
use crate::guild_group::{stamp, DiplomacyStance, GroupRank, GroupState, PeerId, PEER_SLOTS};
use crate::keybind_remap::KeybindPanel;
use crate::map_minimap::MapState;
use crate::racial_starters::RacialIntroState;
use crate::starting_quests::StartingQuestState;
use crate::title_screen::{HouseLabel, LaunchDoor};
use crate::ui_above_world::LIVED_UI_Z_LEDGER;
use crate::ui_kit;

// --- Regal palette (matches guild_group.rs & guild_command_deck.rs) ------------------------------

const PANEL_BG: Color = Color::srgb(0.045, 0.035, 0.090);
const INSET_BG: Color = Color::srgb(0.075, 0.055, 0.140);
const ROW_BG: Color = Color::srgb(0.095, 0.070, 0.175);
const ROW_SEL: Color = Color::srgb(0.170, 0.115, 0.300);
const GOLD: Color = Color::srgb(0.86, 0.70, 0.32);
const GOLD_SOFT: Color = Color::srgb(0.95, 0.84, 0.54);
const PURPLE: Color = Color::srgb(0.55, 0.36, 0.86);
const PURPLE_DEEP: Color = Color::srgb(0.26, 0.12, 0.46);
const PURPLE_BTN: Color = Color::srgb(0.22, 0.10, 0.36);
const BTN_OFF: Color = Color::srgb(0.12, 0.10, 0.20);
const TEXT_MAIN: Color = Color::srgb(0.95, 0.93, 0.99);
const TEXT_DIM: Color = Color::srgb(0.74, 0.70, 0.86);
const ALLY: Color = Color::srgb(0.26, 0.78, 0.56);
const ALLY_BG: Color = Color::srgb(0.07, 0.22, 0.16);
const ENEMY: Color = Color::srgb(0.88, 0.34, 0.38);
const ENEMY_BG: Color = Color::srgb(0.26, 0.08, 0.10);
const STEEL: Color = Color::srgb(0.48, 0.56, 0.72);
const BAR_BG: Color = Color::srgb(0.11, 0.09, 0.19);
const SCRIM: Color = Color::srgba(0.01, 0.01, 0.03, 0.58);

/// Hotkey that opens and closes the War & Endgame panel. Zero other readers in client/src.
pub const ENDGAME_KEY: KeyCode = KeyCode::Equal;
/// Save file inside the user dir.
pub const ENDGAME_FILE: &str = "powrush_endgame_loop.json";
/// Save schema version.
pub const ENDGAME_V: u16 = 1;
/// Panel title.
pub const PANEL_TITLE: &str = "War & Endgame";
/// HUD badge text.
pub const BADGE_TEXT: &str = "[=] War & Endgame";
/// Hybrid World subtitle shown beneath the header.
pub const HYBRID_BANNER: &str =
    "Hybrid World: Shared Weekly Guild War Strongholds  |  Private Group Instanced Expeditions";
/// Max entries kept in the War & Expedition Chronicle.
pub const CHRONICLE_CAP: usize = 24;
/// Visible rows in the Chronicle box.
pub const VISIBLE_CHRONICLE_LINES: usize = 5;
/// Standings rows: your own group + 4 non-self canon peers.
pub const STANDING_SLOTS: usize = 1 + PEER_SLOTS;
/// Panel dimensions tuned for 1280x800 with zero overflow or orphan wraps.
pub const PANEL_W: f32 = 980.0;
pub const PANEL_H: f32 = 600.0;

// --- War & Expedition rules ----------------------------------------------------------------------

/// Integrity restored by a single Fortify Pillar action.
pub const FORTIFY_REPAIR: u8 = 20;
/// Integrity assigned to a newly captured stronghold.
pub const CAPTURED_INTEGRITY: u8 = 60;
/// War Points earned per Rally Assault.
pub const ASSAULT_POINTS: u32 = 35;
/// Bonus War Points earned when capturing a stronghold.
pub const CAPTURE_BONUS_POINTS: u32 = 100;
/// War Points earned per Fortify Pillar.
pub const FORTIFY_POINTS: u32 = 20;
/// Garrison Reserve stipend when fortifying a stronghold held by your own group.
pub const FORTIFY_OWN_STIPEND: u32 = 15;
/// Allied Defense Reserve stipend when fortifying an Allied stronghold.
pub const FORTIFY_ALLY_STIPEND: u32 = 10;
/// Practice-run Reserve stipend when repeating a cleared weekly expedition.
pub const PRACTICE_RUN_RESERVE: u32 = 15;

// --- Tabs ----------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum EndgameTab {
    #[default]
    GuildWar,
    Expeditions,
}

impl EndgameTab {
    pub const ALL: [Self; 2] = [Self::GuildWar, Self::Expeditions];

    pub const fn label(self) -> &'static str {
        match self {
            Self::GuildWar => "Weekly Guild War",
            Self::Expeditions => "Instanced Expeditions",
        }
    }

    pub const fn next(self) -> Self {
        match self {
            Self::GuildWar => Self::Expeditions,
            Self::Expeditions => Self::GuildWar,
        }
    }
}

// --- Strongholds (Shared Weekly Guild War Zones) -------------------------------------------------

/// Three canon shared Guild War strongholds contested by all groups together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StrongholdId {
    StaveholdGate,
    ThresholdRelayShelf,
    CrystalSpiresCitadel,
}

impl StrongholdId {
    pub const ALL: [Self; 3] = [
        Self::StaveholdGate,
        Self::ThresholdRelayShelf,
        Self::CrystalSpiresCitadel,
    ];

    pub const fn index(self) -> usize {
        match self {
            Self::StaveholdGate => 0,
            Self::ThresholdRelayShelf => 1,
            Self::CrystalSpiresCitadel => 2,
        }
    }

    pub const fn id_str(self) -> &'static str {
        match self {
            Self::StaveholdGate => "stavehold_gate",
            Self::ThresholdRelayShelf => "threshold_relay_shelf",
            Self::CrystalSpiresCitadel => "crystal_spires_citadel",
        }
    }

    pub fn from_id_str(s: &str) -> Option<Self> {
        match s {
            "stavehold_gate" => Some(Self::StaveholdGate),
            "threshold_relay_shelf" => Some(Self::ThresholdRelayShelf),
            "crystal_spires_citadel" => Some(Self::CrystalSpiresCitadel),
            _ => None,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::StaveholdGate => "Stavehold Gate",
            Self::ThresholdRelayShelf => "Threshold Relay Shelf",
            Self::CrystalSpiresCitadel => "Crystal Spires Citadel",
        }
    }

    pub const fn place(self) -> &'static str {
        match self {
            Self::StaveholdGate => "Sanctuary Prime",
            Self::ThresholdRelayShelf => "The Threshold",
            Self::CrystalSpiresCitadel => "Crystal Spires",
        }
    }

    pub const fn structure_label(self) -> &'static str {
        match self {
            Self::StaveholdGate => "Gate",
            Self::ThresholdRelayShelf | Self::CrystalSpiresCitadel => "Pillar",
        }
    }

    pub const fn stipend_reserve(self) -> u32 {
        match self {
            Self::StaveholdGate => 40,
            Self::ThresholdRelayShelf => 50,
            Self::CrystalSpiresCitadel => 60,
        }
    }

    pub const fn default_holder(self) -> PeerId {
        match self {
            Self::StaveholdGate => PeerId::IndependentEarthCoalition,
            Self::ThresholdRelayShelf => PeerId::QuellorianAlliance,
            Self::CrystalSpiresCitadel => PeerId::DraekDominion,
        }
    }

    pub const fn summary(self) -> &'static str {
        match self {
            Self::StaveholdGate => {
                "Shared valley gatehouse overlooking Coalition Reach. Holding it funds Sanctuary supply."
            }
            Self::ThresholdRelayShelf => {
                "Mountain relay shelf between Verdant Heartwood and TAUN. Controls high-ground logistics."
            }
            Self::CrystalSpiresCitadel => {
                "Contested highland bastion in the Crystal Spires. Highest Sovereign Reserve stipend."
            }
        }
    }
}

/// Who currently holds a Guild War stronghold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sovereign {
    YourGroup,
    Peer(PeerId),
}

impl Sovereign {
    pub fn id_str(self) -> &'static str {
        match self {
            Self::YourGroup => "your_group",
            Self::Peer(PeerId::IndependentEarthCoalition) => "independent_earth_coalition",
            Self::Peer(PeerId::CydruidsOfHeartwood) => "cydruids_of_heartwood",
            Self::Peer(PeerId::QuellorianAlliance) => "quellorian_alliance",
            Self::Peer(PeerId::DraekDominion) => "draek_dominion",
            Self::Peer(PeerId::PrismChoir) => "prism_choir",
        }
    }

    pub fn from_id_str(s: &str) -> Option<Self> {
        match s {
            "your_group" => Some(Self::YourGroup),
            "independent_earth_coalition" => Some(Self::Peer(PeerId::IndependentEarthCoalition)),
            "cydruids_of_heartwood" => Some(Self::Peer(PeerId::CydruidsOfHeartwood)),
            "quellorian_alliance" => Some(Self::Peer(PeerId::QuellorianAlliance)),
            "draek_dominion" => Some(Self::Peer(PeerId::DraekDominion)),
            "prism_choir" => Some(Self::Peer(PeerId::PrismChoir)),
            _ => None,
        }
    }
}

/// Live state of one Guild War stronghold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StrongholdState {
    pub id: StrongholdId,
    pub holder: Sovereign,
    /// Gate/Pillar integrity in 0..=100.
    pub integrity: u8,
}

impl StrongholdState {
    pub fn default_for(id: StrongholdId) -> Self {
        Self {
            id,
            holder: Sovereign::Peer(id.default_holder()),
            integrity: 100,
        }
    }
}

/// Diplomatic relation of a stronghold's effective holder to the player's group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WarRelation {
    YourGroup,
    Ally,
    Neutral,
    Enemy,
}

impl WarRelation {
    pub const fn label(self) -> &'static str {
        match self {
            Self::YourGroup => "Your Group",
            Self::Ally => "Ally",
            Self::Neutral => "Neutral",
            Self::Enemy => "Enemy",
        }
    }

    pub const fn short_tag(self) -> &'static str {
        match self {
            Self::YourGroup => "You",
            Self::Ally => "Ally",
            Self::Neutral => "Neutral",
            Self::Enemy => "Enemy",
        }
    }

    pub const fn colors(self) -> (Color, Color, Color) {
        match self {
            Self::YourGroup => (PURPLE_DEEP, GOLD, GOLD_SOFT),
            Self::Ally => (ALLY_BG, ALLY, ALLY),
            Self::Neutral => (BTN_OFF, STEEL, TEXT_MAIN),
            Self::Enemy => (ENEMY_BG, ENEMY, ENEMY),
        }
    }
}

/// One row on the Weekly War Standings leaderboard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandingRow {
    pub sovereign: Sovereign,
    pub name: String,
    pub relation: WarRelation,
    pub strongholds_held: u8,
    pub points: u32,
}

// --- Instanced Expeditions (Private Group Instances) ---------------------------------------------

/// Three strictly canon private party/guild instanced encounters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExpeditionId {
    StaveholdPackHunt,
    HeartwoodCanopyBreach,
    ThresholdSentryVault,
}

impl ExpeditionId {
    pub const ALL: [Self; 3] = [
        Self::StaveholdPackHunt,
        Self::HeartwoodCanopyBreach,
        Self::ThresholdSentryVault,
    ];

    pub const fn index(self) -> usize {
        match self {
            Self::StaveholdPackHunt => 0,
            Self::HeartwoodCanopyBreach => 1,
            Self::ThresholdSentryVault => 2,
        }
    }

    pub const fn id_str(self) -> &'static str {
        match self {
            Self::StaveholdPackHunt => "stavehold_pack_hunt",
            Self::HeartwoodCanopyBreach => "heartwood_canopy_breach",
            Self::ThresholdSentryVault => "threshold_sentry_vault",
        }
    }

    pub fn from_id_str(s: &str) -> Option<Self> {
        match s {
            "stavehold_pack_hunt" => Some(Self::StaveholdPackHunt),
            "heartwood_canopy_breach" => Some(Self::HeartwoodCanopyBreach),
            "threshold_sentry_vault" => Some(Self::ThresholdSentryVault),
            _ => None,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::StaveholdPackHunt => "Stavehold Pack Hunt",
            Self::HeartwoodCanopyBreach => "Heartwood Canopy Breach",
            Self::ThresholdSentryVault => "Threshold Sentry Vault",
        }
    }

    pub const fn tier_label(self) -> &'static str {
        match self {
            Self::StaveholdPackHunt => "Tier I  |  Lv 1-3",
            Self::HeartwoodCanopyBreach => "Tier II  |  Lv 3-5",
            Self::ThresholdSentryVault => "Tier III  |  Lv 5-8",
        }
    }

    pub const fn place(self) -> &'static str {
        match self {
            Self::StaveholdPackHunt => "Sanctuary Prime",
            Self::HeartwoodCanopyBreach => "Verdant Heartwood",
            Self::ThresholdSentryVault => "The Threshold",
        }
    }

    pub const fn boss_name(self) -> &'static str {
        match self {
            Self::StaveholdPackHunt => "Alpha Prowler Pack",
            Self::HeartwoodCanopyBreach => "Elder Heartwood Prowler",
            Self::ThresholdSentryVault => "Threshold Sentry Command Unit",
        }
    }

    pub const fn encounter_brief(self) -> &'static str {
        match self {
            Self::StaveholdPackHunt => {
                "Private Group Instance beyond the Stavehold gate. Track and break the Prowler pack before it raids Coalition Reach."
            }
            Self::HeartwoodCanopyBreach => {
                "Private Group Instance beneath the Heartwood canopy. Hold formation against Heartwood Prowler lunges and secure the grove."
            }
            Self::ThresholdSentryVault => {
                "Private Group Instance on the Threshold shelf. Close through ranged Threshold Sentry fire and dismantle the command unit."
            }
        }
    }

    pub const fn reserve_reward(self) -> u32 {
        match self {
            Self::StaveholdPackHunt => 45,
            Self::HeartwoodCanopyBreach => 70,
            Self::ThresholdSentryVault => 100,
        }
    }

    pub const fn temper_shards(self) -> u32 {
        match self {
            Self::StaveholdPackHunt => 1,
            Self::HeartwoodCanopyBreach => 2,
            Self::ThresholdSentryVault => 3,
        }
    }

    pub const fn salvage_crates(self) -> u32 {
        match self {
            Self::StaveholdPackHunt => 1,
            Self::HeartwoodCanopyBreach => 1,
            Self::ThresholdSentryVault => 2,
        }
    }

    pub fn phase_report(self, group_name: &str) -> String {
        match self {
            Self::StaveholdPackHunt => format!(
                "{group_name} cleared the Reach perimeter, broke the Prowler flank, and felled the Alpha Prowler Pack."
            ),
            Self::HeartwoodCanopyBreach => format!(
                "{group_name} pushed through the Heartwood canopy, parried the lunges, and downed the Elder Heartwood Prowler."
            ),
            Self::ThresholdSentryVault => format!(
                "{group_name} sheltered through Sentry volleys, closed the shelf, and dismantled the Threshold Sentry Command Unit."
            ),
        }
    }
}

/// Live progress of one private group expedition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExpeditionProgress {
    pub id: ExpeditionId,
    pub weekly_cleared: bool,
    pub total_clears: u32,
}

impl ExpeditionProgress {
    pub fn default_for(id: ExpeditionId) -> Self {
        Self {
            id,
            weekly_cleared: false,
            total_clears: 0,
        }
    }
}

// --- Chronicle -----------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChronicleEntry {
    pub at: u64,
    pub line: String,
}

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Baseline weekly war points for canon peer groups so standings feel alive.
pub const fn baseline_peer_points(peer: PeerId) -> u32 {
    match peer {
        PeerId::IndependentEarthCoalition => 140,
        PeerId::QuellorianAlliance => 125,
        PeerId::DraekDominion => 110,
        PeerId::CydruidsOfHeartwood => 95,
        PeerId::PrismChoir => 80,
    }
}

/// Whether `rank` may issue Officer War Orders (Priority War Target).
pub const fn can_issue_war_orders(rank: GroupRank) -> bool {
    matches!(
        rank,
        GroupRank::Leader | GroupRank::Deputy | GroupRank::Lieutenant
    )
}

// --- Persistence ---------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StrongholdSave {
    pub id: String,
    pub holder: String,
    pub integrity: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExpeditionSave {
    pub id: String,
    pub weekly_cleared: bool,
    pub total_clears: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EndgameSave {
    pub v: u16,
    #[serde(default)]
    pub your_war_points: u32,
    #[serde(default)]
    pub peer_war_points: [u32; 5],
    #[serde(default)]
    pub stronghold_captures: u32,
    #[serde(default)]
    pub priority_target: Option<String>,
    #[serde(default)]
    pub strongholds: Vec<StrongholdSave>,
    #[serde(default)]
    pub expeditions: Vec<ExpeditionSave>,
    #[serde(default)]
    pub temper_shards: u32,
    #[serde(default)]
    pub salvage_crates: u32,
    #[serde(default)]
    pub reserve_earned: u32,
    #[serde(default)]
    pub chronicle: Vec<ChronicleEntry>,
}

// --- Live State ----------------------------------------------------------------------------------

#[derive(Resource, Debug, Clone, PartialEq)]
pub struct EndgameState {
    pub open: bool,
    pub tab: EndgameTab,
    pub stronghold_sel: usize,
    pub expedition_sel: usize,
    pub strongholds: [StrongholdState; 3],
    pub expeditions: [ExpeditionProgress; 3],
    pub priority_target: Option<StrongholdId>,
    pub your_war_points: u32,
    pub peer_war_points: [u32; 5],
    pub stronghold_captures: u32,
    pub temper_shards: u32,
    pub salvage_crates: u32,
    pub reserve_earned: u32,
    pub last_expedition_report: String,
    /// Newest first.
    pub chronicle: Vec<ChronicleEntry>,
    pub notice: String,
    pub loaded: bool,
    pub dirty: bool,
    pub close_request: bool,
}

impl Default for EndgameState {
    fn default() -> Self {
        Self {
            open: false,
            tab: EndgameTab::GuildWar,
            stronghold_sel: 0,
            expedition_sel: 0,
            strongholds: StrongholdId::ALL.map(StrongholdState::default_for),
            expeditions: ExpeditionId::ALL.map(ExpeditionProgress::default_for),
            priority_target: None,
            your_war_points: 0,
            peer_war_points: PeerId::ALL.map(baseline_peer_points),
            stronghold_captures: 0,
            temper_shards: 0,
            salvage_crates: 0,
            reserve_earned: 0,
            last_expedition_report: String::from(
                "Select a Private Group Instance and press Deploy Expedition [Space] to engage.",
            ),
            chronicle: Vec::new(),
            notice: String::new(),
            loaded: false,
            dirty: false,
            close_request: false,
        }
    }
}

impl EndgameState {
    pub fn selected_stronghold(&self) -> StrongholdId {
        StrongholdId::ALL[self.stronghold_sel.min(StrongholdId::ALL.len() - 1)]
    }

    pub fn selected_expedition(&self) -> ExpeditionId {
        ExpeditionId::ALL[self.expedition_sel.min(ExpeditionId::ALL.len() - 1)]
    }

    /// Resolves `raw` sovereign against the player's own people so the player's own
    /// group is never treated as a separate rival peer.
    pub fn effective_holder(&self, raw: Sovereign, group: &GroupState) -> Sovereign {
        match raw {
            Sovereign::YourGroup => Sovereign::YourGroup,
            Sovereign::Peer(peer) => {
                if PeerId::own_group(group.peoples) == Some(peer) {
                    Sovereign::YourGroup
                } else {
                    Sovereign::Peer(peer)
                }
            }
        }
    }

    pub fn stronghold_holder(&self, id: StrongholdId, group: &GroupState) -> Sovereign {
        self.effective_holder(self.strongholds[id.index()].holder, group)
    }

    pub fn sovereign_name(&self, s: Sovereign, group: &GroupState) -> String {
        match self.effective_holder(s, group) {
            Sovereign::YourGroup => group.name.clone(),
            Sovereign::Peer(peer) => peer.name().to_string(),
        }
    }

    pub fn relation_for(&self, s: Sovereign, group: &GroupState) -> WarRelation {
        match self.effective_holder(s, group) {
            Sovereign::YourGroup => WarRelation::YourGroup,
            Sovereign::Peer(peer) => match group.stance(peer) {
                DiplomacyStance::Ally => WarRelation::Ally,
                DiplomacyStance::Neutral => WarRelation::Neutral,
                DiplomacyStance::Enemy => WarRelation::Enemy,
            },
        }
    }

    pub fn strongholds_held_by(&self, target: Sovereign, group: &GroupState) -> u8 {
        let mut count = 0u8;
        for id in StrongholdId::ALL {
            if self.stronghold_holder(id, group) == target {
                count += 1;
            }
        }
        count
    }

    /// Counts Allied peers in live `GroupState` (used to scale Rally Assault).
    pub fn allied_peer_count(group: &GroupState) -> usize {
        group
            .peers()
            .into_iter()
            .filter(|&p| group.stance(p) == DiplomacyStance::Ally)
            .count()
    }

    /// Damage dealt by one Rally Assault on `id`, scaled by roster size, Allied support,
    /// and whether officers designated `id` as the Priority War Target.
    pub fn assault_damage(&self, id: StrongholdId, group: &GroupState) -> u8 {
        let roster_bonus = (group.roster.len() as u32).saturating_mul(3);
        let ally_bonus = (Self::allied_peer_count(group) as u32).saturating_mul(5);
        let priority_bonus = if self.priority_target == Some(id) {
            5
        } else {
            0
        };
        let total = 25u32 + roster_bonus + ally_bonus + priority_bonus;
        total.clamp(25, 45) as u8
    }

    fn push_chronicle(&mut self, at: u64, line: String) {
        self.chronicle.insert(0, ChronicleEntry { at, line });
        self.chronicle.truncate(CHRONICLE_CAP);
    }

    /// Weekly War Standings: strictly 5 non-duplicating rows (your own group + 4 peers).
    pub fn standings(&self, group: &GroupState) -> Vec<StandingRow> {
        let mut rows = Vec::with_capacity(STANDING_SLOTS);
        rows.push(StandingRow {
            sovereign: Sovereign::YourGroup,
            name: group.name.clone(),
            relation: WarRelation::YourGroup,
            strongholds_held: self.strongholds_held_by(Sovereign::YourGroup, group),
            points: self.your_war_points,
        });
        for peer in group.peers() {
            let sov = Sovereign::Peer(peer);
            rows.push(StandingRow {
                sovereign: sov,
                name: peer.name().to_string(),
                relation: self.relation_for(sov, group),
                strongholds_held: self.strongholds_held_by(sov, group),
                points: self.peer_war_points[peer.index()],
            });
        }
        rows.sort_by(|a, b| {
            b.points
                .cmp(&a.points)
                .then_with(|| {
                    let a_you = matches!(a.sovereign, Sovereign::YourGroup);
                    let b_you = matches!(b.sovereign, Sovereign::YourGroup);
                    b_you.cmp(&a_you)
                })
                .then_with(|| a.name.cmp(&b.name))
        });
        rows
    }

    /// Officer War Order: sets the guild's Priority War Target.
    /// Reads live `group.your_rank()` — only Leader, Deputy, or Lieutenant may issue orders.
    pub fn set_priority_target(&mut self, id: StrongholdId, group: &GroupState, at: u64) -> bool {
        let rank = group.your_rank();
        if !can_issue_war_orders(rank) {
            self.notice = format!(
                "{}: only Leader, Deputy, or Lieutenant may issue Officer War Orders.",
                rank.label()
            );
            return false;
        }
        self.priority_target = Some(id);
        let msg = format!(
            "War Order ({}): {} marked Priority Target (+5 Assault dmg).",
            rank.label(),
            id.name()
        );
        self.push_chronicle(at, msg.clone());
        self.notice = msg;
        self.dirty = true;
        true
    }

    /// Rally Assault on a rival stronghold's Gate/Pillar.
    /// Capturing at 0% transfers sovereignty to your group and credits Sovereign Reserve
    /// directly into `group.treasury`.
    pub fn complete_rally_assault(
        &mut self,
        id: StrongholdId,
        group: &mut GroupState,
        at: u64,
    ) -> bool {
        let holder = self.stronghold_holder(id, group);
        if holder == Sovereign::YourGroup {
            self.notice = format!(
                "{} already holds {} — use Fortify Pillar to reinforce it.",
                group.name,
                id.name()
            );
            return false;
        }
        let dmg = self.assault_damage(id, group);
        let prev_name = self.sovereign_name(holder, group);
        let slot = &mut self.strongholds[id.index()];
        slot.integrity = slot.integrity.saturating_sub(dmg);
        self.your_war_points = self.your_war_points.saturating_add(ASSAULT_POINTS);

        if slot.integrity == 0 {
            slot.holder = Sovereign::YourGroup;
            slot.integrity = CAPTURED_INTEGRITY;
            let stipend = id.stipend_reserve();
            group.treasury = group.treasury.saturating_add(stipend);
            group.dirty = true;
            self.your_war_points = self.your_war_points.saturating_add(CAPTURE_BONUS_POINTS);
            self.stronghold_captures = self.stronghold_captures.saturating_add(1);
            self.reserve_earned = self.reserve_earned.saturating_add(stipend);
            let msg = format!(
                "Captured {} from {}! +{stipend} Reserve to Treasury, +{} War Pts.",
                id.name(),
                prev_name,
                ASSAULT_POINTS + CAPTURE_BONUS_POINTS
            );
            self.push_chronicle(at, msg.clone());
            self.notice = msg;
        } else {
            let rem = slot.integrity;
            let msg = format!(
                "Rally Assault on {} ({prev_name}): -{dmg}% {} ({rem}% left), +{ASSAULT_POINTS} War Pts.",
                id.name(),
                id.structure_label()
            );
            self.push_chronicle(at, msg.clone());
            self.notice = msg;
        }
        self.dirty = true;
        true
    }

    /// Fortify Pillar/Gate on a stronghold held by your group or an Allied peer.
    pub fn fortify_stronghold(
        &mut self,
        id: StrongholdId,
        group: &mut GroupState,
        at: u64,
    ) -> bool {
        let holder = self.stronghold_holder(id, group);
        let relation = self.relation_for(holder, group);
        if !matches!(relation, WarRelation::YourGroup | WarRelation::Ally) {
            self.notice = format!(
                "{} is not held by your group or an Ally — use Rally Assault first.",
                id.name()
            );
            return false;
        }
        let slot = &mut self.strongholds[id.index()];
        if slot.integrity >= 100 {
            self.notice = format!(
                "{} {} is already at 100% integrity.",
                id.name(),
                id.structure_label()
            );
            return false;
        }
        let before = slot.integrity;
        slot.integrity = slot.integrity.saturating_add(FORTIFY_REPAIR).min(100);
        let gained = slot.integrity - before;
        let stipend = if relation == WarRelation::YourGroup {
            FORTIFY_OWN_STIPEND
        } else {
            FORTIFY_ALLY_STIPEND
        };
        group.treasury = group.treasury.saturating_add(stipend);
        group.dirty = true;
        self.your_war_points = self.your_war_points.saturating_add(FORTIFY_POINTS);
        self.reserve_earned = self.reserve_earned.saturating_add(stipend);
        let msg = format!(
            "Fortified {} +{gained}% ({}%): +{stipend} Reserve to Treasury, +{FORTIFY_POINTS} War Pts.",
            id.name(),
            slot.integrity
        );
        self.push_chronicle(at, msg.clone());
        self.notice = msg;
        self.dirty = true;
        true
    }

    /// Launches and resolves a Private Group Instanced Expedition.
    /// First weekly clear pays full Reserve into `group.treasury` + Temper Shards + Salvage Crates.
    /// Repeat runs after weekly clear resolve as Practice Runs (+15 Reserve, +1 Salvage Crate).
    pub fn complete_expedition(
        &mut self,
        id: ExpeditionId,
        group: &mut GroupState,
        at: u64,
    ) -> bool {
        let prog = &mut self.expeditions[id.index()];
        let first_weekly = !prog.weekly_cleared;
        prog.weekly_cleared = true;
        prog.total_clears = prog.total_clears.saturating_add(1);

        let (reserve, shards, crates, tag) = if first_weekly {
            (
                id.reserve_reward(),
                id.temper_shards(),
                id.salvage_crates(),
                "Weekly Clear",
            )
        } else {
            (PRACTICE_RUN_RESERVE, 0, 1, "Practice Run")
        };

        group.treasury = group.treasury.saturating_add(reserve);
        group.dirty = true;
        self.temper_shards = self.temper_shards.saturating_add(shards);
        self.salvage_crates = self.salvage_crates.saturating_add(crates);
        self.reserve_earned = self.reserve_earned.saturating_add(reserve);

        self.last_expedition_report = id.phase_report(&group.name);
        let msg = if shards > 0 {
            format!(
                "{} ({tag}): +{reserve} Reserve to Treasury, +{shards} Temper Shard, +{crates} Salvage Crate.",
                id.name()
            )
        } else {
            format!(
                "{} ({tag}): +{reserve} Reserve to Treasury, +{crates} Salvage Crate.",
                id.name()
            )
        };
        self.push_chronicle(at, msg.clone());
        self.notice = msg;
        self.dirty = true;
        true
    }

    pub fn weekly_clears_count(&self) -> usize {
        self.expeditions.iter().filter(|e| e.weekly_cleared).count()
    }

    pub fn to_save(&self) -> EndgameSave {
        EndgameSave {
            v: ENDGAME_V,
            your_war_points: self.your_war_points,
            peer_war_points: self.peer_war_points,
            stronghold_captures: self.stronghold_captures,
            priority_target: self.priority_target.map(|id| id.id_str().to_string()),
            strongholds: self
                .strongholds
                .iter()
                .map(|s| StrongholdSave {
                    id: s.id.id_str().to_string(),
                    holder: s.holder.id_str().to_string(),
                    integrity: s.integrity,
                })
                .collect(),
            expeditions: self
                .expeditions
                .iter()
                .map(|e| ExpeditionSave {
                    id: e.id.id_str().to_string(),
                    weekly_cleared: e.weekly_cleared,
                    total_clears: e.total_clears,
                })
                .collect(),
            temper_shards: self.temper_shards,
            salvage_crates: self.salvage_crates,
            reserve_earned: self.reserve_earned,
            chronicle: self.chronicle.clone(),
        }
    }

    /// Resilient save loader: unknown or corrupt stronghold/expedition/holder IDs
    /// are skipped gracefully without wiping valid progress.
    pub fn apply_save(&mut self, save: &EndgameSave) {
        if save.v != ENDGAME_V {
            return;
        }
        self.your_war_points = save.your_war_points;
        if save.peer_war_points.iter().any(|&p| p > 0) {
            self.peer_war_points = save.peer_war_points;
        }
        self.stronghold_captures = save.stronghold_captures;
        self.priority_target = save
            .priority_target
            .as_deref()
            .and_then(StrongholdId::from_id_str);

        for s in &save.strongholds {
            if let Some(id) = StrongholdId::from_id_str(&s.id) {
                let slot = &mut self.strongholds[id.index()];
                if let Some(holder) = Sovereign::from_id_str(&s.holder) {
                    slot.holder = holder;
                }
                slot.integrity = s.integrity.min(100);
            }
        }

        for e in &save.expeditions {
            if let Some(id) = ExpeditionId::from_id_str(&e.id) {
                let prog = &mut self.expeditions[id.index()];
                prog.weekly_cleared = e.weekly_cleared;
                prog.total_clears = e.total_clears;
            }
        }

        self.temper_shards = save.temper_shards;
        self.salvage_crates = save.salvage_crates;
        self.reserve_earned = save.reserve_earned;
        self.chronicle = save.chronicle.iter().take(CHRONICLE_CAP).cloned().collect();
    }
}

// --- Copy & canon guard --------------------------------------------------------------------------

pub fn footer_hint(tab: EndgameTab) -> &'static str {
    match tab {
        EndgameTab::GuildWar => {
            "Tab: Switch tab  |  Up/Down: Select stronghold  |  Space: Deploy Assault  |  = / Esc: Close"
        }
        EndgameTab::Expeditions => {
            "Tab: Switch tab  |  Up/Down: Select instance  |  Space: Deploy Expedition  |  = / Esc: Close"
        }
    }
}

/// Strings that must never appear in player-facing War & Endgame copy.
pub const FORBIDDEN_COPY: [&str; 12] = [
    "phase c",
    "merge 93",
    "endgame-loop-1",
    "crystalline spire",
    "candle head",
    "woo woo",
    "stub",
    "todo",
    "placeholder",
    "mock",
    "coming soon",
    "phase b",
];

/// Every player-facing line produced by the War & Endgame panel for canon testing.
pub fn all_copy(state: &EndgameState, group: &GroupState) -> Vec<String> {
    let mut out = vec![
        PANEL_TITLE.to_string(),
        BADGE_TEXT.to_string(),
        HYBRID_BANNER.to_string(),
        footer_hint(EndgameTab::GuildWar).to_string(),
        footer_hint(EndgameTab::Expeditions).to_string(),
        state.last_expedition_report.clone(),
        state.notice.clone(),
    ];
    for tab in EndgameTab::ALL {
        out.push(tab.label().to_string());
    }
    for id in StrongholdId::ALL {
        out.push(id.name().to_string());
        out.push(id.place().to_string());
        out.push(id.summary().to_string());
    }
    for id in ExpeditionId::ALL {
        out.push(id.name().to_string());
        out.push(id.tier_label().to_string());
        out.push(id.place().to_string());
        out.push(id.boss_name().to_string());
        out.push(id.encounter_brief().to_string());
        out.push(id.phase_report(&group.name));
    }
    for row in state.standings(group) {
        out.push(row.name);
        out.push(row.relation.label().to_string());
    }
    for entry in &state.chronicle {
        out.push(entry.line.clone());
    }
    out
}

// --- Persistence store ---------------------------------------------------------------------------

#[derive(Resource, Debug, Clone)]
pub struct EndgameStore(pub EndgameStoreTarget);

#[derive(Debug, Clone)]
pub enum EndgameStoreTarget {
    UserDir,
    File(std::path::PathBuf),
    Disabled,
}

impl Default for EndgameStore {
    fn default() -> Self {
        #[cfg(test)]
        {
            Self(EndgameStoreTarget::Disabled)
        }
        #[cfg(not(test))]
        {
            Self(EndgameStoreTarget::UserDir)
        }
    }
}

impl EndgameStore {
    fn read_raw(&self) -> Option<String> {
        match &self.0 {
            EndgameStoreTarget::UserDir => shared::user_persist::read_named(ENDGAME_FILE).ok(),
            EndgameStoreTarget::File(p) => std::fs::read_to_string(p).ok(),
            EndgameStoreTarget::Disabled => None,
        }
    }

    fn write_raw(&self, raw: String) -> std::io::Result<()> {
        match &self.0 {
            EndgameStoreTarget::UserDir => shared::user_persist::write_named(ENDGAME_FILE, raw),
            EndgameStoreTarget::File(p) => {
                if let Some(parent) = p.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                std::fs::write(p, raw)
            }
            EndgameStoreTarget::Disabled => Ok(()),
        }
    }

    pub fn load(&self) -> Option<EndgameSave> {
        self.read_raw()
            .and_then(|raw| serde_json::from_str::<EndgameSave>(&raw).ok())
    }

    pub fn save(&self, state: &EndgameState) {
        if let Ok(json) = serde_json::to_string_pretty(&state.to_save()) {
            let _ = self.write_raw(json);
        }
    }
}

/// True when a listed Keybinds action has been rebound onto `ENDGAME_KEY`.
pub fn endgame_key_claimed(map: &crate::keybind_remap::KeybindMap) -> bool {
    crate::keybind_remap::KeybindAction::ALL
        .iter()
        .any(|a| map.key(*a) == ENDGAME_KEY)
}

// --- UI Marker Components ------------------------------------------------------------------------

#[derive(Component)]
pub struct EndgameRoot;

#[derive(Component)]
pub struct EndgameBadge;

#[derive(Component)]
struct EndgameCloseBtn;

#[derive(Component)]
struct EndgameTabBtn(EndgameTab);

#[derive(Component)]
struct EndgamePage(EndgameTab);

#[derive(Component)]
struct EndgameHeaderMeta;

#[derive(Component)]
struct EndgameNoticeText;

#[derive(Component)]
struct EndgameFooterText;

#[derive(Component)]
struct StrongholdRow(usize);

#[derive(Component)]
struct StrongholdTitleText(usize);

#[derive(Component)]
struct StrongholdMetaText(usize);

#[derive(Component)]
struct StrongholdBarFill(usize);

#[derive(Component)]
struct StrongholdStanceBadge(usize);

#[derive(Component)]
struct StrongholdStanceText(usize);

#[derive(Component)]
struct StrongholdDetailText;

#[derive(Component)]
struct RallyAssaultBtn;

#[derive(Component)]
struct RallyAssaultBtnText;

#[derive(Component)]
struct FortifyPillarBtn;

#[derive(Component)]
struct PriorityOrderBtn;

#[derive(Component)]
struct StandingRowText(usize);

#[derive(Component)]
struct StandingBadge(usize);

#[derive(Component)]
struct StandingBadgeText(usize);

#[derive(Component)]
struct ExpeditionRow(usize);

#[derive(Component)]
struct ExpeditionTitleText(usize);

#[derive(Component)]
struct ExpeditionMetaText(usize);

#[derive(Component)]
struct ExpeditionStatusBadge(usize);

#[derive(Component)]
struct ExpeditionStatusText(usize);

#[derive(Component)]
struct ExpeditionBriefText;

#[derive(Component)]
struct ExpeditionRewardsText;

#[derive(Component)]
struct ExpeditionReportText;

#[derive(Component)]
struct LaunchExpeditionBtn;

#[derive(Component)]
struct LaunchExpeditionBtnText;

#[derive(Component)]
struct ChronicleLine(usize);

// --- UI Layout Helpers ---------------------------------------------------------------------------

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

fn spawn_endgame_ui(mut commands: Commands) {
    // HUD badge directly below Command Deck on the right edge.
    commands
        .spawn((
            EndgameBadge,
            bevy::ui_widgets::Button,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(crate::hud_first_run::MENU_TOP + crate::hud_first_run::CHIP_STEP * 2.0),
                right: Val::Px(14.0),
                padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(6.0)),
                ..default()
            },
            BackgroundColor(PANEL_BG),
            BorderColor::all(GOLD),
            GlobalZIndex(40),
            Visibility::Hidden,
        ))
        .with_children(|h| {
            h.spawn((
                Text::new(BADGE_TEXT),
                ui_kit::font(13.0),
                TextColor(GOLD_SOFT),
            ));
        });

    // Full-screen War & Endgame overlay.
    commands
        .spawn((
            EndgameRoot,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(SCRIM),
            GlobalZIndex(LIVED_UI_Z_LEDGER + 4),
            Visibility::Hidden,
        ))
        .with_children(|scrim| {
            scrim
                .spawn((
                    Node {
                        width: Val::Px(PANEL_W),
                        height: Val::Px(PANEL_H),
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(Val::Px(16.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        border_radius: BorderRadius::all(Val::Px(12.0)),
                        row_gap: Val::Px(8.0),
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
                            h.spawn((
                                Text::new(PANEL_TITLE),
                                ui_kit::font(22.0),
                                TextColor(GOLD_SOFT),
                            ));
                            h.spawn((
                                EndgameHeaderMeta,
                                Text::new(""),
                                ui_kit::font(13.0),
                                TextColor(TEXT_MAIN),
                            ));
                            h.spawn((
                                EndgameCloseBtn,
                                bevy::ui_widgets::Button,
                                button_node(78.0, 28.0),
                                BackgroundColor(PURPLE_BTN),
                                BorderColor::all(GOLD),
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    Text::new("Close [Esc]"),
                                    ui_kit::font(12.0),
                                    TextColor(TEXT_MAIN),
                                ));
                            });
                        });

                    // Hybrid World banner
                    p.spawn((
                        Text::new(HYBRID_BANNER),
                        ui_kit::font(12.5),
                        TextColor(TEXT_DIM),
                    ));

                    // Tab bar
                    p.spawn((Node {
                        width: Val::Percent(100.0),
                        column_gap: Val::Px(8.0),
                        ..default()
                    },))
                        .with_children(|tabs| {
                            for tab in EndgameTab::ALL {
                                tabs.spawn((
                                    EndgameTabBtn(tab),
                                    bevy::ui_widgets::Button,
                                    button_node(210.0, 30.0),
                                    BackgroundColor(PURPLE_DEEP),
                                    BorderColor::all(GOLD),
                                ))
                                .with_children(|b| {
                                    b.spawn((
                                        Text::new(tab.label()),
                                        ui_kit::font(13.5),
                                        TextColor(TEXT_MAIN),
                                    ));
                                });
                            }
                        });

                    // Main body area
                    p.spawn((Node {
                        width: Val::Percent(100.0),
                        flex_grow: 1.0,
                        column_gap: Val::Px(12.0),
                        overflow: Overflow::clip(),
                        ..default()
                    },))
                        .with_children(|body| {
                            // Left column (57%)
                            body.spawn((Node {
                                width: Val::Percent(57.0),
                                height: Val::Percent(100.0),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(8.0),
                                overflow: Overflow::clip(),
                                ..default()
                            },))
                                .with_children(|left| {
                                    // --- TAB 1: Weekly Guild War ---
                                    left.spawn((
                                        EndgamePage(EndgameTab::GuildWar),
                                        Node {
                                            width: Val::Percent(100.0),
                                            flex_grow: 1.0,
                                            flex_direction: FlexDirection::Column,
                                            row_gap: Val::Px(7.0),
                                            ..default()
                                        },
                                    ))
                                    .with_children(|war| {
                                        war.spawn((
                                            inset_pane(Val::Percent(100.0)),
                                            BackgroundColor(INSET_BG),
                                            BorderColor::all(PURPLE),
                                        ))
                                        .with_children(
                                            |box_| {
                                                box_.spawn((
                                                    Text::new(
                                                        "Shared Server Guild War Strongholds",
                                                    ),
                                                    ui_kit::font(14.5),
                                                    TextColor(GOLD_SOFT),
                                                ));
                                                for i in 0..StrongholdId::ALL.len() {
                                                    box_.spawn((
                                                        StrongholdRow(i),
                                                        bevy::ui_widgets::Button,
                                                        Node {
                                                            width: Val::Percent(100.0),
                                                            flex_direction: FlexDirection::Column,
                                                            padding: UiRect::axes(
                                                                Val::Px(9.0),
                                                                Val::Px(6.0),
                                                            ),
                                                            row_gap: Val::Px(3.0),
                                                            border: UiRect::all(Val::Px(1.5)),
                                                            border_radius: BorderRadius::all(
                                                                Val::Px(6.0),
                                                            ),
                                                            ..default()
                                                        },
                                                        BackgroundColor(ROW_BG),
                                                        BorderColor::all(PURPLE),
                                                    ))
                                                    .with_children(|row| {
                                                        row.spawn((Node {
                                                            width: Val::Percent(100.0),
                                                            justify_content:
                                                                JustifyContent::SpaceBetween,
                                                            align_items: AlignItems::Center,
                                                            ..default()
                                                        },))
                                                            .with_children(|top| {
                                                                top.spawn((
                                                                    StrongholdTitleText(i),
                                                                    Text::new(""),
                                                                    ui_kit::font(13.5),
                                                                    TextColor(TEXT_MAIN),
                                                                ));
                                                                top.spawn((
                                                                    StrongholdStanceBadge(i),
                                                                    Node {
                                                                        padding: UiRect::axes(
                                                                            Val::Px(7.0),
                                                                            Val::Px(1.5),
                                                                        ),
                                                                        border: UiRect::all(
                                                                            Val::Px(1.0),
                                                                        ),
                                                                        border_radius:
                                                                            BorderRadius::all(
                                                                                Val::Px(4.0),
                                                                            ),
                                                                        ..default()
                                                                    },
                                                                    BackgroundColor(BTN_OFF),
                                                                    BorderColor::all(STEEL),
                                                                ))
                                                                .with_children(|b| {
                                                                    b.spawn((
                                                                        StrongholdStanceText(i),
                                                                        Text::new(""),
                                                                        ui_kit::font(11.0),
                                                                        TextColor(TEXT_MAIN),
                                                                    ));
                                                                });
                                                            });
                                                        row.spawn((
                                                            StrongholdMetaText(i),
                                                            Text::new(""),
                                                            ui_kit::font(11.5),
                                                            TextColor(TEXT_DIM),
                                                        ));
                                                        row.spawn((
                                                            Node {
                                                                width: Val::Percent(100.0),
                                                                height: Val::Px(6.0),
                                                                border_radius: BorderRadius::all(
                                                                    Val::Px(3.0),
                                                                ),
                                                                overflow: Overflow::clip(),
                                                                ..default()
                                                            },
                                                            BackgroundColor(BAR_BG),
                                                        ))
                                                        .with_children(|bar| {
                                                            bar.spawn((
                                                                StrongholdBarFill(i),
                                                                Node {
                                                                    width: Val::Percent(100.0),
                                                                    height: Val::Percent(100.0),
                                                                    ..default()
                                                                },
                                                                BackgroundColor(GOLD),
                                                            ));
                                                        });
                                                    });
                                                }
                                            },
                                        );

                                        // Selected Stronghold Detail + War Action buttons
                                        war.spawn((
                                            Node {
                                                flex_grow: 1.0,
                                                ..inset_pane(Val::Percent(100.0))
                                            },
                                            BackgroundColor(INSET_BG),
                                            BorderColor::all(GOLD),
                                        ))
                                        .with_children(
                                            |act| {
                                                act.spawn((
                                                    StrongholdDetailText,
                                                    Text::new(""),
                                                    ui_kit::font(12.0),
                                                    TextColor(TEXT_MAIN),
                                                ));
                                                act.spawn((Node {
                                                    width: Val::Percent(100.0),
                                                    column_gap: Val::Px(8.0),
                                                    margin: UiRect::top(Val::Px(4.0)),
                                                    ..default()
                                                },))
                                                    .with_children(|btns| {
                                                        btns.spawn((
                                                            RallyAssaultBtn,
                                                            bevy::ui_widgets::Button,
                                                            button_node(174.0, 32.0),
                                                            BackgroundColor(ENEMY_BG),
                                                            BorderColor::all(ENEMY),
                                                        ))
                                                        .with_children(|b| {
                                                            b.spawn((
                                                                RallyAssaultBtnText,
                                                                Text::new("Deploy Assault [Space]"),
                                                                ui_kit::font(12.5),
                                                                TextColor(TEXT_MAIN),
                                                            ));
                                                        });
                                                        btns.spawn((
                                                            FortifyPillarBtn,
                                                            bevy::ui_widgets::Button,
                                                            button_node(132.0, 32.0),
                                                            BackgroundColor(ALLY_BG),
                                                            BorderColor::all(ALLY),
                                                        ))
                                                        .with_children(|b| {
                                                            b.spawn((
                                                                Text::new("Fortify Pillar"),
                                                                ui_kit::font(12.5),
                                                                TextColor(TEXT_MAIN),
                                                            ));
                                                        });
                                                        btns.spawn((
                                                            PriorityOrderBtn,
                                                            bevy::ui_widgets::Button,
                                                            button_node(176.0, 32.0),
                                                            BackgroundColor(PURPLE_BTN),
                                                            BorderColor::all(GOLD),
                                                        ))
                                                        .with_children(|b| {
                                                            b.spawn((
                                                                Text::new("Set Priority Target"),
                                                                ui_kit::font(12.5),
                                                                TextColor(GOLD_SOFT),
                                                            ));
                                                        });
                                                    });
                                            },
                                        );
                                    });

                                    // --- TAB 2: Instanced Expeditions ---
                                    left.spawn((
                                        EndgamePage(EndgameTab::Expeditions),
                                        Node {
                                            width: Val::Percent(100.0),
                                            flex_grow: 1.0,
                                            flex_direction: FlexDirection::Column,
                                            row_gap: Val::Px(7.0),
                                            display: Display::None,
                                            ..default()
                                        },
                                    ))
                                    .with_children(|exp| {
                                        exp.spawn((
                                            inset_pane(Val::Percent(100.0)),
                                            BackgroundColor(INSET_BG),
                                            BorderColor::all(PURPLE),
                                        ))
                                        .with_children(
                                            |box_| {
                                                box_.spawn((
                                                    Text::new(
                                                        "Private Group Instanced Expeditions",
                                                    ),
                                                    ui_kit::font(14.5),
                                                    TextColor(GOLD_SOFT),
                                                ));
                                                for i in 0..ExpeditionId::ALL.len() {
                                                    box_.spawn((
                                                        ExpeditionRow(i),
                                                        bevy::ui_widgets::Button,
                                                        Node {
                                                            width: Val::Percent(100.0),
                                                            flex_direction: FlexDirection::Column,
                                                            padding: UiRect::axes(
                                                                Val::Px(9.0),
                                                                Val::Px(7.0),
                                                            ),
                                                            row_gap: Val::Px(3.0),
                                                            border: UiRect::all(Val::Px(1.5)),
                                                            border_radius: BorderRadius::all(
                                                                Val::Px(6.0),
                                                            ),
                                                            ..default()
                                                        },
                                                        BackgroundColor(ROW_BG),
                                                        BorderColor::all(PURPLE),
                                                    ))
                                                    .with_children(|row| {
                                                        row.spawn((Node {
                                                            width: Val::Percent(100.0),
                                                            justify_content:
                                                                JustifyContent::SpaceBetween,
                                                            align_items: AlignItems::Center,
                                                            ..default()
                                                        },))
                                                            .with_children(|top| {
                                                                top.spawn((
                                                                    ExpeditionTitleText(i),
                                                                    Text::new(""),
                                                                    ui_kit::font(13.5),
                                                                    TextColor(TEXT_MAIN),
                                                                ));
                                                                top.spawn((
                                                                    ExpeditionStatusBadge(i),
                                                                    Node {
                                                                        padding: UiRect::axes(
                                                                            Val::Px(7.0),
                                                                            Val::Px(1.5),
                                                                        ),
                                                                        border: UiRect::all(
                                                                            Val::Px(1.0),
                                                                        ),
                                                                        border_radius:
                                                                            BorderRadius::all(
                                                                                Val::Px(4.0),
                                                                            ),
                                                                        ..default()
                                                                    },
                                                                    BackgroundColor(BTN_OFF),
                                                                    BorderColor::all(STEEL),
                                                                ))
                                                                .with_children(|b| {
                                                                    b.spawn((
                                                                        ExpeditionStatusText(i),
                                                                        Text::new(""),
                                                                        ui_kit::font(11.0),
                                                                        TextColor(TEXT_MAIN),
                                                                    ));
                                                                });
                                                            });
                                                        row.spawn((
                                                            ExpeditionMetaText(i),
                                                            Text::new(""),
                                                            ui_kit::font(11.5),
                                                            TextColor(TEXT_DIM),
                                                        ));
                                                    });
                                                }
                                            },
                                        );

                                        // Expedition Briefing + Launch button
                                        exp.spawn((
                                            Node {
                                                flex_grow: 1.0,
                                                ..inset_pane(Val::Percent(100.0))
                                            },
                                            BackgroundColor(INSET_BG),
                                            BorderColor::all(GOLD),
                                        ))
                                        .with_children(
                                            |act| {
                                                act.spawn((
                                                    ExpeditionBriefText,
                                                    Text::new(""),
                                                    ui_kit::font(12.0),
                                                    TextColor(TEXT_MAIN),
                                                ));
                                                act.spawn((
                                                    ExpeditionRewardsText,
                                                    Text::new(""),
                                                    ui_kit::font(12.0),
                                                    TextColor(GOLD_SOFT),
                                                ));
                                                act.spawn((
                                                    ExpeditionReportText,
                                                    Text::new(""),
                                                    ui_kit::font(11.5),
                                                    TextColor(ALLY),
                                                ));
                                                act.spawn((
                                                    LaunchExpeditionBtn,
                                                    bevy::ui_widgets::Button,
                                                    Node {
                                                        margin: UiRect::top(Val::Px(4.0)),
                                                        ..button_node(214.0, 32.0)
                                                    },
                                                    BackgroundColor(PURPLE_DEEP),
                                                    BorderColor::all(GOLD),
                                                ))
                                                .with_children(|b| {
                                                    b.spawn((
                                                        LaunchExpeditionBtnText,
                                                        Text::new("Deploy Expedition [Space]"),
                                                        ui_kit::font(12.5),
                                                        TextColor(GOLD_SOFT),
                                                    ));
                                                });
                                            },
                                        );
                                    });
                                });

                            // Right column (43%): Weekly War Standings + Chronicle
                            body.spawn((Node {
                                width: Val::Percent(43.0),
                                height: Val::Percent(100.0),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(8.0),
                                overflow: Overflow::clip(),
                                ..default()
                            },))
                                .with_children(|right| {
                                    // Weekly War Standings
                                    right
                                        .spawn((
                                            inset_pane(Val::Percent(100.0)),
                                            BackgroundColor(INSET_BG),
                                            BorderColor::all(PURPLE),
                                        ))
                                        .with_children(|st| {
                                            st.spawn((
                                                Text::new("Weekly War Standings"),
                                                ui_kit::font(14.5),
                                                TextColor(GOLD_SOFT),
                                            ));
                                            for i in 0..STANDING_SLOTS {
                                                st.spawn((
                                                    Node {
                                                        width: Val::Percent(100.0),
                                                        justify_content:
                                                            JustifyContent::SpaceBetween,
                                                        align_items: AlignItems::Center,
                                                        padding: UiRect::axes(
                                                            Val::Px(6.0),
                                                            Val::Px(3.0),
                                                        ),
                                                        border_radius: BorderRadius::all(Val::Px(
                                                            4.0,
                                                        )),
                                                        ..default()
                                                    },
                                                    BackgroundColor(ROW_BG),
                                                ))
                                                .with_children(|r| {
                                                    r.spawn((
                                                        StandingRowText(i),
                                                        Text::new(""),
                                                        ui_kit::font(11.5),
                                                        TextColor(TEXT_MAIN),
                                                    ));
                                                    r.spawn((
                                                        StandingBadge(i),
                                                        Node {
                                                            padding: UiRect::axes(
                                                                Val::Px(6.0),
                                                                Val::Px(1.0),
                                                            ),
                                                            border: UiRect::all(Val::Px(1.0)),
                                                            border_radius: BorderRadius::all(
                                                                Val::Px(4.0),
                                                            ),
                                                            ..default()
                                                        },
                                                        BackgroundColor(BTN_OFF),
                                                        BorderColor::all(STEEL),
                                                    ))
                                                    .with_children(|b| {
                                                        b.spawn((
                                                            StandingBadgeText(i),
                                                            Text::new(""),
                                                            ui_kit::font(10.5),
                                                            TextColor(TEXT_MAIN),
                                                        ));
                                                    });
                                                });
                                            }
                                        });

                                    // War & Expedition Chronicle (newest first)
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
                                                Text::new("War & Expedition Chronicle"),
                                                ui_kit::font(14.0),
                                                TextColor(GOLD_SOFT),
                                            ));
                                            for i in 0..VISIBLE_CHRONICLE_LINES {
                                                log.spawn((
                                                    ChronicleLine(i),
                                                    Text::new(""),
                                                    ui_kit::font(11.0),
                                                    TextColor(TEXT_DIM),
                                                ));
                                            }
                                        });
                                });
                        });

                    // Notice + footer row
                    p.spawn((
                        EndgameNoticeText,
                        Text::new(""),
                        ui_kit::font(12.5),
                        TextColor(GOLD_SOFT),
                    ));
                    p.spawn((
                        EndgameFooterText,
                        Text::new(footer_hint(EndgameTab::GuildWar)),
                        ui_kit::font(11.5),
                        TextColor(TEXT_DIM),
                    ));
                });
        });
}

// --- Systems -------------------------------------------------------------------------------------

/// Deploys the player into a live 3D Weekly Guild War Stronghold skirmish instead of
/// resolving instantly inside the menu. Enforces the Sanctuary Muster / Level 2 gate.
fn deploy_stronghold_from_panel(
    state: &mut EndgameState,
    group: &GroupState,
    arena: Option<&mut crate::endgame_arena::EndgameArenaState>,
    presence: Option<&mut crate::human_presence::SoftPresence>,
    quests: Option<&StartingQuestState>,
    skills: Option<&crate::skill_xp::SkillXp>,
) -> bool {
    if !crate::endgame_arena::endgame_deployment_unlocked(quests, skills) {
        state.notice = crate::endgame_arena::DEPLOY_LOCK_BANNER.to_string();
        return false;
    }
    let id = state.selected_stronghold();
    let holder = state.stronghold_holder(id, group);
    if holder == Sovereign::YourGroup {
        state.notice = format!(
            "{} already holds {} — use Fortify Pillar to reinforce it.",
            group.name,
            id.name()
        );
        return false;
    }
    let Some(arena) = arena else {
        state.notice = format!("Encounter clearing unavailable for {}.", id.name());
        return false;
    };
    if arena.is_active() {
        state.notice = "Finish or withdraw from your active encounter first.".to_string();
        return false;
    }
    let return_pos = presence
        .as_deref()
        .map_or(crate::endgame_arena::SANCTUARY_FALLBACK_RETURN, |p| {
            p.position
        });
    if arena.deploy_stronghold(id, return_pos) {
        if let Some(p) = presence {
            crate::endgame_arena::teleport_presence(p, crate::endgame_arena::ARENA_PLAYER_SPAWN);
        }
        state.open = false;
        state.notice = format!(
            "Deployed to {} skirmish — defeat the defenders and breach the {}!",
            id.name(),
            id.structure_label()
        );
        return true;
    }
    false
}

/// Deploys the player into a live 3D Instanced Expedition encounter instead of
/// resolving instantly inside the menu. Enforces the Sanctuary Muster / Level 2 gate.
fn deploy_expedition_from_panel(
    state: &mut EndgameState,
    arena: Option<&mut crate::endgame_arena::EndgameArenaState>,
    presence: Option<&mut crate::human_presence::SoftPresence>,
    quests: Option<&StartingQuestState>,
    skills: Option<&crate::skill_xp::SkillXp>,
) -> bool {
    if !crate::endgame_arena::endgame_deployment_unlocked(quests, skills) {
        state.notice = crate::endgame_arena::DEPLOY_LOCK_BANNER.to_string();
        return false;
    }
    let id = state.selected_expedition();
    let Some(arena) = arena else {
        state.notice = format!("Encounter clearing unavailable for {}.", id.name());
        return false;
    };
    if arena.is_active() {
        state.notice = "Finish or withdraw from your active encounter first.".to_string();
        return false;
    }
    let return_pos = presence
        .as_deref()
        .map_or(crate::endgame_arena::SANCTUARY_FALLBACK_RETURN, |p| {
            p.position
        });
    if arena.deploy_expedition(id, return_pos) {
        if let Some(p) = presence {
            crate::endgame_arena::teleport_presence(p, crate::endgame_arena::ARENA_PLAYER_SPAWN);
        }
        state.open = false;
        state.notice = format!(
            "Deployed to {} — defeat all encounter hostiles in live combat!",
            id.name()
        );
        return true;
    }
    false
}

#[derive(bevy::ecs::system::SystemParam)]
struct DeployCtx<'w> {
    arena: Option<ResMut<'w, crate::endgame_arena::EndgameArenaState>>,
    presence: Option<ResMut<'w, crate::human_presence::SoftPresence>>,
    quests: Option<Res<'w, StartingQuestState>>,
    skills: Option<Res<'w, crate::skill_xp::SkillXp>>,
}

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
    deck: Option<ResMut<'w, CommandDeckState>>,
}

#[derive(bevy::ecs::system::SystemParam)]
struct EndgameKeyInputs<'w, 's> {
    kb: ResMut<'w, ButtonInput<KeyCode>>,
    binds: Option<Res<'w, crate::keybind_remap::KeybindMap>>,
    badge: Query<'w, 's, (), (Added<Pressed>, With<EndgameBadge>)>,
}

fn endgame_keys(
    mut state: ResMut<EndgameState>,
    mut group: ResMut<GroupState>,
    mut inputs: EndgameKeyInputs,
    gates: Gates,
    mut others: OtherPanels,
    mut deploy: DeployCtx,
) {
    if state.close_request {
        state.close_request = false;
        state.open = false;
    }
    if state.open
        && (gates.blocked()
            || group.open
            || others.map.as_deref().is_some_and(|m| m.world_open)
            || others.codex.as_deref().is_some_and(|c| c.open)
            || others.deck.as_deref().is_some_and(|d| d.open))
    {
        state.open = false;
    }

    if state.open {
        if inputs.kb.just_pressed(KeyCode::Escape) {
            inputs.kb.reset(KeyCode::Escape);
            state.open = false;
            return;
        }
        if inputs.kb.just_pressed(KeyCode::Tab) {
            inputs.kb.reset(KeyCode::Tab);
            state.tab = state.tab.next();
        }
        if inputs.kb.just_pressed(KeyCode::ArrowUp) {
            match state.tab {
                EndgameTab::GuildWar => {
                    state.stronghold_sel = state.stronghold_sel.saturating_sub(1);
                }
                EndgameTab::Expeditions => {
                    state.expedition_sel = state.expedition_sel.saturating_sub(1);
                }
            }
        }
        if inputs.kb.just_pressed(KeyCode::ArrowDown) {
            match state.tab {
                EndgameTab::GuildWar => {
                    state.stronghold_sel =
                        (state.stronghold_sel + 1).min(StrongholdId::ALL.len() - 1);
                }
                EndgameTab::Expeditions => {
                    state.expedition_sel =
                        (state.expedition_sel + 1).min(ExpeditionId::ALL.len() - 1);
                }
            }
        }
        if inputs.kb.just_pressed(KeyCode::Space) {
            inputs.kb.reset(KeyCode::Space);
            match state.tab {
                EndgameTab::GuildWar => {
                    deploy_stronghold_from_panel(
                        &mut state,
                        &group,
                        deploy.arena.as_deref_mut(),
                        deploy.presence.as_deref_mut(),
                        deploy.quests.as_deref(),
                        deploy.skills.as_deref(),
                    );
                }
                EndgameTab::Expeditions => {
                    deploy_expedition_from_panel(
                        &mut state,
                        deploy.arena.as_deref_mut(),
                        deploy.presence.as_deref_mut(),
                        deploy.quests.as_deref(),
                        deploy.skills.as_deref(),
                    );
                }
            }
        }
    }

    let claimed = inputs.binds.as_deref().is_some_and(endgame_key_claimed);
    let key = inputs.kb.just_pressed(ENDGAME_KEY) && !claimed;
    let click = !inputs.badge.is_empty() && (!gates.blocked() || state.open);
    if (key && (!gates.blocked() || state.open)) || click {
        state.open = !state.open;
        if state.open {
            group.open = false;
            if let Some(m) = others.map.as_deref_mut() {
                m.world_open = false;
            }
            if let Some(c) = others.codex.as_deref_mut() {
                c.open = false;
            }
            if let Some(d) = others.deck.as_deref_mut() {
                d.open = false;
            }
        }
    }
}

fn endgame_load(mut state: ResMut<EndgameState>, store: Res<EndgameStore>) {
    if state.loaded {
        return;
    }
    state.loaded = true;
    if let Some(saved) = store.load() {
        state.apply_save(&saved);
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct EndgameClicks<'w, 's> {
    close: Query<'w, 's, (), (Added<Pressed>, With<EndgameCloseBtn>)>,
    tabs: Query<'w, 's, &'static EndgameTabBtn, Added<Pressed>>,
    strongholds: Query<'w, 's, &'static StrongholdRow, Added<Pressed>>,
    expeditions: Query<'w, 's, &'static ExpeditionRow, Added<Pressed>>,
    assault: Query<'w, 's, (), (Added<Pressed>, With<RallyAssaultBtn>)>,
    fortify: Query<'w, 's, (), (Added<Pressed>, With<FortifyPillarBtn>)>,
    priority: Query<'w, 's, (), (Added<Pressed>, With<PriorityOrderBtn>)>,
    launch: Query<'w, 's, (), (Added<Pressed>, With<LaunchExpeditionBtn>)>,
}

fn endgame_clicks(
    mut state: ResMut<EndgameState>,
    mut group: ResMut<GroupState>,
    c: EndgameClicks,
    mut deploy: DeployCtx,
) {
    if !state.open {
        return;
    }
    if !c.close.is_empty() {
        state.close_request = true;
    }
    for t in &c.tabs {
        state.tab = t.0;
    }
    for row in &c.strongholds {
        state.stronghold_sel = row.0.min(StrongholdId::ALL.len() - 1);
    }
    for row in &c.expeditions {
        state.expedition_sel = row.0.min(ExpeditionId::ALL.len() - 1);
    }
    let now = now_unix();
    if !c.assault.is_empty() {
        deploy_stronghold_from_panel(
            &mut state,
            &group,
            deploy.arena.as_deref_mut(),
            deploy.presence.as_deref_mut(),
            deploy.quests.as_deref(),
            deploy.skills.as_deref(),
        );
    }
    if !c.fortify.is_empty() {
        let id = state.selected_stronghold();
        state.fortify_stronghold(id, &mut group, now);
    }
    if !c.priority.is_empty() {
        let id = state.selected_stronghold();
        state.set_priority_target(id, &group, now);
    }
    if !c.launch.is_empty() {
        deploy_expedition_from_panel(
            &mut state,
            deploy.arena.as_deref_mut(),
            deploy.presence.as_deref_mut(),
            deploy.quests.as_deref(),
            deploy.skills.as_deref(),
        );
    }
}

// --- UI Sync Systems -----------------------------------------------------------------------------

type FrameQ<'w, 's> = Query<
    'w,
    's,
    (&'static mut Visibility, Has<EndgameBadge>),
    Or<(With<EndgameRoot>, With<EndgameBadge>)>,
>;

type TabBtnQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static EndgameTabBtn,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
    ),
>;

type PageQ<'w, 's> = Query<'w, 's, (&'static EndgamePage, &'static mut Node)>;

type HeaderMetaQ<'w, 's> = Query<
    'w,
    's,
    &'static mut Text,
    (
        With<EndgameHeaderMeta>,
        Without<EndgameNoticeText>,
        Without<EndgameFooterText>,
    ),
>;

type NoticeQ<'w, 's> = Query<
    'w,
    's,
    &'static mut Text,
    (
        With<EndgameNoticeText>,
        Without<EndgameHeaderMeta>,
        Without<EndgameFooterText>,
    ),
>;

type FooterQ<'w, 's> = Query<
    'w,
    's,
    &'static mut Text,
    (
        With<EndgameFooterText>,
        Without<EndgameHeaderMeta>,
        Without<EndgameNoticeText>,
    ),
>;

#[derive(bevy::ecs::system::SystemParam)]
struct FrameViews<'w, 's> {
    frame: FrameQ<'w, 's>,
    tabs: TabBtnQ<'w, 's>,
    pages: PageQ<'w, 's>,
    header_meta: HeaderMetaQ<'w, 's>,
    notice: NoticeQ<'w, 's>,
    footer: FooterQ<'w, 's>,
}

fn sync_endgame_frame(
    state: Res<EndgameState>,
    group: Res<GroupState>,
    gates: Gates,
    others: OtherPanels,
    mut views: FrameViews,
) {
    let any_other = group.open
        || others.map.as_deref().is_some_and(|m| m.world_open)
        || others.codex.as_deref().is_some_and(|c| c.open)
        || others.deck.as_deref().is_some_and(|d| d.open);
    let badge_visible = !gates.blocked() && !any_other && !state.open;

    for (vis, is_badge) in views.frame.iter_mut() {
        show(vis, if is_badge { badge_visible } else { state.open });
    }
    if !state.open {
        return;
    }

    for (btn, mut bg, mut border) in views.tabs.iter_mut() {
        let active = btn.0 == state.tab;
        bg.0 = if active { PURPLE_DEEP } else { BTN_OFF };
        *border = BorderColor::all(if active { GOLD } else { PURPLE });
    }
    for (page, mut node) in views.pages.iter_mut() {
        let want = if page.0 == state.tab {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != want {
            node.display = want;
        }
    }

    let meta = format!(
        "{} ({})  |  Treasury: {} Reserve  |  Shards: {}  |  Crates: {}",
        group.name,
        group.your_rank().label(),
        group.treasury,
        state.temper_shards,
        state.salvage_crates
    );
    for mut t in views.header_meta.iter_mut() {
        set_text(&mut t, &meta);
    }
    for mut t in views.notice.iter_mut() {
        set_text(&mut t, &state.notice);
    }
    let foot = footer_hint(state.tab);
    for mut t in views.footer.iter_mut() {
        set_text(&mut t, foot);
    }
}

type StrongholdRowQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static StrongholdRow,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
    ),
    (Without<StrongholdStanceBadge>, Without<StrongholdBarFill>),
>;

type StrongholdTitleQ<'w, 's> = Query<
    'w,
    's,
    (&'static StrongholdTitleText, &'static mut Text),
    (
        Without<StrongholdMetaText>,
        Without<StrongholdStanceText>,
        Without<StrongholdDetailText>,
    ),
>;

type StrongholdMetaQ<'w, 's> = Query<
    'w,
    's,
    (&'static StrongholdMetaText, &'static mut Text),
    (
        Without<StrongholdTitleText>,
        Without<StrongholdStanceText>,
        Without<StrongholdDetailText>,
    ),
>;

type StrongholdBarQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static StrongholdBarFill,
        &'static mut Node,
        &'static mut BackgroundColor,
    ),
    (Without<StrongholdRow>, Without<StrongholdStanceBadge>),
>;

type StrongholdStanceBadgeQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static StrongholdStanceBadge,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
    ),
    (Without<StrongholdRow>, Without<StrongholdBarFill>),
>;

type StrongholdStanceTextQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static StrongholdStanceText,
        &'static mut Text,
        &'static mut TextColor,
    ),
    (
        Without<StrongholdTitleText>,
        Without<StrongholdMetaText>,
        Without<StrongholdDetailText>,
    ),
>;

type StrongholdDetailQ<'w, 's> = Query<
    'w,
    's,
    &'static mut Text,
    (
        With<StrongholdDetailText>,
        Without<StrongholdTitleText>,
        Without<StrongholdMetaText>,
        Without<StrongholdStanceText>,
    ),
>;

#[derive(bevy::ecs::system::SystemParam)]
struct StrongholdViews<'w, 's> {
    rows: StrongholdRowQ<'w, 's>,
    titles: StrongholdTitleQ<'w, 's>,
    metas: StrongholdMetaQ<'w, 's>,
    bars: StrongholdBarQ<'w, 's>,
    badges: StrongholdStanceBadgeQ<'w, 's>,
    badge_texts: StrongholdStanceTextQ<'w, 's>,
    detail: StrongholdDetailQ<'w, 's>,
}

fn sync_stronghold_ui(state: Res<EndgameState>, group: Res<GroupState>, mut v: StrongholdViews) {
    if !state.open || state.tab != EndgameTab::GuildWar {
        return;
    }
    for (row, mut bg, mut border) in v.rows.iter_mut() {
        let sel = row.0 == state.stronghold_sel;
        bg.0 = if sel { ROW_SEL } else { ROW_BG };
        *border = BorderColor::all(if sel { GOLD } else { PURPLE });
    }
    for (title, mut t) in v.titles.iter_mut() {
        let id = StrongholdId::ALL[title.0];
        let prio = if state.priority_target == Some(id) {
            "  [PRIORITY]"
        } else {
            ""
        };
        set_text(&mut t, &format!("{}  -  {}{prio}", id.name(), id.place()));
    }
    for (meta, mut t) in v.metas.iter_mut() {
        let id = StrongholdId::ALL[meta.0];
        let slot = state.strongholds[meta.0];
        let holder = state.stronghold_holder(id, &group);
        let holder_name = state.sovereign_name(holder, &group);
        set_text(
            &mut t,
            &format!(
                "Sovereign: {holder_name}  |  {}: {}%  |  Stipend: +{} Reserve",
                id.structure_label(),
                slot.integrity,
                id.stipend_reserve()
            ),
        );
    }
    for (bar, mut node, mut bg) in v.bars.iter_mut() {
        let slot = state.strongholds[bar.0];
        let rel = state.relation_for(slot.holder, &group);
        let want = Val::Percent(f32::from(slot.integrity));
        if node.width != want {
            node.width = want;
        }
        bg.0 = match rel {
            WarRelation::YourGroup => GOLD,
            WarRelation::Ally => ALLY,
            WarRelation::Neutral => STEEL,
            WarRelation::Enemy => ENEMY,
        };
    }
    for (badge, mut bg, mut border) in v.badges.iter_mut() {
        let slot = state.strongholds[badge.0];
        let (fill, edge, _) = state.relation_for(slot.holder, &group).colors();
        bg.0 = fill;
        *border = BorderColor::all(edge);
    }
    for (bt, mut t, mut color) in v.badge_texts.iter_mut() {
        let slot = state.strongholds[bt.0];
        let rel = state.relation_for(slot.holder, &group);
        let (_, _, tc) = rel.colors();
        set_text(&mut t, rel.label());
        color.0 = tc;
    }
    let sel_id = state.selected_stronghold();
    let dmg = state.assault_damage(sel_id, &group);
    let allies = EndgameState::allied_peer_count(&group);
    let detail_str = format!(
        "{}\nAssault Power: {dmg}% per Rally (Roster: {}, Allies: {allies})  |  Officer Orders: {}",
        sel_id.summary(),
        group.roster.len(),
        if can_issue_war_orders(group.your_rank()) {
            "Cleared"
        } else {
            "Officer Rank Required"
        }
    );
    for mut t in v.detail.iter_mut() {
        set_text(&mut t, &detail_str);
    }
}

type ExpeditionRowQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static ExpeditionRow,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
    ),
    Without<ExpeditionStatusBadge>,
>;

type ExpeditionTitleQ<'w, 's> = Query<
    'w,
    's,
    (&'static ExpeditionTitleText, &'static mut Text),
    (
        Without<ExpeditionMetaText>,
        Without<ExpeditionStatusText>,
        Without<ExpeditionBriefText>,
        Without<ExpeditionRewardsText>,
        Without<ExpeditionReportText>,
    ),
>;

type ExpeditionMetaQ<'w, 's> = Query<
    'w,
    's,
    (&'static ExpeditionMetaText, &'static mut Text),
    (
        Without<ExpeditionTitleText>,
        Without<ExpeditionStatusText>,
        Without<ExpeditionBriefText>,
        Without<ExpeditionRewardsText>,
        Without<ExpeditionReportText>,
    ),
>;

type ExpeditionStatusBadgeQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static ExpeditionStatusBadge,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
    ),
    Without<ExpeditionRow>,
>;

type ExpeditionStatusTextQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static ExpeditionStatusText,
        &'static mut Text,
        &'static mut TextColor,
    ),
    (
        Without<ExpeditionTitleText>,
        Without<ExpeditionMetaText>,
        Without<ExpeditionBriefText>,
        Without<ExpeditionRewardsText>,
        Without<ExpeditionReportText>,
    ),
>;

type ExpeditionBriefQ<'w, 's> = Query<
    'w,
    's,
    &'static mut Text,
    (
        With<ExpeditionBriefText>,
        Without<ExpeditionTitleText>,
        Without<ExpeditionMetaText>,
        Without<ExpeditionStatusText>,
        Without<ExpeditionRewardsText>,
        Without<ExpeditionReportText>,
    ),
>;

type ExpeditionRewardsQ<'w, 's> = Query<
    'w,
    's,
    &'static mut Text,
    (
        With<ExpeditionRewardsText>,
        Without<ExpeditionTitleText>,
        Without<ExpeditionMetaText>,
        Without<ExpeditionStatusText>,
        Without<ExpeditionBriefText>,
        Without<ExpeditionReportText>,
    ),
>;

type ExpeditionReportQ<'w, 's> = Query<
    'w,
    's,
    &'static mut Text,
    (
        With<ExpeditionReportText>,
        Without<ExpeditionTitleText>,
        Without<ExpeditionMetaText>,
        Without<ExpeditionStatusText>,
        Without<ExpeditionBriefText>,
        Without<ExpeditionRewardsText>,
    ),
>;

#[derive(bevy::ecs::system::SystemParam)]
struct ExpeditionViews<'w, 's> {
    rows: ExpeditionRowQ<'w, 's>,
    titles: ExpeditionTitleQ<'w, 's>,
    metas: ExpeditionMetaQ<'w, 's>,
    badges: ExpeditionStatusBadgeQ<'w, 's>,
    badge_texts: ExpeditionStatusTextQ<'w, 's>,
    brief: ExpeditionBriefQ<'w, 's>,
    rewards: ExpeditionRewardsQ<'w, 's>,
    report: ExpeditionReportQ<'w, 's>,
}

fn sync_expedition_ui(state: Res<EndgameState>, mut v: ExpeditionViews) {
    if !state.open || state.tab != EndgameTab::Expeditions {
        return;
    }
    for (row, mut bg, mut border) in v.rows.iter_mut() {
        let sel = row.0 == state.expedition_sel;
        bg.0 = if sel { ROW_SEL } else { ROW_BG };
        *border = BorderColor::all(if sel { GOLD } else { PURPLE });
    }
    for (title, mut t) in v.titles.iter_mut() {
        let id = ExpeditionId::ALL[title.0];
        set_text(&mut t, &format!("{}  -  {}", id.name(), id.tier_label()));
    }
    for (meta, mut t) in v.metas.iter_mut() {
        let id = ExpeditionId::ALL[meta.0];
        set_text(
            &mut t,
            &format!(
                "Private Group Instance  |  {}  |  Boss: {}",
                id.place(),
                id.boss_name()
            ),
        );
    }
    for (badge, mut bg, mut border) in v.badges.iter_mut() {
        let cleared = state.expeditions[badge.0].weekly_cleared;
        bg.0 = if cleared { ALLY_BG } else { BTN_OFF };
        *border = BorderColor::all(if cleared { ALLY } else { STEEL });
    }
    for (bt, mut t, mut color) in v.badge_texts.iter_mut() {
        let prog = state.expeditions[bt.0];
        if prog.weekly_cleared {
            set_text(&mut t, &format!("Cleared ({}x)", prog.total_clears));
            color.0 = ALLY;
        } else {
            set_text(&mut t, "0/1 Weekly Clear");
            color.0 = TEXT_MAIN;
        }
    }
    let sel_id = state.selected_expedition();
    let prog = state.expeditions[sel_id.index()];
    for mut t in v.brief.iter_mut() {
        set_text(&mut t, sel_id.encounter_brief());
    }
    let reward_line = if prog.weekly_cleared {
        format!(
            "Weekly Clear Complete ({}/3 Instances)  |  Practice Run: +{PRACTICE_RUN_RESERVE} Reserve, +1 Salvage Crate",
            state.weekly_clears_count()
        )
    } else {
        format!(
            "Weekly Clear Reward: +{} Reserve, +{} Temper Shards, +{} Salvage Crates",
            sel_id.reserve_reward(),
            sel_id.temper_shards(),
            sel_id.salvage_crates()
        )
    };
    for mut t in v.rewards.iter_mut() {
        set_text(&mut t, &reward_line);
    }
    for mut t in v.report.iter_mut() {
        set_text(&mut t, &state.last_expedition_report);
    }
}

type StandingTextQ<'w, 's> = Query<
    'w,
    's,
    (&'static StandingRowText, &'static mut Text),
    (Without<StandingBadgeText>, Without<ChronicleLine>),
>;

type StandingBadgeQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static StandingBadge,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
    ),
>;

type StandingBadgeTextQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static StandingBadgeText,
        &'static mut Text,
        &'static mut TextColor,
    ),
    (Without<StandingRowText>, Without<ChronicleLine>),
>;

type ChronicleQ<'w, 's> = Query<
    'w,
    's,
    (&'static ChronicleLine, &'static mut Text),
    (Without<StandingRowText>, Without<StandingBadgeText>),
>;

#[derive(bevy::ecs::system::SystemParam)]
struct RightPaneViews<'w, 's> {
    standing_texts: StandingTextQ<'w, 's>,
    standing_badges: StandingBadgeQ<'w, 's>,
    standing_badge_texts: StandingBadgeTextQ<'w, 's>,
    chronicle: ChronicleQ<'w, 's>,
}

fn sync_right_pane_ui(state: Res<EndgameState>, group: Res<GroupState>, mut v: RightPaneViews) {
    if !state.open {
        return;
    }
    let rows = state.standings(&group);
    for (st, mut t) in v.standing_texts.iter_mut() {
        if let Some(row) = rows.get(st.0) {
            set_text(
                &mut t,
                &format!(
                    "#{} {} ({} held) - {} pts",
                    st.0 + 1,
                    row.name,
                    row.strongholds_held,
                    row.points
                ),
            );
        } else {
            set_text(&mut t, "");
        }
    }
    for (sb, mut bg, mut border) in v.standing_badges.iter_mut() {
        if let Some(row) = rows.get(sb.0) {
            let (fill, edge, _) = row.relation.colors();
            bg.0 = fill;
            *border = BorderColor::all(edge);
        }
    }
    for (sbt, mut t, mut color) in v.standing_badge_texts.iter_mut() {
        if let Some(row) = rows.get(sbt.0) {
            let (_, _, tc) = row.relation.colors();
            set_text(&mut t, row.relation.short_tag());
            color.0 = tc;
        } else {
            set_text(&mut t, "");
        }
    }
    for (cl, mut t) in v.chronicle.iter_mut() {
        if let Some(entry) = state.chronicle.get(cl.0) {
            set_text(&mut t, &format!("[{}] {}", stamp(entry.at), entry.line));
        } else if cl.0 == 0 && state.chronicle.is_empty() {
            set_text(
                &mut t,
                "No war or expedition actions recorded yet this week.",
            );
        } else {
            set_text(&mut t, "");
        }
    }
}

type DeployNoticeQ<'w, 's> = Query<
    'w,
    's,
    &'static mut Text,
    (
        With<EndgameNoticeText>,
        Without<RallyAssaultBtnText>,
        Without<LaunchExpeditionBtnText>,
    ),
>;
type DeployRallyBtnQ<'w, 's> = Query<
    'w,
    's,
    (&'static mut BackgroundColor, &'static mut BorderColor),
    (With<RallyAssaultBtn>, Without<LaunchExpeditionBtn>),
>;
type DeployRallyTxtQ<'w, 's> = Query<
    'w,
    's,
    (&'static mut Text, &'static mut TextColor),
    (
        With<RallyAssaultBtnText>,
        Without<EndgameNoticeText>,
        Without<LaunchExpeditionBtnText>,
    ),
>;
type DeployLaunchBtnQ<'w, 's> = Query<
    'w,
    's,
    (&'static mut BackgroundColor, &'static mut BorderColor),
    (With<LaunchExpeditionBtn>, Without<RallyAssaultBtn>),
>;
type DeployLaunchTxtQ<'w, 's> = Query<
    'w,
    's,
    (&'static mut Text, &'static mut TextColor),
    (
        With<LaunchExpeditionBtnText>,
        Without<EndgameNoticeText>,
        Without<RallyAssaultBtnText>,
    ),
>;

#[derive(bevy::ecs::system::SystemParam)]
struct DeployLockViews<'w, 's> {
    quests: Option<Res<'w, StartingQuestState>>,
    skills: Option<Res<'w, crate::skill_xp::SkillXp>>,
    arena: Option<Res<'w, crate::endgame_arena::EndgameArenaState>>,
    notice: DeployNoticeQ<'w, 's>,
    rally_btn: DeployRallyBtnQ<'w, 's>,
    rally_txt: DeployRallyTxtQ<'w, 's>,
    launch_btn: DeployLaunchBtnQ<'w, 's>,
    launch_txt: DeployLaunchTxtQ<'w, 's>,
}

fn sync_deploy_gate_ui(state: Res<EndgameState>, mut v: DeployLockViews) {
    if !state.open {
        return;
    }
    let unlocked =
        crate::endgame_arena::endgame_deployment_unlocked(v.quests.as_deref(), v.skills.as_deref());
    let busy = v.arena.as_deref().is_some_and(|a| a.is_active());

    if !unlocked {
        for mut t in &mut v.notice {
            set_text(&mut t, crate::endgame_arena::DEPLOY_LOCK_BANNER);
        }
    }

    let (r_bg, r_bd, r_label, r_col) = if !unlocked {
        (
            BTN_OFF,
            STEEL,
            crate::endgame_arena::LOCKED_BTN_LABEL,
            TEXT_DIM,
        )
    } else if busy {
        (BTN_OFF, STEEL, "Encounter Active", TEXT_DIM)
    } else {
        (ENEMY_BG, ENEMY, "Deploy Assault [Space]", TEXT_MAIN)
    };
    for (mut bg, mut bd) in &mut v.rally_btn {
        bg.0 = r_bg;
        *bd = BorderColor::all(r_bd);
    }
    for (mut t, mut c) in &mut v.rally_txt {
        set_text(&mut t, r_label);
        c.0 = r_col;
    }

    let (l_bg, l_bd, l_label, l_col) = if !unlocked {
        (
            BTN_OFF,
            STEEL,
            crate::endgame_arena::LOCKED_BTN_LABEL,
            TEXT_DIM,
        )
    } else if busy {
        (BTN_OFF, STEEL, "Encounter Active", TEXT_DIM)
    } else {
        (PURPLE_DEEP, GOLD, "Deploy Expedition [Space]", GOLD_SOFT)
    };
    for (mut bg, mut bd) in &mut v.launch_btn {
        bg.0 = l_bg;
        *bd = BorderColor::all(l_bd);
    }
    for (mut t, mut c) in &mut v.launch_txt {
        set_text(&mut t, l_label);
        c.0 = l_col;
    }
}

fn endgame_persist(mut state: ResMut<EndgameState>, store: Res<EndgameStore>) {
    if state.dirty {
        state.dirty = false;
        store.save(&state);
    }
}

fn endgame_save_on_exit(
    state: Res<EndgameState>,
    store: Res<EndgameStore>,
    mut exits: MessageReader<AppExit>,
) {
    if exits.read().next().is_some() {
        store.save(&state);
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

// --- Plugin --------------------------------------------------------------------------------------

pub struct EndgameLoopPlugin;

impl Plugin for EndgameLoopPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EndgameState>()
            .init_resource::<EndgameStore>()
            .add_systems(Startup, spawn_endgame_ui)
            .add_systems(PreUpdate, endgame_keys.after(bevy::input::InputSystems))
            .add_systems(
                Update,
                (
                    endgame_load,
                    endgame_clicks,
                    sync_endgame_frame,
                    sync_stronghold_ui,
                    sync_expedition_ui,
                    sync_right_pane_ui,
                    sync_deploy_gate_ui,
                    endgame_persist,
                )
                    .chain(),
            )
            .add_systems(Last, endgame_save_on_exit);
    }
}

// --- Unit Tests ----------------------------------------------------------------------------------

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
                crate::guild_command_deck::GuildCommandDeckPlugin,
                EndgameLoopPlugin,
            ))
            .insert_resource(crate::local_settings::LocalSettingsState {
                inner: shared::local_settings::LocalSettings::peace_defaults(),
                dirty: false,
            })
            .init_resource::<PlayerLineage>()
            .init_resource::<StartingQuestState>()
            .init_resource::<HouseLabel>()
            .init_resource::<HumanInventory>()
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

    fn founded_group(peoples: PeoplesId) -> GroupState {
        let mut g = GroupState::default();
        g.found(peoples, "Sherif", 1_700_000_000);
        g
    }

    #[test]
    fn el1_copy_is_grounded_in_canon() {
        let mut g = founded_group(PeoplesId::Human);
        let mut s = EndgameState::default();
        s.complete_rally_assault(StrongholdId::CrystalSpiresCitadel, &mut g, 1_700_000_100);
        s.complete_expedition(ExpeditionId::ThresholdSentryVault, &mut g, 1_700_000_200);
        for line in all_copy(&s, &g) {
            let low = line.to_lowercase();
            for bad in FORBIDDEN_COPY {
                assert!(
                    !low.contains(bad),
                    "forbidden copy {bad:?} found in {line:?}"
                );
            }
        }
    }

    #[test]
    fn el1_standings_never_duplicate_own_group_across_all_peoples() {
        for peoples in [
            PeoplesId::Human,
            PeoplesId::Ambrosian,
            PeoplesId::Cydruid,
            PeoplesId::Quellorian,
            PeoplesId::Draek,
        ] {
            let g = founded_group(peoples);
            let s = EndgameState::default();
            let rows = s.standings(&g);
            assert_eq!(rows.len(), STANDING_SLOTS);
            let you_count = rows
                .iter()
                .filter(|r| r.sovereign == Sovereign::YourGroup)
                .count();
            assert_eq!(
                you_count, 1,
                "expected exactly 1 YourGroup row for {peoples:?}"
            );
            let mut names = std::collections::HashSet::new();
            for row in &rows {
                assert!(
                    names.insert(row.name.clone()),
                    "duplicate group name {:?} in standings for {peoples:?}",
                    row.name
                );
            }
        }
    }

    #[test]
    fn el1_rally_assault_capture_credits_sovereign_reserve_and_chronicle() {
        let mut g = founded_group(PeoplesId::Human);
        let start_treasury = g.treasury;
        let mut s = EndgameState::default();
        let target = StrongholdId::CrystalSpiresCitadel;

        let mut captured = false;
        for step in 0..5 {
            assert!(s.complete_rally_assault(target, &mut g, 1_700_000_100 + step * 10));
            if s.stronghold_holder(target, &g) == Sovereign::YourGroup {
                captured = true;
                break;
            }
        }
        assert!(captured, "stronghold should be captured within 5 assaults");
        assert_eq!(s.strongholds[target.index()].integrity, CAPTURED_INTEGRITY);
        assert_eq!(g.treasury, start_treasury + target.stipend_reserve());
        assert_eq!(s.stronghold_captures, 1);
        assert!(s.your_war_points >= CAPTURE_BONUS_POINTS + ASSAULT_POINTS);
        assert!(!s.chronicle.is_empty());
        assert!(s.chronicle[0]
            .line
            .contains("Captured Crystal Spires Citadel"));
        assert!(!s.complete_rally_assault(target, &mut g, 1_700_000_500));
    }

    #[test]
    fn el1_fortify_pillar_repairs_own_stronghold_and_credits_stipend() {
        let mut g = founded_group(PeoplesId::Human);
        let mut s = EndgameState::default();
        let target = StrongholdId::CrystalSpiresCitadel;
        assert!(!s.fortify_stronghold(target, &mut g, 1_700_000_100));

        while s.stronghold_holder(target, &g) != Sovereign::YourGroup {
            assert!(s.complete_rally_assault(target, &mut g, 1_700_000_200));
        }
        let treasury_after_capture = g.treasury;
        assert!(s.fortify_stronghold(target, &mut g, 1_700_000_300));
        assert_eq!(
            s.strongholds[target.index()].integrity,
            CAPTURED_INTEGRITY + FORTIFY_REPAIR
        );
        assert_eq!(g.treasury, treasury_after_capture + FORTIFY_OWN_STIPEND);
    }

    #[test]
    fn el1_priority_war_target_checks_live_rank() {
        let mut g = founded_group(PeoplesId::Human);
        let mut s = EndgameState::default();

        assert_eq!(g.your_rank(), GroupRank::Leader);
        assert!(s.set_priority_target(StrongholdId::ThresholdRelayShelf, &g, 1_700_000_100));
        assert_eq!(s.priority_target, Some(StrongholdId::ThresholdRelayShelf));

        if let Some(me) = g.roster.iter_mut().find(|m| m.you) {
            me.rank = GroupRank::Member;
        }
        assert_eq!(g.your_rank(), GroupRank::Member);
        assert!(!s.set_priority_target(StrongholdId::StaveholdGate, &g, 1_700_000_200));
        assert_eq!(s.priority_target, Some(StrongholdId::ThresholdRelayShelf));
        assert!(s.notice.contains("Member"));
    }

    #[test]
    fn el1_expedition_weekly_clear_and_practice_run_payouts() {
        let mut g = founded_group(PeoplesId::Human);
        let start_treasury = g.treasury;
        let mut s = EndgameState::default();
        let exp = ExpeditionId::ThresholdSentryVault;

        assert!(s.complete_expedition(exp, &mut g, 1_700_000_100));
        assert!(s.expeditions[exp.index()].weekly_cleared);
        assert_eq!(s.expeditions[exp.index()].total_clears, 1);
        assert_eq!(g.treasury, start_treasury + exp.reserve_reward());
        assert_eq!(s.temper_shards, exp.temper_shards());
        assert_eq!(s.salvage_crates, exp.salvage_crates());
        assert_eq!(s.weekly_clears_count(), 1);
        assert!(s.chronicle[0].line.contains("Weekly Clear"));

        let before_practice = g.treasury;
        assert!(s.complete_expedition(exp, &mut g, 1_700_000_200));
        assert_eq!(s.expeditions[exp.index()].total_clears, 2);
        assert_eq!(g.treasury, before_practice + PRACTICE_RUN_RESERVE);
        assert_eq!(s.temper_shards, exp.temper_shards());
        assert_eq!(s.salvage_crates, exp.salvage_crates() + 1);
        assert!(s.chronicle[0].line.contains("Practice Run"));
        assert!(s.chronicle[0].at > s.chronicle[1].at);
    }

    #[test]
    fn el1_persistence_roundtrip_and_unknown_id_resilience() {
        let dir = std::env::temp_dir().join(format!(
            "powrush_el1_test_{}_{}",
            std::process::id(),
            now_unix()
        ));
        let path = dir.join(ENDGAME_FILE);
        let store = EndgameStore(EndgameStoreTarget::File(path.clone()));

        let mut g = founded_group(PeoplesId::Human);
        let mut s = EndgameState::default();
        s.set_priority_target(StrongholdId::CrystalSpiresCitadel, &g, 1_700_000_100);
        s.complete_rally_assault(StrongholdId::CrystalSpiresCitadel, &mut g, 1_700_000_110);
        s.complete_expedition(ExpeditionId::StaveholdPackHunt, &mut g, 1_700_000_120);
        store.save(&s);

        let mut saved = store.load().expect("load saved json");
        saved.strongholds.push(StrongholdSave {
            id: "unknown_stronghold_xyz".into(),
            holder: "ghost_faction".into(),
            integrity: 12,
        });
        saved.expeditions.push(ExpeditionSave {
            id: "unknown_instance_xyz".into(),
            weekly_cleared: true,
            total_clears: 99,
        });
        let raw = serde_json::to_string_pretty(&saved).expect("serialize");
        std::fs::write(&path, raw).expect("write mutated json");

        let mut restored = EndgameState::default();
        restored.apply_save(&store.load().expect("reload mutated json"));
        assert_eq!(restored.your_war_points, s.your_war_points);
        assert_eq!(
            restored.priority_target,
            Some(StrongholdId::CrystalSpiresCitadel)
        );
        assert!(restored.expeditions[ExpeditionId::StaveholdPackHunt.index()].weekly_cleared);
        assert_eq!(restored.temper_shards, s.temper_shards);
        assert_eq!(restored.salvage_crates, s.salvage_crates);
        assert_eq!(restored.chronicle.len(), s.chronicle.len());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn el1_store_is_disabled_in_tests_by_default() {
        let store = EndgameStore::default();
        assert!(matches!(store.0, EndgameStoreTarget::Disabled));
    }

    #[test]
    fn el1_panel_keys_modal_guards_and_keybind_yield() {
        let mut app = harness();

        tap(&mut app, ENDGAME_KEY);
        assert!(app.world().resource::<EndgameState>().open);

        tap(&mut app, KeyCode::Tab);
        assert_eq!(
            app.world().resource::<EndgameState>().tab,
            EndgameTab::Expeditions
        );

        // ENDGAME-ARENA-1: Space on a fresh Level-1 recruit does NOT instantly complete
        // an expedition inside the menu — deployment requires Sanctuary Muster or Level 2
        // and victory is earned only in live 3D arena combat.
        tap(&mut app, KeyCode::Space);
        assert_eq!(
            app.world().resource::<EndgameState>().weekly_clears_count(),
            0
        );
        assert_eq!(
            app.world().resource::<EndgameState>().notice,
            crate::endgame_arena::DEPLOY_LOCK_BANNER
        );

        // UI-MODAL-ESC-1: opening Inventory closes War & Endgame, and = over
        // Inventory opens War & Endgame and closes Inventory.
        app.world_mut().resource_mut::<HumanInventory>().open = true;
        app.update();
        assert!(!app.world().resource::<EndgameState>().open);
        assert!(app.world().resource::<HumanInventory>().open);
        tap(&mut app, ENDGAME_KEY);
        assert!(app.world().resource::<EndgameState>().open);
        assert!(!app.world().resource::<HumanInventory>().open);
        app.world_mut().resource_mut::<HumanInventory>().open = false;
        app.update();

        tap(&mut app, GROUP_KEY);
        assert!(app.world().resource::<GroupState>().open);
        tap(&mut app, ENDGAME_KEY);
        assert!(app.world().resource::<EndgameState>().open);
        assert!(!app.world().resource::<GroupState>().open);

        tap(&mut app, KeyCode::Escape);
        assert!(!app.world().resource::<EndgameState>().open);

        assert!(!endgame_key_claimed(
            app.world().resource::<crate::keybind_remap::KeybindMap>()
        ));
        // WORLD-ART-HERO-1: idle Keybinds panel is replaced by War & Endgame; active keybind capture still blocks.
        app.world_mut().resource_mut::<KeybindPanel>().open = true;
        app.world_mut().resource_mut::<KeybindPanel>().capture =
            crate::keybind_remap::CaptureState::Listening(
                crate::keybind_remap::KeybindAction::ToggleKeybinds,
            );
        app.update();
        tap(&mut app, ENDGAME_KEY);
        assert!(!app.world().resource::<EndgameState>().open);
        app.world_mut().resource_mut::<KeybindPanel>().capture =
            crate::keybind_remap::CaptureState::Idle;
        app.update();
        tap(&mut app, ENDGAME_KEY);
        assert!(app.world().resource::<EndgameState>().open);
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
    fn el1_equal_key_has_no_other_reader_in_client_src() {
        let src_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = Vec::new();
        collect_rs(&src_dir, &mut files);
        assert!(
            files.iter().any(|p| p.parent() != Some(src_dir.as_path())),
            "recursive walk should reach client/src subdirectories"
        );
        let mut hits = Vec::new();
        for path in files {
            if path.file_name().is_some_and(|n| n != "endgame_loop.rs") {
                let text = std::fs::read_to_string(&path).expect("read source");
                if text.contains("KeyCode::Equal") {
                    hits.push(path);
                }
            }
        }
        assert!(hits.is_empty(), "KeyCode::Equal already read in: {hits:?}");
    }
}
