//! GUILD-GROUP-UNIFIED-1: one unified group system with real-time diplomacy
//! (Merge 91, Phase C Card 1).
//!
//! Sherif ruled on 2026-12-16 (t3256u) that guilds, corporations, clans and gangs are one group
//! system, run like Conquer Online's guilds but better, and that groups manage their own
//! diplomacy in real time. The charter style (Guild, Corporation, Clan, Gang) is a role-play
//! label only, with the same mechanics underneath (docs/design/WORLD_BIOMES_INSTANCES_AND_WARS.md
//! section 3.1). This card lays the client foundation: charter style, the Leader / Deputy /
//! Lieutenant / Member rank ladder, a shared roster, a shared Reserve treasury, and Ally /
//! Neutral / Enemy stances toward four canon-grounded peer groups, with a timestamped log.
//!
//! The apostrophe key opens and closes the Group panel. G is the sash / resonance key and U, K
//! and L have live readers, while the apostrophe has no keyboard reader anywhere in client/src
//! and has no keyboard reader anywhere in client/src. It is not in the Keybinds supported-key
//! list today. Like the Codex's X and the World Map's Y, the panel checks the live Keybinds map
//! and yields the apostrophe if it is ever bound to an action. Everything is local and offline (Online
//! grey) and persists in powrush_guild_group.json. The Command Deck stays locked until the Phase C
//! Command Deck progression (GUILD-COMMAND-UNLOCK-1) earns it. Each starting people sees four
//! other canon peer groups and never its own, with starting stances from the starting areas.

use bevy::prelude::*;
use bevy::ui::Pressed;
use serde::{Deserialize, Serialize};

use crate::codex_bestiary::CodexState;
use crate::keybind_remap::KeybindPanel;
use crate::map_minimap::MapState;
use crate::player_lineage::PlayerLineage;
use crate::racial_starters::RacialIntroState;
use crate::starting_quests::{PeoplesId, StartingQuestState};
use crate::title_screen::{HouseLabel, LaunchDoor};
use crate::ui_above_world::LIVED_UI_Z_LEDGER;
use crate::guild_substyle as gs;
use crate::ui_kit;

// --- Regal palette (matches codex_bestiary.rs and npc_dialogue_portrait.rs) ----------------------

const PANEL_BG: Color = Color::srgb(0.045, 0.035, 0.090);
const INSET_BG: Color = Color::srgb(0.075, 0.055, 0.140);
const ROW_BG: Color = Color::srgb(0.095, 0.070, 0.175);
const GOLD: Color = Color::srgb(0.86, 0.70, 0.32);
const GOLD_SOFT: Color = Color::srgb(0.95, 0.84, 0.54);
const PURPLE: Color = Color::srgb(0.55, 0.36, 0.86);
const PURPLE_DEEP: Color = Color::srgb(0.26, 0.12, 0.46);
const PURPLE_BTN: Color = Color::srgb(0.22, 0.10, 0.36);
const TEXT_MAIN: Color = Color::srgb(0.95, 0.93, 0.99);
const TEXT_DIM: Color = Color::srgb(0.74, 0.70, 0.86);
const SCRIM: Color = Color::srgba(0.01, 0.01, 0.03, 0.55);
/// Ally badge: emerald.
const ALLY: Color = Color::srgb(0.24, 0.74, 0.46);
/// Neutral badge: steel.
const STEEL: Color = Color::srgb(0.58, 0.62, 0.70);
/// Enemy badge: ruby.
const RUBY: Color = Color::srgb(0.82, 0.20, 0.30);
const BTN_OFF: Color = Color::srgb(0.12, 0.09, 0.18);

/// Hotkey that opens and closes the Group panel.
pub const GROUP_KEY: KeyCode = KeyCode::Quote;
/// Group file in the user dir.
pub const GROUP_FILE: &str = "powrush_guild_group.json";
/// Save schema version.
pub const GROUP_V: u16 = 1;
/// Panel title.
pub const PANEL_TITLE: &str = "Group";
/// Most diplomacy log entries kept (oldest drop first).
pub const LOG_CAP: usize = 24;
/// Most peer groups tracked.
pub const PEER_CAP: usize = 8;
/// Reserve moved by one Deposit or Withdraw.
pub const TREASURY_STEP: u32 = 10;
/// Starting shared treasury (Reserve).
pub const TREASURY_START: u32 = 250;
/// Starting personal Reserve.
pub const PURSE_START: u32 = 100;
/// Command Deck readiness line: the hook for GUILD-COMMAND-UNLOCK-1.
pub const COMMAND_DECK_STATUS: &str = "Command Deck: Locked — earn through group progression";
/// HUD badge text.
pub const BADGE_TEXT: &str = "['] Group";
/// Panel size, kept crisp at 1280x800 and clear of the minimap and quest tracker.
pub const PANEL_W: f32 = 920.0;
pub const PANEL_H: f32 = 580.0;

// --- Charter style -------------------------------------------------------------------------------

/// The role-play label of a group. Every style is one group system with the same mechanics.
/// Charter & Treasury line under the group name (UI-MODAL-ESC-1: in-world copy).
pub const CHARTER_STYLE_LINE: &str = "Charter seal marks your banner's tradition. Guild, Corporation, Clan and Gang hold equal standing across the Reach.";
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CharterStyle {
    #[default]
    Guild,
    Corporation,
    Clan,
    Gang,
}

impl CharterStyle {
    pub const ALL: [Self; 4] = [Self::Guild, Self::Corporation, Self::Clan, Self::Gang];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Guild => "Guild",
            Self::Corporation => "Corporation",
            Self::Clan => "Clan",
            Self::Gang => "Gang",
        }
    }

    /// The shared war-rules label (shared/guild_war.rs), so later cards read one kind.
    pub const fn kind(self) -> shared::guild_war::GuildKind {
        use shared::guild_war::GuildKind;
        match self {
            Self::Guild => GuildKind::Guild,
            Self::Corporation => GuildKind::Corporation,
            Self::Clan => GuildKind::Clan,
            Self::Gang => GuildKind::Gang,
        }
    }
}

// --- Ranks ---------------------------------------------------------------------------------------

/// Rank ladder, highest first. Ready for GUILD-COMMAND-DECK-1 rank-aware greetings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GroupRank {
    Leader,
    Deputy,
    Lieutenant,
    Member,
}

impl GroupRank {
    pub const ALL: [Self; 4] = [Self::Leader, Self::Deputy, Self::Lieutenant, Self::Member];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Leader => "Leader",
            Self::Deputy => "Deputy",
            Self::Lieutenant => "Lieutenant",
            Self::Member => "Member",
        }
    }

    /// Leaders and Deputies flip diplomacy in real time.
    pub const fn can_set_diplomacy(self) -> bool {
        matches!(self, Self::Leader | Self::Deputy)
    }

    /// Leaders and Deputies promote and demote.
    pub const fn can_manage_roster(self) -> bool {
        matches!(self, Self::Leader | Self::Deputy)
    }

    /// Leaders and Deputies withdraw from the treasury.
    pub const fn can_withdraw(self) -> bool {
        matches!(self, Self::Leader | Self::Deputy)
    }

    /// Leaders, Deputies and Lieutenants change the group style (GUILD-SUBSTYLE-1).
    pub const fn can_edit_style(self) -> bool {
        matches!(self, Self::Leader | Self::Deputy | Self::Lieutenant)
    }

    /// Leaders change the charter style.
    pub const fn can_edit_charter(self) -> bool {
        matches!(self, Self::Leader)
    }

    /// Leaders, Deputies and Lieutenants hold Command Deck clearance.
    pub const fn can_use_command_deck(self) -> bool {
        matches!(self, Self::Leader | Self::Deputy | Self::Lieutenant)
    }

    /// The rank one step up, never past Deputy (only a Leader holds Leader).
    pub const fn promoted(self) -> Self {
        match self {
            Self::Member => Self::Lieutenant,
            Self::Lieutenant => Self::Deputy,
            Self::Deputy | Self::Leader => self,
        }
    }

    /// The rank one step down, never below Member.
    pub const fn demoted(self) -> Self {
        match self {
            Self::Deputy => Self::Lieutenant,
            Self::Lieutenant => Self::Member,
            Self::Member | Self::Leader => self,
        }
    }

    /// Badge colour for the rank.
    pub const fn badge(self) -> Color {
        match self {
            Self::Leader => GOLD,
            Self::Deputy => GOLD_SOFT,
            Self::Lieutenant => PURPLE,
            Self::Member => STEEL,
        }
    }
}

/// True when `actor` may change `target`'s rank. Nobody changes the Leader; a Deputy only moves
/// ranks below Deputy, so a Deputy never promotes a Lieutenant to Deputy.
pub fn may_change_rank(actor: GroupRank, target: GroupRank, promote: bool) -> bool {
    if !actor.can_manage_roster() || target == GroupRank::Leader {
        return false;
    }
    if actor == GroupRank::Deputy
        && (target == GroupRank::Deputy || (promote && target == GroupRank::Lieutenant))
    {
        return false;
    }
    if promote {
        target.promoted() != target
    } else {
        target.demoted() != target
    }
}

// --- Diplomacy -----------------------------------------------------------------------------------

/// How your group stands toward a peer group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiplomacyStance {
    Ally,
    #[default]
    Neutral,
    Enemy,
}

impl DiplomacyStance {
    pub const ALL: [Self; 3] = [Self::Ally, Self::Neutral, Self::Enemy];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Ally => "Ally",
            Self::Neutral => "Neutral",
            Self::Enemy => "Enemy",
        }
    }

    /// Badge colour: emerald Ally, steel Neutral, ruby Enemy.
    pub const fn badge(self) -> Color {
        match self {
            Self::Ally => ALLY,
            Self::Neutral => STEEL,
            Self::Enemy => RUBY,
        }
    }

    /// Next stance in the cycle Ally, Neutral, Enemy.
    pub const fn next(self) -> Self {
        match self {
            Self::Ally => Self::Neutral,
            Self::Neutral => Self::Enemy,
            Self::Enemy => Self::Ally,
        }
    }

    /// The log line for setting this stance toward `peer`.
    pub fn log_line(self, peer: &str) -> String {
        match self {
            Self::Ally => format!("Declared Ally with {peer}"),
            Self::Neutral => format!("Set Neutral stance toward {peer}"),
            Self::Enemy => format!("Declared Enemy stance toward {peer}"),
        }
    }

    /// The shared war-rules relation (shared/guild_war.rs) this stance reads as.
    pub const fn relation(self) -> shared::guild_war::Relation {
        use shared::guild_war::Relation;
        match self {
            Self::Ally => Relation::Allied,
            Self::Neutral => Relation::Neutral,
            Self::Enemy => Relation::Hostile,
        }
    }
}

/// The four canon-grounded local peer groups for offline play.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PeerId {
    IndependentEarthCoalition,
    CydruidsOfHeartwood,
    QuellorianAlliance,
    DraekDominion,
    PrismChoir,
}

/// How many peer groups the Diplomacy tab lists for every starting people.
pub const PEER_SLOTS: usize = 4;

impl PeerId {
    /// The peer pool. Your own group is never in your peer list (see `peers_for`).
    pub const ALL: [Self; 5] = [
        Self::IndependentEarthCoalition,
        Self::CydruidsOfHeartwood,
        Self::QuellorianAlliance,
        Self::DraekDominion,
        Self::PrismChoir,
    ];

    pub const fn index(self) -> usize {
        match self {
            Self::IndependentEarthCoalition => 0,
            Self::CydruidsOfHeartwood => 1,
            Self::QuellorianAlliance => 2,
            Self::DraekDominion => 3,
            Self::PrismChoir => 4,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::IndependentEarthCoalition => "Independent Earth Coalition",
            Self::CydruidsOfHeartwood => "Cydruids of Heartwood",
            Self::QuellorianAlliance => "Quellorian Alliance",
            Self::DraekDominion => "Draek Dominion",
            Self::PrismChoir => "Prism Choir",
        }
    }

    pub const fn charter(self) -> CharterStyle {
        match self {
            Self::IndependentEarthCoalition => CharterStyle::Guild,
            Self::CydruidsOfHeartwood => CharterStyle::Clan,
            Self::QuellorianAlliance => CharterStyle::Corporation,
            Self::DraekDominion => CharterStyle::Gang,
            Self::PrismChoir => CharterStyle::Clan,
        }
    }

    /// Where the peer group is based.
    pub const fn home(self) -> &'static str {
        match self {
            Self::IndependentEarthCoalition => "Sanctuary Prime, Coalition Reach",
            Self::CydruidsOfHeartwood => "Verdant Heartwood",
            Self::QuellorianAlliance => "The Threshold",
            Self::DraekDominion => "Abyssal Depths",
            Self::PrismChoir => "Sanctuary Prime, well-from-above",
        }
    }

    /// The peer group that is your own founded group, if it is in the pool.
    pub const fn own_group(p: PeoplesId) -> Option<Self> {
        match p {
            PeoplesId::Human | PeoplesId::Ambrosian => None,
            PeoplesId::Cydruid => Some(Self::CydruidsOfHeartwood),
            PeoplesId::Quellorian => Some(Self::QuellorianAlliance),
            PeoplesId::Draek => Some(Self::DraekDominion),
        }
    }
}

/// One timestamped diplomacy log entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiplomacyLogEntry {
    /// Unix seconds when the entry was written.
    pub at: u64,
    pub line: String,
}

/// "HH:MM" UTC stamp for a log entry.
pub fn stamp(at: u64) -> String {
    let day = at % 86_400;
    format!("{:02}:{:02}", day / 3_600, (day % 3_600) / 60)
}

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

// --- Roster --------------------------------------------------------------------------------------

/// One roster row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RosterMember {
    pub name: String,
    pub rank: GroupRank,
    /// Role shown on the roster.
    pub role: String,
    pub contribution: u32,
    /// True for the local player.
    #[serde(default)]
    pub you: bool,
}

/// The four peer groups shown to a starting people: the pool without your own group.
/// Human and Ambrosian groups are "Coalition Reach", which is not in the pool, so
/// they see the four base peers and not Prism Choir.
pub fn peers_for(p: PeoplesId) -> [PeerId; PEER_SLOTS] {
    let own = PeerId::own_group(p);
    let mut out = [PeerId::IndependentEarthCoalition; PEER_SLOTS];
    let mut n = 0;
    for peer in PeerId::ALL {
        if Some(peer) == own || n == PEER_SLOTS {
            continue;
        }
        if own.is_none() && peer == PeerId::PrismChoir {
            continue;
        }
        out[n] = peer;
        n += 1;
    }
    out
}

/// Starting stance of people `p`'s group toward `peer`, grounded in canon:
/// Humans and Cydruids are independent Peoples allied by need, and the Draek
/// Dominion contends with the Coalition and the Quellorian Alliance.
pub const fn starting_stance(p: PeoplesId, peer: PeerId) -> DiplomacyStance {
    use DiplomacyStance::{Ally, Enemy, Neutral};
    match (PeerId::own_group(p), peer) {
        (Some(PeerId::CydruidsOfHeartwood), PeerId::CydruidsOfHeartwood)
        | (Some(PeerId::QuellorianAlliance), PeerId::QuellorianAlliance)
        | (Some(PeerId::DraekDominion), PeerId::DraekDominion) => Neutral,
        _ => match (p, peer) {
            (_, PeerId::PrismChoir) => Neutral,
            (PeoplesId::Human | PeoplesId::Ambrosian, PeerId::IndependentEarthCoalition) => Ally,
            (PeoplesId::Human | PeoplesId::Ambrosian, PeerId::DraekDominion) => Enemy,
            (PeoplesId::Human | PeoplesId::Ambrosian, _) => Neutral,
            (PeoplesId::Cydruid, PeerId::DraekDominion) => Enemy,
            (PeoplesId::Cydruid, _) => Neutral,
            (PeoplesId::Quellorian, PeerId::IndependentEarthCoalition) => Ally,
            (PeoplesId::Quellorian, PeerId::DraekDominion) => Enemy,
            (PeoplesId::Quellorian, _) => Neutral,
            (PeoplesId::Draek, PeerId::CydruidsOfHeartwood) => Neutral,
            (PeoplesId::Draek, _) => Enemy,
        },
    }
}

/// Stable save key for a starting people.
pub const fn peoples_key(p: PeoplesId) -> &'static str {
    match p {
        PeoplesId::Human => "human",
        PeoplesId::Cydruid => "cydruid",
        PeoplesId::Quellorian => "quellorian",
        PeoplesId::Draek => "draek",
        PeoplesId::Ambrosian => "ambrosian",
    }
}

fn peoples_from_key(k: &str) -> Option<PeoplesId> {
    PeoplesId::ALL.into_iter().find(|p| peoples_key(*p) == k)
}

/// Default group name for a starting people, grounded in canon places and peoples.
pub const fn default_group_name(p: PeoplesId) -> &'static str {
    match p {
        PeoplesId::Human | PeoplesId::Ambrosian => "Coalition Reach",
        PeoplesId::Cydruid => "Cydruids of Heartwood",
        PeoplesId::Quellorian => "Quellorian Alliance",
        PeoplesId::Draek => "Draek Dominion",
    }
}

/// Founding roster: you as Leader, plus canon offices of your people.
pub fn founding_roster(p: PeoplesId, you: &str) -> Vec<RosterMember> {
    // Canon offices only (docs/design/STARTING_AREAS_GDD.md, docs/design/FACTION_LEADERS.md).
    // Draek Dominion officer titles are deliberately unnamed in canon, so Draek rows show the
    // office by rank.
    let offices: [&str; 3] = match p {
        PeoplesId::Human => ["Sanctuary Marshal", "Prism Choir Liaison", "Frame Steward"],
        PeoplesId::Ambrosian => ["Prism Choir Liaison", "Sanctuary Marshal", "Frame Steward"],
        PeoplesId::Cydruid => ["Frame Steward", "Harvest Assayer", "Lake Keeper"],
        PeoplesId::Quellorian => ["Relay Captain", "Homeworld Witness", "Deck Herald"],
        PeoplesId::Draek => [
            "Dominion Commander",
            "Dominion officer (Lieutenant)",
            "Dominion officer (Member)",
        ],
    };
    let [deputy, lieutenant, member] = offices;
    let row = |name: &str, rank, role: &str, contribution, you| RosterMember {
        name: name.to_string(),
        rank,
        role: role.to_string(),
        contribution,
        you,
    };
    vec![
        row(you, GroupRank::Leader, "Founder", 0, true),
        row(deputy, GroupRank::Deputy, "Officer", 120, false),
        row(lieutenant, GroupRank::Lieutenant, "Officer", 80, false),
        row(member, GroupRank::Member, "Member", 40, false),
    ]
}

// --- Tabs ----------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GroupTab {
    #[default]
    Roster,
    Diplomacy,
    Charter,
    Style,
}

impl GroupTab {
    pub const ALL: [Self; 4] = [Self::Roster, Self::Diplomacy, Self::Charter, Self::Style];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Roster => "Roster",
            Self::Diplomacy => "Diplomacy",
            Self::Charter => "Charter & Treasury",
            Self::Style => gs::STYLE_TAB_LABEL,
        }
    }

    pub const fn next(self) -> Self {
        match self {
            Self::Roster => Self::Diplomacy,
            Self::Diplomacy => Self::Charter,
            Self::Charter => Self::Style,
            Self::Style => Self::Roster,
        }
    }
}

// --- State ---------------------------------------------------------------------------------------

/// Saved group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupSave {
    pub v: u16,
    pub name: String,
    #[serde(default)]
    pub charter: CharterStyle,
    #[serde(default)]
    pub roster: Vec<RosterMember>,
    #[serde(default)]
    pub treasury: u32,
    #[serde(default)]
    pub purse: u32,
    #[serde(default)]
    pub stances: Vec<(PeerId, DiplomacyStance)>,
    #[serde(default)]
    pub log: Vec<DiplomacyLogEntry>,
    /// Starting people. Older files without it are read from the group name.
    #[serde(default)]
    pub peoples: Option<String>,
    /// True once a live Ally or Enemy diplomatic update has been performed.
    #[serde(default)]
    pub diplomacy_surveyed: bool,
    /// GUILD-SUBSTYLE-1 group style. Older files without it load the founding people's default.
    #[serde(default)]
    pub style: Option<gs::GroupStyleSave>,
}

#[derive(Resource, Debug, Clone, PartialEq)]
pub struct GroupState {
    pub open: bool,
    pub tab: GroupTab,
    pub name: String,
    pub charter: CharterStyle,
    pub roster: Vec<RosterMember>,
    pub roster_sel: usize,
    pub peer_sel: usize,
    pub treasury: u32,
    /// Your own Reserve, the local purse deposits draw from.
    pub purse: u32,
    pub stances: [DiplomacyStance; 5],
    /// The starting people whose group this is. Picks the peer list.
    pub peoples: PeoplesId,
    /// Newest first.
    pub log: Vec<DiplomacyLogEntry>,
    /// Last action result shown on the panel.
    pub notice: String,
    pub founded: bool,
    pub loaded: bool,
    pub dirty: bool,
    /// True once a live Ally or Enemy diplomatic update has been performed.
    pub diplomacy_surveyed: bool,
    /// Close click seen; applied by the key system on the next frame.
    pub close_request: bool,
    /// Saved group style (cosmetic only).
    pub style: gs::GroupStyle,
    /// Style shown in the live preview; equals the saved style unless a Member is previewing.
    pub style_draft: gs::GroupStyle,
    /// People whose sub-styles the Style tab lists.
    pub style_browse: PeoplesId,
}

impl Default for GroupState {
    fn default() -> Self {
        Self {
            open: false,
            tab: GroupTab::Roster,
            name: default_group_name(PeoplesId::Human).to_string(),
            charter: CharterStyle::Guild,
            roster: founding_roster(PeoplesId::Human, "You"),
            roster_sel: 0,
            peer_sel: 0,
            treasury: TREASURY_START,
            purse: PURSE_START,
            stances: PeerId::ALL.map(|peer| starting_stance(PeoplesId::Human, peer)),
            peoples: PeoplesId::Human,
            log: Vec::new(),
            notice: String::new(),
            founded: false,
            loaded: false,
            dirty: false,
            diplomacy_surveyed: false,
            close_request: false,
            style: gs::GroupStyle::default_for(PeoplesId::Human),
            style_draft: gs::GroupStyle::default_for(PeoplesId::Human),
            style_browse: PeoplesId::Human,
        }
    }
}


/// Saved group-name character bound, matching the slice-2 name sanitizer.
const GROUP_NAME_MAX_CHARS: usize = 64;
/// Roster name and role character bound.
const ROSTER_TEXT_MAX_CHARS: usize = 48;
/// Diplomacy log line character bound.
const LOG_LINE_MAX_CHARS: usize = 160;
/// Peoples key character bound.
const PEOPLES_KEY_MAX_CHARS: usize = 24;
/// Loaded roster cap. The roster page shows at most this many rows.
const ROSTER_SAVE_CAP: usize = MAX_ROSTER_ROWS;

fn clean_roster_text(raw: &str, fallback: &str) -> String {
    let clean = shared::cache_sandbox::sanitize_single_line_ugc(raw, ROSTER_TEXT_MAX_CHARS);
    if clean.is_empty() {
        fallback.to_string()
    } else {
        clean
    }
}

/// Bound a loaded roster and sanitize its text. The local you row is kept
/// even when it sits past the cap.
fn bound_loaded_roster(roster: &[RosterMember]) -> Vec<RosterMember> {
    let mut kept: Vec<RosterMember> = roster.iter().take(ROSTER_SAVE_CAP).cloned().collect();
    if roster.len() > ROSTER_SAVE_CAP {
        if let Some(you) = roster.iter().find(|m| m.you) {
            if !kept.iter().any(|m| m.you) {
                if let Some(slot) = kept.iter().rposition(|m| !m.you) {
                    kept[slot] = you.clone();
                } else if let Some(last) = kept.last_mut() {
                    *last = you.clone();
                }
            }
        }
    }
    for m in &mut kept {
        let name_fallback = if m.you { "You" } else { "Member" };
        m.name = clean_roster_text(&m.name, name_fallback);
        m.role = clean_roster_text(&m.role, "Member");
    }
    kept
}

impl GroupState {
    /// Your rank in the group.
    pub fn your_rank(&self) -> GroupRank {
        self.roster
            .iter()
            .find(|m| m.you)
            .map(|m| m.rank)
            .unwrap_or(GroupRank::Member)
    }

    pub fn stance(&self, p: PeerId) -> DiplomacyStance {
        self.stances[p.index()]
    }

    /// The four peer groups listed for your people.
    pub fn peers(&self) -> [PeerId; PEER_SLOTS] {
        peers_for(self.peoples)
    }

    pub fn selected_peer(&self) -> PeerId {
        self.peers()[self.peer_sel.min(PEER_SLOTS - 1)]
    }

    /// The peer shown in Diplomacy row `i`, if any.
    pub fn peer_at(&self, i: usize) -> Option<PeerId> {
        self.peers().get(i).copied()
    }

    fn push_log(&mut self, at: u64, line: String) {
        self.log.insert(0, DiplomacyLogEntry { at, line });
        self.log.truncate(LOG_CAP);
    }

    /// Sets the stance toward `p` in real time and logs it. Returns true when it changed.
    pub fn set_stance(&mut self, p: PeerId, stance: DiplomacyStance, at: u64) -> bool {
        if !self.peers().contains(&p) {
            return false;
        }
        let rank = self.your_rank();
        if !rank.can_set_diplomacy() {
            self.notice = format!(
                "{}: only the Leader or a Deputy changes diplomacy",
                rank.label()
            );
            return false;
        }
        if self.stances[p.index()] == stance {
            self.notice = format!("{} is already {}", p.name(), stance.label());
            return false;
        }
        self.stances[p.index()] = stance;
        if matches!(stance, DiplomacyStance::Ally | DiplomacyStance::Enemy) {
            self.diplomacy_surveyed = true;
        }
        let line = stance.log_line(p.name());
        self.push_log(at, line.clone());
        self.notice = line;
        self.dirty = true;
        true
    }

    /// Promote (true) or demote (false) roster row `i`.
    pub fn change_rank(&mut self, i: usize, promote: bool, at: u64) -> bool {
        let actor = self.your_rank();
        let Some(m) = self.roster.get(i) else {
            return false;
        };
        if m.you {
            self.notice = "You cannot change your own rank".to_string();
            return false;
        }
        if !may_change_rank(actor, m.rank, promote) {
            self.notice = format!(
                "{} cannot {} {}",
                actor.label(),
                if promote { "promote" } else { "demote" },
                m.name
            );
            return false;
        }
        let new = if promote {
            m.rank.promoted()
        } else {
            m.rank.demoted()
        };
        let name = m.name.clone();
        self.roster[i].rank = new;
        let line = format!(
            "{} {} to {}",
            if promote { "Promoted" } else { "Demoted" },
            name,
            new.label()
        );
        self.push_log(at, line.clone());
        self.notice = line;
        self.dirty = true;
        true
    }

    /// Switches the charter style. Mechanics stay the same.
    pub fn set_charter(&mut self, style: CharterStyle) -> bool {
        let rank = self.your_rank();
        if !rank.can_edit_charter() {
            self.notice = format!("{}: only the Leader changes the charter", rank.label());
            return false;
        }
        if self.charter == style {
            return false;
        }
        self.charter = style;
        self.notice = format!("Charter style set to {}", style.label());
        self.dirty = true;
        true
    }

    /// Moves TREASURY_STEP Reserve from your purse into the shared treasury. Every rank may give.
    pub fn deposit(&mut self) -> bool {
        if self.purse < TREASURY_STEP {
            self.notice = "Not enough Reserve to deposit".to_string();
            return false;
        }
        self.purse -= TREASURY_STEP;
        self.treasury += TREASURY_STEP;
        if let Some(m) = self.roster.iter_mut().find(|m| m.you) {
            m.contribution += TREASURY_STEP;
        }
        self.notice = format!("Deposited {TREASURY_STEP} Reserve");
        self.dirty = true;
        true
    }

    /// Moves TREASURY_STEP Reserve from the treasury to your purse (Leader or Deputy).
    pub fn withdraw(&mut self) -> bool {
        let rank = self.your_rank();
        if !rank.can_withdraw() {
            self.notice = format!("{}: only the Leader or a Deputy withdraws", rank.label());
            return false;
        }
        if self.treasury < TREASURY_STEP {
            self.notice = "The treasury has too little Reserve".to_string();
            return false;
        }
        self.treasury -= TREASURY_STEP;
        self.purse += TREASURY_STEP;
        self.notice = format!("Withdrew {TREASURY_STEP} Reserve");
        self.dirty = true;
        true
    }

    pub fn move_selection(&mut self, delta: i32) {
        let (len, sel) = match self.tab {
            GroupTab::Roster => (self.roster.len(), &mut self.roster_sel),
            GroupTab::Diplomacy => (PEER_SLOTS, &mut self.peer_sel),
            GroupTab::Charter | GroupTab::Style => return,
        };
        if len == 0 {
            return;
        }
        *sel = (*sel as i32 + delta).rem_euclid(len as i32) as usize;
    }

    /// Founds the group for your starting people on first load.
    pub fn found(&mut self, p: PeoplesId, you: &str, at: u64) {
        self.name = default_group_name(p).to_string();
        self.roster = founding_roster(p, you);
        self.peoples = p;
        self.peer_sel = 0;
        self.stances = PeerId::ALL.map(|peer| starting_stance(p, peer));
        self.log.clear();
        // Newest first, like later live entries: insert each founding entry at the front.
        for peer in peers_for(p) {
            let s = starting_stance(p, peer);
            if s != DiplomacyStance::Neutral {
                self.log.insert(
                    0,
                    DiplomacyLogEntry {
                        at,
                        line: s.log_line(peer.name()),
                    },
                );
            }
        }
        self.diplomacy_surveyed = false;
        self.style = gs::GroupStyle::default_for(p);
        self.style_draft = self.style;
        self.style_browse = p;
        self.founded = true;
        self.dirty = true;
    }

    pub fn to_save(&self) -> GroupSave {
        GroupSave {
            v: GROUP_V,
            name: self.name.clone(),
            charter: self.charter,
            roster: self.roster.clone(),
            treasury: self.treasury,
            purse: self.purse,
            stances: PeerId::ALL
                .iter()
                .map(|p| (*p, self.stances[p.index()]))
                .collect(),
            log: self.log.clone(),
            peoples: Some(peoples_key(self.peoples).to_string()),
            diplomacy_surveyed: self.diplomacy_surveyed,
            style: Some(self.style.to_save()),
        }
    }

    pub fn apply_save(&mut self, s: &GroupSave) {
        if s.v != GROUP_V || s.roster.is_empty() || !s.roster.iter().any(|m| m.you) {
            return;
        }
        self.name = shared::cache_sandbox::sanitize_single_line_ugc(&s.name, GROUP_NAME_MAX_CHARS);
        let peoples_key_clean = s.peoples.as_deref().map(|k| {
            shared::cache_sandbox::sanitize_single_line_ugc(k, PEOPLES_KEY_MAX_CHARS)
        });
        self.peoples = peoples_key_clean
            .as_deref()
            .and_then(peoples_from_key)
            .unwrap_or_else(|| {
                PeoplesId::ALL
                    .into_iter()
                    .find(|p| default_group_name(*p) == self.name)
                    .unwrap_or(PeoplesId::Human)
            });
        if self.name.is_empty() {
            self.name = default_group_name(self.peoples).to_string();
        }
        self.peer_sel = 0;
        self.charter = s.charter;
        self.roster = bound_loaded_roster(&s.roster);
        self.treasury = s.treasury;
        self.purse = s.purse;
        for (p, stance) in s.stances.iter().take(PEER_CAP) {
            self.stances[p.index()] = *stance;
        }
        self.log = s
            .log
            .iter()
            .take(LOG_CAP)
            .map(|entry| DiplomacyLogEntry {
                at: entry.at,
                line: shared::cache_sandbox::sanitize_single_line_ugc(
                    &entry.line,
                    LOG_LINE_MAX_CHARS,
                ),
            })
            .collect();
        self.diplomacy_surveyed = s.diplomacy_surveyed;
        self.style = match &s.style {
            Some(saved) => gs::GroupStyle::from_save(saved, self.peoples),
            None => gs::GroupStyle::default_for(self.peoples),
        };
        self.style_draft = self.style;
        self.style_browse = self.style.sub.def().peoples;
        self.roster_sel = self.roster_sel.min(self.roster.len() - 1);
        self.founded = true;
    }

    /// Header line: group name, charter and your rank.
    pub fn header_line(&self) -> String {
        format!(
            "{}   ·   {}   ·   {}   ·   You: {}",
            self.name,
            self.charter.label(),
            self.style.sub.def().name,
            self.your_rank().label()
        )
    }
}

impl GroupState {
    /// The people whose sub-styles the Style tab lists, in display order.
    pub const STYLE_PEOPLES: [PeoplesId; 5] = [
        PeoplesId::Human,
        PeoplesId::Ambrosian,
        PeoplesId::Cydruid,
        PeoplesId::Quellorian,
        PeoplesId::Draek,
    ];

    /// Applies a preview change: saved too when the rank allows, preview only for Members.
    fn apply_style_draft(&mut self) -> bool {
        let rank = self.your_rank();
        if !rank.can_edit_style() {
            self.notice = format!(
                "{} Preview only.",
                gs::denied_notice(rank.label())
            );
            return false;
        }
        if self.style != self.style_draft {
            self.style = self.style_draft;
            self.dirty = true;
        }
        self.notice = gs::saved_notice(self.style, self.charter.label());
        true
    }

    /// Browses another people's sub-styles. Browsing never changes the saved style.
    pub fn browse_style_peoples(&mut self, p: PeoplesId) {
        self.style_browse = p;
    }

    /// Picks sub-style slot i (0..3) of the browsed people, with that sub-style's default
    /// emblem, division and accent.
    pub fn pick_sub_style(&mut self, i: usize) -> bool {
        let Some(sub) = gs::SubStyle::for_peoples(self.style_browse).get(i).copied() else {
            return false;
        };
        self.style_draft = gs::GroupStyle::of(sub);
        self.apply_style_draft()
    }

    pub fn pick_emblem(&mut self, e: gs::Emblem) -> bool {
        self.style_draft.emblem = e;
        self.apply_style_draft()
    }

    pub fn pick_division(&mut self, d: gs::Division) -> bool {
        self.style_draft.division = d;
        self.apply_style_draft()
    }

    pub fn pick_accent(&mut self, a: gs::AccentTrim) -> bool {
        self.style_draft.accent = a;
        self.apply_style_draft()
    }
}

/// Rank ladder line for the Charter & Treasury tab.
pub fn rank_ladder_line() -> String {
    format!(
        "Ranks: {}",
        GroupRank::ALL
            .iter()
            .map(|r| r.label())
            .collect::<Vec<_>>()
            .join("  >  ")
    )
}

/// Footer control hint.
pub fn footer_hint() -> String {
    "['] Close   [Tab] Switch tab   [Up/Down] Select   [Left/Right] Change stance   [Esc] Close"
        .to_string()
}

/// Forbidden drift and woo-woo terms (lowercase), rejected by the canon-copy guard.
pub const FORBIDDEN_COPY: [&str; 14] = [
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
    "phase c",
    "tolc",
];

/// Every player-facing string this module owns.
pub fn all_copy(state: &GroupState) -> Vec<String> {
    let mut out = vec![
        PANEL_TITLE.to_string(),
        BADGE_TEXT.to_string(),
        COMMAND_DECK_STATUS.to_string(),
        footer_hint(),
        state.header_line(),
        state.notice.clone(),
    ];
    out.extend(CharterStyle::ALL.map(|c| c.label().to_string()));
    out.extend(GroupRank::ALL.map(|r| r.label().to_string()));
    out.extend(DiplomacyStance::ALL.map(|s| s.label().to_string()));
    out.extend(GroupTab::ALL.map(|t| t.label().to_string()));
    for p in PeerId::ALL {
        out.push(p.name().to_string());
        out.push(p.home().to_string());
        out.extend(DiplomacyStance::ALL.map(|s| s.log_line(p.name())));
    }
    for p in PeoplesId::ALL {
        out.push(default_group_name(p).to_string());
        for m in founding_roster(p, "You") {
            out.push(m.name);
            out.push(m.role);
        }
    }
    out.extend(state.log.iter().map(|e| e.line.clone()));
    out.extend(gs::all_copy());

    out
}

// --- Persistence ---------------------------------------------------------------------------------

/// Unit-test builds default to Disabled, so no test reads or writes $HOME.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct GroupStore(pub GroupStoreTarget);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GroupStoreTarget {
    UserDir,
    File(std::path::PathBuf),
    Disabled,
}

impl Default for GroupStore {
    fn default() -> Self {
        if cfg!(test) {
            Self(GroupStoreTarget::Disabled)
        } else {
            Self(GroupStoreTarget::UserDir)
        }
    }
}

impl GroupStore {
    fn read_raw(&self) -> Option<String> {
        match &self.0 {
            GroupStoreTarget::UserDir => shared::user_persist::read_named(GROUP_FILE).ok(),
            GroupStoreTarget::File(path) => shared::cache_sandbox::read_bounded_file(
                path,
                shared::cache_sandbox::SAVE_MAX_BYTES,
            )
            .ok(),
            GroupStoreTarget::Disabled => None,
        }
    }

    fn write_raw(&self, raw: String) -> std::io::Result<()> {
        match &self.0 {
            GroupStoreTarget::UserDir => shared::user_persist::write_named(GROUP_FILE, raw),
            GroupStoreTarget::File(path) => shared::cache_sandbox::atomic_bounded_write(
                path,
                raw.as_bytes(),
                shared::cache_sandbox::SAVE_MAX_BYTES,
            )
            .map_err(std::io::Error::from),
            GroupStoreTarget::Disabled => Ok(()),
        }
    }

    pub fn load(&self) -> Option<GroupSave> {
        self.read_raw()
            .and_then(|raw| serde_json::from_str::<GroupSave>(&raw).ok())
    }

    pub fn save(&self, s: &GroupSave) -> std::io::Result<()> {
        let raw = serde_json::to_string(s).map_err(std::io::Error::other)?;
        self.write_raw(raw)
    }
}

/// True when a listed Keybinds action currently holds the Group key.
pub fn group_key_claimed(map: &crate::keybind_remap::KeybindMap) -> bool {
    crate::keybind_remap::KeybindAction::ALL
        .iter()
        .any(|a| map.key(*a) == GROUP_KEY)
}

// --- UI markers ----------------------------------------------------------------------------------

#[derive(Component)]
pub struct GroupRoot;
#[derive(Component)]
pub struct GroupBadge;
#[derive(Component)]
pub struct GroupHeaderText;
#[derive(Component)]
pub struct GroupCloseBtn;
#[derive(Component)]
pub struct GroupTabBtn(pub GroupTab);
#[derive(Component)]
pub struct GroupPage(pub GroupTab);
#[derive(Component)]
pub struct GroupNoticeText;

#[derive(Component)]
pub struct RosterRow(pub usize);
#[derive(Component)]
pub struct RosterName(pub usize);
#[derive(Component)]
pub struct RosterRole(pub usize);
#[derive(Component)]
pub struct RosterScore(pub usize);
#[derive(Component)]
pub struct RosterRankBadge(pub usize);
#[derive(Component)]
pub struct RosterRankText(pub usize);
#[derive(Component)]
pub struct RosterPromote(pub usize);
#[derive(Component)]
pub struct RosterDemote(pub usize);

#[derive(Component)]
pub struct PeerRow(pub usize);
#[derive(Component)]
pub struct PeerName(pub usize);
#[derive(Component)]
pub struct PeerCharter(pub usize);
#[derive(Component)]
pub struct PeerStanceBadge(pub usize);
#[derive(Component)]
pub struct PeerStanceText(pub usize);
#[derive(Component)]
pub struct StanceBtn(pub DiplomacyStance);
#[derive(Component)]
pub struct PeerDetailText;
#[derive(Component)]
pub struct LogLine(pub usize);

#[derive(Component)]
pub struct CharterNameText;
#[derive(Component)]
pub struct CharterBtn(pub CharterStyle);
#[derive(Component)]
pub struct TreasuryText;
#[derive(Component)]
pub struct PurseText;
#[derive(Component)]
pub struct DepositBtn;
#[derive(Component)]
pub struct WithdrawBtn;
#[derive(Component)]
pub struct CommandDeckText;

#[derive(Component)]
pub struct CommandDeckStepText(pub usize);

#[derive(Component)]
pub struct CommandDeckActionBtn;

#[derive(Component)]
pub struct CommandDeckActionBtnText;
#[derive(Component)]
pub struct RankLadderText;

const MAX_ROSTER_ROWS: usize = 8;
const MAX_LOG_LINES: usize = 7;

fn text_node(flex: f32) -> Node {
    Node {
        flex_grow: flex,
        flex_basis: Val::Px(0.0),
        ..default()
    }
}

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
        row_gap: Val::Px(4.0),
        border: UiRect::all(Val::Px(1.5)),
        border_radius: BorderRadius::all(Val::Px(8.0)),
        overflow: Overflow::clip(),
        ..default()
    }
}

fn row_node() -> Node {
    Node {
        width: Val::Percent(100.0),
        min_height: Val::Px(34.0),
        padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
        column_gap: Val::Px(8.0),
        align_items: AlignItems::Center,
        border: UiRect::all(Val::Px(1.0)),
        border_radius: BorderRadius::all(Val::Px(5.0)),
        ..default()
    }
}

fn spawn_group_ui(mut commands: Commands) {
    // HUD badge under the aim badge on the right edge.
    commands
        .spawn((
            GroupBadge,
            bevy::ui_widgets::Button,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(crate::hud_first_run::MENU_TOP),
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
                GroupBadgeText,
                Text::new(BADGE_TEXT),
                ui_kit::font(13.0),
                TextColor(GOLD_SOFT),
            ));
        });

    commands
        .spawn((
            GroupRoot,
            Node {
                position_type: PositionType::Absolute,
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
                        width: Val::Px(PANEL_W),
                        height: Val::Px(PANEL_H),
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(Val::Px(18.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        border_radius: BorderRadius::all(Val::Px(12.0)),
                        row_gap: Val::Px(10.0),
                        ..default()
                    },
                    GroupPanelFrame,
                    BackgroundColor(PANEL_BG),
                    BorderColor::all(GOLD),
                ))
                .with_children(|p| {
                    spawn_header(p);
                    spawn_tabs(p);
                    p.spawn((Node {
                        width: Val::Percent(100.0),
                        flex_grow: 1.0,
                        flex_basis: Val::Px(0.0),
                        min_height: Val::Px(0.0),
                        ..default()
                    },))
                        .with_children(|body| {
                            spawn_roster_page(body);
                            spawn_diplomacy_page(body);
                            spawn_charter_page(body);
                            spawn_style_page(body);
                        });
                    p.spawn((
                        GroupNoticeText,
                        Text::new(""),
                        ui_kit::font(14.0),
                        TextColor(GOLD_SOFT),
                    ));
                    p.spawn((
                        Text::new(footer_hint()),
                        ui_kit::font(13.0),
                        TextColor(TEXT_DIM),
                    ));
                });
        });
}

fn spawn_header(p: &mut ChildSpawnerCommands) {
    p.spawn((Node {
        width: Val::Percent(100.0),
        justify_content: JustifyContent::SpaceBetween,
        align_items: AlignItems::Center,
        ..default()
    },))
        .with_children(|h| {
            h.spawn((Node {
                column_gap: Val::Px(16.0),
                align_items: AlignItems::Center,
                ..default()
            },))
                .with_children(|l| {
                    gs::spawn_crest(l, gs::CrestSlot::Header, 40.0);
                    l.spawn((
                        Text::new(PANEL_TITLE),
                        ui_kit::font(28.0),
                        TextColor(GOLD_SOFT),
                    ));
                    l.spawn((
                        GroupHeaderText,
                        Text::new(""),
                        ui_kit::font(16.0),
                        TextColor(TEXT_MAIN),
                    ));
                });
            h.spawn((
                GroupCloseBtn,
                bevy::ui_widgets::Button,
                button_node(30.0, 28.0),
                BackgroundColor(PURPLE_BTN),
                BorderColor::all(GOLD),
            ))
            .with_children(|b| {
                b.spawn((Text::new("X"), ui_kit::font(15.0), TextColor(GOLD_SOFT)));
            });
        });
}

fn spawn_tabs(p: &mut ChildSpawnerCommands) {
    p.spawn((Node {
        width: Val::Percent(100.0),
        column_gap: Val::Px(10.0),
        align_items: AlignItems::Center,
        ..default()
    },))
        .with_children(|t| {
            for tab in GroupTab::ALL {
                t.spawn((
                    GroupTabBtn(tab),
                    bevy::ui_widgets::Button,
                    button_node(150.0, 34.0),
                    BackgroundColor(PURPLE_BTN),
                    BorderColor::all(PURPLE),
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new(tab.label()),
                        ui_kit::font(17.0),
                        TextColor(TEXT_MAIN),
                    ));
                });
            }
        });
}

fn page_node() -> Node {
    Node {
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        column_gap: Val::Px(14.0),
        ..default()
    }
}

fn spawn_roster_page(body: &mut ChildSpawnerCommands) {
    body.spawn((
        GroupPage(GroupTab::Roster),
        page_node(),
        Visibility::Inherited,
    ))
    .with_children(|page| {
        page.spawn((
            inset_pane(Val::Percent(100.0)),
            BackgroundColor(INSET_BG),
            BorderColor::all(PURPLE),
        ))
        .with_children(|list| {
            // Column headings.
            list.spawn((Node {
                width: Val::Percent(100.0),
                padding: UiRect::axes(Val::Px(9.0), Val::Px(0.0)),
                column_gap: Val::Px(8.0),
                ..default()
            },))
                .with_children(|h| {
                    for (label, flex) in [
                        ("Member", 2.2),
                        ("Rank", 1.1),
                        ("Role", 1.2),
                        ("Contribution", 1.0),
                        ("", 1.6),
                    ] {
                        h.spawn((
                            text_node(flex),
                            Text::new(label),
                            ui_kit::font(13.0),
                            TextColor(TEXT_DIM),
                        ));
                    }
                });
            for i in 0..MAX_ROSTER_ROWS {
                spawn_roster_row(list, i);
            }
            list.spawn((
                Text::new(
                    "Leader and Deputy promote or demote. A Deputy moves ranks below Deputy.",
                ),
                ui_kit::font(13.0),
                TextColor(TEXT_DIM),
            ));
        });
    });
}

fn spawn_roster_row(list: &mut ChildSpawnerCommands, i: usize) {
    list.spawn((
        RosterRow(i),
        bevy::ui_widgets::Button,
        row_node(),
        BackgroundColor(ROW_BG),
        BorderColor::all(ROW_BG),
    ))
    .with_children(|r| {
        r.spawn((
            RosterName(i),
            text_node(2.2),
            Text::new(""),
            ui_kit::font(15.0),
            TextColor(TEXT_MAIN),
        ));
        r.spawn((
            RosterRankBadge(i),
            Node {
                flex_grow: 1.1,
                flex_basis: Val::Px(0.0),
                ..default()
            },
        ))
        .with_children(|b| {
            b.spawn((
                RosterRankText(i),
                Node {
                    padding: UiRect::axes(Val::Px(8.0), Val::Px(1.0)),
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(5.0)),
                    ..default()
                },
                BackgroundColor(BTN_OFF),
                BorderColor::all(STEEL),
                Text::new(""),
                ui_kit::font(13.0),
                TextColor(TEXT_MAIN),
            ));
        });
        r.spawn((
            RosterRole(i),
            text_node(1.2),
            Text::new(""),
            ui_kit::font(14.0),
            TextColor(TEXT_DIM),
        ));
        r.spawn((
            RosterScore(i),
            text_node(1.0),
            Text::new(""),
            ui_kit::font(14.0),
            TextColor(TEXT_MAIN),
        ));
        r.spawn((Node {
            flex_grow: 1.6,
            flex_basis: Val::Px(0.0),
            column_gap: Val::Px(6.0),
            justify_content: JustifyContent::FlexEnd,
            ..default()
        },))
            .with_children(|c| {
                for (promote, label) in [(true, "Promote"), (false, "Demote")] {
                    let mut e = c.spawn((
                        bevy::ui_widgets::Button,
                        button_node(76.0, 26.0),
                        BackgroundColor(PURPLE_BTN),
                        BorderColor::all(GOLD),
                    ));
                    if promote {
                        e.insert(RosterPromote(i));
                    } else {
                        e.insert(RosterDemote(i));
                    }
                    e.with_children(|b| {
                        b.spawn((Text::new(label), ui_kit::font(13.0), TextColor(GOLD_SOFT)));
                    });
                }
            });
    });
}

fn spawn_diplomacy_page(body: &mut ChildSpawnerCommands) {
    body.spawn((
        GroupPage(GroupTab::Diplomacy),
        page_node(),
        Visibility::Hidden,
    ))
    .with_children(|page| {
        page.spawn((
            inset_pane(Val::Px(470.0)),
            BackgroundColor(INSET_BG),
            BorderColor::all(PURPLE),
        ))
        .with_children(|list| {
            list.spawn((
                Text::new("Peer groups"),
                ui_kit::font(14.0),
                TextColor(TEXT_DIM),
            ));
            for i in 0..PEER_SLOTS {
                list.spawn((
                    PeerRow(i),
                    bevy::ui_widgets::Button,
                    row_node(),
                    BackgroundColor(ROW_BG),
                    BorderColor::all(ROW_BG),
                ))
                .with_children(|r| {
                    r.spawn((Node {
                        flex_grow: 1.0,
                        flex_direction: FlexDirection::Column,
                        ..default()
                    },))
                        .with_children(|c| {
                            c.spawn((
                                PeerName(i),
                                Text::new(""),
                                ui_kit::font(15.0),
                                TextColor(TEXT_MAIN),
                            ));
                            c.spawn((
                                PeerCharter(i),
                                Text::new(""),
                                ui_kit::font(12.0),
                                TextColor(TEXT_DIM),
                            ));
                        });
                    r.spawn((
                        PeerStanceBadge(i),
                        Node {
                            width: Val::Px(84.0),
                            height: Val::Px(24.0),
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(12.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(STEEL),
                        BorderColor::all(STEEL),
                    ))
                    .with_children(|b| {
                        b.spawn((
                            PeerStanceText(i),
                            Text::new(""),
                            ui_kit::font(13.0),
                            TextColor(PANEL_BG),
                        ));
                    });
                });
            }
        });
        page.spawn((
            Node {
                flex_grow: 1.0,
                ..inset_pane(Val::Auto)
            },
            BackgroundColor(INSET_BG),
            BorderColor::all(PURPLE),
        ))
        .with_children(|d| {
            d.spawn((
                PeerDetailText,
                Text::new(""),
                ui_kit::font(15.0),
                TextColor(GOLD_SOFT),
            ));
            d.spawn((Node {
                column_gap: Val::Px(8.0),
                margin: UiRect::vertical(Val::Px(4.0)),
                ..default()
            },))
                .with_children(|s| {
                    for stance in DiplomacyStance::ALL {
                        s.spawn((
                            StanceBtn(stance),
                            bevy::ui_widgets::Button,
                            button_node(104.0, 32.0),
                            BackgroundColor(PURPLE_BTN),
                            BorderColor::all(stance.badge()),
                        ))
                        .with_children(|b| {
                            b.spawn((
                                Text::new(stance.label()),
                                ui_kit::font(15.0),
                                TextColor(TEXT_MAIN),
                            ));
                        });
                    }
                });
            d.spawn((
                Text::new("Diplomacy log (UTC)"),
                ui_kit::font(14.0),
                TextColor(TEXT_DIM),
            ));
            for i in 0..MAX_LOG_LINES {
                d.spawn((
                    LogLine(i),
                    Text::new(""),
                    ui_kit::font(13.0),
                    TextColor(TEXT_MAIN),
                ));
            }
        });
    });
}

fn spawn_charter_page(body: &mut ChildSpawnerCommands) {
    body.spawn((
        GroupPage(GroupTab::Charter),
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(10.0),
            ..page_node()
        },
        Visibility::Hidden,
    ))
    .with_children(|page| {
        page.spawn((
            inset_pane(Val::Percent(100.0)),
            BackgroundColor(INSET_BG),
            BorderColor::all(PURPLE),
        ))
        .with_children(|c| {
            c.spawn((
                CharterNameText,
                Text::new(""),
                ui_kit::font(20.0),
                TextColor(GOLD_SOFT),
            ));
            c.spawn((
                Text::new(CHARTER_STYLE_LINE),
                ui_kit::font(13.0),
                TextColor(TEXT_DIM),
            ));
            c.spawn((Node {
                column_gap: Val::Px(8.0),
                margin: UiRect::top(Val::Px(4.0)),
                ..default()
            },))
                .with_children(|s| {
                    for style in CharterStyle::ALL {
                        s.spawn((
                            CharterBtn(style),
                            bevy::ui_widgets::Button,
                            button_node(150.0, 32.0),
                            BackgroundColor(PURPLE_BTN),
                            BorderColor::all(PURPLE),
                        ))
                        .with_children(|b| {
                            b.spawn((
                                Text::new(style.label()),
                                ui_kit::font(15.0),
                                TextColor(TEXT_MAIN),
                            ));
                        });
                    }
                });
        });
        page.spawn((Node {
            width: Val::Percent(100.0),
            flex_grow: 1.0,
            column_gap: Val::Px(10.0),
            ..default()
        },))
            .with_children(|row| {
                // Left column: Shared treasury & rank ladder
                row.spawn((
                    inset_pane(Val::Percent(46.0)),
                    BackgroundColor(INSET_BG),
                    BorderColor::all(PURPLE),
                ))
                .with_children(|t| {
                    t.spawn((
                        Text::new("Shared treasury"),
                        ui_kit::font(14.0),
                        TextColor(TEXT_DIM),
                    ));
                    t.spawn((
                        TreasuryText,
                        Text::new(""),
                        ui_kit::font(24.0),
                        TextColor(GOLD_SOFT),
                    ));
                    t.spawn((
                        PurseText,
                        Text::new(""),
                        ui_kit::font(15.0),
                        TextColor(TEXT_MAIN),
                    ));
                    t.spawn((Node {
                        column_gap: Val::Px(8.0),
                        margin: UiRect::top(Val::Px(4.0)),
                        ..default()
                    },))
                        .with_children(|s| {
                            for (deposit, label) in [(true, "Deposit 10"), (false, "Withdraw 10")] {
                                let mut e = s.spawn((
                                    bevy::ui_widgets::Button,
                                    button_node(136.0, 32.0),
                                    BackgroundColor(PURPLE_BTN),
                                    BorderColor::all(GOLD),
                                ));
                                if deposit {
                                    e.insert(DepositBtn);
                                } else {
                                    e.insert(WithdrawBtn);
                                }
                                e.with_children(|b| {
                                    b.spawn((
                                        Text::new(label),
                                        ui_kit::font(14.0),
                                        TextColor(GOLD_SOFT),
                                    ));
                                });
                            }
                        });
                    t.spawn((
                        Text::new("Every rank may deposit. The Leader and Deputies may withdraw."),
                        ui_kit::font(12.5),
                        TextColor(TEXT_DIM),
                    ));
                    t.spawn((
                        RankLadderText,
                        Node {
                            margin: UiRect::top(Val::Px(10.0)),
                            ..default()
                        },
                        Text::new(rank_ladder_line()),
                        ui_kit::font(13.5),
                        TextColor(GOLD_SOFT),
                    ));
                });

                // Right column: Interactive 3-step Command Deck Commissioning tracker
                row.spawn((
                    inset_pane(Val::Percent(54.0)),
                    BackgroundColor(INSET_BG),
                    BorderColor::all(GOLD),
                ))
                .with_children(|cd| {
                    cd.spawn((
                        Text::new("Command Deck Commissioning"),
                        ui_kit::font(15.0),
                        TextColor(GOLD_SOFT),
                    ));
                    cd.spawn((
                        CommandDeckText,
                        Node {
                            padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(6.0)),
                            ..default()
                        },
                        BackgroundColor(BTN_OFF),
                        BorderColor::all(STEEL),
                        Text::new(COMMAND_DECK_STATUS),
                        ui_kit::font(13.0),
                        TextColor(TEXT_MAIN),
                    ));
                    for idx in 0..3 {
                        cd.spawn((
                            CommandDeckStepText(idx),
                            Text::new(""),
                            ui_kit::font(12.5),
                            TextColor(TEXT_MAIN),
                        ));
                    }
                    cd.spawn((
                        Text::new(crate::guild_command_deck::LOGISTICS_PRIMER),
                        ui_kit::font(11.5),
                        TextColor(TEXT_DIM),
                    ));
                    cd.spawn((
                        CommandDeckActionBtn,
                        bevy::ui_widgets::Button,
                        Node {
                            width: Val::Px(260.0),
                            height: Val::Px(32.0),
                            margin: UiRect::top(Val::Px(4.0)),
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(6.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(BTN_OFF),
                        BorderColor::all(STEEL),
                    ))
                    .with_children(|b| {
                        b.spawn((
                            CommandDeckActionBtnText,
                            Text::new("Commission Command Deck (Locked)"),
                            ui_kit::font(13.5),
                            TextColor(GOLD_SOFT),
                        ));
                    });
                });
            });
    });
}

// --- Style tab (GUILD-SUBSTYLE-1) ----------------------------------------------------------------

#[derive(Component)]
pub struct StyleRaceBtn(pub PeoplesId);
/// Sub-style slot 0..3 of the browsed people.
#[derive(Component)]
pub struct StyleSubBtn(pub usize);
#[derive(Component)]
pub struct StyleSubText(pub usize);
#[derive(Component)]
pub struct StyleEmblemBtn(pub gs::Emblem);
#[derive(Component)]
pub struct StyleDivisionBtn(pub gs::Division);
#[derive(Component)]
pub struct StyleAccentBtn(pub gs::AccentTrim);
#[derive(Component)]
pub struct StylePreviewName;
#[derive(Component)]
pub struct StylePreviewDetail;
#[derive(Component)]
pub struct StylePreviewMeaning;
#[derive(Component)]
pub struct StylePreviewKind;
#[derive(Component)]
pub struct StyleSavedText;
#[derive(Component)]
pub struct StyleRankText;
/// Group kind label on the HUD Group badge.
#[derive(Component)]
pub struct GroupBadgeText;
/// The Group panel frame, tinted by the saved accent trim.
#[derive(Component)]
pub struct GroupPanelFrame;

fn style_label(text: &'static str) -> impl Bundle {
    (
        Text::new(text),
        ui_kit::font(12.5),
        TextColor(TEXT_DIM),
        Node {
            margin: UiRect::top(Val::Px(4.0)),
            ..default()
        },
    )
}

fn style_button_row() -> Node {
    Node {
        column_gap: Val::Px(4.0),
        row_gap: Val::Px(4.0),
        flex_wrap: FlexWrap::Wrap,
        ..default()
    }
}

fn spawn_style_page(body: &mut ChildSpawnerCommands) {
    body.spawn((
        GroupPage(GroupTab::Style),
        Node {
            column_gap: Val::Px(12.0),
            ..page_node()
        },
        Visibility::Hidden,
    ))
    .with_children(|page| {
        // Left: controls.
        page.spawn((
            inset_pane(Val::Percent(64.0)),
            BackgroundColor(INSET_BG),
            BorderColor::all(PURPLE),
        ))
        .with_children(|c| {
            c.spawn((
                Text::new(gs::STYLE_INTRO),
                ui_kit::font(12.5),
                TextColor(TEXT_DIM),
            ));
            c.spawn(style_label(gs::BROWSE_LABEL));
            c.spawn(style_button_row()).with_children(|r| {
                for p in GroupState::STYLE_PEOPLES {
                    r.spawn((
                        StyleRaceBtn(p),
                        bevy::ui_widgets::Button,
                        button_node(94.0, 26.0),
                        BackgroundColor(PURPLE_BTN),
                        BorderColor::all(PURPLE),
                    ))
                    .with_children(|b| {
                        b.spawn((
                            Text::new(gs::peoples_label(p)),
                            ui_kit::font(13.5),
                            TextColor(TEXT_MAIN),
                        ));
                    });
                }
            });
            c.spawn(style_label(gs::SUB_STYLE_LABEL));
            c.spawn(style_button_row()).with_children(|r| {
                for i in 0..3 {
                    r.spawn((
                        StyleSubBtn(i),
                        bevy::ui_widgets::Button,
                        button_node(166.0, 26.0),
                        BackgroundColor(PURPLE_BTN),
                        BorderColor::all(PURPLE),
                    ))
                    .with_children(|b| {
                        b.spawn((
                            StyleSubText(i),
                            Text::new(""),
                            ui_kit::font(13.0),
                            TextColor(TEXT_MAIN),
                        ));
                    });
                }
            });
            c.spawn(style_label(gs::EMBLEM_LABEL));
            c.spawn(style_button_row()).with_children(|r| {
                for e in gs::Emblem::ALL {
                    r.spawn((
                        StyleEmblemBtn(e),
                        bevy::ui_widgets::Button,
                        button_node(60.0, 26.0),
                        BackgroundColor(PURPLE_BTN),
                        BorderColor::all(PURPLE),
                    ))
                    .with_children(|b| {
                        b.spawn((Text::new(e.label()), ui_kit::font(12.5), TextColor(TEXT_MAIN)));
                    });
                }
            });
            c.spawn(style_label(gs::DIVISION_LABEL));
            c.spawn(style_button_row()).with_children(|r| {
                for d in gs::Division::ALL {
                    r.spawn((
                        StyleDivisionBtn(d),
                        bevy::ui_widgets::Button,
                        button_node(94.0, 26.0),
                        BackgroundColor(PURPLE_BTN),
                        BorderColor::all(PURPLE),
                    ))
                    .with_children(|b| {
                        b.spawn((Text::new(d.label()), ui_kit::font(12.5), TextColor(TEXT_MAIN)));
                    });
                }
            });
            c.spawn(style_label(gs::ACCENT_LABEL));
            c.spawn(style_button_row()).with_children(|r| {
                for a in gs::AccentTrim::ALL {
                    r.spawn((
                        StyleAccentBtn(a),
                        bevy::ui_widgets::Button,
                        Node {
                            column_gap: Val::Px(6.0),
                            padding: UiRect::axes(Val::Px(7.0), Val::Px(3.0)),
                            height: Val::Px(26.0),
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(6.0)),
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(PURPLE_BTN),
                        BorderColor::all(PURPLE),
                    ))
                    .with_children(|b| {
                        b.spawn((
                            Node {
                                width: Val::Px(14.0),
                                height: Val::Px(14.0),
                                border_radius: BorderRadius::all(Val::Px(3.0)),
                                ..default()
                            },
                            BackgroundColor(a.tincture().color()),
                        ));
                        b.spawn((Text::new(a.label()), ui_kit::font(12.5), TextColor(TEXT_MAIN)));
                    });
                }
            });
            c.spawn((
                StyleRankText,
                Node {
                    margin: UiRect::top(Val::Px(6.0)),
                    ..default()
                },
                Text::new(gs::STYLE_RANK_LINE),
                ui_kit::font(12.0),
                TextColor(TEXT_DIM),
            ));
        });

        // Right: live preview banner.
        page.spawn((
            Node {
                align_items: AlignItems::Center,
                row_gap: Val::Px(6.0),
                ..inset_pane(Val::Percent(36.0))
            },
            BackgroundColor(INSET_BG),
            BorderColor::all(GOLD),
        ))
        .with_children(|v| {
            v.spawn((
                Text::new(gs::PREVIEW_LABEL),
                ui_kit::font(13.0),
                TextColor(TEXT_DIM),
            ));
            gs::spawn_crest(v, gs::CrestSlot::Preview, 176.0);
            v.spawn((
                StylePreviewKind,
                Node {
                    padding: UiRect::axes(Val::Px(10.0), Val::Px(2.0)),
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(6.0)),
                    ..default()
                },
                BackgroundColor(BTN_OFF),
                BorderColor::all(GOLD),
                Text::new(""),
                ui_kit::font(13.0),
                TextColor(GOLD_SOFT),
            ));
            v.spawn((
                StylePreviewName,
                Text::new(""),
                ui_kit::font(19.0),
                TextColor(GOLD_SOFT),
            ));
            v.spawn((
                StylePreviewDetail,
                Text::new(""),
                ui_kit::font(12.5),
                TextColor(TEXT_MAIN),
            ));
            v.spawn((
                StylePreviewMeaning,
                Text::new(""),
                ui_kit::font(12.5),
                TextColor(TEXT_DIM),
            ));
            v.spawn((
                StyleSavedText,
                Node {
                    margin: UiRect::top(Val::Px(6.0)),
                    ..default()
                },
                Text::new(""),
                ui_kit::font(12.5),
                TextColor(TEXT_MAIN),
            ));
        });
    });
}

// --- Systems -------------------------------------------------------------------------------------

/// Everything that can block or close the Group panel.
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

    /// The pause plate (settings_open), dialogue, the homeland intro, Inventory and Keybinds
    /// hold the toggle, for the key and for the HUD badge click alike.
    fn blocked(&self) -> bool {
        !self.in_yard()
            || self.keybinds.as_deref().is_some_and(|k| {
                k.open && !matches!(k.capture, crate::keybind_remap::CaptureState::Idle)
            })
            || self.quests.as_deref().is_some_and(|q| q.dialogue_open)
    }
}

/// Other panels the Group panel yields to.
#[derive(bevy::ecs::system::SystemParam)]
struct OtherPanels<'w> {
    map: Option<ResMut<'w, MapState>>,
    codex: Option<ResMut<'w, CodexState>>,
    command_deck: Option<ResMut<'w, crate::guild_command_deck::CommandDeckState>>,
}

/// Keys: toggle, Esc close (consumed so pause does not also open), Tab, arrows, stance cycle.
fn group_keys(
    gates: Gates,
    kb: Option<ResMut<ButtonInput<KeyCode>>>,
    binds: Option<Res<crate::keybind_remap::KeybindMap>>,
    mut state: ResMut<GroupState>,
    mut others: OtherPanels,
    badge: Query<(), (Added<Pressed>, With<GroupBadge>)>,
) {
    let Some(mut kb) = kb else {
        return;
    };
    if state.close_request {
        state.close_request = false;
        state.open = false;
    }
    if state.open && !gates.in_yard() {
        state.open = false;
    }
    // Opening the Codex or the World Map closes the Group panel.
    if state.open
        && (others.codex.as_deref().is_some_and(|c| c.open)
            || others.map.as_deref().is_some_and(|m| m.world_open))
    {
        state.open = false;
    }
    if state.open {
        if kb.just_pressed(KeyCode::Escape) {
            state.open = false;
            kb.reset(KeyCode::Escape);
            return;
        }
        if kb.just_pressed(KeyCode::Tab) {
            state.tab = state.tab.next();
            kb.clear_just_pressed(KeyCode::Tab);
        }
        if kb.just_pressed(KeyCode::ArrowUp) {
            state.move_selection(-1);
        }
        if kb.just_pressed(KeyCode::ArrowDown) {
            state.move_selection(1);
        }
        if state.tab == GroupTab::Diplomacy {
            let step = if kb.just_pressed(KeyCode::ArrowRight) {
                1
            } else if kb.just_pressed(KeyCode::ArrowLeft) {
                -1
            } else {
                0
            };
            if step != 0 {
                let peer = state.selected_peer();
                let cur = state.stance(peer);
                let want = if step > 0 {
                    cur.next()
                } else {
                    cur.next().next()
                };
                state.set_stance(peer, want, now_unix());
            }
        }
        // Browsing the Group panel must not walk the player.
        for k in [
            KeyCode::ArrowUp,
            KeyCode::ArrowDown,
            KeyCode::ArrowLeft,
            KeyCode::ArrowRight,
        ] {
            kb.reset(k);
        }
    }
    let claimed = binds.as_deref().is_some_and(group_key_claimed);
    let key = kb.just_pressed(GROUP_KEY) && !claimed;
    // The badge click answers the same guards as the key.
    let click = !badge.is_empty() && (!gates.blocked() || state.open);
    if (key && (!gates.blocked() || state.open)) || click {
        state.open = !state.open;
        if state.open {
            if let Some(m) = others.map.as_deref_mut() {
                m.world_open = false;
            }
            if let Some(c) = others.codex.as_deref_mut() {
                c.open = false;
            }
            if let Some(d) = others.command_deck.as_deref_mut() {
                d.open = false;
            }
        }
    }
}

/// Found the group on first load and load the saved group.
fn group_load(
    mut state: ResMut<GroupState>,
    store: Res<GroupStore>,
    lineage: Option<Res<PlayerLineage>>,
    label: Option<Res<HouseLabel>>,
) {
    if state.loaded {
        return;
    }
    state.loaded = true;
    if let Some(s) = store.load() {
        state.apply_save(&s);
    }
    if !state.founded {
        let peoples = lineage
            .as_deref()
            .map(|l| PeoplesId::from_lineage(l.current))
            .unwrap_or(PeoplesId::Human);
        let you = label
            .as_deref()
            .map(|l| l.house.display_name().to_string())
            .filter(|n| !n.is_empty() && n != "Unnamed")
            .unwrap_or_else(|| "You".to_string());
        state.found(peoples, &you, now_unix());
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct Clicks<'w, 's> {
    tabs: Query<'w, 's, &'static GroupTabBtn, Added<Pressed>>,
    close: Query<'w, 's, (), (Added<Pressed>, With<GroupCloseBtn>)>,
    roster: Query<'w, 's, &'static RosterRow, Added<Pressed>>,
    promote: Query<'w, 's, &'static RosterPromote, Added<Pressed>>,
    demote: Query<'w, 's, &'static RosterDemote, Added<Pressed>>,
    peers: Query<'w, 's, &'static PeerRow, Added<Pressed>>,
    stance: Query<'w, 's, &'static StanceBtn, Added<Pressed>>,
    charter: Query<'w, 's, &'static CharterBtn, Added<Pressed>>,
    style_race: Query<'w, 's, &'static StyleRaceBtn, Added<Pressed>>,
    style_sub: Query<'w, 's, &'static StyleSubBtn, Added<Pressed>>,
    style_emblem: Query<'w, 's, &'static StyleEmblemBtn, Added<Pressed>>,
    style_division: Query<'w, 's, &'static StyleDivisionBtn, Added<Pressed>>,
    style_accent: Query<'w, 's, &'static StyleAccentBtn, Added<Pressed>>,
    deposit: Query<'w, 's, (), (Added<Pressed>, With<DepositBtn>)>,
    withdraw: Query<'w, 's, (), (Added<Pressed>, With<WithdrawBtn>)>,
}

fn group_clicks(mut state: ResMut<GroupState>, c: Clicks) {
    if !state.open {
        return;
    }
    let now = now_unix();
    for t in &c.tabs {
        state.tab = t.0;
    }
    for r in &c.roster {
        if r.0 < state.roster.len() {
            state.roster_sel = r.0;
        }
    }
    for p in &c.promote {
        state.change_rank(p.0, true, now);
    }
    for p in &c.demote {
        state.change_rank(p.0, false, now);
    }
    for p in &c.peers {
        if p.0 < PEER_SLOTS {
            state.peer_sel = p.0;
        }
    }
    for s in &c.stance {
        let peer = state.selected_peer();
        state.set_stance(peer, s.0, now);
    }
    for s in &c.charter {
        state.set_charter(s.0);
    }
    for r in &c.style_race {
        state.browse_style_peoples(r.0);
    }
    for b in &c.style_sub {
        state.pick_sub_style(b.0);
    }
    for e in &c.style_emblem {
        state.pick_emblem(e.0);
    }
    for d in &c.style_division {
        state.pick_division(d.0);
    }
    for a in &c.style_accent {
        state.pick_accent(a.0);
    }
    if !c.deposit.is_empty() {
        state.deposit();
    }
    if !c.withdraw.is_empty() {
        state.withdraw();
    }
    if !c.close.is_empty() {
        state.close_request = true;
    }
}

fn group_persist(mut state: ResMut<GroupState>, store: Res<GroupStore>) {
    if state.dirty && state.loaded {
        state.dirty = false;
        let _ = store.save(&state.to_save());
    }
}

fn group_save_on_exit(
    mut exits: MessageReader<AppExit>,
    state: Res<GroupState>,
    store: Res<GroupStore>,
) {
    if exits.read().next().is_some() && state.loaded {
        let _ = store.save(&state.to_save());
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

type FrameQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Visibility,
        &'static mut Node,
        Has<GroupBadge>,
        Option<&'static GroupPage>,
    ),
    (
        Or<(With<GroupRoot>, With<GroupBadge>, With<GroupPage>)>,
        Without<RosterRow>,
    ),
>;

type RosterRowQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static RosterRow,
        &'static mut Visibility,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
    ),
>;

type PeerRowQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static PeerRow,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
    ),
    (
        Without<GroupTabBtn>,
        Without<StanceBtn>,
        Without<CharterBtn>,
        Without<RosterRankBadge>,
        Without<PeerStanceBadge>,
        Without<RosterRow>,
    ),
>;

type BadgeQ<'w, 's> = Query<
    'w,
    's,
    (
        Option<&'static RosterRankBadge>,
        Option<&'static PeerStanceBadge>,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
    ),
    (
        Or<(With<RosterRankBadge>, With<PeerStanceBadge>)>,
        Without<RosterRow>,
        Without<PeerRow>,
        Without<GroupTabBtn>,
        Without<StanceBtn>,
        Without<CharterBtn>,
    ),
>;

type ButtonQ<'w, 's> = Query<
    'w,
    's,
    (
        Option<&'static GroupTabBtn>,
        Option<&'static StanceBtn>,
        Option<&'static CharterBtn>,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
    ),
    (
        Or<(With<GroupTabBtn>, With<StanceBtn>, With<CharterBtn>)>,
        Without<RosterRow>,
        Without<PeerRow>,
    ),
>;

type PlainTextQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Text,
        Has<GroupHeaderText>,
        Has<GroupNoticeText>,
        Has<PeerDetailText>,
        Has<CharterNameText>,
        Has<TreasuryText>,
        Has<PurseText>,
        Option<&'static LogLine>,
    ),
    Or<(
        With<GroupHeaderText>,
        With<GroupNoticeText>,
        With<PeerDetailText>,
        With<CharterNameText>,
        With<TreasuryText>,
        With<PurseText>,
        With<LogLine>,
    )>,
>;

type RosterTextQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Text,
        Option<&'static mut TextColor>,
        Option<&'static RosterName>,
        Option<&'static RosterRole>,
        Option<&'static RosterScore>,
        Option<&'static RosterRankText>,
    ),
    (
        Or<(
            With<RosterName>,
            With<RosterRole>,
            With<RosterScore>,
            With<RosterRankText>,
        )>,
        Without<GroupHeaderText>,
        Without<GroupNoticeText>,
        Without<PeerDetailText>,
        Without<CharterNameText>,
        Without<TreasuryText>,
        Without<PurseText>,
        Without<LogLine>,
        Without<PeerCharter>,
        Without<PeerStanceText>,
        Without<PeerName>,
    ),
>;

type PeerTextQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Text,
        Option<&'static PeerCharter>,
        Option<&'static PeerStanceText>,
        Option<&'static PeerName>,
    ),
    (
        Or<(With<PeerCharter>, With<PeerStanceText>, With<PeerName>)>,
        Without<GroupHeaderText>,
        Without<GroupNoticeText>,
        Without<PeerDetailText>,
        Without<CharterNameText>,
        Without<TreasuryText>,
        Without<PurseText>,
        Without<LogLine>,
    ),
>;

#[derive(bevy::ecs::system::SystemParam)]
struct Texts<'w, 's> {
    plain: PlainTextQ<'w, 's>,
    roster: RosterTextQ<'w, 's>,
    peers: PeerTextQ<'w, 's>,
}

#[derive(bevy::ecs::system::SystemParam)]
struct SyncViews<'w, 's> {
    frame: FrameQ<'w, 's>,
    roster_rows: RosterRowQ<'w, 's>,
    peer_rows: PeerRowQ<'w, 's>,
    badges: BadgeQ<'w, 's>,
    buttons: ButtonQ<'w, 's>,
    texts: Texts<'w, 's>,
}

fn sync_group_ui(state: Res<GroupState>, gates: Gates, mut views: SyncViews) {
    let SyncViews {
        frame,
        roster_rows,
        peer_rows,
        badges,
        buttons,
        texts,
    } = &mut views;

    let badge_on = !state.open && !gates.blocked();
    for (mut v, mut node, badge, page) in frame.iter_mut() {
        if let Some(p) = page {
            // Hidden pages must leave the layout, or they push the shown page aside.
            let want = if p.0 == state.tab {
                Display::Flex
            } else {
                Display::None
            };
            if node.display != want {
                node.display = want;
            }
            v.set_if_neq(if p.0 == state.tab {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        } else if badge {
            show(v, badge_on);
        } else {
            show(v, state.open);
        }
    }
    if !state.open {
        return;
    }
    let peer = state.selected_peer();
    for (mut t, header, notice, detail, cname, treasury, purse, log) in texts.plain.iter_mut() {
        if header {
            set_text(&mut t, &state.header_line());
        } else if notice {
            set_text(&mut t, &state.notice);
        } else if detail {
            set_text(
                &mut t,
                &format!(
                    "{}\n{}  ·  {}\nStance: {}",
                    peer.name(),
                    peer.charter().label(),
                    peer.home(),
                    state.stance(peer).label()
                ),
            );
        } else if cname {
            set_text(
                &mut t,
                &format!("{}  ·  {} charter", state.name, state.charter.label()),
            );
        } else if treasury {
            set_text(&mut t, &format!("{} Reserve", state.treasury));
        } else if purse {
            set_text(&mut t, &format!("Your Reserve: {}", state.purse));
        } else if let Some(l) = log {
            let line = state
                .log
                .get(l.0)
                .map(|e| format!("{}  {}", stamp(e.at), e.line))
                .unwrap_or_default();
            set_text(&mut t, &line);
        }
    }
    for (mut t, color, name, role, score, rank) in texts.roster.iter_mut() {
        let i = name
            .map(|n| n.0)
            .or(role.map(|n| n.0))
            .or(score.map(|n| n.0))
            .or(rank.map(|n| n.0))
            .unwrap_or(0);
        let Some(m) = state.roster.get(i) else {
            set_text(&mut t, "");
            continue;
        };
        if name.is_some() {
            let label = if m.you {
                format!("{} (You)", m.name)
            } else {
                m.name.clone()
            };
            set_text(&mut t, &label);
            if let Some(mut c) = color {
                *c = TextColor(if i == state.roster_sel {
                    GOLD_SOFT
                } else {
                    TEXT_MAIN
                });
            }
        } else if role.is_some() {
            set_text(&mut t, &m.role);
        } else if score.is_some() {
            set_text(&mut t, &m.contribution.to_string());
        } else {
            set_text(&mut t, m.rank.label());
        }
    }
    for (mut t, charter, stance, name) in texts.peers.iter_mut() {
        if let Some(n) = name {
            match state.peer_at(n.0) {
                Some(p) => set_text(&mut t, p.name()),
                None => set_text(&mut t, ""),
            }
        }
        if let Some(c) = charter {
            match state.peer_at(c.0) {
                Some(p) => set_text(&mut t, &format!("{}  ·  {}", p.charter().label(), p.home())),
                None => set_text(&mut t, ""),
            }
        } else if let Some(s) = stance {
            match state.peer_at(s.0) {
                Some(p) => set_text(&mut t, state.stance(p).label()),
                None => set_text(&mut t, ""),
            }
        }
    }
    for (row, mut v, mut bg, mut bc) in roster_rows.iter_mut() {
        match state.roster.get(row.0) {
            Some(_) => {
                v.set_if_neq(Visibility::Inherited);
                let sel = row.0 == state.roster_sel;
                *bg = BackgroundColor(if sel { PURPLE_DEEP } else { ROW_BG });
                *bc = BorderColor::all(if sel { GOLD } else { ROW_BG });
            }
            None => {
                v.set_if_neq(Visibility::Hidden);
            }
        }
    }
    for (row, mut bg, mut bc) in peer_rows.iter_mut() {
        let sel = row.0 == state.peer_sel;
        *bg = BackgroundColor(if sel { PURPLE_DEEP } else { ROW_BG });
        *bc = BorderColor::all(if sel { GOLD } else { ROW_BG });
    }
    for (rank, stance, mut bg, mut bc) in badges.iter_mut() {
        if let Some(r) = rank {
            if let Some(m) = state.roster.get(r.0) {
                *bg = BackgroundColor(BTN_OFF);
                *bc = BorderColor::all(m.rank.badge());
            }
        } else if let Some(s) = stance {
            let stance_of = state.peer_at(s.0).map(|p| state.stance(p));
            let c = stance_of.map(DiplomacyStance::badge).unwrap_or(STEEL);
            let ally = stance_of == Some(DiplomacyStance::Ally);
            *bg = BackgroundColor(c);
            *bc = BorderColor::all(if ally { GOLD } else { c });
        }
    }
    let cur = state.stance(peer);
    for (tab, stance, charter, mut bg, mut bc) in buttons.iter_mut() {
        let active = tab.is_some_and(|t| t.0 == state.tab)
            || stance.is_some_and(|s| s.0 == cur)
            || charter.is_some_and(|c| c.0 == state.charter);
        *bg = BackgroundColor(if active { PURPLE_DEEP } else { PURPLE_BTN });
        let edge = if active {
            GOLD
        } else if let Some(s) = stance {
            s.0.badge()
        } else {
            PURPLE
        };
        *bc = BorderColor::all(edge);
    }
}

// --- Style tab sync (GUILD-SUBSTYLE-1) -----------------------------------------------------------

type StyleBtnQ<'w, 's> = Query<
    'w,
    's,
    (
        Option<&'static StyleRaceBtn>,
        Option<&'static StyleSubBtn>,
        Option<&'static StyleEmblemBtn>,
        Option<&'static StyleDivisionBtn>,
        Option<&'static StyleAccentBtn>,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
    ),
    (
        Or<(
            With<StyleRaceBtn>,
            With<StyleSubBtn>,
            With<StyleEmblemBtn>,
            With<StyleDivisionBtn>,
            With<StyleAccentBtn>,
        )>,
        Without<gs::CrestFrame>,
        Without<gs::CrestField>,
        Without<gs::CrestDivision>,
        Without<gs::CrestEmblemPart>,
    ),
>;

type StyleTextQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Text,
        Option<&'static StyleSubText>,
        Has<StylePreviewName>,
        Has<StylePreviewDetail>,
        Has<StylePreviewMeaning>,
        Has<StylePreviewKind>,
        Has<StyleSavedText>,
        Has<GroupBadgeText>,
    ),
    Or<(
        With<StyleSubText>,
        With<StylePreviewName>,
        With<StylePreviewDetail>,
        With<StylePreviewMeaning>,
        With<StylePreviewKind>,
        With<StyleSavedText>,
        With<GroupBadgeText>,
    )>,
>;

type StyleFrameQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut BorderColor,
        Has<GroupPanelFrame>,
        Option<&'static StylePreviewKind>,
    ),
    (
        Or<(With<GroupPanelFrame>, With<StylePreviewKind>)>,
        Without<GroupBadge>,
        Without<gs::CrestFrame>,
        Without<gs::CrestEmblemPart>,
        Without<StyleRaceBtn>,
        Without<StyleSubBtn>,
        Without<StyleEmblemBtn>,
        Without<StyleDivisionBtn>,
        Without<StyleAccentBtn>,
    ),
>;

type StyleBadgeQ<'w, 's> = Query<
    'w,
    's,
    &'static mut BorderColor,
    (
        With<GroupBadge>,
        Without<GroupPanelFrame>,
        Without<StylePreviewKind>,
        Without<gs::CrestFrame>,
        Without<gs::CrestEmblemPart>,
        Without<StyleRaceBtn>,
        Without<StyleSubBtn>,
        Without<StyleEmblemBtn>,
        Without<StyleDivisionBtn>,
        Without<StyleAccentBtn>,
    ),
>;

#[derive(bevy::ecs::system::SystemParam)]
struct StyleViews<'w, 's> {
    buttons: StyleBtnQ<'w, 's>,
    texts: StyleTextQ<'w, 's>,
    frames: StyleFrameQ<'w, 's>,
    badge: StyleBadgeQ<'w, 's>,
    crest: gs::CrestPaint<'w, 's>,
}

fn style_detail(style: gs::GroupStyle) -> String {
    format!(
        "{}  ·  {}  ·  {} trim",
        style.emblem.label(),
        style.division.label(),
        style.accent.label()
    )
}

fn sync_style_ui(state: Res<GroupState>, mut views: StyleViews) {
    let saved = state.style;
    let accent = saved.accent.tincture().color();
    for (mut bc, panel, kind) in views.frames.iter_mut() {
        if panel {
            *bc = BorderColor::all(accent);
        } else if kind.is_some() {
            *bc = BorderColor::all(state.style_draft.accent.tincture().color());
        }
    }
    for mut bc in views.badge.iter_mut() {
        *bc = BorderColor::all(accent);
    }
    for (mut t, _, _, _, _, _, _, badge) in views.texts.iter_mut() {
        if badge {
            set_text(&mut t, &format!("{} {}", BADGE_TEXT, state.charter.label()));
        }
    }
    views.crest.paint(gs::CrestSlot::Header, saved);
    if !state.open || state.tab != GroupTab::Style {
        return;
    }
    let draft = state.style_draft;
    views.crest.paint(gs::CrestSlot::Preview, draft);
    let subs = gs::SubStyle::for_peoples(state.style_browse);
    for (race, sub, emblem, division, accent_btn, mut bg, mut bc) in views.buttons.iter_mut() {
        let active = race.is_some_and(|r| r.0 == state.style_browse)
            || sub.is_some_and(|b| subs.get(b.0) == Some(&draft.sub))
            || emblem.is_some_and(|e| e.0 == draft.emblem)
            || division.is_some_and(|d| d.0 == draft.division)
            || accent_btn.is_some_and(|a| a.0 == draft.accent);
        *bg = BackgroundColor(if active { PURPLE_DEEP } else { PURPLE_BTN });
        let edge = if active {
            GOLD
        } else if let Some(a) = accent_btn {
            a.0.tincture().color()
        } else {
            PURPLE
        };
        *bc = BorderColor::all(edge);
    }
    let d = draft.sub.def();
    for (mut t, sub, name, detail, meaning, kind, saved_text, _) in views.texts.iter_mut() {
        if let Some(i) = sub {
            let label = subs.get(i.0).map(|s| s.def().name).unwrap_or("");
            set_text(&mut t, label);
        } else if name {
            set_text(&mut t, d.name);
        } else if detail {
            set_text(&mut t, &style_detail(draft));
        } else if meaning {
            set_text(
                &mut t,
                &format!("{}  ·  {}", gs::peoples_label(d.peoples), d.meaning),
            );
        } else if kind {
            set_text(&mut t, state.charter.label());
        } else if saved_text {
            let line = if saved == draft {
                format!("Saved: {}  ·  {}", saved.sub.def().name, style_detail(saved))
            } else {
                format!(
                    "Saved: {}  ·  {} (preview not saved)",
                    saved.sub.def().name,
                    style_detail(saved)
                )
            };
            set_text(&mut t, &line);
        }
    }
}

pub struct GuildGroupPlugin;

impl Plugin for GuildGroupPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GroupState>()
            .init_resource::<GroupStore>()
            .add_systems(Startup, spawn_group_ui)
            .add_systems(PreUpdate, group_keys.after(bevy::input::InputSystems))
            .add_systems(
                Update,
                (group_load, group_clicks, sync_group_ui, sync_style_ui, group_persist).chain(),
            )
            .add_systems(Last, group_save_on_exit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::human_inventory::HumanInventory;
    use bevy::input::keyboard::{Key, KeyboardInput};
    use bevy::input::ButtonState;

    fn harness() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins((bevy::input::InputPlugin, crate::input::InputPlugin))
            .add_plugins((
                crate::keybind_remap::KeybindRemapPlugin,
                crate::map_minimap::MapMinimapPlugin,
                CodexBestiaryPluginForTests,
                GuildGroupPlugin,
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

    struct CodexBestiaryPluginForTests;
    impl Plugin for CodexBestiaryPluginForTests {
        fn build(&self, app: &mut App) {
            app.add_plugins(crate::codex_bestiary::CodexBestiaryPlugin);
        }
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

    fn st(app: &App) -> GroupState {
        app.world().resource::<GroupState>().clone()
    }

    fn open_panel(app: &mut App) {
        tap(app, GROUP_KEY);
        assert!(st(app).open);
    }

    fn root_vis(app: &mut App) -> Visibility {
        *app.world_mut()
            .query_filtered::<&Visibility, With<GroupRoot>>()
            .single(app.world())
            .unwrap()
    }

    fn page_vis(app: &mut App, tab: GroupTab) -> Visibility {
        app.world_mut()
            .query::<(&GroupPage, &Visibility)>()
            .iter(app.world())
            .find(|(p, _)| p.0 == tab)
            .map(|(_, v)| *v)
            .unwrap()
    }

    fn press_button<M: Component>(app: &mut App, pick: impl Fn(&M) -> bool) {
        let e = app
            .world_mut()
            .query::<(Entity, &M)>()
            .iter(app.world())
            .find(|(_, m)| pick(m))
            .map(|(e, _)| e)
            .expect("button exists");
        app.world_mut().entity_mut(e).insert(Pressed);
        app.update();
        app.world_mut().entity_mut(e).remove::<Pressed>();
        app.update();
    }

    fn temp_file(tag: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "gg1-{tag}-{}-{}.json",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or_default()
        ))
    }

    fn founded() -> GroupState {
        let mut s = GroupState::default();
        s.found(PeoplesId::Human, "You", 3_600 * 9 + 60 * 5);
        s
    }

    #[test]
    fn gg1_canon_copy_guard_rejects_drift() {
        let mut s = founded();
        s.set_stance(PeerId::CydruidsOfHeartwood, DiplomacyStance::Enemy, 10);
        s.change_rank(3, true, 11);
        let copy = all_copy(&s);
        assert!(copy.len() > 40, "guard must scan real copy");
        for line in &copy {
            let low = line.to_lowercase();
            for bad in FORBIDDEN_COPY {
                assert!(!low.contains(bad), "{line:?} contains {bad:?}");
            }
        }
        // Peer groups and default names are canon names.
        let names: Vec<&str> = PeerId::ALL.iter().map(|p| p.name()).collect();
        assert_eq!(
            names,
            [
                "Independent Earth Coalition",
                "Cydruids of Heartwood",
                "Quellorian Alliance",
                "Draek Dominion",
                "Prism Choir"
            ]
        );
        for p in PeerId::ALL {
            assert!(!p.home().is_empty());
        }
    }

    #[test]
    fn gg1_group_key_apostrophe_has_no_collision() {
        assert_eq!(GROUP_KEY, KeyCode::Quote);
        assert!(crate::keybind_remap::reserved_live_reason(GROUP_KEY).is_none());
        assert!(!crate::keybind_remap::FIXED_KEYS.contains(&GROUP_KEY));
        assert!(!crate::keybind_remap::SUPPORTED_KEYS.contains(&GROUP_KEY));
        for a in crate::keybind_remap::KeybindAction::ALL {
            assert_ne!(a.default_key(), GROUP_KEY);
        }
        assert_ne!(GROUP_KEY, crate::codex_bestiary::CODEX_KEY);
        assert_ne!(GROUP_KEY, crate::aim_assist::CYCLE_KEY);
        // Full-source census: no other file in client/src reads the apostrophe.
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let needle = concat!("KeyCode::", "Quote");
        let mut readers = Vec::new();
        let mut stack = vec![dir.clone()];
        let mut scanned = 0;
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(&d).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    scanned += 1;
                    if p.file_name().is_some_and(|n| n == "guild_group.rs") {
                        continue;
                    }
                    let src = std::fs::read_to_string(&p).unwrap();
                    if src.contains(needle) {
                        readers.push(p.display().to_string());
                    }
                }
            }
        }
        assert!(scanned > 100, "census scanned {scanned} files");
        assert!(readers.is_empty(), "apostrophe already read by {readers:?}");
    }

    #[test]
    fn gg1_apostrophe_toggles_panel_and_yields_to_a_rebound_action() {
        let mut app = harness();
        assert!(!st(&app).open);
        assert_eq!(root_vis(&mut app), Visibility::Hidden);
        open_panel(&mut app);
        assert_eq!(root_vis(&mut app), Visibility::Visible);
        tap(&mut app, GROUP_KEY);
        assert!(!st(&app).open, "apostrophe toggles closed");
        assert_eq!(root_vis(&mut app), Visibility::Hidden);
        // Yield rule: a listed action holding the key claims it.
        let mut binds = crate::keybind_remap::KeybindMap::default();
        assert!(!group_key_claimed(&binds));
        let outcome = binds.rebind(crate::keybind_remap::KeybindAction::Bandage, GROUP_KEY);
        assert_ne!(
            outcome,
            crate::keybind_remap::RebindOutcome::Bound,
            "the apostrophe is not a bindable key, so no action can take it"
        );
        assert!(!group_key_claimed(&binds));
    }

    #[test]
    fn gg1_esc_closes_group_and_is_consumed() {
        let mut app = harness();
        open_panel(&mut app);
        tap(&mut app, KeyCode::Escape);
        assert!(!st(&app).open, "Esc closes the Group panel");
        let kb = app.world().resource::<ButtonInput<KeyCode>>();
        assert!(
            !kb.just_pressed(KeyCode::Escape) && !kb.pressed(KeyCode::Escape),
            "Esc is consumed so pause does not open"
        );
        assert_eq!(root_vis(&mut app), Visibility::Hidden);
    }

    #[test]
    fn gg1_tab_cycles_roster_diplomacy_charter() {
        let mut app = harness();
        open_panel(&mut app);
        assert_eq!(st(&app).tab, GroupTab::Roster);
        assert_eq!(page_vis(&mut app, GroupTab::Roster), Visibility::Inherited);
        tap(&mut app, KeyCode::Tab);
        assert_eq!(st(&app).tab, GroupTab::Diplomacy);
        assert_eq!(
            page_vis(&mut app, GroupTab::Diplomacy),
            Visibility::Inherited
        );
        assert_eq!(page_vis(&mut app, GroupTab::Roster), Visibility::Hidden);
        tap(&mut app, KeyCode::Tab);
        assert_eq!(st(&app).tab, GroupTab::Charter);
        tap(&mut app, KeyCode::Tab);
        assert_eq!(st(&app).tab, GroupTab::Style);
        assert_eq!(page_vis(&mut app, GroupTab::Style), Visibility::Inherited);
        tap(&mut app, KeyCode::Tab);
        assert_eq!(st(&app).tab, GroupTab::Roster);
    }

    #[test]
    fn gg1_arrows_select_and_do_not_walk_the_player() {
        let mut app = harness();
        open_panel(&mut app);
        tap(&mut app, KeyCode::ArrowDown);
        assert_eq!(st(&app).roster_sel, 1);
        let kb = app.world().resource::<ButtonInput<KeyCode>>();
        assert!(!kb.pressed(KeyCode::ArrowDown) && !kb.just_pressed(KeyCode::ArrowDown));
        tap(&mut app, KeyCode::ArrowUp);
        assert_eq!(st(&app).roster_sel, 0);
        tap(&mut app, KeyCode::ArrowUp);
        assert_eq!(st(&app).roster_sel, 3, "wraps to the last member");
        tap(&mut app, KeyCode::Tab);
        tap(&mut app, KeyCode::ArrowDown);
        assert_eq!(st(&app).peer_sel, 1);
    }

    #[test]
    fn gg1_opening_group_closes_codex_and_world_map() {
        let mut app = harness();
        tap(&mut app, crate::codex_bestiary::CODEX_KEY);
        assert!(app.world().resource::<CodexState>().open);
        open_panel(&mut app);
        assert!(
            !app.world().resource::<CodexState>().open,
            "opening Group closes Codex"
        );
        tap(&mut app, GROUP_KEY);
        tap(&mut app, crate::map_minimap::MAP_KEY);
        assert!(app.world().resource::<MapState>().world_open);
        open_panel(&mut app);
        assert!(
            !app.world().resource::<MapState>().world_open,
            "opening Group closes the World Map"
        );
        // And the other way: opening the Codex closes Group.
        tap(&mut app, crate::codex_bestiary::CODEX_KEY);
        app.update();
        assert!(app.world().resource::<CodexState>().open);
        assert!(!st(&app).open, "opening Codex closes Group");
    }

    #[test]
    fn gg1_toggle_is_gated_by_pause_dialogue_intro_and_title() {
        let mut app = harness();
        app.world_mut().resource_mut::<HouseLabel>().settings_open = true;
        tap(&mut app, GROUP_KEY);
        assert!(!st(&app).open, "pause plate holds the toggle");
        app.world_mut().resource_mut::<HouseLabel>().settings_open = false;
        app.world_mut()
            .resource_mut::<StartingQuestState>()
            .dialogue_open = true;
        tap(&mut app, GROUP_KEY);
        assert!(!st(&app).open, "dialogue holds the toggle");
        app.world_mut()
            .resource_mut::<StartingQuestState>()
            .dialogue_open = false;
        *app.world_mut().resource_mut::<LaunchDoor>() = LaunchDoor::Title;
        tap(&mut app, GROUP_KEY);
        assert!(!st(&app).open, "no toggle outside the yard");
        *app.world_mut().resource_mut::<LaunchDoor>() = LaunchDoor::InYard;
        open_panel(&mut app);
    }

    #[test]
    fn gg1_charter_styles_are_one_system_with_no_bonus() {
        let mut s = founded();
        for style in CharterStyle::ALL {
            assert!(s.set_charter(style) || s.charter == style);
            assert_eq!(s.charter, style);
            assert_eq!(style.kind().stat_bonus(), 0);
        }
        assert_eq!(
            CharterStyle::ALL.map(CharterStyle::label),
            ["Guild", "Corporation", "Clan", "Gang"]
        );
        // Charter style changes nothing about ranks, stances or treasury.
        let before = (s.roster.clone(), s.stances, s.treasury);
        s.set_charter(CharterStyle::Guild);
        assert_eq!(before, (s.roster.clone(), s.stances, s.treasury));
    }

    #[test]
    fn gg1_rank_ladder_and_permissions() {
        assert_eq!(
            GroupRank::ALL.map(GroupRank::label),
            ["Leader", "Deputy", "Lieutenant", "Member"]
        );
        assert!(GroupRank::Leader < GroupRank::Deputy);
        assert!(!GroupRank::Lieutenant.can_set_diplomacy());
        assert!(GroupRank::Deputy.can_set_diplomacy());
        assert!(!GroupRank::Member.can_withdraw());
        assert!(GroupRank::Leader.can_edit_charter() && !GroupRank::Deputy.can_edit_charter());
        assert_eq!(GroupRank::Member.promoted(), GroupRank::Lieutenant);
        assert_eq!(GroupRank::Lieutenant.promoted(), GroupRank::Deputy);
        assert_eq!(GroupRank::Deputy.promoted(), GroupRank::Deputy);
        assert_eq!(GroupRank::Deputy.demoted(), GroupRank::Lieutenant);
        assert_eq!(GroupRank::Member.demoted(), GroupRank::Member);
    }

    #[test]
    fn gg1_leader_promotes_and_demotes_below_leader() {
        let mut s = founded();
        assert_eq!(s.your_rank(), GroupRank::Leader);
        assert!(s.change_rank(3, true, 1));
        assert_eq!(s.roster[3].rank, GroupRank::Lieutenant);
        assert!(s.change_rank(3, true, 2));
        assert_eq!(s.roster[3].rank, GroupRank::Deputy);
        assert!(!s.change_rank(3, true, 3), "nobody is promoted to Leader");
        assert!(s.change_rank(3, false, 4));
        assert_eq!(s.roster[3].rank, GroupRank::Lieutenant);
        assert!(!s.change_rank(0, false, 5), "the Leader's own rank stays");
        assert_eq!(
            s.log[0].line,
            format!("Demoted {} to Lieutenant", s.roster[3].name)
        );
    }

    #[test]
    fn gg1_deputy_only_moves_ranks_below_deputy() {
        assert!(may_change_rank(GroupRank::Deputy, GroupRank::Member, true));
        assert!(!may_change_rank(
            GroupRank::Deputy,
            GroupRank::Lieutenant,
            true
        ));
        assert!(!may_change_rank(
            GroupRank::Deputy,
            GroupRank::Deputy,
            false
        ));
        assert!(may_change_rank(
            GroupRank::Leader,
            GroupRank::Lieutenant,
            true
        ));
        assert!(!may_change_rank(
            GroupRank::Lieutenant,
            GroupRank::Member,
            true
        ));
        assert!(!may_change_rank(GroupRank::Member, GroupRank::Member, true));
        assert!(!may_change_rank(
            GroupRank::Leader,
            GroupRank::Leader,
            false
        ));
    }

    #[test]
    fn gg1_diplomacy_flips_in_real_time_with_timestamped_log() {
        let mut s = founded();
        assert_eq!(
            s.stance(PeerId::IndependentEarthCoalition),
            DiplomacyStance::Ally
        );
        assert_eq!(s.stance(PeerId::DraekDominion), DiplomacyStance::Enemy);
        assert_eq!(
            s.stance(PeerId::CydruidsOfHeartwood),
            DiplomacyStance::Neutral
        );
        let n = s.log.len();
        assert!(s.set_stance(PeerId::CydruidsOfHeartwood, DiplomacyStance::Ally, 7_200));
        assert_eq!(s.stance(PeerId::CydruidsOfHeartwood), DiplomacyStance::Ally);
        assert_eq!(s.log.len(), n + 1);
        assert_eq!(s.log[0].line, "Declared Ally with Cydruids of Heartwood");
        assert_eq!(s.log[0].at, 7_200);
        assert_eq!(stamp(7_200), "02:00");
        assert!(s.set_stance(PeerId::DraekDominion, DiplomacyStance::Neutral, 7_300));
        assert_eq!(s.log[0].line, "Set Neutral stance toward Draek Dominion");
        assert!(s.set_stance(PeerId::QuellorianAlliance, DiplomacyStance::Enemy, 7_400));
        assert_eq!(
            s.log[0].line,
            "Declared Enemy stance toward Quellorian Alliance"
        );
        assert!(!s.set_stance(PeerId::QuellorianAlliance, DiplomacyStance::Enemy, 7_500));
        assert_eq!(
            DiplomacyStance::Ally.relation(),
            shared::guild_war::Relation::Allied
        );
        assert_eq!(
            DiplomacyStance::Enemy.relation(),
            shared::guild_war::Relation::Hostile
        );
    }

    #[test]
    fn gg1_lower_ranks_cannot_flip_diplomacy() {
        let mut s = founded();
        s.roster[0].rank = GroupRank::Lieutenant;
        assert!(!s.set_stance(PeerId::DraekDominion, DiplomacyStance::Ally, 1));
        assert_eq!(s.stance(PeerId::DraekDominion), DiplomacyStance::Enemy);
        assert!(s.notice.contains("only the Leader or a Deputy"));
        s.roster[0].rank = GroupRank::Deputy;
        assert!(s.set_stance(PeerId::DraekDominion, DiplomacyStance::Ally, 2));
    }

    #[test]
    fn gg1_stance_badges_use_emerald_steel_ruby() {
        assert_eq!(DiplomacyStance::Ally.badge(), ALLY);
        assert_eq!(DiplomacyStance::Neutral.badge(), STEEL);
        assert_eq!(DiplomacyStance::Enemy.badge(), RUBY);
        assert_ne!(ALLY, STEEL);
        assert_ne!(STEEL, RUBY);
        assert_eq!(DiplomacyStance::Enemy.next(), DiplomacyStance::Ally);
    }

    #[test]
    fn gg1_left_right_cycle_selected_peer_stance() {
        let mut app = harness();
        open_panel(&mut app);
        tap(&mut app, KeyCode::Tab);
        let before = st(&app).stance(PeerId::IndependentEarthCoalition);
        assert_eq!(before, DiplomacyStance::Ally);
        tap(&mut app, KeyCode::ArrowRight);
        assert_eq!(
            st(&app).stance(PeerId::IndependentEarthCoalition),
            DiplomacyStance::Neutral
        );
        tap(&mut app, KeyCode::ArrowLeft);
        assert_eq!(
            st(&app).stance(PeerId::IndependentEarthCoalition),
            DiplomacyStance::Ally
        );
        let kb = app.world().resource::<ButtonInput<KeyCode>>();
        assert!(!kb.pressed(KeyCode::ArrowLeft));
    }

    #[test]
    fn gg1_treasury_deposit_withdraw_and_rank_gates() {
        let mut s = founded();
        let (t0, p0) = (s.treasury, s.purse);
        assert!(s.deposit());
        assert_eq!(
            (s.treasury, s.purse),
            (t0 + TREASURY_STEP, p0 - TREASURY_STEP)
        );
        assert_eq!(s.roster[0].contribution, TREASURY_STEP);
        assert!(s.withdraw());
        assert_eq!((s.treasury, s.purse), (t0, p0));
        s.roster[0].rank = GroupRank::Member;
        assert!(s.deposit(), "members contribute");
        assert!(!s.withdraw(), "members do not withdraw");
        s.purse = 0;
        assert!(!s.deposit());
    }

    #[test]
    fn gg1_command_deck_reads_locked_until_phase_c() {
        assert_eq!(
            COMMAND_DECK_STATUS,
            "Command Deck: Locked — earn through group progression"
        );
        let mut app = harness();
        open_panel(&mut app);
        let texts: Vec<String> = app
            .world_mut()
            .query_filtered::<&Text, With<CommandDeckText>>()
            .iter(app.world())
            .map(|t| t.0.clone())
            .collect();
        assert_eq!(texts, vec![COMMAND_DECK_STATUS.to_string()]);
    }

    #[test]
    fn gg1_log_is_bounded_newest_first() {
        let mut s = founded();
        for i in 0..(LOG_CAP as u64 + 10) {
            let want = if i % 2 == 0 {
                DiplomacyStance::Neutral
            } else {
                DiplomacyStance::Enemy
            };
            s.set_stance(PeerId::QuellorianAlliance, want, i);
        }
        assert_eq!(s.log.len(), LOG_CAP);
        assert!(s.log[0].at > s.log[1].at);
    }

    #[test]
    fn gg1_persistence_round_trips_through_isolated_file() {
        assert_eq!(
            GroupStore::default(),
            GroupStore(GroupStoreTarget::Disabled)
        );
        let path = temp_file("persist");
        let mut s = founded();
        s.set_stance(PeerId::QuellorianAlliance, DiplomacyStance::Ally, 99);
        s.set_charter(CharterStyle::Clan);
        s.deposit();
        let store = GroupStore(GroupStoreTarget::File(path.clone()));
        store.save(&s.to_save()).unwrap();
        let mut back = GroupState::default();
        back.apply_save(&store.load().unwrap());
        assert_eq!(back.charter, CharterStyle::Clan);
        assert_eq!(
            back.stance(PeerId::QuellorianAlliance),
            DiplomacyStance::Ally
        );
        assert_eq!(back.treasury, s.treasury);
        assert_eq!(back.log, s.log);
        assert_eq!(back.roster, s.roster);

        let mut app = harness();
        app.insert_resource(GroupStore(GroupStoreTarget::File(path.clone())));
        {
            let mut g = app.world_mut().resource_mut::<GroupState>();
            g.loaded = false;
        }
        app.update();
        assert_eq!(
            st(&app).charter,
            CharterStyle::Clan,
            "boot loads the saved group"
        );
        open_panel(&mut app);
        tap(&mut app, KeyCode::Tab);
        tap(&mut app, KeyCode::Tab);
        press_button::<DepositBtn>(&mut app, |_| true);
        let again = store.load().unwrap();
        assert_eq!(
            again.treasury,
            s.treasury + TREASURY_STEP,
            "deposit is saved"
        );
        let _ = std::fs::remove_file(&path);
        let bad = temp_file("bad");
        std::fs::write(&bad, "{not json").unwrap();
        assert!(GroupStore(GroupStoreTarget::File(bad.clone()))
            .load()
            .is_none());
        let _ = std::fs::remove_file(&bad);
    }

    #[test]
    fn gg1_mouse_clicks_switch_tabs_stances_charter_and_ranks() {
        let mut app = harness();
        open_panel(&mut app);
        press_button::<GroupTabBtn>(&mut app, |t| t.0 == GroupTab::Diplomacy);
        assert_eq!(st(&app).tab, GroupTab::Diplomacy);
        press_button::<PeerRow>(&mut app, |p| p.0 == 1);
        assert_eq!(st(&app).peer_sel, 1);
        press_button::<StanceBtn>(&mut app, |s| s.0 == DiplomacyStance::Enemy);
        assert_eq!(
            st(&app).stance(PeerId::CydruidsOfHeartwood),
            DiplomacyStance::Enemy
        );
        press_button::<GroupTabBtn>(&mut app, |t| t.0 == GroupTab::Charter);
        press_button::<CharterBtn>(&mut app, |c| c.0 == CharterStyle::Gang);
        assert_eq!(st(&app).charter, CharterStyle::Gang);
        press_button::<WithdrawBtn>(&mut app, |_| true);
        assert_eq!(st(&app).treasury, TREASURY_START - TREASURY_STEP);
        press_button::<GroupTabBtn>(&mut app, |t| t.0 == GroupTab::Roster);
        press_button::<RosterPromote>(&mut app, |p| p.0 == 3);
        assert_eq!(st(&app).roster[3].rank, GroupRank::Lieutenant);
        press_button::<RosterDemote>(&mut app, |p| p.0 == 3);
        assert_eq!(st(&app).roster[3].rank, GroupRank::Member);
        press_button::<GroupCloseBtn>(&mut app, |_| true);
        app.update();
        assert!(!st(&app).open, "close button closes");
    }

    #[test]
    fn gg1_badge_click_opens_and_panel_size_fits_1280x800() {
        let mut app = harness();
        press_button::<GroupBadge>(&mut app, |_| true);
        assert!(st(&app).open, "badge click opens Group");
        const { assert!(PANEL_W <= 940.0) };
        const { assert!(PANEL_H <= 620.0) };
        assert_eq!(BADGE_TEXT, "['] Group");
    }

    #[test]
    fn gg1_badge_click_answers_the_same_guards_as_the_key() {
        let mut app = harness();
        app.world_mut().resource_mut::<HouseLabel>().settings_open = true;
        press_button::<GroupBadge>(&mut app, |_| true);
        assert!(!st(&app).open, "pause plate holds the badge click");
        app.world_mut().resource_mut::<HouseLabel>().settings_open = false;
        app.world_mut()
            .resource_mut::<StartingQuestState>()
            .dialogue_open = true;
        press_button::<GroupBadge>(&mut app, |_| true);
        assert!(!st(&app).open, "dialogue holds the badge click");
        app.world_mut()
            .resource_mut::<StartingQuestState>()
            .dialogue_open = false;
        app.init_resource::<HumanInventory>();
        app.world_mut().resource_mut::<HumanInventory>().open = true;
        press_button::<GroupBadge>(&mut app, |_| true);
        // UI-MODAL-ESC-1: the badge click and the key open Group over Inventory
        // and close Inventory, so the two never stack.
        assert!(st(&app).open, "badge click opens Group over Inventory");
        assert!(
            !app.world().resource::<HumanInventory>().open,
            "opening Group closes Inventory"
        );
        tap(&mut app, GROUP_KEY);
        assert!(!st(&app).open, "the key closes Group again");
        app.world_mut().resource_mut::<HumanInventory>().open = false;
        press_button::<GroupBadge>(&mut app, |_| true);
        assert!(
            st(&app).open,
            "badge click opens Group once nothing blocks it"
        );
        // While open, the badge still closes the panel even if a guard comes up.
        app.world_mut().resource_mut::<HouseLabel>().settings_open = true;
        press_button::<GroupBadge>(&mut app, |_| true);
        assert!(!st(&app).open, "an open panel can always be closed");
    }

    #[test]
    fn gg1_founding_follows_starting_people() {
        for p in PeoplesId::ALL {
            let mut s = GroupState::default();
            s.found(p, "You", 0);
            assert_eq!(s.name, default_group_name(p));
            assert_eq!(s.roster.len(), 4);
            assert_eq!(s.roster[0].rank, GroupRank::Leader);
            assert_eq!(s.roster[1].rank, GroupRank::Deputy);
            assert_eq!(s.roster[2].rank, GroupRank::Lieutenant);
            assert_eq!(s.roster[3].rank, GroupRank::Member);
            assert!(s.roster[0].you);
        }
        let app = harness();
        assert!(st(&app).founded);
    }

    #[test]
    fn gg1_diplomacy_tab_shows_peer_stances_and_log() {
        let mut app = harness();
        open_panel(&mut app);
        tap(&mut app, KeyCode::Tab);
        let stances: Vec<String> = app
            .world_mut()
            .query::<(&PeerStanceText, &Text)>()
            .iter(app.world())
            .map(|(_, t)| t.0.clone())
            .collect();
        for want in ["Ally", "Neutral", "Enemy"] {
            assert!(
                stances.iter().any(|s| s == want),
                "{want} badge missing in {stances:?}"
            );
        }
        let log: Vec<String> = app
            .world_mut()
            .query::<(&LogLine, &Text)>()
            .iter(app.world())
            .map(|(_, t)| t.0.clone())
            .collect();
        assert!(log
            .iter()
            .any(|l| l.contains("Declared Ally with Independent Earth Coalition")));
    }
    fn founded_as(p: PeoplesId) -> GroupState {
        let mut s = GroupState::default();
        s.found(p, "You", 3_600 * 9 + 60 * 5);
        s
    }

    #[test]
    fn gg1_peer_list_excludes_own_group_for_every_people() {
        let pool = [
            "Independent Earth Coalition",
            "Cydruids of Heartwood",
            "Quellorian Alliance",
            "Draek Dominion",
            "Prism Choir",
        ];
        for p in PeoplesId::ALL {
            let s = founded_as(p);
            let peers = s.peers();
            assert_eq!(peers.len(), 4, "{p:?} sees four peers");
            let names: Vec<&str> = peers.iter().map(|x| x.name()).collect();
            for n in &names {
                assert!(pool.contains(n), "{n} is a canon peer");
                assert_ne!(*n, s.name, "{p:?} never lists its own group {n}");
            }
            let mut uniq = names.clone();
            uniq.sort_unstable();
            uniq.dedup();
            assert_eq!(uniq.len(), 4, "{p:?} peers are distinct: {names:?}");
            if let Some(own) = PeerId::own_group(p) {
                assert!(!peers.contains(&own), "{p:?} own group is not a peer");
                assert_eq!(own.name(), s.name, "own group matches the founded name");
                let mut t = founded_as(p);
                for st in DiplomacyStance::ALL {
                    assert!(!t.set_stance(own, st, 20), "{p:?} cannot declare on itself");
                }
            }
            for (i, peer) in peers.iter().enumerate() {
                assert_eq!(s.peer_at(i), Some(*peer));
            }
        }
        let human: Vec<&str> = founded_as(PeoplesId::Human)
            .peers()
            .map(|x| x.name())
            .to_vec();
        assert_eq!(
            human,
            [
                "Independent Earth Coalition",
                "Cydruids of Heartwood",
                "Quellorian Alliance",
                "Draek Dominion"
            ]
        );
        let cyd: Vec<&str> = founded_as(PeoplesId::Cydruid)
            .peers()
            .map(|x| x.name())
            .to_vec();
        assert_eq!(
            cyd,
            [
                "Independent Earth Coalition",
                "Quellorian Alliance",
                "Draek Dominion",
                "Prism Choir"
            ]
        );
        // A save keeps the starting people, so the peer list survives a reload.
        for p in PeoplesId::ALL {
            let s = founded_as(p);
            let mut t = GroupState::default();
            t.apply_save(&s.to_save());
            assert_eq!(t.peoples, p);
            assert_eq!(t.peers(), s.peers());
        }
    }

    #[test]
    fn gg1_starting_stances_match_starting_people_canon() {
        use DiplomacyStance::{Ally, Enemy, Neutral};
        use PeerId::{
            CydruidsOfHeartwood as CYD, DraekDominion as DRA, IndependentEarthCoalition as IEC,
            PrismChoir as PRI, QuellorianAlliance as QUE,
        };
        let cases = [
            (
                PeoplesId::Human,
                [(IEC, Ally), (CYD, Neutral), (QUE, Neutral), (DRA, Enemy)],
            ),
            (
                PeoplesId::Ambrosian,
                [(IEC, Ally), (CYD, Neutral), (QUE, Neutral), (DRA, Enemy)],
            ),
            (
                PeoplesId::Cydruid,
                [(IEC, Neutral), (QUE, Neutral), (DRA, Enemy), (PRI, Neutral)],
            ),
            (
                PeoplesId::Quellorian,
                [(IEC, Ally), (CYD, Neutral), (DRA, Enemy), (PRI, Neutral)],
            ),
            (
                PeoplesId::Draek,
                [(IEC, Enemy), (CYD, Neutral), (QUE, Enemy), (PRI, Neutral)],
            ),
        ];
        for (p, want) in cases {
            let s = founded_as(p);
            for (peer, st) in want {
                assert!(s.peers().contains(&peer), "{p:?} lists {}", peer.name());
                assert_eq!(s.stance(peer), st, "{p:?} toward {}", peer.name());
            }
            for peer in s.peers() {
                assert_eq!(starting_stance(p, peer), s.stance(peer));
            }
            if let Some(own) = PeerId::own_group(p) {
                assert_ne!(
                    s.stance(own),
                    Enemy,
                    "{p:?} is never Enemy to its own group"
                );
            }
            // The founding log is newest first, like later live entries.
            let lines: Vec<&str> = s.log.iter().map(|e| e.line.as_str()).collect();
            let expected: Vec<String> = s
                .peers()
                .iter()
                .filter(|x| s.stance(**x) != Neutral)
                .map(|x| s.stance(*x).log_line(x.name()))
                .collect();
            assert_eq!(
                lines,
                expected
                    .iter()
                    .map(String::as_str)
                    .rev()
                    .collect::<Vec<_>>()
            );
        }
        // Draek founding log: Enemy lines for the Quellorian Alliance first, then the Coalition.
        let d = founded_as(PeoplesId::Draek);
        let lines: Vec<&str> = d.log.iter().map(|e| e.line.as_str()).collect();
        assert_eq!(lines.len(), 2, "{lines:?}");
        assert!(lines[0].contains("Quellorian Alliance"), "{lines:?}");
        assert!(
            lines[1].contains("Independent Earth Coalition"),
            "{lines:?}"
        );
    }

    #[test]
    fn scs2_guild_name_strips_bidi_and_controls_and_keeps_valid_names() {
        let mut s = founded();
        let mut save = s.to_save();
        let bidi = char::from_u32(0x202E).unwrap();
        let nl = char::from_u32(0x0A).unwrap();
        save.name = format!("Coalition{bidi} Reach{nl}");
        let mut back = GroupState::default();
        back.apply_save(&save);
        assert_eq!(back.name, "Coalition Reach");
        assert_eq!(back.peoples, PeoplesId::Human);

        save.name = "Cydruids of Heartwood".to_string();
        save.peoples = None;
        let mut back = GroupState::default();
        back.apply_save(&save);
        assert_eq!(back.name, "Cydruids of Heartwood");
        assert_eq!(back.peoples, PeoplesId::Cydruid);
        let _ = &mut s;
    }

    fn scs3_save_with_roster(roster: Vec<RosterMember>) -> GroupSave {
        let mut save = founded().to_save();
        save.roster = roster;
        save
    }

    #[test]
    fn scs3_loaded_roster_strings_drop_controls_and_newlines() {
        let bidi = char::from_u32(0x202E).unwrap();
        let mut roster = founded().roster;
        roster[0].name = format!("You{bidi}\nLeader");
        roster[1].role = "Off\ticer\r".to_string();
        let mut back = GroupState::default();
        back.apply_save(&scs3_save_with_roster(roster));
        assert_eq!(back.roster[0].name, "You Leader");
        assert_eq!(back.roster[1].role, "Off icer");
        assert!(back
            .roster
            .iter()
            .all(|m| !m.name.chars().any(char::is_control)));
        assert!(back
            .roster
            .iter()
            .all(|m| !m.role.chars().any(char::is_control)));
    }

    #[test]
    fn scs3_loaded_roster_strings_are_clamped() {
        let mut roster = founded().roster;
        roster[1].name = "N".repeat(80);
        roster[1].role = "R".repeat(80);
        let mut back = GroupState::default();
        back.apply_save(&scs3_save_with_roster(roster));
        assert_eq!(back.roster[1].name.chars().count(), ROSTER_TEXT_MAX_CHARS);
        assert_eq!(back.roster[1].role.chars().count(), ROSTER_TEXT_MAX_CHARS);
    }

    #[test]
    fn scs3_blank_after_sanitize_uses_fallback() {
        let bidi = char::from_u32(0x202E).unwrap();
        let mut roster = founded().roster;
        roster[0].name = "\n\t".to_string();
        roster[1].name = bidi.to_string();
        roster[1].role = "   ".to_string();
        let mut save = scs3_save_with_roster(roster);
        save.name = format!("\n{bidi}");
        save.log = vec![DiplomacyLogEntry {
            at: 1,
            line: format!("Ally\nnow{bidi}"),
        }];
        let mut back = GroupState::default();
        back.apply_save(&save);
        assert_eq!(back.roster[0].name, "You");
        assert_eq!(back.roster[1].name, "Member");
        assert_eq!(back.roster[1].role, "Member");
        assert_eq!(back.name, default_group_name(back.peoples));
        assert_eq!(back.log[0].line, "Ally now");
    }

    #[test]
    fn scs3_oversized_roster_truncates_and_keeps_you() {
        let mut roster = founded().roster;
        let you = roster[0].clone();
        roster.remove(0);
        for i in 0..20 {
            roster.push(RosterMember {
                name: format!("Member {i}"),
                rank: GroupRank::Member,
                role: "Member".to_string(),
                contribution: 0,
                you: false,
            });
        }
        roster.push(you);
        assert!(roster.len() > ROSTER_SAVE_CAP);
        assert!(!roster[..ROSTER_SAVE_CAP].iter().any(|m| m.you));
        let mut back = GroupState::default();
        back.apply_save(&scs3_save_with_roster(roster));
        assert_eq!(back.roster.len(), ROSTER_SAVE_CAP);
        assert_eq!(back.roster.iter().filter(|m| m.you).count(), 1);
    }

    // --- GUILD-SUBSTYLE-1 ------------------------------------------------------------------------

    fn open_style_tab(app: &mut App) {
        open_panel(app);
        for _ in 0..3 {
            tap(app, KeyCode::Tab);
        }
        assert_eq!(st(app).tab, GroupTab::Style);
    }

    #[test]
    fn guild_substyle_leader_picks_sub_style_emblem_division_and_accent() {
        let mut app = harness();
        open_style_tab(&mut app);
        assert_eq!(st(&app).style, gs::GroupStyle::default_for(PeoplesId::Human));
        press_button::<StyleRaceBtn>(&mut app, |b| b.0 == PeoplesId::Ambrosian);
        assert_eq!(st(&app).style_browse, PeoplesId::Ambrosian);
        assert_eq!(st(&app).style, gs::GroupStyle::default_for(PeoplesId::Human));
        press_button::<StyleSubBtn>(&mut app, |b| b.0 == 0);
        assert_eq!(st(&app).style.sub, gs::SubStyle::PrismChoir);
        assert_eq!(st(&app).style, gs::GroupStyle::of(gs::SubStyle::PrismChoir));
        assert!(st(&app).dirty || st(&app).notice.contains("style saved"));
        press_button::<StyleEmblemBtn>(&mut app, |b| b.0 == gs::Emblem::Well);
        assert_eq!(st(&app).style.emblem, gs::Emblem::Well);
        press_button::<StyleDivisionBtn>(&mut app, |b| b.0 == gs::Division::Quarterly);
        assert_eq!(st(&app).style.division, gs::Division::Quarterly);
        press_button::<StyleAccentBtn>(&mut app, |b| b.0 == gs::AccentTrim::Blush);
        assert_eq!(st(&app).style.accent, gs::AccentTrim::Blush);
        assert_eq!(st(&app).style_draft, st(&app).style);
        assert!(st(&app).header_line().contains("Prism Choir"));
    }

    #[test]
    fn guild_substyle_member_previews_only_and_gets_rank_feedback() {
        let mut s = founded();
        for m in s.roster.iter_mut() {
            if m.you {
                m.rank = GroupRank::Member;
            }
        }
        let saved = s.style;
        s.browse_style_peoples(PeoplesId::Draek);
        assert!(!s.pick_sub_style(0));
        assert_eq!(s.style, saved);
        assert_eq!(s.style_draft.sub, gs::SubStyle::BroodSpire);
        assert!(s.notice.starts_with("Member: only the Leader, a Deputy or a Lieutenant"));
        assert!(s.notice.contains("Preview only."));
        for m in s.roster.iter_mut() {
            if m.you {
                m.rank = GroupRank::Lieutenant;
            }
        }
        assert!(s.pick_sub_style(2));
        assert_eq!(s.style.sub, gs::SubStyle::TheUnbound);
    }

    #[test]
    fn guild_substyle_deputy_and_lieutenant_may_edit_member_may_not() {
        assert!(GroupRank::Leader.can_edit_style());
        assert!(GroupRank::Deputy.can_edit_style());
        assert!(GroupRank::Lieutenant.can_edit_style());
        assert!(!GroupRank::Member.can_edit_style());
    }

    #[test]
    fn guild_substyle_old_save_without_style_loads_people_default() {
        let mut s = founded();
        let mut save = s.to_save();
        save.style = None;
        let json = serde_json::to_string(&save).unwrap();
        let mut probe: serde_json::Value = serde_json::from_str(&json).unwrap();
        probe.as_object_mut().unwrap().remove("style");
        let json = serde_json::to_string(&probe).unwrap();
        assert!(!json.contains("\"style\""));
        let mut old: serde_json::Value = serde_json::from_str(&json).unwrap();
        old["peoples"] = serde_json::Value::String("cydruid".into());
        old["name"] = serde_json::Value::String("Cydruids of Heartwood".into());
        let parsed: GroupSave = serde_json::from_value(old).unwrap();
        let mut loaded = GroupState::default();
        loaded.apply_save(&parsed);
        assert_eq!(loaded.style, gs::GroupStyle::default_for(PeoplesId::Cydruid));
        assert_eq!(loaded.style_draft, loaded.style);
    }

    #[test]
    fn guild_substyle_saved_style_round_trips_through_json() {
        let mut s = founded();
        s.browse_style_peoples(PeoplesId::Quellorian);
        assert!(s.pick_sub_style(1));
        assert!(s.pick_division(gs::Division::Chevron));
        let json = serde_json::to_string(&s.to_save()).unwrap();
        let parsed: GroupSave = serde_json::from_str(&json).unwrap();
        let mut loaded = GroupState::default();
        loaded.apply_save(&parsed);
        assert_eq!(loaded.style.sub, gs::SubStyle::TaunRelay);
        assert_eq!(loaded.style.division, gs::Division::Chevron);
        assert_eq!(loaded.style, s.style);
    }

    #[test]
    fn guild_substyle_preview_crest_follows_draft_and_header_follows_saved() {
        let mut app = harness();
        open_style_tab(&mut app);
        press_button::<StyleRaceBtn>(&mut app, |b| b.0 == PeoplesId::Cydruid);
        press_button::<StyleSubBtn>(&mut app, |b| b.0 == 0);
        app.update();
        let shown: Vec<gs::Emblem> = app
            .world_mut()
            .query::<(&gs::CrestEmblem, &Visibility)>()
            .iter(app.world())
            .filter(|(e, v)| e.0 == gs::CrestSlot::Preview && *v != Visibility::Hidden)
            .map(|(e, _)| e.1)
            .collect();
        assert_eq!(shown, vec![gs::Emblem::Frame]);
        let header: Vec<_> = app
            .world_mut()
            .query::<(&gs::CrestFrame, &BackgroundColor)>()
            .iter(app.world())
            .filter(|(f, _)| f.0 == gs::CrestSlot::Header)
            .map(|(_, bg)| bg.0)
            .collect();
        assert_eq!(header, vec![st(&app).style.accent.tincture().color()]);
        assert_eq!(page_vis(&mut app, GroupTab::Style), Visibility::Inherited);
    }

    #[test]
    fn guild_substyle_emblem_parts_paint_charge_and_field_cutouts() {
        let mut app = harness();
        open_style_tab(&mut app);

        fn preview_parts(
            app: &mut App,
            emblem: gs::Emblem,
        ) -> Vec<(bool, bool, Color, Color)> {
            let parents: Vec<(Entity, gs::Emblem, Visibility)> = app
                .world_mut()
                .query::<(Entity, &gs::CrestEmblem, &Visibility)>()
                .iter(app.world())
                .filter(|(_, e, _)| e.0 == gs::CrestSlot::Preview)
                .map(|(id, e, v)| (id, e.1, *v))
                .collect();
            let shown: Vec<Entity> = parents
                .iter()
                .filter(|(_, e, v)| *e == emblem && *v != Visibility::Hidden)
                .map(|(id, _, _)| *id)
                .collect();
            assert_eq!(shown.len(), 1, "one visible preview {emblem:?}");
            let parent = shown[0];
            app.world_mut()
                .query::<(&gs::CrestEmblemPart, &BackgroundColor, &BorderColor, &ChildOf)>()
                .iter(app.world())
                .filter(|(p, _, _, child)| p.slot == gs::CrestSlot::Preview && child.parent() == parent)
                .map(|(p, bg, bc, _)| (p.cut, p.outline, bg.0, bc.top))
                .collect()
        }

        // Human: Sanctuary Marshal, Stavehold. The doorway cut-out is the navy field, not gold.
        assert_eq!(st(&app).style.sub, gs::SubStyle::SanctuaryMarshal);
        let gold = gs::GOLD.color();
        let navy = gs::NAVY.color();
        let stave = preview_parts(&mut app, gs::Emblem::Stavehold);
        let door: Vec<_> = stave.iter().filter(|(cut, _, _, _)| *cut).collect();
        assert_eq!(door.len(), 1, "Stavehold has one doorway cut-out");
        assert!(!door[0].1, "doorway is a filled cut-out");
        assert_eq!(door[0].2, navy, "Stavehold doorway cut-out uses the field");
        assert_ne!(door[0].2, gold, "Stavehold doorway cut-out is not spawn gold");
        assert!(stave.iter().any(|(cut, outline, bg, _)| !cut && !outline && *bg == gold));

        // Ambrosian: Prism Choir. Inner rays are filled Pearl.
        press_button::<StyleRaceBtn>(&mut app, |b| b.0 == PeoplesId::Ambrosian);
        press_button::<StyleSubBtn>(&mut app, |b| b.0 == 0);
        app.update();
        assert_eq!(st(&app).style.sub, gs::SubStyle::PrismChoir);
        let pearl = gs::PEARL.color();
        let prism = preview_parts(&mut app, gs::Emblem::Prism);
        assert!(!prism.is_empty());
        for (cut, outline, bg, bc) in &prism {
            assert!(!cut && !outline, "Prism parts are filled charge bars");
            assert_eq!(*bg, pearl, "Prism rays are Pearl");
            assert_eq!(*bc, Color::NONE);
            assert_ne!(*bg, gold, "Prism rays are not spawn gold");
        }

        // Cydruid: Stalactite Foundry. Frame outline and core are Silver; bolt cut-outs are the field.
        press_button::<StyleRaceBtn>(&mut app, |b| b.0 == PeoplesId::Cydruid);
        press_button::<StyleSubBtn>(&mut app, |b| b.0 == 0);
        app.update();
        assert_eq!(st(&app).style.sub, gs::SubStyle::StalactiteFoundry);
        let silver = gs::SILVER.color();
        let gunmetal = gs::GUNMETAL.color();
        let frame = preview_parts(&mut app, gs::Emblem::Frame);
        let outlines: Vec<_> = frame.iter().filter(|(_, outline, _, _)| *outline).collect();
        assert_eq!(outlines.len(), 1, "Frame chassis is one outline");
        assert_eq!(outlines[0].3, silver, "Frame outline is Silver");
        assert_eq!(outlines[0].2, Color::NONE, "Frame outline background stays clear");
        let core: Vec<_> = frame.iter().filter(|(cut, outline, _, _)| !cut && !outline).collect();
        assert_eq!(core.len(), 1, "Frame has one core plate");
        assert_eq!(core[0].2, silver, "Frame core is Silver");
        assert_eq!(core[0].3, Color::NONE);
        let bolts: Vec<_> = frame.iter().filter(|(cut, _, _, _)| *cut).collect();
        assert_eq!(bolts.len(), 4, "Frame has four bolt cut-outs");
        for bolt in bolts {
            assert!(!bolt.1);
            assert_eq!(bolt.2, gunmetal, "bolt cut-outs use the field colour");
            assert_ne!(bolt.2, gold, "bolt cut-outs are not spawn gold");
        }
    }
}
